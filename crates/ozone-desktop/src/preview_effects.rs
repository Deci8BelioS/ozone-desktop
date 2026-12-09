use crate::{from_hsv, Draft};
use ozone_keyboard::{Direction, Effect};
use std::{f32::consts::TAU, time::Instant};

#[derive(Clone, Copy, Default)]
pub struct Light {
    pub rgb: [u8; 3],
    pub strength: f32,
}

#[derive(Clone, Copy)]
pub struct Strike {
    pub position: (f32, f32),
    pub slot: usize,
    pub started: Instant,
    pub released: Option<Instant>,
}

pub fn reactive(effect: Effect) -> bool {
    matches!(
        effect,
        Effect::PressOn | Effect::PressOff | Effect::Explosion | Effect::Ripple
    )
}

pub fn animated(draft: &Draft, strike: Option<Strike>) -> bool {
    if !draft.enabled || draft.brightness <= 1 {
        return false;
    }
    match draft.effect {
        Effect::Static | Effect::Custom => false,
        Effect::PressOn | Effect::PressOff => strike
            .and_then(|strike| strike.released)
            .is_some_and(|released| released.elapsed().as_secs_f32() < reaction_fade(draft.speed)),
        Effect::Explosion | Effect::Ripple => strike.is_some_and(|strike| {
            strike.started.elapsed().as_secs_f32() * rate(draft.speed) < 1.65
        }),
        _ => true,
    }
}

pub fn rate(speed: u8) -> f32 {
    0.24 + f32::from(speed) * 0.077
}

fn reaction_fade(speed: u8) -> f32 {
    0.32 / rate(speed).sqrt()
}

/// Approximate visual behavior only. This module has no connection to HID.
pub fn sample(
    draft: &Draft,
    slot: usize,
    (x, y): (f32, f32),
    time: f32,
    strike: Option<Strike>,
) -> Light {
    if !draft.enabled || draft.brightness <= 1 {
        return Light::default();
    }
    let reverse = matches!(draft.direction, Direction::Left | Direction::Up);
    let sign = if reverse { -1. } else { 1. };
    let axis = match draft.direction {
        Direction::Left | Direction::Right => x,
        Direction::Up | Direction::Down => y,
    };
    let phase = match draft.effect {
        Effect::HorizontalWave => x * 1.4 * sign - time,
        Effect::VerticalWave => y * 1.35 * sign - time,
        Effect::Rotating => (((y - 0.48) * 0.43).atan2(x - 0.5) / TAU) * sign - time,
        Effect::Rain => y * sign - time + noise(((x * 19.).round() as u32) + 71),
        Effect::CenterWave => (x - 0.5).hypot((y - 0.48) * 0.43) * 3.8 - time,
        Effect::Lines => axis * sign * 2.5 - time,
        _ => x - time,
    };
    let point = strike
        .filter(|strike| strike.slot == slot)
        .map_or(0., |strike| {
            strike.released.map_or(1., |released| {
                1. - smooth(
                    (released.elapsed().as_secs_f32() / reaction_fade(draft.speed)).clamp(0., 1.),
                )
            })
        });
    let normal = match draft.effect {
        Effect::Static | Effect::Custom | Effect::Spectrum | Effect::Colors => 1.,
        Effect::PressOn => point,
        Effect::PressOff => 1. - point,
        Effect::HorizontalWave | Effect::VerticalWave | Effect::Rotating => {
            0.12 + 0.88 * wave(phase).powi(2)
        }
        Effect::CenterWave => 0.07 + 0.93 * wave(phase).powi(5),
        Effect::Breathing => 0.025 + 0.975 * wave(time * 0.34 + 0.5).powf(1.7),
        Effect::Pulse => {
            let phase = x - time * 0.7;
            0.06 + 0.94 * wave(phase).powi(10)
        }
        Effect::Rain => 0.05 + 0.95 * wave(phase).powi(10),
        Effect::Sparkle => twinkle(slot as u32, time),
        Effect::Disco => 0.18 + 0.82 * twinkle((x * 7.) as u32 + 11 * (y * 3.) as u32, time * 1.5),
        Effect::Explosion | Effect::Ripple => strike.map_or(0., |strike| {
            let time = strike.started.elapsed().as_secs_f32() * rate(draft.speed);
            let distance = (x - strike.position.0).hypot((y - strike.position.1) * 0.43);
            let width = if draft.effect == Effect::Explosion {
                0.24
            } else {
                0.085
            };
            band(distance, time * 0.70, width) * (1. - (time / 1.65).clamp(0., 1.))
        }),
        Effect::Start => {
            let sweep = (time * 0.65).rem_euclid(1.) * 1.48 - 0.24;
            0.05 + 0.95 * band(x + (y - 0.5) * 0.26, sweep, 0.27)
        }
        Effect::Snake => {
            let row = (y * 6.4).floor();
            let travel =
                (row + if (row as u32).is_multiple_of(2) {
                    x
                } else {
                    1. - x
                }) / 6.;
            0.05 + 0.95 * wave(travel - time * 0.53).powi(18)
        }
        Effect::Lines => 0.07 + 0.93 * wave(phase).powi(11),
    };
    let hue = match draft.effect {
        Effect::Spectrum => time * 0.45,
        Effect::Colors => key_hue(slot) + time * (0.18 + 0.27 * noise(slot as u32 + 1)),
        Effect::HorizontalWave | Effect::VerticalWave | Effect::CenterWave | Effect::Rotating => {
            phase * 0.64
        }
        Effect::Breathing => (x.clamp(0., 0.999) * 6.).floor() / 6.,
        _ => key_hue(slot),
    };
    let rgb = match draft.effect {
        Effect::Custom => draft.leds.get(&slot).copied().unwrap_or(draft.base),
        Effect::Spectrum | Effect::Colors => rainbow(hue),
        Effect::Static => draft.color,
        _ if draft.rainbow => rainbow(hue),
        _ => draft.color,
    };
    Light {
        rgb,
        strength: normal.clamp(0., 1.) * (f32::from(draft.brightness - 1) / 15.).powf(0.82),
    }
}

