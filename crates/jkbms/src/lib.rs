//! Read-only telemetry from a JK BMS over BLE: pack voltage and signed pack current, with freshness.
//! Protocol and policy are pure and testable; the BLE session is behind the default `ble` feature.
//! Protocol framing and offsets follow syssi/esphome-jk-bms (Apache-2.0).

pub mod policy;
pub mod protocol;
pub mod state;

#[cfg(feature = "ble")]
mod ble;

pub use protocol::{Command, Layout, Reading, Reject, build_read_command};
pub use state::{Counters, Snapshot, Telemetry};

#[cfg(feature = "ble")]
pub use ble::{Config, Reader};
