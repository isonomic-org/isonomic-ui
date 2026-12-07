# File dropzone

A drop area for files, with a row per file that tracks its upload. Each row
carries a coloured type badge, a progress bar with an estimate of the time
left, and a Retry button when the upload fails. Files that break the rules
get a row too, saying in words why they were turned away.

## When to use

- Attaching documents, importing spreadsheets, collecting receipts or
  photos, and other places where people hand files to your application.
- Batches of files, where people want to tell at a glance which ones are
  finished, which are still going and which went wrong.

## When not to use

- Picking one avatar or logo: a plain picker with a preview weighs less.
- Transfers that keep going for many minutes in the background: give them a
  panel of their own that stays visible while people work elsewhere.

## Installation

The dropzone lives in the `isonomic-ui-extra` crate, which builds on
`isonomic-ui`. Add both to your application.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
isonomic-ui-extra = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui isonomic-ui-extra --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage

The dropzone is an entity that owns its list of files. Create it with
`cx.new`, set its rules, and subscribe to `FileDropzoneEvent`. For every
`Upload` event, start the transfer and report back with `set_progress`,
`finish` or `fail`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::file_dropzone::{FileDropzone, FileDropzoneEvent};

struct Attachments {
    dropzone: Entity<FileDropzone>,
    _events: Subscription,
}

impl Attachments {
    fn new(cx: &mut Context<Self>) -> Self {
        let dropzone = cx.new(|cx| {
            FileDropzone::new(cx)
                .accept([".pdf", ".docx", "image/*"])
                .max_size(8 * 1024 * 1024)
        });
        let _events = cx.subscribe(&dropzone, |this: &mut Self, _, event, cx| {
            if let FileDropzoneEvent::Upload(ids) = event {
                for id in ids.clone() {
                    this.dropzone
                        .update(cx, |dropzone, cx| dropzone.finish(id, cx));
                }
            }
        });
        Self { dropzone, _events }
    }
}

impl Render for Attachments {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w_full().child(self.dropzone.clone())
    }
}
```

## API reference

### FileDropzone

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FileDropzone::new` | `&mut Context<FileDropzone>` | none | Creates a dropzone that takes any file up to 25 MB. |
| `accept` | `IntoIterator<Item = impl AsRef<str>>` | any file | Extensions such as `".csv"`, or the families `"image/*"`, `"video/*"`, `"audio/*"` and `"text/*"`. Other files get a row that explains the refusal. |
| `max_size` | `u64` | 25 MB | The largest file taken, in bytes; bigger files are listed as too large. |
| `min_size` | `u64` | `0` | The smallest file taken, in bytes; `1` turns away empty files. |
| `max_files` | `usize` | no limit | How many files the list holds before new ones are refused. |
| `reject_duplicates` | `bool` | `false` | Refuses a file whose name and size match one already listed. |
| `hint` | `impl Into<SharedString>` | the rules | The line under the title; by default it names the accepted types and the size limit. |
| `items` | `&[UploadItem]` | none | The current rows, oldest first: id, name, path, size, status, progress, error and rejection. |
| `set_progress` / `finish` / `fail` | `usize`, `f32` / `usize` / `usize`, reason | none | Report on an upload: a fraction from 0 to 1, done, or failed with a short message. |
| `retry` / `remove` / `clear` | `usize` / `usize` / none | none | What the row buttons and the Clear button call. |

Your application hears about every change through `FileDropzoneEvent`:
`Upload(Vec<usize>)` for files to send, `Removed(usize)` when a row goes
(cancel its upload if it runs), and `Cleared` when the list is emptied.

[`FileDropzone`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/file_dropzone.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to the drop area, then to the Retry and Remove buttons of each row. |
| `Enter` / `Space` | On the drop area, opens the system file picker. |

## Accessibility

- The whole drop area acts as one button for the file picker; it is named
  "Choose files" followed by the accepted types and the size limit.
- Retry and Remove buttons carry the file's name in their labels, so a
  screen reader says which row they act on.
- Every refusal is spelled out in the row as text, not only shown by colour.

## Motion

- While files are dragged over it, the dashed outline and a faint wash take
  the accent colour when at least one file would be taken, and the danger
  colour when every one of them would be refused.
- The bar in each row fills as you report progress, and the time left is
  estimated from how long the upload has taken so far.

## Responsive behavior

- The card fills its container up to 520 pixels wide, and long file names
  are cut short with an ellipsis.
- Colours come from the active theme, so the dropzone follows light and
  dark mode on its own.

## Related

- [Attachment](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/attachment.rs):
  shows a file once it is attached to a message.
- [Image grid](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/image_grid.rs):
  previews uploaded pictures side by side.

## Overview

A target for dragging files into a conversation or a form. It checks each
file against the accepted types, the size limits, a file count and
duplicates, and lists every refusal with its reason.

## Usage with your data

Files can come from somewhere other than a drop, such as an image pasted
from the clipboard. `add_file` takes a name and a size, applies the same
rules and returns the row's id. A stricter dropzone shows each refusal:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::file_dropzone::{FileDropzone, UploadStatus};

const KB: u64 = 1024;

struct Receipts {
    dropzone: Entity<FileDropzone>,
}

impl Receipts {
    fn new(cx: &mut Context<Self>) -> Self {
        let dropzone = cx.new(|cx| {
            FileDropzone::new(cx)
                .accept(["image/*", ".pdf"])
                .max_size(5 * 1024 * KB)
                .min_size(1)
                .max_files(4)
                .reject_duplicates(true)
                .hint("Photos or PDF scans of your receipts")
        });
        dropzone.update(cx, |dropzone, cx| {
            let taxi = dropzone.add_file("taxi-march.jpg", 640 * KB, cx);
            dropzone.finish(taxi, cx);
            dropzone.add_file("taxi-march.jpg", 640 * KB, cx);
            dropzone.add_file("notes.txt", 3 * KB, cx);
            dropzone.add_file("empty-scan.pdf", 0, cx);
        });
        Self { dropzone }
    }

    fn refused(&self, cx: &App) -> Vec<String> {
        self.dropzone
            .read(cx)
            .items()
            .iter()
            .filter(|item| item.status() == UploadStatus::Rejected)
            .filter_map(|item| item.rejection().map(|reason| reason.message()))
            .collect()
    }
}

impl Render for Receipts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let refused = self.refused(cx).len();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.dropzone.clone())
            .child(format!("{refused} files turned away"))
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FileDropzoneEvent::Upload` | `Vec<usize>` | none | Files that passed the checks and should be sent now, or one that is retried. |
| `UploadItem::rejection` | `Option<&RejectReason>` | `None` | Why a file was refused: `WrongType`, `TooLarge`, `TooSmall`, `TooMany` or `Duplicate`. |
| `RejectReason::message` | `String` | none | The reason in words, as the row shows it. |
| `accept` | extensions or families | any file | The types taken. |
| `max_size` / `min_size` | `u64` | 25 MB / `0` | Bytes per file. |
| `max_files` | `usize` | no limit | Most files the list holds. |
| `hint` | `impl Into<SharedString>` | the rules | The line under the title. |
| `add_paths` | `IntoIterator<Item = PathBuf>` | none | Adds files from disk, as a drop or the picker does; folders are skipped. |
| `add_file` | name, `u64` | none | Adds a file that is not on disk and returns its id. |

`family_extensions("image/*")` returns the extensions a family stands for,
which helps when you check files yourself before handing them over.
