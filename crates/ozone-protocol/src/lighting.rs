use crate::{packets, InvalidSetting, Report, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum Effect {
    Static = 0x01,
    PressOn = 0x02,
    PressOff = 0x03,
    Sparkle = 0x04,
    Rain = 0x05,
    Colors = 0x06,
    Breathing = 0x07,
    Spectrum = 0x08,
    CenterWave = 0x09,
    VerticalWave = 0x0A,
    HorizontalWave = 0x0B,
    Rotating = 0x0C,
    Explosion = 0x0D,
    Start = 0x0E,
    Ripple = 0x0F,
    Snake = 0x10,
    Pulse = 0x11,
    Disco = 0x12,
    Lines = 0x13,
    Custom = 0x80,
}

impl Effect {
    pub const ALL: [Self; 20] = [
        Self::Static,
        Self::PressOn,
        Self::PressOff,
        Self::Sparkle,
        Self::Rain,
        Self::Colors,
        Self::Breathing,
        Self::Spectrum,
        Self::CenterWave,
        Self::VerticalWave,
        Self::HorizontalWave,
        Self::Rotating,
        Self::Explosion,
        Self::Start,
        Self::Ripple,
        Self::Snake,
        Self::Pulse,
        Self::Disco,
        Self::Lines,
        Self::Custom,
    ];

    fn index(self) -> usize {
        match self {
            Self::Custom => Self::ALL.len() - 1,
            _ => self as usize - 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum Direction {
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectSettings {
    pub color: Rgb,
    pub rainbow: bool,
    pub brightness: u8,
    pub speed: u8,
    pub direction: Direction,
}

impl EffectSettings {
    fn defaults_for(effect: Effect) -> Self {
        Self {
            color: Rgb::new(0, 0, 255),
            rainbow: !matches!(
                effect,
                Effect::Static
                    | Effect::Colors
                    | Effect::Breathing
                    | Effect::Spectrum
                    | Effect::Custom
            ),
            brightness: 16,
            speed: 12,
            direction: Direction::Right,
        }
    }

    fn record(self, effect: Effect) -> Result<[u8; 16], InvalidSetting> {
        if self.brightness > 16 || self.speed > 16 {
            return Err(InvalidSetting::EffectLevel);
        }
        let (color, speed) = if effect == Effect::Custom {
            (Rgb::new(0, 0, 0), 0)
        } else {
            (self.color, self.speed)
        };
        Ok([
            effect as u8,
            color.r,
            color.g,
            color.b,
            0,
            0,
            0,
            0,
            u8::from(self.rainbow),
            self.brightness,
            speed,
            self.direction as u8,
            0,
            0,
            0xAA,
            0x55,
        ])
    }
}

pub const LED_SLOTS: usize = 144;

/// Tabla completa de iluminación. Cada envío sustituye sus 18 informes.
#[derive(Debug, Clone)]
pub struct Lighting {
    pub active: Effect,
    settings: [EffectSettings; 20],
    colors: [Rgb; LED_SLOTS],
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            active: Effect::Static,
            settings: Effect::ALL.map(EffectSettings::defaults_for),
            colors: [Rgb::new(0, 0, 0); LED_SLOTS],
        }
    }
}

impl Lighting {
    pub fn effect(&self, effect: Effect) -> &EffectSettings {
        &self.settings[effect.index()]
    }

    pub fn effect_mut(&mut self, effect: Effect) -> &mut EffectSettings {
        &mut self.settings[effect.index()]
    }

    pub fn set_key_color(&mut self, index: usize, color: Rgb) -> Result<(), InvalidSetting> {
        *self.colors.get_mut(index).ok_or(InvalidSetting::LedIndex)? = color;
        Ok(())
    }

    pub fn fill_key_colors(&mut self, color: Rgb) {
        self.colors.fill(color);
    }

    pub fn encode(&self) -> Result<[Report; 18], InvalidSetting> {
        let mut reports = [[0; 64]; 18];
        for (index, effect) in Effect::ALL.into_iter().enumerate() {
            let offset = index % 4 * 16;
            reports[index / 4][offset..offset + 16]
                .copy_from_slice(&self.effect(effect).record(effect)?);
        }
        let mut keys = [0; LED_SLOTS * 4];
        for (slot, &color) in keys.as_chunks_mut::<4>().0.iter_mut().zip(&self.colors) {
            slot.copy_from_slice(&[0x80, color.r, color.g, color.b]);
        }
        for (report, data) in reports[8..17].iter_mut().zip(packets(&keys)) {
            *report = data;
        }
        reports[17][..16].copy_from_slice(&self.effect(self.active).record(self.active)?);
        Ok(reports)
    }
}
