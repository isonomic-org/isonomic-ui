// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The strip along the window's top: empty but for the window's three
//! buttons and the button that hides the sidebar. It moves the window when
//! dragged and zooms it when double clicked.

use super::chrome::{Chrome, Glyph, icon_button};
use super::*;
use isonomic_ui::component::InteractiveElementExt as _;

/// The strip's height.
pub(super) const WINDOW_BAR_HEIGHT: Pixels = px(32.);

/// Where the sidebar's button stands while the sidebar shows: over the
/// sidebar's right end.
const TOGGLE_LEFT: Pixels = px(220.);

/// Where it stands while the sidebar is hidden: after the window's buttons.
const TOGGLE_LEFT_HIDDEN: Pixels = px(86.);

/// The window's buttons: their size, the room between them, and where the
/// first stands.
const DOT_SIZE: Pixels = px(12.);
const DOT_GAP: Pixels = px(8.);
const DOTS_LEFT: Pixels = px(12.);

#[derive(Clone, Copy)]
enum Dot {
    Close,
    Minimize,
    Zoom,
}

impl Dot {
    fn color(self) -> Hsla {
        match self {
            Dot::Close => rgb(0xff5f57).into(),
            Dot::Minimize => rgb(0xfebc2e).into(),
            Dot::Zoom => rgb(0x28c840).into(),
        }
    }

    /// What the button is to Windows, which presses it itself.
    fn control_area(self) -> WindowControlArea {
        match self {
            Dot::Close => WindowControlArea::Close,
            Dot::Minimize => WindowControlArea::Min,
            Dot::Zoom => WindowControlArea::Max,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Dot::Close => "Close",
            Dot::Minimize => "Minimize",
            Dot::Zoom => "Zoom",
        }
    }
}

/// Whether a press on the strip may still turn into a window move.
struct DragState {
    should_move: bool,
}

impl Gallery {
    pub(super) fn render_window_bar(
        &self,
        chrome: &Chrome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state = window.use_state(cx, |_, _| DragState { should_move: false });
        let collapsed = self.collapsed;
        // macOS draws its own buttons in the strip. On Linux the strip draws
        // them only while the window draws its own frame: under a frame the
        // window manager draws, that frame already has them.
        let client_decorated = matches!(window.window_decorations(), Decorations::Client { .. });
        let draws_dots =
            !cfg!(target_os = "macos") && (!cfg!(target_os = "linux") || client_decorated);
        // The window manager says which of its buttons it honours; Close is
        // always offered.
        let supported = window.window_controls();
        let dots: Vec<Dot> = [
            Some(Dot::Close),
            supported.minimize.then_some(Dot::Minimize),
            supported.maximize.then_some(Dot::Zoom),
        ]
        .into_iter()
        .flatten()
        .collect();

        div()
            .id("window-bar")
            .relative()
            .flex_none()
            .w_full()
            .h(WINDOW_BAR_HEIGHT)
            .window_control_area(WindowControlArea::Drag)
            .on_double_click(|_, window, _| {
                if cfg!(target_os = "macos") {
                    window.titlebar_double_click();
                } else {
                    window.zoom_window();
                }
            })
            .on_mouse_down_out(window.listener_for(&state, |state, _, _, _| {
                state.should_move = false;
            }))
            .on_mouse_down(
                MouseButton::Left,
                window.listener_for(&state, |state, _, window, _| {
                    state.should_move = !window.default_prevented();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                window.listener_for(&state, |state, _, _, _| {
                    state.should_move = false;
                }),
            )
            .on_mouse_move(window.listener_for(&state, |state, _, window, _| {
                if state.should_move {
                    state.should_move = false;
                    window.start_window_move();
                }
            }))
            .when(cfg!(target_os = "linux") && client_decorated, |this| {
                this.on_mouse_down(MouseButton::Right, |event, window, _| {
                    window.show_window_menu(event.position)
                })
            })
            // Off macOS the app's menus stand in the strip, after the
            // sidebar's button; macOS puts them in its own menu bar.
            .when_some(
                self.title_menus
                    .as_ref()
                    .filter(|_| {
                        !cfg!(target_os = "macos") && crate::AppState::global(cx).show_app_menu_bar
                    })
                    .map(|(menus, _)| menus.clone()),
                |this, menus| {
                    this.child(
                        div()
                            .id("app-menus")
                            .absolute()
                            .top(px(2.))
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .left(if collapsed {
                                TOGGLE_LEFT_HIDDEN + px(36.)
                            } else {
                                SIDEBAR_WIDTH + px(4.)
                            })
                            // A press here is the menu's, not a window move.
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                window.prevent_default()
                            })
                            .child(menus),
                    )
                },
            )
            .when(draws_dots, |this| {
                this.child(
                    h_flex()
                        .id("window-buttons")
                        .group("window-buttons")
                        // Covers the strip's drag area, so that a press is
                        // a button's; the buttons' signs still show on hover.
                        .occlude()
                        .absolute()
                        .left(DOTS_LEFT)
                        .top(px(10.))
                        .gap(DOT_GAP)
                        .children(dots.into_iter().map(|dot| window_dot(dot, chrome))),
                )
            })
            .child(
                div()
                    .absolute()
                    .top(px(2.))
                    .left(if collapsed {
                        TOGGLE_LEFT_HIDDEN
                    } else {
                        TOGGLE_LEFT
                    })
                    .child(
                        icon_button("toggle-sidebar", Glyph::PanelLeft, 28., 16., false, chrome)
                            .rounded(px(6.))
                            .tooltip(move |window, cx| {
                                isonomic_ui::component::tooltip::Tooltip::new(if collapsed {
                                    "Show sidebar"
                                } else {
                                    "Hide sidebar"
                                })
                                .build(window, cx)
                            })
                            // Covers the strip's drag area, so that on Windows
                            // a press here is the button's, not the title bar's.
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                window.prevent_default()
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.collapsed = !this.collapsed;
                                this.menu = None;
                                cx.notify();
                            })),
                    ),
            )
    }
}

/// One of the window's buttons: a dot of its colour that shows its sign
/// while the pointer is over the three.
fn window_dot(dot: Dot, chrome: &Chrome) -> impl IntoElement {
    let sign = hsla(0., 0., 0., 0.5);
    let edge = hsla(0., 0., 0., if chrome.dark { 0.3 } else { 0.12 });
    div()
        .id(dot.label())
        .size(DOT_SIZE)
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(dot.color())
        .border(px(0.5))
        .border_color(edge)
        .cursor_pointer()
        .active(|this| this.opacity(0.8))
        // On Windows the button is its own control area, which the system
        // presses.
        .when(cfg!(target_os = "windows"), |this| {
            this.window_control_area(dot.control_area())
        })
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .child(
            div()
                .invisible()
                .group_hover("window-buttons", |this| this.visible())
                .text_size(px(9.))
                .line_height(px(9.))
                .font_weight(FontWeight::BOLD)
                .text_color(sign)
                .child(match dot {
                    Dot::Close => "×",
                    Dot::Minimize => "−",
                    Dot::Zoom => "+",
                }),
        )
        .when(!cfg!(target_os = "windows"), |this| {
            this.on_click(move |_, window, cx| match dot {
                Dot::Close => {
                    cx.stop_propagation();
                    window.remove_window();
                }
                Dot::Minimize => window.minimize_window(),
                Dot::Zoom => window.zoom_window(),
            })
        })
}
