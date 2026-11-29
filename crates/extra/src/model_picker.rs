// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Model picker: choose which model answers, and the settings that go with it.
//!
//! A small trigger for a composer toolbar opens a menu. Each model has a short
//! line and a row of five-step meters under headings the owner names, and the
//! footer carries a note for the model the pointer or the arrows are on, so
//! what a choice costs is on screen before it is made. Under the models sit
//! switches for whatever travels with the model; a switch can unfold a choice
//! of levels while it is on.
//!
//! A long list can carry a search field over it, which keeps the models
//! whose name, tagline or provider hold every word typed. Models that name a
//! provider are grouped under it. Meters can be drawn as five steps or as
//! one bar, and a context column draws each model's context window as a bar
//! against the largest one on offer, with its size in short words.

mod compare;
mod list;

pub use compare::{cost_words, short_count};
pub use list::context_words;

use std::{cell::RefCell, rc::Rc};

use isonomic_ui::TestSupportExt as _;
use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
    input::{Input, InputEvent, InputState},
    kbd::Kbd,
    look,
    popover::{Popover, PopoverState},
    progress::Progress,
    rolling_number::RollingNumber,
    switch::Switch,
    v_flex,
};
use isonomic_ui::{
    Anchor, AnyElement, App, AppContext as _, Context, Edges, ElementId, Entity, FocusHandle,
    Focusable as _, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _,
    PathBuilder, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Subscription, Window, canvas, div, linear_color_stop, linear_gradient,
    point, prelude::FluentBuilder as _, px,
};

/// How many steps a meter has.
const STEPS: usize = 5;
/// The width of one meter column.
const COLUMN: f32 = 38.;
/// The space between meter columns.
const COLUMN_GAP: f32 = 10.;
/// The tallest the list grows before it scrolls, under its headings.
const LIST_HEIGHT: f32 = 256.;
/// The menu's width when it compares three or more measures.
const WIDE_MENU: f32 = 464.;
/// The width of the context column.
const CONTEXT_COLUMN: f32 = 64.;

/// Something a model can do that a conversation may need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    /// Reads images.
    Vision,
    /// Calls tools.
    Tools,
    /// Thinks before it answers.
    Reasoning,
}

impl Capability {
    /// Every capability, in the order badges are drawn.
    pub const ALL: [Capability; 3] = [Capability::Vision, Capability::Tools, Capability::Reasoning];

    /// The capability in a word.
    pub fn label(self) -> &'static str {
        match self {
            Capability::Vision => "Vision",
            Capability::Tools => "Tools",
            Capability::Reasoning => "Reasoning",
        }
    }

    fn icon(self) -> CatalogIcon {
        match self {
            Capability::Vision => CatalogIcon::ViewFilled,
            Capability::Tools => CatalogIcon::Tools,
            Capability::Reasoning => CatalogIcon::Idea,
        }
    }
}

/// How a model's ratings are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MeterStyle {
    /// Five short steps, as many lit as the rating. The default.
    #[default]
    Steps,
    /// One thin bar, filled as far as the rating goes.
    Bar,
}

/// A model on offer.
#[derive(Clone)]
pub struct ModelOption {
    id: SharedString,
    name: SharedString,
    tagline: Option<SharedString>,
    icon: Option<IconName>,
    ratings: Vec<u8>,
    note: Option<SharedString>,
    provider: Option<SharedString>,
    context: Option<u64>,
    speed: Option<f32>,
    price: Option<(f32, f32)>,
    capabilities: Vec<Capability>,
}

impl ModelOption {
    /// Create a model.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            tagline: None,
            icon: None,
            ratings: Vec::new(),
            note: None,
            provider: None,
            context: None,
            speed: None,
            price: None,
            capabilities: Vec::new(),
        }
    }

    /// How fast the model writes, in tokens per second. A picker without
    /// named columns compares models by speed, price and context window,
    /// each as five steps against the rest on offer.
    pub fn speed(mut self, tokens_per_second: f32) -> Self {
        self.speed = Some(tokens_per_second);
        self
    }

    /// What the model costs, in dollars per million tokens in and out.
    pub fn price(mut self, input: f32, output: f32) -> Self {
        self.price = Some((input, output));
        self
    }

    /// What the model can do, drawn as small badges after its name.
    pub fn capabilities(mut self, capabilities: impl IntoIterator<Item = Capability>) -> Self {
        self.capabilities = capabilities.into_iter().collect();
        self
    }

    /// Name who offers the model. Models with a provider are grouped under
    /// it, in the order each provider first appears, and the search finds
    /// them by it.
    pub fn provider(mut self, provider: impl Into<SharedString>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    /// How many tokens the model can hold at once. It shows in the context
    /// column, when the picker has one.
    pub fn context_window(mut self, tokens: u64) -> Self {
        self.context = Some(tokens);
        self
    }

    /// Two or three words on what the model is for.
    pub fn tagline(mut self, tagline: impl Into<SharedString>) -> Self {
        self.tagline = Some(tagline.into());
        self
    }

    /// An icon for the tile. Without one the tile shows the first letter.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Rate the model from 0 to 5 under each heading of the picker, in order.
    /// A model with no ratings, such as one that routes to others, shows
    /// "Not fixed" in place of the meters.
    pub fn ratings(mut self, ratings: impl IntoIterator<Item = u8>) -> Self {
        self.ratings = ratings.into_iter().collect();
        self
    }

    /// A line for the footer while this model is pointed at, such as how soon
    /// it starts and what it costs.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }
}

/// A switch that travels with the model, with an optional choice of levels.
#[derive(Clone)]
pub struct PickerSetting {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    on: Option<bool>,
    default_on: bool,
    levels: Vec<SharedString>,
    levels_label: SharedString,
    level: Option<usize>,
    default_level: usize,
}

impl PickerSetting {
    /// Create a setting that starts switched off.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            on: None,
            default_on: false,
            levels: Vec::new(),
            levels_label: "Level".into(),
            level: None,
            default_level: 0,
        }
    }

    /// An icon in front of the label. It also shows on the trigger while the
    /// setting is on.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Control the switch. Pair it with `on_setting_change`.
    pub fn on(mut self, on: bool) -> Self {
        self.on = Some(on);
        self
    }

    /// Set the switch at first, when the picker keeps it itself.
    pub fn default_on(mut self, on: bool) -> Self {
        self.default_on = on;
        self
    }

    /// Offer these levels while the switch is on.
    pub fn levels(mut self, levels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.levels = levels.into_iter().map(Into::into).collect();
        self
    }

    /// Set the label in front of the levels.
    pub fn levels_label(mut self, label: impl Into<SharedString>) -> Self {
        self.levels_label = label.into();
        self
    }

    /// Control the level, by position. Pair it with `on_setting_change`.
    pub fn level(mut self, level: usize) -> Self {
        self.level = Some(level);
        self
    }

    /// Set the level at first, when the picker keeps it itself.
    pub fn default_level(mut self, level: usize) -> Self {
        self.default_level = level;
        self
    }
}

