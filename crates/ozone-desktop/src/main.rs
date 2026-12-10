#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod chrome;
mod colour_plane;
mod design;
mod device;
mod keyboard_map;
mod keyboard_view;
mod level;
mod preview_effects;
mod profile;
mod screens;
mod storage;

use design::{Icon, Palette, CONTROL_HEIGHT, INSPECTOR_WIDTH, SIDEBAR_WIDTH};
use device::{Backend, Connection, Scope as Apply, Transfer};
use gpui::{
    div, prelude::*, px, rgb, size, Animation, AnimationExt, App, Bounds, Context, Div, Entity,
    SharedString, Window, WindowBounds, WindowOptions,
};
use gpui_component::{
    input::{Input, InputEvent, InputState, TextareaState},
    select::{SearchableVec, Select, SelectEvent, SelectItem, SelectState},
    IndexPath, Root, Sizable, StyledExt, Theme, ThemeMode,
};
use keyboard_view::{Layout, Selection};
use ozone_keyboard::{Direction, Effect, Language, Languages, Text, LED_SLOTS};
use profile::Draft;
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};
use storage::Library;

const TITLE: &str = "Ozone Battle Royale";

fn main() {
    let languages = match load_languages() {
        Ok(languages) => languages,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };
    gpui_platform::application().run(move |cx: &mut App| {
        gpui_component::init(cx);
        let bounds = Bounds::centered(None, size(px(1280.), px(810.)), cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(840.), px(620.))),
                ..Default::default()
            },
            move |window, cx| {
                window.set_window_title(TITLE);
                Theme::change(ThemeMode::Dark, Some(window), cx);
                let view = cx.new(|cx| Desktop::new(languages, window, cx));
                view.update(cx, |this, cx| {
                    this.update_theme(window, cx);
                    this.monitor(cx);
                });
                let guard = view.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    guard.update(cx, |this, _| !this.busy).unwrap_or(true)
                });
                cx.new(|cx| Root::new(view, window, cx))
            },
        );
        cx.spawn(async move |cx| {
            if let Err(error) = result.await {
                eprintln!("{error}");
                cx.update(|cx| cx.quit());
            } else {
                cx.update(|cx| cx.activate(true));
            }
        })
        .detach();
    });
}

