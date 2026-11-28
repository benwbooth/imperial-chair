use imperial_protocol::{
    AirbagZone, ChairCommand, ChairHardwareInfo, ChairStatus, FocusZone, HeatZone,
    LowerMechTechnique, MassageTechnique, MassageWidth, MechSelector, BoardVersion,
};

pub fn demo_hardware_info() -> ChairHardwareInfo {
    ChairHardwareInfo {
        model: "RT8801A (Demo)".into(),
        sub_model: "NONE".into(),
        region: "US047".into(),
    }
}

pub fn demo_board_versions() -> Vec<BoardVersion> {
    vec![
        BoardVersion { addr: 0x01, name: "Mainboard (RT_Main)".into(), version: "v1.1.14".into() },
        BoardVersion { addr: 0x0F, name: "Tablet UI (RT_UserInterface)".into(), version: "v1.30.8".into() },
        BoardVersion { addr: 0xA4, name: "Upper Syner-D Mech (RT_UpCore)".into(), version: "v2.11.0".into() },
        BoardVersion { addr: 0xA6, name: "Lower Syner-D Mech (RT_DownCore)".into(), version: "v2.11.1".into() },
        BoardVersion { addr: 0xC4, name: "Health / ECG Sensor (RT_ECG)".into(), version: "v1.2.0".into() },
        BoardVersion { addr: 0xA0, name: "Lower Leg Unit (RT_Leg)".into(), version: "v1.8.0".into() },
    ]
}