/// What changed about a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingChange {
    /// The switch was set.
    Switched(bool),
    /// A level was picked, by position.
    Level(usize),
}

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type SettingHandler = Rc<dyn Fn(&SharedString, SettingChange, &mut Window, &mut App)>;
type SetHandler = Rc<dyn Fn(usize, SettingChange, &mut Window, &mut App)>;

/// A trigger and menu for choosing a model and its settings.
#[derive(IntoElement)]
pub struct ModelPicker {
    id: ElementId,
    style: StyleRefinement,
    models: Vec<ModelOption>,
    columns: Vec<SharedString>,
    settings: Vec<PickerSetting>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    above: bool,
    align_end: bool,
    default_open: bool,
    look: Look,
    search: Option<SharedString>,
    recommended: Option<(SharedString, SharedString)>,
    usage: Option<(u64, u64)>,
    requires: Vec<(Capability, SharedString)>,
    on_change: Option<ChangeHandler>,
    on_setting_change: Option<SettingHandler>,
}

impl ModelPicker {
    /// Create a picker with no models.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            models: Vec::new(),
            columns: Vec::new(),
            settings: Vec::new(),
            value: None,
            default_value: None,
            above: false,
            align_end: false,
            default_open: false,
            look: Look::default(),
            search: None,
            recommended: None,
            usage: None,
            requires: Vec::new(),
            on_change: None,
            on_setting_change: None,
        }
    }

    /// Pin a model above the list, tinted, with a short reason it suits
    /// the task, such as "Reads the attached receipts".
    pub fn recommended(
        mut self,
        id: impl Into<SharedString>,
        reason: impl Into<SharedString>,
    ) -> Self {
        self.recommended = Some((id.into(), reason.into()));
        self
    }

    /// The tokens this conversation has used so far, in and out. The footer
    /// then prices the conversation on the chosen model and, while another
    /// is in focus, what it would have cost on that one.
    pub fn usage(mut self, input: u64, output: u64) -> Self {
        self.usage = Some((input, output));
        self
    }

    /// Say the conversation needs a capability, and why, such as "3 photos
    /// in this chat". Models without it show the badge struck through, and
    /// the footer warns while one is in focus.
    pub fn requires(mut self, capability: Capability, reason: impl Into<SharedString>) -> Self {
        self.requires.push((capability, reason.into()));
        self
    }

    /// Show a header row above the models with this text, such as "Model".
    ///
    /// Without it there is a header only when there are meter columns, and
    /// it reads "Model".
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.look.header = Some(header.into());
        self
    }

    /// Show or hide the small square in front of a model's name, on the
    /// trigger and on each row. Shown by default.
    pub fn tile(mut self, tile: bool) -> Self {
        self.look.tile = tile;
        self
    }

    /// Show or hide the chevron at the end of the trigger. Shown by default.
    pub fn caret(mut self, caret: bool) -> Self {
        self.look.caret = caret;
        self
    }

    /// Put the chosen model's check at the end of its row, in a slot every
    /// row keeps, instead of beside its name. Off by default.
    pub fn trailing_check(mut self, trailing: bool) -> Self {
        self.look.trailing_check = trailing;
        self
    }

    /// Fill the chosen model's row. Off by default, where only the row
    /// under the pointer or the keyboard is filled.
    pub fn chosen_fill(mut self, fill: bool) -> Self {
        self.look.chosen_fill = fill;
        self
    }

    /// Set the padding inside each model row. The default is 8 px at the sides.
    pub fn row_padding(mut self, padding: Edges<Pixels>) -> Self {
        self.look.row_padding = Some(padding);
        self
    }

    /// Set the space between model rows. The default is none.
    pub fn row_gap(mut self, gap: Pixels) -> Self {
        self.look.row_gap = Some(gap);
        self
    }

    /// Show or hide the footer with the chosen model's note and the key
    /// hints. Shown by default.
    pub fn footer(mut self, footer: bool) -> Self {
        self.look.footer = footer;
        self
    }

    /// Put a search field over the models, with this placeholder, such as
    /// "Search models". It takes the keyboard when the menu opens: typing
    /// narrows the list, Up and Down move through what is left and Enter
    /// picks. Off by default.
    pub fn searchable(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search = Some(placeholder.into());
        self
    }

    /// Draw the ratings as five steps (the default) or as one bar.
    pub fn meter_style(mut self, style: MeterStyle) -> Self {
        self.look.meter_style = style;
        self
    }

    /// Add a column after the meters that draws each model's context window
    /// as a bar, against the largest on offer, with its size in short words,
    /// under this heading, such as "Context".
    pub fn context_column(mut self, heading: impl Into<SharedString>) -> Self {
        self.look.context_column = Some(heading.into());
        self
    }

    /// Add a model after the ones already added.
    pub fn model(mut self, model: ModelOption) -> Self {
        self.models.push(model);
        self
    }

    /// Name what the meters measure, such as speed and price. Each model's
    /// ratings follow this order.
    pub fn columns(mut self, columns: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.columns = columns.into_iter().map(Into::into).collect();
        self
    }

    /// Add a setting under the models.
    pub fn setting(mut self, setting: PickerSetting) -> Self {
        self.settings.push(setting);
        self
    }

    /// Control the chosen model, by id. Pair it with `on_change`.
    pub fn value(mut self, id: impl Into<SharedString>) -> Self {
        self.value = Some(id.into());
        self
    }

    /// Set the chosen model at first, when the picker keeps it itself. The
    /// first model is chosen otherwise.
    pub fn default_value(mut self, id: impl Into<SharedString>) -> Self {
        self.default_value = Some(id.into());
        self
    }

    /// Open the menu above the trigger, for a composer at the bottom.
    pub fn above(mut self, above: bool) -> Self {
        self.above = above;
        self
    }

    /// Start with the menu open, such as on a page that shows the picker
    /// off. Closed by default.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Line the menu up with the end of the trigger, for a trigger on the far
    /// side of its toolbar.
    pub fn align_end(mut self, align_end: bool) -> Self {
        self.align_end = align_end;
        self
    }

    /// Run with the id of a newly chosen model.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Run with the id of a setting and what changed about it.
    pub fn on_setting_change(
        mut self,
        handler: impl Fn(&SharedString, SettingChange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_setting_change = Some(Rc::new(handler));
        self
    }
}

