# GroupBox

A container that gathers related content under an optional title, such as
a block of form fields or one section of a settings page. It can sit
flat on the page, on a quiet filled well, or on a raised card, and it lays
its children out in a column with even spacing.

## Import

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants as _};
```

## Usage

### Basic GroupBox

Children stack top to bottom with a gap between them.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::component::group_box::GroupBox;
use isonomic_ui::*;

fn alerts() -> impl IntoElement {
    GroupBox::new()
        .child("Alerts")
        .child(Checkbox::new("alert-deploys").label("Deploys"))
        .child(
            Checkbox::new("alert-incidents")
                .label("Incidents")
                .checked(true),
        )
        .child(Button::new("alerts-apply").primary().label("Apply"))
}
```

### GroupBox Variants

`GroupBoxVariants` adds one method per variant:

- `normal()`: the default, with no surface behind the children
- `fill()`: a quiet filled well with padding
- `outline()`: a raised card on the page background, edged by a fine ring
  and a soft shadow, with padding

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn variants() -> impl IntoElement {
    v_flex()
        .gap_6()
        .child(GroupBox::new().normal().child("Straight on the page"))
        .child(
            GroupBox::new()
                .fill()
                .title("Billing")
                .child("On a filled well"),
        )
        .child(
            GroupBox::new()
                .outline()
                .title("Security")
                .child("On a raised card"),
        )
}
```

To choose the variant from data, pass a `GroupBoxVariant` to `with_variant`.
`GroupBoxVariant::from_str` reads `"fill"` and `"outline"`, and anything else
as `Normal`.

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants as _};
use isonomic_ui::*;

fn from_setting(style: &str) -> impl IntoElement {
    GroupBox::new()
        .with_variant(GroupBoxVariant::from_str(style))
        .title("Workspace")
        .child("Follows the saved style.")
}
```

### With Title

The title sits above the surface in small muted text. It takes any element,
not only text.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::component::h_flex;
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn profile_visibility(hidden: bool) -> impl IntoElement {
    GroupBox::new()
        .fill()
        .title("Profile")
        .child(
            h_flex()
                .justify_between()
                .child("Hide my profile from search")
                .child(Switch::new("profile-hidden").checked(hidden)),
        )
        .child(Button::new("profile-save").primary().label("Save profile"))
}
```

### Footer outside the surface

`footer` adds a note under the well or card rather than inside it. It lines
up with the title, sits 8 px below the surface and is drawn as small muted
text, so a plain string is enough. `content_style` does not reach it.

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::*;

fn sync_settings() -> impl IntoElement {
    GroupBox::new()
        .fill()
        .title("Sync")
        .child("Sync drafts across devices")
        .footer("Drafts older than a year are not synced.")
}
```

### Custom ID

Without an id every group box shares the same one. Set your own when a page
holds several, or when something needs to find this one.

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::*;

fn api_keys() -> impl IntoElement {
    GroupBox::new()
        .id("api-keys")
        .outline()
        .title("API keys")
        .child("Two keys are active.")
}
```

### Custom Title Styling

`title_style` takes a `StyleRefinement` that is laid over the title's own
style.

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::component::{ActiveTheme as _, StyledExt as _};
use isonomic_ui::*;

fn loud_title(cx: &App) -> impl IntoElement {
    GroupBox::new()
        .outline()
        .title("Danger zone")
        .title_style(
            StyleRefinement::default()
                .font_bold()
                .text_color(cx.theme().danger)
                .px_1(),
        )
        .child("Deleting the project cannot be undone.")
}
```

### Custom Content Styling

`content_style` restyles the surface that holds the children: its padding,
corners, border or background.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::*;

fn framed_content(cx: &App) -> impl IntoElement {
    GroupBox::new()
        .fill()
        .title("Release notes")
        .content_style(
            StyleRefinement::default()
                .p_6()
                .rounded_lg()
                .border_1()
                .border_color(cx.theme().primary),
        )
        .child("Faster search, and exports keep your column order.")
}
```

### Complex Example

Root styles, a styled title, a styled surface and several rows together.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use isonomic_ui::*;

fn toggle_row(id: &'static str, label: &'static str, on: bool) -> impl IntoElement {
    h_flex()
        .justify_between()
        .child(label)
        .child(Switch::new(id).checked(on))
}

fn digest_settings(cx: &App) -> impl IntoElement {
    GroupBox::new()
        .id("digest-settings")
        .outline()
        .p_4()
        .rounded_lg()
        .bg(cx.theme().group_box)
        .title("Daily digest")
        .title_style(StyleRefinement::default().font_semibold().px_2())
        .content_style(StyleRefinement::default().px_5().py_4().border_1())
        .child(
            v_flex()
                .gap_3()
                .child(toggle_row("digest-mentions", "Mentions", true))
                .child(toggle_row("digest-reviews", "Review requests", true))
                .child(toggle_row("digest-releases", "Releases", false)),
        )
        .child(
            h_flex()
                .justify_end()
                .gap_2()
                .child(Button::new("digest-reset").label("Reset"))
                .child(Button::new("digest-save").primary().label("Save digest")),
        )
}
```

