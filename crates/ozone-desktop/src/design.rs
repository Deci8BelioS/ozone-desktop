use gpui::{canvas, div, point, prelude::*, px, rgb, AnyView, App, Div, PathBuilder, Window};
use gpui_component::tooltip::Tooltip;

pub const CONTROL_HEIGHT: f32 = 30.0;
pub const SIDEBAR_WIDTH: f32 = 176.0;
pub const INSPECTOR_WIDTH: f32 = 320.0;
pub const WORKSPACE_MAX_WIDTH: f32 = 1464.0;
pub const WORKSPACE_INSET: f32 = 24.0;
pub const WORKSPACE_GAP: f32 = 20.0;
pub const FOOTER_HEIGHT: f32 = 56.0;
pub const SUCCESS: u32 = 0x34d399;
pub const WARNING: u32 = 0xd9a85d;
pub const ERROR: u32 = 0xfb8288;

pub fn tooltip(label: &str) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let label = label.to_owned();
    move |window, cx| Tooltip::new(label.clone()).build(window, cx)
}
pub const TRANSITION: std::time::Duration = std::time::Duration::from_millis(140);

pub struct Palette {
    pub background: u32,
    pub sidebar: u32,
    pub surface: u32,
    pub control: u32,
    pub active: u32,
    pub hover: u32,
    pub border: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
}

pub fn segment_rail(palette: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded_md()
        .border_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.sidebar))
}

impl Palette {
    pub fn new(dark: bool, accent: u32) -> Self {
        let colors = if dark {
            [
                0x101113, 0x191b1f, 0x22252a, 0x263344, 0x2a2e34, 0x2c3036, 0xf1f2f4, 0x9298a3,
            ]
        } else {
            [
                0xeef1f6, 0xfafcff, 0xe9edf4, 0xdce9fa, 0xe0e8f4, 0xcbd4e3, 0x192334, 0x505e73,
            ]
        };
        let [background, surface, control, active, hover, border, text, muted] = colors;
        Self {
            background,
            sidebar: if dark { 0x141518 } else { 0xf6f8fb },
            surface,
            control,
            active,
            hover,
            border,
            text,
            muted,
            accent,
        }
    }

    pub fn panel(&self) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(rgb(self.surface))
    }
}

#[derive(Clone, Copy)]
pub enum Icon {
    Chevron,
    Home,
    Lighting,
    Profiles,
    Keys,
    Macros,
    Settings,
}

pub fn icon(icon: Icon, color: u32) -> impl IntoElement {
    let segments: &[&[(f32, f32)]] = match icon {
        Icon::Chevron => &[&[(3., 5.), (7., 9.), (11., 5.)]],
        Icon::Home => &[
            &[
                (1., 7.),
                (7., 2.),
                (13., 7.),
                (12., 7.),
                (12., 13.),
                (2., 13.),
                (2., 7.),
            ],
            &[(5., 13.), (5., 9.), (9., 9.), (9., 13.)],
        ],
        Icon::Lighting => &[&[
            (8., 1.),
            (2., 8.),
            (7., 8.),
            (6., 14.),
            (12., 6.),
            (7., 6.),
            (8., 1.),
        ]],
        Icon::Profiles => &[&[
            (1., 4.),
            (5., 4.),
            (7., 6.),
            (13., 6.),
            (13., 13.),
            (1., 13.),
            (1., 4.),
        ]],
        Icon::Keys => &[
            &[(1., 4.), (13., 4.), (13., 12.), (1., 12.), (1., 4.)],
            &[(3., 7.), (11., 7.)],
            &[(4., 10.), (10., 10.)],
        ],
        Icon::Macros => &[
            &[(2., 2.), (2., 12.)],
            &[(5., 3.), (12., 7.), (5., 11.), (5., 3.)],
        ],
        Icon::Settings => &[
            &[(1., 4.), (13., 4.)],
            &[(1., 10.), (13., 10.)],
            &[(5., 2.), (5., 6.)],
            &[(9., 8.), (9., 12.)],
        ],
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut path = PathBuilder::stroke(px(1.3));
            for segment in segments {
                for (index, &(x, y)) in segment.iter().enumerate() {
                    let position = bounds.origin + point(px(x), px(y));
                    if index == 0 {
                        path.move_to(position);
                    } else {
                        path.line_to(position);
                    }
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
        },
    )
    .size(px(15.))
}
