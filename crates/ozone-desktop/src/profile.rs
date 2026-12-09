use ozone_keyboard::{
    Direction, Effect, GameMode, InvalidSetting, KeyAction, MacroEvent, Profile, Rgb,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Draft {
    pub effect: Effect,
    pub color: [u8; 3],
    pub rainbow: bool,
    pub brightness: u8,
    pub enabled: bool,
    pub speed: u8,
    pub direction: Direction,
    pub base: [u8; 3],
    pub leds: BTreeMap<usize, [u8; 3]>,
    pub bindings: BTreeMap<usize, KeyAction>,
    pub macros: Vec<Vec<MacroEvent>>,
    pub game: GameMode,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            effect: Effect::HorizontalWave,
            color: [0, 170, 255],
            rainbow: false,
            brightness: 16,
            enabled: true,
            speed: 12,
            direction: Direction::Right,
            base: [0; 3],
            leds: BTreeMap::new(),
            bindings: BTreeMap::new(),
            macros: Vec::new(),
            game: GameMode::default(),
        }
    }
}

impl Draft {
    pub fn to_profile(&self, complete: bool) -> Result<Profile, InvalidSetting> {
        if self.brightness > 16 || self.speed > 16 {
            return Err(InvalidSetting::EffectLevel);
        }
        let mut profile = Profile::default();
        profile.lighting.active = self.effect;
        let settings = profile.lighting.effect_mut(self.effect);
        settings.color = rgb(self.color);
        settings.rainbow = self.rainbow;
        settings.brightness = if self.enabled { self.brightness } else { 1 };
        settings.speed = self.speed;
        settings.direction = self.direction;
        profile.lighting.fill_key_colors(rgb(self.base));
        for (&slot, &color) in &self.leds {
            profile.lighting.set_key_color(slot, rgb(color))?;
        }
        profile.lighting.encode()?;
        if complete {
            profile.macros.0 = self.macros.clone();
            for (&slot, &action) in &self.bindings {
                profile.keys.set(slot, action)?;
            }
            profile.game_mode = self.game;
            profile.macros.encode()?;
            profile.keys.encode(profile.macros.0.len())?;
        }
        Ok(profile)
    }

    pub fn same_lighting(&self, other: &Self) -> bool {
        self.effect == other.effect
            && self.color == other.color
            && self.rainbow == other.rainbow
            && self.brightness == other.brightness
            && self.enabled == other.enabled
            && self.speed == other.speed
            && self.direction == other.direction
            && self.base == other.base
            && self.leds == other.leds
    }
}

fn rgb([r, g, b]: [u8; 3]) -> Rgb {
    Rgb::new(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_profiles_migrate_and_lighting_disable_preserves_level() {
        let mut draft: Draft =
            serde_json::from_str(r#"{"effect":"Spectrum","brightness":11}"#).unwrap();
        assert!(draft.enabled);
        draft.enabled = false;
        assert_eq!(
            draft
                .to_profile(false)
                .unwrap()
                .lighting
                .effect(Effect::Spectrum)
                .brightness,
            1
        );
        assert_eq!(draft.brightness, 11);
        assert_eq!(
            serde_json::from_str::<Draft>(&serde_json::to_string(&draft).unwrap()).unwrap(),
            draft
        );
    }
}