## Examples

### Form Section

Inputs keep their text in an `InputState` entity, so a form section lives in
a view that owns them.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

struct ShippingAddress {
    street: Entity<InputState>,
    city: Entity<InputState>,
    postcode: Entity<InputState>,
}

impl ShippingAddress {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            street: cx.new(|cx| InputState::new(window, cx).placeholder("Street and number")),
            city: cx.new(|cx| InputState::new(window, cx).placeholder("City")),
            postcode: cx.new(|cx| InputState::new(window, cx).placeholder("Postcode")),
        }
    }
}

impl Render for ShippingAddress {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        GroupBox::new().fill().title("Shipping address").child(
            v_flex()
                .gap_3()
                .child(Input::new(&self.street))
                .child(
                    h_flex()
                        .gap_2()
                        .child(Input::new(&self.city))
                        .child(Input::new(&self.postcode)),
                )
                .child(
                    h_flex().justify_end().child(
                        Button::new("address-save")
                            .primary()
                            .label("Use this address"),
                    ),
                ),
        )
    }
}
```

### Settings Panel

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::component::label::Label;
use isonomic_ui::component::radio::{Radio, RadioGroup};
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

fn editor_settings(density: usize, wrap: bool) -> impl IntoElement {
    GroupBox::new().outline().title("Editor").child(
        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .child(Label::new("Density"))
                    .child(
                        RadioGroup::horizontal("editor-density")
                            .selected_index(Some(density))
                            .child(Radio::new("density-compact").label("Compact"))
                            .child(Radio::new("density-cozy").label("Cozy"))
                            .child(Radio::new("density-roomy").label("Roomy")),
                    ),
            )
            .child(
                h_flex()
                    .justify_between()
                    .child(Label::new("Wrap long lines"))
                    .child(Switch::new("editor-wrap").checked(wrap)),
            ),
    )
}
```

### Subscription Management

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::component::group_box::GroupBox;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

fn topics() -> impl IntoElement {
    GroupBox::new()
        .title("Topics you follow")
        .child(
            v_flex()
                .gap_2()
                .child(
                    Checkbox::new("topic-design")
                        .label("Design reviews")
                        .checked(true),
                )
                .child(Checkbox::new("topic-infra").label("Infrastructure"))
                .child(Checkbox::new("topic-hiring").label("Hiring"))
                .child(Checkbox::new("topic-social").label("Social events")),
        )
        .child(
            h_flex()
                .justify_between()
                .child(Button::new("topics-none").link().label("Follow none"))
                .child(Button::new("topics-save").primary().label("Save topics")),
        )
}
```

### Without Title

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::component::h_flex;
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn passkeys(enabled: bool) -> impl IntoElement {
    GroupBox::new().outline().child(
        h_flex()
            .justify_between()
            .items_center()
            .child("Sign in with a passkey")
            .child(Switch::new("passkeys").checked(enabled)),
    )
}
```

## Styling

The variants cover the common looks; on top of them, `Styled` methods change
the root (title and surface together), `title_style` the title and
`content_style` the surface.

### Theme Integration

The filled well uses the theme's `group_box` colour and the text on it
`group_box_foreground`. Reuse them to match other surfaces to it.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::*;

fn tinted(cx: &App) -> impl IntoElement {
    GroupBox::new()
        .fill()
        .title("Usage this month")
        .content_style(StyleRefinement::default().text_color(cx.theme().group_box_foreground))
        .child("4,120 of 10,000 requests")
}
```

### Custom Appearance

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::component::{ActiveTheme as _, StyledExt as _};
use isonomic_ui::*;

fn accent_box(cx: &App) -> impl IntoElement {
    GroupBox::new()
        .outline()
        .content_style(
            StyleRefinement::default()
                .border_2()
                .border_color(cx.theme().accent)
                .rounded(cx.theme().radius_lg),
        )
        .title("Beta features")
        .title_style(
            StyleRefinement::default()
                .text_color(cx.theme().accent_foreground)
                .font_bold(),
        )
        .child("Try new tools before everyone else.")
}
```

## Best Practices

1. **Name the group**: give every group of form controls a short title that
   says what they have in common
2. **Pick the variant by weight**: `fill()` for a main block of content,
   `outline()` for a card that stands apart, `normal()` when spacing alone
   is enough
3. **Keep the hierarchy shallow**: a page of nested boxes is harder to scan
   than a few clear sections
4. **Group only what belongs together**: unrelated controls in one box
   suggest a link that is not there
5. **Mind the outside**: the box spaces its own children, but the space
   between boxes is up to the layout around them
6. **Let it stretch**: the box fills the width it is given, so size it
   through its parent

## Related Components

- **Form**: put group boxes inside a form to split it into sections
- **Dialog**: a group box helps organise a dialog with several parts
- **Accordion**: when sections should fold away, use an accordion instead
- **Card**: for a container with more presence, a header and actions

[Source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/group_box.rs)
of the group box.
