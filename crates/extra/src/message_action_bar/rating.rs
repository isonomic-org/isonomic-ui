// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The detailed rating: a card that asks how the answer was on a scale of
//! one to five, with the reasons and a note always in view, and a thank-you
//! that can be taken back for a few seconds.

use std::time::Duration;

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, Icon, StyledExt as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
    input::{Textarea, TextareaState},
    look, v_flex,
};
use isonomic_ui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Task,
    Window, div, prelude::FluentBuilder as _, px,
};

use super::state::{UNDO_FOR, toggle_pick};
use super::{FeedbackDetail, MessageActionBar, Vote};
use crate::common::{panel, shell};

/// The words under each point of the scale.
pub(super) const SCALE: [&str; 5] = ["Poor", "Weak", "Okay", "Good", "Great"];

/// The reasons offered when the owner gives none.
pub(super) const DEFAULT_REASONS: [&str; 5] =
    ["Accurate", "Clear", "Too long", "Missed the point", "Other"];

/// The vote a rating stands for: four and five are good.
pub(super) fn rating_vote(rating: u8) -> Vote {
    if rating >= 4 { Vote::Up } else { Vote::Down }
}

/// Whether a rating can be sent: a point picked and something said.
pub(super) fn can_send(rating: Option<u8>, picked: &[usize], note: &str) -> bool {
    rating.is_some() && (!picked.is_empty() || !note.trim().is_empty())
}

#[derive(Default)]
struct RatingState {
    rating: Option<u8>,
    picked: Vec<usize>,
    sent: bool,
    undoable: bool,
    _undo_ends: Option<Task<()>>,
}

