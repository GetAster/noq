//! A flow that has been quiet for tens of seconds and then offers a large burst.
//!
//! The simulator drives the controller through the `Controller` trait on a virtual clock, in
//! the connection's order (acks, end of the ACK batch, then loss detection): one FIFO
//! bottleneck with a constant propagation delay and an optional drop-tail buffer, a receiver
//! with a configurable ACK policy, and a sender that paces at the controller's pacing rate,
//! stops at its window and retransmits what is lost. The app is limited whenever its queue is
//! empty, unless a write marks its ACKs as busy.

use alloc::string::String;
use alloc::{format, vec};

use super::*;

const MSS: u16 = 1452;
const MS: u64 = 1_000_000;
const SEC: u64 = 1_000 * MS;

/// One application write: `count` packets of `size` bytes, queued at `at_ns`.
#[derive(Clone, Copy)]
struct Write {
    at_ns: u64,
    size: u16,
    count: u64,
    burst: bool,
    /// Acks of this write's packets report the connection as not app-limited even when
    /// its queue is empty, as a poll that ended blocked or that sent data does.
    busy: bool,
}

#[derive(Clone)]
struct Scenario {
    rtt_ns: u64,
    /// Bottleneck rate in bytes/s, as `(from_ns, rate)` steps in time order.
    link: Vec<(u64, f64)>,
    writes: Vec<Write>,
    end_ns: u64,
    seed: u8,
    /// Extra return-path delay, uniform in `[0, jitter_ns)` per ack, kept in FIFO order.
    jitter_ns: u64,
    ack: AckPolicy,
    /// Drop-tail limit on bottleneck queueing delay; `None` buffers without limit.
    buffer_ns: Option<u64>,
}

/// Receiver acknowledgement policy.
#[derive(Clone, Copy)]
struct AckPolicy {
    /// Packets per ack before decimation starts.
    every: u64,
    /// Packets per ack once `decimate_after` packets have arrived.
    every_decimated: u64,
    decimate_after: u64,
    /// Longest an arrival waits for its ack; after decimation also at most RTT/4.
    max_delay_ns: u64,
}

/// Chrome's QUIC receiver: every second packet for the first 100, then every tenth or
/// after a quarter of the RTT, never later than 25 ms.
const CHROME_ACKS: AckPolicy = AckPolicy {
    every: 2,
    every_decimated: 10,
    decimate_after: 100,
    max_delay_ns: 25 * MS,
};

struct InFlight {
    pn: u64,
    size: u16,
    send_ns: u64,
    ack_ns: u64,
    burst: bool,
    busy: bool,
}

struct Lost {
    pn: u64,
    size: u16,
    send_ns: u64,
    burst: bool,
    busy: bool,
}

struct Run {
    /// When the last burst packet was acked, from the burst's first write.
    burst_drain_ns: Option<u64>,
    /// Controller state when the burst was queued, for failure messages.
    before_burst: Option<String>,
    /// Packets the bottleneck dropped.
    drops: u64,
    /// From the burst until the last drop, if the bottleneck dropped anything after it.
    last_drop_ns: Option<u64>,
    /// From the burst until max_bw first fell to 1.5 times the final link rate.
    max_bw_adapt_ns: Option<u64>,
}

impl Scenario {
    fn link_rate(&self, t_ns: u64) -> f64 {
        self.link
            .iter()
            .rev()
            .find(|(from, _)| *from <= t_ns)
            .map(|(_, rate)| *rate)
            .unwrap_or(self.link[0].1)
    }

