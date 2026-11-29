// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing the bar: the actions, the version switcher and map, the
//! feedback row and its thank-you.

use isonomic_ui::assets::IconName as CatalogIcon;

use super::frame::FrameState;
use super::state::*;
use super::*;

/// Four bars that bounce while the message is read aloud.
fn equalizer(color: Hsla, still: bool) -> impl IntoElement {
    h_flex()
        .items_end()
        .gap(px(2.))
        .h(px(12.))
        .children((0..4usize).map(|bar| {
            let phase = bar as f32 * 0.23;
            let base = div().w(px(2.)).rounded(px(1.)).bg(color);
            if still {
                return base.h(px(5. + (bar % 2) as f32 * 4.)).into_any_element();
            }
            base.with_animation(
                ("bar", bar),
                Animation::new(Duration::from_millis(900)).repeat(),
                move |this, time| {
                    let wave = ((time + phase) * TAU).sin() * 0.5 + 0.5;
                    this.h(px(3. + 9. * wave))
                },
            )
            .into_any_element()
        }))
}

impl RenderOnce for MessageActionBar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.detailed_rating {
            return self.rating_card(window, cx);
        }
        let message = self.message.take();
        let framed = message.is_some();
        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let accent = theme.info;
        let still = cx.reduce_motion();

        let count = self.versions.max(1);
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| BarState::default());
        let other = window.use_keyed_state((self.id.clone(), "other"), cx, |window, cx| {
            InputState::new(window, cx).placeholder("Tell us more")
        });
        let undoable = state.read(cx).undoable;
        let (kept, votes, row_open, row_vote, picked, thanked, kept_playing) =
            state.update(cx, |state, cx| {
                if !state.seeded {
                    state.seeded = true;
                    state.known_versions = count;
                    state.version = self.default_version.unwrap_or(count - 1);
                }
                state.version = settle_version(state.version, state.known_versions, count);
                state.known_versions = count;
                if state.map_focus.is_none() {
                    state.map_focus = Some(cx.focus_handle().tab_stop(true));
                }
                (
                    state.version,
                    state.votes.clone(),
                    state.row_open,
                    state.row_vote,
                    state.picked.clone(),
                    state.thanked,
                    state.playing,
                )
            });
        let version = self.version.unwrap_or(kept).min(count - 1);
        // Tell which way the shown version moved since the last draw, so the
        // switcher's number slides in from that side.
        let (direction, swaps, map_focus) = state.update(cx, |state, _| {
            if let Some(shown) = state.shown
                && shown != version
            {
                state.direction = swap_direction(shown, version);
                state.swaps += 1;
            }
            state.shown = Some(version);
            (
                state.direction,
                state.swaps,
                state.map_focus.clone().expect("set above"),
            )
        });
        let hovered = state.read(cx).hovered;
        let lit_fade = look::hover_fade((self.id.clone(), "lit"), hovered, window, cx);
        let vote = votes
            .iter()
            .find(|(voted, _)| *voted == version)
            .map(|(_, vote)| *vote);
        let playing = self.speaking.unwrap_or(kept_playing);
        // The row asks about the vote that opened it, with that vote's chips.
        let row_reasons: Vec<SharedString> = if row_vote == Some(Vote::Up) {
            self.up_reasons.clone()
        } else {
            self.reasons.clone()
        };
        let something_else = row_reasons.len();
        let note_open = self.note || picked.contains(&something_else);
        let lit = !self.quiet || self.regenerating || playing || row_open;

        let go = |to: usize| {
            let state = state.clone();
            let on_version_change = self.on_version_change.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.version = to;
                    state.row_open = false;
                    cx.notify();
                });
                if let Some(handler) = &on_version_change {
                    handler(to, window, cx);
                }
            }
        };
        let has_up_reasons = !self.up_reasons.is_empty();
        let thank_on_vote = self.thank_on_vote;
        let keep_thanks = self.keep_thanks;
        let cast = |pressed: Vote| {
            let state = state.clone();
            let on_feedback = self.on_feedback.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                let next = vote_after(vote, pressed);
                state.update(cx, |state, cx| {
                    state.votes.retain(|(voted, _)| *voted != version);
                    state.votes.extend(next.map(|next| (version, next)));
                    // A vote down asks what was off, and a vote up what was
                    // good when there are reasons for it; otherwise a vote
                    // can say thanks at once.
                    let asks = match next {
                        Some(Vote::Down) => true,
                        Some(Vote::Up) => has_up_reasons,
                        None => false,
                    };
                    state.row_open = asks || (next.is_some() && thank_on_vote);
                    state.row_vote = next;
                    state.picked.clear();
                    state.thanked = !asks && next.is_some() && thank_on_vote;
                    state._close_row = None;
                    if state.thanked && !keep_thanks {
                        state._close_row = Some(fold_later(cx));
                    }
                    cx.notify();
                });
                if let Some(handler) = &on_feedback {
                    handler(next, None, window, cx);
                }
            }
        };
        let close_row = {
            let state = state.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.row_open = false;
                    cx.notify();
                })
            }
        };
        let send: Handler = {
            let state = state.clone();
            let other = other.clone();
            let reasons = row_reasons.clone();
            let picked = picked.clone();
            let on_feedback = self.on_feedback.clone();
            let on_detail = self.on_feedback_detail.clone();
            let vote = row_vote.unwrap_or(Vote::Down);
            let offers_undo = self.on_undo.is_some();
            Rc::new(move |window, cx| {
                let note = if note_open {
                    other.read(cx).value().to_string()
                } else {
                    String::new()
                };
                let Some((chips, note)) = gather(&reasons, &picked, &note) else {
                    return;
                };
                other.update(cx, |input, cx| input.set_value("", window, cx));
                state.update(cx, |state, cx| {
                    state.thanked = true;
                    state.undoable = offers_undo;
                    state._close_row = if offers_undo {
                        Some(undo_later(cx, keep_thanks))
                    } else {
                        (!keep_thanks).then(|| fold_later(cx))
                    };
                    cx.notify();
                });
                if let Some(handler) = &on_feedback {
                    handler(
                        Some(vote),
                        Some(joined_reason(&chips, note.as_ref())),
                        window,
                        cx,
                    );
                }
                if let Some(handler) = &on_detail {
                    handler(
                        &FeedbackDetail {
                            vote,
                            reasons: chips,
                            note,
                            rating: None,
                        },
                        window,
                        cx,
                    );
                }
            })
        };
        let toggle_speak = {
            let state = state.clone();
            let on_speak = self.on_speak.clone();
            let controlled = self.speaking.is_some();
            let duration = self
                .speak_duration
                .unwrap_or_else(|| speak_duration(&self.text));
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                let next = !playing;
                if !controlled {
                    let on_speak = on_speak.clone();
                    state.update(cx, |state, cx| {
                        state.playing = next;
                        // Left to itself, reading stops when the text is through.
                        state._stop_playing = next.then(|| {
                            cx.spawn_in(window, async move |this, cx| {
                                cx.background_executor().timer(duration).await;
                                cx.update(|window, cx| {
                                    let Some(this) = this.upgrade() else {
                                        return;
                                    };
                                    this.update(cx, |state: &mut BarState, cx| {
                                        state.playing = false;
                                        cx.notify();
                                    });
                                    if let Some(handler) = &on_speak {
                                        handler(false, window, cx);
                                    }
                                })
                                .ok();
                            })
                        });
                        cx.notify();
                    });
                }
                if let Some(handler) = &on_speak {
                    handler(next, window, cx);
                }
            }
        };

        let size = self.button_size;
        let icon_size = self.icon_size;
        let labels = self.labels.clone();
        let words = move |which: MessageActionLabel| -> SharedString {
            labels
                .iter()
                .find(|(label, _)| *label == which)
                .map(|(_, words)| words.clone())
                .unwrap_or_else(|| which.default_words().into())
        };
        // The switcher between the versions of the answer.
        let pager_quiet = self.pager_quiet;
        let arrow = move |name: IconName| {
            let icon = Icon::new(name);
            if pager_quiet {
                icon.text_color(quiet)
            } else {
                icon
            }
        };
        let arrow_size = if pager_quiet {
            Some(Size::Size(px(12.)))
        } else {
            icon_size
        };
        let pager = (count > 1 && self.actions.contains(&MessageAction::Regenerate)).then(|| {
            h_flex()
                // Framed, the switcher sits in a quiet rounded track.
                .when(framed, |this| {
                    this.p(px(2.)).rounded_full().bg(ink.opacity(0.05))
                })
                .child(
                    Button::new((self.id.clone(), "previous"))
                        .ghost()
                        .with_size(size)
                        .when_some(arrow_size, |this, icon| this.icon_size(icon))
                        .icon(arrow(IconName::ChevronLeft))
                        .disabled(version == 0)
                        .accessibility_label(words(MessageActionLabel::PreviousVersion))
                        .tooltip(words(MessageActionLabel::PreviousVersion))
                        .on_click(go(version.saturating_sub(1))),
                )
                .child(swap_in(
                    (self.id.clone(), SharedString::from(format!("swap-{swaps}"))),
                    direction,
                    still,
                    div()
                        .px_0p5()
                        .text_caption()
                        .text_color(quiet)
                        .child(format!("{} / {count}", version + 1)),
                ))
                .child(
                    Button::new((self.id.clone(), "next"))
                        .ghost()
                        .with_size(size)
                        .when_some(arrow_size, |this, icon| this.icon_size(icon))
                        .icon(arrow(IconName::ChevronRight))
                        .disabled(version + 1 >= count)
                        .accessibility_label(words(MessageActionLabel::NextVersion))
                        .tooltip(words(MessageActionLabel::NextVersion))
                        .on_click(go((version + 1).min(count - 1))),
                )
                .when(self.branch_map && !framed, |this| {
                    let label = |n: usize| self.branch_labels.get(n).map(|label| label.as_ref());
                    let slots = branches::map_slots(count, version, branches::MAP_SLOTS);
                    let step = {
                        let state = state.clone();
                        let on_version_change = self.on_version_change.clone();
                        move |event: &isonomic_ui::KeyDownEvent,
                              window: &mut Window,
                              cx: &mut App| {
                            if event.keystroke.modifiers.modified() {
                                return;
                            }
                            let Some(to) = branches::map_step(version, count, &event.keystroke.key)
                            else {
                                return;
                            };
                            cx.stop_propagation();
                            if to == version {
                                return;
                            }
                            state.update(cx, |state, cx| {
                                state.version = to;
                                state.row_open = false;
                                cx.notify();
                            });
                            if let Some(handler) = &on_version_change {
                                handler(to, window, cx);
                            }
                        }
                    };
                    this.child(
                        h_flex()
                            .id((self.id.clone(), "branch-map"))
                            .track_focus(&map_focus)
                            .role(Role::Group)
                            .aria_label(branches::map_words(version, count, label(version)))
                            .on_key_down(step)
                            .ml_1()
                            .px_1()
                            .h(px(16.))
                            .gap(px(3.))
                            .rounded(px(4.))
                            .focus_visible(|style| style.border_1().border_color(accent))
                            .children(slots.into_iter().map(|slot| match slot {
                                branches::Slot::Gap => branches::gap_mark(quiet.opacity(0.6)),
                                branches::Slot::Version(n) => {
                                    let current = n == version;
                                    let words = branches::dot_words(n, label(n), current);
                                    div()
                                        .id((
                                            self.id.clone(),
                                            SharedString::from(format!("branch-{n}")),
                                        ))
                                        .role(Role::Button)
                                        .aria_label(words)
                                        .flex()
                                        .items_center()
                                        .h(px(12.))
                                        .cursor_pointer()
                                        .on_click(go(n))
                                        .child(
                                            div()
                                                .w(px(branches::dot_width(current)))
                                                .h(px(6.))
                                                .rounded_full()
                                                .bg(if current {
                                                    accent
                                                } else {
                                                    quiet.opacity(0.45)
                                                }),
                                        )
                                        .into_any_element()
                                }
                            })),
                    )
                })
        });
        // Framed, the switcher leads the footer on its own, before the
        // version's name; with the branch map it is not needed.
        let (framed_pager, pager) = if framed {
            (pager.filter(|_| !self.branch_map), None)
        } else {
            (None, pager)
        };
        let (pager_first, mut pager_after) = if self.pager_first {
            (pager, None)
        } else {
            (None, pager)
        };

        let mut bar = h_flex().gap_0p5().children(pager_first);
        for action in &self.actions {
            bar = match action {
                MessageAction::Copy => bar.child(
                    Clipboard::new((self.id.clone(), "copy"))
                        .value(self.text.clone())
                        .with_size(size)
                        .when_some(icon_size, |this, icon| this.icon_size(icon))
                        .tooltip(words(MessageActionLabel::Copy))
                        .when_some(self.on_copy.clone(), |this, on_copy| {
                            this.on_copied(move |_, window, cx| on_copy(window, cx))
                        }),
                ),
                MessageAction::Regenerate => bar
                    .child(
                        Button::new((self.id.clone(), "regenerate"))
                            .ghost()
                            .with_size(size)
                            .when_some(icon_size, |this, icon| this.icon_size(icon))
                            .icon(IconName::RefreshCw)
                            .loading(self.regenerating)
                            .accessibility_label(words(MessageActionLabel::Regenerate))
                            .tooltip(words(MessageActionLabel::Regenerate))
                            .on_click({
                                let on_regenerate = self.on_regenerate.clone();
                                move |_, window, cx| {
                                    if let Some(handler) = &on_regenerate {
                                        handler(window, cx);
                                    }
                                }
                            }),
                    )
                    .children(pager_after.take()),
                MessageAction::Feedback => bar
                    .child(
                        Button::new((self.id.clone(), "up"))
                            .ghost()
                            .with_size(size)
                            .when_some(icon_size, |this, icon| this.icon_size(icon))
                            .icon(IconName::ThumbsUp)
                            .selected(vote == Some(Vote::Up))
                            .accessibility_label(words(MessageActionLabel::GoodAnswer))
                            .tooltip(words(MessageActionLabel::GoodAnswer))
                            .on_click(cast(Vote::Up)),
                    )
                    .child(
                        Button::new((self.id.clone(), "down"))
                            .ghost()
                            .with_size(size)
                            .when_some(icon_size, |this, icon| this.icon_size(icon))
                            .icon(IconName::ThumbsDown)
                            .selected(vote == Some(Vote::Down))
                            .accessibility_label(words(MessageActionLabel::PoorAnswer))
                            .tooltip(words(MessageActionLabel::PoorAnswer))
                            .on_click(cast(Vote::Down)),
                    ),
                MessageAction::ReadAloud => {
                    let label = words(if playing {
                        MessageActionLabel::StopReading
                    } else {
                        MessageActionLabel::ReadAloud
                    });
                    let button = Button::new((self.id.clone(), "read-aloud"))
                        .ghost()
                        .with_size(size)
                        .when_some(icon_size, |this, icon| this.icon_size(icon))
                        .selected(playing)
                        .accessibility_label(label.clone())
                        .tooltip(label)
                        .on_click(toggle_speak.clone());
                    bar.child(if playing {
                        button.child(equalizer(accent, still))
                    } else {
                        button.icon(IconName::Play)
                    })
                }
            };
        }

        let typed = if note_open {
            other.read(cx).value().to_string()
        } else {
            String::new()
        };
        let can_send = gather(&row_reasons, &picked, &typed).is_some();
        let multi = self.multi_reason;
        let pick = |ix: usize| {
            let state = state.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.picked = toggle_pick(&state.picked, ix, multi);
                    cx.notify();
                })
            }
        };
        let thanks_words = self
            .thanks
            .clone()
            .unwrap_or_else(|| "Thanks, that helps.".into());
        let question = if row_vote == Some(Vote::Up) {
            "What was good?"
        } else {
            "What was off?"
        };
        let row = row_open.then(|| {
            // With a note always on offer, "Something else" is not needed.
            let labels: Vec<SharedString> = if self.note {
                row_reasons.clone()
            } else {
                row_reasons
                    .iter()
                    .cloned()
                    .chain([SharedString::from("Something else")])
                    .collect()
            };
            v_flex()
                .gap_2()
                .pt_2()
                .on_key_down({
                    let send = send.clone();
                    let close_row = close_row.clone();
                    let other = other.clone();
                    move |event, window, cx| match event.keystroke.key.as_str() {
                        "escape" => {
                            close_row(&ClickEvent::default(), window, cx);
                            cx.stop_propagation();
                        }
                        "enter" if other.read(cx).focus_handle(cx).is_focused(window) => {
                            send(window, cx);
                            cx.stop_propagation();
                        }
                        _ => {}
                    }
                })
                .child(
                    h_flex()
                        .justify_between()
                        .child(if thanked {
                            let line = h_flex()
                                .gap_1p5()
                                .font_medium()
                                .child(Icon::new(IconName::CircleCheck).small().text_color(accent))
                                .child(thanks_words.clone())
                                .when(undoable, |this| {
                                    let state = state.clone();
                                    let on_undo = self.on_undo.clone();
                                    this.child(
                                        Button::new((self.id.clone(), "undo"))
                                            .ghost()
                                            .xsmall()
                                            .icon(Icon::new(CatalogIcon::Undo))
                                            .label("Undo")
                                            .on_click(move |_, window, cx| {
                                                state.update(cx, |state, cx| {
                                                    state.thanked = false;
                                                    state.undoable = false;
                                                    state.row_open = true;
                                                    state._close_row = None;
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
                                    (self.id.clone(), "thanks"),
                                    Animation::new(Duration::from_millis(220)),
                                    |this, delta| this.opacity(delta),
                                )
                                .into_any_element()
                            }
                        } else {
                            div().font_medium().child(question).into_any_element()
                        })
                        .child(
                            Button::new((self.id.clone(), "close-row"))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Close)
                                .accessibility_label("Close")
                                .tooltip("Close")
                                .on_click(close_row),
                        ),
                )
                .when(!thanked, |this| {
                    this.child(h_flex().flex_wrap().gap_1p5().children(
                        labels.into_iter().enumerate().map(|(ix, label)| {
                            Button::new((
                                self.id.clone(),
                                SharedString::from(format!("reason-{ix}")),
                            ))
                            .outline()
                            .xsmall()
                            .label(label)
                            .selected(picked.contains(&ix))
                            .on_click(pick(ix))
                        }),
                    ))
                    .when(note_open, |this| this.child(Input::new(&other).small()))
                    .child(
                        h_flex().justify_end().child(
                            Button::new((self.id.clone(), "send"))
                                .primary()
                                .small()
                                .label("Send")
                                .disabled(!can_send)
                                .on_click(move |_, window, cx| send(window, cx)),
                        ),
                    )
                })
        });

        let body = v_flex()
            .id(self.id.clone())
            .text_color(ink)
            .text_body()
            .line_height(relative(1.45))
            .child(
                bar.id((self.id.clone(), "actions"))
                    .on_hover({
                        let state = state.clone();
                        move |over, _, cx| {
                            state.update(cx, |state, cx| {
                                if state.hovered != *over {
                                    state.hovered = *over;
                                    cx.notify();
                                }
                            })
                        }
                    })
                    .when(!lit, |this| {
                        // Pointing at the bar fades it up; the message's own
                        // hover group still lights it as before.
                        this.opacity(0.55 + 0.45 * lit_fade)
                            .when_some(self.hover_group.clone(), |this, group| {
                                this.group_hover(group, |this| this.opacity(1.))
                            })
                    }),
            )
            .children(row);
        match message {
            Some(message) => self.frame(
                message,
                framed_pager.map(|pager| pager.into_any_element()),
                body.into_any_element(),
                FrameState {
                    version,
                    count,
                    direction,
                    swaps,
                    map_focus,
                    bar_state: state,
                },
                window,
                cx,
            ),
            None => body.refine_style(&self.style).into_any_element(),
        }
    }
}
