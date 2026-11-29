// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gallery story for the toast queue.

use crate::Story;
use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _, button::Button, h_flex, v_flex};
use isonomic_ui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Task, Window, div, px,
};
use isonomic_ui_extra::common::Tone;
use isonomic_ui_extra::toast_queue::{Toast, ToastEvent, ToastQueue};

/// Bookkeeping notices: an archived invoice you can undo, a paid invoice, a
/// failed bank sync that stays until closed. Rest the pointer on a notice
/// to keep it. Exporting the ledger shows a notice with a spinner that
/// settles into a done notice in place.
pub struct ToastQueueStory {
    queue: Entity<ToastQueue>,
    /// A folded queue, already holding a few notices.
    stacked: Entity<ToastQueue>,
    archived: usize,
    undone: usize,
    _events: Subscription,
    _export: Option<Task<()>>,
}

impl ToastQueueStory {
    /// Create the story view.
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let queue = cx.new(|_| ToastQueue::new());
            let events = cx.subscribe(&queue, |this: &mut Self, _, event: &ToastEvent, cx| {
                if let ToastEvent::Action(_) = event {
                    this.undone += 1;
                    cx.notify();
                }
            });
            let stacked = cx.new(|cx| {
                let mut stacked = ToastQueue::new().stacked(true);
                stacked.push(
                    Toast::new(Tone::Danger, "Payroll export failed")
                        .body("The March file is still open in another session."),
                    cx,
                );
                stacked.push(Toast::new(Tone::Info, "3 receipts matched"), cx);
                stacked.push(
                    Toast::new(Tone::Success, "Report shared with Finance")
                        .second_action("View")
                        .action("Undo"),
                    cx,
                );
                stacked
            });
            Self {
                queue,
                stacked,
                archived: 0,
                undone: 0,
                _events: events,
                _export: None,
            }
        })
    }

    fn push(&mut self, toast: Toast, cx: &mut Context<Self>) {
        self.queue.update(cx, |queue, cx| queue.push(toast, cx));
    }
}

impl Story for ToastQueueStory {
    fn title() -> &'static str {
        "Toast queue"
    }

    fn description() -> &'static str {
        "Short notices that stack in a corner, leave on their own, wait under the pointer, and can carry one action."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl Render for ToastQueueStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (line, quiet) = (theme.border, theme.muted_foreground);
        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("archive")
                            .small()
                            .outline()
                            .label("Archive an invoice")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.archived += 1;
                                let number = 2040 + this.archived;
                                this.push(
                                    Toast::new(Tone::Success, format!("INV-{number} archived"))
                                        .action("Undo"),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("paid")
                            .small()
                            .outline()
                            .label("Record a payment")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.push(
                                    Toast::new(Tone::Info, "Payment recorded")
                                        .body("$4,200.00 from Harbor Dental"),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("export")
                            .small()
                            .outline()
                            .label("Export the ledger")
                            .pressable(true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let id = this.queue.update(cx, |queue, cx| {
                                    queue.push(
                                        Toast::new(Tone::Info, "Exporting the ledger")
                                            .body("March, 1,240 lines")
                                            .loading(true),
                                        cx,
                                    )
                                });
                                let queue = this.queue.clone();
                                this._export = Some(cx.spawn(async move |_, cx| {
                                    cx.background_executor()
                                        .timer(std::time::Duration::from_millis(1_600))
                                        .await;
                                    queue.update(cx, |queue, cx| {
                                        queue.update(
                                            id,
                                            Toast::new(Tone::Success, "Ledger exported")
                                                .body("march-ledger.csv is ready"),
                                            cx,
                                        );
                                    });
                                }));
                            })),
                    )
                    .child(
                        Button::new("fail")
                            .small()
                            .outline()
                            .label("Fail a sync")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.push(
                                    Toast::new(Tone::Danger, "Bank sync failed").body(
                                        "The bank asked to sign in again. Reconnect in Settings.",
                                    ),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(div().text_xs().text_color(quiet).child(format!(
                "Undone {} of {} archives.",
                self.undone, self.archived
            )))
            .child(
                div()
                    .relative()
                    .w(px(560.))
                    .h(px(320.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(line)
                    .child(
                        div()
                            .absolute()
                            .bottom_3()
                            .right_3()
                            .child(self.queue.clone()),
                    ),
            )
            .child(div().text_xs().text_color(quiet).child(
                "Stacked: older notices fold behind the newest and open out under the pointer, \
                 which also keeps them all. Drag a notice sideways to close it.",
            ))
            .child(
                div()
                    .relative()
                    .w(px(560.))
                    .h(px(300.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(line)
                    .child(
                        div()
                            .absolute()
                            .bottom_3()
                            .right_3()
                            .child(self.stacked.clone()),
                    ),
            )
    }
}
