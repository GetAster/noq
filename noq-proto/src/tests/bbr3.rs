use alloc::{format, string::String, sync::Arc, vec::Vec};
use core::mem;

use crate::{
    AckFrequencyConfig, Dir, Duration, PathId, ReadError, Side,
    Side::*,
    StreamId, VarInt,
    congestion::{Bbr3, Bbr3Config},
};

use super::util::{ConnPair, cubic_transport_config};

const BULK: usize = 1024 * 1024;

#[derive(Clone, Copy, Debug)]
struct Workload {
    seed: u8,
    flights: usize,
    echo_bytes: usize,
    mtu: u16,
    rtt_ms: u64,
    ack_threshold: u32,
    idle_ms: u64,
    impair: bool,
}

const REPRODUCTION: Workload = Workload {
    seed: 7,
    flights: 25,
    echo_bytes: 32,
    mtu: 1200,
    rtt_ms: 20,
    ack_threshold: 1,
    idle_ms: 0,
    impair: false,
};

fn connect(case: Workload, bbr: bool) -> ConnPair {
    let mut transport = cubic_transport_config();
    transport
        .initial_mtu(case.mtu)
        .mtu_discovery_config(None)
        .deterministic_packet_numbers(true);
    if case.ack_threshold != 1 {
        let mut ack = AckFrequencyConfig::default();
        ack.ack_eliciting_threshold(VarInt::from_u32(case.ack_threshold));
        transport.ack_frequency_config(Some(ack));
    }
    let mut builder = ConnPair::builder()
        .with_latency(Duration::from_millis(case.rtt_ms / 2))
        .with_mtu(usize::from(case.mtu))
        .with_transport_cfg(transport);
    builder.client_endpoint_cfg.rng_seed(Some([case.seed; 32]));
    builder
        .server_endpoint_cfg
        .rng_seed(Some([case.seed ^ 0x80; 32]));
    if bbr {
        builder
            .server_transport_cfg
            .congestion_controller_factory(Arc::new(Bbr3Config::test_seeded(case.seed)));
    }
    builder.connect()
}

#[derive(Default)]
struct ReturnPath {
    datagrams: usize,
    dropped: usize,
    delayed_until: Option<crate::Instant>,
    reordered: bool,
}

impl ReturnPath {
    fn drive_server(&mut self, pair: &mut ConnPair, case: Workload) {
        if !case.impair {
            pair.drive_server();
            return;
        }
        // Take the existing queue aside so each newly routed datagram is impaired at most once.
        let queued = mem::take(&mut pair.client.inbound);
        pair.drive_server();
        let mut new_datagrams = mem::replace(&mut pair.client.inbound, queued);
        for (arrival, datagram) in new_datagrams.drain() {
            self.datagrams += 1;
            let offset = usize::from(case.seed % 5);
            if self.datagrams == 8 + offset || self.datagrams == 39 + offset {
                self.dropped += 1;
                continue;
            }
            if self.datagrams == 17 + offset {
                let later = arrival + Duration::from_millis(case.rtt_ms * 2);
                self.delayed_until = Some(later);
                pair.client.inbound.push(later, datagram);
            } else {
                self.reordered |= self.delayed_until.is_some_and(|later| arrival < later);
                pair.client.inbound.push(arrival, datagram);
            }
        }
    }
}

fn read_available(pair: &mut ConnPair, side: Side, id: StreamId, output: &mut Vec<u8>) {
    let mut stream = pair.recv_stream(side, id);
    let mut chunks = stream.read(true).unwrap();
    loop {
        match chunks.next(usize::MAX) {
            Ok(Some(chunk)) => output.extend_from_slice(&chunk.bytes),
            Ok(None) | Err(ReadError::Blocked) => break,
            Err(error) => panic!("{side:?} stream read failed: {error:?}"),
        }
    }
    let _ = chunks.finalize();
}

struct Echo {
    pair: ConnPair,
    stream: StreamId,
    accepted: bool,
}

impl Echo {
    fn new(case: Workload, bbr: bool) -> Self {
        let mut pair = connect(case, bbr);
        let stream = pair.streams(Client).open(Dir::Bi).unwrap();
        Self {
            pair,
            stream,
            accepted: false,
        }
    }

    fn send(&mut self, bytes: usize, case: Workload) -> Duration {
        let Self {
            pair,
            stream,
            accepted,
        } = self;
        let stream = *stream;
        let input: Vec<u8> = (0..bytes)
            .map(|i| ((i + i / 251 + usize::from(case.seed)) % 251) as u8)
            .collect();
        let mut outbound = Vec::new();
        let mut echoed = Vec::new();
        let mut path = ReturnPath::default();
        let start = pair.time;
        assert_eq!(
            pair.send_stream(Client, stream).write(&input).unwrap(),
            bytes
        );

        for _ in 0..100_000 {
            pair.drive_client();
            path.drive_server(pair, case);
            if !*accepted {
                *accepted = pair.streams(Server).accept(Dir::Bi) == Some(stream);
            }
            if *accepted {
                read_available(pair, Server, stream, &mut outbound);
            }
            if !outbound.is_empty() {
                assert_eq!(
                    pair.send_stream(Server, stream).write(&outbound).unwrap(),
                    outbound.len(),
                );
                outbound.clear();
                path.drive_server(pair, case);
            }
            read_available(pair, Client, stream, &mut echoed);
            let elapsed = pair.time - start;
            if echoed.len() >= bytes {
                assert!(echoed == input, "{case:?} corrupt echo of {bytes} bytes");
                if case.impair {
                    assert_eq!(path.dropped, 2, "{case:?} loss was not injected");
                    assert!(
                        path.reordered,
                        "{case:?} no datagram passed the delayed one"
                    );
                }
                return elapsed;
            }
            assert!(
                elapsed < Duration::from_secs(10) && pair.advance_time(),
                "{case:?} echo stopped at {}/{bytes}, elapsed={elapsed:?}, {}",
                echoed.len(),
                Self::snapshot_for(pair).1,
            );
        }
        panic!("{case:?} echo exceeded the simulation step budget");
    }