fn load_languages() -> std::io::Result<Languages> {
    let beside_exe = std::env::current_exe()?.with_file_name("locales");
    let in_workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ozone-keyboard/locales");
    for path in [beside_exe, in_workspace] {
        if path.is_dir() {
            return Languages::from_directory(&path);
        }
    }
    Languages::bundled()
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    Home,
    #[default]
    Lighting,
    PerKey,
    Profiles,
    Keys,
    Macros,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SyncState {
    Local,
    Working,
    Received,
    Validated,
}

impl Apply {
    fn label(self) -> Text {
        match self {
            Self::Lighting => Text::ApplyLighting,
            Self::Profile => Text::ApplyProfile,
        }
    }
}

struct Desktop {
    languages: Languages,
    locale: String,
    dark: bool,
    page: Page,
    layout: Option<Layout>,
    draft: Draft,
    selection: Selection,
    geometry: keyboard_view::Geometry,
    color: Entity<InputState>,
    hsv: [f32; 3],
    colour_drag: Option<colour_plane::Channel>,
    preview_phase: f32,
    previous_preview_frame: Option<Instant>,
    #[cfg(windows)]
    windows_keys_watch: Option<gpui::Task<()>>,
    last_window_motion: Instant,
    waiting_for_window: bool,
    rgb_inputs: [Entity<InputState>; 3],
    level_drag: Option<level::Level>,
    effects: Entity<SelectState<SearchableVec<EffectItem>>>,
    _subscriptions: Vec<gpui::Subscription>,
    base: Entity<InputState>,
    slot: Entity<InputState>,
    bindings: Entity<TextareaState>,
    macros: Entity<TextareaState>,
    library: Library,
    profile_name: Entity<InputState>,
    backend: Backend,
    device: Connection,
    acknowledged: Option<(Draft, Apply, u64)>,
    simulate_check: Option<(Draft, Apply, u64)>,
    advanced_revision: u64,
    delete_pending: bool,
    pending_profile: Option<String>,
    show_profiles: bool,
    show_led_tools: bool,
    file: Option<PathBuf>,
    confirm: Option<Apply>,
    busy: bool,
    status: String,
    transfer_error: Option<String>,
}

#[derive(Clone)]
struct EffectItem {
    effect: Effect,
    name: SharedString,
}

impl SelectItem for EffectItem {
    type Value = Effect;
    fn title(&self) -> SharedString {
        self.name.clone()
    }
    fn value(&self) -> &Effect {
        &self.effect
    }
}

fn effect_items(language: &Language) -> Vec<EffectItem> {
    Effect::ALL
        .into_iter()
        .map(|effect| EffectItem {
            effect,
            name: language.effect(effect).to_owned().into(),
        })
        .collect()
}

impl Desktop {
    fn new(languages: Languages, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (library, status) = match Library::load() {
            Ok(library) => (library, String::new()),
            Err(error) => (Library::default(), error.to_string()),
        };
        let draft = library
            .profiles
            .get(&library.active)
            .cloned()
            .unwrap_or_default();
        let backend = if std::env::args_os().any(|arg| arg == "--simulate") {
            Backend::Simulated
        } else {
            Backend::Hardware
        };
        let items = effect_items(languages.select(&library.settings.locale));
        let index = items
            .iter()
            .position(|item| item.effect == draft.effect)
            .map(|row| IndexPath::default().row(row));
        let effects = cx.new(|cx| {
            SelectState::new(SearchableVec::new(items), index, window, cx).searchable(true)
        });
        let select_subscription = cx.subscribe_in(
            &effects,
            window,
            |this, _, event: &SelectEvent<SearchableVec<EffectItem>>, _, cx| {
                if let SelectEvent::Confirm(Some(effect)) = event {
                    if !this.busy && this.confirm.is_none() {
                        this.draft.effect = *effect;
                        this.selection.strike = None;
                        cx.notify();
                    }
                }
            },
        );
        let hsv = to_hsv(draft.color);
        let color = cx.new(|cx| InputState::new(window, cx).default_value(hex(draft.color)));
        let rgb_inputs = std::array::from_fn(|index| {
            cx.new(|cx| InputState::new(window, cx).default_value(draft.color[index].to_string()))
        });
        let bindings = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(6)
                .default_value(serde_json::to_string_pretty(&draft.bindings).unwrap_or_default())
        });
        let macros = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(8)
                .default_value(serde_json::to_string_pretty(&draft.macros).unwrap_or_default())
        });
        let mut subscriptions = vec![select_subscription];
        subscriptions.push(cx.observe_window_bounds(window, |this, _, cx| {
            this.track_window_motion(cx);
        }));
        subscriptions.push(
            cx.subscribe_in(&color, window, |this, input, event, window, cx| {
                if !this.colour_editable()
                    || !matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur)
                {
                    return;
                }
                match parse_color(input.read(cx).value().as_str()) {
                    Some(color) => this.commit_colour(color, window, cx),
                    None => {
                        this.status = this
                            .language()
                            .translate("Enter a six-digit RGB colour.")
                            .into();
                        cx.notify();
                    }
                }
            }),
        );
        for input in &rgb_inputs {
            subscriptions.push(
                cx.subscribe_in(input, window, |this, _, event, window, cx| {
                    if !this.colour_editable()
                        || !matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur)
                    {
                        return;
                    }
                    let [r, g, b] = this
                        .rgb_inputs
                        .each_ref()
                        .map(|input| input.read(cx).value().trim().parse::<u8>());
                    if let (Ok(r), Ok(g), Ok(b)) = (r, g, b) {
                        this.commit_colour([r, g, b], window, cx);
                    } else {
                        this.status = this
                            .language()
                            .translate("RGB channels must be between 0 and 255.")
                            .into();
                        cx.notify();
                    }
                }),
            );
        }
        for field in [&bindings, &macros] {
            subscriptions.push(cx.subscribe(field, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.advanced_revision = this.advanced_revision.wrapping_add(1);
                    cx.notify();
                }
            }));
        }
        Self {
            languages,
            locale: library.settings.locale.clone(),
            dark: library.settings.dark,
            page: Page::Lighting,
            layout: library.settings.layout,
            selection: Selection::default(),
            effects,
            geometry: keyboard_view::Geometry::new(Layout::SpanishIso, 36.0),
            _subscriptions: subscriptions,
            hsv,
            colour_drag: None,
            preview_phase: 0.,
            previous_preview_frame: None,
            #[cfg(windows)]
            windows_keys_watch: None,
            last_window_motion: Instant::now(),
            waiting_for_window: false,
            rgb_inputs,
            level_drag: None,
            color,
            base: cx.new(|cx| InputState::new(window, cx).default_value(hex(draft.base))),
            slot: cx.new(|cx| InputState::new(window, cx).default_value("0")),
            bindings,
            macros,
            advanced_revision: 0,
            profile_name: cx
                .new(|cx| InputState::new(window, cx).default_value(library.active.clone())),
            backend,
            device: if backend == Backend::Simulated {
                Connection::Simulated
            } else {
                Connection::Checking
            },
            library,
            draft,
            acknowledged: None,
            simulate_check: None,
            delete_pending: false,
            pending_profile: None,
            show_profiles: false,
            show_led_tools: false,
            file: None,
            confirm: None,
            busy: false,
            status,
            transfer_error: None,
        }
    }

    fn language(&self) -> &Language {
        self.languages.select(&self.locale)
    }

    fn layout(&self) -> Layout {
        self.layout.unwrap_or_else(|| {
            if self
                .language()
                .code()
                .split(['-', '_'])
                .next()
                .is_some_and(|code| code.eq_ignore_ascii_case("es"))
            {
                Layout::SpanishIso
            } else {
                Layout::UsAnsi
            }
        })
    }

    fn button(
        &self,
        id: impl Into<gpui::ElementId>,
        label: &str,
        active: bool,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> gpui::Stateful<Div> {
        let p = Palette::new(self.dark, self.library.settings.accent);
        let hover = p.hover;
        let focus = p.accent;
        let pressed = p.active;
        div()
            .id(id)
            .h(px(CONTROL_HEIGHT))
            .px_2()
            .flex()
            .items_center()
            .text_sm()
            .rounded_md()
            .border_1()
            .border_color(rgb(if active { p.border } else { p.control }))
            .bg(rgb(if active { p.active } else { p.control }))
            .text_color(rgb(p.text))
            .when(self.busy, |button| button.opacity(0.57))
            .when(!self.busy, |button| {
                button
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(hover)))
                    .active(move |style| style.bg(rgb(pressed)).opacity(0.83))
                    .focus(move |style| style.border_color(rgb(focus)))
            })
            .child(label.to_owned())
            .on_click(cx.listener(move |this, _, window, cx| {
                if !this.busy {
                    action(this, window, cx);
                    cx.notify();
                }
            }))
    }

    fn primary(
        &self,
        id: &'static str,
        label: &str,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> gpui::Stateful<Div> {
        let p = self.palette();
        div()
            .id(id)
            .focusable()
            .tab_stop(true)
            .h(px(36.))
            .px_4()
            .flex()
            .items_center()
            .text_sm()
            .rounded_md()
            .border_1()
            .cursor_pointer()
            .font_semibold()
            .border_color(rgb(p.accent))
            .bg(rgb(p.accent))
            .text_color(rgb(0x080f1c))
            .hover(move |style| style.bg(rgb(p.accent)).opacity(0.9))
            .focus(move |style| style.border_color(rgb(p.text)))
            .active(|style| style.opacity(0.8))
            .child(label.to_owned())
            .on_click(cx.listener(move |this, _, window, cx| {
                if !this.busy {
                    action(this, window, cx);
                    cx.notify();
                }
            }))
    }

    fn palette(&self) -> Palette {
        Palette::new(self.dark, self.library.settings.accent)
    }

    fn update_theme(&self, window: &mut Window, cx: &mut App) {
        Theme::change(
            if self.dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        chrome::theme(window, self.dark);
        let palette = self.palette();
        let theme = Theme::global_mut(cx);
        theme.colors.primary = rgb(palette.accent).into();
        theme.colors.ring = rgb(palette.accent).into();
        theme.colors.background = rgb(palette.surface).into();
        theme.colors.border = rgb(palette.border).into();
        theme.colors.slider_bar = rgb(palette.accent).into();
        theme.colors.slider_thumb = rgb(palette.text).into();
    }

    fn set_colour(&mut self, color: [u8; 3], window: &mut Window, cx: &mut Context<Self>) {
        self.set_colour_inner(color, true, window, cx);
    }

    fn colour_editable(&self) -> bool {
        !self.busy
            && self.confirm.is_none()
            && (self.page == Page::Lighting
                || (self.page == Page::PerKey && !self.selection.slots.is_empty()))
    }

    fn commit_colour(&mut self, color: [u8; 3], window: &mut Window, cx: &mut Context<Self>) {
        if color != from_hsv(self.hsv) {
            self.status.clear();
            self.set_colour(color, window, cx);
            cx.notify();
        }
    }

    fn set_colour_inner(
        &mut self,
        color: [u8; 3],
        update_hsv: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page == Page::PerKey {
            if self.selection.slots.is_empty() {
                self.status = self
                    .language()
                    .translate("Select a key on the keyboard.")
                    .into();
                return;
            }
            for &slot in &self.selection.slots {
                self.draft.leds.insert(slot, color);
            }
            self.draft.effect = Effect::Custom;
            self.sync_effect(window, cx);
        } else {
            self.draft.color = color;
        }
        if update_hsv {
            self.recall(color);
            self.sync_colour(color, window, cx);
        } else {
            self.sync_rgb(color, window, cx);
        }
    }

    fn update_selected_colour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut color = self.draft.color;
        if self.page == Page::PerKey {
            color = self.draft.base;
            if let Some(slot) = self.selection.slots.first() {
                color = self
                    .draft
                    .leds
                    .get(slot)
                    .copied()
                    .unwrap_or(self.draft.base);
                self.slot.update(cx, |input, cx| {
                    input.set_value(slot.to_string(), window, cx)
                });
            }
        }
        self.sync_colour(color, window, cx);
    }

    fn sync_colour(&mut self, color: [u8; 3], window: &mut Window, cx: &mut Context<Self>) {
        self.hsv = to_hsv(color);
        self.sync_rgb(color, window, cx);
    }

    fn sync_rgb(&self, color: [u8; 3], window: &mut Window, cx: &mut Context<Self>) {
        self.color
            .update(cx, |input, cx| input.set_value(hex(color), window, cx));
        for (input, value) in self.rgb_inputs.iter().zip(color) {
            input.update(cx, |input, cx| {
                input.set_value(value.to_string(), window, cx)
            });
        }
    }

    fn sync_effect(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.effects.update(cx, |state, cx| {
            if state.selected_value() != Some(&self.draft.effect) {
                state.set_items(
                    SearchableVec::new(effect_items(self.language())),
                    window,
                    cx,
                );
                state.set_selected_value(&self.draft.effect, window, cx);
            }
        });
    }

    fn select_per_key(&mut self) {
        self.page = Page::PerKey;
    }

    fn collect(&self, complete: bool, cx: &App) -> Result<Draft, String> {
        let mut draft = self.draft.clone();
        if complete {
            draft.bindings = serde_json::from_str(self.bindings.read(cx).value().as_str())
                .map_err(|error| error.to_string())?;
            draft.macros = serde_json::from_str(self.macros.read(cx).value().as_str())
                .map_err(|error| error.to_string())?;
        }
        Ok(draft)
    }

    fn open_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.language();
        let Some(path) = profile_dialog(l.translate("Import profile")).pick_file() else {
            return;
        };
        let result = fs::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<Draft>(&bytes).map_err(|error| error.to_string())
            })
            .and_then(|draft| {
                draft
                    .to_profile(true)
                    .map_err(|error| l.invalid_setting(error))?;
                Ok(draft)
            });
        match result {
            Ok(draft) => {
                let base: String = path
                    .file_stem()
                    .and_then(|name| name.to_str())
                    .unwrap_or("Ozone")
                    .chars()
                    .filter(|ch| !ch.is_control())
                    .take(38)
                    .collect();
                let mut name = if base.trim().is_empty() {
                    "Ozone".to_owned()
                } else {
                    base.clone()
                };
                for suffix in 2.. {
                    if !self.library.profiles.contains_key(&name) {
                        break;
                    }
                    name = format!("{base} ({suffix})");
                }
                self.library.profiles.insert(name.clone(), draft);
                self.status = self.language().translate("Profile imported.").into();
                // Keep the draft in view if there are edits that have not been saved.
                self.request_profile(name, window, cx);
                self.persist();
                self.file = Some(path);
            }
            Err(error) => self.status = error,
        }
    }

    fn save_profile(&mut self, cx: &App) {
        let l = self.language();
        let result = self.collect(true, cx).and_then(|draft| {
            draft
                .to_profile(true)
                .map_err(|error| l.invalid_setting(error))?;
            serde_json::to_vec_pretty(&draft).map_err(|error| error.to_string())
        });
        match result {
            Ok(bytes) => {
                let dialog =
                    profile_dialog(l.translate("Export profile")).set_file_name("ozone.json");
                if let Some(path) = dialog.save_file() {
                    match fs::write(&path, bytes) {
                        Ok(()) => {
                            self.file = Some(path);
                            self.status = self.language().translate("Profile saved.").into();
                        }
                        Err(error) => self.status = error.to_string(),
                    }
                }
            }
            Err(error) => self.status = error,
        }
    }

    fn start_worker(&mut self, apply: Apply, cx: &mut Context<Self>) {
        self.transfer_error = None;
        let complete = matches!(apply, Apply::Profile);
        let profile = self.collect(complete, cx).and_then(|draft| {
            draft
                .to_profile(complete)
                .map(|profile| (draft, profile))
                .map_err(|error| self.language().invalid_setting(error))
        });
        match profile {
            Ok((draft, profile)) => {
                let backend = self.backend;
                let expected = self.device.clone();
                let revision = self.advanced_revision;
                let unchanged = if backend == Backend::Hardware {
                    &self.acknowledged
                } else {
                    &self.simulate_check
                };
                if unchanged.as_ref().is_some_and(|(previous, scope, _)| {
                    if complete {
                        *scope == Apply::Profile && previous == &draft
                    } else {
                        previous.same_lighting(&draft)
                    }
                }) {
                    self.status = self.language().translate("No new changes to send.").into();
                    return;
                }
                self.busy = true;
                let task =
                    cx.background_spawn(async move { backend.apply(&profile, apply, &expected) });
                cx.spawn(async move |entity, cx| {
                    let result = task.await;
                    let _ = entity.update(cx, |this, cx| {
                        this.finish_write(result, draft, apply, revision);
                        cx.notify();
                    });
                })
                .detach();
            }
            Err(error) => self.transfer_error = Some(error),
        }
    }

    fn finish_write(&mut self, result: Transfer, draft: Draft, scope: Apply, revision: u64) {
        self.busy = false;
        self.status.clear();
        self.transfer_error = match result {
            Transfer::Acknowledged => {
                self.recall(draft.color);
                self.persist();
                self.acknowledged = Some((draft, scope, revision));
                None
            }
            Transfer::PreviewValidated => {
                self.simulate_check = Some((draft, scope, revision));
                None
            }
            Transfer::NotReady(connection) => {
                self.device = connection;
                self.acknowledged = None;
                Some(
                    self.language()
                        .translate("Device connection changed. Review before retrying.")
                        .into(),
                )
            }
            Transfer::Error(error) => {
                self.acknowledged = None;
                Some(self.language().error(&error))
            }
        };
    }

    fn require_new_profile_name(&mut self, cx: &App) -> bool {
        if self.profile_name.read(cx).value().trim() == self.library.active {
            self.status = self
                .language()
                .translate("Enter a different profile name.")
                .into();
            return false;
        }
        true
    }

    fn duplicate_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.valid_profile_name(cx) else {
            return;
        };
        if let Some(profile) = self.library.profiles.get(&self.library.active).cloned() {
            self.library.profiles.insert(name.clone(), profile);
            self.request_profile(name, window, cx);
            self.persist();
        }
    }

    fn valid_profile_name(&mut self, cx: &App) -> Option<String> {
        let name = self.profile_name.read(cx).value().trim().to_owned();
        if name.is_empty() || name.chars().count() > 48 || name.chars().any(char::is_control) {
            self.status = self
                .language()
                .translate("Enter a profile name of 1–48 characters.")
                .into();
            None
        } else if name != self.library.active && self.library.profiles.contains_key(&name) {
            self.status = self
                .language()
                .translate("That profile name is already in use.")
                .into();
            None
        } else {
            Some(name)
        }
    }

    fn rename_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.valid_profile_name(cx) else {
            return;
        };
        if let Some(profile) = self.library.profiles.remove(&self.library.active) {
            self.library.profiles.insert(name.clone(), profile);
            self.library.active.clone_from(&name);
            self.profile_name
                .update(cx, |input, cx| input.set_value(name, window, cx));
            self.persist();
        }
    }

    fn sync_state(&self) -> SyncState {
        if self.busy {
            return SyncState::Working;
        }
        let latest = if self.backend == Backend::Hardware {
            &self.acknowledged
        } else {
            &self.simulate_check
        };
        if let Some((sent, scope, revision)) = latest {
            if sent.same_lighting(&self.draft) {
                let full = *scope == Apply::Profile
                    && *revision == self.advanced_revision
                    && sent.game == self.draft.game;
                if self.apply_scope() == Apply::Profile && !full {
                    return SyncState::Local;
                }
                if self.backend == Backend::Hardware {
                    return SyncState::Received;
                }
                return SyncState::Validated;
            }
        }
        SyncState::Local
    }

    fn apply_scope(&self) -> Apply {
        match self.page {
            Page::Profiles | Page::Keys | Page::Macros => Apply::Profile,
            _ => Apply::Lighting,
        }
    }

    fn track_window_motion(&mut self, cx: &mut Context<Self>) {
        const SETTLE: Duration = Duration::from_millis(110);
        self.last_window_motion = Instant::now();
        self.previous_preview_frame = None;
        if self.waiting_for_window {
            return;
        }
        self.waiting_for_window = true;
        let executor = cx.background_executor().clone();
        cx.spawn(async move |view, cx| {
            let mut delay = SETTLE;
            loop {
                executor.timer(delay).await;
                let result = view.update(cx, |this, cx| {
                    let remaining = SETTLE.saturating_sub(this.last_window_motion.elapsed());
                    if remaining.is_zero() {
                        this.waiting_for_window = false;
                        cx.notify();
                    }
                    remaining
                });
                match result {
                    Ok(remaining) if !remaining.is_zero() => delay = remaining,
                    _ => break,
                }
            }
        })
        .detach();
    }

    fn monitor(&self, cx: &mut Context<Self>) {
        let executor = cx.background_executor().clone();
        cx.spawn(async move |view, cx| loop {
            let Ok(backend) = view.update(cx, |this, _| this.backend) else {
                break;
            };
            let connection = executor.spawn(async move { backend.detect() }).await;
            if view
                .update(cx, |this, cx| {
                    if this.backend == backend && this.device != connection {
                        this.device = connection;
                        this.acknowledged = None;
                        cx.notify();
                    }
                })
                .is_err()
            {
                break;
            }
            executor.timer(Duration::from_secs(2)).await;
        })
        .detach();
    }

    fn refresh_connection(&self, cx: &mut Context<Self>) {
        let backend = self.backend;
        let task = cx.background_spawn(async move { backend.detect() });
        cx.spawn(async move |entity, cx| {
            let connection = task.await;
            let _ = entity.update(cx, |this, cx| {
                if this.backend == backend && this.device != connection {
                    if this.device != Connection::Checking {
                        this.acknowledged = None;
                    }
                    this.device = connection;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn connection_label(&self) -> &str {
        let l = self.language();
        match &self.device {
            Connection::Checking => l.translate("Detecting keyboard…"),
            Connection::Missing => l.text(Text::NoKeyboard),
            #[cfg(windows)]
            Connection::Connected(_) => l.translate("Ozone detected"),
            Connection::Multiple => l.translate("Connect a single Ozone keyboard."),
            Connection::Error(error) => error,
            Connection::Simulated => l.translate("Simulation · no USB writes"),
            #[cfg(not(windows))]
            Connection::Unavailable => l.translate("USB transport is available on Windows."),
        }
    }

    fn persist(&mut self) {
        self.library.settings.locale.clone_from(&self.locale);
        self.library.settings.dark = self.dark;
        self.library.settings.layout = self.layout;
        if let Err(error) = self.library.save() {
            self.status = error.to_string();
        }
    }

    fn recall(&mut self, color: [u8; 3]) {
        let recent = &mut self.library.settings.recent;
        recent.retain(|entry| *entry != color);
        recent.insert(0, color);
        recent.truncate(8);
    }

    fn load_draft(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        self.draft = draft;
        self.selection.strike = None;
        self.sync_effect(window, cx);
        let bindings = serde_json::to_string_pretty(&self.draft.bindings).unwrap_or_default();
        let macros = serde_json::to_string_pretty(&self.draft.macros).unwrap_or_default();
        self.bindings
            .update(cx, |input, cx| input.set_value(bindings, window, cx));
        self.macros
            .update(cx, |input, cx| input.set_value(macros, window, cx));
        self.base.update(cx, |input, cx| {
            input.set_value(hex(self.draft.base), window, cx)
        });
        self.update_selected_colour(window, cx);
    }

    fn activate_profile(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(draft) = self.library.profiles.get(&name).cloned() {
            self.library.active.clone_from(&name);
            self.profile_name
                .update(cx, |input, cx| input.set_value(name, window, cx));
            self.load_draft(draft, window, cx);
            self.persist();
        }
    }

    fn request_profile(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        if name == self.library.active {
            return;
        }
        let dirty = self.collect(true, cx).map_or(true, |draft| {
            self.library.profiles.get(&self.library.active) != Some(&draft)
        });
        if dirty {
            self.pending_profile = Some(name);
        } else {
            self.activate_profile(name, window, cx);
        }
    }

    fn store_profile(
        &mut self,
        create_from_defaults: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(name) = self.valid_profile_name(cx) else {
            return;
        };
        let draft = if create_from_defaults {
            Ok(Draft::default())
        } else {
            self.collect(true, cx)
        };
        let draft = match draft.and_then(|draft| {
            draft
                .to_profile(true)
                .map_err(|error| self.language().invalid_setting(error))?;
            Ok(draft)
        }) {
            Ok(draft) => draft,
            Err(error) => {
                self.status = error;
                return;
            }
        };
        self.library.profiles.insert(name.clone(), draft);
        self.status = self.language().translate("Profile saved.").into();
        if create_from_defaults {
            self.request_profile(name, window, cx);
            self.persist();
        } else {
            self.activate_profile(name, window, cx);
        }
    }
}

#[cfg(windows)]
impl Desktop {
    fn watch_windows_keys(&mut self, active: bool, window: &Window, cx: &mut Context<Self>) {
        if !active {
            self.windows_keys_watch = None;
            return;
        }
        if self.windows_keys_watch.is_some() {
            return;
        }

        // GPUI's Windows event path can omit these key presses.
        let executor = cx.background_executor().clone();
        let keys = keyboard_view::WINDOWS_PREVIEW_KEYS;
        let mut previous = keys.map(|(code, _)| keyboard_view::windows_key_pressed(code));
        self.windows_keys_watch = Some(cx.spawn_in(window, async move |view, cx| loop {
            executor.timer(Duration::from_millis(12)).await;
            let result = view.update_in(cx, |this, window, cx| {
                let active = window.is_window_active();
                for ((code, key), was_pressed) in keys.into_iter().zip(&mut previous) {
                    let pressed = active && keyboard_view::windows_key_pressed(code);
                    if pressed && !*was_pressed && this.confirm.is_none() {
                        if key == "rightalt" {
                            this.selection.pending_left_ctrl = false;
                        }
                        if keyboard_view::physical_press(
                            &this.geometry,
                            &mut this.selection,
                            &this.draft,
                            key,
                        ) {
                            cx.notify();
                        }
                    }
                    *was_pressed = pressed;
                }
            });
            if result.is_err() {
                break;
            }
        }));
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, self.library.settings.accent);
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let compact = viewport.height < px(810.);
        let lighting = matches!(self.page, Page::Lighting | Page::PerKey);
        let stacked = width < 1072.0;
        let large = lighting && !stacked && viewport.height >= px(935.);
        let workspace_width =
            (width - SIDEBAR_WIDTH - 2. * design::WORKSPACE_INSET).min(design::WORKSPACE_MAX_WIDTH);
        let available = workspace_width
            - 48.
            - if stacked {
                0.
            } else {
                INSPECTOR_WIDTH + design::WORKSPACE_GAP
            };
        let unit = (available / 18.5).clamp(20.0, 62.0);
        self.geometry.refresh(self.layout(), unit);
        self.selection.caps_lock = window.capslock().on;
        self.selection.modifiers = window.modifiers();
        let animated = lighting && preview_effects::animated(&self.draft, self.selection.strike);
        let active = window.is_window_active() && !self.waiting_for_window;
        #[cfg(windows)]
        self.watch_windows_keys(lighting && window.is_window_active(), window, cx);
        if lighting && active && (animated || self.selection.animating()) {
            window.request_animation_frame();
        }
        if animated && active {
            let now = Instant::now();
            if let Some(previous) = self.previous_preview_frame.replace(now) {
                self.preview_phase += (now - previous).as_secs_f32().min(0.06)
                    * preview_effects::rate(self.draft.speed);
            }
        } else {
            self.previous_preview_frame = None;
        }
        let elapsed = self.preview_phase;
        let content = match self.page {
            Page::Home => self.home(cx).into_any_element(),
            Page::Profiles => self.profiles(cx).into_any_element(),
            Page::Keys | Page::Macros => self.advanced(cx).into_any_element(),
            Page::Settings => self.settings(cx).into_any_element(),
            Page::Lighting | Page::PerKey => div()
                .flex()
                .when(stacked, |body| body.flex_col())
                .gap(px(design::WORKSPACE_GAP))
                .when(large, |body| body.items_center())
                .when(!large, |body| body.items_start())
                .child(self.main_panel(elapsed, cx))
                .child(self.inspector(stacked, viewport.height < px(890.), cx))
                .into_any_element(),
        };
        let page_id = if self.page == Page::PerKey {
            Page::Lighting
        } else {
            self.page
        };
        div()
            .size_full()
            .flex()
            .bg(rgb(p.background))
            .text_color(rgb(p.text))
            .when(lighting, |root| {
                root.capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                    if !event.is_held
                        && this.confirm.is_none()
                        && keyboard_view::physical_press(
                            &this.geometry,
                            &mut this.selection,
                            &this.draft,
                            &event.keystroke.key,
                        )
                    {
                        cx.notify();
                    }
                }))
                .on_modifiers_changed(cx.listener(
                    |this, event: &gpui::ModifiersChangedEvent, window, cx| {
                        let old = this.selection.modifiers;
                        let new = event.modifiers;
                        let caps_changed = this.selection.caps_lock != event.capslock.on;
                        this.selection.caps_lock = event.capslock.on;
                        this.selection.modifiers = new;
                        if this.confirm.is_some() {
                            return;
                        }
                        for (pressed, key) in [
                            (new.shift && !old.shift, "shift"),
                            (new.control && !old.control, "ctrl"),
                            (new.alt && !old.alt, "alt"),
                            (new.platform && !old.platform, "win"),
                            (caps_changed, "capslock"),
                        ] {
                            if pressed {
                                let key = keyboard_view::modifier_side(key);
                                #[cfg(windows)]
                                {
                                    if key == "rightalt"
                                        || (key == "alt" && keyboard_view::right_alt_pressed())
                                    {
                                        this.selection.pending_left_ctrl = false;
                                        continue;
                                    }
                                    // Windows can send a synthetic left Ctrl before AltGr.
                                    if key == "ctrl" {
                                        this.selection.pending_left_ctrl = true;
                                        let desktop = cx.entity().downgrade();
                                        window.on_next_frame(move |_, cx| {
                                            let _ = desktop.update(cx, |this, cx| {
                                                if std::mem::take(
                                                    &mut this.selection.pending_left_ctrl,
                                                ) && !keyboard_view::right_alt_pressed()
                                                    && this.confirm.is_none()
                                                    && matches!(
                                                        this.page,
                                                        Page::Lighting | Page::PerKey
                                                    )
                                                    && keyboard_view::physical_press(
                                                        &this.geometry,
                                                        &mut this.selection,
                                                        &this.draft,
                                                        "ctrl",
                                                    )
                                                {
                                                    cx.notify();
                                                }
                                            });
                                        });
                                        continue;
                                    }
                                }
                                keyboard_view::physical_press(
                                    &this.geometry,
                                    &mut this.selection,
                                    &this.draft,
                                    key,
                                );
                            }
                        }
                        cx.notify();
                    },
                ))
            })
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("content")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(px(design::WORKSPACE_INSET))
                            .when(compact, |layout| layout.pt_4())
                            .when(!compact, |layout| layout.pt_6())
                            .pb_4()
                            .child(
                                div()
                                    .w_full()
                                    .max_w(px(design::WORKSPACE_MAX_WIDTH))
                                    .mx_auto()
                                    .flex()
                                    .flex_col()
                                    .when(large, |workspace| {
                                        workspace
                                            .min_h(
                                                viewport.height - px(design::FOOTER_HEIGHT + 48.),
                                            )
                                            .justify_center()
                                    })
                                    .child(self.workspace_header(compact, cx))
                                    .child(
                                        div().child(content).with_animation(
                                            ("screen", page_id as usize),
                                            Animation::new(design::TRANSITION)
                                                .with_easing(|t| 1. - (1. - t).powi(3)),
                                            |element, progress| {
                                                element
                                                    .relative()
                                                    .top(px(3. * (1. - progress)))
                                                    .opacity(0.88 + 0.12 * progress)
                                            },
                                        ),
                                    ),
                            ),
                    )
                    .child(self.footer(cx)),
            )
    }
}