/// Styles the menu surface.
impl Styled for ModelPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The corner of the menu that meets the trigger.
fn menu_anchor(above: bool, align_end: bool) -> Anchor {
    match (above, align_end) {
        (false, false) => Anchor::TopLeft,
        (false, true) => Anchor::TopRight,
        (true, false) => Anchor::BottomLeft,
        (true, true) => Anchor::BottomRight,
    }
}

/// The row an arrow key moves to. Past either end it wraps to the other.
fn step_active(active: Option<usize>, rows: usize, key: &str) -> Option<usize> {
    let last = rows.checked_sub(1)?;
    match (key, active) {
        ("down", None) | ("home", _) => Some(0),
        ("up", None) | ("end", _) => Some(last),
        ("down", Some(ix)) => Some(if ix >= last { 0 } else { ix + 1 }),
        ("up", Some(ix)) => Some(if ix == 0 { last } else { (ix - 1).min(last) }),
        _ => None,
    }
}

/// How many steps of a meter are lit.
fn lit_steps(rating: u8) -> usize {
    (rating as usize).min(STEPS)
}

/// The letter that stands for a model without an icon.
fn initial(name: &str) -> String {
    name.chars()
        .find(|ch| ch.is_alphanumeric())
        .map(|ch| ch.to_uppercase().collect())
        .unwrap_or_default()
}

/// Which of the five chart hues a provider's monogram takes, the same for
/// a name every time.
fn tint_slot(name: &str) -> usize {
    name.bytes().fold(0u32, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(byte as u32)
    }) as usize
        % 5
}

/// A provider's first letter on its hue: a 20px disc on the trigger, a
/// 16px rounded square over its group.
fn monogram(provider: &str, small: bool, cx: &App) -> isonomic_ui::Div {
    let theme = cx.theme();
    let tint = [
        theme.chart_1,
        theme.chart_2,
        theme.chart_3,
        theme.chart_4,
        theme.chart_5,
    ][tint_slot(provider)];
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .font_semibold()
        .map(|this| {
            if small {
                this.size(px(16.)).rounded(px(5.)).text_size(px(9.))
            } else {
                this.size(px(20.)).rounded_full().text_size(px(10.))
            }
        })
        .line_height(px(12.))
        .bg(tint.opacity(0.22))
        .text_color(tint)
        .child(initial(provider))
}

/// The line across a capability badge the model lacks.
fn strike(color: isonomic_ui::Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let c = bounds.center();
            let half = px(4.25);
            let mut path = PathBuilder::stroke(px(1.));
            path.move_to(point(c.x - half, c.y + half));
            path.line_to(point(c.x + half, c.y - half));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .size_full()
}

/// The small square in front of a model's name.
fn tile(model: &ModelOption, cx: &App) -> isonomic_ui::Div {
    let theme = cx.theme();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(18.))
        .rounded(px(5.))
        .border_1()
        .border_color(theme.border)
        .text_caption()
        .text_color(theme.muted_foreground)
        .map(|this| match model.icon.clone() {
            Some(icon) => this.child(Icon::new(icon).xsmall()),
            None => this.child(initial(&model.name)),
        })
}

struct PickerState {
    value: Option<SharedString>,
    /// The row the pointer or the arrows are on.
    active: Option<usize>,
    /// Each setting's switch and level, in order.
    settings: Vec<(bool, usize)>,
    focus: FocusHandle,
    search: Entity<InputState>,
    /// What Enter in the search does, set by the open menu on each draw:
    /// the field takes Enter itself, so the menu cannot hear the key.
    enter: Rc<RefCell<Option<Rc<dyn Fn(&mut Window, &mut App)>>>>,
    _search_events: Subscription,
}

/// How the picker is drawn, apart from what it holds.
#[derive(Clone)]
struct Look {
    header: Option<SharedString>,
    tile: bool,
    caret: bool,
    trailing_check: bool,
    chosen_fill: bool,
    row_padding: Option<Edges<Pixels>>,
    row_gap: Option<Pixels>,
    footer: bool,
    meter_style: MeterStyle,
    context_column: Option<SharedString>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            header: None,
            tile: true,
            caret: true,
            trailing_check: false,
            chosen_fill: false,
            row_padding: None,
            row_gap: None,
            footer: true,
            meter_style: MeterStyle::Steps,
            context_column: None,
        }
    }
}

/// The id of the picker's list of models: the picker's own id with "models".
pub fn list_id(picker: impl Into<ElementId>) -> ElementId {
    ElementId::NamedChild(picker.into().into(), "models".into())
}

/// The id of one model's row: the picker's own id with "model-" and the
/// model's id, so a test can find a row whatever its place in the list.
pub fn row_id(picker: impl Into<ElementId>, model: &str) -> ElementId {
    ElementId::NamedChild(picker.into().into(), format!("model-{model}").into())
}

/// Everything the open menu draws from.
struct Menu {
    id: ElementId,
    look: Look,
    models: Vec<ModelOption>,
    columns: Vec<SharedString>,
    settings: Vec<PickerSetting>,
    switched: Vec<(bool, usize)>,
    chosen: Option<usize>,
    active: Option<usize>,
    state: Entity<PickerState>,
    focus: FocusHandle,
    /// The search field, when the picker has one, and its placeholder.
    search: Option<Entity<InputState>>,
    /// Whether the meters come from each model's numbers.
    compare: bool,
    /// The pinned model, by position, and why it suits the task.
    recommended: Option<(usize, SharedString)>,
    usage: Option<(u64, u64)>,
    requires: Vec<(Capability, SharedString)>,
    pick: ChangeHandler,
    set: SetHandler,
}

impl Menu {
    fn query(&self, cx: &App) -> String {
        self.search
            .as_ref()
            .map(|search| search.read(cx).value().to_string())
            .unwrap_or_default()
    }

    /// The models the search leaves, by position, grouped as drawn.
    fn groups(&self, cx: &App) -> Vec<usize> {
        list::visible_models(&self.models, &self.query(cx))
    }

