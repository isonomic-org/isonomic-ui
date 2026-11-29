// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The agent's composer: what a composer with modes draws. A shell holds a
//! row with the mode switch, what the mode does and the model, the queue of
//! messages waiting their turn, and a panel with the context tray as chips,
//! the field and a footer with the shortcuts or the working note, Stop and
//! Send.

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::TextRole as _;
use isonomic_ui::component::{
    ActiveTheme as _, Disableable as _, Icon, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::Textarea,
    kbd::Kbd,
    look,
    spinner::Spinner,
    tab::{Tab, TabBar},
    v_flex,
};
use isonomic_ui::{
    Animation, AnimationExt as _, AnyElement, Context, ElementId, InteractiveElement as _,
    IntoElement, ParentElement as _, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use super::tray::{BudgetLevel, budget_level, context_total, token_words};
use super::{PromptComposer, PromptComposerEvent, can_send};

/// What the tray's total says: what the context adds, against the budget
/// when there is one.
pub(super) fn total_words(used: u64, budget: Option<u64>) -> String {
    match budget {
        Some(budget) => format!("+ {} of {} tokens", token_words(used), token_words(budget)),
        None => format!("+ {} tokens", token_words(used)),
    }
}

/// The model after `current` in a list of `count`, round to the first.
pub(super) fn next_model(current: Option<usize>, count: usize) -> Option<usize> {
    (count > 0).then(|| current.map_or(0, |ix| (ix + 1) % count))
}

impl PromptComposer {
    pub(super) fn render_agent(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let text = self.field.read(cx).value();
        let over = self.over_limit(&text);
        let disabled = self.disabled;
        let busy = self.busy;
        let queueing = busy && self.queue_while_busy;
        let sendable = can_send(&text, &self.attachments, over) && !disabled && (!busy || queueing);
        let current = self.current_mode();
        let used = context_total(&self.context);
        let level = budget_level(used, self.token_budget);

        let theme = cx.theme();
        let ink = theme.foreground;
        let quiet = theme.muted_foreground;
        let accent = theme.info;
        let danger = theme.danger;
        let shell_fill = theme.muted;
        let panel_fill = theme.background;
        let raised = theme.popover;
        let mono = theme.mono_font_family.clone();

        // The suggestion menu rises over the composer, opened by typing, so
        // it shows at once.
        let menu = (self.query.is_some() && !self.suggestions.is_empty()).then(|| {
            let highlight = self.highlight;
            let trigger = self.query.map(|(trigger, _)| trigger);
            v_flex()
                .id("suggestions")
                .role(Role::ListBox)
                .aria_label(match trigger {
                    Some(super::SuggestTrigger::Slash) => "Commands",
                    _ => "Files",
                })
                .absolute()
                .left_0()
                .right_0()
                .bottom_full()
                .mb_2()
                .p(px(6.))
                .rounded(px(22.))
                .bg(raised)
                .shadow(look::surface::floating(cx))
                .max_h(px(260.))
                .overflow_y_scroll()
                .children(self.suggestions.iter().enumerate().map(|(ix, choice)| {
                    let on = ix == highlight;
                    h_flex()
                        .id(ElementId::Name(format!("suggestion-{ix}").into()))
                        .role(Role::ListBoxOption)
                        .aria_label(choice.menu_label())
                        .aria_selected(on)
                        .gap_3()
                        .px_3()
                        .py_2()
                        .rounded(px(12.))
                        .pressable(true)
                        .text_body()
                        .when(on, |this| this.bg(ink.opacity(0.07)))
                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                            if *hovered && this.highlight != ix {
                                this.highlight = ix;
                                cx.notify();
                            }
                        }))
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.accept(ix, window, cx)),
                        )
                        .child(div().min_w_0().truncate().font_family(mono.clone()).child(
                            match trigger {
                                Some(trigger) => format!("{}{}", trigger.mark(), choice.label),
                                None => choice.label.to_string(),
                            },
                        ))
                        .children(choice.note.clone().map(|note| {
                            div()
                                .ml_auto()
                                .flex_none()
                                .text_caption()
                                .text_color(quiet)
                                .child(note)
                        }))
                }))
        });

        // The mode switch, what the mode does, and the model, which a press
        // turns to the next one.
        let mode_ids: Vec<SharedString> = self.modes.iter().map(|mode| mode.id.clone()).collect();
        let hint = current.and_then(|ix| self.modes[ix].hint.clone());
        let model_at = self
            .model
            .as_ref()
            .and_then(|id| self.models.iter().position(|model| &model.id == id));
        let model = model_at.map(|ix| self.models[ix].clone());
        let next = next_model(model_at, self.models.len()).map(|ix| self.models[ix].id.clone());
        let top = h_flex()
            .gap_3()
            .px_1()
            .pt_0p5()
            .pb_2()
            .child(
                TabBar::new("composer-modes")
                    .segmented()
                    .small()
                    .flex_none()
                    .selected_index(current.unwrap_or(0))
                    .children(
                        self.modes
                            .iter()
                            .map(|mode| Tab::new().label(mode.label.clone()).disabled(disabled)),
                    )
                    .on_click(cx.listener(move |_, ix: &usize, _, cx| {
                        if let Some(id) = mode_ids.get(*ix) {
                            cx.emit(PromptComposerEvent::SelectMode(id.clone()));
                        }
                    })),
            )
            .children(hint.map(|hint| {
                div()
                    .min_w_0()
                    .truncate()
                    .text_caption()
                    .text_color(quiet)
                    .child(hint)
                    .with_animation(
                        ElementId::Name(format!("mode-hint-{}", current.unwrap_or(0)).into()),
                        Animation::new(std::time::Duration::from_millis(200))
                            .with_easing(|t| 1. - (1. - t).powi(3)),
                        |this, delta| this.opacity(delta).mt(px(4. * (1. - delta))),
                    )
            }))
            .children(model.map(|model| {
                Button::new("composer-model")
                    .ghost()
                    .xsmall()
                    .ml_auto()
                    .flex_none()
                    .disabled(disabled)
                    .font_family(mono.clone())
                    .text_color(quiet)
                    .child(
                        h_flex()
                            .gap_1()
                            .child(model.id.clone())
                            .child(Icon::new(CatalogIcon::Repeat).size(px(12.))),
                    )
                    .tooltip(match &model.note {
                        Some(note) => format!("{} \u{2014} {note}", model.label),
                        None => model.label.to_string(),
                    })
                    .accessibility_label(format!("Model: {}. Switch model", model.label))
                    .on_click(cx.listener({
                        let next = next.clone();
                        move |_, _, _, cx| {
                            if let Some(id) = next.clone() {
                                cx.emit(PromptComposerEvent::SelectModel(id));
                            }
                        }
                    }))
            }));

        let count = self.queue.len();
        let queue = (count > 0).then(|| {
            v_flex()
                .id("composer-queue")
                .role(Role::List)
                .aria_label("Queued messages")
                .child(
                    div()
                        .px(px(10.))
                        .pb_1()
                        .text_caption()
                        .text_color(quiet)
                        .child(format!("Queued \u{b7} {count}")),
                )
                .child(
                    v_flex()
                        .mb_1p5()
                        .gap_1()
                        .children(self.queue.iter().enumerate().map(|(ix, queued)| {
                            let now = queued.id.clone();
                            let drop = queued.id.clone();
                            let edit = queued.id.clone();
                            h_flex()
                                .id(ElementId::Name(format!("queued-{}", queued.id).into()))
                                .role(Role::ListItem)
                                .aria_label(format!("Queued {}: {}", ix + 1, queued.text))
                                .gap_2()
                                .py_1p5()
                                .pl_3()
                                .pr_1()
                                .rounded(px(12.))
                                .bg(ink.opacity(0.04))
                                .text_body()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .child(queued.text.clone()),
                                )
                                .child(
                                    Button::new(ElementId::Name(
                                        format!("edit-queued-{}", queued.id).into(),
                                    ))
                                    .ghost()
                                    .xsmall()
                                    .size(px(24.))
                                    .icon(IconName::Replace)
                                    .tooltip("Edit")
                                    .accessibility_label(format!(
                                        "Edit queued message: {}",
                                        queued.text
                                    ))
                                    .on_click(cx.listener(
                                        move |_, _, _, cx| {
                                            cx.emit(PromptComposerEvent::EditQueued(edit.clone()))
                                        },
                                    )),
                                )
                                .child(
                                    Button::new(ElementId::Name(
                                        format!("send-queued-{}", queued.id).into(),
                                    ))
                                    .ghost()
                                    .xsmall()
                                    .size(px(24.))
                                    .icon(IconName::ArrowUp)
                                    .tooltip("Send now")
                                    .accessibility_label(format!(
                                        "Send queued message now: {}",
                                        queued.text
                                    ))
                                    .on_click(cx.listener(
                                        move |_, _, _, cx| {
                                            cx.emit(PromptComposerEvent::SendQueuedNow(now.clone()))
                                        },
                                    )),
                                )
                                .child(
                                    Button::new(ElementId::Name(
                                        format!("remove-queued-{}", queued.id).into(),
                                    ))
                                    .ghost()
                                    .xsmall()
                                    .size(px(24.))
                                    .icon(IconName::Close)
                                    .accessibility_label(format!(
                                        "Remove queued message: {}",
                                        queued.text
                                    ))
                                    .on_click(cx.listener(
                                        move |_, _, _, cx| {
                                            cx.emit(PromptComposerEvent::RemoveQueued(drop.clone()))
                                        },
                                    )),
                                )
                                .with_animation(
                                    ElementId::Name(format!("queued-in-{}", queued.id).into()),
                                    Animation::new(std::time::Duration::from_millis(200))
                                        .with_easing(|t| 1. - (1. - t).powi(3)),
                                    |this, delta| this.opacity(delta),
                                )
                        })),
                )
        });

        // The context tray: a chip per item, then Add, then the total.
        let total_ink = match level {
            BudgetLevel::Fine => quiet,
            BudgetLevel::Near => theme.warning,
            BudgetLevel::Over => danger,
        };
        let show_tray = self.attach || !self.context.is_empty();
        let tray = show_tray.then(|| {
            h_flex()
                .id("context-tray")
                .role(Role::List)
                .aria_label("Context")
                .flex_wrap()
                .items_center()
                .gap_1p5()
                .px_3()
                .pt_3()
                .children(self.context.iter().map(|item| {
                    let id = item.id.clone();
                    h_flex()
                        .id(ElementId::Name(format!("context-{}", item.id).into()))
                        .role(Role::ListItem)
                        .aria_label(format!(
                            "{}, {} tokens{}",
                            item.name,
                            token_words(item.tokens),
                            if item.pinned { ", kept" } else { "" }
                        ))
                        .h(px(28.))
                        .gap_1p5()
                        .pl_2()
                        .pr(px(if item.pinned { 8. } else { 2. }))
                        .rounded(px(8.))
                        .bg(ink.opacity(0.05))
                        .text_caption()
                        .child(
                            Icon::new(CatalogIcon::Document)
                                .size(px(14.))
                                .text_color(quiet),
                        )
                        .child(
                            div()
                                .max_w(px(176.))
                                .truncate()
                                .font_family(mono.clone())
                                .child(item.name.clone()),
                        )
                        .child(div().text_color(quiet).child(token_words(item.tokens)))
                        .when(!item.pinned, |this| {
                            this.child(
                                Button::new(ElementId::Name(
                                    format!("remove-context-{}", item.id).into(),
                                ))
                                .ghost()
                                .xsmall()
                                .size(px(24.))
                                .icon(IconName::Close)
                                .disabled(disabled)
                                .accessibility_label(format!("Remove {}", item.name))
                                .on_click(cx.listener(
                                    move |_, _, _, cx| {
                                        cx.emit(PromptComposerEvent::RemoveContext(id.clone()))
                                    },
                                )),
                            )
                        })
                }))
                .when(self.attach, |this| {
                    this.child(
                        Button::new("add-context")
                            .ghost()
                            .xsmall()
                            .h(px(28.))
                            .px_2()
                            .text_color(quiet)
                            .disabled(disabled)
                            .icon(Icon::new(CatalogIcon::Attachment))
                            .label(if self.context.is_empty() {
                                "Add context"
                            } else {
                                "Add"
                            })
                            .on_click(cx.listener(|_, _, _, cx| {
                                cx.emit(PromptComposerEvent::Attach(super::AttachKind::Files))
                            })),
                    )
                })
                .when(used > 0, |this| {
                    this.child(
                        div()
                            .ml_auto()
                            .font_family(mono.clone())
                            .text_caption()
                            .text_color(total_ink)
                            .child(total_words(used, self.token_budget)),
                    )
                })
        });

        let footer_note = if busy {
            h_flex()
                .gap_1p5()
                .child(Spinner::new().xsmall().color(accent))
                .child("Working \u{b7} new messages queue")
                .into_any_element()
        } else {
            h_flex()
                .gap_1p5()
                .child(Icon::new(CatalogIcon::At).size(px(12.)).flex_none())
                .child("files \u{b7} / commands")
                .into_any_element()
        };
        let stop = busy.then(|| {
            Button::new("stop")
                .ghost()
                .small()
                .px_3()
                .text_color(danger)
                .label("Stop")
                .tooltip("Stop  Esc")
                .accessibility_label("Stop the agent")
                .on_click(cx.listener(|_, _, _, cx| cx.emit(PromptComposerEvent::Stop)))
        });
        let send_label = if busy { "Queue" } else { "Send" };
        let send = Button::new(if busy { "queue" } else { "send" })
            .primary()
            .small()
            .gap_2()
            .disabled(!sendable)
            .label(send_label)
            .accessibility_label(if busy { "Queue this message" } else { "Send" })
            .child(
                Kbd::text("\u{21b5}", "Enter")
                    .appearance(false)
                    .opacity(0.8),
            )
            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)));

        let placeholder_busy = busy;
        let field = div()
            .px_2()
            .pt(px(10.))
            .pb(px(2.))
            .min_h(px(64.))
            .text_size(px(14.))
            .line_height(px(24.))
            .child(
                Textarea::new(&self.field)
                    .appearance(false)
                    .disabled(disabled || self.readonly)
                    .aria_label(if placeholder_busy {
                        "Message, runs when the agent is done"
                    } else {
                        "Message"
                    }),
            );

        let _ = window;
        v_flex()
            .relative()
            .w_full()
            .p(px(6.))
            .rounded(px(22.))
            .bg(shell_fill)
            .child(top)
            .children(queue)
            .child(
                v_flex()
                    .relative()
                    .rounded(px(16.))
                    .bg(panel_fill)
                    .children(tray)
                    .child(field)
                    .child(
                        h_flex()
                            .gap_2()
                            .pl_4()
                            .pr_2()
                            .pb_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_caption()
                                    .text_color(quiet)
                                    .child(footer_note),
                            )
                            .children(stop)
                            .child(send),
                    ),
            )
            .child(
                div()
                    .id("composer-status")
                    .role(Role::Status)
                    .aria_label(if busy {
                        match count {
                            0 => "Agent is working".to_string(),
                            n => format!("Agent is working, {n} queued"),
                        }
                    } else {
                        String::new()
                    })
                    .size_0()
                    .overflow_hidden(),
            )
            .children(menu)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_total_says_what_the_context_adds() {
        assert_eq!(total_words(12_400, None), "+ 12k tokens");
        assert_eq!(total_words(820, Some(32_000)), "+ 820 of 32k tokens");
    }

    #[test]
    fn the_model_button_turns_to_the_next_model() {
        assert_eq!(next_model(Some(0), 3), Some(1));
        assert_eq!(next_model(Some(2), 3), Some(0));
        assert_eq!(next_model(None, 3), Some(0));
        assert_eq!(next_model(None, 0), None);
    }
}
