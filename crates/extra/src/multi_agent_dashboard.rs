// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Multi-agent dashboard: every assistant at work, as tiles in one frame.
//!
//! The frame's header counts assistants by state and adds up what they've
//! spent, over a row of state filters. Each tile shows one assistant's task
//! and the line it is on, with a striped tint that rises behind it as it
//! gets along. Pause, resume, stop and open fade in under the pointer; one
//! waiting on a person shows Review instead. Filtering and every action go
//! to the owner; the dashboard changes nothing itself.
//!
//! As a dock, the dashboard folds to a row of round avatars, each filled to
//! its level and badged with its state, that leaves room for the rest of
//! the screen. Pressing one expands a strip for that assistant below the
//! row; pressing it again folds the strip away. Left and Right move the
//! pick along the row, Escape folds the strip away.

mod dock;
mod grid;
mod parts;

use std::rc::Rc;

use isonomic_ui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, StyleRefinement, Styled, Window,
};

/// What an assistant on the dashboard is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FleetState {
    /// Working.
    Working,
    /// Waiting on a person.
    Waiting,
    /// Paused by someone.
    Paused,
    /// Stopped with a problem.
    Failed,
    /// Finished.
    Done,
}

impl FleetState {
    /// Every state, in the order the dashboard counts them.
    pub const ALL: [FleetState; 5] = [
        Self::Working,
        Self::Waiting,
        Self::Paused,
        Self::Failed,
        Self::Done,
    ];

    /// The state's name.
    pub fn word(self) -> &'static str {
        match self {
            Self::Working => "Working",
            Self::Waiting => "Waiting",
            Self::Paused => "Paused",
            Self::Failed => "Failed",
            Self::Done => "Done",
        }
    }
}

/// Something the owner can ask of an assistant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FleetAction {
    /// Hold it where it is.
    Pause,
    /// Let it carry on.
    Resume,
    /// End its run.
    Stop,
    /// Look at it closely.
    Open,
}

/// One assistant's tile.
#[derive(Debug, Clone, PartialEq)]
pub struct FleetAgent {
    /// Identifies it.
    pub id: SharedString,
    /// Its name.
    pub name: SharedString,
    /// What it's doing, in a sentence.
    pub task: SharedString,
    /// Its state.
    pub state: FleetState,
    /// How far along, from 0 to 1, if known.
    pub progress: Option<f32>,
    /// Steps taken.
    pub steps: u32,
    /// What it has spent, in cents.
    pub spent_cents: u32,
    /// When it last reported, as written, such as "12s ago".
    pub last_seen: SharedString,
    /// The line it is on right now, such as the step it is running.
    pub live: Option<SharedString>,
    /// Its latest steps, oldest first, as when and what.
    pub activity: Vec<(SharedString, SharedString)>,
    /// How long it has been at it, in whole seconds, if known.
    pub elapsed: Option<u64>,
}

impl FleetAgent {
    /// Create a working assistant.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        task: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            task: task.into(),
            state: FleetState::Working,
            progress: None,
            steps: 0,
            spent_cents: 0,
            last_seen: "just now".into(),
            live: None,
            activity: Vec::new(),
            elapsed: None,
        }
    }

    /// Set the line it is on right now. Working tiles show it under the task.
    pub fn live(mut self, line: impl Into<SharedString>) -> Self {
        self.live = Some(line.into());
        self
    }

    /// Add a step to its recent activity, shown when it is expanded.
    pub fn step(mut self, when: impl Into<SharedString>, what: impl Into<SharedString>) -> Self {
        self.activity.push((when.into(), what.into()));
        self
    }

    /// Set how long it has been at it, in whole seconds. Tiles then show
    /// the time spent beside the percentage instead of steps and spend.
    pub fn elapsed(mut self, seconds: u64) -> Self {
        self.elapsed = Some(seconds);
        self
    }

    /// Set its state.
    pub fn state(mut self, state: FleetState) -> Self {
        self.state = state;
        self
    }

    /// Set how far along it is, from 0 to 1.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress.clamp(0., 1.));
        self
    }

    /// Set its steps, spend and when it last reported.
    pub fn usage(
        mut self,
        steps: u32,
        spent_cents: u32,
        last_seen: impl Into<SharedString>,
    ) -> Self {
        self.steps = steps;
        self.spent_cents = spent_cents;
        self.last_seen = last_seen.into();
        self
    }
}

