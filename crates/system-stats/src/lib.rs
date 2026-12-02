//! Host CPU, GPU, memory, storage, disk throughput and thermal readings from Linux procfs and sysfs.
//! Every reading is optional: a missing source is reported as unavailable instead of failing the sample.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Instant;

mod cpu;
mod disk;
mod gpu;
mod memory;
mod storage;
mod thermal;

pub use thermal::{Level, ThermalZone};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub warm_c: f32,
    pub hot_c: f32,
    pub critical_c: f32,
    pub storage_mounts: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            warm_c: 75.0,
            hot_c: 85.0,
            critical_c: 95.0,
            storage_mounts: vec!["/".into()],
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        let temperatures = [self.warm_c, self.hot_c, self.critical_c];
        if temperatures.iter().any(|t| !t.is_finite()) {
            return Err("system temperature thresholds must be finite".into());
        }
        if !(self.warm_c < self.hot_c && self.hot_c < self.critical_c) {
            return Err("system temperature thresholds must satisfy warm < hot < critical".into());
        }
        if self
            .storage_mounts
            .iter()
            .any(|mount| !mount.starts_with('/'))
        {
            return Err("system storage mounts must be absolute paths".into());
        }
        Ok(())
    }

    pub fn level(&self, celsius: f32) -> Level {
        if celsius >= self.critical_c {
            Level::Critical
        } else if celsius >= self.hot_c {
            Level::Hot
        } else if celsius >= self.warm_c {
            Level::Warm
        } else {
            Level::Normal
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct CpuStats {
    pub usage_percent: Option<f32>,
    pub cores: usize,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct GpuStats {
    pub load_percent: Option<f32>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Memory {
    pub total_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Storage {
    pub mount: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct DiskIo {
    pub read_bytes_per_s: f64,
    pub write_bytes_per_s: f64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SystemData {
    pub cpu: CpuStats,
    pub gpu: GpuStats,
    pub memory: Option<Memory>,
    pub storage: Vec<Storage>,
    pub disk_io: Option<DiskIo>,
    pub thermal: Vec<ThermalZone>,
    pub uptime_s: Option<f64>,
}

/// Keeps the previous counters that rate-based readings (CPU %, disk bytes/s) are computed from.
#[derive(Default)]
pub struct Sampler {
    cpu: Option<cpu::Ticks>,
    disk: Option<(disk::Counters, Instant)>,
}

impl Sampler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sample(&mut self, config: &Config) -> SystemData {
        let cpu_ticks = std::fs::read_to_string("/proc/stat")
            .ok()
            .and_then(|text| cpu::parse_ticks(&text));
        let usage_percent = match (self.cpu, cpu_ticks) {
            (Some(previous), Some(current)) => cpu::usage_percent(previous, current),
            _ => None,
        };
        self.cpu = cpu_ticks;

        let disk_counters = std::fs::read_to_string("/proc/diskstats")
            .ok()
            .and_then(|text| disk::parse_counters(&text));
        let now = Instant::now();
        let disk_io = match (self.disk, disk_counters) {
            (Some((previous, at)), Some(current)) => {
                disk::rate(previous, current, now.duration_since(at).as_secs_f64())
            }
            _ => None,
        };
        self.disk = disk_counters.map(|counters| (counters, now));

        SystemData {
            cpu: CpuStats {
                usage_percent,
                cores: std::thread::available_parallelism().map_or(0, |n| n.get()),
            },
            gpu: GpuStats {
                load_percent: gpu::read_load(),
            },
            memory: std::fs::read_to_string("/proc/meminfo")
                .ok()
                .and_then(|text| memory::parse(&text)),
            storage: storage::read(&config.storage_mounts),
            disk_io,
            thermal: thermal::read_zones(Path::new("/sys/class/thermal"), config),
            uptime_s: std::fs::read_to_string("/proc/uptime")
                .ok()
                .and_then(|text| cpu::parse_uptime(&text)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid_and_classifies_levels() {
        let config = Config::default();
        assert!(config.validate().is_ok());
        assert_eq!(config.level(60.0), Level::Normal);
        assert_eq!(config.level(75.0), Level::Warm);
        assert_eq!(config.level(85.0), Level::Hot);
        assert_eq!(config.level(95.0), Level::Critical);
    }

    #[test]
    fn rejects_unordered_thresholds_and_relative_mounts() {
        let unordered = Config {
            hot_c: 70.0,
            ..Config::default()
        };
        assert!(unordered.validate().is_err());
        let relative = Config {
            storage_mounts: vec!["data".into()],
            ..Config::default()
        };
        assert!(relative.validate().is_err());
    }

    #[test]
    fn sample_reports_memory_and_storage_on_linux() {
        let mut sampler = Sampler::new();
        let data = sampler.sample(&Config::default());
        if cfg!(target_os = "linux") {
            assert!(data.memory.is_some());
            assert_eq!(data.storage.len(), 1);
        }
        assert!(data.cpu.cores >= 1);
    }
}
