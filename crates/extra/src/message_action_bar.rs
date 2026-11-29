// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Message action bar: the quiet row of actions under an assistant's message.
//!
//! Copy, regenerate with a switcher between the versions of the answer, a vote
//! up or down that asks what was off, and read aloud. The bar stays faded until
//! it, or the message around it, is pointed at.
//!
//! With more than one version, the switcher's number slides in from the side
//! the switch came from, and a small map of dots, one per version, can sit
//! beside it: a dot is clicked to jump to its version, and the map takes Left,
//! Right, Home and End from the keyboard.
//!
//! A vote opens a row of reason chips, one or several, with an optional note,
//! and ends on a thank-you line that folds away or stays.

mod branches;
mod frame;
mod rating;
mod state;
#[cfg(test)]
mod tests;
mod view;

pub use branches::{SwapDirection, swap_direction, swap_in, swap_offset};

use std::{f32::consts::TAU, rc::Rc, time::Duration};

use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, Icon, IconName, Selectable as _, Sizable as _, Size,
    StyledExt as _,
    button::{Button, ButtonVariants as _},
    clipboard::Clipboard,
    h_flex,
    input::{Input, InputState},
    look, v_flex,
};
use isonomic_ui::{
    Animation, AnimationExt as _, AnyElement, App, ClickEvent, ElementId, Focusable as _, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

/// One of the actions the bar can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageAction {
    /// Copy the message.
    Copy,
    /// Ask for another answer, and switch between the answers so far.
    Regenerate,
    /// Vote the answer up or down.
    Feedback,
    /// Read the message aloud.
    ReadAloud,
}

/// A label the bar speaks and shows in a tooltip, which its owner can reword.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageActionLabel {
    /// The copy button. "Copy" by default.
    Copy,
    /// The button that asks for another answer. "Regenerate" by default.
    Regenerate,
    /// The switcher's back button. "Previous version" by default.
    PreviousVersion,
    /// The switcher's forward button. "Next version" by default.
    NextVersion,
    /// The vote up. "Good answer" by default.
    GoodAnswer,
    /// The vote down. "Poor answer" by default.
    PoorAnswer,
    /// Read aloud while it is not reading. "Read aloud" by default.
    ReadAloud,
    /// Read aloud while it is reading. "Stop reading" by default.
    StopReading,
}

impl MessageActionLabel {
    /// The words used when the owner gives none.
    pub fn default_words(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::Regenerate => "Regenerate",
            Self::PreviousVersion => "Previous version",
            Self::NextVersion => "Next version",
            Self::GoodAnswer => "Good answer",
            Self::PoorAnswer => "Poor answer",
            Self::ReadAloud => "Read aloud",
            Self::StopReading => "Stop reading",
        }
    }
}

/// A vote on an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vote {
    /// The answer was good.
    Up,
    /// The answer was not.
    Down,
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type VersionHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type FeedbackHandler = Rc<dyn Fn(Option<Vote>, Option<SharedString>, &mut Window, &mut App)>;
type DetailHandler = Rc<dyn Fn(&FeedbackDetail, &mut Window, &mut App)>;

/// Everything sent with a vote's reasons: the vote, the chips picked, in
/// the order they are offered, and the note, when there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackDetail {
    /// The vote the reasons go with.
    pub vote: Vote,
    /// The reason chips picked.
    pub reasons: Vec<SharedString>,
    /// The note written, trimmed.
    pub note: Option<SharedString>,
    /// The point picked on the detailed rating, from 1 to 5, when that is
    /// how the answer was rated.
    pub rating: Option<u8>,
}
type SpeakHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The actions under one assistant message.
#[derive(IntoElement)]
pub struct MessageActionBar {
    id: ElementId,
    style: StyleRefinement,
    text: SharedString,
    actions: Vec<MessageAction>,
    versions: usize,
    version: Option<usize>,
    default_version: Option<usize>,
    regenerating: bool,
    reasons: Vec<SharedString>,
    speaking: Option<bool>,
    speak_duration: Option<Duration>,
    quiet: bool,
    hover_group: Option<SharedString>,
    button_size: Size,
    icon_size: Option<Size>,
    pager_first: bool,
    pager_quiet: bool,
    labels: Vec<(MessageActionLabel, SharedString)>,
    on_version_change: Option<VersionHandler>,
    on_copy: Option<Handler>,
    on_regenerate: Option<Handler>,
    on_feedback: Option<FeedbackHandler>,
    on_speak: Option<SpeakHandler>,
    branch_map: bool,
    branch_labels: Vec<SharedString>,
    up_reasons: Vec<SharedString>,
    multi_reason: bool,
    note: bool,
    thanks: Option<SharedString>,
    keep_thanks: bool,
    thank_on_vote: bool,
    on_feedback_detail: Option<DetailHandler>,
    message: Option<AnyElement>,
    edited_prompt: Option<SharedString>,
    turns_before: usize,
    turns_after: Vec<usize>,
    detailed_rating: bool,
    on_undo: Option<Handler>,
}

