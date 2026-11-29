// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The card's tone rewrite layout: the quoted text with the instructions
//! field and its pills, the tone pad, the streamed result and next steps.

use isonomic_ui::assets::IconName as CatalogIcon;
use isonomic_ui::base::{Easing, MotionReveal, PressableExt as _, transition};
use isonomic_ui::component::menu::PopupMenuItem;
use isonomic_ui::component::{clipboard::Clipboard, look, menu::DropdownMenu as _};
use isonomic_ui::{AnyElement, ElementId, Hsla, fill, size, white};

use super::*;
use crate::common::{ease_out, over, panel, shell};

/// Gap between the pad's dots.
const DOT_STEP: f32 = 14.;
/// The pad's height.
const PAD_HEIGHT: f32 = 144.;

/// About how many words a rewrite of `words` comes out at for a length.
pub fn estimate_words(words: usize, length: RewriteLength) -> usize {
    let factor = match length {
        RewriteLength::Shorter => 0.6,
        RewriteLength::Same => 1.,
        RewriteLength::Longer => 1.5,
    };
    ((words as f32 * factor).round() as usize).max(1)
}

/// How full the result's bar is: the share of the estimate written so far,
/// held short of the end until the rewrite is done.
pub fn result_fill(written: usize, estimate: usize, done: bool) -> f32 {
    if done {
        1.
    } else {
        (written as f32 / estimate.max(1) as f32).min(0.96)
    }
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

fn glide_curve() -> Easing {
    Easing::cubic_bezier(0.77, 0., 0.175, 1.).expect("static curve is valid")
}

/// A round 32px button with the quiet wash.
fn quiet_round(id: &'static str, icon: impl Into<Icon>, label: &'static str, cx: &App) -> Button {
    Button::new(id)
        .ghost()
        .icon(icon.into().size(px(14.)))
        .size(px(32.))
        .rounded_full()
        .bg(cx.theme().foreground.opacity(0.06))
        .tooltip(label)
        .accessibility_label(label)
}

impl WritingAssistantCard {
    fn pill_select(
        &self,
        id: &'static str,
        icon: Option<Icon>,
        name: &'static str,
        options: Vec<SharedString>,
        current: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let ink = cx.theme().foreground;
        let quiet = cx.theme().muted_foreground;
        let brand = cx.theme().table_active_border;
        let picked = options.get(current).cloned().unwrap_or_default();
        let entity = cx.entity().downgrade();
        Button::new(id)
            .ghost()
            .h(px(32.))
            .pl(px(if icon.is_some() { 10. } else { 12. }))
            .pr(px(10.))
            .rounded_full()
            .bg(ink.opacity(0.06))
            .accessibility_label(format!("{name}: {picked}"))
            .child(
                h_flex()
                    .gap(px(6.))
                    .max_w(px(160.))
                    .text_body()
                    .font_weight(isonomic_ui::FontWeight::MEDIUM)
                    .text_color(ink)
                    .children(icon.map(|icon| div().text_color(brand).child(icon.size(px(14.)))))
                    .child(div().min_w_0().truncate().child(picked))
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(12.))
                            .text_color(quiet),
                    ),
            )
            .dropdown_menu(move |mut menu, _, _| {
                for (ix, option) in options.iter().enumerate() {
                    let entity = entity.clone();
                    menu = menu.item(
                        PopupMenuItem::new(option.clone())
                            .checked(ix == current)
                            .on_click(move |_, _, cx| {
                                entity
                                    .update(cx, |this, cx| {
                                        if let Some(tone) = &mut this.tone {
                                            if id == "tone-model" {
                                                tone.model = ix.min(tone.models.len() - 1);
                                            } else {
                                                tone.length = RewriteLength::EVERY[ix.min(2)];
                                            }
                                        }
                                        cx.notify();
                                    })
                                    .ok();
                            }),
                    );
                }
                menu.min_w(px(208.))
            })
    }

    fn render_pad(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(tone) = &self.tone else {
            return div().into_any_element();
        };
        let ink = cx.theme().foreground;
        let quiet = cx.theme().muted_foreground;
        let brand = cx.theme().table_active_border;
        let focused = tone.pad_focus.is_focused(window);
        let dragging = tone.dragging;
        let glide = over(if tone.glide { 260 } else { 0 }, glide_curve());
        let at = tone.tone;
        let focus = tone.pad_focus.clone();
        let pad = tone.pad.clone();
        let x = transition(
            "tone-pad-x",
            (at.formality + 1.) / 2.,
            glide.clone(),
            window,
            cx,
        );
        let y = transition("tone-pad-y", (1. - at.warmth) / 2., glide, window, cx);
        let halo = transition(
            "tone-pad-halo",
            if focused {
                0.3_f32
            } else if dragging {
                0.25
            } else {
                0.15
            },
            over(150, ease_out()),
            window,
            cx,
        );
        let knob = transition(
            "tone-pad-knob",
            if dragging { 1.1_f32 } else { 1. },
            over(150, ease_out()),
            window,
            cx,
        );
        let backdrop = canvas(
            move |bounds, _, _| pad.set(Some(bounds)),
            move |bounds, _, window, _| paint_pad(bounds, (x, y), ink, brand, window),
        )
        .absolute()
        .inset_0();
        let label = |text: &'static str| {
            div()
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(quiet)
                .child(text)
        };
        let inner = 18. * knob;
        div()
            .id("tone-pad")
            .track_focus(&focus)
            .relative()
            .w_full()
            .h(px(PAD_HEIGHT))
            .rounded(px(12.))
            .bg(ink.opacity(0.04))
            .overflow_hidden()
            .cursor_crosshair()
            .role(Role::Slider)
            .aria_label(format!(
                "Tone, {}. Arrows move it, Shift for small steps, Home recentres",
                tone_words(at)
            ))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if let Some(tone) = &mut this.tone {
                        tone.dragging = true;
                        tone.glide = true;
                        tone.pad_focus.focus(window, cx);
                    }
                    this.set_tone_from(event.position, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let Some(tone) = &mut this.tone else { return };
                if tone.dragging && event.pressed_button == Some(MouseButton::Left) {
                    tone.glide = false;
                    this.set_tone_from(event.position, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    if let Some(tone) = &mut this.tone {
                        tone.dragging = false;
                    }
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let Some(tone) = &mut this.tone else { return };
                let fine = event.keystroke.modifiers.shift;
                if let Some(next) = tone_step(tone.tone, event.keystroke.key.as_str(), fine) {
                    tone.tone = next;
                    tone.glide = false;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(backdrop)
            .child(
                h_flex()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(10.))
                    .child(label("Casual")),
            )
            .child(
                h_flex()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(px(10.))
                    .child(label("Formal")),
            )
            .child(
                h_flex()
                    .absolute()
                    .top(px(8.))
                    .w_full()
                    .justify_center()
                    .child(label("Warm")),
            )
            .child(
                h_flex()
                    .absolute()
                    .bottom(px(8.))
                    .w_full()
                    .justify_center()
                    .child(label("Direct")),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(x))
                    .top(relative(y))
                    .ml(px(-22.))
                    .mt(px(-22.))
                    .size(px(44.))
                    .rounded_full()
                    .bg(brand.opacity(halo))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(inner))
                            .rounded_full()
                            .bg(white())
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(div().size(px(8.)).rounded_full().bg(brand)),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_tone(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(tone) = &self.tone else {
            return div().into_any_element();
        };
        let ink = cx.theme().foreground;
        let quiet = cx.theme().muted_foreground;
        let brand = cx.theme().table_active_border;
        let mono = cx.theme().mono_font_family.clone();
        let source = tone.source.clone();
        let at = tone.tone;
        let length = tone.length;
        let models = tone.models.clone();
        let model = tone.model;
        let follow_ups = tone.follow_ups.clone();
        let busy = self.state != State::Idle;
        let typed_text = self.field.read(cx).value().to_string();
        let from = word_count(if source.is_empty() {
            &typed_text
        } else {
            &source
        });
        let estimate = estimate_words(from, length);

        let result: Option<SharedString> = match self.state {
            State::Thinking => Some(SharedString::default()),
            State::Replying(words) => Some(streamed(&self.reply, words).to_string().into()),
            State::Idle => self
                .turns
                .iter()
                .rev()
                .find(|t| !t.mine)
                .map(|t| t.text.clone()),
        };
        let done = !busy && result.is_some();

        let quote = (!source.is_empty()).then(|| {
            div()
                .flex()
                .gap(px(10.))
                .child(div().w(px(3.)).flex_none().rounded_full().bg(brand))
                .child(
                    div()
                        .min_w_0()
                        .text_body()
                        .text_color(quiet)
                        .line_clamp(4)
                        .child(source.clone()),
                )
        });
        let send = Button::new("tone-send")
            .primary()
            .size(px(32.))
            .rounded_full()
            .icon(
                Icon::new(if busy {
                    IconName::Square
                } else {
                    IconName::ArrowUp
                })
                .size(px(if busy { 12. } else { 14. })),
            )
            .tooltip(if busy { "Stop" } else { "Rewrite" })
            .accessibility_label(if busy { "Stop writing" } else { "Rewrite" })
            .disabled(!busy && from == 0)
            .on_click(cx.listener(move |this, _, _, cx| {
                if busy {
                    this.stop(cx)
                } else {
                    this.send_rewrite(cx)
                }
            }));
        let mic = quiet_round(
            "tone-mic",
            Icon::new(IconName::Mic),
            if self.listening {
                "Stop dictating"
            } else {
                "Dictate"
            },
            cx,
        )
        .when(self.listening, |this| this.bg(brand.opacity(0.15)))
        .disabled(busy)
        .on_click(cx.listener(|this, _, window, cx| this.toggle_mic(window, cx)));
        let model_pill = self.pill_select(
            "tone-model",
            Some(Icon::new(CatalogIcon::Sparkles)),
            "Model",
            models,
            model,
            cx,
        );
        let length_pill = self.pill_select(
            "tone-length",
            None,
            "Length",
            RewriteLength::EVERY
                .iter()
                .map(|l| SharedString::from(l.words()))
                .collect(),
            RewriteLength::EVERY
                .iter()
                .position(|l| *l == length)
                .unwrap_or(1),
            cx,
        );
        let compose = panel(cx)
            .px_4()
            .pt(px(14.))
            .pb_2()
            .children(quote)
            .child(
                div()
                    .mt_3()
                    .text_size(px(14.))
                    .line_height(px(24.))
                    .child(Textarea::new(&self.field).appearance(false)),
            )
            .child(
                h_flex()
                    .mt(px(10.))
                    .gap(px(6.))
                    .child(model_pill)
                    .child(length_pill)
                    .child(div().flex_1())
                    .child(mic)
                    .child(send),
            );

        let pad = self.render_pad(window, cx);
        let tone_panel = panel(cx)
            .mt(px(6.))
            .p_4()
            .child(
                h_flex()
                    .mb(px(10.))
                    .gap_2()
                    .items_baseline()
                    .child(div().text_label().child("Tone"))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_caption()
                            .text_color(quiet)
                            .child(tone_words(at)),
                    )
                    .child(
                        h_flex()
                            .ml_auto()
                            .flex_none()
                            .font_family(mono.clone())
                            .text_caption()
                            .text_color(quiet)
                            .child("~")
                            .child(div().text_color(ink).child(estimate.to_string()))
                            .child("\u{a0}words"),
                    ),
            )
            .child(pad);

        let open = transition(
            "tone-result-open",
            if result.is_some() { 1.0_f32 } else { 0. },
            over(if result.is_some() { 200 } else { 140 }, ease_out()),
            window,
            cx,
        );
        let written = result.as_deref().map(word_count).unwrap_or(0);
        let result_panel = result.clone().filter(|_| open > 0.).map(|text| {
            let bar = result_fill(written, estimate, done);
            let status = h_flex()
                .h(px(28.))
                .gap(px(10.))
                .text_caption()
                .child(
                    h_flex()
                        .flex_none()
                        .gap(px(6.))
                        .font_weight(isonomic_ui::FontWeight::MEDIUM)
                        .child(if done {
                            div()
                                .text_color(brand)
                                .child(Icon::new(CatalogIcon::CheckmarkFilled).size(px(14.)))
                                .into_any_element()
                        } else {
                            div()
                                .size(px(6.))
                                .rounded_full()
                                .bg(brand)
                                .with_animation(
                                    "tone-writing",
                                    Animation::new(Duration::from_millis(1200))
                                        .repeat()
                                        .with_easing(ease_in_out),
                                    |this, t| this.opacity(1. - 0.65 * (1. - (t * 2. - 1.).abs())),
                                )
                                .into_any_element()
                        })
                        .child(if done { "Rewritten" } else { "Writing" }),
                )
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .w(px(56.))
                        .h(px(4.))
                        .rounded_full()
                        .bg(ink.opacity(0.1))
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .h_full()
                                .w(relative(bar))
                                .rounded_full()
                                .bg(brand),
                        ),
                )
                .child(
                    h_flex()
                        .min_w_0()
                        .font_family(mono.clone())
                        .text_color(quiet)
                        .child(format!("{from} \u{2192}\u{a0}"))
                        .child(div().text_color(ink).child(written.to_string())),
                )
                .child(div().flex_1())
                .when(busy, |this| {
                    this.child(
                        Button::new("tone-stop")
                            .ghost()
                            .h(px(28.))
                            .pl(px(10.))
                            .pr_1()
                            .rounded_full()
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .text_caption()
                                    .text_color(quiet)
                                    .child("Stop")
                                    .child(
                                        div()
                                            .px_1()
                                            .rounded(px(4.))
                                            .bg(ink.opacity(0.06))
                                            .font_family(mono.clone())
                                            .text_size(px(11.))
                                            .child("esc"),
                                    ),
                            )
                            .accessibility_label("Stop writing, Escape")
                            .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                    )
                });
            let replace_text = text.clone();
            let actions = done.then(|| {
                h_flex()
                    .pt_4()
                    .gap(px(6.))
                    .child(
                        Button::new("tone-replace")
                            .primary()
                            .h(px(32.))
                            .px(px(14.))
                            .rounded_full()
                            .label("Replace")
                            .accessibility_label("Replace the text with the rewrite")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.replace_with(replace_text.clone(), window, cx)
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        Clipboard::new("tone-copy")
                            .tooltip("Copy")
                            .accessibility_label("Copy the rewrite")
                            .value(text.clone()),
                    )
            });
            MotionReveal::new(
                "tone-result",
                open,
                panel(cx)
                    .mt(px(6.))
                    .p_4()
                    .child(status)
                    .child(
                        div()
                            .mt_3()
                            .text_size(px(14.))
                            .line_height(px(24.))
                            .child(text)
                            .when(busy, |this| {
                                this.child(
                                    div()
                                        .ml(px(2.))
                                        .w(px(2.))
                                        .h(px(15.))
                                        .rounded_full()
                                        .bg(brand),
                                )
                            }),
                    )
                    .children(actions)
                    .into_any_element(),
            )
        });

        let next = (done && !follow_ups.is_empty()).then(|| {
            let result = result.clone().unwrap_or_default();
            let hovers = crate::common::tracked_hovers(
                &ElementId::Name("tone-then".into()),
                "chip",
                follow_ups.iter().map(|_| true),
                window,
                cx,
            );
            h_flex()
                .id("tone-then")
                .flex_wrap()
                .gap(px(6.))
                .px_2()
                .pt(px(10.))
                .pb_1()
                .role(Role::Group)
                .aria_label("Next steps")
                .child(div().mr_1().text_caption().text_color(quiet).child("Then"))
                .children(follow_ups.into_iter().zip(hovers).enumerate().map(
                    |(ix, ((label, ask), hover))| {
                        let (fade, listener) = hover.expect("one hover per chip");
                        let result = result.clone();
                        h_flex()
                            .id(("tone-then-chip", ix))
                            .h(px(28.))
                            .gap(px(6.))
                            .pl(px(10.))
                            .pr_3()
                            .rounded_full()
                            .bg(look::mix(ink.opacity(0.06), ink.opacity(0.1), fade))
                            .text_label_small()
                            .pressable(!busy)
                            .on_hover(listener)
                            .role(Role::Button)
                            .aria_label(label.clone())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.replace_with(result.clone(), window, cx);
                                this.field
                                    .update(cx, |f, cx| f.set_value(ask.clone(), window, cx));
                                this.send_rewrite(cx);
                            }))
                            .child(
                                div()
                                    .text_color(brand)
                                    .child(Icon::new(CatalogIcon::Sparkles).size(px(12.))),
                            )
                            .child(label)
                    },
                ))
        });

        let spoken = if busy {
            "Writing\u{2026}".to_string()
        } else if done {
            format!("Rewrite ready, {written} words")
        } else {
            String::new()
        };
        shell(cx)
            .id("tone-rewrite")
            .track_focus(&self.focus)
            .max_w(px(576.))
            .text_color(ink)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" && this.state != State::Idle {
                    this.stop(cx);
                    cx.stop_propagation();
                }
            }))
            .child(compose)
            .child(tone_panel)
            .children(result_panel)
            .children(next)
            .child(
                div()
                    .id("tone-status")
                    .absolute()
                    .size_0()
                    .overflow_hidden()
                    .role(Role::Status)
                    .aria_label(spoken),
            )
            .into_any_element()
    }

    /// Put the rewrite in place of the quoted text, ready for another pass.
    fn replace_with(&mut self, text: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tone) = &mut self.tone {
            tone.source = text;
            tone.glide = true;
        }
        self.turns.clear();
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        cx.notify();
    }
}

