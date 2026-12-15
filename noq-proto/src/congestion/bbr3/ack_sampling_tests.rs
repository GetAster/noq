use super::*;

const RTT: Duration = Duration::from_millis(20);

struct AckSequence {
    bbr: Bbr3,
    start: Instant,
    rtt: RttEstimator,
}

impl AckSequence {
    fn new() -> Self {
        Self {
            bbr: Bbr3::new(Arc::new(Bbr3Config::test_seeded(7)), 1200),
            start: Instant::now(),
            rtt: RttEstimator::new(RTT),
        }
    }

    fn at(&self, ms: u64) -> Instant {
        self.start + Duration::from_millis(ms)
    }

    fn send(&mut self, ms: u64, size: u16, pn: u64) {
        let sent = self.at(ms);
        Controller::on_packet_sent(&mut self.bbr, sent, size, pn);
    }

    fn ack(&mut self, at_ms: u64, sent_ms: u64, size: u16, pn: u64, limited: bool) {
        let at = self.at(at_ms);
        let sent = self.at(sent_ms);
        Controller::on_ack(&mut self.bbr, at, sent, size.into(), pn, limited, &self.rtt);
    }

    fn finish(&mut self, ms: u64, inflight: u64, limited: bool, largest: u64) {
        let now = self.at(ms);
        Controller::on_end_acks(&mut self.bbr, now, inflight, limited, Some(largest));
    }

    fn sparse_round(&mut self) {
        self.send(0, 80, 0);
        self.ack(20, 0, 80, 0, true);
        self.finish(20, 0, true, 0);
        assert_eq!(self.bbr.rs.unwrap().delivery_rate, 4_000.0);
    }

    fn current_sample(&self, pn: u64, limited: bool, elapsed_ms: u64, bytes: u64, rtt_ms: u64) {
        let sample = self.bbr.rs.unwrap();
        let elapsed = Duration::from_millis(elapsed_ms);
        let rate = bytes as f64 / elapsed.as_secs_f64();
        assert_eq!(sample.last_end_seq, pn);
        assert_eq!(sample.is_app_limited, limited);
        assert_eq!(sample.interval, elapsed);
        assert_eq!(sample.rtt, Duration::from_millis(rtt_ms));
        assert_eq!(sample.delivered, bytes);
        assert!((sample.delivery_rate - rate).abs() < 1.0);
        assert!(
            (self.bbr.max_bw - rate).abs() < 1.0,
            "model did not consume the current ACK sample: {}",
            self.bbr.test_snapshot().1,
        );
    }
}

#[test]
fn bbr3_ack_sampling_single_ack_uses_its_own_rate_and_flag() {
    let mut sequence = AckSequence::new();
    sequence.sparse_round();
    sequence.send(40, 1200, 1);
    sequence.ack(60, 40, 1200, 1, false);
    sequence.finish(60, 0, false, 1);
    // The current packet inherits the earlier empty queue, while the ACK finds a backlog.
    sequence.current_sample(1, true, 20, 1200, 20);

    sequence.send(70, 1200, 2);
    sequence.ack(80, 70, 1200, 2, false);
    sequence.finish(80, 0, false, 2);
    sequence.current_sample(2, false, 10, 1200, 10);
}

#[test]
fn bbr3_ack_sampling_grouped_ack_uses_newest_packet_and_grows_window_once() {
    for order in [[1, 2], [2, 1]] {
        let mut sequence = AckSequence::new();
        sequence.send(0, 80, 0);
        sequence.send(1, 600, 1);
        sequence.ack(20, 0, 80, 0, true);
        sequence.finish(20, 600, true, 0);
        // Only packet 2 was sent after the sender learned its queue was empty.
        sequence.send(21, 1200, 2);
        let before = (sequence.bbr.cwnd, sequence.bbr.max_bw);
        for pn in order {
            let (sent, size) = if pn == 1 { (1, 600) } else { (21, 1200) };
            sequence.ack(41, sent, size, pn, false);
        }
        assert_eq!(
            (sequence.bbr.cwnd, sequence.bbr.max_bw),
            before,
            "model ran before the ACK batch was complete, order={order:?}",
        );
        sequence.finish(41, 0, false, 2);
        sequence.current_sample(2, true, 21, 1800, 20);
        assert_eq!(sequence.bbr.cwnd, before.0 + 1800);
        assert_eq!(sequence.bbr.delivered, 1880);

        let after = (sequence.bbr.cwnd, sequence.bbr.round_count);
        sequence.finish(42, 0, false, 2);
        Controller::on_mtu_update(&mut sequence.bbr, 1200);
        assert_eq!((sequence.bbr.cwnd, sequence.bbr.round_count), after);
        assert_eq!(sequence.bbr.delivered, 1880);
    }
}

#[test]
fn bbr3_ack_sampling_zero_interval_does_not_reuse_the_previous_rate() {
    let mut sequence = AckSequence::new();
    sequence.sparse_round();
    let before = (sequence.bbr.max_bw, sequence.bbr.min_rtt);
    sequence.send(40, 600, 1);
    sequence.ack(40, 40, 600, 1, false);
    sequence.finish(40, 0, false, 1);
    let sample = sequence.bbr.rs.unwrap();
    assert_eq!(sample.last_end_seq, 1);
    assert!(sample.is_app_limited);
    assert_eq!(sample.interval, Duration::ZERO);
    assert_eq!(sample.delivery_rate, 0.0, "invalid ACK reused the old rate");
    assert_eq!((sequence.bbr.max_bw, sequence.bbr.min_rtt), before);
}