impl MessageActionBar {
    /// The detailed rating card.
    pub(super) fn rating_card(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let child_id = |name: String| ElementId::NamedChild(self.id.clone().into(), name.into());
        let still = cx.reduce_motion();
        let state =
            window.use_keyed_state(child_id("rating".into()), cx, |_, _| RatingState::default());
        let note = window.use_keyed_state(child_id("rating-note".into()), cx, |window, cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 4)
                .placeholder("Add a note (optional)")
        });
        let reasons: Vec<SharedString> = if self.reasons.is_empty() {
            DEFAULT_REASONS
                .iter()
                .map(|r| SharedString::from(*r))
                .collect()
        } else {
            self.reasons.clone()
        };
        let (rating, picked, sent, undoable) = {
            let state = state.read(cx);
            (
                state.rating,
                state.picked.clone(),
                state.sent,
                state.undoable,
            )
        };
        let typed = note.read(cx).value().to_string();
        let ready = can_send(rating, &picked, &typed);
        let scale_hovers: Vec<_> = (0..5)
            .map(|n| look::tracked_hover(child_id(format!("rate-hover-{n}")), true, window, cx))
            .collect();
        let chip_hovers: Vec<_> = (0..reasons.len())
            .map(|n| look::tracked_hover(child_id(format!("reason-hover-{n}")), true, window, cx))
            .collect();

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let inverse = theme.background;

        let body =
            if sent {
                let on_undo = self.on_undo.clone();
                let line = h_flex()
                    .id(child_id("rating-thanks".into()))
                    .role(Role::Status)
                    .gap_2()
                    .text_size(px(13.))
                    .child(
                        Icon::new(CatalogIcon::Checkmark)
                            .size(px(14.))
                            .text_color(theme.success),
                    )
                    .child(
                        self.thanks
                            .clone()
                            .unwrap_or_else(|| "Thanks — we'll use this to improve.".into()),
                    )
                    .when(undoable, |this| {
                        let state = state.clone();
                        this.child(
                            Button::new(child_id("rating-undo".into()))
                                .custom(
                                    ButtonCustomVariant::new(cx)
                                        .color(ink.opacity(0.06))
                                        .hover(ink.opacity(0.1))
                                        .active(ink.opacity(0.12))
                                        .foreground(ink)
                                        .solid(true),
                                )
                                .h(px(28.))
                                .px(px(10.))
                                .rounded(px(14.))
                                .text_xs()
                                .icon(Icon::new(CatalogIcon::Undo).size(px(12.)))
                                .label("Undo")
                                .on_click(move |_, window, cx| {
                                    state.update(cx, |state, cx| {
                                        state.sent = false;
                                        state.undoable = false;
                                        state._undo_ends = None;
                                        cx.notify();
                                    });
                                    if let Some(handler) = &on_undo {
                                        handler(window, cx);
                                    }
                                }),
                        )
                    });
                if still {
                    line.into_any_element()
                } else {
                    line.with_animation(
                        child_id("rating-thanks-in".into()),
                        Animation::new(Duration::from_millis(200)),
                        |this, t| {
                            let e = 1. - (1. - t).powi(3);
                            this.relative().top(px(4. * (1. - e))).opacity(e)
                        },
                    )
                    .into_any_element()
                }
            } else {
                let points = SCALE.iter().enumerate().zip(scale_hovers).map(
                    |((ix, word), (fade, listener))| {
                        let n = ix as u8 + 1;
                        let on = rating == Some(n);
                        let state = state.clone();
                        div()
                            .id(child_id(format!("rate-{n}")))
                            .role(Role::RadioButton)
                            .aria_label(format!("{n}, {word}"))
                            .aria_selected(on)
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_0p5()
                            .py_2()
                            .rounded(px(12.))
                            .bg(look::mix(ink.opacity(0.04), ink.opacity(0.07), fade))
                            .when(on, |this| this.bg(ink).text_color(inverse))
                            .pressable(true)
                            .on_hover(listener)
                            .on_click(move |_, _, cx| {
                                state.update(cx, |state, cx| {
                                    state.rating = Some(n);
                                    cx.notify();
                                })
                            })
                            .child(
                                div()
                                    .font_family(theme.mono_font_family.clone())
                                    .text_sm()
                                    .child(n.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .when(!on, |this| this.text_color(quiet))
                                    .child(*word),
                            )
                    },
                );
                let chips = reasons.iter().enumerate().zip(chip_hovers).map(
                    |((ix, reason), (fade, listener))| {
                        let on = picked.contains(&ix);
                        let state = state.clone();
                        h_flex()
                            .id(child_id(format!("rating-reason-{ix}")))
                            .role(Role::Button)
                            .aria_label(reason.clone())
                            .aria_selected(on)
                            .gap_1p5()
                            .h(px(32.))
                            .px_3()
                            .rounded_full()
                            .text_size(px(13.))
                            .bg(raised)
                            .bg(look::mix(raised, raised.blend(ink.opacity(0.07)), fade))
                            .when(on, |this| this.bg(ink).text_color(inverse))
                            .pressable(true)
                            .on_hover(listener)
                            .on_click(move |_, _, cx| {
                                state.update(cx, |state, cx| {
                                    state.picked = toggle_pick(&state.picked, ix, true);
                                    cx.notify();
                                })
                            })
                            .when(on, |this| {
                                this.child(Icon::new(CatalogIcon::Checkmark).size(px(14.)))
                            })
                            .child(reason.clone())
                    },
                );
                let send = {
                    let state = state.clone();
                    let note = note.clone();
                    let reasons = reasons.clone();
                    let on_detail = self.on_feedback_detail.clone();
                    let on_feedback = self.on_feedback.clone();
                    move |_: &isonomic_ui::ClickEvent, window: &mut Window, cx: &mut App| {
                        let (rating, picked) = {
                            let state = state.read(cx);
                            (state.rating, state.picked.clone())
                        };
                        let text = note.read(cx).value().trim().to_string();
                        let Some(rating) = rating.filter(|_| can_send(rating, &picked, &text))
                        else {
                            return;
                        };
                        let chips: Vec<SharedString> = picked
                            .iter()
                            .filter_map(|ix| reasons.get(*ix).cloned())
                            .collect();
                        let note_text = (!text.is_empty()).then(|| SharedString::from(text));
                        let detail = FeedbackDetail {
                            vote: rating_vote(rating),
                            reasons: chips.clone(),
                            note: note_text.clone(),
                            rating: Some(rating),
                        };
                        state.update(cx, |state, cx| {
                            state.sent = true;
                            state.undoable = true;
                            state._undo_ends = Some(cx.spawn(async move |this, cx| {
                                cx.background_executor().timer(UNDO_FOR).await;
                                this.update(cx, |state, cx| {
                                    state.undoable = false;
                                    cx.notify();
                                })
                                .ok();
                            }));
                            cx.notify();
                        });
                        if let Some(handler) = &on_feedback {
                            handler(
                                Some(detail.vote),
                                Some(super::state::joined_reason(&chips, note_text.as_ref())),
                                window,
                                cx,
                            );
                        }
                        if let Some(handler) = &on_detail {
                            handler(&detail, window, cx);
                        }
                    }
                };
                v_flex()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_medium()
                            .child("How was this answer?"),
                    )
                    .child(
                        div()
                            .id(child_id("rating-scale".into()))
                            .role(Role::RadioGroup)
                            .aria_label("Rating")
                            .mt_3()
                            .grid()
                            .grid_cols(5)
                            .gap(px(6.))
                            .children(points),
                    )
                    .child(
                        v_flex()
                            .gap_3()
                            .pt_3()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(quiet)
                                    .child("What stood out?"),
                            )
                            .child(
                                h_flex()
                                    .id(child_id("rating-reasons".into()))
                                    .role(Role::Group)
                                    .aria_label("Reasons")
                                    .flex_wrap()
                                    .gap_1p5()
                                    .children(chips),
                            )
                            .child(
                                div()
                                    .px_3()
                                    .py_2()
                                    .rounded(px(12.))
                                    .bg(look::ink::wash(cx))
                                    .child(
                                        Textarea::new(&note)
                                            .appearance(false)
                                            .aria_label("Add a note"),
                                    ),
                            )
                            .child(
                                h_flex().justify_end().child(
                                    Button::new(child_id("rating-send".into()))
                                        .primary()
                                        .h(px(32.))
                                        .px_4()
                                        .rounded(px(16.))
                                        .label("Send feedback")
                                        .disabled(!ready)
                                        .on_click(send),
                                ),
                            ),
                    )
                    .into_any_element()
            };

        shell(cx)
            .id(self.id.clone())
            .max_w(px(576.))
            .text_color(ink)
            .child(panel(cx).p_4().child(body))
            .refine_style(&self.style)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_and_five_count_as_good() {
        assert_eq!(rating_vote(5), Vote::Up);
        assert_eq!(rating_vote(4), Vote::Up);
        assert_eq!(rating_vote(3), Vote::Down);
        assert_eq!(rating_vote(1), Vote::Down);
    }

    #[test]
    fn a_rating_needs_a_point_and_something_said() {
        assert!(!can_send(None, &[0], "fine"));
        assert!(!can_send(Some(3), &[], "  "));
        assert!(can_send(Some(3), &[1], ""));
        assert!(can_send(Some(2), &[], "Missed the March figures"));
    }
}
