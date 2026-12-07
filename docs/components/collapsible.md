# Collapsible

A single section that shows or hides part of its content. The children you
add are always visible, while the content set with `content` appears only
when the section is open.

## Import

```rust
use isonomic_ui::component::collapsible::Collapsible;
```

## Usage

### Basic use

Keep the open state in your view and pass it to `open`. Children stay on
screen in both states; whatever goes through `content` is shown only when
`open` is `true`. A button below the content flips the flag.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::collapsible::Collapsible;
use isonomic_ui::component::{IconName, Sizable as _, h_flex};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

struct ReleaseNotes {
    expanded: bool,
}

impl Render for ReleaseNotes {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let expanded = self.expanded;
        Collapsible::new()
            .max_w_96()
            .gap_2()
            .open(expanded)
            .child("Version 2.4 brings faster sync and a new export dialog.")
            .content(
                "Sync now batches small edits into one request. Export lets you pick \
                 a folder and a format before writing anything to disk.",
            )
            .child(
                h_flex().justify_center().child(
                    Button::new("release-notes-toggle")
                        .link()
                        .xsmall()
                        .icon(IconName::ChevronDown)
                        .label("Read the full notes")
                        .when(expanded, |button| {
                            button.icon(IconName::ChevronUp).label("Hide the details")
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.expanded = !this.expanded;
                            cx.notify();
                        })),
                ),
            )
    }
}
```

When `open` is `false`, the elements added through `content` are not drawn.

### Animated reveal

Give the section a stable `motion_id` and it grows to the measured height of
its content instead of appearing at once.

```rust
use isonomic_ui::component::collapsible::Collapsible;
use isonomic_ui::*;

fn advanced_options(open: bool) -> impl IntoElement {
    Collapsible::new()
        .motion_id("proxy-settings")
        .open(open)
        .content("Proxy host, port and the list of hosts to bypass.")
}
```

With a motion id the content is kept in the tree even when hidden, so its
height is known and the reveal can turn back smoothly if the section is toggled halfway through
opening. Without one, the content is added and removed immediately. Under
reduced motion the section jumps straight to its final height.

### A header that follows the reveal

`header` draws a row above everything else. Its closure receives how far the
section is open, from `0.0` to `1.0`, so a chevron can turn in step with the
height instead of snapping.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::collapsible::Collapsible;
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use isonomic_ui::*;

struct Shipping {
    open: bool,
}

impl Render for Shipping {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.open;
        let toggle = cx.listener(|this, _, _, cx| {
            this.open = !this.open;
            cx.notify();
        });
        Collapsible::new()
            .w_full()
            .motion_id("shipping")
            .open(open)
            .header(move |progress, _window, cx| {
                Button::new("shipping-toggle")
                    .ghost()
                    .w_full()
                    .accessibility_label(if open {
                        "Shipping options, expanded"
                    } else {
                        "Shipping options, collapsed"
                    })
                    .child("Shipping options")
                    .child(div().flex_1())
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .small()
                            .text_color(cx.theme().muted_foreground)
                            .rotate(percentage(0.5 * progress.clamp(0., 1.))),
                    )
                    .on_click(toggle)
            })
            .content("Standard, express or pickup from a nearby locker.")
    }
}
```
