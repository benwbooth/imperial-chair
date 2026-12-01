//! Rongtai Standard BLE (`RTMSG` / `RT8801A`) framing, CRC-16/CCITT-FALSE, and stream reassembly.
//!
//! Warranty-safety invariant:
//! - Only `0x2001` (runtime control & status poll), `0x2003` (read-only board versions),
//!   and `0x5106` (read-only hardware info) frames can be constructed.
//! - Firmware upgrade (`0x60xx`), flash program writes (`0x0241`/`0x0242`/`0x0243`), and
//!   the Jieli OTA/audio GATT service (`0000ae00`) are explicitly forbidden.

pub const SERVICE_UUID: &str = "0000fff0-0000-1000-8000-00805f9b34fb";
pub const WRITE_CHAR_UUID: &str = "0000fff1-0000-1000-8000-00805f9b34fb";
pub const NOTIFY_CHAR_UUID: &str = "0734594a-a8e7-4b1a-a6b1-cd5243059a57";
pub const FORBIDDEN_OTA_SERVICE_UUID: &str = "0000ae00-0000-1000-8000-00805f9b34fb";
pub const MANUFACTURER_COMPANY_ID: u16 = 0x05D6;
pub const MANUFACTURER_MAGIC: &[u8] = b"RTMSG";

pub const HEADER: [u8; 2] = [0x55, 0xAA];
pub const TARGET_MAIN: u8 = 0x01;
pub const LOCAL_BLE: u8 = 0x03;

/// Standard runtime control & 128-byte live telemetry poll (`{0x20, 0x01}`).
pub const CMD_STANDARD: [u8; 2] = [0x20, 0x01];
/// Read-only subsystem firmware version query (`{0x20, 0x03}`).
pub const CMD_ALL_VERSIONS: [u8; 2] = [0x20, 0x03];
/// Read-only hardware model / region base info query (`{0x51, 0x06}`).
pub const CMD_BASE_INFO: [u8; 2] = [0x51, 0x06];

/// Compute CRC-16/CCITT-FALSE (`init = 0xFFFF`, `poly = 0x1021`), matching `CrcUtil.crc_16_CCITT_False`.
pub fn crc16_ccitt_false(bytes: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in bytes {
        for i in 0..8 {
            let bit = ((b >> (7 - i)) & 1) == 1;
            let c15 = ((crc >> 15) & 1) == 1;
            crc <<= 1;
            if bit ^ c15 {
                crc ^= 0x1021;
            }
        }
    }
    crc
}

/// Warranty-safety allowlist for outgoing frame command IDs.
pub fn is_warranty_safe_cmd(cmd: [u8; 2]) -> bool {
    matches!(cmd, CMD_STANDARD | CMD_ALL_VERSIONS | CMD_BASE_INFO)
}

/// Build a framed packet `[0x55, 0xAA, target, local, seq, cmd_lo, cmd_hi, len_lo, len_hi, payload..., crc_lo, crc_hi]`.
fn build_frame(target: u8, seq: u8, cmd: [u8; 2], payload: &[u8]) -> Vec<u8> {
    assert!(
        is_warranty_safe_cmd(cmd),
        "Refusing to build non-allowlisted command {:02X}{:02X}",
        cmd[0],
        cmd[1]
    );
    let seq = if seq == 0 { 1 } else { seq };
    let len = payload.len() as u16;
    let mut buf = Vec::with_capacity(9 + payload.len() + 2);
    buf.extend_from_slice(&HEADER);
    buf.push(target);
    buf.push(LOCAL_BLE);
    buf.push(seq);
    buf.push(cmd[1]);
    buf.push(cmd[0]);
    buf.push((len & 0xFF) as u8);
    buf.push(((len >> 8) & 0xFF) as u8);
    buf.extend_from_slice(payload);
    let crc = crc16_ccitt_false(&buf);
    buf.push((crc & 0xFF) as u8);
    buf.push(((crc >> 8) & 0xFF) as u8);
    buf
}

