// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The transfer list, cascading picker, week scheduler, Gantt chart, QR
//! code and image viewer in a headless window: pressing, keys, what a
//! screen reader hears and the cursor each pressable part shows.

use std::{cell::RefCell, rc::Rc};

use isonomic_ui::{
    AnyElement, App, AppContext as _, Bounds, Context, CursorStyle, ElementId, IntoElement,
    ParentElement as _, Point, Render, Role, SharedString, Styled as _, TestAppContext, Window,
    WindowBounds, WindowHandle, WindowOptions, base::Root, div, px, size, test::TestWindowExt as _,
};
use isonomic_ui_extra::{
    cascading_picker::{CascadeOption, CascadingPicker},
    gantt_chart::{GanttChart, GanttTask},
    image_viewer::{ImageViewer, ViewerImage},
    qr_code::QrCode,
    transfer_list::{TransferItem, TransferList},
    week_scheduler::{ScheduleEvent, WeekScheduler},
};

#[derive(Default)]
struct Shared {
    log: Vec<String>,
    chosen: Vec<SharedString>,
    path: Vec<SharedString>,
    open: Option<usize>,
}

type Build = Rc<dyn Fn(Rc<RefCell<Shared>>, &mut Window, &mut App) -> AnyElement>;

struct Harness {
    shared: Rc<RefCell<Shared>>,
    build: Build,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .p_4()
            .child((self.build)(self.shared.clone(), window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    shared: Shared,
    build: impl Fn(Rc<RefCell<Shared>>, &mut Window, &mut App) -> AnyElement + 'static,
) -> (WindowHandle<Root>, Rc<RefCell<Shared>>) {
    let shared = Rc::new(RefCell::new(shared));
    let inner = shared.clone();
    let build: Build = Rc::new(build);
    cx.update(isonomic_ui::init);
    let window = cx.update(|cx| {
        isonomic_ui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Point::default(),
                    size: size(px(1100.), px(760.)),
                })),
                ..Default::default()
            },
            cx,
            move |_, cx| {
                cx.new(|_| Harness {
                    shared: inner,
                    build,
                })
            },
        )
        .expect("open test window")
        .0
        .downcast::<Root>()
        .expect("Base Root")
    });
    (window, shared)
}

fn act(
    cx: &mut TestAppContext,
    window: WindowHandle<Root>,
    f: impl FnOnce(&mut Window, &mut isonomic_ui::App),
) {
    cx.update_window(window.into(), |_, window, cx| f(window, cx))
        .unwrap();
    cx.run_until_parked();
}

fn look<R>(
    cx: &mut TestAppContext,
    window: WindowHandle<Root>,
    f: impl FnOnce(&mut Window) -> R,
) -> R {
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        f(window)
    })
    .unwrap()
}

fn part(id: &'static str, part: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(ElementId::from(id).into(), part.into())
}

fn ids(list: &[&str]) -> Vec<SharedString> {
    list.iter()
        .map(|s| SharedString::from(s.to_string()))
        .collect()
}

#[isonomic_ui::test]
fn the_transfer_list_moves_checked_rows(cx: &mut TestAppContext) {
    let (window, shared) = open(
        cx,
        Shared {
            chosen: ids(&["c"]),
            ..Default::default()
        },
        |shared, _, _| {
            let items = vec![
                TransferItem::new("a", "Ada"),
                TransferItem::new("b", "Ben"),
                TransferItem::new("c", "Cy"),
                TransferItem::new("d", "Dee").disabled(true),
            ];
            let chosen = shared.borrow().chosen.clone();
            TransferList::new("people", items, chosen)
                .on_change(move |next, window, _| {
                    shared.borrow_mut().chosen = next;
                    window.refresh();
                })
                .into_any_element()
        },
    );
    look(cx, window, |w| {
        assert!(w.find(part("people", "row-a")).shows_pointer());
        assert_eq!(
            w.find(part("people", "row-d")).cursor(),
            Some(CursorStyle::Arrow),
            "a held item shows the arrow"
        );
        assert_eq!(w.find(part("people", "source")).role(), Some(Role::List));
    });

    act(cx, window, |w, cx| w.click(part("people", "row-b"), cx));
    look(cx, window, |w| {
        assert_eq!(w.find(part("people", "row-b")).selected(), Some(true));
    });
    act(cx, window, |w, cx| {
        w.click(part("people", "move-right"), cx)
    });
    assert_eq!(
        shared.borrow().chosen,
        ids(&["b", "c"]),
        "kept in the given order"
    );

    act(cx, window, |w, cx| {
        w.click(part("people", "move-all-left"), cx)
    });
    assert!(shared.borrow().chosen.is_empty());
    act(cx, window, |w, cx| {
        w.click(part("people", "move-all-right"), cx)
    });
    assert_eq!(
        shared.borrow().chosen,
        ids(&["a", "b", "c"]),
        "the held item stays"
    );
}

