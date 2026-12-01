//! Decoders for the 128-byte `0x2001` status frame, `0x2003` board versions, and `0x5106` base info.
//! Byte offsets verified directly against `StandardBleOrderConsumer.java` and live `RT8801A` captures.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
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
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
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

/// Live state of the two back mechanisms and the recline, from status bytes 8–11 and 28–29.
///
/// Mapped 2026-11-30 from clean sessions recorded *after* the body scan (status byte 27 & 7
/// == 0): upper-only kneading moves byte 8 and turns byte 28 while 9 and 29 hold still, and
/// lower-only does the reverse. The vendor phone app only reads byte 8 ("walk percent").
/// Earlier probes missed this because a technique selected right after power-on leaves an
/// empty chair in the scan state, where both mechs run the same scan choreography.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct LiveMechs {
    /// Upper mech position on the track (byte 8): ~65 at the neck end, up to ~250 at the
    /// bottom of its travel.
    pub upper_track: u8,
    /// Lower mech position on its own track section (byte 9): 0 at the top, up to ~119.
    pub lower_track: u8,
    /// Kneading-motor angle of each mech (bytes 28 / 29): 0..=80 per turn, changing only
    /// while that motor turns. Tapping and knocking use a different motor that is not reported.
    pub upper_knead_angle: u8,
    pub lower_knead_angle: u8,
    /// Backrest recline (byte 10): 0 upright .. 200 fully reclined.
    pub backrest: u8,
    /// Legrest (byte 11): 0 down .. 200 fully raised.
    pub legrest: u8,
    /// Filled in by [`MechMotionTracker`]: the kneading motor turned / the mech travelled
    /// within the tracker's hold time.
    #[serde(default)]
    pub upper_kneading: bool,
    #[serde(default)]
    pub lower_kneading: bool,
    #[serde(default)]
    pub upper_travelling: bool,
    #[serde(default)]
    pub lower_travelling: bool,
    /// Byte 72 inverted, so a set bit is an active flag: bits 0–3 belong to the upper mech,
    /// bits 5–7 to the lower one. The flags only mean something while a built-in program
    /// runs (docs/status-frame.md, "Byte 72").
    #[serde(default)]
    pub mech_busy: u8,
    /// Filled in by [`MechMotionTracker`]: a built-in program has the lower mech percussing
    /// on one spot. That is the state with all three lower flags active for longer than the
    /// one-frame refresh dip; the owner felt the mech tapping in it (2026-11-30). It marks
    /// the passage, not each burst, and does not tell tap from knock.
    #[serde(default)]
    pub lower_percussing: bool,
    /// Which way each recline motor is running (byte 48 bits 2–3 and 4–5): 0 stopped,
    /// 1 position rising (reclining / legs rising), 2 falling.
    #[serde(default)]
    pub backrest_dir: u8,
    #[serde(default)]
    pub legrest_dir: u8,
    /// Byte 48 bits 0–1: a motor that runs before the backrest reclines from upright (at
    /// session start, and when the recline key is pressed in the upright posture).
    #[serde(default)]
    pub recline_lead_in: bool,
    /// Filled in by [`MechMotionTracker`]: where the backrest / legrest last stood still.
    /// While a motor runs this keeps the pose it left, so a stage is not split by the
    /// positions it merely passes through.
    #[serde(default)]
    pub backrest_rest: u8,
    #[serde(default)]
    pub legrest_rest: u8,
    /// Filled in by [`MechMotionTracker`]: which way each kneading motor turned since the
    /// previous frame. +1 is the way manual Knead and Sync turn it (angle rising), -1 the way
    /// Reverse Knead does, 0 when it stood still or the frames are too far apart to tell.
    #[serde(default)]
    pub upper_knead_dir: i8,
    #[serde(default)]
    pub lower_knead_dir: i8,
}