    fn run(&self) -> Run {
        let mut writes = self.writes.clone();
        writes.sort_by_key(|w| w.at_ns);
        let mut bbr = Bbr3::new(Arc::new(Bbr3Config::test_seeded(self.seed)), MSS);
        let base = Instant::now();
        let at = |ns: u64| base + Duration::from_nanos(ns);
        let estimator = RttEstimator::new(Duration::from_nanos(self.rtt_ns));
        let fwd_ns = self.rtt_ns / 2;
        let ret_ns = self.rtt_ns - fwd_ns;

        let mut queue: VecDeque<(u16, bool, bool)> = VecDeque::new();
        let mut flight: VecDeque<InFlight> = VecDeque::new();
        let mut inflight = 0u64;
        let mut now = 0u64;
        let mut next_send = 0u64;
        let mut btl_free = 0u64;
        let mut pn = 0u64;
        let mut wi = 0usize;
        let mut received = 0u64;
        let mut group_len = 0u64;
        let mut group_every = 1u64;
        let mut group_delay = 0u64;
        let mut group_first_arrival = 0u64;
        let mut group_first_pn = 0u64;
        let mut group_jitter = 0u64;
        let mut group_ack = 0u64;
        let mut last_final = 0u64;
        let mut lcg = u64::from(self.seed) | 1;

        let burst_at = writes.iter().find(|w| w.burst).map(|w| w.at_ns);
        let mut burst_left = writes
            .iter()
            .filter(|w| w.burst)
            .map(|w| w.count)
            .sum::<u64>();
        let mut run = Run {
            burst_drain_ns: None,
            before_burst: None,
            drops: 0,
            last_drop_ns: None,
            max_bw_adapt_ns: None,
        };
        let adapted_bw = 1.5 * self.link.last().map_or(0.0, |(_, rate)| *rate);
        let mut dropped: VecDeque<Lost> = VecDeque::new();

        loop {
            let t_write = writes.get(wi).map(|w| w.at_ns);
            let t_ack = flight.front().map(|p| p.ack_ns);
            let blocked = queue
                .front()
                .is_some_and(|(size, _, _)| inflight + u64::from(*size) > bbr.window());
            if blocked {
                // As the connection does when a poll finds data the window will not admit.
                Controller::on_cwnd_limited(&mut bbr);
            }
            let t_send = (!queue.is_empty() && !blocked).then(|| next_send.max(now));
            // A dropped packet with no later ack is declared lost after three round trips.
            let t_timeout = dropped.front().map(|d| d.send_ns + 3 * self.rtt_ns);
            let Some(t) = [t_ack, t_write, t_send, t_timeout]
                .into_iter()
                .flatten()
                .min()
            else {
                break;
            };
            if t > self.end_ns {
                break;
            }
            now = t;

            if t_ack != Some(t) && t_timeout == Some(t) {
                let n = dropped
                    .iter()
                    .take_while(|d| d.send_ns + 3 * self.rtt_ns <= t)
                    .count();
                let lost: Vec<Lost> = dropped.drain(..n).collect();
                declare_lost(&mut bbr, at, t, lost, &mut inflight, &mut queue);
                continue;
            }

            if t_ack == Some(t) {
                let busy = flight.iter().take_while(|p| p.ack_ns == t).any(|p| p.busy);
                let app_limited = queue.is_empty() && !busy;
                let mut largest = None;
                while flight.front().is_some_and(|p| p.ack_ns == t) {
                    let p = flight.pop_front().unwrap();
                    inflight -= u64::from(p.size);
                    Controller::on_ack(
                        &mut bbr,
                        at(t),
                        at(p.send_ns),
                        u64::from(p.size),
                        p.pn,
                        app_limited,
                        &estimator,
                    );
                    largest = Some(p.pn);
                    if p.burst {
                        burst_left -= 1;
                        if burst_left == 0 {
                            run.burst_drain_ns = burst_at.map(|b| t - b);
                        }
                    }
                }
                Controller::on_end_acks(&mut bbr, at(t), inflight, app_limited, largest);
                if let Some(b) = burst_at
                    && t >= b
                    && run.max_bw_adapt_ns.is_none()
                    && bbr.max_bw <= adapted_bw
                {
                    run.max_bw_adapt_ns = Some(t - b);
                }
                // Loss detection runs after the ACK batch, as in the connection: a dropped
                // packet is lost once a packet three numbers later is acked.
                let largest = largest.unwrap_or(0);
                let n = dropped.iter().take_while(|d| d.pn + 3 <= largest).count();
                let lost: Vec<Lost> = dropped.drain(..n).collect();
                declare_lost(&mut bbr, at, t, lost, &mut inflight, &mut queue);
            } else if t_write == Some(t) {
                let w = writes[wi];
                wi += 1;
                if w.burst && run.before_burst.is_none() {
                    run.before_burst = Some(format!(
                        "{:?} cycle {} max_bw {:.0} B/s cwnd {} B pacing {:.0} B/s",
                        bbr.state, bbr.cycle_count, bbr.max_bw, bbr.cwnd, bbr.pacing_rate
                    ));
                }
                queue.extend((0..w.count).map(|_| (w.size, w.burst, w.busy)));
            } else {
                let (size, burst, busy) = queue.pop_front().unwrap();
                Controller::on_packet_sent(&mut bbr, at(t), size, pn);
                inflight += u64::from(size);
                next_send = t + (f64::from(size) / bbr.pacing_rate.max(1.0) * 1e9) as u64;
                let queued_ns = btl_free.saturating_sub(t + fwd_ns);
                if self.buffer_ns.is_some_and(|limit| queued_ns > limit) {
                    run.drops += 1;
                    if let Some(b) = burst_at.filter(|b| t >= *b) {
                        run.last_drop_ns = Some(t - b);
                    }
                    dropped.push_back(Lost {
                        pn,
                        size,
                        send_ns: t,
                        burst,
                        busy,
                    });
                    pn += 1;
                    continue;
                }
                let service = (f64::from(size) / self.link_rate(t) * 1e9) as u64;
                let finish = (t + fwd_ns).max(btl_free) + service;
                btl_free = finish;
                // The receiver acks every `ack_every` packets, or `delay` after the first
                // unacked arrival, whichever comes first.
                received += 1;
                if group_len > 0 && finish >= group_first_arrival + group_delay {
                    group_len = 0;
                    last_final = group_ack;
                }
                if group_len == 0 {
                    let decimated = received > self.ack.decimate_after;
                    group_every = if decimated {
                        self.ack.every_decimated
                    } else {
                        self.ack.every
                    };
                    group_delay = if decimated {
                        self.ack.max_delay_ns.min(self.rtt_ns / 4)
                    } else {
                        self.ack.max_delay_ns
                    };
                    group_first_arrival = finish;
                    group_first_pn = pn;
                    lcg = lcg
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    group_jitter = if self.jitter_ns == 0 {
                        0
                    } else {
                        (lcg >> 33) % self.jitter_ns
                    };
                }
                group_len += 1;
                let decided = if group_len >= group_every {
                    finish
                } else {
                    group_first_arrival + group_delay
                };
                group_ack = (decided + ret_ns + group_jitter).max(last_final);
                if group_len >= group_every {
                    group_len = 0;
                    last_final = group_ack;
                }
                for p in flight.iter_mut().filter(|p| p.pn >= group_first_pn) {
                    p.ack_ns = group_ack;
                }
                flight.push_back(InFlight {
                    pn,
                    size,
                    send_ns: t,
                    ack_ns: group_ack,
                    burst,
                    busy,
                });
                pn += 1;
            }
        }
        run
    }
}

