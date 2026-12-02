//! BLE session (btleplug) and the connect/backoff loop. Only moves bytes; all JK02 logic lives in
//! `protocol`, all timing policy in `policy`.

use crate::policy::{Backoff, StatusResend, WarnLimiter};
use crate::protocol::{self, Command, FrameAssembler, Layout};
use crate::state::{Latest, Shared, Snapshot, Telemetry, boot_id, telemetry};
use btleplug::api::{
    BDAddr, Central, CharPropFlags, Characteristic, Manager as _, Peripheral as _, ScanFilter,
    WriteType,
};
use btleplug::platform::{Manager, Peripheral};
use futures_util::StreamExt;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::watch;
use uuid::Uuid;

const SERVICE: Uuid = Uuid::from_u128(0x0000ffe0_0000_1000_8000_00805f9b34fb);
const CHAR_FFE1: Uuid = Uuid::from_u128(0x0000ffe1_0000_1000_8000_00805f9b34fb);
const CHAR_FFE2: Uuid = Uuid::from_u128(0x0000ffe2_0000_1000_8000_00805f9b34fb);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const POST_CONNECT_DELAY: Duration = Duration::from_millis(250);
const MONITOR_TICK: Duration = Duration::from_millis(250);
const HEALTHY_SESSION: Duration = Duration::from_secs(30);
const STALE_DEFAULT: Duration = Duration::from_secs(3);
const WARN_INTERVAL: Duration = Duration::from_secs(60);
const SCAN_TIME: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub enabled: bool,
    pub address: String,
    pub layout: Layout,
    pub stale_timeout_s: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            address: "C8:47:80:27:99:40".into(),
            layout: Layout::Jk02_32S,
            stale_timeout_s: STALE_DEFAULT.as_secs_f64(),
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        if self.enabled {
            BDAddr::from_str(&self.address)
                .map_err(|_| "BMS address must look like AA:BB:CC:DD:EE:FF".to_string())?;
        }
        if !self.stale_timeout_s.is_finite() || !(0.5..=60.0).contains(&self.stale_timeout_s) {
            return Err("BMS stale timeout must be between 0.5 and 60 seconds".into());
        }
        Ok(())
    }
}

/// Owns the reader thread. Dropping the handle does not stop it; call `stop`.
pub struct Reader {
    shared: Arc<Mutex<Shared>>,
    stop: watch::Sender<bool>,
    thread: Option<std::thread::JoinHandle<()>>,
    started: Instant,
    stale: Duration,
    boot_id: &'static str,
}

impl Drop for Reader {
    fn drop(&mut self) {
        let _ = self.stop.send(true);
    }
}

