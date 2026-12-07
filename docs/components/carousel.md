# Carousel

A viewport that shows one or a few related items at a time and snaps to
each one. It scrolls across or down, answers the keyboard, the pointer and
trackpad swipes, can wrap from the last item back to the first, and lets
your application choose the selected item.

## Import

```rust
use isonomic_ui::Axis;
use isonomic_ui::component::carousel::{
    Carousel, CarouselContent, CarouselEvent, CarouselItem, CarouselNext, CarouselPagination,
    CarouselPaginationItem, CarouselPrevious, CarouselState,
};
```

## Usage

Make one `CarouselState` entity for the set of items and hand it to every
part of the carousel.

```rust
use isonomic_ui::component::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious, CarouselState,
};
use isonomic_ui::*;

struct Tips {
    slides: Entity<CarouselState>,
}

impl Tips {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            slides: cx.new(|_| CarouselState::new(3)),
        }
    }
}

impl Render for Tips {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let slides = &self.slides;
        Carousel::new("tips", slides)
            .child(
                CarouselContent::new(slides)
                    .child(CarouselItem::new("tip-search", 0, slides).child("Search with /"))
                    .child(CarouselItem::new("tip-pin", 1, slides).child("Pin a thread"))
                    .child(CarouselItem::new("tip-share", 2, slides).child("Share a link")),
            )
            .child(CarouselPrevious::new(slides))
            .child(CarouselNext::new(slides))
    }
}
```

`CarouselContent` is the viewport and lays the items out for snapping.
Each `CarouselItem` is one logical slide with its index. The previous and
next buttons turn themselves off at either end.

The item count in the state must match the number of `CarouselItem`
children placed directly in the content. One state, with its scroll
handle, drives exactly one viewport.

## Composition

A carousel is made of a content viewport, the items inside it, and any
controls you want next to it:

```text
Carousel
├── CarouselContent
│   ├── CarouselItem
│   └── CarouselItem
├── CarouselPrevious
└── CarouselNext
```

Size the whole carousel with `Styled` methods on its root, for example
`.w_full().max_w_96()`, or style `CarouselContent` when only the viewport
needs a set width or height. `track_style` is for the inner track alone,
such as spacing between items. The root stacks its children in a column
with a 16 px gap, so pagination placed after the content keeps its
distance; style the root differently for another layout.

## Multiple items

`CarouselItem` is `Styled`. Give it a flex basis to fit several items in
the viewport, and set the gap with a negative leading margin on the track
matched by leading padding on every item.

```rust
use isonomic_ui::component::carousel::{CarouselContent, CarouselItem, CarouselState};
use isonomic_ui::*;

fn album_strip(photos: &Entity<CarouselState>) -> impl IntoElement {
    CarouselContent::new(photos)
        .track_style(StyleRefinement::default().ml_neg_2())
        .children((0..8).map(|ix| {
            CarouselItem::new(("photo", ix), ix, photos)
                .flex_basis(relative(0.25))
                .pl_2()
                .child(format!("Photo {}", ix + 1))
        }))
}
```

The flex basis sets the item's geometry; it has nothing to do with the
`Size` that buttons and other controls use.

A horizontal carousel uses `.ml_neg_4()` on the track and `.pl_4()` on the
items out of the box; a vertical one uses `.mt_neg_4()` and `.pt_4()`.
Change both sides by the same step so the first item stays flush with the
viewport while the gap changes.

## Orientation

Choose the direction when you create the state:

```rust
use isonomic_ui::Axis;
use isonomic_ui::component::carousel::CarouselState;
use isonomic_ui::*;

fn upright(cx: &mut App) -> Entity<CarouselState> {
    cx.new(|_| CarouselState::new(4).with_axis(Axis::Vertical))
}
```

Left and Right move through a horizontal carousel, Up and Down through a
vertical one. A vertical `CarouselContent` needs a fixed height, since its
items fill that height and snap within it.

The carousel root is a tab stop of its own, so the keys work even without
any controls. Home selects the first item and End the last. A click inside
the carousel or on a control focuses it for the keyboard without drawing
the focus ring; the ring shows only when focus comes from the keyboard.

## Looping

Turn looping on to wrap from the last item to the first and back:

```rust
use isonomic_ui::component::carousel::CarouselState;
use isonomic_ui::*;

fn endless(cx: &mut App) -> Entity<CarouselState> {
    cx.new(|_| CarouselState::new(6).with_looping(true))
}
```