impl MessageActionBar {
    /// Create a bar with all four actions for a message with one version.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            text: SharedString::default(),
            actions: vec![
                MessageAction::Copy,
                MessageAction::Regenerate,
                MessageAction::Feedback,
                MessageAction::ReadAloud,
            ],
            versions: 1,
            version: None,
            default_version: None,
            regenerating: false,
            reasons: vec![
                "Wrong or made up".into(),
                "Too long".into(),
                "Missed what I asked".into(),
            ],
            speaking: None,
            speak_duration: None,
            quiet: true,
            hover_group: None,
            button_size: Size::XSmall,
            icon_size: None,
            pager_first: false,
            pager_quiet: false,
            labels: Vec::new(),
            on_version_change: None,
            on_copy: None,
            on_regenerate: None,
            on_feedback: None,
            on_speak: None,
            branch_map: false,
            branch_labels: Vec::new(),
            up_reasons: Vec::new(),
            multi_reason: false,
            note: false,
            thanks: None,
            keep_thanks: false,
            thank_on_vote: false,
            on_feedback_detail: None,
            message: None,
            edited_prompt: None,
            turns_before: 2,
            turns_after: Vec::new(),
            detailed_rating: false,
            on_undo: None,
        }
    }

    /// Frame the message itself with the bar: the message sits in a panel
    /// inside a shell and slides in from the side a switch came from, with
    /// the switcher, the version's name and the actions under it. With
    /// [`Self::branch_map`] the versions are drawn as branches off the
    /// conversation instead. Pass the shown version's content.
    pub fn message(mut self, content: impl IntoElement) -> Self {
        self.message = Some(content.into_any_element());
        self
    }

    /// The prompt the shown version answers, when it was edited: shown over
    /// the message with a pencil.
    pub fn edited_prompt(mut self, prompt: impl Into<SharedString>) -> Self {
        self.edited_prompt = Some(prompt.into());
        self
    }

    /// For the framed branch map: how many turns come before the fork (two
    /// by default), and how many follow each version, in order.
    pub fn branch_turns(mut self, before: usize, after: impl IntoIterator<Item = usize>) -> Self {
        self.turns_before = before;
        self.turns_after = after.into_iter().collect();
        self
    }

    /// Ask for a detailed rating instead of a vote: a card with a scale of
    /// one to five, the reasons and a note always in view. The detail sent
    /// carries the point picked.
    pub fn detailed_rating(mut self, detailed: bool) -> Self {
        self.detailed_rating = detailed;
        self
    }

    /// Offer Undo beside the thank-you for a few seconds after reasons are
    /// sent; pressing it reopens what was sent and runs this.
    pub fn on_undo(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_undo = Some(Rc::new(handler));
        self
    }

    /// Show a small map of the versions beside the switcher: a dot for
    /// each, the one showing drawn as a short pill. A dot jumps to its
    /// version, and the map takes Left, Right, Home and End. Off by default.
    pub fn branch_map(mut self, map: bool) -> Self {
        self.branch_map = map;
        self
    }

    /// Name the versions, in order, such as "Shorter" or "With a table".
    /// The names go in the map's tooltips and spoken labels.
    pub fn branch_labels(
        mut self,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.branch_labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Offer these reasons after a vote up, asking what was good. Without
    /// them a vote up opens nothing.
    pub fn up_reasons(
        mut self,
        reasons: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.up_reasons = reasons.into_iter().map(Into::into).collect();
        self
    }

    /// Let several reason chips be picked at once. Off by default, where
    /// picking one drops the other.
    pub fn multi_reason(mut self, multi: bool) -> Self {
        self.multi_reason = multi;
        self
    }

    /// Always offer a note under the reason chips, sent with them or on its
    /// own, in place of the "Something else" chip. Off by default.
    pub fn feedback_note(mut self, note: bool) -> Self {
        self.note = note;
        self
    }

    /// Reword the thank-you line shown once reasons are sent. "Thanks, that
    /// helps." by default.
    pub fn thanks_message(mut self, words: impl Into<SharedString>) -> Self {
        self.thanks = Some(words.into());
        self
    }

    /// Keep the thank-you line until the vote changes, instead of folding
    /// it away after a moment. Off by default.
    pub fn keep_thanks(mut self, keep: bool) -> Self {
        self.keep_thanks = keep;
        self
    }

    /// Say thanks as soon as a vote is cast that opens no reasons, such as
    /// a vote up with no up reasons. Off by default.
    pub fn thank_on_vote(mut self, thank: bool) -> Self {
        self.thank_on_vote = thank;
        self
    }

    /// Run with everything sent with a vote's reasons: the chips picked and
    /// the note. `on_feedback` still hears the same send, with the reasons
    /// joined into one line.
    pub fn on_feedback_detail(
        mut self,
        handler: impl Fn(&FeedbackDetail, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_feedback_detail = Some(Rc::new(handler));
        self
    }

    /// Set the size of the bar's buttons. The default is extra small.
    pub fn button_size(mut self, size: Size) -> Self {
        self.button_size = size;
        self
    }

    /// Set the size of the icons apart from the buttons' size, such as
    /// 16 px icons in 28 px buttons. Without it the icons follow the buttons.
    pub fn icon_size(mut self, size: impl Into<Size>) -> Self {
        self.icon_size = Some(size.into());
        self
    }

    /// Draw the version switcher quietly: its arrows at 12 px in the muted
    /// text colour, beside its numbers, whatever the bar's own icon size.
    /// Off by default, where the arrows follow the other actions.
    pub fn pager_quiet(mut self, quiet: bool) -> Self {
        self.pager_quiet = quiet;
        self
    }

    /// Put the version switcher at the start of the bar, before the actions,
    /// instead of after Regenerate. Off by default.
    pub fn pager_first(mut self, first: bool) -> Self {
        self.pager_first = first;
        self
    }

    /// Reword one of the bar's labels, such as "Try again" for Regenerate.
    /// The words are spoken by a screen reader and shown in the tooltip.
    pub fn label(mut self, which: MessageActionLabel, words: impl Into<SharedString>) -> Self {
        self.labels.retain(|(label, _)| *label != which);
        self.labels.push((which, words.into()));
        self
    }

    /// The message text. Copy writes it to the clipboard, and read aloud is
    /// timed by its length when nothing else drives it.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    /// Choose which actions show, in this order.
    pub fn actions(mut self, actions: impl IntoIterator<Item = MessageAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// How many versions of the message there are. From two on, a switcher
    /// shows next to Regenerate.
    pub fn versions(mut self, versions: usize) -> Self {
        self.versions = versions;
        self
    }

    /// Control which version shows, counted from zero. Pair it with
    /// `on_version_change`.
    pub fn version(mut self, version: usize) -> Self {
        self.version = Some(version);
        self
    }

    /// Set the version shown at first when the bar keeps track itself. It
    /// starts on the newest, and jumps to a new version as soon as one is added.
    pub fn default_version(mut self, version: usize) -> Self {
        self.default_version = Some(version);
        self
    }

    /// Keep Regenerate busy and the bar lit while a new version is written.
    pub fn regenerating(mut self, regenerating: bool) -> Self {
        self.regenerating = regenerating;
        self
    }

    /// Set the quick reasons offered after a vote down. A last choice for
    /// something else, with a text field, is always added.
    pub fn reasons(mut self, reasons: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.reasons = reasons.into_iter().map(Into::into).collect();
        self
    }

    /// Control whether the message is being read aloud, tied to a speech
    /// player. Without this the bar plays for a while and stops by itself.
    pub fn speaking(mut self, speaking: bool) -> Self {
        self.speaking = Some(speaking);
        self
    }

    /// How long read aloud plays when the bar times it itself. By default it
    /// is estimated from the text.
    pub fn speak_duration(mut self, duration: Duration) -> Self {
        self.speak_duration = Some(duration);
        self
    }

    /// Whether the bar is faded until it is pointed at. On by default.
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// Light the bar up while this hover group is pointed at. Put the same
    /// name on the message's wrapper with `.group(name)`.
    pub fn hover_group(mut self, group: impl Into<SharedString>) -> Self {
        self.hover_group = Some(group.into());
        self
    }

    /// Run when another version is picked in the switcher.
    pub fn on_version_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_version_change = Some(Rc::new(handler));
        self
    }

    /// Run after the message was copied.
    pub fn on_copy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// Run when Regenerate is pressed. Add a version and the switcher shows it.
    pub fn on_regenerate(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_regenerate = Some(Rc::new(handler));
        self
    }

    /// Run with the vote as soon as it is cast, with `None` when it is taken
    /// back, and once more with `Vote::Down` and a reason when one is sent.
    pub fn on_feedback(
        mut self,
        handler: impl Fn(Option<Vote>, Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_feedback = Some(Rc::new(handler));
        self
    }

    /// Run with `true` when read aloud starts and `false` when it stops.
    pub fn on_speak(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_speak = Some(Rc::new(handler));
        self
    }
}

impl Styled for MessageActionBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