    /// The order the arrows move through: the pinned model first, then the
    /// groups without its second copy.
    fn visible(&self, cx: &App) -> Vec<usize> {
        let groups = self.groups(cx);
        match self.recommended.as_ref().map(|(ix, _)| *ix) {
            Some(rec) if groups.contains(&rec) => std::iter::once(rec)
                .chain(groups.into_iter().filter(|ix| *ix != rec))
                .collect(),
            _ => groups,
        }
    }

    fn search_focused(&self, window: &Window, cx: &App) -> bool {
        self.search
            .as_ref()
            .is_some_and(|search| search.focus_handle(cx).is_focused(window))
    }

    fn key_down(
        self: &Rc<Self>,
        popover: &mut PopoverState,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<PopoverState>,
    ) {
        // Keys pressed on a switch or a level belong to that control; in the
        // search only Up and Down move the list, the rest is typing.
        let in_search = self.search_focused(window, cx);
        if !(self.focus.is_focused(window) || in_search) || event.keystroke.modifiers.modified() {
            return;
        }
        let visible = self.visible(cx);
        let at = self
            .active
            .or(self.chosen)
            .filter(|ix| visible.contains(ix));
        match event.keystroke.key.as_str() {
            "enter" | "space" if !in_search => {
                if let Some(model) = at.and_then(|ix| self.models.get(ix)) {
                    (self.pick)(&model.id, window, cx);
                }
                popover.dismiss(window, cx);
            }
            // Home and End move the list only while the search is empty.
            "home" | "end" if in_search && !self.query(cx).is_empty() => return,
            key => match list::step_visible(at, &visible, key) {
                Some(next) => self.state.update(cx, |state, cx| {
                    state.active = Some(next);
                    cx.notify();
                }),
                None => return,
            },
        }
        cx.stop_propagation();
    }

    fn meter(&self, id: ElementId, column: &str, rating: u8, lit: f32, cx: &App) -> AnyElement {
        let theme = cx.theme();
        // Lit steps fade from ink to the accent as the row takes focus.
        let on = look::mix(theme.foreground.opacity(0.55), theme.info, lit);
        let off = theme.foreground.opacity(0.08);
        match self.look.meter_style {
            MeterStyle::Steps => h_flex()
                .flex_none()
                .w(px(COLUMN))
                .gap(px(2.))
                .children((0..STEPS).map(|step| {
                    div()
                        .flex_1()
                        .h(px(6.))
                        .rounded(px(2.))
                        .bg(if step < lit_steps(rating) { on } else { off })
                }))
                .into_any_element(),
            MeterStyle::Bar => h_flex()
                .flex_none()
                .w(px(COLUMN))
                .child(
                    Progress::new(id)
                        .small()
                        .w_full()
                        .value(lit_steps(rating) as f32 * 100. / STEPS as f32)
                        .color(on)
                        .accessibility_label(format!("{column}, {} of {STEPS}", lit_steps(rating))),
                )
                .into_any_element(),
        }
    }

