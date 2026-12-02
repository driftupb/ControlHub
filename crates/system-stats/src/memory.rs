use crate::Memory;

/// Uses `MemAvailable` so reclaimable cache does not count as used memory.
pub fn parse(text: &str) -> Option<Memory> {
    let field = |name: &str| -> Option<u64> {
        let line = text.lines().find(|line| line.starts_with(name))?;
        let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
        Some(kib * 1024)
    };
    let total_bytes = field("MemTotal:")?;
    let available = field("MemAvailable:")?.min(total_bytes);
    Some(Memory {
        total_bytes,
        used_bytes: total_bytes - available,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn used_excludes_available_memory() {
        let text = "MemTotal:       1000 kB\nMemFree:         100 kB\nMemAvailable:    400 kB\n";
        let memory = parse(text).unwrap();
        assert_eq!(memory.total_bytes, 1000 * 1024);
        assert_eq!(memory.used_bytes, 600 * 1024);
    }

    #[test]
    fn missing_fields_are_unavailable() {
        assert!(parse("MemTotal: 1000 kB\n").is_none());
    }
}
