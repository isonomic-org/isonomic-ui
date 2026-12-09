# Pointer input

What the pointing device reports beyond a position: how hard a stylus
presses, how it leans, and whether the pointer is a mouse, a pen, an eraser
or a finger. A drawing surface uses it to vary the width of a stroke.

## Usage

Read a `PointerSample` inside a mouse listener, for the event being handled:

```rust
use isonomic_ui::base::{PointerEventExt as _, PointerKind, PressureWidth};
use isonomic_ui::*;

fn drawing_surface() -> impl IntoElement {
    div().size_full().on_mouse_move(|event, _, _| {
        let sample = event.pointer_sample();
        let width = PressureWidth::new(px(1.), px(8.)).width(&sample);
        let erasing = sample.kind == PointerKind::Eraser;
        // Extend the stroke to `event.position` with `width`.
        let _ = (width, erasing);
    })
}
```

`pointer_sample` is there on mouse down, move and up events. Call it inside
the listener: the reading is the one for the event being handled at that
moment.

## Defaults

A device that measures nothing reports a mouse that stands upright, with a
pressure of 0.5 while a button is held and 0 otherwise, and `has_pressure`
false. A width computed from a mouse therefore lands in the middle of the
range, so the same drawing code serves a mouse and a pen.

Pressure, tilt and twist are read from a stylus on macOS and Windows.

- On macOS, the end of the stylus near the tablet is taken from the proximity
  events the system sends as it comes into range, whichever application is in
  front: the eraser end reports `Eraser`, the writing tip `Pen`. A stylus
  already in range when the application starts reads as a `Pen` until it
  leaves and comes back.
- On Windows, the readings come from the pen information of the system's
  pointer messages, and the eraser end reports `Eraser`. A value the pen does
  not measure keeps its default.

Touch is not told apart yet. On other systems every event reports the
defaults.

## Pressure to width

`PressureWidth` maps pressure onto a range of widths. A curve above 1 keeps a
light touch thin for longer; below 1 the stroke widens early.

```rust
use isonomic_ui::base::{PointerSample, PressureWidth};
use isonomic_ui::*;

fn widths() -> (Pixels, Pixels) {
    let width = PressureWidth::new(px(1.), px(12.)).curve(2.);
    (
        width.width(&PointerSample::pen(0.25)),
        width.width(&PointerSample::mouse(true)),
    )
}
```

## A device of your own, and tests

An application that reads a device itself, or a test, sets the sample every
later event reports on that thread, and clears it again with `None`. As with
a real device, an event with no button held reports a pressure of 0.

```rust
use isonomic_ui::base::{PointerSample, set_pointer_sample_override};

fn pretend_pen() {
    let sample = PointerSample::pen(0.8).with_tilt(20., -10.).with_twist(45.);
    set_pointer_sample_override(Some(sample));
    // ... deliver pointer events ...
    set_pointer_sample_override(None);
}
```

## Checking a stylus by hand

The Pointer Input page of the gallery shows what the stylus reports. Below
the drawing pad, Tilt gives `tilt_x` and `tilt_y`, and Leans shows the lean
on a dial: its hand points the way the top of the stylus leans, seen from
above, so down is toward you, and it grows as the stylus leans further.
With a tablet, check:

1. Hold the stylus upright over the pad. Leans reads "upright" and Tilt reads
   about 0°, 0°.
2. Lean the top of the stylus toward you. The hand points down, Leans reads
   "toward you" and the second Tilt value is positive. Away from you, it is
   negative and the hand points up.
3. Lean it to the right. The hand points right, Leans reads "right" and the
   first Tilt value is positive.
4. Hold it at 45° from upright, leaning right, against a set square. The
   first Tilt value and the degrees from upright read about 45. Note the
   values at the steepest lean the tablet reports, too.
5. Turn the stylus over, eraser end down. Kind reads Eraser; turned back, it
   reads Pen. Then, with the eraser end in range, switch to another
   application, turn the stylus over there and come back: Kind reads Pen.
6. Press lightly, then hard. Pressure goes from near 0 to near 1, and the
   stroke widens.

A reading the other way round in step 2 or 3, or far from 45 in step 4, is
a fault in that system's reader.

## Options

| Item | What it does |
|---|---|
| `PointerEventExt::pointer_sample` | The device's state for a mouse down, move or up event. |
| `kind` | `Mouse`, `Pen`, `Eraser` or `Touch`. |
| `pressure` | How hard the pointer presses, 0 to 1. |
| `has_pressure` | Whether the device measures pressure. |
| `tilt_x`, `tilt_y` | Lean in degrees from upright, -90 to 90: positive to the right, and toward the user. |
| `twist` | Rotation around the stylus's own axis in degrees, 0 up to 360. |
| `altitude`, `azimuth` | The same lean as an angle above the surface (90 is upright) and a direction (0 to the right, 90 toward the user). |
| `with_kind`, `with_tilt`, `with_twist` | The same sample with another kind, lean or twist, kept in range. |
| `with_altitude_azimuth` | The same sample with its lean set from an altitude and an azimuth. |
| `is_stylus` | Whether the event comes from either end of a stylus. |
| `PointerSample::mouse`, `PointerSample::pen` | A sample with the defaults, or of an upright pen at a pressure. |
| `PressureWidth::new` | Widths from the first value at no pressure to the second at full pressure. |
| `PressureWidth::curve` | The exponent of the response; 1 is linear. |
| `PressureWidth::width` | The width for a sample. |
| `set_pointer_sample_override` | The sample every later event reports on this thread, until cleared. |
