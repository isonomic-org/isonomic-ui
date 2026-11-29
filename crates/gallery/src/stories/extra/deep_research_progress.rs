// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for deep research progress.

use std::time::Duration;

use crate::Story;
use isonomic_ui::assets::IconName as AssetIcon;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Task, Window, div, px,
};
use isonomic_ui_extra::deep_research_progress::{
    DeepResearchProgress, ResearchEvent, ResearchSection, ResearchSource, ResearchStatus,
    SectionStatus, SourceStatus,
};

/// A research run on how cities pay for bike lanes, played on a loop, and
/// the same report finished at phone width.
pub struct DeepResearchProgressStory {
    live: Entity<DeepResearchProgress>,
    done: Entity<DeepResearchProgress>,
    last: SharedString,
    _events: Vec<Subscription>,
    _play: Task<()>,
}

/// Every source the run finds: id, title, site, icon, which sections it
/// feeds, and whether it gets skipped.
fn catalog(cx: &App) -> Vec<ResearchSource> {
    let theme = cx.theme();
    vec![
        ResearchSource::new("budget", "City transport budget 2026", "citydata.test")
            .icon(AssetIcon::ChartLine)
            .color(theme.info)
            .quote(
                "Protected lanes took 4% of the capital budget, up from 1.5% three years ago.",
                Some("4% of the capital budget"),
            )
            .feeds(&["funding"]),
        ResearchSource::new("grants", "Federal grants for safe streets", "transit.test")
            .icon(AssetIcon::Money)
            .color(theme.success)
            .quote(
                "Grants cover up to 80% of a project when the city pays the rest.",
                Some("up to 80%"),
            )
            .feeds(&["funding", "costs"]),
        ResearchSource::new("study", "What a mile of lane costs", "streetlab.test")
            .color(theme.chart_4)
            .quote(
                "A protected mile ranges from $1M to $2.5M, mostly in drainage and signals.",
                Some("$1M to $2.5M"),
            )
            .feeds(&["costs"]),
        ResearchSource::new("forum", "Ten hacks to fund anything", "blogspot.test").feeds(&[]),
        ResearchSource::new("survey", "Riders after the new lanes", "mobility.test")
            .icon(AssetIcon::UserMultiple)
            .color(theme.chart_2)
            .quote(
                "Trips by bike rose 38% on streets that got a protected lane.",
                Some("rose 38%"),
            )
            .feeds(&["effects"]),
        ResearchSource::new("shops", "Sales on streets with lanes", "localbiz.test")
            .color(theme.chart_5)
            .quote(
                "Shops on the new lanes saw sales hold steady or rise in eight of ten blocks.",
                Some("eight of ten blocks"),
            )
            .feeds(&["effects", "advice"]),
        ResearchSource::new("report", "Lane maintenance report", "publicworks.test")
            .icon(AssetIcon::DocumentPdf)
            .color(theme.danger)
            .feeds(&["costs", "advice"]),
    ]
}

fn outline() -> Vec<ResearchSection> {
    vec![
        ResearchSection::new("funding", "Where the money comes from"),
        ResearchSection::new("costs", "What a mile costs"),
        ResearchSection::new("effects", "What changes for riders and shops"),
        ResearchSection::new("advice", "What to ask the council for"),
    ]
}

/// Summaries once a section is written.
fn gist(id: &str) -> &'static str {
    match id {
        "funding" => "Capital budget plus grants that cover most of a project",
        "costs" => "One to two and a half million a mile, mostly drainage",
        "effects" => "More trips by bike, sales steady or up",
        _ => "Ask for a grant match and a three-year plan",
    }
}