    /// The column headings over the meters, or the meters of one row.
    fn columns_header(&self, cx: &App) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let count = self.groups(cx).len();
        h_flex()
            .flex_none()
            .items_end()
            .gap_3()
            .px_2()
            .pt_2()
            .pb_1()
            .text_size(px(10.))
            .line_height(px(14.))
            .text_color(quiet)
            .child(div().flex_1().min_w_0().truncate().child(
                self.look.header.clone().unwrap_or_else(|| {
                    if count == 1 {
                        "1 model".into()
                    } else {
                        format!("{count} models").into()
                    }
                }),
            ))
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(COLUMN_GAP))
                    .children(self.columns.iter().map(|column| {
                        div()
                            .flex_none()
                            .w(px(COLUMN))
                            .whitespace_nowrap()
                            .child(column.clone())
                    }))
                    .children(self.look.context_column.clone().map(|heading| {
                        div()
                            .flex_none()
                            .w(px(CONTEXT_COLUMN))
                            .truncate()
                            .text_right()
                            .child(heading)
                    })),
            )
    }

    /// One model's row in the list.
    #[allow(clippy::too_many_arguments)]
    fn row(
        self: &Rc<Self>,
        ix: usize,
        row_id: ElementId,
        is_lit: bool,
        reason: Option<SharedString>,
        largest: u64,
        window: &mut Window,
        cx: &mut Context<PopoverState>,
    ) -> AnyElement {
        let model = &self.models[ix];
        let wash = look::hover_fade(row_id.clone(), is_lit, window, cx);
        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let accent = theme.info;
        let warning = theme.warning;
        let is_chosen = self.chosen == Some(ix);
        let picked_up = reason.is_some();
        let gaps: Vec<Capability> = compare::missing(model, &self.requires)
            .iter()
            .map(|gap| gap.0)
            .collect();
        let words = if self.compare {
            compare::compare_words(model, reason.as_deref(), &gaps)
        } else {
            list::row_words(model, &self.columns)
        };
        let rest = if picked_up {
            accent.opacity(0.07)
        } else if self.look.chosen_fill && is_chosen {
            ink.opacity(0.06)
        } else {
            ink.opacity(0.)
        };
        let lit = if picked_up {
            accent.opacity(0.1)
        } else {
            ink.opacity(0.06)
        };
        let badges: Vec<Capability> = Capability::ALL
            .into_iter()
            .filter(|c| model.capabilities.contains(c) || gaps.contains(c))
            .collect();
        let row_tile = self.look.tile && model.provider.is_none();

        h_flex()
            .id(row_id.clone())
            .test_support()
            .role(Role::ListBoxOption)
            .aria_label(words)
            .aria_selected(is_chosen)
            .gap_3()
            .px_2()
            .py(px(if picked_up { 8. } else { 6. }))
            .when_some(self.look.row_padding, |this, edges| {
                this.pt(edges.top)
                    .pr(edges.right)
                    .pb(edges.bottom)
                    .pl(edges.left)
            })
            .rounded(px(12.))
            .pressable(true)
            .bg(look::mix(rest, lit, wash))
            .on_hover({
                let state = self.state.clone();
                move |hovered, _, cx| {
                    if !*hovered {
                        return;
                    }
                    state.update(cx, |state, cx| {
                        if state.active != Some(ix) {
                            state.active = Some(ix);
                            cx.notify();
                        }
                    })
                }
            })
            .on_click(cx.listener({
                let menu = self.clone();
                move |popover, _, window, cx| {
                    if let Some(model) = menu.models.get(ix) {
                        (menu.pick)(&model.id, window, cx);
                    }
                    popover.dismiss(window, cx);
                }
            }))
            .when(row_tile, |this| this.child(tile(model, cx)))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        h_flex()
                            .min_w_0()
                            .gap_1p5()
                            .child(
                                div()
                                    .truncate()
                                    .text_body()
                                    .text_color(if is_lit || is_chosen {
                                        ink
                                    } else {
                                        ink.opacity(0.85)
                                    })
                                    .when(is_chosen, |this| this.font_medium())
                                    .child(model.name.clone()),
                            )
                            .when(is_chosen && !self.look.trailing_check, |this| {
                                this.child(
                                    Icon::new(IconName::Check)
                                        .size(px(12.))
                                        .flex_none()
                                        .text_color(accent),
                                )
                            })
                            .when(!badges.is_empty(), |this| {
                                this.child(h_flex().flex_none().ml_0p5().gap_0p5().children(
                                    badges.iter().map(|capability| {
                                        let lacks = gaps.contains(capability);
                                        div()
                                            .relative()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .size(px(18.))
                                            .rounded(px(5.))
                                            .bg(if lacks {
                                                warning.opacity(0.15)
                                            } else {
                                                ink.opacity(0.06)
                                            })
                                            .text_color(if lacks { warning } else { quiet })
                                            .child(Icon::new(capability.icon()).size(px(10.)))
                                            .when(lacks, |this| this.child(strike(warning)))
                                    }),
                                ))
                            }),
                    )
                    .when_some(reason.clone(), |this, reason| {
                        let line = match &model.provider {
                            Some(provider) => format!("{provider} \u{b7} {reason}"),
                            None => reason.to_string(),
                        };
                        this.child(
                            div()
                                .mt_0p5()
                                .truncate()
                                .text_size(px(11.))
                                .line_height(px(16.))
                                .text_color(quiet)
                                .child(line),
                        )
                    })
                    .when(reason.is_none(), |this| {
                        this.children(model.tagline.clone().map(|tagline| {
                            div()
                                .truncate()
                                .text_caption()
                                .text_color(quiet)
                                .child(tagline)
                        }))
                    }),
            )
            .when(!self.columns.is_empty(), |this| {
                if model.ratings.is_empty() {
                    this.child(
                        div()
                            .flex_none()
                            .w(px(self.columns_width()))
                            .text_center()
                            .text_caption()
                            .text_color(quiet)
                            .child("Not fixed"),
                    )
                } else {
                    this.child(h_flex().flex_none().gap(px(COLUMN_GAP)).children(
                        self.columns.iter().enumerate().map(|(column, name)| {
                            self.meter(
                                ElementId::NamedChild(
                                    row_id.clone().into(),
                                    format!("meter-{column}").into(),
                                ),
                                name,
                                model.ratings.get(column).copied().unwrap_or(0),
                                wash,
                                cx,
                            )
                        }),
                    ))
                }
            })
            .when(self.look.context_column.is_some(), |this| {
                this.child(
                    h_flex()
                        .flex_none()
                        .w(px(CONTEXT_COLUMN))
                        .gap_1p5()
                        .justify_end()
                        .when_some(model.context, |this, tokens| {
                            this.child(
                                Progress::new(ElementId::NamedChild(
                                    row_id.clone().into(),
                                    "context".into(),
                                ))
                                .small()
                                .w(px(26.))
                                .value(list::context_fraction(tokens, largest) * 100.)
                                .color(look::mix(ink.opacity(0.55), accent, wash))
                                .accessibility_label(format!(
                                    "Context, {} tokens",
                                    context_words(tokens)
                                )),
                            )
                            .child(
                                div()
                                    .w(px(30.))
                                    .text_right()
                                    .text_caption()
                                    .text_color(quiet)
                                    .child(context_words(tokens)),
                            )
                        }),
                )
            })
            .when(self.look.trailing_check, |this| {
                // Every row keeps the slot, so names line up whether or not
                // the row is the chosen one.
                this.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size_4()
                        .when(is_chosen, |this| {
                            this.child(Icon::new(IconName::Check).xsmall().text_color(accent))
                        }),
                )
            })
            .into_any_element()
    }

    fn columns_width(&self) -> f32 {
        let n = self.columns.len() as f32;
        COLUMN * n + COLUMN_GAP * (n - 1.).max(0.)
    }

    /// The footer that prices this conversation on the chosen model and on
    /// the one in focus.
    fn cost_footer(
        &self,
        usage: (u64, u64),
        lit_row: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let chosen = self.chosen.and_then(|ix| self.models.get(ix));
        let focused = lit_row.and_then(|ix| self.models.get(ix));
        let cost = |model: Option<&ModelOption>| {
            model
                .and_then(|model| model.price)
                .map_or(0., |price| compare::usage_cost(usage, price))
        };
        let current = cost(chosen);
        let next = if focused.is_some() {
            cost(focused)
        } else {
            current
        };
        let delta = if current > 0. {
            (next - current) / current
        } else {
            0.
        };
        let same = focused.is_none() || lit_row == self.chosen;
        let shown = look::hover_fade(
            ElementId::NamedChild(self.id.clone().into(), "cost-delta".into()),
            !same,
            window,
            cx,
        );
        let theme = cx.theme();
        let quiet = theme.muted_foreground;
        let ink = theme.foreground;
        let (lean_ink, lean_fill) = match compare::delta_lean(delta) {
            std::cmp::Ordering::Less => (theme.success, theme.success.opacity(0.15)),
            std::cmp::Ordering::Greater => (theme.warning, theme.warning.opacity(0.15)),
            std::cmp::Ordering::Equal => (ink, ink.opacity(0.07)),
        };
        let gap =
            focused.and_then(|model| compare::missing(model, &self.requires).first().copied());
        let line: AnyElement = match (focused, gap) {
            (Some(_), Some((capability, why))) => h_flex()
                .gap_1()
                .text_color(theme.warning)
                .child(Icon::new(CatalogIcon::WarningFilled).size(px(14.)))
                .child(format!("No {}: {why}", capability.label().to_lowercase()))
                .into_any_element(),
            (Some(model), None) => div().child(compare::summary(model)).into_any_element(),
            (None, _) => div().child("Pick a model to compare.").into_any_element(),
        };
        let spoken = if !same {
            format!(
                "This chat would cost {} instead of {}.",
                cost_words(next),
                cost_words(current)
            )
        } else {
            format!("This chat costs {}.", cost_words(current))
        };

        v_flex()
            .px(px(10.))
            .pt(px(10.))
            .pb(px(6.))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_caption()
                            .text_color(quiet)
                            .child(format!(
                                "This chat \u{b7} {} in \u{b7} {} out",
                                short_count(usage.0),
                                short_count(usage.1)
                            )),
                    )
                    .child(
                        h_flex()
                            .id(ElementId::NamedChild(self.id.clone().into(), "cost".into()))
                            .role(Role::Status)
                            .aria_label(spoken)
                            .flex_none()
                            .gap_1p5()
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .font_medium()
                            .child(
                                div()
                                    .text_color(look::mix(ink, quiet, shown))
                                    .child(cost_words(current)),
                            )
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .opacity(shown)
                                    .child(
                                        Icon::new(CatalogIcon::ArrowRight)
                                            .size(px(12.))
                                            .text_color(quiet),
                                    )
                                    .child(div().text_color(lean_ink).child(RollingNumber::new(
                                        ElementId::NamedChild(
                                            self.id.clone().into(),
                                            "next-cost".into(),
                                        ),
                                        cost_words(next),
                                    )))
                                    .child(
                                        div()
                                            .px_1p5()
                                            .rounded_full()
                                            .bg(lean_fill)
                                            .text_badge()
                                            .text_color(if lean_ink == ink {
                                                quiet
                                            } else {
                                                lean_ink
                                            })
                                            .child(compare::delta_words(delta)),
                                    ),
                            ),
                    ),
            )
            .child(div().mt_1().text_caption().text_color(quiet).child(line))
            .into_any_element()
    }

    fn render(self: &Rc<Self>, window: &mut Window, cx: &mut Context<PopoverState>) -> AnyElement {
        let order = self.visible(cx);
        let groups = self.groups(cx);
        let lit_row = self.active.or(self.chosen);
        let largest = self
            .models
            .iter()
            .filter_map(|model| model.context)
            .max()
            .unwrap_or(0);
        let rec = self
            .recommended
            .clone()
            .filter(|(ix, _)| groups.contains(ix));

        // Enter in the search picks the model the arrows are on, or the first
        // one left, and closes the menu.
        if self.search.is_some() {
            let menu = self.clone();
            let popover = cx.entity();
            let target = lit_row
                .filter(|ix| order.contains(ix))
                .or(order.first().copied());
            let enter: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |window, cx| {
                if let Some(model) = target.and_then(|ix| menu.models.get(ix)) {
                    (menu.pick)(&model.id, window, cx);
                }
                popover.update(cx, |popover, cx| popover.dismiss(window, cx));
            });
            *self.state.read(cx).enter.borrow_mut() = Some(enter);
        }

        let mut rows = Vec::new();
        if let Some((ix, reason)) = rec.clone() {
            let accent = cx.theme().info;
            rows.push(
                h_flex()
                    .gap_1p5()
                    .px_2()
                    .pt_1()
                    .pb_1()
                    .text_badge()
                    .text_color(accent)
                    .child(Icon::new(CatalogIcon::Sparkles).size(px(12.)))
                    .child("Recommended for this task")
                    .into_any_element(),
            );
            let id = ElementId::NamedChild(
                row_id(self.id.clone(), &self.models[ix].id).into(),
                "recommended".into(),
            );
            rows.push(self.row(
                ix,
                id,
                lit_row == Some(ix),
                Some(reason),
                largest,
                window,
                cx,
            ));
        }
        for (at, &ix) in groups.iter().enumerate() {
            let model = &self.models[ix];
            if list::starts_group(&self.models, &groups, at) {
                let quiet = cx.theme().muted_foreground;
                let provider = model.provider.clone().unwrap_or_default();
                rows.push(
                    h_flex()
                        .gap_1p5()
                        .px_2()
                        .pt_1p5()
                        .pb_1()
                        .when(at > 0 || rec.is_some(), |this| this.mt_1p5())
                        .text_badge()
                        .text_color(quiet)
                        .when(self.look.tile, |this| {
                            this.child(monogram(&provider, true, cx))
                        })
                        .child(provider)
                        .into_any_element(),
                );
            }
            // The pinned copy of the recommended model takes the focus fill.
            let is_lit = lit_row == Some(ix) && rec.as_ref().is_none_or(|(r, _)| *r != ix);
            let id = row_id(self.id.clone(), &model.id);
            rows.push(self.row(ix, id, is_lit, None, largest, window, cx));
        }

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let line = look::ink::hairline(cx);
        let radius = theme.radius;
        let fill = theme.background;
        let chip = theme.muted;
        let well = if theme.mode.is_dark() {
            theme.background
        } else {
            theme.popover
        };

        if order.is_empty() {
            let query = self
                .search
                .as_ref()
                .map(|search| search.read(cx).value().to_string())
                .unwrap_or_default();
            rows.push(
                div()
                    .px_2()
                    .py_6()
                    .text_center()
                    .text_caption()
                    .text_color(quiet)
                    .child(format!("No models match \u{201c}{query}\u{201d}."))
                    .into_any_element(),
            );
        }

        let settings = self.settings.iter().enumerate().map(|(ix, setting)| {
            let (on, level) = self.switched[ix];
            let set = self.set.clone();
            v_flex()
                .child(
                    h_flex()
                        .gap_2p5()
                        .h(px(32.))
                        .px_2()
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(px(18.))
                                .children(
                                    setting
                                        .icon
                                        .clone()
                                        .map(|icon| Icon::new(icon).small().text_color(quiet)),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(setting.label.clone()),
                        )
                        .child(
                            Switch::new(("switch", ix))
                                .small()
                                .checked(on)
                                .accessibility_label(setting.label.clone())
                                .on_change(move |on, window, cx| {
                                    set(ix, SettingChange::Switched(*on), window, cx)
                                }),
                        ),
                )
                .when(on && !setting.levels.is_empty(), |this| {
                    this.child(
                        h_flex()
                            .gap_2p5()
                            .h(px(32.))
                            .pl(px(36.))
                            .pr_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(quiet)
                                    .child(setting.levels_label.clone()),
                            )
                            .child(
                                h_flex()
                                    .flex_none()
                                    .gap_0p5()
                                    .p_0p5()
                                    .rounded(radius)
                                    .bg(chip)
                                    .children(setting.levels.iter().enumerate().map(
                                        |(n, name)| {
                                            let set = self.set.clone();
                                            div()
                                                .id(SharedString::from(format!("level-{ix}-{n}")))
                                                .flex()
                                                .items_center()
                                                .h(px(24.))
                                                .px_2()
                                                .rounded(radius)
                                                .pressable(true)
                                                .text_caption()
                                                .map(|this| {
                                                    if n == level {
                                                        this.bg(fill).font_medium()
                                                    } else {
                                                        this.text_color(quiet)
                                                    }
                                                })
                                                .on_click(move |_, window, cx| {
                                                    set(ix, SettingChange::Level(n), window, cx)
                                                })
                                                .child(name.clone())
                                        },
                                    )),
                            ),
                    )
                })
        });
        let settings: Vec<_> = settings.collect();

        let note = lit_row.and_then(|ix| self.models.get(ix)?.note.clone());
        let hint = |keys: &'static str| {
            let (cap, spoken) = match keys {
                "up" => ("\u{2191}", "Up"),
                "down" => ("\u{2193}", "Down"),
                _ => ("\u{21b5}", "Enter"),
            };
            Some(Kbd::text(cap, spoken))
        };
        let has_header = !self.columns.is_empty()
            || self.look.header.is_some()
            || self.look.context_column.is_some();
        let cost = self
            .usage
            .map(|usage| self.cost_footer(usage, lit_row, window, cx));
        let theme = cx.theme();

        v_flex()
            .track_focus(&self.focus)
            .on_key_down(cx.listener({
                let menu = self.clone();
                move |popover, event, window, cx| menu.key_down(popover, event, window, cx)
            }))
            .w_full()
            .text_body()
            .text_color(ink)
            .children(self.search.as_ref().map(|search| {
                h_flex()
                    .gap_2()
                    .px(px(10.))
                    .pt_1()
                    .pb_2()
                    .child(
                        Icon::new(IconName::Search)
                            .size(px(14.))
                            .flex_none()
                            .text_color(quiet),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(search).small().appearance(false).cleanable(true)),
                    )
                    .when(self.look.footer, |this| {
                        this.child(
                            h_flex()
                                .flex_none()
                                .gap_1()
                                .children(hint("up"))
                                .children(hint("down"))
                                .children(hint("enter")),
                        )
                    })
            }))
            .child(
                v_flex()
                    .relative()
                    .rounded(px(16.))
                    .bg(well)
                    .overflow_hidden()
                    .when(has_header, |this| this.child(self.columns_header(cx)))
                    .child(
                        v_flex()
                            .id(list_id(self.id.clone()))
                            .test_support()
                            .role(Role::ListBox)
                            .aria_label("Models")
                            .max_h(px(LIST_HEIGHT))
                            .overflow_y_scroll()
                            .px_1()
                            .pt_1()
                            .pb_4()
                            .when_some(self.look.row_gap, |this, gap| this.gap(gap))
                            .children(rows),
                    )
                    // The list fades into its own fill at the bottom edge.
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(24.))
                            .bg(linear_gradient(
                                180.,
                                linear_color_stop(well.opacity(0.), 0.),
                                linear_color_stop(well, 1.),
                            )),
                    ),
            )
            .when(!settings.is_empty(), |this| {
                this.child(
                    v_flex()
                        .mt_1p5()
                        .p_1()
                        .border_t_1()
                        .border_color(line)
                        .children(settings),
                )
            })
            .children(cost)
            .when(self.usage.is_none() && self.look.footer, |this| {
                this.child(
                    h_flex()
                        .gap_1()
                        .min_h(px(30.))
                        .px(px(10.))
                        .pt_1p5()
                        .text_caption()
                        .text_color(theme.muted_foreground)
                        .child(div().flex_1().min_w_0().truncate().children(note))
                        .when(self.search.is_none(), |this| {
                            this.children(hint("up"))
                                .children(hint("down"))
                                .children(hint("enter"))
                        }),
                )
            })
            .into_any_element()
    }
}