fn directional(effect: Effect) -> bool {
    matches!(
        effect,
        Effect::VerticalWave | Effect::HorizontalWave | Effect::Rotating | Effect::Rain
    )
}

fn color_number([r, g, b]: [u8; 3]) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

fn to_hsv(color: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = color.map(|channel| f32::from(channel) / 255.0);
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let delta = hi - lo;
    let sector = if delta == 0.0 {
        0.0
    } else if hi == r {
        (g - b) / delta
    } else if hi == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    [
        sector.rem_euclid(6.0) * 60.0,
        if hi == 0.0 { 0.0 } else { delta / hi * 100.0 },
        hi * 100.0,
    ]
}

fn from_hsv([h, s, v]: [f32; 3]) -> [u8; 3] {
    let value = v / 100.0;
    let c = value * s / 100.0;
    let h = h / 60.0;
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let rgb = match h as u8 {
        0 => [c, x, 0.0],
        1 => [x, c, 0.0],
        2 => [0.0, c, x],
        3 => [0.0, x, c],
        4 => [x, 0.0, c],
        _ => [c, 0.0, x],
    };
    rgb.map(|channel| ((channel + value - c).clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn parse_color(value: &str) -> Option<[u8; 3]> {
    let value = value.trim().trim_start_matches('#');
    if value.len() != 6 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let [_, r, g, b] = u32::from_str_radix(value, 16).ok()?.to_be_bytes();
    Some([r, g, b])
}

fn profile_dialog(title: &str) -> rfd::FileDialog {
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter("JSON", &["json"])
}
