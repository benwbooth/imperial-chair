//! Decoders for the 128-byte `0x2001` status frame, `0x2003` board versions, and `0x5106` base info.
//! Byte offsets verified directly against `StandardBleOrderConsumer.java` and live `RT8801A` captures.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinchSensors {
    pub back: bool,
    pub cabinet: bool,
    pub left_hand: bool,
    pub right_hand: bool,
    pub left_leg_angle: bool,
    pub right_leg_angle: bool,
    pub leg_side: bool,
    pub crotch: bool,
    pub leg_summary: bool,
    pub foot_bottom: bool,
    pub leg_back: bool,
    pub leg_left_down: bool,
    pub leg_left_up: bool,
    pub leg_right_down: bool,
    pub leg_right_up: bool,
    pub leg_mid: bool,
}

impl PinchSensors {
    pub fn any_triggered(&self) -> bool {
        self.back
            || self.cabinet
            || self.left_hand
            || self.right_hand
            || self.left_leg_angle
            || self.right_leg_angle
            || self.leg_side
            || self.crotch
            || self.leg_summary
            || self.foot_bottom
            || self.leg_back
            || self.leg_left_down
            || self.leg_left_up
            || self.leg_right_down
            || self.leg_right_up
            || self.leg_mid
    }
}

/// Which airbag zones are inflating right now (valve flags in status bytes 68–71).
/// Mapped with the telemetry-map probe on an RT8801A: each zone fired alone set only its pair.
/// Shoulder includes the arm bags (the chair drives them as one zone).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveAirbags {
    pub shoulder: bool,
    pub back: bool,
    pub hips: bool,
    pub calf_leg: bool,
    pub foot: bool,
}

impl LiveAirbags {
    pub fn decode(data: &[u8]) -> Self {
        if data.len() < 72 {
            return Self::default();
        }
        Self {
            shoulder: data[71] & 0x03 != 0 || data[70] & 0x09 != 0,
            back: data[70] & 0xF0 != 0,
            hips: data[69] & 0x05 != 0,
            calf_leg: data[68] & 0x30 != 0,
            foot: data[68] & 0x03 != 0,
        }
    }

    /// Zones in order shoulder, back, hips, calf/leg, foot.
    pub fn as_array(&self) -> [bool; 5] {
        [self.shoulder, self.back, self.hips, self.calf_leg, self.foot]
    }

