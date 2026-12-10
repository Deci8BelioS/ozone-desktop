use super::*;

impl Desktop {
    pub(super) fn workspace_header(
        &self,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let l = self.language();
        let p = self.palette();
        let lighting = matches!(self.page, Page::Lighting | Page::PerKey);
        div()
            .flex()
            .justify_between()
            .items_start()
            .gap_4()
            .when(compact, |header| header.mb_4())
            .when(!compact, |header| header.mb_6())
            .child(if lighting {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(30.))
                            .font_semibold()
                            .child(l.text(Text::Lighting).to_owned()),
                    )
                    .child(
                        div().text_sm().text_color(rgb(p.muted)).child(
                            l.translate("Local preview · not read from the keyboard")
                                .to_owned(),
                        ),
                    )
            } else {
                div()
            })
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .child(self.profile_picker(cx))
                    .when(self.show_profiles, |profile| {
                        profile.child(
                            div().absolute().right_0().top_full().child(
                                gpui::deferred(
                                    gpui::anchored()
                                        .anchor(gpui::Anchor::TopRight)
                                        .snap_to_window_with_margin(px(8.))
                                        .child(self.profile_choices(cx)),
                                )
                                .with_priority(2),
                            ),
                        )
                    }),
            )
    }

    pub(super) fn appearance(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let languages =
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(
                    self.languages
                        .available()
                        .enumerate()
                        .map(|(index, entry)| {
                            let code = entry.code().to_owned();
                            self.button(
                                ("language", index),
                                entry.name(),
                                code == l.code(),
                                cx,
                                move |this, window, cx| {
                                    this.locale = code.clone();
                                    let items = effect_items(this.language());
                                    let effect = this.draft.effect;
                                    this.effects.update(cx, |state, cx| {
                                        state.set_items(SearchableVec::new(items), window, cx);
                                        state.set_selected_value(&effect, window, cx);
                                    });
                                    this.persist();
                                },
                            )
                        }),
                );
        let layouts = div().flex().flex_wrap().gap_2().children(
            [
                (None, l.translate("Automatic layout")),
                (Some(Layout::SpanishIso), l.translate("Spanish (ISO)")),
                (Some(Layout::UsAnsi), l.translate("US English (ANSI)")),
            ]
            .into_iter()
            .enumerate()
            .map(|(index, (layout, name))| {
                self.button(
                    ("layout", index),
                    name,
                    self.layout == layout,
                    cx,
                    move |this, _, _| {
                        this.layout = layout;
                        this.persist();
                    },
                )
            }),
        );
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(l.text(Text::Language).to_owned())
            .child(languages)
            .child(layouts)
            .child(div().flex().child(self.button(
                "theme",
                l.translate(if self.dark {
                    "Light theme"
                } else {
                    "Dark theme"
                }),
                false,
                cx,
                |this, window, cx| {
                    this.dark = !this.dark;
                    this.update_theme(window, cx);
                    this.persist();
                },
            )))
    }

    pub(super) fn main_panel(&self, elapsed: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let p = self.palette();
        let per_key = self.page == Page::PerKey;
        let reactive = !per_key && preview_effects::reactive(self.draft.effect);
        let mode = design::segment_rail(&p)
            .child(self.segment(
                "global",
                l.translate("Global effects"),
                !per_key,
                l.translate("Preview an effect across the keyboard."),
                cx,
                |this, window, cx| {
                    this.page = Page::Lighting;
                    this.update_selected_colour(window, cx);
                },
            ))
            .child(self.segment(
                "individual",
                l.translate("Per-key lighting"),
                per_key,
                l.translate("Select individual keys and edit their colours."),
                cx,
                |this, window, cx| {
                    this.select_per_key();
                    this.update_selected_colour(window, cx);
                },
            ));
        let mut groups = div().flex().flex_wrap().gap_1();
        for (index, (group, label)) in [
            (keyboard_view::Group::Letters, l.translate("Letters")),
            (keyboard_view::Group::Function, l.translate("Function keys")),
            (keyboard_view::Group::Navigation, l.translate("Navigation")),
        ]
        .into_iter()
        .enumerate()
        {
            groups = groups.child(self.button(
                ("key-group", index),
                label,
                false,
                cx,
                move |this, window, cx| {
                    this.selection.slots = keyboard_view::group_slots(this.layout(), group);
                    this.update_selected_colour(window, cx);
                },
            ));
        }
        groups = groups
            .child(self.button(
                "select-all",
                l.translate("Select all"),
                false,
                cx,
                |this, window, cx| {
                    this.selection.slots = keyboard_view::all_slots(this.layout()).collect();
                    this.update_selected_colour(window, cx);
                },
            ))
            .child(self.button(
                "clear",
                l.translate("Clear selection"),
                false,
                cx,
                |this, window, cx| {
                    this.selection.slots.clear();
                    this.update_selected_colour(window, cx);
                },
            ));
        div()
            .flex_1()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(mode)
                    .when(per_key, |bar| bar.child(groups)),
            )
            .child(
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .rounded_lg()
                    .bg(rgb(p.sidebar))
                    .py_6()
                    .child(keyboard_view::view(
                        &self.draft,
                        &self.selection,
                        &self.geometry,
                        per_key,
                        p.accent,
                        elapsed,
                        l,
                        cx,
                    )),
            )
            .when(per_key || reactive, |stage| {
                stage.child(
                    div().text_xs().text_color(rgb(p.muted)).child(
                        l.translate(if per_key {
                            "Drag to select. Ctrl-click to toggle a key."
                        } else {
                            "Click a key to preview this effect."
                        })
                        .to_owned(),
                    ),
                )
            })
    }

    fn segment(
        &self,
        id: impl Into<gpui::ElementId>,
        label: &str,
        selected: bool,
        hint: &str,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> gpui::Stateful<Div> {
        let p = self.palette();
        let enabled = !self.busy && self.confirm.is_none();
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .h(px(27.))
            .px_3()
            .rounded_md()
            .border_1()
            .border_color(rgb(if selected { p.border } else { p.sidebar }))
            .bg(rgb(if selected { p.control } else { p.sidebar }))
            .text_size(px(13.))
            .font_semibold()
            .text_color(rgb(if selected { p.text } else { p.muted }))
            .child(label.to_owned())
            .when(!enabled, |control| control.opacity(0.55))
            .when(enabled, |control| {
                control
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(p.hover)).text_color(rgb(p.text)))
                    .focus(move |style| style.border_color(rgb(p.accent)))
                    .active(move |style| style.bg(rgb(p.active)).opacity(0.84))
                    .tooltip(design::tooltip(hint))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if !selected && !this.busy && this.confirm.is_none() {
                            action(this, window, cx);
                            cx.notify();
                        }
                    }))
            })
    }

    pub(super) fn inspector(
        &self,
        stacked: bool,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let l = self.language();
        let p = self.palette();
        let locked = self.busy || self.confirm.is_some();
        let per_key = self.page == Page::PerKey;
        let effect = self.draft.effect;
        let animated = !matches!(effect, Effect::Static | Effect::Custom);
        let show_color = per_key
            || matches!(effect, Effect::Static | Effect::Custom)
            || (!self.draft.rainbow && !matches!(effect, Effect::Spectrum | Effect::Colors));
        let heading = |label: &str| {
            div()
                .font_semibold()
                .text_size(px(13.))
                .text_color(rgb(p.text))
                .child(label.to_owned())
        };
        let section = || {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .when(compact, |group| group.pt_2())
                .when(!compact, |group| group.pt_3())
                .border_t_1()
                .border_color(rgb(p.border))
        };
        let mut effect_panel = div().flex().flex_col().gap_2();
        if per_key {
            let count = self.selection.slots.len();
            let label = if count == 0 {
                l.translate("Select a key on the keyboard.").to_owned()
            } else if let Some(slot) = self.selection.slots.first().filter(|_| count == 1) {
                keyboard_view::label(*slot, self.layout()).map_or_else(
                    || {
                        l.translate("Selected keys: {count}")
                            .replace("{count}", "1")
                    },
                    str::to_owned,
                )
            } else {
                l.translate("Selected keys: {count}")
                    .replace("{count}", &count.to_string())
            };
            effect_panel = effect_panel.child(heading(&label));
        } else {
            effect_panel = effect_panel
                .child(heading(l.text(Text::Effect)))
                .child(
                    div()
                        .id("effect-field")
                        .relative()
                        .rounded_md()
                        .bg(rgb(p.control))
                        .when(locked, |field| field.opacity(0.58))
                        .when(!locked, |field| {
                            field.hover(move |style| style.bg(rgb(p.hover))).tooltip(
                                design::tooltip(l.translate("Chooses the lighting pattern.")),
                            )
                        })
                        .child(
                            Select::new(&self.effects)
                                .with_size(if compact {
                                    gpui_component::Size::Small
                                } else {
                                    gpui_component::Size::Medium
                                })
                                .w_full()
                                .placeholder(l.effect(effect).to_owned())
                                .search_placeholder(l.translate("Search effects…").to_owned())
                                .empty({
                                    let label = l.translate("No matching effects").to_owned();
                                    let color = rgb(p.muted);
                                    move |_, _| {
                                        div()
                                            .px_3()
                                            .py_2()
                                            .text_sm()
                                            .text_color(color)
                                            .child(label.clone())
                                    }
                                })
                                .disabled(locked),
                        )
                        .child(
                            div()
                                .absolute()
                                .right_2()
                                .top_0()
                                .h_full()
                                .flex()
                                .items_center()
                                .child(design::icon(Icon::Chevron, p.muted)),
                        ),
                )
                .when(
                    animated && effect != Effect::Spectrum && effect != Effect::Colors,
                    |panel| {
                        panel.child(self.switch(
                            "rainbow",
                            l.text(Text::Rainbow),
                            self.draft.rainbow,
                            cx,
                            |this| this.draft.rainbow = !this.draft.rainbow,
                        ))
                    },
                );
        }
        let mut motion_title = div()
            .flex()
            .items_center()
            .justify_between()
            .child(heading(l.translate("Motion")));
        let mut direction_controls = None;
        if directional(effect) {
            let directions = design::segment_rail(&p).children(
                [
                    (Direction::Left, "←"),
                    (Direction::Right, "→"),
                    (Direction::Up, "↑"),
                    (Direction::Down, "↓"),
                ]
                .into_iter()
                .map(|(direction, arrow)| {
                    self.segment(
                        ("direction", direction as usize),
                        arrow,
                        self.draft.direction == direction,
                        l.direction(direction),
                        cx,
                        move |this, _, _| this.draft.direction = direction,
                    )
                    .w(px(32.))
                    .h(px(if compact { 22. } else { 27. }))
                    .px_1()
                    .text_size(px(14.))
                }),
            );
            if compact {
                motion_title = motion_title.child(directions);
            } else {
                direction_controls = Some(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(p.muted))
                                .child(l.text(Text::Direction).to_owned()),
                        )
                        .child(div().flex().child(directions)),
                );
            }
        }
        let motion = section()
            .child(motion_title)
            .child(level::slider(
                self,
                level::Level::Speed,
                l.text(Text::Speed),
                cx,
            ))
            .children(direction_controls);
        div()
            .flex()
            .flex_col()
            .when(compact, |panel| panel.gap_2().py_2())
            .when(!compact, |panel| panel.gap_3().py_4())
            .flex_shrink_0()
            .rounded_lg()
            .bg(rgb(p.surface))
            .px_4()
            .when(stacked, |panel| panel.w_full())
            .when(!stacked, |panel| panel.w(px(INSPECTOR_WIDTH)))
            .child(self.switch(
                "light-enabled",
                l.translate(if self.draft.enabled {
                    "Lighting enabled"
                } else {
                    "Lighting disabled"
                }),
                self.draft.enabled,
                cx,
                |this| this.draft.enabled = !this.draft.enabled,
            ))
            .child(effect_panel)
            .when(show_color, |panel| {
                panel.child(
                    section()
                        .child(heading(l.text(Text::Color)))
                        .child(self.colour_controls(compact, cx)),
                )
            })
            .child(
                section()
                    .child(heading(l.translate("Intensity")))
                    .child(level::slider(
                        self,
                        level::Level::Brightness,
                        l.text(Text::Brightness),
                        cx,
                    )),
            )
            .when(!per_key && animated, |panel| panel.child(motion))
            .when(per_key, |panel| panel.child(self.led_tools(cx)))
            .child(div().flex().justify_start().child(self.button(
                "reset-lighting",
                l.translate("Reset lighting"),
                false,
                cx,
                |this, window, cx| {
                    let defaults = Draft::default();
                    this.draft.effect = defaults.effect;
                    this.draft.color = defaults.color;
                    this.draft.base = defaults.base;
                    this.draft.brightness = defaults.brightness;
                    this.draft.speed = defaults.speed;
                    this.draft.direction = defaults.direction;
                    this.draft.enabled = defaults.enabled;
                    this.draft.rainbow = defaults.rainbow;
                    this.draft.leds.clear();
                    this.sync_effect(window, cx);
                    this.base.update(cx, |input, cx| {
                        input.set_value(hex(this.draft.base), window, cx)
                    });
                    this.update_selected_colour(window, cx);
                },
            )))
    }

    fn led_tools(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let tools = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Input::new(&self.slot).w(px(74.)))
                    .child(self.button(
                        "select-index",
                        l.translate("LED index"),
                        false,
                        cx,
                        |this, window, cx| {
                            match this.slot.read(cx).value().trim().parse::<usize>() {
                                Ok(slot) if slot < LED_SLOTS => {
                                    this.selection.select(slot);
                                    this.update_selected_colour(window, cx);
                                }
                                _ => {
                                    this.status = this
                                        .language()
                                        .invalid_setting(ozone_keyboard::InvalidSetting::LedIndex)
                                }
                            }
                        },
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Input::new(&self.base).w(px(92.)))
                    .child(self.button(
                        "base",
                        l.translate("Base colour"),
                        false,
                        cx,
                        |this, window, cx| {
                            if let Some(color) = parse_color(this.base.read(cx).value().as_str()) {
                                this.draft.base = color;
                                this.draft.effect = Effect::Custom;
                                this.sync_effect(window, cx);
                            } else {
                                this.status = this
                                    .language()
                                    .translate("Enter a six-digit RGB colour.")
                                    .into();
                            }
                        },
                    )),
            )
            .child(self.button(
                "reset-keys",
                l.translate("Use base colour"),
                false,
                cx,
                |this, window, cx| {
                    if !this.selection.slots.is_empty() {
                        for slot in &this.selection.slots {
                            this.draft.leds.remove(slot);
                        }
                        this.draft.effect = Effect::Custom;
                        this.sync_effect(window, cx);
                        this.update_selected_colour(window, cx);
                    }
                },
            ));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().child(self.button(
                "show-led-tools",
                l.translate("Advanced LED controls"),
                self.show_led_tools,
                cx,
                |this, _, _| this.show_led_tools = !this.show_led_tools,
            )))
            .when(self.show_led_tools, |section| {
                section.child(tools.with_animation(
                    "led-tools",
                    Animation::new(design::TRANSITION),
                    |panel, progress| panel.opacity(0.82 + 0.18 * progress),
                ))
            })
    }

    fn colour_controls(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let p = self.palette();
        let current = from_hsv(self.hsv);
        let editable = self.colour_editable();
        let swatches = |id, colors: &[[u8; 3]], cx: &mut Context<Self>| {
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .children(colors.iter().copied().enumerate().map(|(index, color)| {
                    div()
                        .id((id, index))
                        .size(px(if id == "recent" { 18. } else { 23. }))
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(p.border))
                        .bg(rgb(color_number(color)))
                        .when(editable, |swatch| {
                            swatch
                                .focusable()
                                .tab_stop(true)
                                .cursor_pointer()
                                .hover(|style| style.border_color(rgb(0xf1f2f4)))
                                .focus(|style| style.border_color(rgb(0xf1f2f4)))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.set_colour(color, window, cx);
                                    cx.notify();
                                }))
                        })
                }))
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(colour_plane::picker(
                self.hsv,
                editable,
                compact,
                [l.translate("Saturation and value"), l.translate("Hue")],
                cx,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .size(px(20.))
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(p.border))
                            .bg(rgb(color_number(current))),
                    )
                    .child(
                        Input::new(&self.color)
                            .small()
                            .w(px(86.))
                            .disabled(!editable),
                    )
                    .children(["R", "G", "B"].into_iter().zip(&self.rgb_inputs).map(
                        |(channel, input)| {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(2.))
                                .text_xs()
                                .child(div().text_color(rgb(p.muted)).child(channel))
                                .child(Input::new(input).small().w(px(45.)).disabled(!editable))
                        },
                    )),
            )
            .child(swatches(
                "swatch",
                &[
                    [255, 74, 97],
                    [255, 167, 66],
                    [250, 224, 90],
                    [89, 221, 110],
                    [47, 208, 235],
                    [90, 130, 255],
                    [218, 112, 253],
                    [245, 245, 247],
                ],
                cx,
            ))
            .when(!self.library.settings.recent.is_empty(), |color| {
                color.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(p.muted))
                                .child(l.translate("Recent colours").to_owned()),
                        )
                        .child(swatches("recent", &self.library.settings.recent, cx)),
                )
            })
    }

    fn switch(
        &self,
        id: &'static str,
        label: &str,
        checked: bool,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self) + 'static,
    ) -> impl IntoElement {
        let p = self.palette();
        let enabled = !self.busy && self.confirm.is_none();
        let hint = self.language().translate(if id == "rainbow" {
            "Uses the effect's multicolour palette."
        } else {
            "Turns the lighting on or off."
        });
        div()
            .id(id)
            .h(px(CONTROL_HEIGHT))
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .px_2()
            .rounded_md()
            .text_sm()
            .border_1()
            .border_color(rgb(p.surface))
            .when(!enabled, |control| control.opacity(0.55))
            .when(enabled, |control| {
                control
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(p.hover)))
                    .focus(move |style| style.border_color(rgb(p.accent)))
                    .active(move |style| style.bg(rgb(p.active)))
                    .tooltip(design::tooltip(hint))
            })
            .child(label.to_owned())
            .child(
                div()
                    .w(px(32.))
                    .h(px(18.))
                    .rounded_full()
                    .p(px(3.))
                    .flex()
                    .items_center()
                    .when(checked, |track| track.justify_end())
                    .bg(rgb(if checked { p.accent } else { p.hover }))
                    .child(div().size(px(12.)).rounded_full().bg(rgb(0xf1f2f4))),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.busy && this.confirm.is_none() {
                    action(this);
                    cx.notify();
                }
            }))
    }

    pub(super) fn advanced(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let p = Palette::new(self.dark, self.library.settings.accent);
        let panel = p
            .panel()
            .flex_1()
            .child(
                div().text_xl().font_semibold().child(
                    l.text(if self.page == Page::Macros {
                        Text::Macros
                    } else {
                        Text::KeyMap
                    })
                    .to_owned(),
                ),
            )
            .child(
                div().text_sm().text_color(rgb(p.muted)).child(
                    l.translate("Ported from Revenant; hardware validation on Ozone is pending.")
                        .to_owned(),
                ),
            );
        if self.page == Page::Macros {
            panel.child(gpui_component::input::Textarea::new(&self.macros))
        } else {
            panel
                .child(gpui_component::input::Textarea::new(&self.bindings))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.button(
                            "game",
                            l.text(Text::GameMode),
                            self.draft.game.enabled,
                            cx,
                            |this, _, _| this.draft.game.enabled = !this.draft.game.enabled,
                        ))
                        .child(self.button(
                            "alt-tab",
                            "Alt+Tab",
                            self.draft.game.block_alt_tab,
                            cx,
                            |this, _, _| {
                                this.draft.game.block_alt_tab = !this.draft.game.block_alt_tab
                            },
                        ))
                        .child(self.button(
                            "alt-f4",
                            "Alt+F4",
                            self.draft.game.block_alt_f4,
                            cx,
                            |this, _, _| {
                                this.draft.game.block_alt_f4 = !this.draft.game.block_alt_f4
                            },
                        ))
                        .child(self.button(
                            "win",
                            "Windows",
                            self.draft.game.block_windows,
                            cx,
                            |this, _, _| {
                                this.draft.game.block_windows = !this.draft.game.block_windows
                            },
                        )),
                )
        }
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let p = Palette::new(self.dark, self.library.settings.accent);
        let mut row = div()
            .flex()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2();
        let simulated = self.backend == Backend::Simulated;
        let sync = self.sync_state();
        let working = l.translate(if simulated {
            "Validating preview…"
        } else {
            "Sending to keyboard…"
        });
        let (label, signal) = match sync {
            SyncState::Local => (l.translate("Local changes pending"), design::WARNING),
            SyncState::Working => (working, p.accent),
            SyncState::Received => (l.translate("USB receipt confirmed"), design::SUCCESS),
            SyncState::Validated => (l.translate("Simulation validated."), p.accent),
        };
        let activity = self.transfer_error.as_deref().unwrap_or(&self.status);
        if self.pending_profile.is_some() {
            row = row
                .child(l.translate("Discard unsaved changes?").to_owned())
                .child(self.button(
                    "cancel-profile",
                    l.translate("Cancel"),
                    false,
                    cx,
                    |this, _, _| this.pending_profile = None,
                ))
                .child(self.button(
                    "confirm-profile",
                    l.translate("Switch profile"),
                    true,
                    cx,
                    |this, window, cx| {
                        if let Some(name) = this.pending_profile.take() {
                            this.activate_profile(name, window, cx);
                        }
                    },
                ));
        } else if let Some(scope) = self.confirm {
            row = row
                .child(if simulated {
                    l.translate("Simulation · no USB writes").to_owned()
                } else {
                    l.text(Text::Persistence).to_owned()
                })
                .child(
                    self.button("cancel", l.translate("Cancel"), false, cx, |this, _, _| {
                        this.confirm = None
                    }),
                )
                .child(self.primary(
                    "confirm",
                    l.translate(if simulated {
                        "Validate preview"
                    } else {
                        "Send to keyboard"
                    }),
                    cx,
                    move |this, _, cx| {
                        this.confirm = None;
                        this.start_worker(scope, cx);
                    },
                ));
            if matches!(scope, Apply::Profile) && !simulated {
                row = row.child(
                    l.translate("This also replaces key mappings and macros.")
                        .to_owned(),
                );
            }
        } else if self.page != Page::Settings {
            let scope = self.apply_scope();
            let action = if simulated {
                l.translate(if scope == Apply::Lighting {
                    "Validate lighting"
                } else {
                    "Validate profile"
                })
            } else {
                l.text(scope.label())
            };
            let state = match sync {
                SyncState::Working => Some(working),
                SyncState::Received => Some(l.translate("Sent")),
                SyncState::Validated => Some(l.translate("Validated")),
                SyncState::Local if !self.device.ready() => Some(action),
                SyncState::Local => None,
            };
            if let Some(state) = state {
                row = row.child(
                    div()
                        .h(px(36.))
                        .px_4()
                        .flex()
                        .items_center()
                        .rounded_md()
                        .bg(rgb(p.control))
                        .text_sm()
                        .font_semibold()
                        .text_color(rgb(p.muted))
                        .child(state.to_owned()),
                );
            } else {
                row = row.child(self.primary("apply", action, cx, move |this, _, _| {
                    this.confirm = Some(scope)
                }));
            }
        }
        let status = div()
            .id("device-status")
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_xs()
            .child(div().size(px(6.)).rounded_full().bg(rgb(signal)))
            .child(
                div()
                    .text_color(rgb(if sync == SyncState::Local {
                        p.muted
                    } else {
                        p.text
                    }))
                    .child(label.to_owned()),
            )
            .when(sync == SyncState::Received, |line| {
                line.tooltip(design::tooltip(l.translate(
                    "The keyboard acknowledged the transfer. Active settings have not been read.",
                )))
                .child(
                    div()
                        .text_color(rgb(p.muted))
                        .child(l.translate("Active settings not read").to_owned()),
                )
            })
            .when(!activity.is_empty(), |line| {
                line.child(
                    div()
                        .text_color(rgb(if self.transfer_error.is_some() {
                            design::ERROR
                        } else {
                            p.muted
                        }))
                        .child(activity.to_owned()),
                )
            });
        div()
            .min_h(px(design::FOOTER_HEIGHT))
            .px(px(design::WORKSPACE_INSET))
            .py_2()
            .bg(rgb(p.sidebar))
            .border_t_1()
            .border_color(rgb(p.border))
            .child(
                div()
                    .w_full()
                    .max_w(px(design::WORKSPACE_MAX_WIDTH))
                    .mx_auto()
                    .flex()
                    .flex_wrap()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .child(status)
                    .child(row),
            )
    }

    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let p = Palette::new(self.dark, self.library.settings.accent);
        let connected = self.device.ready() && self.backend == Backend::Hardware;
        let signal = if connected {
            design::SUCCESS
        } else if self.backend == Backend::Simulated {
            p.accent
        } else {
            p.muted
        };
        let mut nav = div()
            .w(px(SIDEBAR_WIDTH))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .bg(rgb(p.sidebar))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .px_2()
                    .pt_3()
                    .pb_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .size(px(28.))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_md()
                                    .bg(rgb(p.active))
                                    .child(design::icon(Icon::Keys, p.accent)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(div().text_sm().font_semibold().child("ozone"))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(p.muted))
                                                    .child(concat!("v", env!("CARGO_PKG_VERSION"))),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(p.muted))
                                            .child("Battle Royale"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(
                                div()
                                    .size(px(6.))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .bg(rgb(signal)),
                            )
                            .child(
                                div().min_w_0().truncate().child(
                                    if self.backend == Backend::Simulated {
                                        l.translate("Simulation")
                                    } else if connected {
                                        l.translate("Connected")
                                    } else {
                                        self.connection_label()
                                    }
                                    .to_owned(),
                                ),
                            ),
                    ),
            );
        for (page, icon, label) in [
            (Page::Home, Icon::Home, l.translate("Home")),
            (Page::Lighting, Icon::Lighting, l.text(Text::Lighting)),
            (Page::Profiles, Icon::Profiles, l.text(Text::Profiles)),
            (Page::Keys, Icon::Keys, l.text(Text::KeyMap)),
            (Page::Macros, Icon::Macros, l.text(Text::Macros)),
            (Page::Settings, Icon::Settings, l.translate("Settings")),
        ] {
            if page == Page::Settings {
                nav = nav.child(div().flex_1());
            }
            let selected =
                self.page == page || (page == Page::Lighting && self.page == Page::PerKey);
            let hover = p.hover;
            let accent = p.accent;
            nav = nav.child(
                div()
                    .id(("section", page as usize))
                    .focusable()
                    .tab_stop(true)
                    .relative()
                    .focus(move |style| style.bg(rgb(hover)))
                    .h(px(36.))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded_md()
                    .cursor_pointer()
                    .text_sm()
                    .bg(rgb(if selected { p.control } else { p.sidebar }))
                    .text_color(rgb(if selected { p.text } else { p.muted }))
                    .hover(move |style| style.bg(rgb(hover)))
                    .active(|style| style.opacity(0.82))
                    .when(selected, |item| {
                        item.font_semibold().child(
                            div()
                                .absolute()
                                .left_0()
                                .top(px(9.))
                                .w(px(2.))
                                .h(px(18.))
                                .rounded_full()
                                .bg(rgb(accent)),
                        )
                    })
                    .child(design::icon(
                        icon,
                        if selected { p.accent } else { p.muted },
                    ))
                    .child(label.to_owned())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.page = page;
                        this.update_selected_colour(window, cx);
                        cx.notify();
                    })),
            );
        }
        nav
    }

    pub(super) fn profile_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let l = self.language();
        div()
            .id("active-profile")
            .flex()
            .items_center()
            .gap_2()
            .min_w_0()
            .max_w(px(212.))
            .px_3()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(rgb(if self.show_profiles {
                p.accent
            } else {
                p.border
            }))
            .bg(rgb(if self.show_profiles {
                p.active
            } else {
                p.sidebar
            }))
            .child(design::icon(Icon::Profiles, p.muted))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(p.muted))
                            .child(l.translate("Active local profile").to_owned()),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .truncate()
                            .child(self.library.active.clone()),
                    ),
            )
            .child(design::icon(Icon::Chevron, p.muted))
            .when(self.busy, |control| control.opacity(0.55))
            .when(!self.busy, |control| {
                control
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(p.hover)))
                    .focus(move |style| style.border_color(rgb(p.accent)))
                    .active(move |style| style.bg(rgb(p.active)))
                    .tooltip(design::tooltip(
                        l.translate("Switch between profiles saved on this PC."),
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if !this.busy {
                            this.show_profiles = !this.show_profiles;
                            cx.notify();
                        }
                    }))
            })
    }

    fn profile_choices(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, self.library.settings.accent);
        div()
            .id("profile-choices")
            .occlude()
            .w(px(212.))
            .max_h(px(240.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1()
            .p_1()
            .mt_1()
            .rounded_md()
            .border_1()
            .border_color(rgb(p.border))
            .shadow_md()
            .bg(rgb(p.surface))
            .children(
                self.library
                    .profiles
                    .keys()
                    .enumerate()
                    .map(|(index, name)| {
                        let profile = name.clone();
                        self.button(
                            ("choose-profile", index),
                            name,
                            *name == self.library.active,
                            cx,
                            move |this, window, cx| {
                                this.request_profile(profile.clone(), window, cx);
                                this.show_profiles = false;
                            },
                        )
                    }),
            )
    }

    pub(super) fn home(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let p = Palette::new(self.dark, self.library.settings.accent);
        p.panel()
            .flex_1()
            .child(
                div()
                    .text_xl()
                    .font_semibold()
                    .child(l.translate("Home").to_owned()),
            )
            .child(
                div().text_sm().child(
                    l.translate("The current device configuration cannot be read.")
                        .to_owned(),
                ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(
                        "home-lighting",
                        l.text(Text::Lighting),
                        true,
                        cx,
                        |this, _, _| this.page = Page::Lighting,
                    ))
                    .child(self.button(
                        "home-profiles",
                        l.text(Text::Profiles),
                        false,
                        cx,
                        |this, _, _| this.page = Page::Profiles,
                    )),
            )
    }

    pub(super) fn profiles(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let p = Palette::new(self.dark, self.library.settings.accent);
        let actions = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(self.button(
                "save-local",
                l.text(Text::SaveProfile),
                true,
                cx,
                |this, window, cx| {
                    this.store_profile(false, window, cx);
                },
            ))
            .child(self.button(
                "new-local",
                l.translate("New profile"),
                false,
                cx,
                |this, window, cx| {
                    if this.require_new_profile_name(cx) {
                        this.store_profile(true, window, cx);
                    }
                },
            ))
            .child(self.button(
                "duplicate",
                l.translate("Duplicate"),
                false,
                cx,
                |this, window, cx| {
                    if this.require_new_profile_name(cx) {
                        this.duplicate_profile(window, cx);
                    }
                },
            ))
            .child(self.button(
                "rename",
                l.translate("Rename"),
                false,
                cx,
                |this, window, cx| {
                    if this.require_new_profile_name(cx) {
                        this.rename_profile(window, cx);
                    }
                },
            ))
            .child(
                self.button("delete", l.translate("Delete"), false, cx, |this, _, _| {
                    if this.library.profiles.len() > 1 {
                        this.delete_pending = true;
                    } else {
                        this.status = this
                            .language()
                            .translate("Keep at least one local profile.")
                            .into();
                    }
                }),
            )
            .child(self.button(
                "restore",
                l.translate("Restore saved profile"),
                false,
                cx,
                |this, window, cx| {
                    this.activate_profile(this.library.active.clone(), window, cx);
                },
            ))
            .child(self.button(
                "open",
                l.translate("Import profile"),
                false,
                cx,
                |this, window, cx| this.open_profile(window, cx),
            ))
            .child(self.button(
                "save",
                l.translate("Export profile"),
                false,
                cx,
                |this, _, cx| this.save_profile(cx),
            ));
        p.panel()
            .flex_1()
            .child(
                div()
                    .text_xl()
                    .font_semibold()
                    .child(l.translate("Local profiles").to_owned()),
            )
            .child(
                div().text_sm().text_color(rgb(p.muted)).child(
                    l.translate(
                        "Activating a local profile loads its settings without sending them.",
                    )
                    .to_owned(),
                ),
            )
            .child(self.profile_choices(cx))
            .child(Input::new(&self.profile_name).w(px(250.)))
            .child(actions)
            .when(self.delete_pending, |panel| {
                panel.child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(l.translate("Delete the active local profile?").to_owned())
                        .child(self.button(
                            "delete-confirm",
                            l.translate("Delete"),
                            true,
                            cx,
                            |this, window, cx| {
                                this.delete_pending = false;
                                if let Some(next) = this
                                    .library
                                    .profiles
                                    .keys()
                                    .find(|name| **name != this.library.active)
                                    .cloned()
                                {
                                    this.library.profiles.remove(&this.library.active);
                                    this.activate_profile(next, window, cx);
                                }
                            },
                        ))
                        .child(self.button(
                            "delete-cancel",
                            l.translate("Cancel"),
                            false,
                            cx,
                            |this, _, _| this.delete_pending = false,
                        )),
                )
            })
            .child(
                div().text_sm().text_color(rgb(p.muted)).child(
                    l.translate("Device profile storage is unverified.")
                        .to_owned(),
                ),
            )
    }

    pub(super) fn settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.language();
        let p = Palette::new(self.dark, self.library.settings.accent);
        p.panel()
            .flex_1()
            .child(
                div()
                    .text_xl()
                    .font_semibold()
                    .child(l.translate("Settings").to_owned()),
            )
            .child(self.appearance(cx))
            .child(div().text_sm().child(l.translate("Backend").to_owned()))
            .child(
                div().flex().gap_2().children(
                    [
                        (Backend::Hardware, l.translate("Use USB keyboard")),
                        (Backend::Simulated, l.translate("Simulated keyboard")),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, (backend, name))| {
                        self.button(
                            ("backend", index),
                            name,
                            self.backend == backend,
                            cx,
                            move |this, _, cx| {
                                if this.confirm.is_none() && this.backend != backend {
                                    this.backend = backend;
                                    this.device = Connection::Checking;
                                    this.acknowledged = None;
                                    this.simulate_check = None;
                                    this.transfer_error = None;
                                    this.status.clear();
                                    this.refresh_connection(cx);
                                }
                            },
                        )
                    }),
                ),
            )
            .when(self.backend == Backend::Hardware, |panel| {
                panel.child(div().flex().child(self.button(
                    "detect",
                    l.translate("Detect again"),
                    false,
                    cx,
                    |this, _, cx| this.refresh_connection(cx),
                )))
            })
            .child(
                div().text_sm().text_color(rgb(p.muted)).child(
                    l.translate("Simulation validates profiles without opening or writing to USB.")
                        .to_owned(),
                ),
            )
            .child(l.translate("Accent colour").to_owned())
            .child(
                div().flex().gap_2().children(
                    [0x80bffc, 0x7ddfc0, 0xc3a3f7, 0xf2bc82]
                        .into_iter()
                        .enumerate()
                        .map(|(index, accent)| {
                            div()
                                .id(("accent", index))
                                .size(px(26.))
                                .rounded_md()
                                .bg(rgb(accent))
                                .border_1()
                                .border_color(rgb(if self.library.settings.accent == accent {
                                    p.text
                                } else {
                                    p.border
                                }))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.library.settings.accent = accent;
                                    this.update_theme(window, cx);
                                    this.persist();
                                    cx.notify();
                                }))
                        }),
                ),
            )
    }
}