impl LiveMechs {
    /// The lower mech's flags in [`Self::mech_busy`].
    pub const LOWER_FLAGS: u8 = 0xE0;
    /// Lower mech travelling under program control (byte 72 bit 5).
    pub const LOWER_TRAVEL_FLAG: u8 = 0x20;
    /// Lower mech kneading under program control (byte 72 bit 6).
    pub const LOWER_KNEAD_FLAG: u8 = 0x40;
    /// A lower-flags state has to last this long to count; the refresh dip is shorter.
    pub const PERCUSSION_MIN_MS: u64 = 500;
    /// Kneading angle units per turn (the angle runs 0..=80).
    pub const KNEAD_TURN: i16 = 81;
    /// A direction is only read from frames this close together and from a change this
    /// small: at the top speed the motor covers about 34 units a second, so beyond this the
    /// shorter way round is no longer certain to be the way it went.
    pub const KNEAD_DIR_MAX_GAP_MS: u64 = 900;
    pub const KNEAD_DIR_MAX_STEP: i16 = 30;

    /// Signed change of a kneading angle, the shorter way round.
    pub fn knead_step(from: u8, to: u8) -> i16 {
        let d = (to as i16 - from as i16).rem_euclid(Self::KNEAD_TURN);
        if d > Self::KNEAD_TURN / 2 { d - Self::KNEAD_TURN } else { d }
    }

    pub fn lower_flags_all_active(&self) -> bool {
        self.mech_busy & Self::LOWER_FLAGS == Self::LOWER_FLAGS
    }

    pub const UPPER_TRACK_TOP: u8 = 65;
    pub const UPPER_TRACK_BOTTOM: u8 = 250;
    pub const LOWER_TRACK_BOTTOM: u8 = 119;

    pub fn decode(data: &[u8]) -> Self {
        if data.len() < 30 {
            return Self::default();
        }
        Self {
            upper_track: data[8],
            lower_track: data[9],
            upper_knead_angle: data[28],
            lower_knead_angle: data[29],
            backrest: data[10],
            legrest: data[11],
            mech_busy: data.get(72).map(|b| !b).unwrap_or(0),
            backrest_dir: data.get(48).map(|b| (b >> 2) & 3).unwrap_or(0),
            legrest_dir: data.get(48).map(|b| (b >> 4) & 3).unwrap_or(0),
            recline_lead_in: data.get(48).is_some_and(|b| b & 3 != 0),
            backrest_rest: data[10],
            legrest_rest: data[11],
            ..Self::default()
        }
    }

    /// Upper mech position as 0 (neck end) ..= 100 (bottom of its travel).
    pub fn upper_track_pct(&self) -> u8 {
        Self::upper_pct(self.upper_track)
    }

    /// Lower mech position as 0 (top of its section) ..= 100 (bottom).
    pub fn lower_track_pct(&self) -> u8 {
        Self::lower_pct(self.lower_track)
    }

    pub fn upper_pct(raw: u8) -> u8 {
        let span = (Self::UPPER_TRACK_BOTTOM - Self::UPPER_TRACK_TOP) as u32;
        (((raw.clamp(Self::UPPER_TRACK_TOP, Self::UPPER_TRACK_BOTTOM) - Self::UPPER_TRACK_TOP) as u32 * 100 + span / 2) / span) as u8
    }

    pub fn lower_pct(raw: u8) -> u8 {
        let span = Self::LOWER_TRACK_BOTTOM as u32;
        ((raw.min(Self::LOWER_TRACK_BOTTOM) as u32 * 100 + span / 2) / span) as u8
    }
}

/// Turns successive statuses into "is it moving right now" flags: a kneading motor counts as
/// turning, and a mech as travelling, while its value changed within `hold_ms`.
#[derive(Debug, Clone)]
pub struct MechMotionTracker {
    hold_ms: u64,
    prev: Option<LiveMechs>,
    last_change: [Option<u64>; 4],
    lower_flags_since: Option<u64>,
    /// The lower mech's (kneading, travelling) as of the previous built-in frame.
    prev_lower: (bool, bool),
    /// Where the backrest and legrest last stood still.
    rest: Option<(u8, u8)>,
    prev_t_ms: Option<u64>,
}

impl MechMotionTracker {
    /// `hold_ms` should exceed the sampling gap: ~1500 for live 150–600 ms polling, longer for
    /// sparse recordings.
    pub fn new(hold_ms: u64) -> Self {
        Self {
            hold_ms,
            prev: None,
            last_change: [None; 4],
            lower_flags_since: None,
            prev_lower: (false, false),
            rest: None,
            prev_t_ms: None,
        }
    }