/// Build a read-only `0x2001` status poll (zero payload — never modifies chair state).
pub fn build_status_poll(seq: u8) -> Vec<u8> {
    build_frame(TARGET_MAIN, seq, CMD_STANDARD, &[])
}

/// Build a read-only `0x2003` subsystem version query.
pub fn build_version_query(seq: u8) -> Vec<u8> {
    build_frame(TARGET_MAIN, seq, CMD_ALL_VERSIONS, &[])
}

/// Build a read-only `0x5106` hardware model/region info query.
pub fn build_base_info_query(seq: u8) -> Vec<u8> {
    build_frame(TARGET_MAIN, seq, CMD_BASE_INFO, &[])
}

/// Boards the vendor app itself sends the read-only `0x5106` info query to
/// (`StandardConstant.getBoardModelByAddr`): main, tablet UI, leg unit, upper and lower back
/// mech, armrest key panel, health sensor.
pub const INFO_QUERY_BOARDS: [u8; 7] = [0x01, 0x0F, 0xA2, 0xA4, 0xA6, 0xAF, 0xC4];

/// Build a read-only `0x5106` firmware-info query for one board. Returns `None` for any
/// address outside [`INFO_QUERY_BOARDS`]: nothing else is ever addressed.
pub fn build_board_info_query(target: u8, seq: u8) -> Option<Vec<u8>> {
    INFO_QUERY_BOARDS
        .contains(&target)
        .then(|| build_frame(target, seq, CMD_BASE_INFO, &[]))
}

/// The upper and lower back-mech boards.
pub const MECH_BOARDS: [u8; 2] = [0xA4, 0xA6];

/// Build an empty `0x2001` status request addressed to a mech board instead of the main board.
///
/// Experimental, and only sent on the owner's explicit say-so: the vendor app never addresses
/// a status request to an individual board, so what a motor controller does with one is
/// unknown. The empty payload gives it no parameters to act on (a key command carries two
/// bytes). Returns `None` for anything but a mech board.
pub fn build_board_status_probe(target: u8, seq: u8) -> Option<Vec<u8>> {
    MECH_BOARDS
        .contains(&target)
        .then(|| build_frame(target, seq, CMD_STANDARD, &[]))
}

