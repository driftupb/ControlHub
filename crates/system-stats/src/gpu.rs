use std::path::Path;

/// Jetson exposes GPU load (per-mille) under the devfreq/gpu node. Older and newer JetPack
/// releases use different locations, so the known ones are tried in order.
const LOAD_PATHS: [&str; 2] = [
    "/sys/devices/platform/gpu.0/load",
    "/sys/devices/platform/bus@0/17000000.gpu/load",
];

pub fn read_load() -> Option<f32> {
    LOAD_PATHS
        .iter()
        .find_map(|path| std::fs::read_to_string(Path::new(path)).ok())
        .and_then(|text| parse_load(&text))
}

fn parse_load(text: &str) -> Option<f32> {
    let per_mille: f32 = text.trim().parse().ok().filter(|v: &f32| v.is_finite())?;
    Some((per_mille / 10.0).clamp(0.0, 100.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_per_mille_to_percent() {
        assert_eq!(parse_load("535\n"), Some(53.5));
        assert_eq!(parse_load("1500"), Some(100.0));
        assert_eq!(parse_load("garbage"), None);
    }
}