impl RenderOnce for ModelPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;

        let placeholder = self.search.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let search = cx
                .new(|cx| InputState::new(window, cx).placeholder(placeholder.unwrap_or_default()));
            let enter: Rc<RefCell<Option<Rc<dyn Fn(&mut Window, &mut App)>>>> = Rc::default();
            let search_events = cx.subscribe_in(&search, window, {
                let enter = enter.clone();
                move |state: &mut PickerState, _, event, window, cx| match event {
                    InputEvent::Change => {
                        // A new search starts at the top of what is left.
                        state.active = None;
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        let enter = enter.borrow().clone();
                        if let Some(enter) = enter {
                            enter(window, cx);
                        }
                    }
                    _ => {}
                }
            });
            PickerState {
                value: self
                    .default_value
                    .clone()
                    .or_else(|| self.models.first().map(|model| model.id.clone())),
                active: None,
                settings: Vec::new(),
                focus: cx.focus_handle(),
                search,
                enter,
                _search_events: search_events,
            }
        });
        let (kept_value, active, kept_settings, focus, search) = state.update(cx, |state, _| {
            // Settings added since the last draw start from their defaults.
            for setting in self.settings.iter().skip(state.settings.len()) {
                state
                    .settings
                    .push((setting.default_on, setting.default_level));
            }
            (
                state.value.clone(),
                state.active,
                state.settings.clone(),
                state.focus.clone(),
                state.search.clone(),
            )
        });
        let search = self.search.is_some().then_some(search);
        let value = self.value.clone().or(kept_value);
        let chosen = self
            .models
            .iter()
            .position(|model| Some(&model.id) == value.as_ref());
        let switched: Vec<(bool, usize)> = self
            .settings
            .iter()
            .zip(kept_settings)
            .map(|(setting, (on, level))| {
                (
                    setting.on.unwrap_or(on),
                    setting
                        .level
                        .unwrap_or(level)
                        .min(setting.levels.len().saturating_sub(1)),
                )
            })
            .collect();

        let pick: ChangeHandler = {
            let state = state.clone();
            let on_change = self.on_change.clone();
            Rc::new(move |id, window, cx| {
                if value.as_ref() == Some(id) {
                    return;
                }
                state.update(cx, |state, cx| {
                    state.value = Some(id.clone());
                    cx.notify();
                });
                if let Some(handler) = &on_change {
                    handler(id, window, cx);
                }
            })
        };
        let set: SetHandler = {
            let state = state.clone();
            let on_setting_change = self.on_setting_change.clone();
            let ids: Vec<SharedString> = self
                .settings
                .iter()
                .map(|setting| setting.id.clone())
                .collect();
            Rc::new(move |ix, change, window, cx| {
                state.update(cx, |state, cx| {
                    if let Some(kept) = state.settings.get_mut(ix) {
                        match change {
                            SettingChange::Switched(on) => kept.0 = on,
                            SettingChange::Level(level) => kept.1 = level,
                        }
                    }
                    cx.notify();
                });
                if let (Some(handler), Some(id)) = (&on_setting_change, ids.get(ix)) {
                    handler(id, change, window, cx);
                }
            })
        };

        // The trigger is a pill: a tinted wash that deepens under the pointer
        // and while the menu is open.
        let ink = cx.theme().foreground;
        let pill = ButtonCustomVariant::new(cx)
            .color(ink.opacity(0.06))
            .hover(ink.opacity(0.1))
            .active(ink.opacity(0.12))
            .foreground(ink)
            .solid(true);
        let trigger = Button::new((self.id.clone(), "trigger"))
            .custom(pill)
            .rounded(px(16.))
            .h(px(32.))
            .pl(px(6.))
            .pr(px(10.))
            .max_w(px(224.))
            .map(|this| match chosen.and_then(|ix| self.models.get(ix)) {
                Some(model) => this
                    .accessibility_label(format!("Model: {}. Change model", model.name))
                    .child(
                        h_flex()
                            .min_w_0()
                            .gap_1p5()
                            .text_body()
                            .font_medium()
                            .when(self.look.tile, |this| {
                                this.child(match (&model.provider, &model.icon) {
                                    (Some(provider), None) => monogram(provider, false, cx),
                                    _ => tile(model, cx),
                                })
                            })
                            .child(div().min_w_0().truncate().child(model.name.clone()))
                            .children(self.settings.iter().zip(&switched).filter_map(
                                |(setting, (on, _))| {
                                    let icon = setting.icon.clone().filter(|_| *on)?;
                                    Some(Icon::new(icon).xsmall().text_color(quiet))
                                },
                            ))
                            .when(self.look.caret, |this| {
                                this.child(
                                    Icon::new(IconName::ChevronDown)
                                        .size(px(12.))
                                        .flex_none()
                                        .text_color(quiet),
                                )
                            }),
                    ),
                None => this.pl(px(10.)).label("Choose a model"),
            });

        // Comparing three measures takes the wide menu; the context column
        // widens a narrow one rather than squeezing names.
        let compare = compare::compares(&self.models, self.columns.len());
        let mut models = self.models;
        let mut columns = self.columns;
        if compare {
            let ratings = compare::compare_ratings(&models);
            for (model, ratings) in models.iter_mut().zip(ratings) {
                if model.ratings.is_empty() {
                    model.ratings = ratings;
                }
            }
            columns = compare::COMPARE_COLUMNS.map(SharedString::from).to_vec();
        }
        let width = if compare || columns.len() >= 3 {
            WIDE_MENU
        } else if self.look.context_column.is_some() {
            320. + CONTEXT_COLUMN
        } else {
            320.
        };
        let recommended = self.recommended.and_then(|(id, reason)| {
            let ix = models.iter().position(|model| model.id == id)?;
            Some((ix, reason))
        });
        let theme = cx.theme();
        let frame = look::mix(theme.popover, theme.foreground, 0.05);
        let menu = Rc::new(Menu {
            id: self.id.clone(),
            look: self.look,
            models,
            columns,
            settings: self.settings,
            switched,
            chosen,
            active,
            state: state.clone(),
            focus: focus.clone(),
            search: search.clone(),
            compare,
            recommended,
            usage: self.usage,
            requires: self.requires,
            pick,
            set,
        });

        Popover::new((self.id, "menu"))
            .anchor(menu_anchor(self.above, self.align_end))
            .default_open(self.default_open)
            .trigger(trigger)
            .on_open_change(move |open, window, cx| {
                if !*open {
                    return;
                }
                // Start on the chosen model, with the keyboard on the list or
                // in the search, which starts empty.
                state.update(cx, |state, cx| {
                    state.active = chosen;
                    cx.notify();
                });
                match &search {
                    Some(search) => {
                        search.update(cx, |search, cx| search.set_value("", window, cx));
                        search.focus_handle(cx).focus(window, cx);
                    }
                    None => focus.focus(window, cx),
                }
            })
            .content(move |_, window, cx| menu.render(window, cx))
            .p(px(6.))
            .rounded(px(20.))
            .bg(frame)
            .w(px(width))
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_move_through_the_models_and_wrap_at_the_ends() {
        assert_eq!(step_active(None, 4, "down"), Some(0));
        assert_eq!(step_active(None, 4, "up"), Some(3));
        assert_eq!(step_active(Some(1), 4, "down"), Some(2));
        assert_eq!(step_active(Some(3), 4, "down"), Some(0));
        assert_eq!(step_active(Some(0), 4, "up"), Some(3));
        assert_eq!(step_active(Some(2), 4, "home"), Some(0));
        assert_eq!(step_active(Some(0), 4, "end"), Some(3));
        assert_eq!(step_active(Some(0), 4, "left"), None);
        assert_eq!(step_active(None, 0, "down"), None);
    }

    #[test]
    fn a_meter_lights_at_most_all_of_its_steps() {
        assert_eq!(lit_steps(0), 0);
        assert_eq!(lit_steps(3), 3);
        assert_eq!(lit_steps(9), STEPS);
    }

    #[test]
    fn the_tile_shows_the_first_letter() {
        assert_eq!(initial("tally"), "T");
        assert_eq!(initial(" 4-way router"), "4");
        assert_eq!(initial(""), "");
    }

    #[test]
    fn a_provider_keeps_its_hue() {
        assert_eq!(tint_slot("Harbor Labs"), tint_slot("Harbor Labs"));
        assert!(tint_slot("Quarry Works") < 5);
        assert_eq!(tint_slot(""), 0);
    }

    #[test]
    fn the_menu_meets_the_trigger_at_the_asked_corner() {
        assert!(matches!(menu_anchor(false, false), Anchor::TopLeft));
        assert!(matches!(menu_anchor(false, true), Anchor::TopRight));
        assert!(matches!(menu_anchor(true, false), Anchor::BottomLeft));
        assert!(matches!(menu_anchor(true, true), Anchor::BottomRight));
    }
}
