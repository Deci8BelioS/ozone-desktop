#[path = "keyboard_art.rs"]
mod art;

use crate::{
    keyboard_map,
    preview_effects::{self, Strike},
    Draft,
};
use gpui::{canvas, div, point, prelude::*, px, rgb, rgba, Context, MouseButton, Pixels, Point};
use std::{cell::Cell, collections::BTreeSet, rc::Rc, time::Instant};

#[derive(Clone, Copy)]
struct Key {
    label: &'static str,
    width: f32,
}

const fn key(label: &'static str, width: f32) -> Key {
    Key { label, width }
}

const fn gap(width: f32) -> Key {
    key("", width)
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Layout {
    SpanishIso,
    UsAnsi,
}

const ROWS: &[&[Key]] = &[
    &[
        key("Esc", 1.0),
        gap(1.0),
        key("F1", 1.0),
        key("F2", 1.0),
        key("F3", 1.0),
        key("F4", 1.0),
        gap(0.5),
        key("F5", 1.0),
        key("F6", 1.0),
        key("F7", 1.0),
        key("F8", 1.0),
        gap(0.5),
        key("F9", 1.0),
        key("F10", 1.0),
        key("F11", 1.0),
        key("F12", 1.0),
        gap(0.5),
        key("Prt", 1.0),
        key("Scr", 1.0),
        key("Pau", 1.0),
    ],
    &[
        key("º", 1.0),
        key("1", 1.0),
        key("2", 1.0),
        key("3", 1.0),
        key("4", 1.0),
        key("5", 1.0),
        key("6", 1.0),
        key("7", 1.0),
        key("8", 1.0),
        key("9", 1.0),
        key("0", 1.0),
        key("'", 1.0),
        key("¡", 1.0),
        key("←", 2.0),
        gap(0.5),
        key("Ins", 1.0),
        key("Ini", 1.0),
        key("ReP", 1.0),
    ],
    &[
        key("Tab", 1.5),
        key("Q", 1.0),
        key("W", 1.0),
        key("E", 1.0),
        key("R", 1.0),
        key("T", 1.0),
        key("Y", 1.0),
        key("U", 1.0),
        key("I", 1.0),
        key("O", 1.0),
        key("P", 1.0),
        key("`", 1.0),
        key("+", 1.0),
        key("↵", 1.5),
        gap(0.5),
        key("Supr", 1.0),
        key("Fin", 1.0),
        key("AvP", 1.0),
    ],
    &[
        key("Bloq", 1.75),
        key("A", 1.0),
        key("S", 1.0),
        key("D", 1.0),
        key("F", 1.0),
        key("G", 1.0),
        key("H", 1.0),
        key("J", 1.0),
        key("K", 1.0),
        key("L", 1.0),
        key("Ñ", 1.0),
        key("´", 1.0),
        key("Ç", 1.0),
        key("↵", 1.25),
    ],
    &[
        key("Mayús", 1.25),
        key("< >", 1.0),
        key("Z", 1.0),
        key("X", 1.0),
        key("C", 1.0),
        key("V", 1.0),
        key("B", 1.0),
        key("N", 1.0),
        key("M", 1.0),
        key(",", 1.0),
        key(".", 1.0),
        key("-", 1.0),
        key("Mayús", 2.75),
        gap(1.5),
        key("↑", 1.0),
    ],
    &[
        key("Ctrl", 1.25),
        key("Win", 1.25),
        key("Alt", 1.25),
        key("Espacio", 6.25),
        key("AltGr", 1.25),
        key("Fn", 1.25),
        key("Menú", 1.25),
        key("Ctrl", 1.25),
        gap(0.5),
        key("←", 1.0),
        key("↓", 1.0),
        key("→", 1.0),
    ],
];

fn display_key(layout: Layout, row: usize, position: usize, mut item: Key) -> Option<Key> {
    if layout == Layout::SpanishIso || item.label.is_empty() {
        return Some(item);
    }
    if item.label == "↵" {
        return Some(if row == 2 {
            key("\\", 1.5)
        } else {
            key("Enter", 2.25)
        });
    }
    if matches!(item.label, "Ç" | "< >") {
        return None;
    }
    if (row, position) == (4, 0) {
        item.width = 2.25;
    }
    item.label = match (row, item.label) {
        (1, "º") => "`",
        (1, "'") => "-",
        (1, "¡") => "=",
        (2, "`") => "[",
        (2, "+") => "]",
        (3, "Ñ") => ";",
        (3, "´") => "'",
        (4, "-") => "/",
        (_, "Mayús") => "Shift",
        (_, "Bloq") => "Caps",
        (_, "AltGr") => "Alt",
        (_, "Espacio") => "Space",
        (_, "Menú") => "Menu",
        (_, "Supr") => "Del",
        (_, "Ini") => "Home",
        (_, "Fin") => "End",
        (_, "ReP") => "PgUp",
        (_, "AvP") => "PgDn",
        (_, label) => label,
    };
    Some(item)
}

#[derive(Clone, Copy)]
struct Cap {
    key: Key,
    modifier: Option<&'static str>,
    slot: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: bool,
}

impl Cap {
    fn intersects(self, a: (f32, f32), b: (f32, f32)) -> bool {
        self.x <= a.0.max(b.0)
            && self.x + self.w >= a.0.min(b.0)
            && self.y <= a.1.max(b.1)
            && self.y + self.h >= a.1.min(b.1)
    }
}

fn caps(layout: Layout, unit: f32) -> Vec<Cap> {
    let mut caps = Vec::new();
    for (row, keys) in ROWS.iter().enumerate() {
        let y = 12.0 + unit * (row as f32 * 1.1 + if row == 0 { 0.0 } else { 0.25 });
        let mut x = 12.0;
        for (position, &key) in keys.iter().enumerate() {
            let Some(key) = display_key(layout, row, position, key) else {
                continue;
            };
            let w = key.width * unit;
            if let Some(slot) = keyboard_map::led(layout, row, position) {
                let iso_top = layout == Layout::SpanishIso && key.label == "↵" && row == 2;
                let iso_lower = layout == Layout::SpanishIso && key.label == "↵" && row == 3;
                let lift = if iso_lower { unit * 0.1 + 4.0 } else { 0.0 };
                let left_inset = if iso_lower { 2.0 } else { 0.0 };
                caps.push(Cap {
                    key,
                    modifier: match (row, position) {
                        (4, 0) => Some("shift"),
                        (4, 12) => Some("rightshift"),
                        (5, 0) => Some("ctrl"),
                        (5, 2) => Some("alt"),
                        (5, 4) => Some("rightalt"),
                        (5, 7) => Some("rightctrl"),
                        _ => None,
                    },
                    slot,
                    x: x + 2.0 + left_inset,
                    y: y + 2.0 - lift,
                    w: w - 4.0 - left_inset,
                    h: unit - 4.0 + lift,
                    label: !iso_top,
                });
            }
            x += w;
        }
    }
    caps
}

pub struct Geometry {
    layout: Layout,
    unit: f32,
    caps: Rc<[Cap]>,
    legends: Rc<art::Legends>,
}

impl Geometry {
    pub fn new(layout: Layout, unit: f32) -> Self {
        Self {
            layout,
            unit,
            caps: caps(layout, unit).into(),
            legends: Rc::new(art::Legends::default()),
        }
    }

    pub fn refresh(&mut self, layout: Layout, unit: f32) {
        if self.layout != layout || self.unit != unit {
            self.layout = layout;
            self.unit = unit;
            self.caps = caps(layout, unit).into();
        }
    }
}

pub fn label(slot: usize, layout: Layout) -> Option<&'static str> {
    caps(layout, 1.0)
        .into_iter()
        .find(|cap| cap.slot == slot)
        .map(|cap| cap.key.label)
}

