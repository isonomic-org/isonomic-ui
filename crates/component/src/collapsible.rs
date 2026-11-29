// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, StyleRefinement, Styled, Window, div, percentage, prelude::FluentBuilder as _, px,
};
use isonomic_ui_base::{AccordionTrigger, spring};

use crate::{ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt, h_flex, look};

/// An interactive element which expands/collapses.
#[derive(IntoElement)]
pub struct Collapsible {
    base: isonomic_ui_base::Collapsible,
    style: StyleRefinement,
    motion_id: Option<ElementId>,
    open: bool,
    header: Option<HeaderBuilder>,
    trigger: Option<Trigger>,
}

type ToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// The section's own header button: a title, an optional note at the end,
/// and a chevron that turns as the section opens.
struct Trigger {
    id: ElementId,
    title: AnyElement,
    meta: Option<AnyElement>,
    on_toggle: ToggleHandler,
}

type HeaderBuilder = Box<dyn FnOnce(f32, &mut Window, &mut App) -> AnyElement>;

impl Collapsible {
    /// Creates a new `Collapsible` instance.
    pub fn new() -> Self {
        Self {
            base: isonomic_ui_base::Collapsible::new(),
            style: StyleRefinement::default(),
            motion_id: None,
            open: false,
            header: None,
            trigger: None,
        }
    }

    /// Gives the section its own header button: `title` at the start, a
    /// chevron at the end that turns as it opens. A press calls `on_toggle`
    /// with the state to move to. The height animates (under `id` when no
    /// [`Self::motion_id`] is set); a toggle from the keyboard, Enter or
    /// Space on the focused header, opens or closes at once.
    pub fn trigger(
        mut self,
        id: impl Into<ElementId>,
        title: impl IntoElement,
        on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.trigger = Some(Trigger {
            id: id.into(),
            title: title.into_any_element(),
            meta: None,
            on_toggle: Rc::new(on_toggle),
        });
        self
    }

    /// Secondary text at the end of the [`Self::trigger`] header, before the
    /// chevron, such as a count or a time.
    pub fn trigger_meta(mut self, meta: impl IntoElement) -> Self {
        if let Some(trigger) = self.trigger.as_mut() {
            trigger.meta = Some(meta.into_any_element());
        }
        self
    }

    /// Sets whether the collapsible is open. default is false.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self.base = self.base.open(open);
        self
    }

    /// Enables a reversible measured reveal under a stable identity.
    pub fn motion_id(mut self, id: impl Into<ElementId>) -> Self {
        self.motion_id = Some(id.into());
        self
    }

    /// Sets a header drawn above everything else, built from how far the
    /// section is open: 0 closed, 1 open, following the height reveal under
    /// [`Self::motion_id`] (without one it is 0 or 1). A chevron that turns
    /// with `progress` moves in step with the content instead of snapping.
    pub fn header<E: IntoElement>(
        mut self,
        header: impl FnOnce(f32, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.header = Some(Box::new(move |progress, window, cx| {
            header(progress, window, cx).into_any_element()
        }));
        self
    }

    /// Sets the content of the collapsible.
    ///
    /// If `open` is false, content will be hidden.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.base = self.base.content(content);
        self
    }
}

/// How far the collapsible keyed by `motion_id` is open, from 0 to 1. Under
/// reduced motion it jumps.
fn reveal_progress(
    motion_id: impl Into<ElementId>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    spring(
        (motion_id.into(), "reveal"),
        if open { 1.0 } else { 0.0 },
        cx.theme().motion_tokens().spring_control,
        window,
        cx,
    )
}

impl Styled for Collapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion_id = self.motion_id.or_else(|| {
            self.trigger.as_ref().map(|trigger| {
                ElementId::NamedChild(std::sync::Arc::new(trigger.id.clone()), "reveal".into())
            })
        });
        // A toggle from the keyboard opens or closes at once; a pointer toggle
        // moves. Each keyboard toggle starts the reveal on fresh motion state,
        // which adopts its target without travelling.
        let keyboard_toggles = self.trigger.as_ref().map(|trigger| {
            window.use_keyed_state(
                ElementId::NamedChild(
                    std::sync::Arc::new(trigger.id.clone()),
                    "keyboard-toggles".into(),
                ),
                cx,
                |_, _| 0_u32,
            )
        });
        let generation = keyboard_toggles
            .as_ref()
            .map_or(0, |toggles| *toggles.read(cx));
        let (base, progress) = match motion_id {
            Some(id) => {
                let spring_id = if generation == 0 {
                    id.clone()
                } else {
                    ElementId::NamedChild(
                        std::sync::Arc::new(id.clone()),
                        format!("keyboard-{generation}").into(),
                    )
                };
                let progress = reveal_progress(spring_id, self.open, window, cx);
                (self.base.reveal(id, progress), progress)
            }
            None => (self.base, if self.open { 1.0 } else { 0.0 }),
        };
        let base = match self.header {
            Some(header) => base.prepend(header(progress, window, cx)),
            None => base,
        };
        let base = match (self.trigger, keyboard_toggles) {
            (Some(trigger), Some(toggles)) => base.prepend(render_trigger(
                trigger, self.open, progress, toggles, window, cx,
            )),
            _ => base,
        };
        base.v_flex().refine_style(&self.style)
    }
}