/// The run after `tick` steps: each source is found, read, then feeds its
/// sections; a section is written once every source it needs is read.
fn at(tick: usize, cx: &App) -> (Vec<ResearchSource>, Vec<ResearchSection>, ResearchStatus) {
    let all = catalog(cx);
    // Two ticks per source: found and being read, then read.
    let found = (tick / 2 + 1).min(all.len());
    let mut sources: Vec<ResearchSource> = all.into_iter().take(found).collect();
    let last = found - 1;
    for (ix, source) in sources.iter_mut().enumerate() {
        let status = if source.id() == "forum" && (ix < last || tick % 2 == 1) {
            SourceStatus::Skipped
        } else if ix < last || tick % 2 == 1 || tick >= 2 * 7 {
            SourceStatus::Read
        } else {
            SourceStatus::Reading
        };
        *source = source.clone().status(status);
    }
    let finished = tick >= catalog(cx).len() * 2;
    let feeds: Vec<(SharedString, Vec<&str>)> = vec![
        ("budget".into(), vec!["funding"]),
        ("grants".into(), vec!["funding", "costs"]),
        ("study".into(), vec!["costs"]),
        ("survey".into(), vec!["effects"]),
        ("shops".into(), vec!["effects", "advice"]),
        ("report".into(), vec!["costs", "advice"]),
    ];
    let need = |section: &str| -> Vec<&str> {
        feeds
            .iter()
            .filter(|(_, s)| s.contains(&section))
            .map(|(id, _)| id.as_ref())
            .collect()
    };
    let read = |id: &str| {
        sources
            .iter()
            .any(|s| s.id().as_ref() == id && s.progress() == SourceStatus::Read)
    };
    let mut sections = Vec::new();
    for section in outline() {
        let id = section.id().to_string();
        let needs = need(&id);
        let got: Vec<&str> = needs.iter().copied().filter(|n| read(n)).collect();
        let status = if finished || (got.len() == needs.len() && !needs.is_empty() && tick > 6) {
            SectionStatus::Done
        } else if got.is_empty() {
            SectionStatus::Queued
        } else {
            SectionStatus::Writing
        };
        let words = match status {
            SectionStatus::Done => 380 + 60 * got.len() as u64,
            SectionStatus::Writing => 90 * got.len() as u64,
            SectionStatus::Queued => 0,
        };
        let mut section = section.status(status).words(words).cites(&got);
        if status == SectionStatus::Done {
            section = section.summary(gist(&id));
        }
        sections.push(section);
    }
    let status = if finished {
        ResearchStatus::Done
    } else {
        ResearchStatus::Running
    };
    (sources, sections, status)
}

fn research(tick: usize, cx: &mut Context<DeepResearchProgress>) -> DeepResearchProgress {
    let (sources, sections, status) = at(tick, cx);
    DeepResearchProgress::new(
        "How do cities pay for protected bike lanes?",
        "scout-3",
        "Research agent",
        cx,
    )
    .model("Careful model")
    .sources(sources)
    .sections(sections)
    .status(status)
    .elapsed(tick as u64 * 7)
    .stoppable(true)
    .digging(true)
    .openable(true)
}

impl DeepResearchProgressStory {
    /// Create the story view.
    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx: &mut Context<Self>| {
            let live = cx.new(|cx| research(4, cx));
            let done = cx.new(|cx| research(100, cx));
            let events = [&live, &done]
                .into_iter()
                .map(|entity| {
                    cx.subscribe_in(
                        entity,
                        window,
                        |this: &mut Self, _, event: &ResearchEvent, _, cx| {
                            this.last = match event {
                                ResearchEvent::Stop => "Stop pressed".into(),
                                ResearchEvent::Open => "Open report pressed".into(),
                                ResearchEvent::Deeper(id) => format!("Dig deeper into {id}"),
                            }
                            .into();
                            cx.notify();
                        },
                    )
                })
                .collect();
            let target = live.downgrade();
            let play = cx.spawn(async move |_, cx| {
                let mut tick = 4;
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(1600))
                        .await;
                    tick = if tick >= 16 { 0 } else { tick + 1 };
                    let alive = target.update(cx, |view, cx| {
                        let (sources, sections, status) = at(tick, cx);
                        view.set_sources(sources, cx);
                        view.set_sections(sections, cx);
                        view.set_status(status, cx);
                        view.set_elapsed(tick as u64 * 7, cx);
                    });
                    if alive.is_err() {
                        break;
                    }
                }
            });
            Self {
                live,
                done,
                last: "Use the arrow keys in the source list to see each source's card.".into(),
                _events: events,
                _play: play,
            }
        })
    }
}

impl Story for DeepResearchProgressStory {
    fn title() -> &'static str {
        "Deep research progress"
    }

    fn description() -> &'static str {
        "An agent researching a question: sources on the left, the report taking shape on the right."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for DeepResearchProgressStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap(px(40.))
            .pb(px(200.))
            .child(div().max_w(px(760.)).child(self.live.clone()))
            .child(div().w(px(360.)).child(self.done.clone()))
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.last.clone()),
            )
    }
}