pub fn all_slots(layout: Layout) -> impl Iterator<Item = usize> {
    caps(layout, 1.0).into_iter().map(|cap| cap.slot)
}

#[derive(Clone, Copy)]
pub enum Group {
    Letters,
    Function,
    Navigation,
}

pub fn group_slots(layout: Layout, group: Group) -> BTreeSet<usize> {
    caps(layout, 1.0)
        .into_iter()
        .filter(|cap| match group {
            Group::Letters => {
                cap.key.label.chars().count() == 1
                    && cap
                        .key
                        .label
                        .chars()
                        .next()
                        .is_some_and(char::is_alphabetic)
            }
            Group::Function => (2..=13).contains(&cap.slot),
            Group::Navigation => (99..=102).contains(&cap.slot) || (116..=121).contains(&cap.slot),
        })
        .map(|cap| cap.slot)
        .collect()
}

#[derive(Default)]
pub struct Selection {
    pub slots: BTreeSet<usize>,
    pub caps_lock: bool,
    pub modifiers: gpui::Modifiers,
    #[cfg(windows)]
    pub pending_left_ctrl: bool,
    pulses: std::collections::BTreeMap<usize, Instant>,
    drag: Option<Drag>,
    pub strike: Option<Strike>,
    hovered: Option<usize>,
    hover_transition: Option<(Option<usize>, Instant)>,
}

