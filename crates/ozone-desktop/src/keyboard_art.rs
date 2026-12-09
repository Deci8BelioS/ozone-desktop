use crate::{color_number, preview_effects::Light};
use gpui::{
    font, linear_color_stop, linear_gradient, point, px, rgb, rgba, size, Background, BorderStyle,
    Bounds, BoxShadow, Corners, Hsla, LineLayout, PathBuilder, Pixels, Point, TextRun, Window,
};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

pub(super) struct KeyArt {
    pub cap: super::Cap,
    pub light: Light,
    pub selected: bool,
    pub hover: f32,
}

pub(super) struct Style {
    pub unit: f32,
    pub iso: bool,
    pub accent: u32,
}

#[derive(Default)]
pub(super) struct Legends {
    lines: RefCell<HashMap<LegendKey, Arc<LineLayout>>>,
}

type LegendKey = (&'static str, u8, bool);

impl Legends {
    fn draw(
        &self,
        window: &mut Window,
        text: &'static str,
        center: Point<Pixels>,
        size: f32,
        color: Hsla,
        bold: bool,
    ) {
        let half_pixels = (size * 2.).round() as u8;
        let mut lines = self.lines.borrow_mut();
        let line = lines.entry((text, half_pixels, bold)).or_insert_with(|| {
            let mut family = font(".SystemUIFont");
            if bold {
                family = family.bold();
            }
            window.text_system().layout_line(
                text,
                px(f32::from(half_pixels) * 0.5),
                &[TextRun {
                    len: text.len(),
                    font: family,
                    color: rgb(0xffffff).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
                None,
            )
        });
        let baseline = center + point(-line.width / 2., (line.ascent - line.descent) / 2.);
        for run in &line.runs {
            for glyph in &run.glyphs {
                let _ = window.paint_glyph(
                    baseline + glyph.position,
                    run.font_id,
                    glyph.id,
                    line.font_size,
                    color,
                );
            }
        }
    }
}

pub(super) fn paint(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    keys: &[KeyArt],
    enter: Option<(super::Cap, super::Cap)>,
    legends: &Legends,
    Style { unit, iso, accent }: Style,
) {
    let at = bounds.origin;
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    let base = Bounds::new(at + point(px(2.), px(4.)), size(px(w - 4.), px(h - 4.)));
    shadow(window, base, 12., 14., 0., 0x000000, 0.43);
    rect(
        window,
        bounds,
        12.,
        gradient(0x2d3138, 0x0b0c0f),
        0.,
        0x101216,
    );
    rect(
        window,
        inset(bounds, 1., 1., 1., 5.),
        11.,
        gradient(0x171a20, 0x0b0e13),
        1.,
        0x34383e,
    );
    rect(
        window,
        inset(bounds, 5., 5., 5., 10.),
        8.,
        rgb(0x101319),
        0.,
        0,
    );

    // Broad reflection on the plate and a tighter halo around the switches.
    for key in keys {
        let (hue, energy) = emission(key.light);
        if energy < 0.012 {
            continue;
        }
        let iso_enter = enter.filter(|_| key.cap.key.label == "↵");
        let glow = |window: &mut Window, cap: super::Cap| {
            let area = cap_bounds(at, cap);
            shadow(
                window,
                inset(area, 1., 3., 1., -2.),
                5.,
                (unit * 0.24).clamp(6., 13.),
                1.,
                hue,
                energy * 0.38,
            );
            if iso_enter.is_none() {
                let core = inset(area, -0.5, 1., -0.5, -2.35);
                rect(window, core, 4., rgba(alpha(hue, energy * 0.64)), 0., 0);
            }
        };
        glow(window, key.cap);
        if let Some((upper, _)) = iso_enter {
            glow(window, upper);
        }
    }

    for key in keys {
        let cap = key.cap;
        let (hue, energy) = emission(key.light);
        let plate = cap_bounds(at, cap);
        let top = mix(0x22252c, hue, energy * 0.060 + key.hover * 0.045);
        let bottom = mix(0x101217, hue, energy * 0.035);
        let face = gradient(top, bottom);
        let rim = if key.selected {
            accent
        } else {
            mix(mix(0x3a3f48, 0x747c88, key.hover), hue, energy * 0.37)
        };
        let iso_enter = enter.filter(|_| cap.key.label == "↵");
        if let Some((upper, lower)) = iso_enter {
            paint_enter(
                window,
                at,
                (upper, lower),
                face,
                rim,
                alpha(hue, energy * 0.67),
            );
        } else {
            rect(
                window,
                inset(plate, 0., 1.5, 0., -0.8),
                4.,
                rgb(0x090b0f),
                0.,
                0,
            );
            rect(
                window,
                inset(plate, 0.65, 0., 0.65, 1.25),
                3.5,
                face,
                0.8,
                rim,
            );
        }
        if energy > 0.018 && iso_enter.is_none() {
            let bounce = inset(plate, 3.5, f32::from(plate.size.height) - 0.7, 3.5, -0.55);
            rect(window, bounce, 0.65, rgba(alpha(hue, energy * 0.70)), 0., 0);
        }
        let symbol = match (iso, cap.key.label) {
            (true, "Fn") => "ozone",
            (true, "Espacio") => "BATTLE ROYALE",
            (true, "< >") => "<",
            (_, label) => label,
        };
        let arrow = matches!(symbol, "←" | "↑" | "↓" | "→" | "↵");
        let main_size = (unit
            * match symbol {
                "BATTLE ROYALE" | "ozone" => 0.22,
                _ if arrow => 0.35,
                _ => 0.28,
            })
        .clamp(8., 16.);
        let label_color = if key.selected {
            0xf1f6ff
        } else {
            let illuminated = mix(hue, 0xffffff, 0.38);
            mix(0xa6aebc, illuminated, energy.sqrt())
        };
        let center = plate.center() - point(px(0.), px(1.));
        if let Some((_, lower)) = iso_enter {
            let center = at
                + point(
                    px(lower.x + lower.w * 0.5),
                    px(lower.y + lower.h - unit * 0.5),
                );
            paint_return(window, center, unit, label_color);
        } else if let Some(shift) = (iso && unit >= 28.)
            .then(|| super::spanish_shifted_legend(symbol).or_else(|| secondary_function(symbol)))
            .flatten()
        {
            let separation = px((unit * 0.16).clamp(4.5, 10.));
            legends.draw(
                window,
                shift,
                center - point(px(0.), separation),
                (unit * 0.21).clamp(7., 11.),
                rgb(mix(0x8e98a5, label_color, 0.70)).into(),
                false,
            );
            legends.draw(
                window,
                symbol,
                center + point(px(0.), separation),
                main_size,
                rgb(label_color).into(),
                true,
            );
        } else {
            legends.draw(
                window,
                symbol,
                center,
                main_size,
                rgb(label_color).into(),
                true,
            );
        }
        if iso && unit >= 36. {
            if let Some(alt) = spanish_altgr(symbol) {
                let position = plate.bottom_right() - point(px(unit * 0.20), px(unit * 0.25));
                legends.draw(
                    window,
                    alt,
                    position,
                    (unit * 0.16).clamp(7., 10.),
                    rgb(mix(0x8e98a5, label_color, 0.55)).into(),
                    false,
                );
            }
        }
    }

    let wordmark = at + point(px(w - 12. - 1.5 * unit), px(12. + unit * 3.99));
    legends.draw(
        window,
        "ozone",
        wordmark,
        (unit * 0.30).clamp(9., 18.),
        rgb(0x8e98a5).into(),
        true,
    );
}

fn spanish_altgr(label: &str) -> Option<&'static str> {
    Some(match label {
        "º" => "\\",
        "1" => "|",
        "2" => "@",
        "3" => "#",
        "4" => "~",
        "6" => "¬",
        "E" => "€",
        "`" => "[",
        "+" => "]",
        "´" => "{",
        "Ç" => "}",
        _ => return None,
    })
}

fn secondary_function(label: &str) -> Option<&'static str> {
    Some(match label {
        "F5" => "◀◀",
        "F6" => "▶▶",
        "F7" => "▶Ⅱ",
        "F8" => "■",
        "F9" => "+",
        "F10" => "−",
        "F11" => "×",
        _ => return None,
    })
}

fn paint_enter(
    window: &mut Window,
    origin: Point<Pixels>,
    (upper, lower): (super::Cap, super::Cap),
    face: Background,
    rim: u32,
    glow: u32,
) {
    for (mut path, color, inset, drop) in [
        (PathBuilder::fill(), rgba(glow).into(), -0.55, 2.25),
        (PathBuilder::fill(), rgb(0x090b0f).into(), 0., 1.35),
        (PathBuilder::fill(), face, 0.65, 0.),
        (PathBuilder::stroke(px(0.8)), rgb(rim).into(), 0.65, 0.),
    ] {
        let right = lower.x + lower.w - inset;
        let shoulder = upper.y + upper.h - inset;
        let top = upper.y + inset;
        let bottom = lower.y + lower.h - inset;
        let vertices = [
            (upper.x + inset, top),
            (right, top),
            (right, bottom),
            (lower.x + inset, bottom),
            (lower.x + inset, shoulder),
            (upper.x + inset, shoulder),
        ];
        for (index, &pt) in vertices.iter().enumerate() {
            let radius = if index == 4 { 2.25 } else { 4. };
            let before = super::adjacent(pt, vertices[(index + 5) % 6], radius);
            let after = super::adjacent(pt, vertices[(index + 1) % 6], radius);
            let at = |(x, y)| origin + point(px(x), px(y + drop));
            if index == 0 {
                path.move_to(at(before));
            } else {
                path.line_to(at(before));
            }
            path.curve_to(at(after), at(pt));
        }
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}

fn paint_return(window: &mut Window, center: Point<Pixels>, unit: f32, color: u32) {
    let scale = (unit / 43.).clamp(0.65, 1.4);
    let p = |x, y| center + point(px(x * scale), px(y * scale));
    let mut path = PathBuilder::stroke(px(1.45 * scale));
    path.move_to(p(6., -4.));
    path.line_to(p(6., 0.));
    path.curve_to(p(4., 2.), p(6., 2.));
    path.line_to(p(-6., 2.));
    path.move_to(p(-2.5, -1.5));
    path.line_to(p(-6., 2.));
    path.line_to(p(-2.5, 5.5));
    if let Ok(path) = path.build() {
        window.paint_path(path, rgb(color));
    }
}

fn cap_bounds(origin: Point<Pixels>, cap: super::Cap) -> Bounds<Pixels> {
    Bounds::new(
        origin + point(px(cap.x), px(cap.y)),
        size(px(cap.w), px(cap.h)),
    )
}

fn inset(bounds: Bounds<Pixels>, left: f32, top: f32, right: f32, bottom: f32) -> Bounds<Pixels> {
    Bounds::new(
        bounds.origin + point(px(left), px(top)),
        size(
            bounds.size.width - px(left + right),
            bounds.size.height - px(top + bottom),
        ),
    )
}

fn rect(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: f32,
    fill: impl Into<Background>,
    edge: f32,
    stroke: u32,
) {
    window.paint_quad(gpui::quad(
        bounds,
        px(radius),
        fill,
        px(edge),
        rgb(stroke),
        BorderStyle::Solid,
    ));
}

fn shadow(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: f32,
    blur: f32,
    spread: f32,
    hue: u32,
    opacity: f32,
) {
    window.paint_drop_shadows(
        bounds,
        Corners::all(px(radius)),
        &[BoxShadow {
            color: rgba(alpha(hue, opacity)).into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        }],
    );
}

fn gradient(top: u32, bottom: u32) -> Background {
    linear_gradient(
        180.,
        linear_color_stop(rgb(top), 0.),
        linear_color_stop(rgb(bottom), 1.),
    )
}

fn emission(light: Light) -> (u32, f32) {
    let peak = f32::from(light.rgb.into_iter().max().unwrap_or_default());
    if peak == 0. {
        return (0, 0.);
    }
    let hue = light
        .rgb
        .map(|channel| (f32::from(channel) * 255. / peak).round() as u8);
    (color_number(hue), light.strength * (peak / 255.).powf(0.82))
}

fn alpha(hue: u32, intensity: f32) -> u32 {
    (hue << 8) | (intensity.clamp(0., 1.) * 255.).round() as u32
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let [_, r1, g1, b1] = a.to_be_bytes();
    let [_, r2, g2, b2] = b.to_be_bytes();
    let channel = |a: u8, b: u8| (f32::from(a) * (1. - t) + f32::from(b) * t).round() as u8;
    color_number([channel(r1, r2), channel(g1, g2), channel(b1, b2)])
}
