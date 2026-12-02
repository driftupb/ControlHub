//! Reconnect backoff, status-request resend, warning rate limit and publish gating.
//! Every time-dependent type takes `now` as a `Duration` since an anchor, so tests are deterministic.

use std::collections::HashMap;
use std::time::Duration;

pub const HEARTBEAT: Duration = Duration::from_secs(1);

/// Doubling delay that starts at `initial` and is capped at `max`.
#[derive(Clone, Debug)]
pub struct Backoff {
    initial: Duration,
    max: Duration,
    current: Duration,
}

impl Backoff {
    pub fn new(initial: Duration, max: Duration) -> Self {
        Self {
            initial,
            max,
            current: initial,
        }
    }

    /// Returns the current delay, then doubles it up to the cap.
    pub fn next_delay(&mut self) -> Duration {
        let delay = self.current;
        self.current = (self.current * 2).min(self.max);
        delay
    }

    pub fn reset(&mut self) {
        self.current = self.initial;
    }

    pub fn current(&self) -> Duration {
        self.current
    }
}

/// Resends the 0x96 status request when no valid frame has arrived for the current backoff delay.
/// Delays grow 3, 6, 12, 24, then 30 s, and a valid frame restarts the schedule.
#[derive(Clone, Debug)]
pub struct StatusResend {
    backoff: Backoff,
    last_progress: Duration,
}

impl StatusResend {
    pub fn new(now: Duration) -> Self {
        Self {
            backoff: Backoff::new(Duration::from_secs(3), Duration::from_secs(30)),
            last_progress: now,
        }
    }

    pub fn on_valid_frame(&mut self, now: Duration) {
        self.backoff.reset();
        self.last_progress = now;
    }

    /// True when a 0x96 request should be sent now.
    pub fn due(&mut self, now: Duration) -> bool {
        if now.saturating_sub(self.last_progress) < self.backoff.current() {
            return false;
        }
        self.backoff.next_delay();
        self.last_progress = now;
        true
    }
}

#[derive(Default)]
struct Category {
    last_logged: Option<Duration>,
    suppressed: u64,
}

/// At most one logged line per category per interval. Suppressed lines are counted and reported
/// on the next line that is logged.
pub struct WarnLimiter {
    interval: Duration,
    categories: HashMap<&'static str, Category>,
    suppressed_total: u64,
}

impl WarnLimiter {
    pub fn new(interval: Duration) -> Self {
        Self {
            interval,
            categories: HashMap::new(),
            suppressed_total: 0,
        }
    }

    pub fn warn(&mut self, now: Duration, category: &'static str, message: &str) -> Option<String> {
        let entry = self.categories.entry(category).or_default();
        let due = entry
            .last_logged
            .is_none_or(|at| now.saturating_sub(at) >= self.interval);
        if !due {
            entry.suppressed += 1;
            self.suppressed_total += 1;
            return None;
        }
        let suppressed = std::mem::take(&mut entry.suppressed);
        entry.last_logged = Some(now);
        Some(if suppressed == 0 {
            format!("{category}: {message}")
        } else {
            format!("{category}: {message} ({suppressed} similar suppressed)")
        })
    }

    pub fn suppressed_total(&self) -> u64 {
        self.suppressed_total
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Published {
    seq: u64,
    connected: bool,
    valid: bool,
    at: Duration,
}

/// Publish when a new frame arrived, when connected or valid changed, or after the heartbeat.
#[derive(Default)]
pub struct PublishGate {
    last: Option<Published>,
}

impl PublishGate {
    pub fn should_publish(
        &mut self,
        now: Duration,
        seq: u64,
        connected: bool,
        valid: bool,
    ) -> bool {
        let publish = match self.last {
            None => true,
            Some(last) => {
                last.seq != seq
                    || last.connected != connected
                    || last.valid != valid
                    || now.saturating_sub(last.at) >= HEARTBEAT
            }
        };
        if publish {
            self.last = Some(Published {
                seq,
                connected,
                valid,
                at: now,
            });
        }
        publish
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(secs: f64) -> Duration {
        Duration::from_secs_f64(secs)
    }

    #[test]
    fn backoff_doubles_to_cap_and_resets() {
        let mut backoff = Backoff::new(s(1.0), s(30.0));
        let delays: Vec<f64> = (0..7).map(|_| backoff.next_delay().as_secs_f64()).collect();
        assert_eq!(delays, vec![1.0, 2.0, 4.0, 8.0, 16.0, 30.0, 30.0]);
        backoff.reset();
        assert_eq!(backoff.next_delay(), s(1.0));
    }

    #[test]
    fn status_resend_follows_exponential_schedule_and_valid_frames_restart_it() {
        let mut resend = StatusResend::new(s(0.0));
        assert!(!resend.due(s(2.9)));
        assert!(resend.due(s(3.0)));
        assert!(!resend.due(s(8.9)));
        assert!(resend.due(s(9.0)));
        assert!(resend.due(s(21.0)));
        assert!(resend.due(s(45.0)));
        assert!(!resend.due(s(60.0)));
        assert!(resend.due(s(75.0)));
        resend.on_valid_frame(s(80.0));
        assert!(!resend.due(s(82.9)));
        assert!(resend.due(s(83.0)));
    }

    #[test]
    fn warnings_are_limited_per_category_and_report_suppressed_count() {
        let mut limiter = WarnLimiter::new(s(60.0));
        assert_eq!(
            limiter.warn(s(0.0), "frame", "bad"),
            Some("frame: bad".into())
        );
        assert_eq!(limiter.warn(s(10.0), "frame", "bad"), None);
        assert_eq!(limiter.warn(s(59.9), "frame", "bad"), None);
        assert_eq!(limiter.suppressed_total(), 2);
        assert_eq!(
            limiter.warn(s(60.0), "frame", "bad"),
            Some("frame: bad (2 similar suppressed)".into())
        );
        assert_eq!(
            limiter.warn(s(61.0), "connection", "down"),
            Some("connection: down".into())
        );
    }

    #[test]
    fn publish_gate_covers_new_frames_state_changes_and_heartbeat() {
        let mut gate = PublishGate::default();
        assert!(gate.should_publish(s(0.0), 0, false, false));
        assert!(!gate.should_publish(s(0.2), 0, false, false));
        assert!(gate.should_publish(s(0.4), 1, false, false), "new frame");
        assert!(
            gate.should_publish(s(0.6), 1, true, false),
            "connected changed"
        );
        assert!(gate.should_publish(s(0.8), 1, true, true), "valid changed");
        assert!(!gate.should_publish(s(1.0), 1, true, true));
        assert!(
            gate.should_publish(s(1.8), 1, true, true),
            "heartbeat after 1 s"
        );
    }
}
