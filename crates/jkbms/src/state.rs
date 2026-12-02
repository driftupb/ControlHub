//! Shared reader state and the telemetry snapshot exposed to consumers.

use crate::protocol::Reading;
use serde::Serialize;
use std::sync::OnceLock;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Latest {
    pub reading: Reading,
    pub received_at: Duration,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Counters {
    pub connection_attempts: u64,
    pub connection_failures: u64,
    pub rejected_frames: u64,
    pub valid_frames: u64,
    pub next_reconnect_delay_s: f64,
    pub warnings_suppressed_total: u64,
}

#[derive(Debug, Default)]
pub struct Shared {
    pub connected: bool,
    pub detail: String,
    pub latest: Option<Latest>,
    pub frame_seq: u64,
    pub counters: Counters,
}

impl Shared {
    pub fn new(detail: &str) -> Self {
        Self {
            detail: detail.into(),
            ..Self::default()
        }
    }
}

/// Field names follow the ROS BatteryTelemetry message. Numeric values are `None` when stale or
/// never received, so an old reading never looks live.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Telemetry {
    pub boot_id: String,
    pub connected: bool,
    pub data_valid: bool,
    pub frame_counter: u8,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    pub output_current_a: Option<f64>,
    pub telemetry_age_s: Option<f64>,
    pub observation_monotonic_ns: u64,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Snapshot {
    pub telemetry: Telemetry,
    pub counters: Counters,
    pub frame_seq: u64,
}

/// Random per process, matching the ROS producer_boot_id.
pub fn boot_id() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| uuid::Uuid::new_v4().to_string())
}

pub fn telemetry(shared: &Shared, now: Duration, stale: Duration, boot_id: &str) -> Telemetry {
    let age = shared.latest.map(|l| now.saturating_sub(l.received_at));
    let valid = age.is_some_and(|a| a <= stale);
    let reading = shared.latest.filter(|_| valid).map(|l| l.reading);
    Telemetry {
        boot_id: boot_id.into(),
        connected: shared.connected,
        data_valid: valid,
        frame_counter: reading.map_or(0, |r| r.frame_counter),
        voltage_v: reading.map(|r| r.voltage_v),
        current_a: reading.map(|r| r.current_a),
        output_current_a: reading.map(|r| r.output_current_a()),
        telemetry_age_s: age.map(|a| a.as_secs_f64()),
        observation_monotonic_ns: shared.latest.map_or(0, |l| l.received_at.as_nanos() as u64),
        detail: shared.detail.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(secs: f64) -> Duration {
        Duration::from_secs_f64(secs)
    }

    fn with_frame(received: f64) -> Shared {
        let mut shared = Shared::new("ok");
        shared.latest = Some(Latest {
            reading: Reading {
                frame_counter: 4,
                voltage_v: 22.08,
                current_a: -5.0,
            },
            received_at: s(received),
        });
        shared
    }

    #[test]
    fn no_frame_yet_is_invalid_with_no_numbers() {
        let t = telemetry(&Shared::new("waiting"), s(10.0), s(3.0), "id");
        assert!(!t.data_valid);
        assert_eq!(t.voltage_v, None);
        assert_eq!(t.telemetry_age_s, None);
        assert_eq!(t.observation_monotonic_ns, 0);
        assert_eq!(t.frame_counter, 0);
    }

    #[test]
    fn fresh_frame_is_live_and_stale_frame_clears_numbers_but_keeps_age() {
        let shared = with_frame(10.0);
        let live = telemetry(&shared, s(12.0), s(3.0), "id");
        assert!(live.data_valid);
        assert_eq!(live.voltage_v, Some(22.08));
        assert_eq!(live.output_current_a, Some(5.0));
        assert_eq!(live.frame_counter, 4);
        assert_eq!(live.telemetry_age_s, Some(2.0));

        let stale = telemetry(&shared, s(13.5), s(3.0), "id");
        assert!(!stale.data_valid);
        assert_eq!(stale.voltage_v, None);
        assert_eq!(stale.current_a, None);
        assert_eq!(stale.output_current_a, None);
        assert_eq!(stale.frame_counter, 0);
        assert_eq!(stale.telemetry_age_s, Some(3.5));
    }
}