/// The pad's backdrop: a dot grid from the centre, the two axes, and dashed
/// guides through the handle at `(x, y)` (shares of the width and height).
fn paint_pad(
    bounds: Bounds<Pixels>,
    (x, y): (f32, f32),
    ink: Hsla,
    brand: Hsla,
    window: &mut Window,
) {
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let (cx, cy) = (w / 2., h / 2.);
    let dot = ink.opacity(0.16);
    let first = |centre: f32| centre - (centre / DOT_STEP).floor() * DOT_STEP;
    let mut dx = first(cx);
    while dx < w {
        let mut dy = first(cy);
        while dy < h {
            window.paint_quad(
                fill(
                    Bounds::new(
                        bounds.origin + point(px(dx - 1.), px(dy - 1.)),
                        size(px(2.), px(2.)),
                    ),
                    dot,
                )
                .corner_radii(px(1.)),
            );
            dy += DOT_STEP;
        }
        dx += DOT_STEP;
    }
    let at = |x: f32, y: f32| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
    let axis = ink.opacity(0.1);
    window.paint_quad(fill(
        Bounds::new(at(0., cy - 0.5), size(px(w), px(1.))),
        axis,
    ));
    window.paint_quad(fill(
        Bounds::new(at(cx - 0.5, 0.), size(px(1.), px(h))),
        axis,
    ));
    let guide = brand.opacity(0.6);
    for (from, to) in [((0., y * h), (w, y * h)), ((x * w, 0.), (x * w, h))] {
        let mut line = PathBuilder::stroke(px(1.)).dash_array(&[px(4.), px(4.)]);
        line.move_to(at(from.0, from.1));
        line.line_to(at(to.0, to.1));
        if let Ok(path) = line.build() {
            window.paint_path(path, guide);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_estimate_follows_the_length() {
        assert_eq!(estimate_words(20, RewriteLength::Shorter), 12);
        assert_eq!(estimate_words(20, RewriteLength::Same), 20);
        assert_eq!(estimate_words(20, RewriteLength::Longer), 30);
        assert_eq!(estimate_words(0, RewriteLength::Shorter), 1);
    }

    #[test]
    fn the_bar_holds_short_until_done() {
        assert_eq!(result_fill(5, 10, false), 0.5);
        assert_eq!(result_fill(30, 10, false), 0.96);
        assert_eq!(result_fill(3, 10, true), 1.);
    }
}