#[derive(Clone, Copy)]
struct Drag {
    from: (f32, f32),
    to: (f32, f32),
    toggle: bool,
    add: bool,
}

impl Drag {
    fn moved(self) -> bool {
        (self.from.0 - self.to.0)
            .abs()
            .max((self.from.1 - self.to.1).abs())
            >= 4.0
    }
}

impl Selection {
    const PRESS_FADE: std::time::Duration = std::time::Duration::from_millis(220);

    fn pulse(&self, slot: usize) -> f32 {
        self.pulses.get(&slot).map_or(0., |since| {
            let progress = since.elapsed().as_secs_f32() / Self::PRESS_FADE.as_secs_f32();
            (1. - progress).max(0.).powi(2)
        })
    }

    fn hover(&mut self, hit: Option<usize>) -> bool {
        if self.hovered == hit {
            return false;
        }
        self.hover_transition = Some((self.hovered, Instant::now()));
        self.hovered = hit;
        true
    }

    pub fn animating(&self) -> bool {
        self.hover_transition
            .is_some_and(|(_, since)| since.elapsed() < crate::design::TRANSITION)
            || self
                .pulses
                .values()
                .any(|since| since.elapsed() < Self::PRESS_FADE)
    }

    pub fn select(&mut self, slot: usize) {
        self.slots.clear();
        self.slots.insert(slot);
    }

    fn finish(&mut self, point: (f32, f32), keys: &[Cap]) {
        let Some(mut drag) = self.drag.take() else {
            return;
        };
        drag.to = point;
        let hits: BTreeSet<_> = keys
            .iter()
            .filter(|cap| cap.intersects(drag.from, drag.to))
            .map(|cap| cap.slot)
            .collect();
        if drag.toggle && !drag.moved() {
            for slot in hits {
                if !self.slots.remove(&slot) {
                    self.slots.insert(slot);
                }
            }
        } else {
            if !drag.add && !drag.toggle {
                self.slots.clear();
            }
            self.slots.extend(hits);
        }
    }
}

pub fn physical_press(
    geometry: &Geometry,
    selection: &mut Selection,
    draft: &Draft,
    key: &str,
) -> bool {
    let key = key.to_lowercase();
    let mut keys = geometry.caps.iter().copied().filter(|cap| cap.label);
    let cap = keys
        .clone()
        .find(|cap| input_label(*cap).eq_ignore_ascii_case(&key))
        .or_else(|| {
            if geometry.layout != Layout::SpanishIso {
                return None;
            }
            keys.find(|cap| spanish_shifted_legend(input_label(*cap)) == Some(key.as_str()))
        });
    let Some(cap) = cap else {
        return false;
    };
    let now = Instant::now();
    selection.pulses.insert(cap.slot, now);
    if preview_effects::reactive(draft.effect)
        && !selection
            .strike
            .is_some_and(|strike| strike.released.is_none())
    {
        let unit = geometry.unit;
        selection.strike = Some(Strike {
            position: (
                (cap.x + cap.w * 0.5) / (unit * 18.5 + 24.),
                (cap.y + cap.h * 0.5) / (unit * 6.8 + 24.),
            ),
            slot: cap.slot,
            started: now,
            released: Some(now),
        });
    }
    true
}

fn input_label(cap: Cap) -> &'static str {
    if let Some(modifier) = cap.modifier {
        return modifier;
    }
    match cap.key.label {
        "↵" => "enter",
        "←" if cap.w > cap.h * 1.5 => "backspace",
        "←" => "left",
        "↓" => "down",
        "→" => "right",
        "↑" => "up",
        "Esc" => "escape",
        "Bloq" | "Caps" => "capslock",
        "Espacio" => "space",
        "Menú" => "menu",
        "Ins" => "insert",
        "Ini" => "home",
        "Fin" => "end",
        "Supr" | "Del" => "delete",
        "ReP" | "PgUp" => "pageup",
        "AvP" | "PgDn" => "pagedown",
        "Prt" => "printscreen",
        "Scr" => "scrolllock",
        "Pau" => "pause",
        "< >" => "<",
        "Ñ" => "ñ",
        "Ç" => "ç",
        label => label,
    }
}