fn key_hue(slot: usize) -> f32 {
    (slot * 61 % 149) as f32 / 149.
}

fn rainbow(turn: f32) -> [u8; 3] {
    from_hsv([turn.rem_euclid(1.) * 359.999, 94., 100.])
}

fn wave(turn: f32) -> f32 {
    0.5 + 0.5 * (turn * TAU).cos()
}

fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

fn band(value: f32, center: f32, width: f32) -> f32 {
    smooth((1. - (value - center).abs() / width).clamp(0., 1.))
}

fn noise(seed: u32) -> f32 {
    let hash = seed.wrapping_mul(0x9e3779b9);
    ((hash ^ (hash >> 16)) & 0x00ffffff) as f32 / 16_777_216.
}

fn twinkle(seed: u32, time: f32) -> f32 {
    let clock = time * 1.7 + noise(seed) * 8.;
    let cycle = clock.floor() as u32;
    let cell = clock.fract();
    let amplitude = noise(seed ^ cycle.wrapping_mul(277));
    0.055 + 0.945 * amplitude * band(cell, 0.5, 0.44).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_travels_across_the_keyboard_without_a_strike() {
        let draft = Draft {
            effect: Effect::Pulse,
            ..Draft::default()
        };
        let left = |time| sample(&draft, 1, (0.20, 0.3), time, None).strength;
        let right = |time| sample(&draft, 2, (0.70, 0.3), time, None).strength;
        assert!(animated(&draft, None));
        assert!(left(0.20 / 0.7) > right(0.20 / 0.7));
        assert!(right(0.70 / 0.7) > left(0.70 / 0.7));
    }

    #[test]
    fn spectrum_cycles_together_while_multicolour_cycles_per_key() {
        let mut draft = Draft {
            effect: Effect::Spectrum,
            ..Draft::default()
        };
        let left = (0.12, 0.3);
        let right = (0.7, 0.3);
        let initial = sample(&draft, 1, left, 0., None).rgb;
        assert_eq!(initial, sample(&draft, 2, right, 0., None).rgb);
        assert_ne!(initial, sample(&draft, 1, left, 0.3, None).rgb);
        draft.effect = Effect::Colors;
        assert!(animated(&draft, None));
        let first = sample(&draft, 1, left, 0., None);
        let second = sample(&draft, 2, right, 0., None);
        let later_first = sample(&draft, 1, left, 0.3, None);
        let later_second = sample(&draft, 2, right, 0.3, None);
        assert_ne!(first.rgb, second.rgb);
        assert_ne!(first.rgb, later_first.rgb);
        assert_ne!(second.rgb, later_second.rgb);
        assert_ne!(later_first.rgb, later_second.rgb);
        assert_eq!(first.strength, later_first.strength);
        assert_eq!(later_first.rgb, sample(&draft, 1, right, 0.3, None).rgb);
    }

    #[test]
    fn multicolour_breathing_keeps_its_zones_and_only_changes_brightness() {
        let draft = Draft {
            effect: Effect::Breathing,
            rainbow: true,
            ..Draft::default()
        };
        let left = sample(&draft, 1, (0.12, 0.3), 0., None);
        let later = sample(&draft, 1, (0.12, 0.3), 0.8, None);
        let neighbour = sample(&draft, 2, (0.15, 0.6), 0.8, None);
        let right = sample(&draft, 3, (0.7, 0.3), 0.8, None);
        assert_eq!(left.rgb, later.rgb);
        assert_ne!(left.strength, later.strength);
        assert_eq!(later.rgb, neighbour.rgb);
        assert_ne!(later.rgb, right.rgb);
        assert_eq!(later.strength, right.strength);
    }

    #[test]
    fn reactive_effects_change_only_the_pressed_key() {
        let position = (0.4, 0.5);
        let strike = Some(Strike {
            position,
            slot: 1,
            started: Instant::now(),
            released: None,
        });
        for (effect, pressed, unpressed) in [(Effect::PressOn, 1., 0.), (Effect::PressOff, 0., 1.)]
        {
            let draft = Draft {
                effect,
                ..Draft::default()
            };
            assert_eq!(sample(&draft, 1, position, 0., strike).strength, pressed);
            assert_eq!(sample(&draft, 2, position, 0., strike).strength, unpressed);
        }
    }
}
