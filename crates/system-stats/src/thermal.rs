use crate::Config;
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    #[default]
    Normal,
    Warm,
    Hot,
    Critical,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ThermalZone {
    pub name: String,
    pub label: String,
    pub celsius: f32,
    pub level: Level,
}

/// Reads every `thermal_zone<N>` under `root`, ordered by N. Zones that cannot be parsed are skipped.
pub fn read_zones(root: &Path, config: &Config) -> Vec<ThermalZone> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut zones: Vec<(u32, ThermalZone)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let index: u32 = entry
                .file_name()
                .to_string_lossy()
                .strip_prefix("thermal_zone")?
                .parse()
                .ok()?;
            let path = entry.path();
            let kind = std::fs::read_to_string(path.join("type")).ok()?;
            let millidegrees: f32 = std::fs::read_to_string(path.join("temp"))
                .ok()?
                .trim()
                .parse()
                .ok()?;
            let celsius = millidegrees / 1000.0;
            if !celsius.is_finite() {
                return None;
            }
            let name = kind.trim().to_string();
            let zone = ThermalZone {
                label: label(&name),
                level: config.level(celsius),
                celsius,
                name,
            };
            Some((index, zone))
        })
        .collect();
    zones.sort_by_key(|(index, _)| *index);
    zones.into_iter().map(|(_, zone)| zone).collect()
}

/// Friendly names for the zones Jetson boards report.
pub fn label(name: &str) -> String {
    match name {
        "CPU-therm" | "cpu-thermal" => "CPU".into(),
        "GPU-therm" | "gpu-thermal" => "GPU".into(),
        "SOC-therm" | "soc0-thermal" | "soc1-thermal" | "soc2-thermal" => "SoC".into(),
        "tj-therm" | "tj-thermal" => "Junction (Tj)".into(),
        "cv0-thermal" | "cv1-thermal" | "cv2-thermal" => "CV engine".into(),
        "AO-therm" => "Always-on".into(),
        "PMIC-Die" => "PMIC".into(),
        "thermal-fan-est" => "Fan estimate".into(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_jetson_zones() {
        assert_eq!(label("CPU-therm"), "CPU");
        assert_eq!(label("tj-therm"), "Junction (Tj)");
        assert_eq!(label("tj-thermal"), "Junction (Tj)");
        assert_eq!(label("soc1-thermal"), "SoC");
        assert_eq!(label("custom"), "custom");
    }

    #[test]
    fn reads_sorted_zones_and_skips_broken_ones() {
        let dir = tempfile::tempdir().unwrap();
        let zone = |index: usize, kind: &str, temp: &str| {
            let path = dir.path().join(format!("thermal_zone{index}"));
            std::fs::create_dir(&path).unwrap();
            std::fs::write(path.join("type"), format!("{kind}\n")).unwrap();
            std::fs::write(path.join("temp"), temp).unwrap();
        };
        zone(10, "tj-therm", "88500\n");
        zone(2, "CPU-therm", "72000\n");
        zone(3, "broken", "not-a-number\n");
        std::fs::create_dir(dir.path().join("cooling_device0")).unwrap();

        let zones = read_zones(dir.path(), &Config::default());
        let names: Vec<&str> = zones.iter().map(|z| z.name.as_str()).collect();
        assert_eq!(names, ["CPU-therm", "tj-therm"]);
        assert_eq!(zones[0].celsius, 72.0);
        assert_eq!(zones[0].level, Level::Normal);
        assert_eq!(zones[1].level, Level::Hot);
    }

    #[test]
    fn missing_root_yields_no_zones() {
        let zones = read_zones(Path::new("/definitely/not/here"), &Config::default());
        assert!(zones.is_empty());
    }
}
