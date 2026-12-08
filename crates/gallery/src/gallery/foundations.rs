// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the pages under Design System say: the tokens every component is
//! drawn with, read from the theme in force where the theme holds them.

use super::docs::{Block, Code, DocPage, Plain, Strong};
use super::*;

pub(super) fn blocks(doc: DocPage, cx: &App) -> Vec<Block> {
    match doc {
        DocPage::Overview => overview(cx),
        DocPage::Radius => radius(cx),
        DocPage::Shadows => shadows(),
        DocPage::Spacing => spacing(),
        DocPage::Motion => motion(cx),
        DocPage::Focus => focus(),
        DocPage::Layers => layers(),
        _ => Vec::new(),
    }
}

fn rows(cells: &[(&str, &str, &str)]) -> Vec<Vec<String>> {
    cells
        .iter()
        .map(|(a, b, c)| vec![a.to_string(), b.to_string(), c.to_string()])
        .collect()
}

fn overview(cx: &App) -> Vec<Block> {
    let colors = &cx.theme().colors;
    vec![
        Block::Heading("The tokens"),
        Block::Paragraph(vec![Plain(
            "Every component is drawn from a small set of tokens: the colours, the type, the \
             corners, the shadows, the spacing and the motion of the theme. Change a token and \
             every component that uses it follows, in both styles, light and dark.",
        )]),
        Block::Swatches(vec![
            ("background", "The window and its panels", colors.background),
            ("foreground", "Text in full ink", colors.foreground),
            (
                "muted_foreground",
                "Hints and secondary lines",
                colors.muted_foreground,
            ),
            ("border", "Outlines and rules", colors.border),
            ("primary", "The main action", colors.primary),
            ("danger", "Destructive actions", colors.danger),
        ]),
        Block::Heading("The pages"),
        Block::Bullets(vec![
            vec![
                Strong("Colors"),
                Plain(" – every colour of the theme, in light and dark."),
            ],
            vec![
                Strong("Typography"),
                Plain(
                    " – IBM Plex Sans for the interface, Plex Mono for code and figures, Plex Serif for long reading.",
                ),
            ],
            vec![
                Strong("Radius"),
                Plain(" and "),
                Strong("Shadows"),
                Plain(" – the shape and the depth of surfaces."),
            ],
            vec![
                Strong("Spacing"),
                Plain(" – the 2px grid and the heights of controls."),
            ],
            vec![
                Strong("Motion"),
                Plain(" – the curves and durations, and what moves."),
            ],
            vec![
                Strong("Iconography"),
                Plain(" – the IBM Carbon icons, their sizes and colours."),
            ],
            vec![
                Strong("Focus"),
                Plain(" and "),
                Strong("Layers"),
                Plain(" – the keyboard ring, and what draws above what."),
            ],
        ]),
    ]
}

fn radius(cx: &App) -> Vec<Block> {
    let theme = cx.theme();
    vec![
        Block::Heading("The two radii"),
        Block::Paragraph(vec![
            Plain("Controls take "),
            Code("radius"),
            Plain(", the containers they sit in take "),
            Code("radius_lg"),
            Plain(". A container is always rounder than what it holds, so the corners nest."),
        ]),
        Block::Corners(vec![
            ("radius", theme.radius, "Buttons, inputs, tags, menu items"),
            ("radius_lg", theme.radius_lg, "Cards, popovers, dialogs"),
            (
                "rounded_full",
                px(999.),
                "Avatars, pills and round icon buttons",
            ),
        ]),
        Block::Heading("Changing them"),
        Block::Paragraph(vec![
            Plain("Both are values of the theme: set them in a theme file as "),
            Code("radius"),
            Plain(" and "),
            Code("radius.lg"),
            Plain(", or in code with "),
            Code("Theme::update"),
            Plain(". The Classic style of this Playground sets them to 2px and 3px."),
        ]),
    ]
}

fn shadows() -> Vec<Block> {
    vec![
        Block::Heading("Levels"),
        Block::Paragraph(vec![Plain(
            "Edges come from a hairline ring and depth from a soft shadow; raised surfaces draw \
             no border of their own.",
        )]),
        Block::Table(
            vec!["Level", "Used for", "Shadow"],
            rows(&[
                (
                    "Card",
                    "Raised controls, cards, the default button",
                    "0.5px ring, 0 1px 2px at 5%; the ring firms under the pointer",
                ),
                (
                    "Field",
                    "Text fields",
                    "0.5px ring at 8%, a full 1px with the caret in it",
                ),
                (
                    "Popover",
                    "Menus, popovers, tooltips",
                    "0.5px ring at 10%, 0 12px 32px at 16%",
                ),
                (
                    "Modal",
                    "Dialogs and drawers",
                    "The popover shadow over a dimmed page",
                ),
            ]),
        ),
        Block::Paragraph(vec![
            Plain("The theme's "),
            Code("shadow"),
            Plain(" turns every shadow off at once, as the Classic style does; the rings stay."),
        ]),
    ]
}

