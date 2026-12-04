# Isonomic UI feature checklist

Every feature of the library, with its status. **Done** means built, in the
gallery and tested. **Partial** means built with a known gap, named beside
it. **Missing** means not built yet. Open QA issues are tracked in
`qa/review/issues.json`; the cursor and hover rule is checked by
`crates/ui/tests/cursor_rule.rs`.

Paths are relative to `crates/`. `extra:` names a file in `extra/src`.

## Foundations

| # | Feature | Status | Where |
|---|---|---|---|
| 1 | Theme: light and dark, registry, JSON themes, hot reload | Done | `component/src/theme` |
| 2 | Design tokens (colour, radius, spacing, motion) | Done | `base/src/theme_tokens.rs` |
| 3 | Typography roles and the IBM Plex typefaces | Done | `component/src/look.rs`, `assets` |
| 4 | Icon set (IBM Carbon) by `IconName` | Done | `component/src/icon.rs`, `assets` |
| 5 | Motion presets and reduced motion | Done | `base/src/motion.rs`, `base/src/reduce_motion.rs` |
| 6 | Right-to-left layout direction | Done | `base/src/layout_direction.rs` |
| 7 | Keyboard focus ring, focus trap | Done | `base/src/focus_trap.rs` |
| 8 | Cursor rule: pointing hand, grab, resize, arrow when disabled | Done | `base/src/pressable.rs` |
| 9 | Hover and press tint for plain pressables | Done | `component/src/press_tint.rs` |
| 10 | Accessibility tree (roles, names, values) on every platform | Done | `base/src/macos_accessibility.rs`, `qa/runner/probe` |
| 11 | Localised strings | Done | `component/locales/ui.yml` |
| 12 | Headless test API (find, click, press, input) | Done | `ui/src/test.rs` |
| 13 | Window frame: title bar, border, root | Done | `component/src/title_bar.rs`, `window_border.rs`, `root.rs` |
| 14 | Inspector | Done | `component/src/inspector.rs` |

## Actions

| # | Feature | Status | Where |
|---|---|---|---|
| 15 | Button: variants, sizes, icon, loading, disabled | Done | `component/src/button/button.rs` |
| 16 | Button group | Done | `component/src/button/button_group.rs` |
| 17 | Dropdown button | Done | `component/src/button/dropdown_button.rs` |
| 18 | Toggle and toggle group | Partial: the base group has no accessible name (issue 368) | `component/src/button/toggle.rs`, `base/src/toggle_group.rs` |
| 19 | Link | Done | `component/src/link.rs` |
| 20 | Copy to clipboard | Done | `component/src/clipboard.rs` |
| 21 | Keyboard key caps and shortcut hints | Done | `component/src/kbd.rs`, `extra:shortcut_keys.rs` |
| 22 | Confirm popover (confirm beside the button) | Done | `extra:confirm_popover.rs` |
| 23 | Back to top button | Done | `extra:back_to_top.rs` |

## Form inputs

| # | Feature | Status | Where |
|---|---|---|---|
| 24 | Text input: prefix, suffix, clear, masked | Done | `component/src/input/input.rs` |
| 25 | Textarea | Done | `component/src/input/textarea.rs` |
| 26 | Input group | Done | `component/src/input/group.rs` |
| 27 | Number input and amount stepper | Done | `component/src/input/number_input.rs`, `extra:amount_stepper.rs` |
| 28 | One-time code input | Done | `component/src/input/otp_input.rs` |
| 29 | Search input | Done | `component/src/input/search.rs` |
| 30 | Tag and token input | Done | `extra:tag_input.rs`, `component/src/input/token.rs` |
| 31 | Completions and suggestions under a field | Done | `component/src/input/popovers` |
| 32 | Spell checking | Done | `component/src/input` |
| 33 | Code editor: highlighting, diagnostics, line decorations | Done | `component/src/input/editor.rs`, `component/src/highlighter` |
| 34 | Inline edit | Done | `component/src/inline_edit.rs` |
| 35 | Form, field and label | Done | `component/src/form` |
| 36 | Shortcut recorder | Done | `extra:shortcut_recorder.rs` |
| 37 | File drop zone | Done | `extra:file_dropzone.rs` |
| 38 | Step-by-step form wizard | Done | `extra:step_form_wizard.rs` |
| 39 | Questionnaire | Done | `component/src/questionnaire` |
| 40 | Settings page, groups and items | Done | `component/src/setting` |

## Choice controls

| # | Feature | Status | Where |
|---|---|---|---|
| 41 | Checkbox | Done | `component/src/checkbox.rs` |
| 42 | Radio and radio group | Done | `component/src/radio.rs` |
| 43 | Switch | Done | `component/src/switch.rs` |
| 44 | Slider: single, range, marks | Done | `component/src/slider.rs` |
| 45 | Select | Done | `component/src/select.rs` |
| 46 | Combobox with search | Done | `component/src/combobox.rs` |
| 47 | Typeahead | Done | `component/src/typeahead.rs` |
| 48 | Segmented control | Done | `extra:segmented_switcher.rs` |
| 49 | Rating | Done | `component/src/rating.rs`, `extra:score_rating.rs` |
| 50 | Colour picker | Done | `component/src/color_picker.rs` |
| 51 | Cascading picker (choose through nested levels) | Done | `extra:cascading_picker.rs` |
| 52 | Transfer list (move items between two lists) | Done | `extra:transfer_list.rs` |

## Date and time

| # | Feature | Status | Where |
|---|---|---|---|
| 53 | Calendar | Done | `component/src/time/calendar.rs` |
| 54 | Date picker, single and range, with presets | Done | `component/src/time/date_picker.rs` |
| 55 | Date field and time field | Done | `component/src/time/date_field.rs`, `time_field.rs` |
| 56 | Time picker | Done | `component/src/time/time_picker.rs` |
| 57 | Time slot picker | Done | `extra:time_slot_picker.rs` |
| 58 | Week and day scheduler | Done | `extra:week_scheduler.rs` |

