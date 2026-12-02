//! JK02 BLE protocol: request frames, notification reassembly and cell-info decoding.
//! Pure code with no BLE types, so it is testable without hardware.
//! Offsets and framing follow syssi/esphome-jk-bms (Apache-2.0).

use serde::{Deserialize, Serialize};
use std::fmt;

pub const FRAME_LEN: usize = 300;
const PREAMBLE: [u8; 4] = [0x55, 0xAA, 0xEB, 0x90];
const REQUEST_PREAMBLE: [u8; 4] = [0xAA, 0x55, 0x90, 0xEB];
const REQUEST_LEN: usize = 20;
const MAX_BUFFER: usize = 640;
const CELL_INFO_TYPE: u8 = 0x02;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    DeviceInfo,
    CellInfo,
}

impl Command {
    fn code(self) -> u8 {
        match self {
            Command::DeviceInfo => 0x97,
            Command::CellInfo => 0x96,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownCommand(pub u8);

impl TryFrom<u8> for Command {
    type Error = UnknownCommand;

    fn try_from(code: u8) -> Result<Self, Self::Error> {
        match code {
            0x97 => Ok(Command::DeviceInfo),
            0x96 => Ok(Command::CellInfo),
            other => Err(UnknownCommand(other)),
        }
    }
}

pub fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |sum, b| sum.wrapping_add(*b))
}

/// Read-only request. Only the two read commands can be expressed, so no write path exists.
pub fn build_read_command(command: Command) -> [u8; REQUEST_LEN] {
    let mut frame = [0u8; REQUEST_LEN];
    frame[..4].copy_from_slice(&REQUEST_PREAMBLE);
    frame[4] = command.code();
    frame[REQUEST_LEN - 1] = checksum(&frame[..REQUEST_LEN - 1]);
    frame
}

/// Splits notification fragments into checksum-valid 300-byte frames.
#[derive(Default)]
pub struct FrameAssembler {
    buffer: Vec<u8>,
}

impl FrameAssembler {
    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn push(&mut self, fragment: &[u8]) -> Vec<[u8; FRAME_LEN]> {
        self.buffer.extend_from_slice(fragment);
        let mut frames = Vec::new();
        loop {
            let Some(start) = find(&self.buffer, &PREAMBLE) else {
                let keep = self.buffer.len().min(PREAMBLE.len() - 1);
                self.buffer.drain(..self.buffer.len() - keep);
                break;
            };
            self.buffer.drain(..start);
            if self.buffer.len() < FRAME_LEN {
                break;
            }
            if checksum(&self.buffer[..FRAME_LEN - 1]) == self.buffer[FRAME_LEN - 1] {
                let mut frame = [0u8; FRAME_LEN];
                frame.copy_from_slice(&self.buffer[..FRAME_LEN]);
                frames.push(frame);
                self.buffer.drain(..FRAME_LEN);
            } else {
                self.buffer.drain(..1);
            }
        }
        if self.buffer.len() > MAX_BUFFER {
            self.buffer.clear();
        }
        frames
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Field offsets for one JK02 frame layout.
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layout {
    #[default]
    #[serde(rename = "JK02_32S")]
    Jk02_32S,
    #[serde(rename = "JK02_24S")]
    Jk02_24S,
}

impl Layout {
    pub fn name(self) -> &'static str {
        match self {
            Layout::Jk02_32S => "JK02_32S",
            Layout::Jk02_24S => "JK02_24S",
        }
    }

    fn voltage_offset(self) -> usize {
        match self {
            Layout::Jk02_32S => 150,
            Layout::Jk02_24S => 118,
        }
    }

    fn current_offset(self) -> usize {
        match self {
            Layout::Jk02_32S => 158,
            Layout::Jk02_24S => 126,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub frame_counter: u8,
    pub voltage_v: f64,
    /// Negative while discharging. The sign convention is not yet confirmed on hardware.
    pub current_a: f64,
}

impl Reading {
    pub fn output_current_a(&self) -> f64 {
        (-self.current_a).max(0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reject {
    Length(usize),
    Preamble,
    FrameType(u8),
    Checksum,
    Voltage(f64),
    Current(f64),
}

impl fmt::Display for Reject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reject::Length(len) => write!(f, "frame length {len}, expected {FRAME_LEN}"),
            Reject::Preamble => write!(f, "bad frame preamble"),
            Reject::FrameType(kind) => write!(f, "unsupported frame type 0x{kind:02X}"),
            Reject::Checksum => write!(f, "frame checksum mismatch"),
            Reject::Voltage(v) => write!(f, "pack voltage {v:.3} V outside 5-120 V"),
            Reject::Current(a) => write!(f, "pack current {a:.3} A outside ±1000 A"),
        }
    }
}

pub fn decode(frame: &[u8], layout: Layout) -> Result<Reading, Reject> {
    if frame.len() != FRAME_LEN {
        return Err(Reject::Length(frame.len()));
    }
    if frame[..4] != PREAMBLE {
        return Err(Reject::Preamble);
    }
    if frame[4] != CELL_INFO_TYPE {
        return Err(Reject::FrameType(frame[4]));
    }
    if checksum(&frame[..FRAME_LEN - 1]) != frame[FRAME_LEN - 1] {
        return Err(Reject::Checksum);
    }
    let v = layout.voltage_offset();
    let c = layout.current_offset();
    let voltage_v = u32::from_le_bytes(frame[v..v + 4].try_into().unwrap()) as f64 * 0.001;
    let current_a = i32::from_le_bytes(frame[c..c + 4].try_into().unwrap()) as f64 * 0.001;
    if !(5.0..=120.0).contains(&voltage_v) {
        return Err(Reject::Voltage(voltage_v));
    }
    if current_a.abs() > 1000.0 {
        return Err(Reject::Current(current_a));
    }
    Ok(Reading {
        frame_counter: frame[5],
        voltage_v,
        current_a,
    })
}

#[cfg(test)]
pub(crate) mod fixture {
    use super::*;

    /// A checksum-valid cell-info frame with the given voltage (mV) and current (mA) at the 32S offsets.
    pub fn cell_info(counter: u8, voltage_mv: u32, current_ma: i32) -> [u8; FRAME_LEN] {
        let mut frame = [0u8; FRAME_LEN];
        frame[..4].copy_from_slice(&PREAMBLE);
        frame[4] = CELL_INFO_TYPE;
        frame[5] = counter;
        frame[150..154].copy_from_slice(&voltage_mv.to_le_bytes());
        frame[158..162].copy_from_slice(&current_ma.to_le_bytes());
        frame[FRAME_LEN - 1] = checksum(&frame[..FRAME_LEN - 1]);
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::cell_info;
    use super::*;

    #[test]
    fn read_commands_have_preamble_and_checksum() {
        let status = build_read_command(Command::CellInfo);
        assert_eq!(&status[..5], &[0xAA, 0x55, 0x90, 0xEB, 0x96]);
        assert!(status[5..19].iter().all(|b| *b == 0));
        assert_eq!(status[19], 0x10);
        let info = build_read_command(Command::DeviceInfo);
        assert_eq!(info[4], 0x97);
        assert_eq!(info[19], 0x11);
    }

    #[test]
    fn only_the_two_read_commands_are_accepted() {
        assert_eq!(Command::try_from(0x96), Ok(Command::CellInfo));
        assert_eq!(Command::try_from(0x97), Ok(Command::DeviceInfo));
        for code in 0u8..=255 {
            if code != 0x96 && code != 0x97 {
                assert_eq!(Command::try_from(code), Err(UnknownCommand(code)));
            }
        }
    }

    #[test]
    fn reassembles_frames_split_at_every_boundary_after_a_false_preamble() {
        let frame = cell_info(7, 22_080, -5_000);
        let mut stream = vec![0x55, 0xAA, 0xEB, 0x90, 0x01, 0x02, 0x03, 0x04, 0x05];
        stream.extend_from_slice(&frame);
        for split in 0..=stream.len() {
            let mut assembler = FrameAssembler::default();
            let mut frames = assembler.push(&stream[..split]);
            frames.extend(assembler.push(&stream[split..]));
            assert_eq!(frames, vec![frame], "split at {split}");
        }
    }

    #[test]
    fn reassembles_byte_by_byte() {
        let frame = cell_info(1, 22_080, 0);
        let mut assembler = FrameAssembler::default();
        let mut frames = Vec::new();
        for byte in frame {
            frames.extend(assembler.push(&[byte]));
        }
        assert_eq!(frames, vec![frame]);
    }

    #[test]
    fn bad_checksum_is_dropped_and_stream_resynchronizes() {
        let mut bad = cell_info(1, 22_080, 0);
        bad[FRAME_LEN - 1] ^= 0xFF;
        let good = cell_info(2, 22_080, 0);
        let mut stream = bad.to_vec();
        stream.extend_from_slice(&good);
        let frames = FrameAssembler::default().push(&stream);
        assert_eq!(frames, vec![good]);
    }

    #[test]
    fn buffer_without_preamble_keeps_only_a_possible_partial_preamble() {
        let mut assembler = FrameAssembler::default();
        assert!(assembler.push(&vec![0u8; 700]).is_empty());
        assert_eq!(assembler.buffer, vec![0, 0, 0]);
        assembler.clear();
        assert!(assembler.push(&[0x55, 0xAA, 0xEB]).is_empty());
        assert_eq!(assembler.buffer, vec![0x55, 0xAA, 0xEB]);
        let rest = cell_info(3, 22_080, 0);
        let frames = assembler.push(&rest[3..]);
        assert_eq!(frames, vec![rest]);
    }

    #[test]
    fn decodes_32s_fixture_with_signed_current() {
        let reading = decode(&cell_info(9, 22_080, -5_000), Layout::Jk02_32S).unwrap();
        assert_eq!(reading.frame_counter, 9);
        assert!((reading.voltage_v - 22.08).abs() < 1e-9);
        assert!((reading.current_a + 5.0).abs() < 1e-9);
        assert!((reading.output_current_a() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn charging_current_gives_zero_output_current() {
        let reading = decode(&cell_info(0, 22_080, 3_000), Layout::Jk02_32S).unwrap();
        assert_eq!(reading.output_current_a(), 0.0);
    }

    #[test]
    fn the_24s_offsets_do_not_decode_the_32s_fixture() {
        assert_eq!(
            decode(&cell_info(0, 22_080, 0), Layout::Jk02_24S),
            Err(Reject::Voltage(0.0))
        );
    }

    #[test]
    fn voltage_limits_are_inclusive() {
        assert!(decode(&cell_info(0, 5_000, 0), Layout::Jk02_32S).is_ok());
        assert!(decode(&cell_info(0, 120_000, 0), Layout::Jk02_32S).is_ok());
        assert!(matches!(
            decode(&cell_info(0, 4_999, 0), Layout::Jk02_32S),
            Err(Reject::Voltage(_))
        ));
        assert!(matches!(
            decode(&cell_info(0, 120_001, 0), Layout::Jk02_32S),
            Err(Reject::Voltage(_))
        ));
    }

    #[test]
    fn current_limit_is_enforced() {
        assert!(decode(&cell_info(0, 22_080, 1_000_000), Layout::Jk02_32S).is_ok());
        assert!(matches!(
            decode(&cell_info(0, 22_080, -1_000_001), Layout::Jk02_32S),
            Err(Reject::Current(_))
        ));
    }

    #[test]
    fn structural_rejections() {
        let good = cell_info(0, 22_080, 0);
        assert_eq!(
            decode(&good[..299], Layout::Jk02_32S),
            Err(Reject::Length(299))
        );

        let mut preamble = good;
        preamble[0] = 0;
        assert_eq!(decode(&preamble, Layout::Jk02_32S), Err(Reject::Preamble));

        let mut kind = good;
        kind[4] = 0x01;
        kind[FRAME_LEN - 1] = checksum(&kind[..FRAME_LEN - 1]);
        assert_eq!(
            decode(&kind, Layout::Jk02_32S),
            Err(Reject::FrameType(0x01))
        );

        let mut sum = good;
        sum[FRAME_LEN - 1] ^= 1;
        assert_eq!(decode(&sum, Layout::Jk02_32S), Err(Reject::Checksum));
    }
}