/// Reports `lost` to the controller as the connection does, then queues their data for
/// retransmission ahead of new data.
fn declare_lost(
    bbr: &mut Bbr3,
    at: impl Fn(u64) -> Instant,
    t: u64,
    lost: Vec<Lost>,
    inflight: &mut u64,
    queue: &mut VecDeque<(u16, bool, bool)>,
) {
    let Some(last) = lost.last() else {
        return;
    };
    let (largest_pn, largest_sent) = (last.pn, last.send_ns);
    let mut bytes = 0;
    for d in &lost {
        *inflight -= u64::from(d.size);
        bytes += u64::from(d.size);
        Controller::on_packet_lost(bbr, d.size, d.pn, at(t));
    }
    Controller::on_congestion_event(
        bbr,
        at(t),
        at(largest_sent),
        false,
        false,
        bytes,
        largest_pn,
    );
    for d in lost.iter().rev() {
        queue.push_front((d.size, d.burst, d.busy));
    }
}

/// `count` full packets every `interval_ns` over `[from_ns, to_ns)`.
fn steady(from_ns: u64, to_ns: u64, interval_ns: u64, size: u16, count: u64) -> Vec<Write> {
    (from_ns..to_ns)
        .step_by(interval_ns as usize)
        .map(|at_ns| Write {
            at_ns,
            size,
            count,
            burst: false,
            busy: false,
        })
        .collect()
}

