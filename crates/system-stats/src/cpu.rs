/// Aggregate CPU jiffies from the first `cpu` line of `/proc/stat`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ticks {
    pub idle: u64,
    pub total: u64,
}

pub fn parse_ticks(text: &str) -> Option<Ticks> {
    let line = text.lines().find(|line| line.starts_with("cpu "))?;
    let values: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .map(|field| field.parse().ok())
        .collect::<Option<_>>()?;
    if values.len() < 4 {
        return None;
    }
    // idle + iowait are both time the CPU is not running work.
    let idle = values[3] + values.get(4).copied().unwrap_or(0);
    Some(Ticks {
        idle,
        total: values.iter().sum(),
    })
}

pub fn usage_percent(previous: Ticks, current: Ticks) -> Option<f32> {
    let total = current.total.checked_sub(previous.total)?;
    let idle = current.idle.checked_sub(previous.idle)?;
    if total == 0 {
        return None;
    }
    Some(((total - idle) as f32 / total as f32 * 100.0).clamp(0.0, 100.0))
}

pub fn parse_uptime(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAT_A: &str = "cpu  100 0 100 700 100 0 0 0 0 0\ncpu0 50 0 50 350 50 0 0 0 0 0\n";
    const STAT_B: &str = "cpu  200 0 200 800 100 0 0 0 0 0\ncpu0 100 0 100 400 50 0 0 0 0 0\n";

    #[test]
    fn computes_usage_from_deltas() {
        let a = parse_ticks(STAT_A).unwrap();
        let b = parse_ticks(STAT_B).unwrap();
        // 300 jiffies elapsed in total, 100 of them idle (idle includes iowait): 200 busy.
        let usage = usage_percent(a, b).unwrap();
        assert!((usage - 66.666_67).abs() < 0.001);
    }

    #[test]
    fn no_elapsed_time_is_unavailable() {
        let a = parse_ticks(STAT_A).unwrap();
        assert_eq!(usage_percent(a, a), None);
    }

    #[test]
    fn rejects_malformed_stat() {
        assert_eq!(parse_ticks("cpu  1 x 3 4\n"), None);
        assert_eq!(parse_ticks("intr 1 2 3\n"), None);
    }

    #[test]
    fn parses_uptime_seconds() {
        assert_eq!(parse_uptime("12345.67 9000.12\n"), Some(12345.67));
    }
}