    pub fn update(&mut self, t_ms: u64, status: &mut ChairStatus) {
        let cur = status.mechs;
        if let Some(prev) = self.prev {
            let changed = [
                cur.upper_knead_angle != prev.upper_knead_angle,
                cur.lower_knead_angle != prev.lower_knead_angle,
                cur.upper_track != prev.upper_track,
                cur.lower_track != prev.lower_track,
            ];
            for (slot, changed) in self.last_change.iter_mut().zip(changed) {
                if changed {
                    *slot = Some(t_ms);
                }
            }
        }
        let dir = |from: u8, to: u8| match LiveMechs::knead_step(from, to) {
            d if d.abs() > LiveMechs::KNEAD_DIR_MAX_STEP => 0,
            d => d.signum() as i8,
        };
        let close = self.prev_t_ms.is_some_and(|p| t_ms.saturating_sub(p) <= LiveMechs::KNEAD_DIR_MAX_GAP_MS);
        let (upper_dir, lower_dir) = match self.prev {
            Some(p) if close => (dir(p.upper_knead_angle, cur.upper_knead_angle), dir(p.lower_knead_angle, cur.lower_knead_angle)),
            _ => (0, 0),
        };
        status.mechs.upper_knead_dir = upper_dir;
        status.mechs.lower_knead_dir = lower_dir;
        self.prev_t_ms = Some(t_ms);

        let mut rest = self.rest.unwrap_or((cur.backrest, cur.legrest));
        if cur.backrest_dir == 0 {
            rest.0 = cur.backrest;
        }
        if cur.legrest_dir == 0 {
            rest.1 = cur.legrest;
        }
        self.rest = Some(rest);
        status.mechs.backrest_rest = rest.0;
        status.mechs.legrest_rest = rest.1;

        let lower_moved = self
            .prev
            .map(|p| (cur.lower_knead_angle != p.lower_knead_angle, cur.lower_track != p.lower_track))
            .unwrap_or((false, false));
        self.prev = Some(cur);
        let recent = |slot: Option<u64>| slot.map(|t| t_ms.saturating_sub(t) <= self.hold_ms).unwrap_or(false);
        status.mechs.upper_kneading = recent(self.last_change[0]);
        status.mechs.lower_kneading = recent(self.last_change[1]);
        status.mechs.upper_travelling = recent(self.last_change[2]);
        status.mechs.lower_travelling = recent(self.last_change[3]);

        // The flags are only live in a built-in program that is past its body scan; with no
        // session the byte is zero, which would read as every flag active.
        let in_builtin = status.running_state == 3
            && !status.paused
            && (1..=199).contains(&status.auto_program_id)
            && status.shoulder_scanning == 0
            && status.shoulder_adjust_countdown == 0;
        if in_builtin && cur.lower_flags_all_active() {
            let since = *self.lower_flags_since.get_or_insert(t_ms);
            status.mechs.lower_percussing = t_ms.saturating_sub(since) >= LiveMechs::PERCUSSION_MIN_MS;
        } else {
            self.lower_flags_since = None;
            status.mechs.lower_percussing = false;
        }

        // In a built-in the chair's own flags say what the lower mech is doing in this very
        // frame, so the hold time (which keeps a motor "turning" for seconds after it stops,
        // and swallows short moves) is not needed: flag, or a change since the last frame.
        if in_builtin {
            let lower = if status.mechs.lower_percussing {
                (false, false)
            } else if cur.lower_flags_all_active() {
                // The one-frame refresh dip carries no information: keep the last reading.
                self.prev_lower
            } else {
                (
                    cur.mech_busy & LiveMechs::LOWER_KNEAD_FLAG != 0 || lower_moved.0,
                    cur.mech_busy & LiveMechs::LOWER_TRAVEL_FLAG != 0 || lower_moved.1,
                )
            };
            status.mechs.lower_kneading = lower.0;
            status.mechs.lower_travelling = lower.1;
            self.prev_lower = lower;
        } else {
            self.prev_lower = (false, false);
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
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
    /// Upper kneading speed (byte 22 bits 1–3); 0 while its kneading motor is off. In a manual
    /// session this is simply the speed setting.
    pub upper_speed: u8,
    /// Upper percussion speed (byte 23 bits 2–4); 0 while percussion is off. A manual session
    /// shows the speed setting here too; a built-in sets it independently of the kneading
    /// speed, which is how its tapping and knocking can be read.
    #[serde(default)]
    pub upper_perc_speed: u8,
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
    /// Live position and kneading-motor state of each back mechanism, plus recline.
    #[serde(default)]
    pub mechs: LiveMechs,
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
        let upper_perc_speed = (data[23] >> 2) & 0x07;
        let lower_speed = ((data[22] >> 7) & 1)
            + ((data[23] & 1) * 2)
            + (((data[23] >> 1) & 1) * 4);

        let running_state = data[24] & 0x0F;
        let powered_on = running_state != 0;
        let paused = ((data[24] >> 5) & 1) != 0;
        let child_lock_a = ((data[25] >> 3) & 1) != 0;

        let shoulder_scanning = data[27] & 0x07;
        // The 4D level lives in byte 44 bits 3–5: it follows the 4D key exactly (probe,
        // 2026-11-30) and built-ins vary it live. The vendor parser reads byte 28 >> 5 as "4D
        // strength", but on the RT8801A byte 28 is the upper kneading-motor angle.
        let strength_4d = (data[44] >> 3) & 0x07;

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
            upper_perc_speed,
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
            mechs: LiveMechs::decode(data),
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
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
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
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct ChairHardwareInfo {
    pub model: String,
    pub sub_model: String,
    pub region: String,
}

/// What one board says about its own firmware in its `0x5106` reply: version, board type
/// and the flash layout. This is everything the chair will say about its firmware; the update
/// protocol has no command that reads firmware contents back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct BoardFirmwareInfo {
    pub addr: u8,
    pub name: String,
    pub model: String,
    pub sub_model: String,
    pub region: String,
    /// As the vendor app formats it: `major.minor` with a two-digit minor.
    pub version: String,
    /// Board type id (bytes 36–37); the vendor's update server calls it product_model_code.
    pub device_id: u16,
    pub boot_start: u32,
    pub boot_end: u32,
    pub app_start: u32,
    pub app_end: u32,
    pub raw_hex: String,
}

impl BoardFirmwareInfo {
    /// The vendor app's "check code": the app-end address bytes as sent on the wire.
    pub fn check_code(&self) -> String {
        self.app_end.to_le_bytes().iter().map(|b| format!("{b:02x}")).collect()
    }

    pub fn app_size_kb(&self) -> u32 {
        (self.app_end.saturating_sub(self.app_start) + 1) / 1024
    }
}

/// Decode the full `0x5106` reply (see `StandardBleUpgrade.receive0x5106` in the vendor app).
pub fn decode_board_firmware_info(payload: &[u8]) -> Option<BoardFirmwareInfo> {
    if payload.len() < 56 {
        return None;
    }
    let base = decode_base_info(payload)?;
    let u32_at = |i: usize| u32::from_le_bytes([payload[i], payload[i + 1], payload[i + 2], payload[i + 3]]);
    let addr = payload[35];
    Some(BoardFirmwareInfo {
        addr,
        name: board_name_by_addr(addr).to_string(),
        model: base.model,
        sub_model: base.sub_model,
        region: base.region,
        version: format!("{}.{:02}", payload[32], payload[33]),
        device_id: u16::from_le_bytes([payload[36], payload[37]]),
        boot_start: u32_at(40),
        boot_end: u32_at(44),
        app_start: u32_at(48),
        app_end: u32_at(52),
        raw_hex: payload.iter().map(|b| format!("{b:02x}")).collect(),
    })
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

#[cfg(test)]
mod live_mech_tests {
    use super::*;

    fn status(upper_track: u8, lower_track: u8, upper_angle: u8, lower_angle: u8) -> ChairStatus {
        let mut d = [0u8; 128];
        d[8] = upper_track;
        d[9] = lower_track;
        d[28] = upper_angle;
        d[29] = lower_angle;
        d[10] = 69;
        d[11] = 200;
        ChairStatus::decode_standard_payload(&d).unwrap()
    }

    #[test]
    fn decodes_positions_and_tracks_which_mech_is_kneading() {
        let st = status(169, 40, 26, 38);
        assert_eq!((st.mechs.upper_track, st.mechs.lower_track), (169, 40));
        assert_eq!((st.mechs.backrest, st.mechs.legrest), (69, 200));
        assert_eq!(LiveMechs::upper_pct(65), 0);
        assert_eq!(LiveMechs::upper_pct(250), 100);
        assert_eq!(LiveMechs::lower_pct(119), 100);

        // Upper-only knead as recorded on the chair: byte 28 turns, byte 29 holds at 38.
        let mut tracker = MechMotionTracker::new(1500);
        let mut flags = Vec::new();
        for (i, angle) in [26u8, 30, 34, 38, 42].into_iter().enumerate() {
            let mut st = status(169 - i as u8, 40, angle, 38);
            tracker.update(i as u64 * 180, &mut st);
            flags.push(st.mechs);
        }
        assert!(!flags[0].upper_kneading, "first sample has nothing to compare with");
        let last = flags[4];
        assert!(last.upper_kneading && last.upper_travelling);
        assert!(!last.lower_kneading && !last.lower_travelling);

        // Motor stops: the flag drops once the hold time passes.
        let mut st = status(165, 40, 42, 38);
        tracker.update(4 * 180 + 2000, &mut st);
        assert!(!st.mechs.upper_kneading);
    }

    #[test]
    fn reads_the_two_upper_speed_fields_and_the_kneading_direction() {
        // A built-in "sync" frame as recorded: kneading speed 4, percussion speed 2.
        let mut d = [0u8; 128];
        d[22] = 4 << 1;
        d[23] = 2 << 2;
        let st = ChairStatus::decode_standard_payload(&d).unwrap();
        assert_eq!((st.upper_speed, st.upper_perc_speed), (4, 2));

        assert_eq!(LiveMechs::knead_step(78, 2), 5, "forward across the wrap");
        assert_eq!(LiveMechs::knead_step(2, 78), -5, "reverse across the wrap");

        // Manual Knead turns the angle up, Reverse Knead down (calibration probe).
        let mut tracker = MechMotionTracker::new(1500);
        let mut dirs = Vec::new();
        for (i, (upper, lower)) in [(70u8, 10u8), (74, 6), (78, 2), (1, 79), (5, 75)].into_iter().enumerate() {
            let mut st = status(120, 40, upper, lower);
            tracker.update(i as u64 * 165, &mut st);
            dirs.push((st.mechs.upper_knead_dir, st.mechs.lower_knead_dir));
        }
        assert_eq!(dirs, vec![(0, 0), (1, -1), (1, -1), (1, -1), (1, -1)]);

        // Frames too far apart, or a jump too large to be one step, say nothing.
        let mut st = status(120, 40, 9, 71);
        tracker.update(4 * 165 + 3_000, &mut st);
        assert_eq!((st.mechs.upper_knead_dir, st.mechs.lower_knead_dir), (0, 0));
        let mut st = status(120, 40, 45, 71);
        tracker.update(4 * 165 + 3_165, &mut st);
        assert_eq!((st.mechs.upper_knead_dir, st.mechs.lower_knead_dir), (0, 0));
    }

    /// A built-in frame (program 3, running, past the scan) with the given byte 72.
    fn builtin(flags: u8, program: u8) -> ChairStatus {
        let mut d = [0u8; 128];
        d[16] = program;
        d[24] = 0x13;
        d[27] = 0x08;
        d[9] = 2;
        d[29] = 38;
        d[72] = flags;
        ChairStatus::decode_standard_payload(&d).unwrap()
    }

    #[test]
    fn lower_percussion_needs_all_three_flags_held_in_a_builtin() {
        // 0x1F: bits 5-7 low, as recorded through Neck & Shoulder's opening knock passage.
        let mut tracker = MechMotionTracker::new(1500);
        let mut seen = Vec::new();
        for i in 0..6u64 {
            let mut st = builtin(0x1F, 3);
            tracker.update(i * 160, &mut st);
            seen.push(st.mechs.lower_percussing);
        }
        assert_eq!(seen, vec![false, false, false, false, true, true], "counts once it has lasted 500 ms");

        // The refresh dip: one frame of all-low between idle frames never counts.
        let mut tracker = MechMotionTracker::new(1500);
        for (i, flags) in [0xFFu8, 0x1F, 0xFF, 0xFF, 0x1F, 0xFF].into_iter().enumerate() {
            let mut st = builtin(flags, 3);
            tracker.update(i as u64 * 160, &mut st);
            assert!(!st.mechs.lower_percussing, "frame {i}");
        }

        // Kneading (bit 6 only) and travelling (bit 5 only) are not percussion.
        let mut tracker = MechMotionTracker::new(1500);
        for (i, flags) in [0xBFu8, 0xBF, 0xBF, 0xBF, 0xDF, 0xDF, 0xDF, 0xDF].into_iter().enumerate() {
            let mut st = builtin(flags, 3);
            tracker.update(i as u64 * 600, &mut st);
            assert!(!st.mechs.lower_percussing, "frame {i}");
        }

        // Outside a built-in the byte is not live: zero with no session, high in manual.
        let mut tracker = MechMotionTracker::new(1500);
        for i in 0..6u64 {
            let mut manual = builtin(0x00, 254);
            tracker.update(i * 600, &mut manual);
            assert!(!manual.mechs.lower_percussing);
        }

        // Kneading and travelling come straight from the flags, with no lag when they stop.
        let mut tracker = MechMotionTracker::new(6500);
        let mut seen = Vec::new();
        for (i, flags) in [0xBFu8, 0xBF, 0x1F, 0xBF, 0xDF, 0xDF, 0xFF, 0xFF].into_iter().enumerate() {
            let mut st = builtin(flags, 3);
            tracker.update(i as u64 * 600, &mut st);
            seen.push((st.mechs.lower_kneading, st.mechs.lower_travelling));
        }
        assert_eq!(
            seen,
            vec![
                (true, false),
                (true, false),
                (true, false), // refresh dip: previous reading kept
                (true, false),
                (false, true),
                (false, true),
                (false, false),
                (false, false),
            ]
        );

        // Older recordings kept a frame every 0.6-1.2 s: two in a row are enough.
        let mut tracker = MechMotionTracker::new(6500);
        let mut a = builtin(0x1F, 1);
        tracker.update(0, &mut a);
        let mut b = builtin(0x1F, 1);
        tracker.update(600, &mut b);
        assert!(!a.mechs.lower_percussing && b.mechs.lower_percussing);
    }
}

#[cfg(test)]
mod board_firmware_tests {
    use super::*;

    #[test]
    fn decodes_the_main_boards_own_reply() {
        // Payload of the 0x5106 reply this chair's main board sent on 2026-11-30.
        let mut p = vec![0u8; 60];
        p[..7].copy_from_slice(b"RT8801A");
        p[16..20].copy_from_slice(b"NONE");
        p[24..29].copy_from_slice(b"US047");
        p[32] = 1;
        p[33] = 1;
        p[35] = 0x01;
        p[36..38].copy_from_slice(&318u16.to_le_bytes());
        p[40..44].copy_from_slice(&0x0800_0000u32.to_le_bytes());
        p[44..48].copy_from_slice(&0x0800_7fffu32.to_le_bytes());
        p[48..52].copy_from_slice(&0x0800_8000u32.to_le_bytes());
        p[52..56].copy_from_slice(&0x0803_ffffu32.to_le_bytes());
        let info = decode_board_firmware_info(&p).unwrap();
        assert_eq!((info.addr, info.model.as_str(), info.region.as_str()), (1, "RT8801A", "US047"));
        assert_eq!(info.version, "1.01");
        assert_eq!(info.device_id, 318);
        assert_eq!((info.app_start, info.app_end), (0x0800_8000, 0x0803_ffff));
        assert_eq!(info.check_code(), "ffff0308");
        assert_eq!(info.app_size_kb(), 224);
        assert!(decode_board_firmware_info(&p[..40]).is_none());
    }
}
