// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the agent state machine.

use crate::Story;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window,
};
use isonomic_ui_extra::agent_state_machine::{
    AgentStateMachine, MachineState, MachineTransition, StateKind,
};

/// A made-up research agent that can wait for approval; Approve moves it on.
pub struct AgentStateMachineStory {
    current: SharedString,
}

impl AgentStateMachineStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            current: "ask".into(),
        })
    }
}

impl Story for AgentStateMachineStory {
    fn title() -> &'static str {
        "Agent state machine"
    }

    fn description() -> &'static str {
        "One agent as a state diagram: states as cards, transitions with counts, retries as loops and the current state glowing."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for AgentStateMachineStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let states = [
            MachineState::new("plan", "Planning")
                .color(theme.magenta)
                .tools(["Tracker"])
                .visits(3)
                .time(6_000.)
                .description("Works out what to look up next"),
            MachineState::new("tool", "Calling tool")
                .color(theme.cyan)
                .tools(["Repo", "Search", "Docs", "Sheets"])
                .visits(4)
                .time(19_000.),
            MachineState::new("ask", "Waiting for you")
                .kind(StateKind::Waiting)
                .visits(1)
                .time(42_000.)
                .description("Wants to open a pull request on the shop repo"),
            MachineState::new("write", "Writing answer")
                .visits(1)
                .time(8_000.),
            MachineState::new("fail", "Gave up").kind(StateKind::Error),
            MachineState::new("done", "Done").kind(StateKind::Final),
        ];
        let transitions = [
            MachineTransition::new("plan", "tool", "needs data").count(3),
            MachineTransition::new("tool", "tool", "timeout, retry")
                .count(1)
                .detail("The search tool timed out after 30s"),
            MachineTransition::new("tool", "plan", "not enough").count(2),
            MachineTransition::new("plan", "ask", "needs approval").count(1),
            MachineTransition::new("ask", "tool", "approved"),
            MachineTransition::new("tool", "write", "has enough").count(1),
            MachineTransition::new("write", "done", "answered"),
            MachineTransition::new("tool", "fail", "out of retries").count(0),
        ];
        let current = self.current.clone();
        let entity = cx.entity();
        let reject = entity.clone();

        v_flex().items_start().gap_6().child(
            AgentStateMachine::new("agent-state-machine", "Atlas", states, transitions)
                .title("Research agent")
                .model("Large reasoning")
                .current(current)
                .on_approve(move |_, _, cx| {
                    entity.update(cx, |story, cx| {
                        story.current = "tool".into();
                        cx.notify();
                    })
                })
                .on_reject(move |_, _, cx| {
                    reject.update(cx, |story, cx| {
                        story.current = "plan".into();
                        cx.notify();
                    })
                }),
        )
    }
}