fn offices() -> Vec<CascadeOption> {
    vec![
        CascadeOption::new("eu", "Europe").children(vec![
            CascadeOption::new("fr", "France").children(vec![
                CascadeOption::new("par", "Paris"),
                CascadeOption::new("lyo", "Lyon"),
            ]),
            CascadeOption::new("de", "Germany"),
        ]),
        CascadeOption::new("remote", "Remote"),
    ]
}

fn picker(shared: Rc<RefCell<Shared>>, _: &mut Window, _: &mut App) -> AnyElement {
    let path = shared.borrow().path.clone();
    CascadingPicker::new("office", offices(), path)
        .label("Office")
        .on_change(move |next, window, _| {
            shared.borrow_mut().path = next;
            window.refresh();
        })
        .into_any_element()
}

#[isonomic_ui::test]
fn the_cascading_picker_picks_a_leaf_by_pointer(cx: &mut TestAppContext) {
    let (window, shared) = open(cx, Shared::default(), picker);
    let field = part("office", "field");
    assert_eq!(
        look(cx, window, |w| w
            .find(field.clone())
            .label()
            .map(str::to_string)),
        Some("Office: none".into())
    );
    act(cx, window, |w, cx| w.click(field.clone(), cx));
    look(cx, window, |w| {
        assert!(w.find(part("office", "item-0-eu")).shows_pointer());
        assert!(
            w.try_find(part("office", "item-1-fr")).is_none(),
            "one column at first"
        );
    });
    act(cx, window, |w, cx| w.click(part("office", "item-0-eu"), cx));
    act(cx, window, |w, cx| w.click(part("office", "item-1-fr"), cx));
    assert!(
        shared.borrow().path.is_empty(),
        "a branch only opens a column"
    );
    act(cx, window, |w, cx| {
        w.click(part("office", "item-2-par"), cx)
    });
    assert_eq!(shared.borrow().path, ids(&["eu", "fr", "par"]));
    look(cx, window, |w| {
        assert_eq!(
            w.find(field.clone()).label(),
            Some("Office: Europe / France / Paris")
        );
        assert!(
            w.try_find(part("office", "item-0-eu")).is_none(),
            "picking closes it"
        );
    });
}

#[isonomic_ui::test]
fn the_cascading_picker_follows_the_arrow_keys(cx: &mut TestAppContext) {
    let (window, shared) = open(cx, Shared::default(), picker);
    act(cx, window, |w, cx| w.click(part("office", "field"), cx));
    for key in ["down", "right", "right", "down", "enter"] {
        act(cx, window, |w, cx| w.press(key, cx));
    }
    assert_eq!(shared.borrow().path, ids(&["eu", "fr", "lyo"]));

    // Reopening starts from the picked path; Left goes back a level.
    act(cx, window, |w, cx| w.click(part("office", "field"), cx));
    for key in ["left", "left", "down", "enter"] {
        act(cx, window, |w, cx| w.press(key, cx));
    }
    assert_eq!(shared.borrow().path, ids(&["remote"]));
}