/// Quiet-period shapes compared against each other.
#[derive(Clone, Copy, Debug)]
enum Quiet {
    /// Nothing sent at all.
    Idle,
    /// One 60-byte ack-eliciting packet every 40 ms, as a session's control and
    /// feedback traffic does between frames.
    LowRate,
    /// One 60-byte ack-eliciting packet every second.
    Sparse,
    /// Video at 3 MB/s (24 Mb/s) throughout.
    Sustained,
}

/// How the connection starts.
#[derive(Clone, Copy, Debug)]
enum Warm {
    /// Two seconds backlogged, then three seconds of 24 Mb/s video.
    Backlogged,
    /// A new connection's first 68 KB, then nothing more until the quiet period.
    Fresh,
}

const RTT_NS: u64 = 25 * MS;
/// 100 Mbit/s.
const LAN: f64 = 12_500_000.0;
const WARM_END: u64 = 5 * SEC;
/// 1.2 MB, the queued burst in the traced stall.
const BURST_PACKETS: u64 = 1_200_000 / MSS as u64;
/// 3 MB/s video as 50 KB frames at 60 fps.
const FRAME_PACKETS: u64 = 50_000 / MSS as u64;
const FRAME_NS: u64 = 16_666_667;

/// Two seconds backlogged so the flow reaches PROBE_BW with a measured max_bw, then three
/// seconds of 24 Mb/s video, then `quiet` until `burst_ns`, a 1.2 MB burst, and video again
/// for five seconds.
fn scenario(warm: Warm, quiet: Quiet, burst_ns: u64, link: Vec<(u64, f64)>, seed: u8) -> Scenario {
    let mut writes = Vec::new();
    match warm {
        Warm::Backlogged => {
            writes.push(Write {
                at_ns: 0,
                size: MSS,
                count: (2.0 * LAN) as u64 / MSS as u64,
                burst: false,
                busy: false,
            });
            writes.extend(steady(2 * SEC, WARM_END, FRAME_NS, MSS, FRAME_PACKETS));
        }
        Warm::Fresh => writes.push(Write {
            at_ns: 0,
            size: MSS,
            count: 68_000 / MSS as u64,
            burst: false,
            busy: false,
        }),
    }
    match quiet {
        Quiet::Idle => {}
        Quiet::LowRate => writes.extend(steady(WARM_END, burst_ns, 40 * MS, 60, 1)),
        Quiet::Sparse => writes.extend(steady(WARM_END, burst_ns, SEC, 60, 1)),
        Quiet::Sustained => writes.extend(steady(WARM_END, burst_ns, FRAME_NS, MSS, FRAME_PACKETS)),
    }
    writes.push(Write {
        at_ns: burst_ns,
        size: MSS,
        count: BURST_PACKETS,
        burst: true,
        busy: false,
    });
    writes.extend(steady(
        burst_ns + FRAME_NS,
        burst_ns + 5 * SEC,
        FRAME_NS,
        MSS,
        FRAME_PACKETS,
    ));
    Scenario {
        rtt_ns: RTT_NS,
        link,
        writes,
        end_ns: burst_ns + 5 * SEC,
        seed,
        jitter_ns: 2 * MS,
        ack: CHROME_ACKS,
        buffer_ns: None,
    }
}