/// The header button of a section with a [`Collapsible::trigger`].
fn render_trigger(
    trigger: Trigger,
    open: bool,
    progress: f32,
    keyboard_toggles: gpui::Entity<u32>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (hover, on_hover) = look::tracked_hover(trigger.id.clone(), true, window, cx);
    let on_toggle = trigger.on_toggle;
    AccordionTrigger::new(trigger.id)
        .open(open)
        .on_change(move |next, event, window, cx| {
            if matches!(event, ClickEvent::Keyboard(_)) {
                keyboard_toggles.update(cx, |count, _| *count = count.wrapping_add(1));
            }
            on_toggle(&next, window, cx);
        })
        .on_hover(on_hover)
        .w_full()
        .child(
            h_flex()
                .w_full()
                .gap_3()
                .px_3()
                .py(px(10.))
                .rounded(cx.theme().radius_lg)
                .bg(look::mix(
                    look::ink::wash(cx).alpha(0.),
                    look::ink::wash(cx),
                    hover,
                ))
                .text_sm()
                .font_medium()
                .child(div().flex_1().min_w_0().truncate().child(trigger.title))
                .when_some(trigger.meta, |this, meta| {
                    this.child(
                        div()
                            .flex_none()
                            .text_size(px(13.))
                            .font_normal()
                            .text_color(look::ink::muted(cx))
                            .child(meta),
                    )
                })
                .child(
                    Icon::new(IconName::ChevronDown)
                        .xsmall()
                        .flex_none()
                        .text_color(look::ink::muted(cx))
                        // Turns with the reveal rather than snapping.
                        .rotate(percentage(0.5 * progress.clamp(0., 1.))),
                ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{Context, InteractiveElement as _, Render, TestAppContext, div, px};

    use super::*;
    use crate::Theme;

    struct Harness(bool);

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Collapsible::new()
                .open(self.0)
                .child(
                    div()
                        .debug_selector(|| "collapsible-trigger".into())
                        .size(px(10.)),
                )
                .content(
                    div()
                        .debug_selector(|| "collapsible-content".into())
                        .size(px(10.)),
                )
        }
    }

    #[gpui::test]
    fn facade_preserves_vertical_layout_and_visibility(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Harness(true));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = cx.debug_bounds("collapsible-trigger").unwrap();
        let content = cx.debug_bounds("collapsible-content").unwrap();
        assert!(trigger.origin.y < content.origin.y);

        let (_, cx) = cx.add_window_view(|_, _| Harness(false));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("collapsible-trigger").is_some());
        assert!(cx.debug_bounds("collapsible-content").is_none());
    }

    struct HeaderHarness(bool);

    impl Render for HeaderHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Collapsible::new()
                .open(self.0)
                .header(|progress, _, _| {
                    div()
                        .debug_selector(|| "header".into())
                        .h(px(10.))
                        // The header's width reports the progress it was given.
                        .w(px(10. + 100. * progress))
                })
                .child(div().debug_selector(|| "trigger".into()).size(px(10.)))
                .content(div().debug_selector(|| "body".into()).size(px(10.)))
        }
    }

    #[gpui::test]
    fn header_comes_first_and_sees_the_open_state(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::default()));
        let (_, cx) = cx.add_window_view(|_, _| HeaderHarness(true));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let header = cx.debug_bounds("header").unwrap();
        let trigger = cx.debug_bounds("trigger").unwrap();
        let body = cx.debug_bounds("body").unwrap();
        assert!(header.origin.y < trigger.origin.y);
        assert!(trigger.origin.y < body.origin.y);
        assert_eq!(header.size.width, px(110.));

        let (_, cx) = cx.add_window_view(|_, _| HeaderHarness(false));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(cx.debug_bounds("header").unwrap().size.width, px(10.));
        assert!(cx.debug_bounds("body").is_none());
    }

    #[cfg(feature = "test-support")]
    struct TriggerHarness {
        open: bool,
        toggles: Vec<bool>,
    }

    #[cfg(feature = "test-support")]
    impl Render for TriggerHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.entity().downgrade();
            div().debug_selector(|| "section-root".into()).child(
                Collapsible::new()
                    .open(self.open)
                    .trigger("section", "Notes", move |next, _, cx| {
                        let next = *next;
                        _ = view.update(cx, |this, cx| {
                            this.open = next;
                            this.toggles.push(next);
                            cx.notify();
                        });
                    })
                    .trigger_meta("2")
                    .content(div().debug_selector(|| "section-body".into()).size(px(10.))),
            )
        }
    }

    /// The header toggles the section; from the keyboard it lands at once.
    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn the_trigger_toggles_and_a_keyboard_toggle_lands_at_once(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (view, cx) = cx.add_window_view(|_, _| TriggerHarness {
            open: false,
            toggles: vec![],
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let header = cx.update(|window, _| {
            isonomic_ui_base::test_support::find(window, &[], &"section".into())
                .expect("the header is drawn")
                .bounds()
        });

        cx.simulate_click(header.center(), Default::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(cx.update(|_, cx| view.read(cx).toggles.clone()), [true]);
        for _ in 0..40 {
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(50));
            cx.update(|window, cx| window.draw(cx).clear(cx));
        }
        let open_height = cx.debug_bounds("section-root").unwrap().size.height;
        assert!(open_height > header.size.height, "the body has grown in");

        // Back closed with Enter on the focused header: no travel, the
        // section is its header's height in the next frame.
        cx.simulate_keystrokes("enter");
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            cx.update(|_, cx| view.read(cx).toggles.clone()),
            [true, false]
        );
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            cx.debug_bounds("section-root").unwrap().size.height,
            header.size.height
        );
    }

    #[gpui::test]
    fn motion_id_keeps_closed_content_mounted_for_reversible_reveal(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::default()));

        struct MotionHarness;

        impl Render for MotionHarness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Collapsible::new()
                    .motion_id("details-motion")
                    .open(false)
                    .content(
                        div()
                            .debug_selector(|| "motion-content".into())
                            .size(px(10.)),
                    )
            }
        }

        let (_, cx) = cx.add_window_view(|_, _| MotionHarness);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("motion-content").is_some());
    }
}
