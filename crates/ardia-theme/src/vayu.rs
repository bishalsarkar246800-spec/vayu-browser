use crate::color::RgbaColor;

pub const WARM_CREAM: RgbaColor = RgbaColor::hex(0xF7F3E8);
pub const SAGE_OLIVE: RgbaColor = RgbaColor::hex(0x6E8B57);
pub const DEEP_PINE_TEAL: RgbaColor = RgbaColor::hex(0x28594E);
pub const OCHRE_GOLD: RgbaColor = RgbaColor::hex(0xE5B54F);
pub const PALE_MIST_BLUE: RgbaColor = RgbaColor::hex(0xB5CEDB);
pub const IMPASTO_INK: RgbaColor = RgbaColor::hex(0x1D2722);
pub const IMPASTO_MUTED: RgbaColor = RgbaColor::rgba8(40, 89, 78, 0.78);
pub const IMPASTO_GLASS_TINT: RgbaColor = RgbaColor::rgba8(247, 243, 232, 0.74);
pub const IMPASTO_SPECULAR_RIM: RgbaColor = RgbaColor::white(0.55);

pub const OBSIDIAN_BASE: RgbaColor = RgbaColor::hex(0x141918);
pub const OBSIDIAN_SURFACE: RgbaColor = RgbaColor::rgba8(20, 28, 26, 0.62);
pub const OBSIDIAN_INK: RgbaColor = RgbaColor::hex(0xF3F5F2);
pub const OBSIDIAN_MUTED: RgbaColor = RgbaColor::rgba8(181, 206, 219, 0.76);
pub const OBSIDIAN_SPECULAR_RIM: RgbaColor = RgbaColor::white(0.14);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VayuSkyPhase {
    MorningMist,
    WarmDaylight,
    GoldenSunset,
    TwilightDusk,
}

impl VayuSkyPhase {
    pub const fn from_hour(hour: u32) -> Self {
        match hour {
            5..=10 => Self::MorningMist,
            11..=16 => Self::WarmDaylight,
            17..=20 => Self::GoldenSunset,
            _ => Self::TwilightDusk,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::MorningMist => "Morning Mist",
            Self::WarmDaylight => "Warm Daylight",
            Self::GoldenSunset => "Golden Sunset",
            Self::TwilightDusk => "Twilight Dusk",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::MorningMist => "Fresh air, clear mind",
            Self::WarmDaylight => "Steady light, calm focus",
            Self::GoldenSunset => "Golden hour, unhurried pace",
            Self::TwilightDusk => "Quiet evening, low glare",
        }
    }

    pub const fn sky_stops(self, dark: bool) -> (RgbaColor, RgbaColor, RgbaColor) {
        if dark {
            return match self {
                Self::MorningMist => (
                    RgbaColor::hex(0x16222B),
                    RgbaColor::hex(0x22383B),
                    PALE_MIST_BLUE,
                ),
                Self::WarmDaylight => (
                    RgbaColor::hex(0x14211E),
                    RgbaColor::hex(0x213A32),
                    SAGE_OLIVE,
                ),
                Self::GoldenSunset => (
                    RgbaColor::hex(0x231B16),
                    RgbaColor::hex(0x3B2B1E),
                    OCHRE_GOLD,
                ),
                Self::TwilightDusk => (
                    RgbaColor::hex(0x10141C),
                    RgbaColor::hex(0x1C2E30),
                    PALE_MIST_BLUE,
                ),
            };
        }
        match self {
            Self::MorningMist => (PALE_MIST_BLUE, WARM_CREAM, SAGE_OLIVE),
            Self::WarmDaylight => (
                RgbaColor::hex(0xDCE7E2),
                WARM_CREAM,
                DEEP_PINE_TEAL,
            ),
            Self::GoldenSunset => (
                RgbaColor::hex(0xF1D59B),
                WARM_CREAM,
                OCHRE_GOLD,
            ),
            Self::TwilightDusk => (
                RgbaColor::hex(0xB8C7D4),
                RgbaColor::hex(0xE8E4D8),
                DEEP_PINE_TEAL,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_phase_maps_every_hour_of_the_day() {
        assert_eq!(VayuSkyPhase::from_hour(6), VayuSkyPhase::MorningMist);
        assert_eq!(VayuSkyPhase::from_hour(13), VayuSkyPhase::WarmDaylight);
        assert_eq!(VayuSkyPhase::from_hour(18), VayuSkyPhase::GoldenSunset);
        assert_eq!(VayuSkyPhase::from_hour(22), VayuSkyPhase::TwilightDusk);
        assert_eq!(VayuSkyPhase::from_hour(2), VayuSkyPhase::TwilightDusk);
    }

    #[test]
    fn impeller_and_obsidian_palettes_have_distinct_stops() {
        for phase in [
            VayuSkyPhase::MorningMist,
            VayuSkyPhase::WarmDaylight,
            VayuSkyPhase::GoldenSunset,
            VayuSkyPhase::TwilightDusk,
        ] {
            let light = phase.sky_stops(false);
            let dark = phase.sky_stops(true);
            assert_ne!(light.0, dark.0);
            assert!(!phase.label().is_empty());
            assert!(!phase.subtitle().is_empty());
        }
    }
}
