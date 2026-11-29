// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Voice session: a live spoken conversation, with a meter per speaker and a
//! transcript that writes itself a word at a time.
//!
//! Each speaker has a row of level bars that rise with their voice and fall
//! back to dots in silence. Hand the session a [`SpeechState`] with
//! [`VoiceSession::listen`] and the first speaker (you) is the microphone: its
//! bars become the speech module's own waveform and what the recognizer hears
//! so far appears as your turn while you talk. The transcript shows each turn
//! up to the words that have arrived, each new word fading in. When you talk
//! over the other speaker the session shows the interruption: a notice, your
//! row marked as talking over, and their turn cut where it stopped. Mute and
//! End sit at the foot; both are buttons, so Tab and Enter reach them. Under
//! reduced motion words appear without the fade.

mod levels;

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use levels::Mode;

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::{TestSupportExt as _, Transition, transition};
use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, Icon, StyledExt as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex, look,
    speech::SpeechState,
};
use isonomic_ui::{
    App, ElementId, Entity, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Window, div, linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px,
    relative,
};

use crate::common::{panel, shell, shell_header};

/// How long one word takes to fade in.
const WORD_FADE: Duration = Duration::from_millis(180);
/// The transcript's height; longer conversations scroll.
const TRANSCRIPT_HEIGHT: f32 = 192.;

/// One person or agent in the session.
#[derive(Clone)]
pub struct VoiceSpeaker {
    name: SharedString,
    levels: Vec<f32>,
    speaking: bool,
    color: Option<Hsla>,
}

impl VoiceSpeaker {
    /// A speaker, silent until given levels.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            levels: Vec::new(),
            speaking: false,
            color: None,
        }
    }

    /// Recent loudness readings between 0 and 1, oldest first.
    pub fn levels(mut self, levels: impl IntoIterator<Item = f32>) -> Self {
        self.levels = levels
            .into_iter()
            .map(|level| level.clamp(0., 1.))
            .collect();
        self
    }

    /// Whether the speaker is talking now.
    pub fn speaking(mut self, speaking: bool) -> Self {
        self.speaking = speaking;
        self
    }

    /// Their colour. By default you are the ink and the others the data
    /// colours.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// One turn of the conversation.
#[derive(Clone)]
pub struct VoiceTurn {
    speaker: usize,
    text: SharedString,
    arrived: Option<usize>,
    cut: bool,
}

impl VoiceTurn {
    /// What speaker `speaker` (an index into the speakers) said.
    pub fn new(speaker: usize, text: impl Into<SharedString>) -> Self {
        Self {
            speaker,
            text: text.into(),
            arrived: None,
            cut: false,
        }
    }

    /// How many of its words have arrived so far. All of them by default.
    pub fn arrived(mut self, words: usize) -> Self {
        self.arrived = Some(words);
        self
    }

    /// The turn was cut off by an interruption where its words stop.
    pub fn cut(mut self) -> Self {
        self.cut = true;
        self
    }
}

/// Where the session is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoiceStatus {
    /// Joining.
    Connecting,
    /// Under way.
    #[default]
    Live,
    /// Hung up.
    Ended,
}

/// The words of `text` that have arrived: the first `arrived`, or all.
pub fn visible_words(text: &str, arrived: Option<usize>) -> Vec<&str> {
    let words = text.split_whitespace();
    match arrived {
        Some(count) => words.take(count).collect(),
        None => words.collect(),
    }
}

/// How opaque word `ix` is while `shown` words have faded in (fractional
/// while a word is fading).
pub fn word_opacity(shown: f32, ix: usize) -> f32 {
    (shown - ix as f32).clamp(0., 1.)
}