pub fn apply_demo_command(status: &mut ChairStatus, cmd: ChairCommand) {
    match cmd {
        ChairCommand::Power { on } => {
            status.powered_on = on;
            status.running_state = if on { 2 } else { 0 };
            if on && status.remain_seconds == 0 {
                status.remain_seconds = 1200;
            }
            if !on {
                status.paused = false;
                status.auto_program_id = 0;
                status.upper_manual_mode = 0;
                status.lower_manual_mode = 0;
                status.remain_seconds = 0;
            }
        }
        ChairCommand::Pause { paused } => {
            status.paused = paused;
        }
        ChairCommand::AutoProgram { program_id } => {
            status.powered_on = true;
            status.running_state = 2;
            status.paused = false;
            status.auto_program_id = program_id;
            status.upper_manual_mode = 0;
            if status.remain_seconds == 0 {
                status.remain_seconds = 1200;
            }
        }
        ChairCommand::UpperTechnique { technique } => {
            status.powered_on = true;
            status.running_state = 2;
            status.auto_program_id = 0;
            status.upper_manual_mode = match technique {
                MassageTechnique::Knead => 1,
                MassageTechnique::KneadReverse => 2,
                MassageTechnique::Tap => 3,
                MassageTechnique::Knock => 4,
                MassageTechnique::Sync => 5,
                MassageTechnique::KneadRub => 7,
                MassageTechnique::Shiatsu => 10,
                MassageTechnique::BoneRelax => 11,
                MassageTechnique::TappingRhythm => 13,
                MassageTechnique::Tuina => 14,
                MassageTechnique::TappingVariable => 25,
                MassageTechnique::Shiatsu4D => 26,
            };
        }
        ChairCommand::LowerTechnique { technique } => {
            status.powered_on = true;
            status.running_state = 2;
            status.lower_manual_mode = match technique {
                LowerMechTechnique::Knead => 1,
                LowerMechTechnique::Tap => 3,
                LowerMechTechnique::Knock => 4,
                LowerMechTechnique::Sync => 5,
            };
        }
        ChairCommand::FocusZone { mech, zone } => {
            let v = match zone {
                FocusZone::Whole => 1,
                FocusZone::Partial => 2,
                FocusZone::Point => 3,
            };
            match mech {
                MechSelector::Both => {
                    status.upper_focus_zone = v;
                    status.lower_focus_zone = v;
                }
                MechSelector::Upper => status.upper_focus_zone = v,
                MechSelector::Lower => status.lower_focus_zone = v,
            }
        }
        ChairCommand::Width { width } => {
            status.width_level = match width {
                MassageWidth::Narrow => 1,
                MassageWidth::Medium => 2,
                MassageWidth::Wide => 3,
            };
        }
        ChairCommand::Speed { mech, level } => {
            let l = level.clamp(1, 6);
            match mech {
                MechSelector::Both => {
                    status.upper_speed = l;
                    status.lower_speed = l;
                }
                MechSelector::Upper => status.upper_speed = l,
                MechSelector::Lower => status.lower_speed = l,
            }
        }
        ChairCommand::Strength4D { level } => {
            status.strength_4d = level.min(5);
            status.strength_3d = level.min(5);
        }
        ChairCommand::AirbagToggle { zone, on } => {
            if !on {
                status.air_all_level = 0;
                status.air_shoulder_level = 0;
                status.air_arm_level = 0;
                status.air_back_level = 0;
                status.air_hip_level = 0;
                status.air_leg_level = 0;
                status.air_foot_level = 0;
            } else {
                let default_lvl = 3;
                match zone {
                    AirbagZone::All => status.air_all_level = default_lvl,
                    AirbagZone::Shoulder => status.air_shoulder_level = default_lvl,
                    AirbagZone::Arm => status.air_arm_level = default_lvl,
                    AirbagZone::Back => status.air_back_level = default_lvl,
                    AirbagZone::Hips => status.air_hip_level = default_lvl,
                    AirbagZone::CalfLeg => status.air_leg_level = default_lvl,
                    AirbagZone::Foot => status.air_foot_level = default_lvl,
                }
            }
        }
        ChairCommand::AirbagStrength { zone, level } => {
            let l = level.min(5);
            match zone {
                AirbagZone::All => status.air_all_level = l,
                AirbagZone::Shoulder => status.air_shoulder_level = l,
                AirbagZone::Arm => status.air_arm_level = l,
                AirbagZone::Back => status.air_back_level = l,
                AirbagZone::Hips => status.air_hip_level = l,
                AirbagZone::CalfLeg => status.air_leg_level = l,
                AirbagZone::Foot => status.air_foot_level = l,
            }
        }
        ChairCommand::Heat { zone, level } => {
            let l = level.min(3);
            match zone {
                HeatZone::All => {
                    status.heat_all = l;
                    status.heat_back = l;
                    status.heat_foot = l;
                }
                HeatZone::Back => status.heat_back = l,
                HeatZone::Calf => status.heat_calf = l,
                HeatZone::Foot => status.heat_foot = l,
                HeatZone::Core => status.heat_core = l,
            }
        }
        ChairCommand::FootRollers { speed } => {
            status.foot_roller_speed = speed.min(3);
            status.foot_roller_on = speed > 0;
        }
        ChairCommand::CalfRollers { speed } => {
            status.calf_roller_speed = speed.min(3);
        }
        ChairCommand::ZeroGravity { position } => {
            status.zero_gravity = position.min(2);
        }
        ChairCommand::SessionTimer { minutes } => {
            status.remain_seconds = (minutes as u16) * 60;
            status.timer_setting_code = match minutes {
                10 => 1,
                20 => 2,
                30 => 3,
                _ => 2,
            };
        }
        ChairCommand::LedLights { on } => status.led_on = on,
        ChairCommand::SleepMode { on } => status.sleep_mode = on,
        ChairCommand::VoiceControl { on } => status.voice_control = on,
        ChairCommand::VoiceSpeech { on } => status.voice_speech = on,
        ChairCommand::ChildLock { on } => status.child_lock = on,
        ChairCommand::RockingChair { on } => status.rocking_chair = on,
        ChairCommand::Volume { level } => status.volume = level.min(9),
        ChairCommand::Actuator { .. } | ChairCommand::SkipShoulderAdjust => {}
    }
}
