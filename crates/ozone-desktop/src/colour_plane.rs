use crate::{color_number, from_hsv, Desktop};
use gpui::{
    canvas, div, linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba, size,
    Background, BorderStyle, Bounds, Context, MouseButton, Pixels, Point, Window,
};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Channel {
    SaturationValue,
    Hue,
}

pub fn picker(
    hsv: [f32; 3],
    editable: bool,
    compact: bool,
    labels: [&str; 2],
    cx: &mut Context<Desktop>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(track(
            Channel::SaturationValue,
            hsv,
            editable,
            if compact { 92. } else { 112. },
            labels[0],
            cx,
        ))
        .child(track(Channel::Hue, hsv, editable, 16., labels[1], cx))
}

fn track(
    channel: Channel,
    hsv: [f32; 3],
    editable: bool,
    height: f32,
    label: &str,
    cx: &mut Context<Desktop>,
) -> impl IntoElement {
    let bounds = Rc::new(RefCell::new(None));
    let measure = bounds.clone();
    let press = bounds.clone();
    let id = match channel {
        Channel::SaturationValue => "saturation-value",
        Channel::Hue => "hue",
    };
    div()
        .id(id)
        .tooltip(crate::design::tooltip(label))
        .relative()
        .h(px(height))
        .rounded_md()
        .overflow_hidden()
        .child(
            canvas(
                move |bounds, _, _| *measure.borrow_mut() = Some(bounds),
                move |bounds, _, window, _| paint(channel, hsv, bounds, window),
            )
            .absolute()
            .size_full(),
        )
        .when(editable, |track| {
            track
                .focusable()
                .tab_stop(true)
                .cursor_pointer()
                .focus(|style| style.opacity(0.9))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, event: &gpui::MouseDownEvent, window, cx| {
                        if let Some(bounds) = *press.borrow() {
                            app.colour_drag = Some(channel);
                            select(app, channel, bounds, event.position, window, cx);
                        }
                    }),
                )
                .on_mouse_move(
                    cx.listener(move |app, event: &gpui::MouseMoveEvent, window, cx| {
                        if app.colour_drag == Some(channel) {
                            if let (Some(MouseButton::Left), Some(bounds)) =
                                (event.pressed_button, *bounds.borrow())
                            {
                                select(app, channel, bounds, event.position, window, cx);
                            }
                        }
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(move |app, _, _, cx| finish_drag(app, channel, cx)),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(move |app, _, _, cx| finish_drag(app, channel, cx)),
                )
                .on_key_down(
                    cx.listener(move |app, event: &gpui::KeyDownEvent, window, cx| {
                        let mut hsv = app.hsv;
                        match (channel, event.keystroke.key.as_str()) {
                            (Channel::Hue, "left" | "down") => {
                                hsv[0] = (hsv[0] - 3.).rem_euclid(360.)
                            }
                            (Channel::Hue, "right" | "up") => {
                                hsv[0] = (hsv[0] + 3.).rem_euclid(360.)
                            }
                            (Channel::SaturationValue, "left") => hsv[1] = (hsv[1] - 2.).max(0.),
                            (Channel::SaturationValue, "right") => hsv[1] = (hsv[1] + 2.).min(100.),
                            (Channel::SaturationValue, "down") => hsv[2] = (hsv[2] - 2.).max(0.),
                            (Channel::SaturationValue, "up") => hsv[2] = (hsv[2] + 2.).min(100.),
                            _ => return,
                        }
                        update(app, hsv, window, cx);
                        cx.stop_propagation();
                    }),
                )
        })
}

fn select(
    app: &mut Desktop,
    channel: Channel,
    bounds: Bounds<Pixels>,
    position: Point<Pixels>,
    window: &mut Window,
    cx: &mut Context<Desktop>,
) {
    let x = (f32::from(position.x - bounds.origin.x) / f32::from(bounds.size.width)).clamp(0., 1.);
    let y = (f32::from(position.y - bounds.origin.y) / f32::from(bounds.size.height)).clamp(0., 1.);
    let [h, s, v] = app.hsv;
    let hsv = match channel {
        Channel::SaturationValue => [h, x * 100., (1. - y) * 100.],
        Channel::Hue => [x * 359.999, s, v],
    };
    update(app, hsv, window, cx);
}

fn update(app: &mut Desktop, hsv: [f32; 3], window: &mut Window, cx: &mut Context<Desktop>) {
    if app.hsv != hsv {
        let previous = from_hsv(app.hsv);
        app.hsv = hsv;
        let color = from_hsv(hsv);
        if color != previous {
            app.set_colour_inner(color, false, window, cx);
        }
        cx.notify();
    }
}

fn finish_drag(app: &mut Desktop, channel: Channel, cx: &mut Context<Desktop>) {
    if app.colour_drag == Some(channel) {
        app.colour_drag = None;
        app.recall(from_hsv(app.hsv));
        cx.notify();
    }
}

fn hue(h: f32) -> u32 {
    color_number(from_hsv([h.rem_euclid(360.), 100., 100.]))
}

fn paint(channel: Channel, [h, s, v]: [f32; 3], bounds: Bounds<Pixels>, window: &mut Window) {
    let horizontal =
        |a, b| linear_gradient(90., linear_color_stop(a, 0.), linear_color_stop(b, 1.));
    let cursor = match channel {
        Channel::SaturationValue => {
            for layer in [
                rgb(hue(h)).into(),
                horizontal(rgba(0xffffffff), rgba(0xffffff00)),
                linear_gradient(
                    180.,
                    linear_color_stop(rgba(0x00000000), 0.),
                    linear_color_stop(rgba(0x000000ff), 1.),
                ),
            ] {
                window.paint_quad(gpui::fill(bounds, layer));
            }
            point(
                bounds.size.width * (s / 100.),
                bounds.size.height * (1. - v / 100.),
            )
        }
        Channel::Hue => {
            let width = bounds.size.width / 6.;
            for index in 0..6 {
                let offset = index as f32;
                let band = Bounds::new(
                    bounds.origin + point(width * offset, px(0.)),
                    size(width, bounds.size.height),
                );
                let gradient: Background =
                    horizontal(rgb(hue(offset * 60.)), rgb(hue((offset + 1.) * 60.)));
                window.paint_quad(gpui::fill(band, gradient));
            }
            point(bounds.size.width * (h / 360.), bounds.size.height / 2.)
        }
    };
    let inset = px(6.);
    let center = bounds.origin
        + point(
            cursor
                .x
                .clamp(inset, (bounds.size.width - inset).max(inset)),
            cursor
                .y
                .clamp(inset, (bounds.size.height - inset).max(inset)),
        );
    for (radius, color) in [(6., 0x121417), (4.5, 0xffffff)] {
        let r = px(radius);
        window.paint_quad(gpui::quad(
            Bounds::new(center - point(r, r), size(r * 2., r * 2.)),
            r,
            rgba(0x00000000),
            px(1.5),
            rgb(color),
            BorderStyle::Solid,
        ));
    }
}