pub fn modifier_side(key: &'static str) -> &'static str {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn GetKeyState(key: i32) -> i16;
        }

        let (virtual_key, right) = match key {
            "shift" => (0xa1, "rightshift"), // VK_RSHIFT
            "ctrl" => (0xa3, "rightctrl"),   // VK_RCONTROL
            "alt" => (0xa5, "rightalt"),     // VK_RMENU
            _ => return key,
        };
        // The high bit reflects the key state for this thread's input queue.
        if unsafe { GetKeyState(virtual_key) } < 0 {
            return right;
        }
    }
    key
}

#[cfg(windows)]
pub const WINDOWS_PREVIEW_KEYS: [(i32, &str); 4] = [
    (0xa5, "rightalt"),    // VK_RMENU
    (0x2c, "printscreen"), // VK_SNAPSHOT
    (0x91, "scrolllock"),  // VK_SCROLL
    (0x13, "pause"),       // VK_PAUSE
];

#[cfg(windows)]
pub fn windows_key_pressed(virtual_key: i32) -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(key: i32) -> i16;
    }

    // The high bit reports whether the key is currently held.
    unsafe { GetAsyncKeyState(virtual_key) < 0 }
}

#[cfg(windows)]
pub fn right_alt_pressed() -> bool {
    const VK_RMENU: i32 = 0xa5;
    windows_key_pressed(VK_RMENU)
}

