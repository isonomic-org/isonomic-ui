// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The documentation's pages: what the library is, how to add it to an app,
//! and how its theme works.

use super::chrome::{Chrome, Glyph, MONO, body, label, text};
use super::page::{COLUMN_WIDTH, breadcrumb, page_title};
use super::*;
use isonomic_ui::component::notification::Notification;

/// A page of the documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DocPage {
    Introduction,
    Installation,
    Theming,
}

impl DocPage {
    pub const ALL: [DocPage; 3] = [
        DocPage::Introduction,
        DocPage::Installation,
        DocPage::Theming,
    ];

    pub fn title(self) -> &'static str {
        match self {
            DocPage::Introduction => "Introduction",
            DocPage::Installation => "Installation",
            DocPage::Theming => "Theming",
        }
    }

    fn description(self) -> &'static str {
        match self {
            DocPage::Introduction => {
                "What Isonomic UI is, how it is organized and how to read a component page."
            }
            DocPage::Installation => "Add the library to an app with Cargo.",
            DocPage::Theming => "One theme sets the look of every component.",
        }
    }
}

/// A run of a paragraph: plain, or a name in full ink.
enum Run {
    Plain(&'static str),
    Strong(&'static str),
}

use Run::{Plain, Strong};

/// A heading of a page's part.
fn heading(title: &'static str, first: bool, chrome: &Chrome) -> impl IntoElement {
    text(20., 24., FontWeight::SEMIBOLD, chrome.strong)
        .mt(px(if first { 47. } else { 81. }))
        .child(title)
}

/// A paragraph of runs.
fn paragraph(runs: Vec<Run>, gap: f32, chrome: &Chrome) -> impl IntoElement {
    let mut content = String::new();
    let mut highlights = Vec::new();
    for run in runs {
        let (words, strong) = match run {
            Plain(words) => (words, false),
            Strong(words) => (words, true),
        };
        let start = content.len();
        content.push_str(words);
        if strong {
            highlights.push((
                start..content.len(),
                HighlightStyle {
                    color: Some(chrome.ink),
                    font_weight: Some(FontWeight::MEDIUM),
                    ..Default::default()
                },
            ));
        }
    }
    body(14., 22., chrome.muted)
        .mt(px(gap))
        .child(StyledText::new(content).with_highlights(highlights))
}

/// A code box: an optional tray of tabs or a file's name over the code,
/// with a copy button.
fn code_box(
    id: &'static str,
    head: Option<AnyElement>,
    code: String,
    chrome: &Chrome,
) -> impl IntoElement {
    let chrome = *chrome;
    let copied = code.clone();
    v_flex()
        .id(id)
        .relative()
        .mt(px(13.))
        .w_full()
        .rounded(px(12.))
        .bg(if chrome.dark {
            chrome.stage
        } else {
            rgb(0xfcfcfc).into()
        })
        .border_1()
        .border_color(chrome.ring)
        .when_some(head, |this, head| this.child(head))
        .child(
            v_flex()
                .py(px(8.))
                .px(px(16.))
                .font_family(MONO)
                .text_size(px(12.))
                .line_height(px(20.))
                .text_color(chrome.ink)
                .children(code.lines().map(|line| {
                    div()
                        .whitespace_nowrap()
                        .min_h(px(20.))
                        .child(SharedString::from(line.to_string()))
                })),
        )
        .child(
            h_flex()
                .id("copy")
                .absolute()
                .top(px(8.))
                .right(px(9.))
                .h(px(24.))
                .pl(px(6.))
                .pr(px(8.))
                .gap(px(4.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(move |this| this.bg(chrome.hover))
                .active(move |this| this.bg(chrome.pressed))
                .child(Glyph::CopyFilled.icon(14., chrome.muted))
                .child(label("Copy", chrome.muted).text_size(px(12.)))
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                    window.push_notification(Notification::new().message("Copied"), cx);
                }),
        )
}

/// The head of a code box that holds a file: the file's name.
fn file_head(name: &'static str, chrome: &Chrome) -> AnyElement {
    h_flex()
        .h(px(36.))
        .pl(px(16.))
        .gap(px(8.))
        .border_b(px(0.5))
        .border_color(chrome.rule)
        .child(Glyph::Code.icon(14., chrome.faint))
        .child(text(12., 16., FontWeight::MEDIUM, chrome.faint).child(name))
        .into_any_element()
}

impl Gallery {
    pub(super) fn render_doc(
        &self,
        doc: DocPage,
        chrome: &Chrome,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let to_intro = cx.entity();
        let crumbs: Vec<(SharedString, Option<Box<dyn Fn(&mut Window, &mut App)>>)> = vec![
            (
                "Docs".into(),
                Some(Box::new(move |_, cx| {
                    to_intro.update(cx, |this, cx| this.show_doc(DocPage::Introduction, cx))
                })),
            ),
            (doc.title().into(), None),
        ];
        let body = match doc {
            DocPage::Introduction => self.introduction(chrome, cx).into_any_element(),
            DocPage::Installation => self.installation(chrome, cx).into_any_element(),
            DocPage::Theming => theming(chrome).into_any_element(),
        };
        div()
            .id("doc-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .child(
                v_flex()
                    .w(COLUMN_WIDTH)
                    .max_w_full()
                    .mx_auto()
                    .pt(px(38.))
                    .pb(px(64.))
                    .child(breadcrumb(crumbs, chrome))
                    .child(page_title(doc.title(), doc.description(), chrome))
                    .child(body),
            )
    }

    fn introduction(&self, chrome: &Chrome, cx: &App) -> impl IntoElement {
        let chrome = *chrome;
        let rows: Vec<(&'static str, String)> = Category::ALL
            .iter()
            .filter_map(|category| {
                let mut names: Vec<SharedString> = self
                    .stories
                    .iter()
                    .filter(|story| {
                        self.shelf(story) == Shelf::Components
                            && self.categories.get(&story.entity_id()) == Some(category)
                    })
                    .map(|story| story.read(cx).name.clone())
                    .collect();
                if names.is_empty() {
                    return None;
                }
                names.sort();
                Some((category.label(), names.join(", ")))
            })
            .collect();

        v_flex()
            .child(heading("What Isonomic UI is", true, &chrome))
            .child(paragraph(
                vec![Plain(
                    "Isonomic UI is a library of interface components for native Rust apps, \
                     drawn with GPUI. Each component is a Rust type you build in code, and one \
                     theme sets the colours, the type, the corners and the motion of all of them.",
                )],
                9.,
                &chrome,
            ))
            .child(paragraph(
                vec![Plain(
                    "Every demo in this Playground runs the same code an app runs, so the \
                     keyboard behavior, states and motion you try on a page are exactly what \
                     you get.",
                )],
                12.,
                &chrome,
            ))
            .child(heading("How it is organized", false, &chrome))
            .child(paragraph(
                vec![
                    Plain("The library has four parts. "),
                    Strong("isonomic-ui"),
                    Plain(" is the one crate an app depends on. "),
                    Strong("Components"),
                    Plain(" are the styled parts and the theme. "),
                    Strong("Base"),
                    Plain(
                        " is the behavior under them: text editing, focus, overlays and \
                         accessibility. ",
                    ),
                    Strong("Extra"),
                    Plain(
                        " holds the components for agent and assistant apps. All of them are \
                         grouped by what they do; pick a section in the library to see them.",
                    ),
                ],
                9.,
                &chrome,
            ))
            .child(
                v_flex()
                    .mt(px(12.))
                    .p(px(3.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(chrome.panel_border)
                    .child(
                        h_flex()
                            .h(px(40.))
                            .px(px(14.))
                            .child(label("Category", chrome.muted).w(px(160.)).flex_none())
                            .child(label("Components", chrome.muted)),
                    )
                    .children(rows.into_iter().enumerate().map(|(ix, (category, names))| {
                        h_flex()
                            .w_full()
                            .items_start()
                            .px(px(14.))
                            .py(px(12.))
                            .rounded(px(9.))
                            .when(ix % 2 == 0, |this| this.bg(chrome.hover))
                            .child(
                                text(13., 20., FontWeight::NORMAL, chrome.ink)
                                    .w(px(160.))
                                    .flex_none()
                                    .pr(px(12.))
                                    .child(category),
                            )
                            .child(
                                text(13., 20., FontWeight::NORMAL, chrome.muted)
                                    .flex_1()
                                    .min_w_0()
                                    .child(names),
                            )
                    })),
            )
    }

    fn installation(&self, chrome: &Chrome, cx: &mut Context<Self>) -> impl IntoElement {
        let chrome = *chrome;
        let repository = crate::doc_sections::REPOSITORY;
        let tab = self.install_tab;
        let tabs =
            h_flex()
                .m(px(8.))
                .mb(px(0.))
                .h(px(28.))
                .p(px(2.))
                .gap(px(2.))
                .rounded(px(14.))
                .bg(chrome.tray)
                .w_auto()
                .children(["cargo add", "Cargo.toml"].into_iter().enumerate().map(
                    |(ix, title)| {
                        let on = ix == tab;
                        div()
                            .id(ElementId::NamedInteger("install-tab".into(), ix as u64))
                            .h(px(24.))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .rounded(px(12.))
                            .cursor_pointer()
                            .when(on, |this| this.bg(chrome.selected))
                            .when(!on, |this| {
                                this.hover(move |this| this.bg(chrome.hover))
                                    .active(move |this| this.bg(chrome.pressed))
                            })
                            .child(
                                text(
                                    12.,
                                    16.,
                                    FontWeight::MEDIUM,
                                    if on { chrome.ink } else { chrome.muted },
                                )
                                .child(title),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.install_tab = ix;
                                cx.notify();
                            }))
                    },
                ));
        let add = if tab == 0 {
            format!("cargo add isonomic-ui --git {repository}")
        } else {
            format!("[dependencies]\nisonomic-ui = {{ git = \"{repository}\" }}")
        };

        v_flex()
            .child(heading("Requirements", true, &chrome))
            .child(paragraph(
                vec![
                    Plain("A Rust toolchain for edition 2024. On Linux, the system libraries GPUI draws with: "),
                    Strong("script/bootstrap"),
                    Plain(" in the repository installs them."),
                ],
                9.,
                &chrome,
            ))
            .child(heading("1. Add the crate", false, &chrome))
            .child(paragraph(
                vec![Plain(
                    "Cargo adds the library from its repository. An app that uses the components \
                     for agent and assistant apps adds isonomic-ui-extra the same way.",
                )],
                9.,
                &chrome,
            ))
            .child(paragraph(vec![Plain("Add it from the command line:")], 12., &chrome))
            .child(code_box(
                "install-box",
                Some(h_flex().child(tabs).into_any_element()),
                add,
                &chrome,
            ))
            .child(paragraph(
                vec![Plain(
                    "GPUI's macros look for the isonomic-ui crate through a copy of them, so add \
                     this patch to the app's Cargo.toml as well:",
                )],
                16.,
                &chrome,
            ))
            .child(code_box(
                "patch-box",
                Some(file_head("Cargo.toml", &chrome)),
                format!("[patch.crates-io]\ngpui-pre-macros = {{ git = \"{repository}\" }}"),
                &chrome,
            ))
            .child(heading("2. Open a window", false, &chrome))
            .child(paragraph(
                vec![Plain(
                    "Start the application, set the library up, and open a window with a view \
                     of your own:",
                )],
                9.,
                &chrome,
            ))
            .child(code_box(
                "main-box",
                Some(file_head("src/main.rs", &chrome)),
                "use isonomic_ui::*;\n\nstruct Hello;\n\nimpl Render for Hello {\n    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {\n        div().child(\"Hello, World!\")\n    }\n}\n\nfn main() {\n    isonomic_ui::application().run(|cx| {\n        isonomic_ui::init(cx);\n        isonomic_ui::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Hello))\n            .expect(\"failed to open window\");\n    });\n}".into(),
                &chrome,
            ))
    }
}

fn theming(chrome: &Chrome) -> impl IntoElement {
    v_flex()
        .child(heading("The theme", true, chrome))
        .child(paragraph(
            vec![
                Plain("Every component reads its colours, type, corners and shadows from the theme in force, "),
                Strong("Theme"),
                Plain(". An app switches between light and dark with "),
                Strong("Theme::change"),
                Plain(", and sets any one value with "),
                Strong("Theme::update"),
                Plain("."),
            ],
            9.,
            chrome,
        ))
        .child(code_box(
            "theme-box",
            Some(file_head("src/theme.rs", chrome)),
            "use isonomic_ui::component::{Theme, ThemeMode};\nuse isonomic_ui::{App, px};\n\nfn dark_and_square(cx: &mut App) {\n    Theme::change(ThemeMode::Dark, None, cx);\n    Theme::update(cx, |theme| theme.radius = px(2.));\n}".into(),
            chrome,
        ))
        .child(heading("Styles", false, chrome))
        .child(paragraph(
            vec![
                Plain("This Playground draws its demos in two styles. "),
                Strong("Clean"),
                Plain(" is the theme as it ships: rounded corners and soft shadows. "),
                Strong("Classic"),
                Plain(" sets the corners to two pixels and turns the shadows off: values any app can set the same way."),
            ],
            9.,
            chrome,
        ))
}