#[isonomic_ui::test]
fn the_scheduler_reports_slots_and_events(cx: &mut TestAppContext) {
    let (window, shared) = open(cx, Shared::default(), |shared, _, _| {
        let (slot, event) = (shared.clone(), shared);
        WeekScheduler::new(
            "week",
            vec!["Mon 7".into(), "Tue 8".into()],
            vec![
                ScheduleEvent::new("standup", "Standup", 1, 9 * 60, 9 * 60 + 30),
                ScheduleEvent::new("review", "Review", 1, 9 * 60, 10 * 60),
            ],
        )
        .hours(8, 12)
        .on_slot_click(move |day, minute, _, _| {
            slot.borrow_mut().log.push(format!("slot {day} {minute}"))
        })
        .on_event_click(move |id, _, _| event.borrow_mut().log.push(format!("event {id}")))
        .into_any_element()
    });
    look(cx, window, |w| {
        let slot = w.find(part("week", "slot-0-570"));
        assert!(slot.shows_pointer());
        assert_eq!(slot.label(), Some("Mon 7, 9:30"));
        let event = w.find(part("week", "event-standup"));
        assert!(event.shows_pointer());
        assert_eq!(event.label(), Some("Standup, Tue 8, 9:00 to 9:30"));
        // Overlapping events share the column side by side, the longer first.
        let longer = w.find(part("week", "event-review"));
        assert!(longer.bounds().right() <= event.bounds().left() + px(1.));
        assert!(longer.bounds().size.height > event.bounds().size.height);
    });
    act(cx, window, |w, cx| w.click(part("week", "slot-0-570"), cx));
    act(cx, window, |w, cx| {
        w.click(part("week", "event-review"), cx)
    });
    assert_eq!(shared.borrow().log, vec!["slot 0 570", "event review"]);
}

#[isonomic_ui::test]
fn the_gantt_chart_reports_pressed_tasks(cx: &mut TestAppContext) {
    let (window, shared) = open(cx, Shared::default(), |shared, _, _| {
        GanttChart::new(
            "plan",
            vec![
                GanttTask::new("design", "Design", 0, 4).progress(0.5),
                GanttTask::new("build", "Build", 4, 9).depends_on(["design"]),
                GanttTask::milestone("ship", "Ship", 10).depends_on(["build"]),
            ],
        )
        .on_task_click(move |id, _, _| shared.borrow_mut().log.push(id.to_string()))
        .into_any_element()
    });
    look(cx, window, |w| {
        let bar = w.find(part("plan", "bar-design"));
        assert!(bar.shows_pointer());
        assert_eq!(bar.role(), Some(Role::Button));
        assert_eq!(
            bar.label(),
            Some("Design, Day 0 to Day 3, 50 per cent done")
        );
        assert!(w.find(part("plan", "name-build")).shows_pointer());
        let (design, build) = (
            w.find(part("plan", "bar-design")).bounds(),
            w.find(part("plan", "bar-build")).bounds(),
        );
        assert!(design.right() <= build.left(), "bars follow the day scale");
        assert_eq!(
            w.find(part("plan", "bar-ship")).label(),
            Some("Ship, milestone, Day 10")
        );
    });
    act(cx, window, |w, cx| w.click(part("plan", "bar-build"), cx));
    act(cx, window, |w, cx| w.click(part("plan", "name-ship"), cx));
    assert_eq!(shared.borrow().log, vec!["build", "ship"]);
}

#[isonomic_ui::test]
fn a_qr_code_is_an_image_unless_it_can_be_pressed(cx: &mut TestAppContext) {
    let (window, shared) = open(cx, Shared::default(), |shared, _, _| {
        div()
            .flex()
            .gap_4()
            .child(QrCode::new("still", "HELLO WORLD").label("Order"))
            .child(
                QrCode::new("copy", "https://isonomic.com")
                    .label("Invite link")
                    .on_click(move |_, _, _| shared.borrow_mut().log.push("copied".into())),
            )
            .into_any_element()
    });
    look(cx, window, |w| {
        let still = w.find("still");
        assert_eq!(still.role(), Some(Role::Image));
        assert_eq!(still.label(), Some("Order: HELLO WORLD"));
        assert!(!still.shows_pointer());
        let copy = w.find("copy");
        assert_eq!(copy.role(), Some(Role::Button));
        assert!(copy.shows_pointer());
    });
    act(cx, window, |w, cx| w.click("copy", cx));
    assert_eq!(shared.borrow().log, vec!["copied"]);
}