/// A call's length: "0:42", "12:05", "1:02:05".
pub fn call_time(time: Duration) -> String {
    let seconds = time.as_secs();
    if seconds >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

/// The heights of a meter's bars, oldest first, between `floor` and 1: the
/// newest `count` levels, with silence before the first reading.
pub fn bar_heights(levels: &[f32], count: usize, floor: f32) -> Vec<f32> {
    let start = levels.len().saturating_sub(count);
    let recent = &levels[start..];
    std::iter::repeat_n(0., count - recent.len())
        .chain(recent.iter().copied())
        .map(|level| level.clamp(0., 1.).max(floor))
        .collect()
}

/// What a speaker's row says, in words.
pub fn spoken_speaker(name: &str, speaking: bool, muted: bool, talking_over: bool) -> String {
    let state = if muted {
        "muted"
    } else if talking_over {
        "talking over"
    } else if speaking {
        "speaking"
    } else {
        "quiet"
    };
    format!("{name}, {state}")
}

/// What one turn says, in words.
pub fn spoken_turn(name: &str, words: &[&str], whole: bool, cut: bool) -> String {
    let mut line = format!("{name}: {}", words.join(" "));
    if cut {
        line.push_str(" (cut off)");
    } else if !whole {
        line.push_str(" …");
    }
    line
}

type MuteHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type EndHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A live voice conversation.
#[derive(IntoElement)]
pub struct VoiceSession {
    id: ElementId,
    style: StyleRefinement,
    title: SharedString,
    subtitle: Option<SharedString>,
    speakers: Vec<VoiceSpeaker>,
    turns: Vec<VoiceTurn>,
    speech: Option<Entity<SpeechState>>,
    status: VoiceStatus,
    elapsed: Duration,
    muted: bool,
    interrupted: bool,
    thinking: Option<bool>,
    held: bool,
    on_mute: Option<MuteHandler>,
    on_hold: Option<MuteHandler>,
    on_end: Option<EndHandler>,
}

impl VoiceSession {
    /// Create a session. Add yourself as the first speaker.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            title: title.into(),
            subtitle: None,
            speakers: Vec::new(),
            turns: Vec::new(),
            speech: None,
            status: VoiceStatus::Live,
            elapsed: Duration::ZERO,
            muted: false,
            interrupted: false,
            thinking: None,
            held: false,
            on_mute: None,
            on_hold: None,
            on_end: None,
        }
    }

    /// A quieter line under the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Add a speaker. The first is you.
    pub fn speaker(mut self, speaker: VoiceSpeaker) -> Self {
        self.speakers.push(speaker);
        self
    }

    /// Add a finished or arriving turn.
    pub fn turn(mut self, turn: VoiceTurn) -> Self {
        self.turns.push(turn);
        self
    }

    /// Add several turns.
    pub fn turns(mut self, turns: impl IntoIterator<Item = VoiceTurn>) -> Self {
        self.turns.extend(turns);
        self
    }

    /// Take your meter and live words from a speech input: while it
    /// captures, your bars are its waveform and its transcript so far is
    /// your turn.
    pub fn listen(mut self, speech: &Entity<SpeechState>) -> Self {
        self.speech = Some(speech.clone());
        self
    }

    /// Where the session is. Live by default.
    pub fn status(mut self, status: VoiceStatus) -> Self {
        self.status = status;
        self
    }

    /// How long the session has run.
    pub fn elapsed(mut self, elapsed: Duration) -> Self {
        self.elapsed = elapsed;
        self
    }

    /// Whether your microphone is muted.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// Whether you are talking over another speaker.
    pub fn interrupted(mut self, interrupted: bool) -> Self {
        self.interrupted = interrupted;
        self
    }

    /// Whether the other side is working out a reply. Setting it at all adds
    /// Thinking to the legend; while true the strip sweeps a small hump.
    pub fn thinking(mut self, thinking: bool) -> Self {
        self.thinking = Some(thinking);
        self
    }

    /// Whether the call is on hold: the strip dims and the status says so.
    pub fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    /// Run with the new held state when Hold or Resume is pressed. Setting it
    /// shows the Hold button.
    pub fn on_hold(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hold = Some(Rc::new(handler));
        self
    }

    /// Run with the new muted state when Mute or Unmute is pressed.
    pub fn on_mute(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_mute = Some(Rc::new(handler));
        self
    }

    /// Run when End is pressed.
    pub fn on_end(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_end = Some(Rc::new(handler));
        self
    }

    /// The speaker you are talking over: the other one speaking, else the
    /// first other.
    fn talked_over(&self) -> Option<usize> {
        if !self.interrupted {
            return None;
        }
        (1..self.speakers.len())
            .find(|ix| self.speakers[*ix].speaking)
            .or((self.speakers.len() > 1).then_some(1))
    }

    /// What a screen reader hears for the session as a whole.
    fn spoken(&self) -> String {
        let others: Vec<&str> = self
            .speakers
            .iter()
            .skip(1)
            .map(|speaker| speaker.name.as_ref())
            .collect();
        let mut spoken = if others.is_empty() {
            format!("{}: ", self.title)
        } else {
            format!("{} with {}: ", self.title, others.join(" and "))
        };
        spoken.push_str(match self.status {
            VoiceStatus::Connecting => "connecting",
            VoiceStatus::Live => "live",
            VoiceStatus::Ended => "ended",
        });
        if self.status != VoiceStatus::Connecting {
            spoken.push_str(&format!(", {}", call_time(self.elapsed)));
        }
        if self.status == VoiceStatus::Live {
            match self.talked_over() {
                Some(ix) => spoken.push_str(&format!(
                    ", you are talking over {}",
                    self.speakers[ix].name
                )),
                None => {
                    if let Some(speaker) = self.speakers.iter().skip(1).find(|one| one.speaking) {
                        spoken.push_str(&format!(", {} speaking", speaker.name));
                    }
                }
            }
            spoken.push_str(if self.muted {
                ", microphone muted"
            } else {
                ", microphone on"
            });
        }
        spoken
    }
}

