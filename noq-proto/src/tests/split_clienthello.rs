//! A ClientHello that spans two Initial packets reaches the server's connection
//! instead of the endpoint, so a rejection is closed by the connection's error
//! path rather than the endpoint's `initial_close`. The hybrid X25519MLKEM768
//! key share (about 1.2 KB) is what makes a real ClientHello that large.

use alloc::{sync::Arc, vec, vec::Vec};

use assert_matches::assert_matches;
use rustls::{
    client::WebPkiServerVerifier,
    crypto::aws_lc_rs::{default_provider, kx_group},
};

use super::util::{CERTIFIED_KEY, Pair, server_crypto_with_alpn, subscribe};
use crate::{
    ClientConfig, ConnectionError, ConnectionHandle, Duration, EndpointConfig, Event, ServerConfig,
    TransportErrorCode, crypto::rustls::QuicClientConfig,
};

/// TLS `no_application_protocol` as a QUIC crypto error.
const NO_APPLICATION_PROTOCOL: u8 = 0x78;

/// A client that sends the hybrid key share first, as rustls does with
/// `prefer-post-quantum` (and by default from rustls 0.23.48).
fn hybrid_first_client(alpn: &[u8]) -> ClientConfig {
    let mut provider = default_provider();
    provider.kx_groups = vec![kx_group::X25519MLKEM768, kx_group::X25519];
    let provider = Arc::new(provider);

    let mut roots = rustls::RootCertStore::empty();
    roots.add(CERTIFIED_KEY.cert.der().clone()).unwrap();
    let verifier = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider.clone())
        .build()
        .unwrap();

    let mut inner = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    inner.alpn_protocols = vec![alpn.to_vec()];

    ClientConfig::new(Arc::new(QuicClientConfig::try_from(inner).unwrap()))
}

fn alpn_server() -> ServerConfig {
    ServerConfig::with_crypto(Arc::new(server_crypto_with_alpn(vec![b"foo".to_vec()])))
}

/// Starts a dial and returns the sizes of the client's first-flight datagrams.
fn begin(pair: &mut Pair, client: ClientConfig) -> (ConnectionHandle, Vec<usize>) {
    let ch = pair.begin_connect(client);
    // Pacing spaces the first flight's datagrams by a few microseconds; nothing
    // is delivered until the flight is collected.
    for _ in 0..8 {
        pair.client.drive(pair.time);
        if pair.client.outbound.len() >= 2 {
            break;
        }
        match pair.client.next_wakeup() {
            Some(t) if t - pair.time < Duration::from_millis(1) => pair.time = t,
            _ => break,
        }
    }
    let sizes = pair.client.outbound.iter().map(|(_, b)| b.len()).collect();
    (ch, sizes)
}

/// Drops every server datagram until the server has rejected the dial and no
/// server connection is still open, so the server's first CONNECTION_CLOSE
/// (from the endpoint or from the connection) is lost.
fn lose_the_servers_first_close(pair: &mut Pair) {
    let mut sent = false;
    for _ in 0..1000 {
        pair.drive_client();
        pair.server.drive(pair.time);
        sent |= !pair.server.outbound.is_empty();
        pair.server.outbound.clear();
        if sent && pair.server.connections.values().all(|c| c.is_closed()) {
            return;
        }
        assert!(
            pair.advance_time(),
            "the pair went idle before the server rejected"
        );
    }
    panic!("the server never rejected the dial");
}

/// Runs the pair until the client learns of the ALPN rejection and returns
/// when that happened.
fn time_to_rejection(pair: &mut Pair, ch: ConnectionHandle) -> Duration {
    for _ in 0..10_000 {
        pair.drive_client();
        while let Some(e) = pair.client_conn_mut(ch).poll() {
            if let Event::ConnectionLost { reason } = e {
                assert_matches!(
                    reason,
                    ConnectionError::ConnectionClosed(c)
                        if c.error_code == TransportErrorCode::crypto(NO_APPLICATION_PROTOCOL)
                );
                return pair.time - pair.epoch;
            }
        }
        pair.drive_server();
        assert!(
            pair.advance_time(),
            "the pair went idle before the client learned"
        );
    }
    panic!("the client never learned of the rejection");
}

/// The first client PTO fires at about 1 s (initial RTT 333 ms) and the
/// second at about 3 s: a lost close has to be answered at the first one.
const ONE_PTO: Duration = Duration::from_secs(2);

#[test]
fn the_hybrid_first_clienthello_spans_two_initials() {
    let _guard = subscribe();
    let mut pair = Pair::new(Arc::new(EndpointConfig::default()), alpn_server());
    let (_, sizes) = begin(&mut pair, hybrid_first_client(b"quux"));
    assert!(sizes.len() >= 2, "first flight datagrams: {sizes:?}");
}

#[test]
fn a_split_clienthello_rejected_for_its_alpn_gets_the_close() {
    let _guard = subscribe();
    let mut pair = Pair::new(Arc::new(EndpointConfig::default()), alpn_server());
    let (ch, sizes) = begin(&mut pair, hybrid_first_client(b"quux"));
    assert!(sizes.len() >= 2, "first flight datagrams: {sizes:?}");
    let t = time_to_rejection(&mut pair, ch);
    assert!(t < Duration::from_millis(100), "the rejection took {t:?}");
}

/// Control: a ClientHello in one Initial is rejected by the endpoint, which
/// answers every retransmission, so a lost close costs one client PTO.
#[test]
fn a_single_initial_rejection_survives_a_lost_close() {
    let _guard = subscribe();
    let mut pair = Pair::new(Arc::new(EndpointConfig::default()), alpn_server());
    let ch = pair.begin_connect(ClientConfig::new(Arc::new(
        super::util::client_crypto_with_alpn(vec![b"quux".to_vec()]),
    )));
    lose_the_servers_first_close(&mut pair);
    let t = time_to_rejection(&mut pair, ch);
    assert!(t < ONE_PTO, "the rejection took {t:?}");
}

/// The split rejection must survive the same loss: the client retransmits its
/// Initials and the closed server connection has to answer them. Today the
/// closed connection resends its close only to a validated path, so the
/// retransmissions at the first two PTOs go unanswered until the connection
/// drains and the endpoint rejects the dial afresh (about 7 s, against 1 s for
/// a ClientHello in one Initial).
#[test]
#[ignore = "known gap: a closed connection ignores Initial retransmissions on an unvalidated path"]
fn a_split_clienthello_rejection_survives_a_lost_close() {
    let _guard = subscribe();
    let mut pair = Pair::new(Arc::new(EndpointConfig::default()), alpn_server());
    let (ch, sizes) = begin(&mut pair, hybrid_first_client(b"quux"));
    assert!(sizes.len() >= 2, "first flight datagrams: {sizes:?}");
    lose_the_servers_first_close(&mut pair);
    let t = time_to_rejection(&mut pair, ch);
    assert!(t < ONE_PTO, "the rejection took {t:?}");
}
