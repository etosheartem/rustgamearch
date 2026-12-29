use std::time::{Duration, Instant};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Idle,
    Interval,
    Change,
}
pub struct Schedule {
    pub mode: Mode,
    delay: Duration,
    next: Instant,
    armed: bool,
    pub previous: Option<Vec<u8>>,
}
impl Schedule {
    pub fn new(mode: Mode, seconds: u64, now: Instant) -> Self {
        let delay = Duration::from_secs(seconds);
        Self {
            mode,
            delay,
            next: now + delay,
            armed: true,
            previous: None,
        }
    }
    pub fn due(&mut self, busy: bool, now: Instant) -> bool {
        if busy {
            self.armed = true;
            if self.mode == Mode::Idle {
                self.next = now + self.delay
            }
            return false;
        }
        self.armed && now >= self.next
    }
    pub fn sent(&mut self, now: Instant) {
        self.next = now + self.delay;
        self.armed = self.mode != Mode::Idle
    }
}
#[test]
fn timing() {
    use Mode::*;
    let start = Instant::now();
    let at = |s| start + Duration::from_secs(s);
    for mode in [Idle, Interval, Change] {
        let mut s = Schedule::new(mode, 10, start);
        assert!(!s.due(false, at(9)));
        assert!(!s.due(true, at(10)));
        assert_eq!(s.due(false, at(11)), mode != Idle);
        assert!(s.due(false, at(20)));
        s.sent(at(20));
        assert!(!s.due(false, at(29)));
        assert_eq!(s.due(false, at(31)), mode != Idle);
        assert!(!s.due(true, at(32)));
        assert!(s.due(false, at(42)));
    }
}