## Overlays

| # | Feature | Status | Where |
|---|---|---|---|
| 59 | Dialog and alert dialog | Done | `component/src/dialog` |
| 60 | Sheet (side drawer) | Done | `component/src/sheet.rs` |
| 61 | Popover | Done | `component/src/popover.rs` |
| 62 | Tooltip | Done | `component/src/tooltip.rs` |
| 63 | Hover card | Done | `component/src/hover_card.rs` |
| 64 | Menus: popup, context, dropdown, app menu bar, native menu | Done | `component/src/menu`, `native_menu` |
| 65 | Command palette | Done | `component/src/command`, `extra:command_palette.rs` |
| 66 | Notifications and toasts | Done | `component/src/notification.rs`, `extra:toast_queue.rs` |
| 67 | Product tour | Done | `component/src/tour.rs` |
| 68 | Image viewer (full-window zoom) | Done | `extra:image_viewer.rs` |

## Navigation

| # | Feature | Status | Where |
|---|---|---|---|
| 69 | Tabs and tab bar | Done | `component/src/tab` |
| 70 | Sidebar | Done | `component/src/sidebar` |
| 71 | Breadcrumb | Done | `component/src/breadcrumb.rs` |
| 72 | Pagination | Done | `component/src/pagination.rs` |
| 73 | Stepper | Done | `component/src/stepper` |
| 74 | App bar and status bar | Done | `component/src/app_bar.rs`, `status_bar.rs` |
| 75 | Toolbar | Done | `component/src/toolbar.rs` |
| 76 | Navigation stack | Done | `base/src/nav_stack.rs` |

## Data display

| # | Feature | Status | Where |
|---|---|---|---|
| 77 | Table and data table: sorting, resizing, selection | Done | `component/src/table` |
| 78 | List with sections, loading and drag | Done | `component/src/list` |
| 79 | Virtual list | Done | `component/src/virtual_list.rs` |
| 80 | Tree | Done | `component/src/tree.rs` |
| 81 | Description list | Done | `component/src/description_list.rs` |
| 82 | Avatar and avatar group | Done | `component/src/avatar` |
| 83 | Badge and tag | Done | `component/src/badge.rs`, `tag.rs` |
| 84 | Timeline | Done | `component/src/timeline.rs` |
| 85 | Carousel | Done | `component/src/carousel` |
| 86 | Image grid and aspect ratio | Done | `component/src/image_grid.rs`, `aspect_ratio.rs` |
| 87 | Formatted values and rolling number | Done | `component/src/formatted_value.rs`, `rolling_number.rs` |
| 88 | Charts: area, bar, line, pie, radar, sankey, candlestick | Done | `component/src/chart` |
| 89 | Diff view | Done | `component/src/diff` |
| 90 | Board and kanban columns | Done | `extra:task_board.rs` |
| 91 | Gantt chart | Done | `extra:gantt_chart.rs` |

## Text and content

| # | Feature | Status | Where |
|---|---|---|---|
| 92 | Markdown and HTML | Partial: narrow table cells break mid-word (issue 369) | `base/src/text` |
| 93 | Selectable text across views | Done | `base/src/text_selection.rs` |
| 94 | Highlighted search matches | Done | `extra:highlighted_text.rs` |
| 95 | Expandable "show more" text | Done | `extra:expandable_text.rs` |
| 96 | Chat bubbles, messages and message scroller | Done | `component/src/bubble.rs`, `message.rs`, `message_scroller.rs` |
| 97 | Speech input and level meter | Done | `component/src/speech` |

## Feedback and layout

| # | Feature | Status | Where |
|---|---|---|---|
| 98 | Alert and banner | Done | `component/src/alert.rs` |
| 99 | Progress bar, circle, segments; meter | Done | `component/src/progress`, `meter.rs` |
| 100 | Spinner, skeleton, shimmer, loading overlay | Done | `component/src/spinner.rs`, `skeleton.rs`, `shimmer.rs`, `loading_overlay.rs` |
| 101 | Empty state | Done | `component/src/empty.rs` |
| 102 | Resizable panes, split view | Done | `component/src/resizable.rs`, `extra:split_view.rs` |
| 103 | Dock with tab panels | Done | `component/src/dock` |
| 104 | Grid layout with movable items | Done | `component/src/grid_layout.rs` |
| 105 | Scroll area and scrollbar | Done | `component/src/scroll`, `base/src/scrollbar.rs` |
| 106 | Separator, group box, collapsible, accordion | Done | `component/src/separator.rs`, `group_box.rs`, `collapsible.rs`, `accordion.rs` |
| 107 | QR code | Done | `extra:qr_code.rs` |

## Agent and assistant components

`crates/extra` holds about 200 components for agent and assistant apps (run
monitors, approval and permission prompts, tool call cards, reasoning views,
agent diagrams and charts), each with a gallery story. They are listed by
file in `crates/extra/src`.

| # | Feature | Status | Where |
|---|---|---|---|
| 108 | Prompt composer, suggestions and templates | Done | `extra:prompt_composer.rs` and neighbours |
| 109 | Approvals and permission prompts | Done | `extra:approval_card.rs`, `permission_prompt.rs` |
| 110 | Run monitoring cards | Partial: Tab stops missing from the accessibility tree (issue 374) | `extra:run_monitor_card.rs` |
| 111 | Agent diagrams (loop, state machine, network, metro map) | Done | `extra:agent_*.rs` |

## Summary

111 features: 108 done, 3 partial, 0 missing. The partial ones are
listed above with their gaps.