    pub fn any(&self) -> bool {
        self.as_array().iter().any(|&b| b)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChairStatus {
    /// Raw running state from byte 24 (`0=standby, 1=resetting, 2=running, 3=idle/ready`).
    pub running_state: u8,
    pub powered_on: bool,
    pub paused: bool,
    pub remain_seconds: u16,
    pub elapsed_seconds: u16,
    pub shoulder_adjust_countdown: u8,
    pub walk_percent: u8,
    pub auto_program_id: u8,
    pub upper_manual_mode: u8,
    pub lower_manual_mode: u8,
    pub upper_focus_zone: u8,
    pub lower_focus_zone: u8,
    pub width_level: u8,
    pub upper_speed: u8,
    pub lower_speed: u8,
    pub strength_4d: u8,
    pub strength_3d: u8,
    pub zero_gravity: u8,
    pub rocking_chair: bool,
    pub foot_roller_on: bool,
    pub foot_roller_speed: u8,
    pub calf_roller_speed: u8,
    pub heat_all: u8,
    pub heat_back: u8,
    pub heat_calf: u8,
    pub heat_foot: u8,
    pub heat_core: u8,
    pub air_all_level: u8,
    pub air_shoulder_level: u8,
    pub air_arm_level: u8,
    pub air_back_level: u8,
    pub air_hip_level: u8,
    pub air_leg_level: u8,
    pub air_foot_level: u8,
    pub air_mode_bits: u8,
    pub led_on: bool,
    pub sleep_mode: bool,
    pub child_lock: bool,
    pub voice_control: bool,
    pub voice_speech: bool,
    pub music_ble_on: bool,
    pub volume: u8,
    pub timer_setting_code: u8,
    pub shoulder_scanning: u8,
    pub pinch: PinchSensors,
    /// Airbag zones inflating right now (live, unlike the `air_*_level` settings).
    #[serde(default)]
    pub air_live: LiveAirbags,
}

impl ChairStatus {
    /// Decode the 128-byte payload from a `0x2001` (`0xA001`) response frame.
    pub fn decode_standard_payload(data: &[u8]) -> Option<Self> {
        if data.len() < 122 {
            return None;
        }
        let remain_seconds = u16::from_le_bytes([data[2], data[3]]);
        let elapsed_seconds = u16::from_le_bytes([data[4], data[5]]);
        let shoulder_adjust_countdown = data[6];
        let walk_percent = data[8];

        let p14 = data[14];
        let p15 = data[15];
        let pinch = PinchSensors {
            back: (p14 & 1) != 0,
            cabinet: ((p14 >> 1) & 1) != 0,
            left_hand: ((p14 >> 2) & 1) != 0,
            right_hand: ((p14 >> 3) & 1) != 0,
            left_leg_angle: ((p14 >> 4) & 1) != 0,
            right_leg_angle: ((p14 >> 5) & 1) != 0,
            leg_side: ((p14 >> 6) & 1) != 0,
            crotch: ((p14 >> 7) & 1) != 0,
            leg_summary: (p15 & 1) != 0,
            foot_bottom: ((p15 >> 1) & 1) != 0,
            leg_back: ((p15 >> 2) & 1) != 0,
            leg_left_down: ((p15 >> 3) & 1) != 0,
            leg_left_up: ((p15 >> 4) & 1) != 0,
            leg_right_down: ((p15 >> 5) & 1) != 0,
            leg_right_up: ((p15 >> 6) & 1) != 0,
            leg_mid: ((p15 >> 7) & 1) != 0,
        };

        let auto_program_id = data[16];
        let air_mode_bits = data[17];
        let upper_manual_mode = data[18];
        let lower_manual_mode = data[19];

        let upper_focus_zone = data[20] & 0x0F;
        let lower_focus_zone = (data[20] >> 4) & 0x0F;

        let width_level = ((((data[22] as u16) << 8) | (data[21] as u16)) >> 6) as u8 & 0x07;
        let upper_speed = (data[22] >> 1) & 0x07;
        let lower_speed = ((data[22] >> 7) & 1)
            + ((data[23] & 1) * 2)
            + (((data[23] >> 1) & 1) * 4);

        let running_state = data[24] & 0x0F;
        let powered_on = running_state != 0;
        let paused = ((data[24] >> 5) & 1) != 0;
        let child_lock_a = ((data[25] >> 3) & 1) != 0;

        let shoulder_scanning = data[27] & 0x07;
        let strength_4d = (data[28] >> 5) & 0x07;

        let zero_gravity = data[32] & 0x03;
        let rocking_chair = ((data[33] >> 6) & 1) != 0;

        let leg_knd_sta = ((data[34] >> 4) & 1) != 0;
        let leg_knd_raw = (data[34] >> 5) & 0x07;
        let foot_roller_on = (data[35] & 1) != 0;
        let foot_roller_speed = (data[35] >> 1) & 0x07;
        let wheel_mode = ((data[37] >> 1) & 1) != 0;

        let heat_all = data[40] & 0x07;
        let heat_back = (data[40] >> 3) & 0x07;
        let heat_calf = (data[41] >> 1) & 0x07;
        let heat_foot = (data[41] >> 4) & 0x07;
        let heat_core = (((data[42] << 1) & 0x07) | ((data[41] >> 7) & 1)) & 0x07;

        let air_all_level = data[44] & 0x07;
        let strength_3d = (data[44] >> 3) & 0x07;

        let music_ble_on = ((data[100] >> 1) & 1) != 0;
        let voice_control = ((data[100] >> 3) & 1) != 0;
        let voice_speech = ((data[100] >> 6) & 1) != 0;
        let sleep_mode = ((data[101] >> 4) & 1) != 0;
        let child_lock_b = ((data[101] >> 6) & 1) != 0;

        let volume = data[108] & 0x0F;
        let timer_setting_code = data[109] & 0x0F;
        let foot_rl_level = (data[114] >> 5) & 0x07;
        let ste_leg_knd_level = (data[115] >> 3) & 0x07;

        let calf_roller_speed = if !wheel_mode {
            leg_knd_raw
        } else if leg_knd_sta {
            ste_leg_knd_level
        } else {
            0
        };

        let air_shoulder_level = (data[116] >> 3) & 0x07;
        let air_arm_level = ((((data[117] as u16) << 8) | (data[116] as u16)) >> 6) as u8 & 0x07;
        let air_back_level = (data[117] >> 1) & 0x07;
        let air_hip_level = (data[117] >> 4) & 0x07;
        let air_leg_level = ((((data[118] as u16) << 8) | (data[117] as u16)) >> 7) as u8 & 0x07;
        let air_foot_level = (data[118] >> 2) & 0x07;
        let led_on = ((data[119] >> 3) & 1) != 0;

        Some(Self {
            running_state,
            powered_on,
            paused,
            remain_seconds,
            elapsed_seconds,
            shoulder_adjust_countdown,
            walk_percent,
            auto_program_id,
            upper_manual_mode,
            lower_manual_mode,
            upper_focus_zone,
            lower_focus_zone,
            width_level,
            upper_speed,
            lower_speed,
            strength_4d,
            strength_3d,
            zero_gravity,
            rocking_chair,
            foot_roller_on: foot_roller_on || foot_roller_speed > 0,
            foot_roller_speed: if foot_roller_speed > 0 {
                foot_roller_speed
            } else if foot_roller_on {
                foot_rl_level
            } else {
                0
            },
            calf_roller_speed,
            heat_all,
            heat_back,
            heat_calf,
            heat_foot,
            heat_core,
            air_all_level,
            air_shoulder_level,
            air_arm_level,
            air_back_level,
            air_hip_level,
            air_leg_level,
            air_foot_level,
            air_mode_bits,
            led_on,
            sleep_mode,
            child_lock: child_lock_a || child_lock_b,
            voice_control,
            voice_speech,
            music_ble_on,
            volume,
            timer_setting_code,
            shoulder_scanning,
            pinch,
            air_live: LiveAirbags::decode(data),
        })
    }

    pub fn timer_minutes(&self) -> u8 {
        match self.timer_setting_code {
            1 => 10,
            2 => 20,
            3 => 30,
            5 => 60,
            9 => 15,
            10 => 25,
            _ => 20,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardVersion {
    pub addr: u8,
    pub name: String,
    pub version: String,
}

pub fn board_name_by_addr(addr: u8) -> &'static str {
    match addr {
        0x01 => "Mainboard (RT_Main)",
        0x09 => "Audio / Bluetooth Bridge",
        0x0F => "Tablet UI (RT_UserInterface)",
        0x13 => "Lower Driver (RT_DownDriver)",
        0x40 => "Controller (CTRL)",
        0xA0 => "Lower Leg Unit (RT_Leg)",
        0xA2 => "Upper Leg Unit",
        0xA4 => "Upper Syner-D Mech (RT_UpCore)",
        0xA6 => "Lower Syner-D Mech (RT_DownCore)",
        0xA8 => "Left Armrest (HRAIL_L)",
        0xA9 => "Right Armrest (HRAIL_R)",
        0xAF => "Quick Access Panel (RT_ArmKey)",
        0xC0 => "Heat Controller",
        0xC2 => "Blood Oxygen Sensor (SpO2)",
        0xC4 => "Health / ECG Sensor (RT_ECG)",
        _ => "Subsystem Board",
    }
}

/// Decode `0x2003` (`0xA003`) subsystem board versions payload.
/// Format: 1 header byte (`0x3e`) followed by 4-byte `[addr, major, minor, patch]` tuples.
pub fn decode_board_versions(payload: &[u8]) -> Vec<BoardVersion> {
    if payload.len() < 5 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for chunk in payload[1..].chunks_exact(4) {
        let addr = chunk[0];
        if addr == 0 {
            continue;
        }
        out.push(BoardVersion {
            addr,
            name: board_name_by_addr(addr).to_string(),
            version: format!("v{}.{}.{}", chunk[1], chunk[2], chunk[3]),
        });
    }
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChairHardwareInfo {
    pub model: String,
    pub sub_model: String,
    pub region: String,
}

/// Decode `0x5106` (`0xD106`) base hardware info payload.
pub fn decode_base_info(payload: &[u8]) -> Option<ChairHardwareInfo> {
    if payload.len() < 32 {
        return None;
    }
    let read_str = |slice: &[u8]| {
        let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
        String::from_utf8_lossy(&slice[..end]).trim().to_string()
    };
    Some(ChairHardwareInfo {
        model: read_str(&payload[0..16]),
        sub_model: read_str(&payload[16..24]),
        region: read_str(&payload[24..32]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_live_rt8801a_packets() {
        let status_hex = "55aa03010101a080000000000000000a00ae460000000000000000000000000000001000000000700000000000000000000000000000000000000000000000000000020000010000000000000000000000000000000000000000000000000000000000000000000000d53d0000731d641c00712521445312121b00601a000000c095a4420300000000816f";
        let bytes: Vec<u8> = (0..status_hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&status_hex[i..i + 2], 16).unwrap())
            .collect();
        let st = ChairStatus::decode_standard_payload(&bytes[9..bytes.len() - 2]).unwrap();
        assert!(!st.powered_on);
        assert!(st.sleep_mode);
        assert_eq!(st.volume, 4);
        assert_eq!(st.timer_minutes(), 30);
        assert!(!st.pinch.any_triggered());

        let base_hex = "55aa03010406d13c00525438383031410000000000000000004e4f4e45000000005553303437000000010100013e01000100000008ff7f000800800008ffff030803000000722a";
        let base_bytes: Vec<u8> = (0..base_hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&base_hex[i..i + 2], 16).unwrap())
            .collect();
        let info = decode_base_info(&base_bytes[9..base_bytes.len() - 2]).unwrap();
        assert_eq!(info.model, "RT8801A");
        assert_eq!(info.region, "US047");

        let ver_hex = "55aa03010203a040003e0101010e0f011e08a4020b00a6020b01c4010200af01000009010000a8010100a901010440010101a00108000000000000000000000000000000000000000000e137";
        let ver_bytes: Vec<u8> = (0..ver_hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&ver_hex[i..i + 2], 16).unwrap())
            .collect();
        let versions = decode_board_versions(&ver_bytes[9..ver_bytes.len() - 2]);
        assert!(versions.iter().any(|v| v.addr == 0x01 && v.version == "v1.1.14"));
        assert!(versions.iter().any(|v| v.addr == 0xA4 && v.version == "v2.11.0"));
        assert!(versions.iter().any(|v| v.addr == 0xA6 && v.version == "v2.11.1"));
    }
}

#[cfg(test)]
mod live_airbag_tests {
    use super::*;

    #[test]
    fn decodes_probe_mapped_valve_bits() {
        let mut d = [0u8; 128];
        assert!(!LiveAirbags::decode(&d).any());
        d[71] = 0x03;
        d[69] = 0x05;
        d[68] = 0x01;
        let a = LiveAirbags::decode(&d);
        assert_eq!(a.as_array(), [true, false, true, false, true]);
        d[70] = 0x10;
        d[68] = 0x20;
        assert!(LiveAirbags::decode(&d).back && LiveAirbags::decode(&d).calf_leg);
    }
}
