use crate::{Desktop, Draft};
use gpui::{
    canvas, div, point, prelude::*, px, rgb, rgba, size, BorderStyle, Bounds, Context, MouseButton,
    Pixels, Point, Window,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    Brightness,
    Speed,
}

impl Level {
    fn value(self, draft: &Draft) -> u8 {
        match self {
            Self::Brightness => draft.brightness,
            Self::Speed => draft.speed,
        }
    }

    fn set(self, app: &mut Desktop, value: u8, cx: &mut Context<Desktop>) {
        if app.busy || app.confirm.is_some() || self.value(&app.draft) == value {
            return;
        }
        match self {
            Self::Brightness => app.draft.brightness = value,
            Self::Speed => app.draft.speed = value,
        }
        cx.notify();
    }

    fn select(
        self,
        app: &mut Desktop,
        bounds: Bounds<Pixels>,
        position: Point<Pixels>,
        cx: &mut Context<Desktop>,
    ) {
        let fraction = (f32::from(position.x - bounds.origin.x) - 7.)
            / (f32::from(bounds.size.width) - 14.).max(1.);
        self.set(app, (fraction.clamp(0., 1.) * 15.).round() as u8 + 1, cx);
    }
}

pub fn slider(
    app: &Desktop,
    level: Level,
    label: &str,
    cx: &mut Context<Desktop>,
) -> impl IntoElement {
    let value = level.value(&app.draft);
    let p = app.palette();
    let editable = !app.busy && app.confirm.is_none();
    let bounds = Rc::new(Cell::new(None));
    let measured = bounds.clone();
    let pressed = bounds.clone();
    let id = match level {
        Level::Brightness => "level-brightness",
        Level::Speed => "level-speed",
    };
    let hint = app.language().translate(match level {
        Level::Brightness => "Sets the intensity of the keyboard lighting.",
        Level::Speed => "Sets the speed of the selected effect.",
    });
    let track = div()
        .id(id)
        .relative()
        .h(px(20.))
        .rounded_md()
        .border_1()
        .border_color(rgba(0))
        .tooltip(crate::design::tooltip(hint))
        .child(
            canvas(
                move |bounds, _, _| measured.set(Some(bounds)),
                move |bounds, _, window, _| paint(bounds, value, p.accent, p.border, window),
            )
            .absolute()
            .size_full(),
        )
        .when(editable, |track| {
            track
                .focusable()
                .tab_stop(true)
                .cursor_pointer()
                .focus(move |style| style.border_color(rgb(p.accent)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, event: &gpui::MouseDownEvent, _, cx| {
                        if let Some(bounds) = pressed.get() {
                            app.level_drag = Some(level);
                            level.select(app, bounds, event.position, cx);
                        }
                    }),
                )
                .on_mouse_move(
                    cx.listener(move |app, event: &gpui::MouseMoveEvent, _, cx| {
                        if app.level_drag == Some(level)
                            && event.pressed_button == Some(MouseButton::Left)
                        {
                            if let Some(bounds) = bounds.get() {
                                level.select(app, bounds, event.position, cx);
                            }
                        }
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|app, _, _, _| app.level_drag = None),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|app, _, _, _| app.level_drag = None),
                )
                .on_key_down(cx.listener(move |app, event: &gpui::KeyDownEvent, _, cx| {
                    let current = level.value(&app.draft);
                    let next = match event.keystroke.key.as_str() {
                        "left" | "down" => current.saturating_sub(1).max(1),
                        "right" | "up" => (current + 1).min(16),
                        "home" => 1,
                        "end" => 16,
                        _ => return,
                    };
                    level.set(app, next, cx);
                    cx.stop_propagation();
                }))
        });
    div()
        .flex()
        .flex_col()
        .gap_1()
        .text_sm()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(div().text_color(rgb(p.text)).child(label.to_owned()))
                .child(
                    div()
                        .min_w(px(26.))
                        .px_1()
                        .text_center()
                        .rounded_sm()
                        .bg(rgb(p.control))
                        .text_xs()
                        .child(value.to_string()),
                ),
        )
        .child(track)
}

fn paint(bounds: Bounds<Pixels>, value: u8, accent: u32, muted: u32, window: &mut Window) {
    let width = (bounds.size.width - px(14.)).max(px(1.));
    let origin = bounds.origin + point(px(7.), bounds.size.height / 2.);
    let position = width * (f32::from(value.saturating_sub(1)) / 15.);
    for (length, color) in [(width, muted), (position, accent)] {
        window.paint_quad(gpui::quad(
            Bounds::new(origin - point(px(0.), px(2.)), size(length, px(4.))),
            px(2.),
            rgb(color),
            px(0.),
            rgba(0),
            BorderStyle::Solid,
        ));
    }
    let thumb = origin + point(position, px(0.));
    window.paint_quad(gpui::quad(
        Bounds::new(thumb - point(px(6.), px(6.)), size(px(12.), px(12.))),
        px(6.),
        rgb(0xf1f3f6),
        px(1.25),
        rgb(accent),
        BorderStyle::Solid,
    ));
}