/// Build a standard runtime `0x2001` key command packet (2-byte little-endian key code).
pub fn build_key_command(seq: u8, key_code: u16) -> Vec<u8> {
    build_frame(TARGET_MAIN, seq, CMD_STANDARD, &key_code.to_le_bytes())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedFrame {
    pub target: u8,
    pub source: u8,
    pub seq: u8,
    /// Normalized command ID with bit 7 of high byte masked off (`0xA0 -> 0x20`, `0xD1 -> 0x51`).
    pub cmd: [u8; 2],
    pub raw_cmd: [u8; 2],
    pub payload: Vec<u8>,
    pub raw: Vec<u8>,
}

/// Reassembles potentially fragmented BLE notifications into CRC-verified `0x55 0xAA` frames.
#[derive(Debug, Default)]
pub struct FrameReassembler {
    buf: Vec<u8>,
}

impl FrameReassembler {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn push(&mut self, chunk: &[u8]) -> Vec<DecodedFrame> {
        self.buf.extend_from_slice(chunk);
        // Prevent unbounded growth on garbage input.
        if self.buf.len() > 4096 {
            let drain = self.buf.len() - 1024;
            self.buf.drain(..drain);
        }

        let mut frames = Vec::new();
        loop {
            // Find 0x55 0xAA header.
            let Some(pos) = self.buf.windows(2).position(|w| w == HEADER) else {
                // Keep a single trailing 0x55 in case 0xAA arrives in the next chunk.
                if self.buf.last() == Some(&HEADER[0]) {
                    self.buf.drain(..self.buf.len() - 1);
                } else {
                    self.buf.clear();
                }
                break;
            };
            if pos > 0 {
                self.buf.drain(..pos);
            }
            if self.buf.len() < 11 {
                break;
            }
            let payload_len = u16::from_le_bytes([self.buf[7], self.buf[8]]) as usize;
            if payload_len > 1024 {
                // Bogus length; skip past this header byte and resync.
                self.buf.drain(..2);
                continue;
            }
            let total_len = 9 + payload_len + 2;
            if self.buf.len() < total_len {
                break;
            }

            let candidate = &self.buf[..total_len];
            let expected_crc = crc16_ccitt_false(&candidate[..total_len - 2]);
            let got_crc = u16::from_le_bytes([candidate[total_len - 2], candidate[total_len - 1]]);

            if expected_crc == got_crc {
                let raw_cmd = [candidate[6], candidate[5]];
                let cmd = [raw_cmd[0] & 0x7F, raw_cmd[1]];
                frames.push(DecodedFrame {
                    target: candidate[2],
                    source: candidate[3],
                    seq: candidate[4],
                    cmd,
                    raw_cmd,
                    payload: candidate[9..9 + payload_len].to_vec(),
                    raw: candidate.to_vec(),
                });
                self.buf.drain(..total_len);
            } else {
                // CRC mismatch; advance past header and keep scanning.
                self.buf.drain(..2);
            }
        }
        frames
    }
}

pub fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_live_captured_poll_frames() {
        assert_eq!(
            build_status_poll(1),
            vec![0x55, 0xaa, 0x01, 0x03, 0x01, 0x01, 0x20, 0x00, 0x00, 0xae, 0x58]
        );
        assert_eq!(
            build_version_query(2),
            vec![0x55, 0xaa, 0x01, 0x03, 0x02, 0x03, 0x20, 0x00, 0x00, 0x14, 0x5b]
        );
        assert_eq!(
            build_base_info_query(4),
            vec![0x55, 0xaa, 0x01, 0x03, 0x04, 0x06, 0x51, 0x00, 0x00, 0xec, 0xc5]
        );
    }

    #[test]
    fn reassembles_live_rt8801a_status_frame() {
        let hex = "55aa03010101a080000000000000000a00ae460000000000000000000000000000001000000000700000000000000000000000000000000000000000000000000000020000010000000000000000000000000000000000000000000000000000000000000000000000d53d0000731d641c00712521445312121b00601a000000c095a4420300000000816f";
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let mut r = FrameReassembler::new();
        // Feed in 20-byte BLE chunks to test fragmentation handling.
        let mut out = Vec::new();
        for chunk in bytes.chunks(20) {
            out.extend(r.push(chunk));
        }
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].target, LOCAL_BLE);
        assert_eq!(out[0].source, TARGET_MAIN);
        assert_eq!(out[0].cmd, CMD_STANDARD);
        assert_eq!(out[0].payload.len(), 128);
    }
}

#[cfg(test)]
mod board_query_tests {
    use super::*;

    #[test]
    fn info_queries_only_go_to_boards_the_vendor_app_queries() {
        let pkt = build_board_info_query(0xA6, 7).unwrap();
        // 55 AA | target | source | seq | cmd lo hi | len lo hi | crc
        assert_eq!(&pkt[..9], &[0x55, 0xAA, 0xA6, LOCAL_BLE, 7, 0x06, 0x51, 0, 0]);
        assert_eq!(pkt.len(), 11);
        assert_eq!(build_board_info_query(TARGET_MAIN, 1).unwrap(), build_base_info_query(1));
        for other in [0x00u8, 0x13, 0x40, 0xA8, 0xC0, 0xFF] {
            assert!(build_board_info_query(other, 1).is_none(), "0x{other:02X}");
        }
        // The status probe is an empty 0x2001 and only goes to the two mech boards.
        let probe = build_board_status_probe(0xA6, 9).unwrap();
        assert_eq!(&probe[..9], &[0x55, 0xAA, 0xA6, LOCAL_BLE, 9, 0x01, 0x20, 0, 0]);
        assert_eq!(probe.len(), 11);
        for other in [0x01u8, 0x0F, 0xAF, 0xC4, 0x13] {
            assert!(build_board_status_probe(other, 1).is_none(), "0x{other:02X}");
        }
    }
}