pub fn view(
    draft: &Draft,
    current: &Selection,
    geometry: &Geometry,
    editing: bool,
    accent: u32,
    elapsed: f32,
    language: &crate::Language,
    cx: &mut Context<crate::Desktop>,
) -> impl IntoElement {
    let origin = Rc::new(Cell::new(point(px(0.), px(0.))));
    let measure = origin.clone();
    let press = origin.clone();
    let movement = origin.clone();
    let drag = current.drag.filter(|drag| editing && drag.moved());
    let unit = geometry.unit;
    let hover_caps = geometry.caps.clone();
    let release_caps = geometry.caps.clone();
    let reaction_caps = geometry.caps.clone();
    let width = unit * 18.5 + 24.0;
    let height = unit * 6.8 + 24.0;
    let caps_lock = current.caps_lock;
    let iso_enter = if geometry.layout == Layout::SpanishIso {
        let mut halves = geometry
            .caps
            .iter()
            .filter(|cap| cap.key.label == "↵")
            .copied();
        halves.next().zip(halves.next())
    } else {
        None
    };
    let (previous_hover, hover_progress) =
        current
            .hover_transition
            .map_or((None, 1.), |(before, since)| {
                let progress = (since.elapsed().as_secs_f32()
                    / crate::design::TRANSITION.as_secs_f32())
                .min(1.);
                (before, 1. - (1. - progress).powi(3))
            });
    let keys: Vec<_> = geometry
        .caps
        .iter()
        .copied()
        .filter(|cap| cap.label)
        .map(|cap| {
            let selected = match drag {
                Some(drag) => {
                    cap.intersects(drag.from, drag.to)
                        || (cap.key.label == "↵"
                            && iso_enter
                                .is_some_and(|(upper, _)| upper.intersects(drag.from, drag.to)))
                        || ((drag.add || drag.toggle) && current.slots.contains(&cap.slot))
                }
                None => editing && current.slots.contains(&cap.slot),
            };
            let hover = if current.hovered == Some(cap.slot) {
                hover_progress
            } else if previous_hover == Some(cap.slot) {
                1. - hover_progress
            } else {
                0.
            };
            let position = (
                (cap.x + cap.w * 0.5) / width,
                (cap.y + cap.h * 0.5) / height,
            );
            let light = preview_effects::sample(draft, cap.slot, position, elapsed, current.strike);
            art::KeyArt {
                cap,
                light,
                selected,
                hover,
                pulse: current.pulse(cap.slot),
            }
        })
        .collect();
    let legends = geometry.legends.clone();
    let iso = geometry.layout == Layout::SpanishIso;
    let style = art::Style {
        unit,
        iso,
        accent,
        caps_lock,
        pulse_effect: draft.effect == ozone_keyboard::Effect::Pulse,
        fn_legends: art::fn_legends(language, unit < 30.),
    };
    let mut board = div()
        .relative()
        .flex_shrink_0()
        .w(px(width))
        .h(px(height))
        .rounded_lg()
        .child(
            canvas(
                move |bounds, _, _| measure.set(bounds.origin),
                move |bounds, _, window, _| {
                    art::paint(window, bounds, &keys, iso_enter, &legends, &style)
                },
            )
            .absolute()
            .size_full(),
        );
    if let Some(drag) = drag {
        let x = drag.from.0.min(drag.to.0).clamp(0.0, width);
        let y = drag.from.1.min(drag.to.1).clamp(0.0, height);
        let w = drag.from.0.max(drag.to.0).clamp(x, width) - x;
        let h = drag.from.1.max(drag.to.1).clamp(y, height) - y;
        board = board.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(w))
                .h(px(h))
                .rounded_sm()
                .bg(rgba((accent << 8) | 0x30))
                .border_1()
                .border_color(rgb(accent)),
        );
    }
    let finish = move |this: &mut crate::Desktop,
                       event: &gpui::MouseUpEvent,
                       window: &mut gpui::Window,
                       cx: &mut Context<crate::Desktop>| {
        if editing {
            if this.selection.drag.is_some() {
                this.selection
                    .finish(relative(event.position, origin.get()), &release_caps);
                this.update_selected_colour(window, cx);
                cx.notify();
            }
        } else if let Some(strike) = this
            .selection
            .strike
            .as_mut()
            .filter(|strike| strike.released.is_none())
        {
            strike.released = Some(Instant::now());
            cx.notify();
        }
    };
    board
        .id("keyboard-canvas")
        .focusable()
        .tab_stop(true)
        .on_key_down(
            cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                if !editing || this.busy || this.confirm.is_some() {
                    return;
                }
                let key = &event.keystroke;
                if key.key == "a" && (key.modifiers.control || key.modifiers.platform) {
                    this.selection.slots = all_slots(this.layout()).collect();
                } else if key.key == "escape" {
                    this.selection.slots.clear();
                    this.selection.drag = None;
                } else {
                    return;
                }
                this.update_selected_colour(window, cx);
                cx.stop_propagation();
                cx.notify();
            }),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                if this.busy || this.confirm.is_some() {
                    return;
                }
                let from = relative(event.position, press.get());
                let toggle = event.modifiers.control || event.modifiers.platform;
                let add = event.modifiers.shift;
                if editing {
                    this.selection.drag = Some(Drag {
                        from,
                        to: from,
                        toggle,
                        add,
                    });
                    cx.notify();
                } else if !toggle && !add && preview_effects::reactive(this.draft.effect) {
                    if let Some(cap) = reaction_caps.iter().find(|cap| cap.intersects(from, from)) {
                        this.selection.strike = Some(Strike {
                            position: (from.0 / width, from.1 / height),
                            slot: cap.slot,
                            started: Instant::now(),
                            released: None,
                        });
                        cx.notify();
                    }
                }
            }),
        )
        .on_hover(cx.listener(|this, inside: &bool, _, cx| {
            if !inside && this.selection.hover(None) {
                cx.notify();
            }
        }))
        .on_mouse_move(
            cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                let at = relative(event.position, movement.get());
                if let Some(drag) = this.selection.drag.as_mut() {
                    drag.to = at;
                    cx.notify();
                } else {
                    let hit = hover_caps
                        .iter()
                        .find(|cap| cap.intersects(at, at))
                        .map(|cap| cap.slot);
                    if this.selection.hover(hit) {
                        cx.notify();
                    }
                }
            }),
        )
        .on_mouse_up(MouseButton::Left, cx.listener(finish.clone()))
        .on_mouse_up_out(MouseButton::Left, cx.listener(finish))
}

fn spanish_shifted_legend(label: &str) -> Option<&'static str> {
    Some(match label {
        "º" => "ª",
        "1" => "!",
        "2" => "\"",
        "3" => "·",
        "4" => "$",
        "5" => "%",
        "6" => "&",
        "7" => "/",
        "8" => "(",
        "9" => ")",
        "0" => "=",
        "'" => "?",
        "¡" => "¿",
        "`" => "^",
        "+" => "*",
        "´" => "¨",
        "," => ";",
        "." => ":",
        "-" => "_",
        "<" => ">",
        _ => return None,
    })
}