    fn idle(&mut self, duration: Duration) {
        if duration.is_zero() {
            return;
        }
        let deadline = self.pair.time + duration;
        for _ in 0..10_000 {
            self.pair.drive_client();
            self.pair.drive_server();
            if [
                self.pair.client.next_wakeup(),
                self.pair.server.next_wakeup(),
            ]
            .into_iter()
            .flatten()
            .all(|time| time > deadline)
            {
                self.pair.time = deadline;
                return;
            }
            assert!(self.pair.advance_time());
        }
        panic!("idle gap did not finish: {}", self.snapshot().1);
    }

    fn snapshot(&self) -> (bool, String) {
        Self::snapshot_for(&self.pair)
    }

    fn snapshot_for(pair: &ConnPair) -> (bool, String) {
        let controller = pair.conn(Server).congestion_state(PathId::ZERO).unwrap();
        if let Ok(bbr) = controller.clone_box().into_any().downcast::<Bbr3>() {
            return bbr.test_snapshot();
        }
        (false, format!("cwnd={}B", controller.window()))
    }

    fn lost(&mut self, case: Workload) -> u64 {
        let stats = self.pair.path_stats(Server, PathId::ZERO).unwrap();
        assert_eq!(stats.current_mtu, case.mtu);
        stats.lost_packets
    }
}

fn compare_with_fresh(case: Workload, bbr: bool, repeat: bool) {
    let mut fresh = Echo::new(case, bbr);
    let direct = fresh.send(BULK, case);
    let mut warmed = Echo::new(case, bbr);
    let idle = Duration::from_millis(case.idle_ms);
    let clean = Workload {
        impair: false,
        ..case
    };

    for phase in 0..=usize::from(repeat) {
        let mut first_startup_exit = None;
        let mut in_startup = warmed.snapshot().0;
        for flight in 1..=case.flights {
            warmed.send(case.echo_bytes, clean);
            let (startup, snapshot) = warmed.snapshot();
            if in_startup && !startup && first_startup_exit.is_none() {
                first_startup_exit = Some((flight, snapshot));
            }
            in_startup = startup;
            warmed.idle(idle);
        }
        let before = warmed.snapshot().1;
        let losses_before = warmed.lost(case);
        let after_sparse = warmed.send(BULK, case);
        let losses = warmed.lost(case) - losses_before;
        let rtt = Duration::from_millis(case.rtt_ms);
        assert!(
            after_sparse <= direct * 2 + rtt * 2,
            "{case:?} bbr={bbr} phase={phase} fresh={direct:?} warmed={after_sparse:?} \
             first Startup exit={first_startup_exit:?}, before bulk={before}, after bulk={} loss={losses}",
            warmed.snapshot().1,
        );
        if case.impair {
            assert!(losses >= 2, "{case:?} phase={phase} lost={losses}");
        } else {
            assert_eq!(warmed.lost(case), 0, "{case:?} phase={phase}");
            assert_eq!(fresh.lost(case), 0, "{case:?} fresh transfer");
        }
        std::println!(
            "{case:?} bbr={bbr} phase={phase} fresh={direct:?} warmed={after_sparse:?} loss={losses}"
        );
        warmed.idle(idle.max(rtt * 4));
    }
}

#[test]
fn bbr3_echo_after_sparse_traffic_keeps_bulk_progress() {
    compare_with_fresh(REPRODUCTION, false, false);
    compare_with_fresh(REPRODUCTION, true, false);
    for case in [
        Workload {
            seed: 8,
            flights: 8,
            ..REPRODUCTION
        },
        Workload {
            seed: 9,
            flights: 9,
            echo_bytes: 320,
            mtu: 1280,
            rtt_ms: 48,
            ack_threshold: 3,
            idle_ms: 10,
            ..REPRODUCTION
        },
        Workload {
            seed: 10,
            flights: 10,
            echo_bytes: 1536,
            mtu: 1400,
            rtt_ms: 78,
            ack_threshold: 6,
            idle_ms: 45,
            ..REPRODUCTION
        },
        Workload {
            seed: 12,
            flights: 26,
            ..REPRODUCTION
        },
    ] {
        compare_with_fresh(case, true, true);
    }
}

#[test]
fn bbr3_echo_after_sparse_traffic_recovers_from_loss_and_reordering() {
    for case in [
        Workload {
            seed: 15,
            flights: 9,
            idle_ms: 30,
            impair: true,
            ..REPRODUCTION
        },
        Workload {
            seed: 18,
            flights: 10,
            mtu: 1280,
            rtt_ms: 44,
            ack_threshold: 3,
            idle_ms: 60,
            impair: true,
            ..REPRODUCTION
        },
    ] {
        compare_with_fresh(case, true, true);
    }
}