fn spacing() -> Vec<Block> {
    vec![
        Block::Heading("The grid"),
        Block::Paragraph(vec![Plain(
            "Everything sits on a 2px grid. The steps are 2, 4, 6, 8, 12, 16 and 24px: most \
             gaps are 4, 6 or 8, padding is 12 or 16.",
        )]),
        Block::Heading("Control heights"),
        Block::Paragraph(vec![Plain(
            "Buttons, fields and selects share the heights, so a row of them lines up.",
        )]),
        Block::Table(
            vec!["Size", "Button", "Text field"],
            rows(&[
                ("Small", "24px", "–"),
                ("Medium (default)", "28px", "32px"),
                ("Large", "32px", "36px"),
            ]),
        ),
        Block::Heading("Inside a button"),
        Block::Bullets(vec![
            vec![Plain(
                "Padding: 10px each side, 8px beside a leading icon; 8px small, 12px large.",
            )],
            vec![Plain(
                "6px between an icon and its label, 4px in a small button.",
            )],
            vec![Plain(
                "Icons are 16px, 14px in a small button. A text field pads 10px each side.",
            )],
        ]),
    ]
}

fn motion(cx: &App) -> Vec<Block> {
    let motion = &cx.theme().motion;
    let ms = |d: std::time::Duration| format!("{}ms", d.as_millis());
    vec![
        Block::Heading("Durations"),
        Block::Paragraph(vec![Plain(
            "Short by default: anything a person waits for stays under a third of a second, and \
             exits run a little faster than entrances.",
        )]),
        Block::Table(
            vec!["Token", "Used for", "Value"],
            vec![
                vec![
                    "duration_fast".into(),
                    "Hover and press fades, a chevron turning".into(),
                    ms(motion.duration_fast),
                ],
                vec![
                    "duration_normal".into(),
                    "Menus and popovers opening, a highlight gliding".into(),
                    ms(motion.duration_normal),
                ],
                vec![
                    "duration_slow".into(),
                    "Larger moves – a panel resizing, a card moving".into(),
                    ms(motion.duration_slow),
                ],
                vec![
                    "duration_long".into(),
                    "Counted changes worth watching, such as rolling digits".into(),
                    ms(motion.duration_long),
                ],
            ],
        ),
        Block::Heading("Curves"),
        Block::Table(
            vec!["Token", "Used for", "Curve"],
            rows(&[
                (
                    "easing_enter",
                    "Anything that arrives",
                    "cubic-bezier(0.22, 1, 0.36, 1)",
                ),
                (
                    "easing_exit",
                    "Anything that leaves",
                    "cubic-bezier(0.4, 0, 1, 1)",
                ),
                (
                    "easing_move",
                    "Something moving across",
                    "cubic-bezier(0.2, 0, 0, 1)",
                ),
                (
                    "spring_control",
                    "A pop – a small overshoot, never on movement",
                    "a spring of 180ms",
                ),
            ]),
        ),
        Block::Heading("Patterns"),
        Block::Bullets(vec![
            vec![Plain("Hover: fills, ink and rings fade; they never snap.")],
            vec![Plain("Overlays rise 4px and fade in.")],
            vec![Plain(
                "Something chosen settles with a small overshoot – a picked day, a star.",
            )],
            vec![Plain(
                "Loading: a soft light sweeps across grey placeholders.",
            )],
            vec![Plain(
                "Under reduced motion the state still changes; the movement does not play.",
            )],
        ]),
    ]
}

fn focus() -> Vec<Block> {
    vec![
        Block::Heading("The ring"),
        Block::Paragraph(vec![Plain(
            "One ring everywhere, so a keyboard user always finds the same mark: 2px in the \
             focus colour, for keyboard focus only – a click never shows it.",
        )]),
        Block::Table(
            vec!["Where", "Used for", "Ring"],
            rows(&[
                (
                    "Outside",
                    "The default – buttons, links, switches, cards",
                    "2px, 2px outside the control",
                ),
                (
                    "Inside",
                    "Rows and options in a scroller, cells",
                    "2px, 2px inside the edge",
                ),
                (
                    "None",
                    "Text fields and composers",
                    "The border steps up to the input-border colour",
                ),
            ]),
        ),
        Block::Paragraph(vec![
            Plain("An app whose layout clips heavily can set the theme's "),
            Code("focus_ring"),
            Plain(
                " to false: focused controls then show their tinted border, or a ring just inside their edge.",
            ),
        ]),
    ]
}

fn layers() -> Vec<Block> {
    vec![
        Block::Heading("Stacking order"),
        Block::Paragraph(vec![Plain(
            "Overlays never compete with the page: they are drawn after it, so nothing inside \
             a scroller or a card can cut them off. Top first:",
        )]),
        Block::Table(
            vec!["Layer", "Used for", "How"],
            rows(&[
                (
                    "Modal",
                    "Dialogs and drawers; the page behind is dimmed and inert",
                    "The window's dialog layer",
                ),
                (
                    "Overlays",
                    "Menus, popovers, tooltips, hover cards, pickers",
                    "Deferred and anchored to their trigger",
                ),
                (
                    "Toasts",
                    "Notifications in a corner of the window",
                    "The window's notification layer",
                ),
                ("Page", "Everything else", "In the order it is built"),
            ]),
        ),
        Block::Paragraph(vec![
            Plain(
                "Inside a component, small steps never leave the item: a sticky head, line numbers, a dragged thumb. A view of your own that floats uses ",
            ),
            Code("deferred(anchored())"),
            Plain(" the same way."),
        ]),
    ]
}
