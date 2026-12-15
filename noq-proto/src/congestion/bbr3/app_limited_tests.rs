use super::*;

const MTU: u16 = 1200;

struct Sender {
    bbr: Bbr3,
    now: Instant,
    rtt: Duration,
    packet_number: u64,
}

impl Sender {
    fn new(seed: u8, rtt_ms: u64) -> Self {
        Self {
            bbr: Bbr3::new(Arc::new(Bbr3Config::test_seeded(seed)), MTU),
            now: Instant::now(),
            rtt: Duration::from_millis(rtt_ms),
            packet_number: 0,
        }
    }

    // The app below either has only this flight to send or keeps its queue filled
    // throughout the flight. Close each ACK batch with the transport's remaining flight.
    fn flight(&mut self, bytes: u16, packets: u32, ack_batch: u32, empty: bool) {
        let start = self.now;
        let spacing = Duration::from_micros(100);
        let first = self.packet_number;
        let estimator = RttEstimator::new(self.rtt);

        for i in 0..packets {
            Controller::on_packet_sent(
                &mut self.bbr,
                start + spacing * i,
                bytes,
                first + u64::from(i),
            );
        }

        for begin in (0..packets).step_by(ack_batch as usize) {
            let end = (begin + ack_batch).min(packets);
            self.now = start + spacing * (end - 1) + self.rtt;
            for i in begin..end {
                Controller::on_ack(
                    &mut self.bbr,
                    self.now,
                    start + spacing * i,
                    u64::from(bytes),
                    first + u64::from(i),
                    empty,
                    &estimator,
                );
            }
            Controller::on_end_acks(
                &mut self.bbr,
                self.now,
                u64::from(packets - end) * u64::from(bytes),
                empty,
                Some(first + u64::from(end - 1)),
            );
        }
        self.packet_number += u64::from(packets);
    }
}

#[test]
fn bbr3_marks_successive_sparse_flights_and_recognizes_sustained_traffic() {
    // Seed, sparse flights, payload, simulated RTT, packets per sparse flight, ACK batch size.
    for (seed, flights, bytes, rtt, packets, ack_batch) in [
        (7, 8, 80, 20, 1, 1),
        (8, 9, 80, 20, 1, 1),
        (9, 10, 400, 48, 3, 2),
        (11, 25, 1000, 70, 5, 5),
        (12, 26, 80, 8, 2, 1),
    ] {
        let mut sender = Sender::new(seed, rtt);
        for flight in 0..flights {
            sender.flight(bytes, packets, ack_batch, true);
            let bbr = &sender.bbr;
            assert!(
                bbr.state == BbrState::Startup
                    && (flight == 0 || bbr.rs.is_some_and(|s| s.is_app_limited)),
                "seed={seed} first divergent sparse flight={} {}",
                flight + 1,
                bbr.test_snapshot().1,
            );
            if seed % 2 == 0 {
                sender.now += Duration::from_millis(3 * rtt);
            }
        }

        // A clocked link drains a constant flight each RTT while the app remains backlogged.
        // The inherited limited sample can last into the first flight. Subsequent rate samples
        // must be unrestricted so the controller can detect the plateau and leave Startup.
        for _ in 0..12 {
            sender.flight(1000, 8, 4, false);
        }
        assert!(
            matches!(sender.bbr.state, BbrState::Drain | BbrState::ProbeBw(_))
                && sender.bbr.rs.is_some_and(|s| !s.is_app_limited),
            "seed={seed} sustained plateau {}",
            sender.bbr.test_snapshot().1,
        );

        // Spaced sparse traffic after bulk must neither invalidate the estimate nor keep
        // subsequent backlogged flights application-limited.
        let bulk_bw = sender.bbr.max_bw;
        sender.now += Duration::from_millis(5 * rtt);
        for flight in 0..4 {
            sender.flight(80, 1, 1, true);
            assert!(
                sender.bbr.max_bw >= bulk_bw / 2.0
                    && (flight == 0 || sender.bbr.rs.is_some_and(|s| s.is_app_limited)),
                "seed={seed} first divergent sparse flight after bulk={} {}",
                flight + 1,
                sender.bbr.test_snapshot().1,
            );
            sender.now += Duration::from_millis(rtt);
        }
        for _ in 0..4 {
            sender.flight(1000, 8, 4, false);
        }
        assert!(
            sender
                .bbr
                .rs
                .is_some_and(|s| !s.is_app_limited && s.delivery_rate > 0.0)
                && sender.bbr.max_bw >= bulk_bw / 2.0,
            "seed={seed} first sustained phase after idle {}",
            sender.bbr.test_snapshot().1,
        );
    }
}

#[test]
fn bbr3_leaves_startup_on_a_continuously_backlogged_plateau() {
    let mut sender = Sender::new(23, 20);
    for _ in 0..12 {
        sender.flight(1000, 8, 4, false);
    }
    assert!(
        matches!(sender.bbr.state, BbrState::Drain | BbrState::ProbeBw(_))
            && sender.bbr.rs.is_some_and(|s| !s.is_app_limited),
        "seed=23 plateau {}",
        sender.bbr.test_snapshot().1,
    );
}