/// Burst drain time after each quiet shape, for burst offsets spread over 6 s so some land
/// on a PROBE_RTT entry or exit. On a 100 Mbit/s, 25 ms path 1.2 MB drains in about 100 ms
/// plus a few round trips of ramp-up.
#[test]
fn burst_after_quiet_drains_within_a_second() {
    let mut failures = Vec::new();
    for warm in [Warm::Backlogged, Warm::Fresh] {
        for quiet in [Quiet::Idle, Quiet::LowRate, Quiet::Sparse, Quiet::Sustained] {
            for offset_ms in (0..6_000).step_by(250) {
                let burst_ns = 35 * SEC + offset_ms * MS;
                let run = scenario(warm, quiet, burst_ns, vec![(0, LAN)], 1).run();
                let drain = run.burst_drain_ns.unwrap_or(u64::MAX);
                if drain > SEC {
                    failures.push(format!(
                        "{warm:?} {quiet:?} +{offset_ms} ms: drain {} ms, before {:?}",
                        drain / MS,
                        run.before_burst
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "slow bursts:\n{}", failures.join("\n"));
}

/// Every flight acked as one frame shortly after it arrives.
const FLIGHT_ACKS: AckPolicy = AckPolicy {
    every: u64::MAX,
    every_decimated: u64::MAX,
    decimate_after: u64::MAX,
    max_delay_ns: 2 * MS,
};

fn write(at_ns: u64, size: u16, count: u64, busy: bool) -> Write {
    Write {
        at_ns,
        size,
        count,
        burst: false,
        busy,
    }
}

/// Quiet seconds whose acks report the connection as not app-limited: around the PROBE_RTT
/// at 12 s and the one just before the burst.
const BUSY_SECONDS: [u64; 6] = [11, 12, 13, 14, 31, 32];

/// A new connection sends 46 packets in four flights, then one small ack-eliciting packet a
/// second for 32 s, four single 1200-byte packets between 32.1 and 32.6 s, and a 1.2 MB burst
/// at `burst_ns`. The acks of `busy_seconds`, and of the single packets when any second is
/// busy, report the connection as not app-limited, as a poll that ended blocked or that sent
/// data does.
fn quiet_then_burst(
    seed: u8,
    busy_seconds: &[u64],
    link: Vec<(u64, f64)>,
    burst_ns: u64,
) -> Scenario {
    let mut writes = vec![
        write(0, MSS, 8, true),
        write(35 * MS, MSS, 16, true),
        write(70 * MS, MSS, 16, true),
        write(105 * MS, MSS, 6, true),
    ];
    writes.extend(
        (1..=32)
            .map(|s| write(s * SEC, 60, 1, busy_seconds.contains(&s)))
            .filter(|w| w.at_ns < burst_ns),
    );
    writes.extend(
        [32_100, 32_400, 32_500, 32_600]
            .map(|ms| write(ms * MS, 1200, 1, !busy_seconds.is_empty()))
            .into_iter()
            .filter(|w| w.at_ns < burst_ns),
    );
    writes.push(Write {
        at_ns: burst_ns,
        size: MSS,
        count: BURST_PACKETS,
        burst: true,
        busy: false,
    });
    Scenario {
        rtt_ns: RTT_NS,
        link,
        writes,
        end_ns: burst_ns + 5 * SEC,
        seed,
        jitter_ns: 0,
        ack: FLIGHT_ACKS,
        buffer_ns: None,
    }
}

/// Burst times from just before the PROBE_RTT that starts at 32.1 s to 1 s after it ends.
fn burst_times() -> impl Iterator<Item = u64> {
    (32_000..33_600).step_by(100).map(|ms| ms * MS)
}

/// The traced stall: on a quiet connection, ACKs during and just after each PROBE_RTT that
/// report the connection as not app-limited carry samples of single packets or of the
/// PROBE_RTT cwnd. Those must not age the bandwidth measured when the connection started out
/// of the filter, so a 1.2 MB burst drains at about that rate (0.86 MB/s here) rather than
/// at the 44 KB/s one packet a round delivers.
#[test]
fn probe_rtt_samples_keep_a_quiet_flows_measured_bandwidth() {
    let mut failures = Vec::new();
    for seed in 0..8 {
        for burst_ns in burst_times() {
            let run = quiet_then_burst(seed, &BUSY_SECONDS, vec![(0, LAN)], burst_ns).run();
            let drain = run.burst_drain_ns.unwrap_or(u64::MAX);
            if drain > 1_500 * MS {
                failures.push(format!(
                    "seed {seed}, burst at {} ms: drain {} ms, before {:?}",
                    burst_ns / MS,
                    drain / MS,
                    run.before_burst
                ));
            }
        }
    }
    assert!(failures.is_empty(), "slow bursts:\n{}", failures.join("\n"));
}

/// The same quiet connection with every quiet ack app-limited, the control for the test
/// above.
#[test]
fn an_app_limited_quiet_flow_drains_a_burst_promptly() {
    for seed in 0..8 {
        for burst_ns in burst_times() {
            let run = quiet_then_burst(seed, &[], vec![(0, LAN)], burst_ns).run();
            let drain = run.burst_drain_ns.unwrap_or(u64::MAX);
            assert!(
                drain <= 1_500 * MS,
                "seed {seed}, burst at {} ms: drain {} ms, before {:?}",
                burst_ns / MS,
                drain / MS,
                run.before_burst
            );
        }
    }
}

/// Keeping the measured bandwidth through quiet periods must not keep a stale estimate once
/// the path is measured again. The path falls from 100 to 2 Mbit/s after the connection's
/// first second, behind a 100 ms drop-tail buffer; the burst at 33 s then fills it. max_bw
/// must fall to the new rate within a few PROBE_BW cycles of the burst, the burst must drain
/// at the new link rate (1.2 MB at 250 KB/s is 4.8 s), and the buffer overflow must stay
/// under about 8% of the burst and end at least 0.5 s before the burst has drained.
#[test]
fn a_quiet_flows_stale_bandwidth_adapts_once_the_path_is_measured() {
    for seed in 0..8 {
        for busy in [&BUSY_SECONDS[..], &[]] {
            let mut s = quiet_then_burst(seed, busy, vec![(0, LAN), (SEC, 250_000.0)], 33 * SEC);
            s.buffer_ns = Some(100 * MS);
            s.end_ns = 48 * SEC;
            let run = s.run();
            let label = format!("seed {seed}, busy {}", !busy.is_empty());
            let adapt = run.max_bw_adapt_ns.unwrap_or(u64::MAX);
            assert!(
                adapt <= 6 * SEC,
                "{label}: max_bw took {} ms to reach the new rate",
                adapt / MS
            );
            let drain = run.burst_drain_ns.unwrap_or(u64::MAX);
            assert!(drain <= 5_500 * MS, "{label}: drain {} ms", drain / MS);
            // The overflow is real but bounded, and it ends while the burst is still queued:
            // the controller has converged on the new rate before it runs out of data.
            assert!(run.drops > 0, "{label}: the reduced path should overflow");
            assert!(
                run.drops <= BURST_PACKETS / 12,
                "{label}: {} drops for {BURST_PACKETS} burst packets",
                run.drops
            );
            let last_drop = run.last_drop_ns.unwrap_or(u64::MAX);
            assert!(
                last_drop + 500 * MS <= drain,
                "{label}: last drop at {} ms, burst drained at {} ms",
                last_drop / MS,
                drain / MS
            );
        }
    }
}

/// The stall after two seconds backlogged at 100 Mbit/s, so the connection measured the path
/// before going quiet, with every quiet ack reporting the connection as not app-limited.
/// The quiet PROBE_RTTs must not age that measurement out of the filter.
#[test]
fn a_backlogged_start_keeps_its_bandwidth_through_quiet_probe_rtts() {
    for seed in 0..8 {
        let busy: Vec<u64> = (3..=32).collect();
        let mut s = quiet_then_burst(seed, &busy, vec![(0, LAN)], 33 * SEC);
        s.writes[0] = write(0, MSS, (2.0 * LAN) as u64 / u64::from(MSS), false);
        s.writes.drain(1..4);
        let run = s.run();
        let drain = run.burst_drain_ns.unwrap_or(u64::MAX);
        assert!(
            drain <= 1_500 * MS,
            "seed {seed}: drain {} ms, before {:?}",
            drain / MS,
            run.before_burst
        );
    }
}

/// BBRCheckProbeRTT runs BBRHandleProbeRTT on the ACK that enters PROBE_RTT, and
/// BBRHandleProbeRTT marks the connection app-limited. The mark covers packets sent from that
/// ACK on; the sample the ACK already measured is not changed by it.
#[test]
fn entering_probe_rtt_marks_the_connection_app_limited_on_the_same_ack() {
    let mut bbr = Bbr3::new(Arc::new(Bbr3Config::test_seeded(1)), MSS);
    bbr.state = BbrState::ProbeBw(ProbeBwSubstate::Cruise);
    bbr.probe_rtt_expired = true;
    bbr.delivered = 100_000;
    bbr.inflight = 20_000;
    bbr.app_limited = 0;
    bbr.check_probe_rtt(Instant::now());
    assert_eq!(bbr.state, BbrState::ProbeRtt);
    assert_eq!(bbr.app_limited, 120_000);
}