/// How many assistants are in a state.
pub fn count_in(agents: &[FleetAgent], state: FleetState) -> usize {
    agents.iter().filter(|a| a.state == state).count()
}

/// Write cents as dollars.
pub fn dollars(cents: u32) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

/// The actions a tile offers in a state.
pub fn actions_for(state: FleetState) -> &'static [FleetAction] {
    match state {
        FleetState::Working | FleetState::Waiting => {
            &[FleetAction::Pause, FleetAction::Stop, FleetAction::Open]
        }
        FleetState::Paused => &[FleetAction::Resume, FleetAction::Stop, FleetAction::Open],
        FleetState::Failed => &[FleetAction::Resume, FleetAction::Open],
        FleetState::Done => &[FleetAction::Open],
    }
}

/// How the dashboard lays its assistants out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FleetLayout {
    /// Totals, filters and a grid of tiles.
    #[default]
    Grid,
    /// One compact row of pills that expands into one assistant.
    Dock,
}

/// The pill an arrow key moves to, among `count`; it wraps around.
fn dock_step(current: usize, count: usize, key: &str) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match key {
        "right" => Some((current + 1) % count),
        "left" => Some((current + count - 1) % count),
        "home" => Some(0),
        "end" => Some(count - 1),
        _ => None,
    }
}

/// How far along an assistant is, as a whole percent, if it says.
fn percent(agent: &FleetAgent) -> Option<u32> {
    match (agent.state, agent.progress) {
        (FleetState::Done, _) => Some(100),
        (_, Some(p)) => Some((p * 100.).round() as u32),
        (_, None) => None,
    }
}

/// What a screen reader hears for a dock pill.
fn pill_words(agent: &FleetAgent, expanded: bool) -> String {
    let mut words = format!("{}, {}", agent.name, agent.state.word().to_lowercase());
    if let Some(percent) = percent(agent).filter(|_| agent.state != FleetState::Done) {
        words.push_str(&format!(", {percent} percent"));
    }
    words.push_str(if expanded {
        ", expanded"
    } else {
        ", collapsed"
    });
    words
}

/// The dock's one-line summary: "6 assistants, 2 working, 1 needs you".
fn dock_summary(agents: &[FleetAgent]) -> String {
    let mut parts = vec![match agents.len() {
        1 => "1 assistant".to_string(),
        n => format!("{n} assistants"),
    }];
    let working = count_in(agents, FleetState::Working);
    if working > 0 {
        parts.push(format!("{working} working"));
    }
    let waiting = count_in(agents, FleetState::Waiting);
    if waiting > 0 {
        parts.push(if waiting == 1 {
            "1 needs you".to_string()
        } else {
            format!("{waiting} need you")
        });
    }
    let failed = count_in(agents, FleetState::Failed);
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    parts.join(", ")
}

type FilterHandler = Rc<dyn Fn(Option<FleetState>, &mut Window, &mut App)>;
type ExpandHandler = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;
pub(crate) type ActionHandler = Rc<dyn Fn(&SharedString, FleetAction, &mut Window, &mut App)>;

/// A grid of assistants with totals and a state filter.
#[derive(IntoElement)]
pub struct MultiAgentDashboard {
    id: ElementId,
    style: StyleRefinement,
    title: SharedString,
    agents: Vec<FleetAgent>,
    filter: Option<FleetState>,
    budget_cents: Option<u32>,
    on_filter: Option<FilterHandler>,
    on_action: Option<ActionHandler>,
    layout: FleetLayout,
    expanded: Option<SharedString>,
    on_expand: Option<ExpandHandler>,
}