## Controlled selection

Your application can drive the selection. `with_selected_index` sets where
the carousel starts and `set_selected_index` moves it later. Subscribe to
`CarouselEvent::Change` to keep your own copy in step.

```rust
use isonomic_ui::component::carousel::{CarouselEvent, CarouselState};
use isonomic_ui::*;

struct Onboarding {
    steps: Entity<CarouselState>,
    current: usize,
    _watch: Subscription,
}

impl Onboarding {
    fn new(cx: &mut Context<Self>) -> Self {
        let steps = cx.new(|_| CarouselState::new(5).with_selected_index(2));
        let _watch = cx.subscribe(&steps, |this, _, event: &CarouselEvent, cx| {
            let CarouselEvent::Change(step) = event;
            this.current = *step;
            cx.notify();
        });
        Self {
            steps,
            current: 2,
            _watch,
        }
    }

    fn skip_to_end(&mut self, cx: &mut Context<Self>) {
        self.steps
            .update(cx, |steps, cx| steps.set_selected_index(4, cx));
    }
}
```

## Events

| Event | Description |
| --- | --- |
| `CarouselEvent::Change(usize)` | Sent when a person's navigation selects another item. |

The keys and the previous and next buttons go through the same state
change and send the same event. A swipe with the pointer or trackpad
settles on the nearest snap point when it ends. One notch of a mouse wheel
moves one item, and a swipe that starts at an end scrolls the surrounding
container instead.

## Pagination indicators

Pagination is optional and leaves the look to you. Build it from
`CarouselPaginationItem`s and style or fill each one as you like:

```rust
use isonomic_ui::component::carousel::{CarouselPagination, CarouselPaginationItem, CarouselState};
use isonomic_ui::*;

fn dots(pages: &Entity<CarouselState>, count: usize) -> impl IntoElement {
    CarouselPagination::new()
        .children((0..count).map(|ix| CarouselPaginationItem::new(("page-dot", ix), ix, pages)))
}
```

A pagination item selects its slide the same way the keys, the buttons
and swipes do.

## Control size

`CarouselPrevious`, `CarouselNext` and `CarouselPaginationItem` are
`Sizable`. Give the controls the same size when they should grow or shrink
together:

```rust
use isonomic_ui::component::carousel::{CarouselNext, CarouselPrevious, CarouselState};
use isonomic_ui::component::{Sizable as _, h_flex};
use isonomic_ui::*;

fn small_arrows(state: &Entity<CarouselState>) -> impl IntoElement {
    h_flex()
        .gap_1()
        .child(CarouselPrevious::new(state).small())
        .child(CarouselNext::new(state).small())
}
```

The arrows are medium by default and pagination items extra small.

## Custom controls

The previous and next controls are `ParentElement` and `Styled`. With no
children they show a chevron pointing the right way; add a child to
replace it while keeping their navigation and their disabled state at the
ends. Setting `accessibility_label` changes the hover hint as well as the
spoken name.

```rust
use isonomic_ui::component::carousel::{CarouselNext, CarouselPrevious, CarouselState};
use isonomic_ui::component::h_flex;
use isonomic_ui::*;

fn worded_arrows(state: &Entity<CarouselState>) -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(
            CarouselPrevious::new(state)
                .accessibility_label("Earlier chapter")
                .child("Earlier"),
        )
        .child(
            CarouselNext::new(state)
                .accessibility_label("Later chapter")
                .child("Later"),
        )
}
```

For a fully custom control, leave the part out and drive the state from
any button:

```rust
use isonomic_ui::component::Disableable as _;
use isonomic_ui::component::button::Button;
use isonomic_ui::component::carousel::CarouselState;
use isonomic_ui::*;

fn forward_button(state: &Entity<CarouselState>, cx: &App) -> impl IntoElement {
    let target = state.clone();
    Button::new("chapters-forward")
        .label("Keep reading")
        .disabled(!state.read(cx).has_next())
        .on_click(move |_event, _window, cx| {
            target.update(cx, |state, cx| {
                state.select_next(cx);
            });
        })
}
```

## Accessibility

The carousel is announced as a labelled region, and every item says where
it sits in the set ("Slide 2 of 5"). Pass `accessibility_label` to the
carousel when the default "Carousel" name does not say what it holds, or
to an item to replace its generated name.

The snap uses the theme's motion settings, so it follows the
application's preference for reduced motion.

