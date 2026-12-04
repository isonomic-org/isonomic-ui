// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut recorder: a field that records the keyboard shortcut a person presses, for settings that let people pick their own keys.
//!
//! Click the field, or focus it and press Enter or Space, to start
//! recording; the next key pressed with at least one modifier becomes the
//! shortcut. Escape stops recording without a change, Backspace or Delete
//! while recording clears the shortcut, and Tab still moves focus on. A
//! shortcut is reported in the neutral form [`ShortcutKeys`] reads, such as
//! "mod-shift-k", where "mod" is Command on a Mac and Ctrl elsewhere.

use std::rc::Rc;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, IconName, PressTintExt as _, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
};
use isonomic_ui::{
    App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent, Keystroke,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Subscription, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::shortcut_keys::{KeyPlatform, ShortcutKeys, spoken_shortcut};

/// What one key press does while the field records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordedKey {
    /// Not a shortcut yet: a modifier on its own, or a bare key.
    Ignore,
    /// Let the key through, so Tab still moves focus.
    PassThrough,
    /// Stop recording and keep the shortcut as it was.
    Cancel,
    /// Stop recording and clear the shortcut.
    Clear,
    /// Stop recording with this shortcut.
    Set(String),
}

const MODIFIER_KEYS: &[&str] = &[
    "shift", "control", "ctrl", "alt", "option", "cmd", "command", "platform", "super", "fn",
    "function", "meta",
];

/// Whether `key` can stand alone as a shortcut, with no modifier: the
/// function keys F1 to F24.
pub fn is_function_key(key: &str) -> bool {
    key.strip_prefix('f')
        .and_then(|n| n.parse::<u8>().ok())
        .is_some_and(|n| (1..=24).contains(&n))
}

/// What a key press does while recording. `mac` says which key "mod" means:
/// Command on a Mac, Control elsewhere.
pub fn record_key(keystroke: &Keystroke, mac: bool, allow_bare: bool) -> RecordedKey {
    let m = &keystroke.modifiers;
    let key = keystroke.key.to_lowercase();
    if key.is_empty() || MODIFIER_KEYS.contains(&key.as_str()) {
        return RecordedKey::Ignore;
    }
    let modified = m.control || m.alt || m.platform || m.function;
    if !modified {
        match key.as_str() {
            "escape" if !m.shift => return RecordedKey::Cancel,
            "backspace" | "delete" if !m.shift => return RecordedKey::Clear,
            "tab" => return RecordedKey::PassThrough,
            _ => {}
        }
        if !allow_bare && !is_function_key(&key) {
            return RecordedKey::Ignore;
        }
    }
    // "mod" goes first and the rest follow in one fixed order, so the same
    // shortcut recorded on a Mac and elsewhere reads the same, and a keymap
    // written once matches on every platform.
    let (mod_key, other_key) = if mac {
        (m.platform, m.control.then_some("ctrl"))
    } else {
        (m.control, m.platform.then_some("super"))
    };
    let mut parts: Vec<&str> = Vec::new();
    if mod_key {
        parts.push("mod");
    }
    parts.extend(other_key);
    if m.alt {
        parts.push("alt");
    }
    if m.shift {
        parts.push("shift");
    }
    if m.function {
        parts.push("fn");
    }
    // The neutral form joins keys with "-", so the minus key needs a name.
    let key = if key == "-" { "minus".to_string() } else { key };
    let mut shortcut = parts.join("-");
    if !shortcut.is_empty() {
        shortcut.push('-');
    }
    shortcut.push_str(&key);
    RecordedKey::Set(shortcut)
}

type ChangeHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;

struct RecorderState {
    focus: FocusHandle,
    recording: bool,
    _blur: Subscription,
}

/// A field that records a keyboard shortcut.
#[derive(IntoElement)]
pub struct ShortcutRecorder {
    id: ElementId,
    style: StyleRefinement,
    value: Option<SharedString>,
    placeholder: SharedString,
    label: SharedString,
    allow_bare: bool,
    disabled: bool,
    platform: KeyPlatform,
    on_change: Option<ChangeHandler>,
}