impl MultiAgentDashboard {
    /// Create a dashboard.
    pub fn new(id: impl Into<ElementId>, agents: Vec<FleetAgent>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            title: "Assistants".into(),
            agents,
            filter: None,
            budget_cents: None,
            on_filter: None,
            on_action: None,
            layout: FleetLayout::Grid,
            expanded: None,
            on_expand: None,
        }
    }

    /// Lay the assistants out as a grid of tiles (the default) or a dock.
    pub fn layout(mut self, layout: FleetLayout) -> Self {
        self.layout = layout;
        self
    }

    /// The assistant the dock shows expanded, by id.
    pub fn expanded(mut self, id: Option<SharedString>) -> Self {
        self.expanded = id;
        self
    }

    /// Run when a dock pill is pressed, with the assistant to expand, or
    /// `None` to fold the panel away.
    pub fn on_expand(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expand = Some(Rc::new(handler));
        self
    }

    /// Set the heading.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Show only assistants in this state.
    pub fn filter(mut self, state: Option<FleetState>) -> Self {
        self.filter = state;
        self
    }

    /// Compare total spend with a budget, in cents.
    pub fn budget(mut self, cents: u32) -> Self {
        self.budget_cents = Some(cents);
        self
    }

    /// Run when a filter chip is clicked; `None` shows everyone.
    pub fn on_filter(
        mut self,
        handler: impl Fn(Option<FleetState>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_filter = Some(Rc::new(handler));
        self
    }

    /// Run when a tile's button is clicked.
    pub fn on_action(
        mut self,
        handler: impl Fn(&SharedString, FleetAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }
}

impl Styled for MultiAgentDashboard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MultiAgentDashboard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.layout {
            FleetLayout::Grid => self.grid(window, cx),
            FleetLayout::Dock => self.dock(window, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_money_add_up() {
        let agents = vec![
            FleetAgent::new("a", "A", "x").usage(3, 125, "now"),
            FleetAgent::new("b", "B", "y")
                .state(FleetState::Failed)
                .usage(1, 5, "now"),
            FleetAgent::new("c", "C", "z"),
        ];
        assert_eq!(count_in(&agents, FleetState::Working), 2);
        assert_eq!(count_in(&agents, FleetState::Failed), 1);
        assert_eq!(dollars(agents.iter().map(|a| a.spent_cents).sum()), "$1.30");
    }

    #[test]
    fn dock_arrows_wrap_around() {
        assert_eq!(dock_step(2, 3, "right"), Some(0));
        assert_eq!(dock_step(0, 3, "left"), Some(2));
        assert_eq!(dock_step(1, 3, "home"), Some(0));
        assert_eq!(dock_step(1, 3, "end"), Some(2));
        assert_eq!(dock_step(1, 3, "up"), None);
        assert_eq!(dock_step(0, 0, "right"), None);
    }

    #[test]
    fn pills_and_the_dock_read_in_words() {
        let working = FleetAgent::new("a", "Reconciler", "x").progress(0.62);
        let done = FleetAgent::new("b", "Filer", "y").state(FleetState::Done);
        let waiting = FleetAgent::new("c", "Payables", "z").state(FleetState::Waiting);
        assert_eq!(
            pill_words(&working, false),
            "Reconciler, working, 62 percent, collapsed"
        );
        assert_eq!(pill_words(&done, true), "Filer, done, expanded");
        assert_eq!(percent(&done), Some(100));
        assert_eq!(percent(&waiting), None);
        assert_eq!(
            dock_summary(&[working, done, waiting]),
            "3 assistants, 1 working, 1 needs you"
        );
    }

    #[test]
    fn an_agent_keeps_its_live_line_and_steps() {
        let agent = FleetAgent::new("a", "A", "x")
            .live("Matching payout 128 of 214")
            .step("09:02", "Pulled card payouts")
            .step("09:05", "Matched 120");
        assert_eq!(agent.live.as_deref(), Some("Matching payout 128 of 214"));
        assert_eq!(agent.activity.len(), 2);
    }

    #[test]
    fn each_state_offers_sensible_actions() {
        assert!(actions_for(FleetState::Working).contains(&FleetAction::Pause));
        assert!(actions_for(FleetState::Paused).contains(&FleetAction::Resume));
        assert_eq!(actions_for(FleetState::Done), &[FleetAction::Open]);
    }
}