impl Styled for VoiceSession {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A small status capsule: tinted fill, coloured word.
fn status_pill(word: SharedString, color: Hsla, fill: Hsla) -> impl IntoElement {
    div()
        .flex_none()
        .h(px(20.))
        .px_2()
        .flex()
        .items_center()
        .rounded_full()
        .bg(fill)
        .text_color(color)
        .text_xs()
        .font_medium()
        .child(word)
}

impl RenderOnce for VoiceSession {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let numbered = |name: &'static str, ix: usize| {
            ElementId::NamedChild(self.id.clone().into(), format!("{name}-{ix}").into())
        };
        let part = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let still = cx.reduce_motion();
        let started = window.use_keyed_state(part("clock"), cx, |_, _| Instant::now());
        let live = self.status == VoiceStatus::Live;
        let talked_over = self.talked_over().filter(|_| live);

        // What the speech input hears, when there is one.
        let (capturing, heard, mic_levels) = match &self.speech {
            Some(speech) => {
                let state = speech.read(cx);
                let capturing = state.status().is_capturing() && !self.muted && live;
                let heard = state.transcript();
                (
                    capturing,
                    (state.status().is_active() && !heard.trim().is_empty()).then_some(heard),
                    capturing.then(|| state.levels().collect::<Vec<f32>>()),
                )
            }
            None => (false, None, None),
        };

        // Who has the floor.
        let agent = (1..self.speakers.len())
            .find(|ix| self.speakers[*ix].speaking && talked_over != Some(*ix));
        let you_talk = self.speakers.first().is_some_and(|you| you.speaking)
            || talked_over.is_some()
            || capturing;
        let thinking = live && self.thinking == Some(true);
        let mode = if self.held || self.status == VoiceStatus::Ended {
            Mode::Hold
        } else if talked_over.is_some() && !self.muted {
            Mode::User
        } else if agent.is_some() && live {
            Mode::Agent
        } else if thinking {
            Mode::Thinking
        } else if self.muted {
            Mode::Muted
        } else if you_talk && live {
            Mode::User
        } else {
            Mode::Idle
        };
        let moving = !still && matches!(mode, Mode::Agent | Mode::Thinking);
        let ms = if moving {
            window.request_animation_frame();
            started.read(cx).elapsed().as_secs_f32() * 1000.
        } else {
            0.
        };