fn adjacent((x, y): (f32, f32), (other_x, other_y): (f32, f32), radius: f32) -> (f32, f32) {
    let length = (other_x - x).hypot(other_y - y);
    if length <= f32::EPSILON {
        return (x, y);
    }
    let fraction = radius.min(length / 2.0) / length;
    (x + (other_x - x) * fraction, y + (other_y - y) * fraction)
}

fn relative(position: Point<Pixels>, origin: Point<Pixels>) -> (f32, f32) {
    (
        f32::from(position.x - origin.x),
        f32::from(position.y - origin.y),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spanish_geometry_has_88_logical_keys_and_a_joined_enter() {
        let geometry = caps(Layout::SpanishIso, 36.0);
        assert_eq!(
            all_slots(Layout::SpanishIso).collect::<BTreeSet<_>>().len(),
            88
        );
        let halves: Vec<_> = geometry.iter().filter(|cap| cap.key.label == "↵").collect();
        assert_eq!(halves.len(), 2);
        assert!((halves[0].y + halves[0].h - halves[1].y).abs() < 0.01);
        let plus = geometry.iter().find(|cap| cap.key.label == "+").unwrap();
        let grave = geometry.iter().find(|cap| cap.key.label == "\x60").unwrap();
        assert_eq!((plus.w, plus.h), (grave.w, grave.h));
        assert_eq!((halves[0].y, halves[0].h), (plus.y, plus.h));
        assert!((halves[0].x - (plus.x + plus.w) - 4.0).abs() < 0.01);
        let cedilla = geometry.iter().find(|cap| cap.key.label == "Ç").unwrap();
        assert!((halves[1].x - (cedilla.x + cedilla.w) - 6.0).abs() < 0.01);
        assert!((halves[1].y + halves[1].h - cedilla.y - cedilla.h).abs() < 0.01);
        assert!((halves[0].x + halves[0].w - halves[1].x - halves[1].w).abs() < 0.01);
        assert_eq!(label(110, Layout::SpanishIso), Some("Ç"));
        assert_eq!(label(111, Layout::SpanishIso), Some("< >"));
    }

    #[test]
    fn physical_key_names_distinguish_backspace_left_and_iso_enter() {
        let geometry = caps(Layout::SpanishIso, 36.);
        for key in ["backspace", "left", "enter"] {
            assert_eq!(
                geometry
                    .iter()
                    .filter(|&&cap| cap.label && input_label(cap).eq_ignore_ascii_case(key))
                    .count(),
                1,
                "{key}",
            );
        }
    }

    #[test]
    fn right_modifiers_target_distinct_caps() {
        let geometry = caps(Layout::SpanishIso, 36.);
        for (left, right) in [
            ("shift", "rightshift"),
            ("ctrl", "rightctrl"),
            ("alt", "rightalt"),
        ] {
            let cap = |key| {
                geometry
                    .iter()
                    .find(|&&cap| input_label(cap) == key)
                    .unwrap()
            };
            assert_ne!(cap(left).slot, cap(right).slot);
            assert!(cap(right).x > cap(left).x);
        }
    }

    #[test]
    fn dragging_and_control_click_use_protocol_slots() {
        let geometry = caps(Layout::SpanishIso, 36.0);
        let center = |label| {
            let cap = geometry.iter().find(|cap| cap.key.label == label).unwrap();
            ((cap.x + cap.w / 2.0, cap.y + cap.h / 2.0), cap.slot)
        };
        let (a, a_slot) = center("A");
        let (s, s_slot) = center("S");
        let mut selection = Selection {
            drag: Some(Drag {
                from: a,
                to: a,
                toggle: false,
                add: false,
            }),
            ..Selection::default()
        };
        selection.finish(s, &geometry);
        assert_eq!(selection.slots, BTreeSet::from([a_slot, s_slot]));
        selection.drag = Some(Drag {
            from: a,
            to: a,
            toggle: true,
            add: false,
        });
        selection.finish(a, &geometry);
        assert_eq!(selection.slots, BTreeSet::from([s_slot]));
    }
}
