use crate::DiskIo;

const SECTOR_BYTES: u64 = 512;

/// Totals across whole physical disks. Partitions, loop and ram devices are skipped so that
/// every byte is counted once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counters {
    pub read_bytes: u64,
    pub write_bytes: u64,
}

pub fn parse_counters(text: &str) -> Option<Counters> {
    let mut counters = Counters {
        read_bytes: 0,
        write_bytes: 0,
    };
    let mut any = false;
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 10 || !is_whole_disk(fields[2]) {
            continue;
        }
        let sectors_read: u64 = fields[5].parse().ok()?;
        let sectors_written: u64 = fields[9].parse().ok()?;
        counters.read_bytes += sectors_read * SECTOR_BYTES;
        counters.write_bytes += sectors_written * SECTOR_BYTES;
        any = true;
    }
    any.then_some(counters)
}

fn is_whole_disk(name: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if let Some(rest) = name.strip_prefix("nvme") {
        return rest
            .split_once('n')
            .is_some_and(|(controller, namespace)| digits(controller) && digits(namespace));
    }
    if let Some(rest) = name.strip_prefix("mmcblk") {
        return digits(rest);
    }
    ["sd", "hd", "vd", "xvd"].iter().any(|prefix| {
        name.strip_prefix(prefix)
            .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_lowercase()))
    })
}

pub fn rate(previous: Counters, current: Counters, elapsed_s: f64) -> Option<DiskIo> {
    if elapsed_s <= 0.0 {
        return None;
    }
    let read = current.read_bytes.checked_sub(previous.read_bytes)?;
    let write = current.write_bytes.checked_sub(previous.write_bytes)?;
    Some(DiskIo {
        read_bytes_per_s: read as f64 / elapsed_s,
        write_bytes_per_s: write as f64 / elapsed_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATS: &str = "\
   8       0 sda 10 0 100 0 5 0 50 0 0 0 0
   8       1 sda1 10 0 100 0 5 0 50 0 0 0 0
 259       0 nvme0n1 1 0 8 0 1 0 16 0 0 0 0
 259       1 nvme0n1p1 1 0 8 0 1 0 16 0 0 0 0
   7       0 loop0 1 0 1000 0 0 0 0 0 0 0 0
";

    #[test]
    fn counts_whole_disks_only() {
        let counters = parse_counters(STATS).unwrap();
        assert_eq!(counters.read_bytes, (100 + 8) * SECTOR_BYTES);
        assert_eq!(counters.write_bytes, (50 + 16) * SECTOR_BYTES);
    }

    #[test]
    fn rate_is_bytes_per_second() {
        let before = Counters {
            read_bytes: 1000,
            write_bytes: 0,
        };
        let now = Counters {
            read_bytes: 3000,
            write_bytes: 500,
        };
        let io = rate(before, now, 2.0).unwrap();
        assert_eq!(io.read_bytes_per_s, 1000.0);
        assert_eq!(io.write_bytes_per_s, 250.0);
    }
}