        // Owned, so the keyed states below can borrow the app.
        let theme = cx.theme().clone();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let warning = theme.warning;
        let wash = look::ink::wash_strong(cx);
        let well = theme.background.blend(wash);
        let palette = [theme.chart_1, theme.chart_2, theme.chart_5, theme.chart_4];
        // You are the accent; the first other speaker the ink; more take the
        // data colours.
        let colors: Vec<Hsla> = self
            .speakers
            .iter()
            .enumerate()
            .map(|(ix, speaker)| {
                speaker.color.unwrap_or(match ix {
                    0 => theme.info,
                    1 => ink,
                    _ => palette[(ix - 2) % palette.len()],
                })
            })
            .collect();
        let you_color = colors.first().copied().unwrap_or(theme.info);

        let history = mic_levels.unwrap_or_else(|| {
            self.speakers
                .first()
                .map(|you| you.levels.clone())
                .unwrap_or_default()
        });
        let agent_level = agent
            .and_then(|ix| self.speakers[ix].levels.last().copied())
            .unwrap_or(0.5);
        let strip_color = match mode {
            Mode::User => you_color,
            Mode::Agent => agent.map(|ix| colors[ix]).unwrap_or(ink),
            Mode::Thinking => ink.opacity(0.6),
            Mode::Idle => ink.opacity(0.35),
            Mode::Muted | Mode::Hold => ink.opacity(0.2),
        };
        let strip = levels::strip(
            mode,
            strip_color,
            ink.opacity(0.08),
            history,
            agent_level,
            ms,
            still,
        );

        let neutral = (quiet, look::ink::wash(cx));
        let (status_word, (status_color, status_fill)): (SharedString, (Hsla, Hsla)) = if self.held
        {
            ("On hold".into(), (warning, warning.opacity(0.14)))
        } else {
            match self.status {
                VoiceStatus::Connecting => ("Connecting".into(), neutral),
                VoiceStatus::Ended => ("Ended".into(), neutral),
                VoiceStatus::Live => match mode {
                    _ if talked_over.is_some() => {
                        ("Talking over".into(), (warning, warning.opacity(0.14)))
                    }
                    Mode::User => ("You".into(), (you_color, you_color.opacity(0.12))),
                    Mode::Agent => (
                        agent
                            .map(|ix| format!("{} speaking", self.speakers[ix].name))
                            .unwrap_or_default()
                            .into(),
                        neutral,
                    ),
                    Mode::Thinking => ("Thinking".into(), neutral),
                    Mode::Muted => ("Muted".into(), (warning, warning.opacity(0.14))),
                    _ => (
                        "Listening".into(),
                        (theme.success, theme.success.opacity(0.12)),
                    ),
                },
            }
        };
        let aside = h_flex()
            .gap_2()
            .child(
                div()
                    .id(part("status"))
                    .role(Role::Status)
                    .aria_label(status_word.clone())
                    .child(status_pill(status_word, status_color, status_fill)),
            )
            .child(
                div()
                    .w(px(40.))
                    .text_right()
                    .font_family(theme.mono_font_family.clone())
                    .text_xs()
                    .text_color(quiet)
                    .child(if self.status == VoiceStatus::Connecting {
                        "0:00".to_string()
                    } else {
                        call_time(self.elapsed)
                    }),
            );