impl ShortcutRecorder {
    /// Create a recorder showing `value`, a shortcut in the neutral form, or
    /// nothing.
    pub fn new(id: impl Into<ElementId>, value: Option<impl Into<SharedString>>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            value: value.map(Into::into),
            placeholder: "Record shortcut".into(),
            label: "Shortcut".into(),
            allow_bare: false,
            disabled: false,
            platform: KeyPlatform::current(),
            on_change: None,
        }
    }

    /// The text shown while no shortcut is set. Defaults to "Record shortcut".
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// What the shortcut is for, read by a screen reader, such as "Open search".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Accept a key with no modifier, such as "k". Off by default: only the
    /// function keys stand alone.
    pub fn allow_bare_keys(mut self, allow: bool) -> Self {
        self.allow_bare = allow;
        self
    }

    /// Show the shortcut without letting it change.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Write keys the way this platform writes them. Defaults to the build's own.
    pub fn platform(mut self, platform: KeyPlatform) -> Self {
        self.platform = platform;
        self
    }

    /// Run with the new shortcut, or `None` when it is cleared.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for ShortcutRecorder {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ShortcutRecorder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            ElementId::NamedChild(self.id.clone().into(), "state".into()),
            cx,
            |window, cx| {
                let focus = cx.focus_handle().tab_stop(true);
                // Leaving the field ends recording, so coming back to it
                // shows the shortcut rather than a stale "Press keys".
                let blur = cx.on_blur(&focus, window, |state: &mut RecorderState, _, cx| {
                    if state.recording {
                        state.recording = false;
                        cx.notify();
                    }
                });
                RecorderState {
                    focus,
                    recording: false,
                    _blur: blur,
                }
            },
        );
        let focus = state.read(cx).focus.clone();
        let focused = focus.is_focused(window);
        // Recording ends when focus leaves the field. The blur subscription
        // clears it as focus moves; a frame drawn without focus clears it
        // too, for a window that was not active when focus moved, so coming
        // back to the field never resumes a stale recording.
        if state.read(cx).recording && (!focused || self.disabled) {
            state.update(cx, |state, _| state.recording = false);
        }
        let recording = state.read(cx).recording;
        let enabled = !self.disabled;
        let theme = cx.theme();
        let (ring, border, input_border, quiet, primary, fill) = (
            theme.ring,
            theme.border,
            theme.input,
            theme.muted_foreground,
            theme.primary,
            theme.background,
        );
        let mac = self.platform == KeyPlatform::Mac;
        let spoken = self
            .value
            .as_ref()
            .map(|v| spoken_shortcut(v, self.platform))
            .unwrap_or_else(|| "none".into());
        let aria = if recording {
            format!(
                "{}: recording. Press the new shortcut, or Escape to stop",
                self.label
            )
        } else {
            format!("{}: {spoken}. Press to record a new shortcut", self.label)
        };

        let shown = if recording {
            div()
                .text_body()
                .text_color(primary)
                .child("Press keys\u{2026}")
                .into_any_element()
        } else if let Some(value) = self.value.clone() {
            ShortcutKeys::new(
                ElementId::NamedChild(self.id.clone().into(), "keys".into()),
                value,
            )
            .platform(self.platform)
            .into_any_element()
        } else {
            div()
                .text_body()
                .text_color(quiet)
                .child(self.placeholder.clone())
                .into_any_element()
        };

        let start = state.clone();
        let keys = state;
        let change = self.on_change.clone();
        let allow_bare = self.allow_bare;
        let clear = self.on_change.clone();
        let has_value = self.value.is_some();

        h_flex()
            .id(self.id.clone())
            .test_support()
            .h(px(32.))
            .min_w(px(180.))
            .px_2()
            .gap_2()
            .justify_between()
            .rounded(theme.radius)
            .border_1()
            .border_color(if focused { input_border } else { border })
            .bg(fill)
            .role(Role::Button)
            .aria_label(aria)
            .track_focus(&focus)
            .when(focused && !recording, |this| this.border_color(ring))
            .when(recording, |this| this.border_color(primary))
            .when(enabled, |this| {
                this.pressable(true)
                    .press_tint_on(fill, cx)
                    .on_click(move |_, window, cx| {
                        start.update(cx, |state, cx| {
                            window.focus(&state.focus, cx);
                            state.recording = true;
                            cx.notify();
                        });
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if !recording {
                            if matches!(key, "enter" | "space")
                                && !event.keystroke.modifiers.modified()
                            {
                                cx.stop_propagation();
                                keys.update(cx, |state, cx| {
                                    state.recording = true;
                                    cx.notify();
                                });
                            }
                            return;
                        }
                        let outcome = record_key(&event.keystroke, mac, allow_bare);
                        if outcome == RecordedKey::PassThrough {
                            return;
                        }
                        cx.stop_propagation();
                        let next = match outcome {
                            RecordedKey::Ignore | RecordedKey::PassThrough => return,
                            RecordedKey::Cancel => None,
                            RecordedKey::Clear => Some(None),
                            RecordedKey::Set(shortcut) => Some(Some(SharedString::from(shortcut))),
                        };
                        keys.update(cx, |state, cx| {
                            state.recording = false;
                            cx.notify();
                        });
                        if let (Some(next), Some(change)) = (next, &change) {
                            change(next, window, cx);
                        }
                    })
            })
            .when(!enabled, |this| this.opacity(0.4))
            .child(div().flex_1().overflow_hidden().child(shown))
            .when(enabled && has_value && !recording, |this| {
                this.child(
                    Button::new(ElementId::NamedChild(
                        self.id.clone().into(),
                        "clear".into(),
                    ))
                    .icon(IconName::Close)
                    .ghost()
                    .xsmall()
                    .accessibility_label(format!("Clear {}", self.label))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        if let Some(clear) = &clear {
                            clear(None, window, cx);
                        }
                    }),
                )
            })
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(text: &'static str) -> Keystroke {
        Keystroke::parse(text).expect("a keystroke")
    }

    #[test]
    fn records_modified_keys_in_the_neutral_form() {
        assert_eq!(
            record_key(&press("ctrl-shift-k"), false, false),
            RecordedKey::Set("mod-shift-k".into())
        );
        assert_eq!(
            record_key(&press("cmd-shift-k"), true, false),
            RecordedKey::Set("mod-shift-k".into())
        );
        assert_eq!(
            record_key(&press("ctrl-k"), true, false),
            RecordedKey::Set("ctrl-k".into())
        );
        assert_eq!(
            record_key(&press("alt--"), false, false),
            RecordedKey::Set("alt-minus".into())
        );
    }

    #[test]
    fn mod_comes_first_so_keymaps_match_across_platforms() {
        // The same shortcut, pressed with each platform's own "mod" key.
        let mac = record_key(&press("cmd-alt-shift-k"), true, false);
        let other = record_key(&press("ctrl-alt-shift-k"), false, false);
        assert_eq!(mac, RecordedKey::Set("mod-alt-shift-k".into()));
        assert_eq!(mac, other);
        assert_eq!(
            record_key(&press("cmd-ctrl-k"), true, false),
            RecordedKey::Set("mod-ctrl-k".into())
        );
        assert_eq!(
            record_key(&press("ctrl-cmd-k"), false, false),
            RecordedKey::Set("mod-super-k".into())
        );
    }

    #[test]
    fn the_fn_modifier_is_kept() {
        assert_eq!(
            record_key(&press("fn-k"), false, false),
            RecordedKey::Set("fn-k".into())
        );
        assert_eq!(
            record_key(&press("cmd-fn-k"), true, false),
            RecordedKey::Set("mod-fn-k".into())
        );
        assert_eq!(
            record_key(&press("fn-f5"), false, false),
            RecordedKey::Set("fn-f5".into())
        );
    }

    #[test]
    fn bare_keys_need_permission_except_function_keys() {
        assert_eq!(record_key(&press("k"), false, false), RecordedKey::Ignore);
        assert_eq!(
            record_key(&press("k"), false, true),
            RecordedKey::Set("k".into())
        );
        assert_eq!(
            record_key(&press("f5"), false, false),
            RecordedKey::Set("f5".into())
        );
        assert!(is_function_key("f24"));
        assert!(!is_function_key("f25"));
        assert!(!is_function_key("f"));
    }

    #[test]
    fn escape_cancels_backspace_clears_and_tab_passes() {
        assert_eq!(
            record_key(&press("escape"), false, false),
            RecordedKey::Cancel
        );
        assert_eq!(
            record_key(&press("backspace"), false, false),
            RecordedKey::Clear
        );
        assert_eq!(
            record_key(&press("delete"), false, false),
            RecordedKey::Clear
        );
        assert_eq!(
            record_key(&press("tab"), false, false),
            RecordedKey::PassThrough
        );
        assert_eq!(
            record_key(&press("ctrl-escape"), false, false),
            RecordedKey::Set("mod-escape".into())
        );
    }

    #[test]
    fn a_modifier_alone_is_not_a_shortcut() {
        let mut shift = press("shift");
        shift.modifiers.shift = true;
        assert_eq!(record_key(&shift, false, true), RecordedKey::Ignore);
    }
}