fn viewer(shared: Rc<RefCell<Shared>>, _: &mut Window, _: &mut App) -> AnyElement {
    let Some(ix) = shared.borrow().open else {
        return div().into_any_element();
    };
    let images = ["one.png", "two.png", "three.png"]
        .iter()
        .map(|name| ViewerImage::new(SharedString::from(*name), format!("Receipt {name}")))
        .collect();
    let (close, step) = (shared.clone(), shared);
    ImageViewer::new("viewer", images, ix)
        .on_close(move |window, _| {
            close.borrow_mut().open = None;
            window.refresh();
        })
        .on_index_change(move |ix, window, _| {
            step.borrow_mut().open = Some(ix);
            window.refresh();
        })
        .into_any_element()
}

#[isonomic_ui::test]
fn the_image_viewer_zooms_pans_steps_and_closes(cx: &mut TestAppContext) {
    let (window, shared) = open(
        cx,
        Shared {
            open: Some(0),
            ..Default::default()
        },
        viewer,
    );
    let fit = part("viewer", "fit");
    let stage = part("viewer", "stage");
    look(cx, window, |w| {
        assert_eq!(w.find("viewer").role(), Some(Role::Dialog));
        assert_eq!(w.find("viewer").focused(), Some(true), "it takes focus");
        assert_eq!(w.find(fit.clone()).label(), Some("Zoom Fit. Fit to window"));
        assert_eq!(w.find(stage.clone()).cursor(), Some(CursorStyle::Arrow));
        assert_eq!(w.find(part("viewer", "position")).label(), Some("1 of 3"));
    });

    act(cx, window, |w, cx| w.press("+", cx));
    look(cx, window, |w| {
        assert_eq!(
            w.find(fit.clone()).label(),
            Some("Zoom 150%. Fit to window")
        );
        assert_eq!(
            w.find(stage.clone()).cursor(),
            Some(CursorStyle::OpenHand),
            "a zoomed image is dragged"
        );
    });
    // Zoomed, the arrows pan rather than step.
    act(cx, window, |w, cx| w.press("right", cx));
    assert_eq!(shared.borrow().open, Some(0));

    // A drag that leaves the stage keeps panning and lets go where it ends.
    let image = part("viewer", "image");
    let (from, below, before) = look(cx, window, |w| {
        let stage = w.find(stage.clone()).bounds();
        let below = Point::new(stage.center().x, stage.bottom() + px(40.));
        (stage.center(), below, w.find(image.clone()).bounds().origin)
    });
    act(cx, window, |w, cx| w.drag(from, below, cx));
    look(cx, window, |w| {
        assert!(
            w.find(image.clone()).bounds().origin.y > before.y,
            "dragging down moves the image down"
        );
        assert_eq!(
            w.find(stage.clone()).cursor(),
            Some(CursorStyle::OpenHand),
            "released outside the stage, the hand opens again"
        );
    });
    let after = look(cx, window, |w| w.find(image.clone()).bounds().origin);
    act(cx, window, |w, cx| w.hover(stage.clone(), cx));
    look(cx, window, |w| {
        assert_eq!(
            w.find(image.clone()).bounds().origin,
            after,
            "moving without a button held does not pan"
        );
    });

    act(cx, window, |w, cx| w.click(part("viewer", "zoom-in"), cx));
    look(cx, window, |w| {
        assert_eq!(
            w.find(fit.clone()).label(),
            Some("Zoom 225%. Fit to window")
        );
    });
    act(cx, window, |w, cx| w.press("0", cx));
    look(cx, window, |w| {
        assert_eq!(w.find(fit.clone()).label(), Some("Zoom Fit. Fit to window"));
    });

    act(cx, window, |w, cx| w.press("right", cx));
    assert_eq!(shared.borrow().open, Some(1));
    act(cx, window, |w, cx| w.click(part("viewer", "next"), cx));
    assert_eq!(shared.borrow().open, Some(2));
    look(cx, window, |w| {
        assert_eq!(w.find(part("viewer", "position")).label(), Some("3 of 3"));
    });

    act(cx, window, |w, cx| w.press("escape", cx));
    assert_eq!(shared.borrow().open, None);
}