        // The legend names whose voice the strip is showing.
        let mut legend: Vec<_> = self
            .speakers
            .iter()
            .enumerate()
            .map(|(ix, speaker)| {
                let you = ix == 0;
                let muted = you && self.muted;
                let over = you && talked_over.is_some();
                let on = match mode {
                    Mode::User => you,
                    Mode::Agent => agent == Some(ix),
                    _ => false,
                };
                h_flex()
                    .id(numbered("speaker", ix))
                    .role(Role::Group)
                    .aria_label(spoken_speaker(&speaker.name, on, muted, over))
                    .gap_1p5()
                    .text_color(if on { ink } else { quiet })
                    .child(div().size(px(6.)).rounded_full().bg(colors[ix]))
                    .child(speaker.name.clone())
                    .into_any_element()
            })
            .collect();
        if self.thinking.is_some() {
            legend.push(
                h_flex()
                    .gap_1p5()
                    .text_color(if mode == Mode::Thinking { ink } else { quiet })
                    .child(div().size(px(6.)).rounded_full().bg(ink.opacity(0.45)))
                    .child("Thinking")
                    .into_any_element(),
            );
        }

        // The transcript: every turn, then what you are saying now.
        let mut turns = self.turns.clone();
        if let Some(heard) = heard.filter(|_| !self.speakers.is_empty()) {
            turns.push(VoiceTurn::new(0, heard));
        }
        let total_words: usize = turns
            .iter()
            .map(|turn| visible_words(&turn.text, turn.arrived).len())
            .sum();
        let handle = window
            .use_keyed_state(part("scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let seen = window.use_keyed_state(part("seen"), cx, |_, _| 0usize);
        if *seen.read(cx) != total_words {
            seen.update(cx, |state, _| *state = total_words);
            handle.scroll_to_bottom();
        }

        let mut lines = Vec::with_capacity(turns.len());
        for (ix, turn) in turns.iter().enumerate() {
            let Some(speaker) = self.speakers.get(turn.speaker) else {
                continue;
            };
            let you = turn.speaker == 0;
            let words = visible_words(&turn.text, turn.arrived);
            let whole = words.len() == visible_words(&turn.text, None).len();
            let shown = if still {
                words.len() as f32
            } else {
                transition(
                    numbered("words", ix),
                    words.len() as f32,
                    Transition::new(WORD_FADE),
                    window,
                    cx,
                )
            };
            let arriving = !whole && !turn.cut && live;
            let last = words.len().saturating_sub(1);
            lines.push(
                h_flex()
                    .id(numbered("turn", ix))
                    .role(Role::Group)
                    .aria_label(spoken_turn(&speaker.name, &words, whole, turn.cut))
                    .items_start()
                    .gap_3()
                    .child(
                        div()
                            .w(px(56.))
                            .flex_none()
                            .pt(px(3.))
                            .truncate()
                            .text_xs()
                            .font_medium()
                            .text_color(if you { colors[0] } else { quiet })
                            .child(speaker.name.clone()),
                    )
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x(px(4.))
                            .text_sm()
                            .line_height(relative(1.625))
                            .text_color(if you { quiet } else { ink })
                            .children(words.iter().enumerate().map(|(word_ix, word)| {
                                let current = arriving && word_ix == last;
                                let trailing = turn.cut && word_ix == last;
                                div()
                                    .opacity(
                                        word_opacity(shown, word_ix)
                                            * if trailing { 0.45 } else { 1. },
                                    )
                                    .when(current, |this| this.text_color(theme.info))
                                    .child(word.to_string())
                            }))
                            .when(arriving && words.is_empty(), |this| {
                                this.child(div().text_color(quiet).child("\u{2026}"))
                            })
                            .when(turn.cut, |this| {
                                this.child(
                                    h_flex()
                                        .ml_1()
                                        .gap_1()
                                        .h(px(20.))
                                        .px_2()
                                        .rounded_full()
                                        .bg(warning.opacity(0.14))
                                        .text_color(warning)
                                        .text_xs()
                                        .font_medium()
                                        .child(Icon::new(CatalogIcon::VoiceActivate).size(px(12.)))
                                        .child("Interrupted"),
                                )
                            }),
                    ),
            );
        }
        let empty = lines.is_empty();
        let transcript = div()
            .relative()
            .mt_4()
            .rounded(px(12.))
            .bg(wash)
            .child(
                div()
                    .id(part("transcript"))
                    .test_support()
                    .role(Role::Log)
                    .aria_label("Transcript")
                    .h(px(TRANSCRIPT_HEIGHT))
                    .overflow_y_scroll()
                    .track_scroll(&handle)
                    .px(px(14.))
                    .py_3()
                    .child(
                        div()
                            .v_flex()
                            .min_h_full()
                            .justify_end()
                            .gap_3()
                            .pt_2()
                            .when(empty, |this| {
                                this.justify_center().child(
                                    div()
                                        .text_center()
                                        .text_xs()
                                        .text_color(quiet)
                                        .child("Words appear here as they are spoken."),
                                )
                            })
                            .children(lines),
                    ),
            )
            // Older lines fade out under the top edge.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(24.))
                    .rounded_t(px(12.))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(well, 0.),
                        linear_color_stop(well.opacity(0.), 1.),
                    )),
            );

        let ended = self.status == VoiceStatus::Ended;
        let muted = self.muted;
        let held = self.held;
        let on_mute = self.on_mute.clone();
        let on_hold = self.on_hold.clone();
        let on_end = self.on_end.clone();
        let pill = ButtonCustomVariant::new(cx)
            .color(ink.opacity(0.06))
            .hover(ink.opacity(0.1))
            .active(ink.opacity(0.12))
            .foreground(ink)
            .solid(true);
        let muted_pill = ButtonCustomVariant::new(cx)
            .color(warning.opacity(0.15))
            .hover(warning.opacity(0.25))
            .active(warning.opacity(0.3))
            .foreground(warning)
            .solid(true);
        let danger = theme.danger;
        let end_pill = ButtonCustomVariant::new(cx)
            .color(danger)
            .hover(danger.opacity(0.9))
            .active(danger.opacity(0.82))
            .foreground(theme.danger_foreground)
            .solid(true);
        let controls = h_flex()
            .gap_1p5()
            .child(
                Button::new(part("mute"))
                    .custom(if muted { muted_pill } else { pill })
                    .h(px(32.))
                    .px_3()
                    .rounded(px(16.))
                    .icon(Icon::new(if muted {
                        CatalogIcon::MicrophoneOff
                    } else {
                        CatalogIcon::Microphone
                    }))
                    .label(if muted { "Unmute" } else { "Mute" })
                    .toggled(muted)
                    .disabled(ended)
                    .on_click(move |_, window, cx| {
                        if let Some(on_mute) = &on_mute {
                            on_mute(!muted, window, cx);
                        }
                    }),
            )
            .when(on_hold.is_some(), |this| {
                this.child(
                    Button::new(part("hold"))
                        .custom(pill)
                        .h(px(32.))
                        .px_3()
                        .rounded(px(16.))
                        .icon(Icon::new(if held {
                            CatalogIcon::PlayFilledAlt
                        } else {
                            CatalogIcon::PauseFilled
                        }))
                        .label(if held { "Resume" } else { "Hold" })
                        .toggled(held)
                        .disabled(ended)
                        .on_click(move |_, window, cx| {
                            if let Some(on_hold) = &on_hold {
                                on_hold(!held, window, cx);
                            }
                        }),
                )
            })
            .child(div().flex_1())
            .child(
                Button::new(part("end"))
                    .custom(end_pill)
                    .h(px(32.))
                    .px_3()
                    .rounded(px(16.))
                    .icon(Icon::new(CatalogIcon::PhoneOff))
                    .label("End")
                    .disabled(ended)
                    .on_click(move |_, window, cx| {
                        if let Some(on_end) = &on_end {
                            on_end(window, cx);
                        }
                    }),
            );

        shell(cx)
            .id(self.id.clone())
            .role(Role::Region)
            .aria_label(self.spoken())
            .max_w(px(576.))
            .child(shell_header(
                Some(Icon::new(CatalogIcon::Waveform)),
                self.title.clone(),
                self.subtitle.clone().map(|line| line.into_any_element()),
                Some(aside.into_any_element()),
                cx,
            ))
            .child(
                panel(cx)
                    .p_4()
                    .v_flex()
                    .child(strip)
                    .child(h_flex().mt(px(10.)).gap_4().text_xs().children(legend))
                    .child(transcript),
            )
            .child(div().px(px(6.)).pt(px(6.)).pb(px(2.)).child(controls))
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_arrive_one_at_a_time() {
        let text = "The forecast for  Friday is rain";
        assert_eq!(visible_words(text, Some(0)), Vec::<&str>::new());
        assert_eq!(visible_words(text, Some(3)), ["The", "forecast", "for"]);
        assert_eq!(visible_words(text, None).len(), 6);
        assert_eq!(visible_words(text, Some(40)).len(), 6);
    }

    #[test]
    fn each_new_word_fades_in_after_the_last() {
        assert_eq!(word_opacity(3., 0), 1.);
        assert_eq!(word_opacity(2.5, 2), 0.5);
        assert_eq!(word_opacity(2.5, 3), 0.);
    }

    #[test]
    fn call_time_reads_like_a_phone() {
        assert_eq!(call_time(Duration::from_secs(42)), "0:42");
        assert_eq!(call_time(Duration::from_secs(725)), "12:05");
        assert_eq!(call_time(Duration::from_secs(3_725)), "1:02:05");
    }

    #[test]
    fn the_meter_shows_the_newest_levels_after_silence() {
        assert_eq!(bar_heights(&[0.5, 0.8], 4, 0.), [0., 0., 0.5, 0.8]);
        assert_eq!(bar_heights(&[0.1, 0.2, 0.3], 2, 0.), [0.2, 0.3]);
        assert_eq!(bar_heights(&[0.01, 2.], 2, 0.05), [0.05, 1.]);
    }

    #[test]
    fn rows_and_turns_say_their_state() {
        assert_eq!(spoken_speaker("You", true, true, false), "You, muted");
        assert_eq!(
            spoken_speaker("You", true, false, true),
            "You, talking over"
        );
        assert_eq!(
            spoken_speaker("Guide", true, false, false),
            "Guide, speaking"
        );
        assert_eq!(spoken_speaker("Guide", false, false, false), "Guide, quiet");
        assert_eq!(
            spoken_turn("Guide", &["Rain", "is"], false, true),
            "Guide: Rain is (cut off)"
        );
        assert_eq!(
            spoken_turn("Guide", &["Rain", "is"], false, false),
            "Guide: Rain is …"
        );
        assert_eq!(spoken_turn("You", &["Hi"], true, false), "You: Hi");
    }

    #[test]
    fn the_session_line_names_who_speaks_and_the_interruption() {
        let session = VoiceSession::new("v", "Trip planning")
            .speaker(VoiceSpeaker::new("You"))
            .speaker(VoiceSpeaker::new("Guide").speaking(true))
            .elapsed(Duration::from_secs(84));
        assert_eq!(
            session.spoken(),
            "Trip planning with Guide: live, 1:24, Guide speaking, microphone on"
        );
        let over = session.interrupted(true).muted(false);
        assert_eq!(over.talked_over(), Some(1));
        assert_eq!(
            over.spoken(),
            "Trip planning with Guide: live, 1:24, you are talking over Guide, microphone on"
        );
        let ended = VoiceSession::new("v", "Call")
            .speaker(VoiceSpeaker::new("You"))
            .status(VoiceStatus::Ended)
            .elapsed(Duration::from_secs(5));
        assert_eq!(ended.spoken(), "Call: ended, 0:05");
        assert_eq!(ended.talked_over(), None);
    }
}