impl Reader {
    pub fn spawn(config: Config) -> Result<Self, String> {
        config.validate()?;
        let address = BDAddr::from_str(&config.address).map_err(|e| e.to_string())?;
        let shared = Arc::new(Mutex::new(Shared::new("Starting")));
        let (stop, stop_rx) = watch::channel(false);
        let started = Instant::now();
        let stale = Duration::from_secs_f64(config.stale_timeout_s);
        let thread_shared = shared.clone();
        let thread = std::thread::Builder::new()
            .name("jkbms-ble".into())
            .spawn(move || {
                let runtime = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime,
                    Err(error) => {
                        thread_shared.lock().unwrap().detail =
                            format!("Bluetooth runtime failed: {error}");
                        return;
                    }
                };
                runtime.block_on(run(
                    address,
                    config.layout,
                    stale,
                    thread_shared,
                    stop_rx,
                    started,
                ));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            shared,
            stop,
            thread: Some(thread),
            started,
            stale,
            boot_id: boot_id(),
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        let now = self.started.elapsed();
        let shared = self.shared.lock().unwrap();
        Snapshot {
            telemetry: telemetry(&shared, now, self.stale, self.boot_id),
            counters: shared.counters.clone(),
            frame_seq: shared.frame_seq,
        }
    }

    pub fn telemetry(&self) -> Telemetry {
        self.snapshot().telemetry
    }

    pub fn stop(mut self) {
        let _ = self.stop.send(true);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Gatt {
    notify: Characteristic,
    write: Characteristic,
}

fn select_characteristics(chars: &[Characteristic]) -> Option<Gatt> {
    let notify = chars
        .iter()
        .find(|c| c.uuid == CHAR_FFE1 && c.properties.contains(CharPropFlags::NOTIFY))?
        .clone();
    let write = chars
        .iter()
        .find(|c| {
            c.uuid == CHAR_FFE1
                && c.properties
                    .intersects(CharPropFlags::WRITE | CharPropFlags::WRITE_WITHOUT_RESPONSE)
        })
        .or_else(|| {
            chars
                .iter()
                .find(|c| c.uuid == CHAR_FFE2 && c.properties.contains(CharPropFlags::WRITE))
        })?
        .clone();
    Some(Gatt { notify, write })
}

async fn stop_requested(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|stopping| *stopping).await;
}

enum SessionEnd {
    Stopped,
    Disconnected,
}

async fn run(
    address: BDAddr,
    layout: Layout,
    stale: Duration,
    shared: Arc<Mutex<Shared>>,
    mut stop: watch::Receiver<bool>,
    started: Instant,
) {
    let mut backoff = Backoff::new(Duration::from_secs(1), Duration::from_secs(30));
    let mut warnings = WarnLimiter::new(WARN_INTERVAL);
    let now = || started.elapsed();
    loop {
        if *stop.borrow() {
            break;
        }
        shared.lock().unwrap().counters.connection_attempts += 1;
        let attempt = session(
            address,
            layout,
            stale,
            &shared,
            &mut stop,
            &mut backoff,
            &mut warnings,
            started,
        )
        .await;
        {
            let mut s = shared.lock().unwrap();
            s.connected = false;
        }
        let delay = match attempt {
            Ok(SessionEnd::Stopped) => break,
            Ok(SessionEnd::Disconnected) => {
                shared.lock().unwrap().detail = "Bluetooth disconnected; reconnecting".into();
                backoff.reset();
                Duration::from_secs(1)
            }
            Err(error) => {
                let message = error.to_string();
                if let Some(line) = warnings.warn(now(), "connection", &message) {
                    eprintln!("jkbms warning: {line}");
                }
                {
                    let mut s = shared.lock().unwrap();
                    s.counters.connection_failures += 1;
                    s.detail = format!("Bluetooth unavailable: {message}");
                    s.counters.warnings_suppressed_total = warnings.suppressed_total();
                }
                backoff.next_delay()
            }
        };
        shared.lock().unwrap().counters.next_reconnect_delay_s = backoff.current().as_secs_f64();
        if *stop.borrow() {
            break;
        }
        tokio::select! {
            _ = tokio::time::sleep(delay) => {}
            _ = stop_requested(&mut stop) => break,
        }
    }
    shared.lock().unwrap().detail = "Stopped".into();
}

#[derive(Debug)]
struct SessionError(String);

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn fail(context: &str, error: impl std::fmt::Display) -> SessionError {
    SessionError(format!("{context}: {error}"))
}

#[allow(clippy::too_many_arguments)]
async fn session(
    address: BDAddr,
    layout: Layout,
    stale: Duration,
    shared: &Arc<Mutex<Shared>>,
    stop: &mut watch::Receiver<bool>,
    backoff: &mut Backoff,
    warnings: &mut WarnLimiter,
    started: Instant,
) -> Result<SessionEnd, SessionError> {
    shared.lock().unwrap().detail = "Connecting".into();
    let peripheral = tokio::select! {
        _ = stop_requested(stop) => return Ok(SessionEnd::Stopped),
        found = find_peripheral(address) => found?,
    };
    let connect = tokio::select! {
        _ = stop_requested(stop) => {
            let _ = peripheral.disconnect().await;
            return Ok(SessionEnd::Stopped);
        }
        connected = tokio::time::timeout(CONNECT_TIMEOUT, peripheral.connect()) => connected,
    };
    match connect {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            let _ = peripheral.disconnect().await;
            return Err(fail("connect", error));
        }
        Err(_) => {
            let _ = peripheral.disconnect().await;
            return Err(SessionError("connect timed out".into()));
        }
    }

    let result = async {
        peripheral
            .discover_services()
            .await
            .map_err(|e| fail("service discovery", e))?;
        let services = peripheral.services();
        let service = services
            .iter()
            .find(|s| s.uuid == SERVICE)
            .ok_or_else(|| SessionError("service FFE0 not found".into()))?;
        let characteristics: Vec<Characteristic> = service.characteristics.iter().cloned().collect();
        let gatt = select_characteristics(&characteristics)
            .ok_or_else(|| SessionError("FFE1 notify or FFE1/FFE2 write not found".into()))?;

        let mut notifications = peripheral
            .notifications()
            .await
            .map_err(|e| fail("notifications", e))?;
        peripheral
            .subscribe(&gatt.notify)
            .await
            .map_err(|e| fail("subscribe", e))?;

        let write_type = if gatt.write.properties.contains(CharPropFlags::WRITE_WITHOUT_RESPONSE) {
            WriteType::WithoutResponse
        } else {
            WriteType::WithResponse
        };
        let mut assembler = FrameAssembler::default();
        let mut resend = StatusResend::new(started.elapsed());
        peripheral
            .write(
                &gatt.write,
                &protocol::build_read_command(Command::DeviceInfo),
                write_type,
            )
            .await
            .map_err(|e| fail("write", e))?;
        tokio::time::sleep(POST_CONNECT_DELAY).await;
        peripheral
            .write(
                &gatt.write,
                &protocol::build_read_command(Command::CellInfo),
                write_type,
            )
            .await
            .map_err(|e| fail("write", e))?;

        {
            let mut s = shared.lock().unwrap();
            s.connected = true;
            s.detail = "Connected; waiting for a checksum-valid JK02 frame".into();
        }
        let connected_at = Instant::now();
        let mut monitor = tokio::time::interval(MONITOR_TICK);

        loop {
            tokio::select! {
                _ = stop_requested(stop) => return Ok(SessionEnd::Stopped),
                note = notifications.next() => {
                    let Some(note) = note else { return Ok(SessionEnd::Disconnected) };
                    if note.uuid != gatt.notify.uuid {
                        continue;
                    }
                    for frame in assembler.push(&note.value) {
                        match protocol::decode(&frame, layout) {
                            Ok(reading) => {
                                let received = started.elapsed();
                                backoff.reset();
                                resend.on_valid_frame(received);
                                let mut s = shared.lock().unwrap();
                                s.latest = Some(Latest { reading, received_at: received });
                                s.frame_seq += 1;
                                s.counters.valid_frames += 1;
                                s.counters.next_reconnect_delay_s = backoff.current().as_secs_f64();
                                s.detail = "Receiving JK02 frames".into();
                            }
                            Err(reject) => {
                                let now = started.elapsed();
                                let mut s = shared.lock().unwrap();
                                s.counters.rejected_frames += 1;
                                if let Some(line) = warnings.warn(now, "frame", &reject.to_string()) {
                                    eprintln!("jkbms warning: {line}");
                                }
                                s.counters.warnings_suppressed_total = warnings.suppressed_total();
                            }
                        }
                    }
                }
                _ = monitor.tick() => {
                    if connected_at.elapsed() >= HEALTHY_SESSION {
                        backoff.reset();
                    }
                    let now = started.elapsed();
                    let quiet = {
                        let s = shared.lock().unwrap();
                        s.latest.is_none_or(|l| now.saturating_sub(l.received_at) > stale)
                    };
                    if quiet && resend.due(now) {
                        peripheral
                            .write(
                                &gatt.write,
                                &protocol::build_read_command(Command::CellInfo),
                                write_type,
                            )
                            .await
                            .map_err(|e| fail("status request", e))?;
                    }
                    if !peripheral.is_connected().await.unwrap_or(false) {
                        return Ok(SessionEnd::Disconnected);
                    }
                }
            }
        }
    }
    .await;

    let _ = peripheral.disconnect().await;
    result
}

async fn find_peripheral(address: BDAddr) -> Result<Peripheral, SessionError> {
    let manager = Manager::new()
        .await
        .map_err(|e| fail("Bluetooth manager", e))?;
    let adapter = manager
        .adapters()
        .await
        .map_err(|e| fail("adapters", e))?
        .into_iter()
        .next()
        .ok_or_else(|| SessionError("no Bluetooth adapter".into()))?;
    adapter
        .start_scan(ScanFilter::default())
        .await
        .map_err(|e| fail("scan", e))?;
    let found = tokio::time::timeout(SCAN_TIME, async {
        loop {
            for peripheral in adapter.peripherals().await.unwrap_or_default() {
                let matches = peripheral
                    .properties()
                    .await
                    .ok()
                    .flatten()
                    .is_some_and(|p| p.address == address);
                if matches {
                    return peripheral;
                }
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    })
    .await;
    let _ = adapter.stop_scan().await;
    found.map_err(|_| SessionError(format!("{address} not found")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_config_is_rejected_before_any_bluetooth_work() {
        let config = Config {
            enabled: true,
            address: "nonsense".into(),
            ..Config::default()
        };
        assert!(Reader::spawn(config).is_err());
    }

    #[test]
    fn stop_interrupts_a_session_that_has_not_connected_yet() {
        let config = Config {
            enabled: true,
            ..Config::default()
        };
        let reader = Reader::spawn(config).expect("valid config");
        std::thread::sleep(Duration::from_millis(50));
        let started = Instant::now();
        reader.stop();
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn snapshot_before_any_frame_reports_no_live_numbers() {
        let config = Config {
            enabled: true,
            ..Config::default()
        };
        let reader = Reader::spawn(config).expect("valid config");
        let snapshot = reader.snapshot();
        assert!(!snapshot.telemetry.data_valid);
        assert_eq!(snapshot.telemetry.voltage_v, None);
        reader.stop();
    }
}
