# Duplicates list

Components in this repository that do the same job twice. Written on
6 December 2026 from `main` at `07898bc`. The full inventory it starts from is
[COMPONENT-CATALOG.md](../COMPONENT-CATALOG.md).

## Decision

Decided on 6 December 2026: **nothing is deleted and no component code is
merged.** Every component below stays as it is.

Instead, each row of section 1 has one page in the gallery where its members
render side by side, each under its component name. The pages are named after
the rows ("Duplicates K1: progress ring" for row K1) and are listed by the
"Duplicate sets" entry of the category filter beside the sidebar search. Every
member also keeps its own page. The table that places the members is
`crates/gallery/src/stories/duplicates/sets.rs`; tests there fail when a row
of this list has no page, or when a page shows a member its row does not name
or leaves out one it names. The pages are not in the story list the QA runs
walk, since every member's own story is already tested there.

The "Proposed merge" and "Risk" columns record what was proposed and what a
merge would have touched. They are kept for the record and are not a plan.

## How to read it

Paths are short: `extra/x.rs` is `crates/extra/src/x.rs`, `component/x.rs` is
`crates/component/src/x.rs`, `base/x.rs` is `crates/base/src/x.rs`. The number
in brackets is the file's or folder's line count, tests included.

### Origin

The reference libraries are named by code name only. The origin of every
extra component, one line each, is in [origins.md](origins.md), so the column
can be checked from `main`.

| Label | Meaning | How it was decided |
|---|---|---|
| Reference A | A component of the kit crates (`crates/component` on `crates/base`), which derive from the vendored component kit. | The crate it is in. Meter and Timeline were added by us in a later pull request and are marked "kit crate, ours". |
| Reference B | An extra component that copies a Reference B original. | The table of originals of the component specs, entries marked as a copy. [origins.md](origins.md) repeats it. |
| Reference B, closest | Our own design; Reference B only has the nearest thing. | The same table, entries marked as closest. |
| Reference C | An extra component checked against a Reference C original. | [`qa/parity/references.yaml`](../../qa/parity/references.yaml). |
| Ours | No reference recorded in either table. | Absent from both. |

Which table is which reference is settled, not a reading:

- `qa/parity/references.yaml` is Reference C. The private parity harness
  clones one set of originals at a pinned commit and serves each by its
  registry name. All 80 names on the right-hand side of `references.yaml` are
  registry names in that clone.
- The table of the component specs is Reference B. Its entries are pages of a
  reference site (`components/…`, `blocks/…`, `motion/…`), not registry names:
  of its 164 page names only 8 are also a registry name in the Reference C
  clone, all of them generic (`text-field`, `data-table`, `empty-state` and
  the like), and its hundred-odd agent pages are not in that clone at all.
- 34 extra components appear in both tables. They are marked
  "Reference B + Reference C". 163 are in the Reference B table, 67 in the
  Reference C table, and 3 in neither (`media_list_row`, `progress_ring`,
  `wordmark`).

### How each group was checked

By reading the code, not the documentation:

- The imports of all 199 extra components were read. **One** extra component
  imports another (`explained_tooltip` uses `shortcut_keys`). So every pair of
  extra components below is two separate implementations.
- For every kit and extra pair, the extra file's imports were checked for the
  kit component beside it, and both public APIs (every `pub fn`) were compared.
  "Does not import" below means exactly that.
- Where a difference depends on behaviour (keyboard handling, drawing, popups),
  the code that does it was read.

### The merge rule

Every proposal followed one rule, as asked. It is recorded here; after the
decision above none of it is carried out:

- **Core code from Reference A**: state, keyboard, focus, accessibility roles,
  popups, virtual lists and text editing stay in the kit component.
- **Design and animation from Reference B**: sizes, spacing, colours by token,
  and motion come from the Reference B member.
- A Reference C member adds only the features neither of the others has.
- The surviving name is the kit's. An extra component survives only as a thin
  preset over the kit component, or when it is a real composition.

### Risk

What a merge would have put at risk. "It" is any member of the row, on the kit
side or the extra side.

- **Low**: no gallery screen uses it, no QA script (`qa/scripts/`) or parity
  spec (`qa/parity/specs/`) is tied to it, it is not on the parity list
  (`qa/parity/references.yaml`), and the kit API only grows.
- **Medium**: a QA script, a parity spec, the parity list or a gallery screen
  depends on it, or the kit component needs a new public option.
- **High**: several screens use it, or the two sides differ in keyboard or
  accessibility behaviour, so a merge can change what people and screen
  readers get.
- **None**: the row proposes no merge.

## 1. Duplicate groups

### 1a. An extra component draws again what the kit has

None of these extra components imports the kit component named with it.

| # | Members | Origin | Differences found in the code | Proposed merge | Risk |
|---|---|---|---|---|---|
| K1 | `component/progress/progress_circle.rs` ProgressCircle; `extra/progress_ring.rs` [241] | Reference A; ours | Ring draws its own arc on a canvas (`arc_points`), has three fixed sizes, a percent in the middle at the large size, a label beside it and a success tint when full. ProgressCircle has a value, a colour, an indeterminate `loading` state and takes any size. | Keep ProgressCircle. Add the centre percent, the side label and the success tint as options. Remove the ring. | Medium: ProgressCircle is shown in the progress story, which is on the parity list (`base-progress`) and has two parity specs |
| K2 | `component/rating.rs` Rating [216]; `extra/score_rating.rs` [324] | Reference A; Reference B | score_rating has half steps, a count, clearing, a large size and keyboard stepping, with its own slider and radio roles. Rating has whole stars, `max`, `disabled`, colour and sizes. | Keep Rating. Add half steps, the count, clear and the keys; take the star look and sizes from score_rating. Remove score_rating. | Low |
| K3 | `component/input/otp_input.rs` OtpInput on `base/otp_input.rs`; `extra/verification_code_field.rs` [299] | Reference A; Reference B | The extra field reads keystrokes and paste itself (`on_key_down`, `key_char`) and does not sit on the text input. It adds checking, error and a resend countdown. OtpInput sits on the base input (masking, grouping, input methods). | Keep OtpInput for the boxes. Add the error and checking states. Make the extra a thin wrapper that adds only the resend line. | Medium: typing moves from hand-read keys to the base input |
| K4 | `component/skeleton.rs` Skeleton [162]; `extra/loading_placeholder.rs` [310] | Reference A; Reference B + Reference C | The placeholder has ready-made shapes (text lines, list rows, answer lines) with its own pulse (`pulse_opacity`). Skeleton is one block or circle with a pulse that stops under reduced motion. | Keep Skeleton as the block. The placeholder becomes shape presets drawn with Skeleton blocks, with the Reference B pulse timing moved into Skeleton. | Medium: loading-placeholder is on the parity list |
| K5 | `component/empty.rs` Empty [531]; `extra/empty_state_panel.rs` [390] | Reference A; Reference B + Reference C | Empty is slots (media, title, description, content). The panel is four fixed reasons with default words, a busy state and two actions. Two other extra components already use Empty; none uses the panel. | Keep Empty. The panel becomes the four reasons as presets over Empty. | Medium: empty-state-panel is on the parity list |
| K6 | `component/breadcrumb.rs` Breadcrumb [206]; `extra/path_breadcrumb.rs` [226] | Reference A; Reference B | path_breadcrumb folds the middle of a long path into a menu (`keep_last`), has a custom separator and one `on_go` callback. Breadcrumb has items with their own click and disabled states, and never folds. | Keep Breadcrumb. Add the folded middle. Remove path_breadcrumb. | Low |
| K7 | `component/pagination.rs` Pagination on `base/pagination.rs`; `extra/page_navigator.rs` [282] | Reference A; Reference B | page_navigator adds a row range label and a rows-per-page menu, and works out its own page window. Pagination has current, total, visible pages and a compact form. `sortable_table` already uses Pagination. | Keep Pagination. Add the range label and the page-size menu. Remove page_navigator. | Low |
| K8 | `component/notification.rs` Notification [1,842] on `base/toast.rs`; `extra/toast_queue.rs` [542] | Reference A; Reference B + Reference C | Notification already has types, actions, auto-hide, system delivery and a folded stack per corner. toast_queue has its own folded stack (`folded_widths`), a waiting count, a loading toast that updates, and swipe to dismiss (`swipe_opacity`). Notification has no swipe. | Keep Notification. Add swipe, the loading-then-result toast and the waiting count; take the stack spacing and motion from toast_queue. Remove toast_queue. | Medium: toast-queue is on the parity list |
| K9 | `component/tag.rs` Tag [293], `component/badge.rs` Badge [169]; `extra/status_badge.rs` [324] | Reference A; Reference B + Reference C | status_badge has tones, a live dot, a capped count, an icon and a remove button, and builds its own pill. Tag has colour variants, outline and rounding but no dot, count or remove. Badge is a count or dot placed on another element. 16 extra components use Tag; none uses status_badge. | Keep Tag and Badge. Add the live dot, count and remove button to Tag, with the status_badge sizes and dot pulse. status_badge becomes tone presets over Tag. | Medium: two gallery screens and a parity spec use status_badge |
| K10 | `component/resizable.rs` ResizablePanelGroup on `base/resizable/` [2,653]; `extra/split_view.rs` [260] | Reference A; Reference B, closest | split_view is two panes with its own drag handling, arrow-key nudging, fold-shut and a splitter role. The kit takes any number of panes on both axes, with size ranges and a handle that takes a double-click listener. | Keep ResizablePanelGroup. Add fold-shut and arrow-key nudging to its handle. Remove split_view. | Medium: keyboard behaviour moves |
| K11 | `component/tree.rs` on `base/tree.rs`; `extra/folder_tree.rs` [411] | Reference A; Reference B | folder_tree builds its own rows, keys and tree roles, with guide lines and item counts. The kit tree has state, selection, keyboard and a context menu. | Keep the kit tree. The folder look (guide lines, counts, folder and file icons) becomes a preset. | Medium: tree keyboard and roles change hands |
| K12 | `component/table/` DataTable and Table [5,072]; `extra/sortable_table.rs` [805] | Reference A; Reference B, closest + Reference C | sortable_table builds its own header cells and rows, with a filter field, a totals row, copy as CSV, selection and paging (it uses the kit Pagination, Checkbox and Input). DataTable is virtualised, with sorting through its delegate, column resize and move, fixed columns and cell selection; it has no totals row or filter field. | Keep DataTable. Add the totals row and a CSV copy action; the filter stays outside as an Input. Remove sortable_table once those exist. | High: one gallery screen uses it and the two differ in selection and keyboard |
| K13 | `component/button/toggle.rs` ToggleGroup; `extra/toggle_button_set.rs` [197] | Reference A; Reference B | The set is a row of kit Buttons with its own single or many mode and a toolbar role. ToggleGroup already has single and multiple modes and variants. | Keep ToggleGroup. Remove the set. | Low |
| K14 | `component/separator.rs` Separator [159]; `extra/labelled_divider.rs` [171] | Reference A; Reference B, closest | Separator has a label, dashed and vertical forms. labelled_divider adds label placement, a trailing action and a day heading. | Keep Separator. Add label placement and a trailing slot. Keep only the day-heading helper. | Low |
| K15 | `component/form/field.rs` Field [787 with Form]; `extra/labelled_field.rs` [310] | Reference A; Reference B + Reference C | The kit field has a label, description, required mark and grid layout. The extra field wraps an Input or Textarea with a hint, an error line and a character count. | One field wrapper, the kit's. Add hint, error and count to it, with the extra's spacing. | Medium: labelled-field has parity specs |
| K16 | `component/select.rs` Select [1,462] on `base/select.rs`; `extra/form_select.rs` [297] | Reference A; Reference B, closest | form_select is a Button with a dropdown menu, plus a required mark and an error line. Select already has a placeholder, clearing, an invalid state, search and groups. | Keep Select. Add the required mark and the error line (or get both from the field in K15). Remove form_select. | Medium: the kit Select is on the parity list (`base-select`) |
| K17 | `component/combobox.rs` Combobox [2,006]; `extra/search_picker.rs` [355] | Reference A; Reference B, closest | search_picker has its own popup list, its own fuzzy scoring (`fuzzy_score`) and a hand-made trigger. Combobox has search, multiple picks, clearing, a footer and a custom trigger. | Keep Combobox. Move the fuzzy ranking into the kit's searchable list if wanted. Remove search_picker. | Low |
| K18 | `component/command/` Command [3,424]; `extra/command_palette.rs` [616] | Reference A; Reference B | The palette has its own ranking (`match_rank`), recents, rows that are unavailable with a reason, key hints and a footer. Command has groups, keywords, loading, match highlighting, checked items and a footer. | Keep Command. Add recents and the unavailable reason. The palette stays only as a preset of Command, or goes. | Medium: command-palette has a QA script |
| K19 | `component/time/date_picker.rs` DatePicker [951], `component/time/calendar.rs` Calendar; `extra/due_date_picker.rs` [722]; `extra/period_picker.rs` [455] | Reference A; Reference B, closest + Reference C; Reference B, closest | Both extras do their own date arithmetic (`days_in_month`, `add_days`, `weekday`) and draw their own month grid. due_date_picker has earliest, latest, weekends off and a keyboard cursor; period_picker has a span with hover preview and presets. DatePicker already has ranges, presets, minimum and maximum dates and a disabled-day matcher. | Keep DatePicker and Calendar. Weekends-off becomes a matcher preset. Both extras become preset lists over DatePicker, with their cell sizes and hover preview carried over. | High: three date implementations, and a gallery screen uses due_date_picker |
| K20 | `component/input/number_input.rs` NumberInput on `base/number_input.rs`; `extra/amount_stepper.rs` [328] | Reference A; Reference B, closest | amount_stepper wraps the kit Input with its own step buttons, a range, decimals, grouping and paste parsing (`parse_amount`, `format_amount`). NumberInput has prefix, suffix, a stepper and step values. | Keep NumberInput. Add the range, decimals and paste parsing. Remove amount_stepper. | Low |
| K21 | `component/carousel/` Carousel [3,845]; `extra/result_carousel.rs` [566] | Reference A; Reference C | result_carousel scrolls its own row, with its own arrows, edge detection (`at_edges`) and keys; its cards carry a badge, price and rating. Carousel has selection, looping, both axes and faded edges. | Keep Carousel for scrolling and arrows. The result card stays as a card shown inside it. | Medium: keyboard moves to the kit; result-carousel is on the parity list |
| K22 | `component/scroll/` and `base/scrollable_mask.rs`; `extra/fading_scroll_area.rs` [178] | Reference A; Reference B, closest | The extra scrolls a plain overflow area and paints its own gradient fades, plus a "back to top" button. The kit has the scrollbar and an edge mask. | Keep the kit scroll area and mask. Add "back to top" there. Remove the extra. | Low |
| K23 | `component/stepper/` Stepper [581]; `extra/step_form_wizard.rs` [1,336] | Reference A; Reference B | The wizard is a real composition (fields, checks, review, success) but draws its own step bar. | Keep both. The wizard's step bar becomes the kit Stepper. | Low |
| K24 | `component/chart/bar_chart.rs` BarChart [1,489]; `extra/stacked_breakdown_chart.rs` [902]; `extra/diverging_bars.rs` [860] | Reference A; Reference B; Reference C | Neither extra uses a kit chart. stacked_breakdown_chart builds bars from plain boxes with a dimension and measure menu; diverging_bars paints on a canvas with its own scale (`round_ceiling`). | Keep BarChart as the one bar drawing. Rebuild both on it; diverging becomes a BarChart option. Keep the menus and captions as the composition. | Medium: stacked-breakdown-chart has a QA script |
| K25 | `component/meter.rs` Meter [280], kit crate, ours; `extra/tick_gauge.rs` [426] | kit crate, ours; Reference C | Different drawings (bar, arc of ticks) but the same level logic: Meter has warning and critical levels, tick_gauge has a target and tick states. | Keep both drawings. Share the level and target logic from Meter. | Medium: tick-gauge is on the parity list |
| K26 | `component/diff/` [9,462]; `extra/file_change_review.rs` [1,148] | Reference A; Reference C | The review draws its own hunks and line numbers and its own file tree with tree roles. It adds keep or revert per hunk and apply or discard. | Keep both. The review draws hunks with the kit diff and its file list with the kit tree. | High: a gallery screen uses it and it is the largest rebuild |
| K27 | `component/attachment.rs` Attachment [1,314]; `extra/file_dropzone.rs` [1,057] | Reference A; Reference B + Reference C | The dropzone draws its own upload rows with progress, retry and remove. Attachment already has upload states, progress, retry and remove. | Keep both. The dropzone keeps the drop target and the rules; its rows become Attachments. | Medium: file-dropzone has a QA script |
| K28 | `component/group_box.rs` GroupBox [224]; `extra/card.rs` [412]; `shell` in `extra/common.rs` | Reference A; Reference B + Reference C; ours | Three surfaces. 55 extra files use `shell` and 53 use `panel` from `common`; none uses `card`, and none uses GroupBox. card has header, footer, action, a clickable form and a parity spec. | Keep card as the one surface and move it into the kit; draw `shell` with it. Keep GroupBox for titled groups in forms. | Medium: touches about 55 files, though each change is one line |
| K29 | `component/time/time_picker.rs` TimePicker [829]; `extra/time_slot_picker.rs` [752] | Reference A; Reference B, closest + Reference C | Separate implementations, different jobs. TimePicker sets a time of day. The slot picker books a free slot across days and time zones and does not use TimePicker. | Keep both. No merge. | None |
| K30 | `component/color_picker.rs` ColorPicker [856]; `extra/contrast_color_picker.rs` [403] | Reference A; Reference B, closest | Separate implementations, different jobs. ColorPicker picks any colour in a popover. The contrast picker offers swatches and checks each against a background; it does not use ColorPicker. | Keep both. Share one swatch. | Low |

Extra components that already wrap the kit component, where part of the wrapper
repeats the kit:

| # | Members | Origin | Differences found in the code | Proposed merge | Risk |
|---|---|---|---|---|---|
| W1 | `component/button/` Button; `extra/labelled_icon_button.rs` [214] | Reference A; Reference B, closest | Does not use Button: it is a hand-made button role with the kit Tooltip and Kbd, a count and a pressed state. | Fold into Button as an icon-only constructor that demands a name. | Low |
| W2 | `component/avatar/` Avatar, AvatarGroup; `extra/identity_avatar.rs` [665] | Reference A; Reference B, closest + Reference C | Uses Avatar, adds presence, a working ring and typing dots. Its own stack (`stack_offset`, `limit`, spread on hover) repeats AvatarGroup, which no extra component uses. | Move presence and the ring into Avatar. Keep AvatarGroup as the one stack, with the spread-on-hover motion. | Medium: two gallery screens use it |
| W3 | `component/kbd.rs` Kbd [571]; `extra/shortcut_keys.rs` [311] | Reference A; Reference B + Reference C | Uses Kbd, adds parsing of a written shortcut, sequences and alternatives. Kbd already formats keys per platform. | Fold sequences and alternatives into Kbd. | Medium: shortcut-keys is on the parity list |
| W4 | `component/tooltip.rs` Tooltip; `extra/explained_tooltip.rs` [178] | Reference A; Reference B, closest | Uses Tooltip, adds a title, body, shortcut and a "why it is off" line. | Keep as a preset of Tooltip, or fold in. | Medium: the kit Tooltip is on the parity list (`base-tooltip`) |
| W5 | `component/setting/` Settings row; `extra/setting_toggle_row.rs` [235] | Reference A; Reference B, closest | Both are a label, description and Switch in a row. The extra has saving, locked and error states; the Settings row has reset and search keywords. | One row: give the Settings row the saving and locked states and reuse it. | Low |
| W6 | `component/dialog/` AlertDialog; `extra/typed_confirm_dialog.rs` [219] | Reference A; Reference B, closest | Built on Input and Button; does not use AlertDialog or Dialog, so it is content with no dialog behaviour of its own. | Keep the typed check as content. Show it in AlertDialog. | Medium: has a QA script |
| W7 | `component/input/token.rs`; `extra/tag_input.rs` [622] | Reference A; Reference B | Uses Input, draws its own tag chips beside it, with validation and a limit. The kit input has inline tokens. | Keep. Draw the chips with the kit's tokens. | Medium: has a QA script |

Kept as they are, checked: `segmented_switcher` (uses TabBar), `action_button`
(uses Button), `entity_preview_card` (uses HoverCard), `row_actions_menu` and
`described_dropdown` (use the kit menus), `quick_edit_popover` (uses Popover
and Input), `select_all_checklist`, `checked_text_field`, `autosave_notes`.

### 1b. Extra components that repeat each other

No member of any group below imports another member.

| # | Members | Origin | Differences found in the code | Proposed merge | Risk |
|---|---|---|---|---|---|
| E1 | `extra/approval_card.rs` [735]; `extra/confirmation_card.rs` [731] | Reference B; Reference C | Both ask before one action and preview it. approval_card has risk, expiry, "always allow" and shortcuts. confirmation_card has line items with quantity, totals, fees and an undo window. | One card, on approval_card. The itemised list and undo window become a variant. | Medium: a gallery screen uses confirmation_card; approval-card has a QA script |
| E2 | `extra/approval_stack/` [1,383]; `extra/review_queue_workspace.rs` [764]; `extra/approval_card.rs` | Reference B + Reference C; Reference B; Reference B | The stack is a deck in a conversation; the workspace is a page sorted by risk. Each draws its own request, and neither uses approval_card. Each has its own risk type (see E3). | Keep both layouts. Both show a request with approval_card. | Medium: a gallery screen uses the stack |
| E3 | Risk types: `ApprovalRisk` (approval_card), `RequestRisk` (approval_stack), `ProposalRisk` (review_queue_workspace), `PermissionRisk` (permission_prompt), `ActionRisk` (autonomy_level_control), `BranchRisk` (option_tree) | Reference B (approval_stack: Reference B + Reference C) | Six separate risk enums with their own colours and words. | One risk type with one colour and wording table, in `common`. | Medium: approval-card, permission-prompt and autonomy-level-control have QA scripts; a gallery screen uses approval_stack |
| E4 | `extra/permission_prompt.rs` [1,313] against E1 | Reference B | One right, a reason, a duration and the deliberate allow key. Not the same question as approving an action. | Keep apart. Share the risk type (E3). | None |
| E5 | `extra/question_card.rs` [1,042]; `extra/quick_decision_list.rs` [500]; `component/questionnaire/` | Reference B + Reference C; Reference B; Reference A | question_card has numbered options, many answers, free text and folding. quick_decision_list is rows with two answers that confirm and leave. Neither uses the kit Questionnaire. | One component on question_card; the two-answer row is a layout. Check both against Questionnaire before building. | Medium: both have QA scripts; a screen uses question_card |
| E6 | `extra/step_trail.rs` [757]; `extra/reasoning_steps_panel.rs` [550]; `extra/run_steering_panel.rs` [875]; `component/timeline.rs` | Reference B; Reference B; Reference B; kit crate, ours | All three list the steps of a run with times. step_trail has sub-steps and an approval gate; the panel has a running timer header and sources; the steering panel has steps plus a note field. None uses the kit Timeline. | Keep step_trail, drawn on the kit Timeline. The timer header becomes an option. The steering panel becomes step_trail plus a composer. | Medium: two have QA scripts |
| E7 | `extra/thinking_indicator.rs` [677]; `extra/phase_loader.rs` [413]; `extra/background_tasks_pill.rs` [488] | Reference B, closest + Reference C; Reference B; Reference B | The indicator and the loader are both a spinner or orb with changing words and an elapsed time. The pill opens a task list. | Merge the loader into the indicator as a variant. Keep the pill. | Medium: both have QA scripts |
| E8 | `extra/prompt_composer/` [1,868]; `extra/run_control_composer.rs` [339] | Reference B + Reference C; Reference B | Both are a Textarea with a queue of waiting messages. The run composer adds stop, pause, resume, retry and steer. prompt_composer already has a queue (`set_queue`, `set_queue_while_busy`). | Keep prompt_composer. The run controls become a mode of it. | High: prompt_composer is the most used extra component in the gallery screens |
| E9 | `extra/streamed_answer/` [1,384]; `extra/sourced_answer/` [1,432] | Reference B + Reference C; Reference B + Reference C | Each has its own `AnswerSource` type and its own source cards. streamed_answer streams words and parses its own markup; sourced_answer has numbered citation marks tied to sources. | One answer with a streaming state, keeping the citation marks. One `AnswerSource`. | High: both are in gallery screens and both have QA scripts |
| E10 | `extra/comment_thread.rs` [554]; `extra/comments_panel.rs` [662] | Reference B; Reference B | The panel draws its own comment entries and has its own author type and initials; the thread has its own. | Keep both. The panel shows each entry with comment_thread's message. | Medium: comment-thread has a QA script |
| E11 | `extra/agent_hierarchy_cards.rs` [547]; `extra/agent_org_chart.rs` [1,722] | Reference B; Reference B | Both are a tree of cards with tree roles. The chart also has people, ownership and escalations. | Keep agent_org_chart; the cards become a simple mode. | Low |
| E12 | `extra/agent_fleet.rs` [1,410]; `extra/multi_agent_dashboard.rs` [1,147] | Reference B; Reference C | Both total a set of agents by state and cost. The fleet groups sub-agents under a lead; the dashboard is filterable tiles with actions. | Keep the dashboard; grouping by lead becomes an option. | Medium: a screen uses agent_fleet |
| E13 | `extra/agent_finder.rs` [1,854]; `extra/agent_run_tree.rs` [771] | Reference B; Reference B, closest | Same data: a run as nested steps. The finder is a file-browser look with its own tree, grid and detail window. | Keep agent_run_tree. Keep the finder for the gallery at most. | Medium: a screen uses agent_finder |
| E14 | `extra/trace_timeline.rs` [1,466]; `extra/critical_path.rs` [1,011] | Reference B + Reference C; Reference B | Both draw spans on a time axis. critical_path adds lanes per agent and the deciding chain. | Keep trace_timeline; the deciding chain becomes a highlight. | Medium: a screen uses trace_timeline |
| E15 | `extra/agent_timeline_lanes.rs` [593]; `extra/handoff_swimlanes.rs` [1,415] | Reference B; Reference B | Both are a lane per actor with handoffs. Swimlanes also has approvals in place. | Keep handoff_swimlanes. | Low |
| E16 | `extra/agent_router.rs` [1,406]; `extra/model_router.rs` [1,225]; `extra/fallback_route_view.rs` [538] | Reference B | Both routers are one source split across targets, each with its own layout over the shared wire strokes. The fallback view is an ordered try list. | One router drawing with two data shapes. Keep the fallback view. | Medium: fallback-route-view has a QA script; the router needs a new public option |
| E17 | `extra/agent_state_machine.rs` [1,453]; `extra/agent_loop.rs` [1,522]; `extra/petri_net.rs` [1,223] | Reference B | Each has its own `lay_out`. Loops are transitions with counts. | Keep the state machine. Keep petri_net only if a product needs it. | Low |
| E18 | `extra/agent_network_graph.rs` [646]; `extra/tool_fanout_graph.rs` [1,288]; `extra/reach_rings.rs` [1,006]; `extra/agent_metro_map.rs` [1,488] | Reference B; Reference C; Reference C; Reference B | Four node-and-edge drawings, each placing its own nodes and doing its own hit testing (`pick_at`, `node_near`). | One node-and-edge canvas in `common`; the four keep only their layout. | Medium: a screen uses tool_fanout_graph |
| E19 | `extra/context_treemap.rs` [458]; `extra/context_usage_grid.rs` [1,220] | Reference B; Reference B + Reference C | The same budget drawn as boxes and as cells. The grid has compaction actions; the treemap has before and after. | Keep the grid; the treemap's before and after becomes a second view. | Medium: a screen and a QA script use the grid |
| E20 | `extra/task_board.rs` [1,789]; `extra/assignment_board.rs` [822]; `extra/task_inbox_board.rs` [804] | Reference B | Three boards of cards in columns: by status, by assignee, by need. Each has its own card and column. | One board with a choice of column. | Medium: the one board needs a new public option, the choice of column |
| E21 | `extra/task_cell_grid.rs` [778]; `extra/evaluation_case_grid.rs` [1,056] | Reference B; Reference C | Both are a grid of small status cells with a detail. Only the evaluation grid compares to a baseline. | Keep both; share one cell grid. | Medium: task-cell-grid has a QA script; evaluation-case-grid is on the parity list |
| E22 | `extra/stat_grid.rs` [546]; `extra/metric_change_list.rs` [357] | Reference B + Reference C; Reference B | The same figures with their change, as cards and as rows. | Keep stat_grid; rows become a layout. | Medium: metric-change-list has a QA script; stat-grid is on the parity list |
| E23 | `extra/onboarding_checklist.rs` [427]; `extra/grouped_setup_checklist.rs` [565] | Reference B | A list of steps with a progress bar; the second groups them. | Keep onboarding_checklist; groups become optional. | Medium: both have QA scripts |
| E24 | `extra/integration_picker.rs` [654]; `extra/app_directory.rs` [978] | Reference B | A popover and a page over the same services, each with its own service row and search. | Keep both; share the service row. | Low |
| E25 | `extra/notice_stack.rs` [315]; `extra/approval_stack/`; `extra/toast_queue.rs` | Reference B; Reference B + Reference C; Reference B + Reference C | Three stacked-deck behaviours with their own peek offsets. The kit toast stack is a fourth. | One deck, the kit's toast stack layout, used by all. | Medium: notice-stack has a QA script; a gallery screen uses approval_stack; both stacks are on the parity list |
| E26 | `extra/renewal_clock.rs` [1,051]; `extra/stage_stopwatch.rs` [1,139]; `extra/radial_dot_cycle.rs` [558]; `extra/fit_field.rs` [1,008]; `extra/tick_gauge.rs`; `extra/progress_ring.rs` | Reference C (progress_ring: ours) | Different charts, but six files each have their own polar helper (`dial_point`, `ring_point`, `polar`, `arc_points`), and `common` has a seventh ring. | Keep the charts. One polar helper, from the base plot shapes. | Medium: the five Reference C charts are on the parity list |
| E27 | `extra/voice_session.rs` [796]; `extra/voice_call_monitor.rs` [1,550] | Reference B + Reference C; Reference B, closest | Both come from the same original. The session is the conversation; the monitor is latency tuning. Each has its own turn and speaker types. | Keep both; share the turn types and the level meter. | Medium: voice-session is on the parity list |
| E28 | `extra/inline_diff_review.rs` [739]; `extra/edit_timeline.rs` [563]; `extra/file_change_review.rs`; `component/diff/` | Reference B; Reference B; Reference C; Reference A | Three more places that show changes. inline_diff_review has its own word diff (`word_diff`). None uses the kit diff. | Keep all three as views. Take the diffing from the kit diff. | Medium: a gallery screen uses file_change_review, which is on the parity list |
| E29 | `extra/gradient_text.rs` [322]; `extra/text_reveal.rs` [193]; `component/shimmer.rs` ShimmerText | Reference B; Reference B; Reference A | Decoration, entrance and "working". No shared code, different jobs. | Keep all three. Say in each which to use. | None |

## 2. Components that rebuild elements instead of composing them

Input to the modularity job. The first table is by element: what exists, how
often the extra crate uses it, and who draws it again. Counts are of the 199
extra components, from reading imports and searching the code for the drawing.

| Element | What exists | Used by | Rebuilt by |
|---|---|---|---|
| Surface (card) | `extra/card.rs`, kit GroupBox | card: 0 extra components. GroupBox: 0 | `shell` (55 files) and `panel` (53 files) in `extra/common.rs` |
| Separator | kit Separator | 0 | 26 files draw a one-pixel rule by hand, among them agent_hierarchy_cards, decision_table, edit_timeline, latency_range |
| Scroll area | kit scroll area with scrollbar | 2 | 33 files use a plain overflow scroll with no scrollbar: task_board, artifact_panel, code_block, command_palette, chat_thread and others |
| Disclosure | kit Collapsible, Accordion | 0 | About 40 files turn their own chevron and show or hide a body: tool_call_card, streamed_answer, reasoning_steps_panel, thinking_indicator, tool_server_list, trace_timeline |
| Tree | kit tree | 0 | 9 files build rows, keys and tree roles: agent_finder, agent_fleet, agent_hierarchy_cards, agent_org_chart, agent_run_tree, commit_trail, data_tree_viewer, file_change_review, folder_tree |
| Dialog or sheet | kit Dialog, AlertDialog, Sheet | 0 | 8 files place their own panel with a dialog role; no extra component uses the base focus trap: agent_finder, agent_fleet, agent_org_chart, agent_router, agent_workbench, deep_research_progress, task_board, token_flow |
| Popup | kit Popover, HoverCard, Tooltip | Popover 2, HoverCard 1, Tooltip 11 | 5 files anchor their own floating layer: sourced_answer, streamed_answer, agent_workbench, deep_research_progress, voice_call_monitor |
| Menu | kit menus | DropdownMenu 22, PopupMenu 3 | profile_menu (own menu and item roles), filter_menu (own list of options and popup) |
| Option list | kit Select, Combobox, Command, List | Select 1, others 0 | 5 files build a list box: agent_finder, deep_research_progress, event_log_brush, filter_menu, guardrail_funnel. command_palette and search_picker also (K17, K18) |
| Text filter | kit searchable list | 0 | 6 files have their own matcher: command_palette, search_picker, sortable_table, app_directory, agent_message_stream, evaluation_case_grid |
| Button | kit Button, base pressable | Button 127, pressable 13 | labelled_icon_button, search_picker, status_badge, contrast_color_picker and stat_grid make plain controls from a box with a button role. 19 more do it, mostly for nodes and cells of a diagram, where a kit Button would not fit |
| Tabs | kit TabBar | 14 | agent_message_stream, variant_comparison_card |
| Radio | kit Radio, RadioGroup | RadioGroup 1 | 7 files: autonomy_level_control, permission_prompt, score_rating, contrast_color_picker, cost_breakdown_waterfall, total_breakdown_card, agent_finder |
| Slider | kit Slider | 0 | 6 scrubbers: checkpoint_timeline, edit_timeline, event_log_brush, run_window, score_rating, writing_assistant_card |
| Table | kit Table, DataTable | Table 2, DataTable 0 | decision_table, invoice_credit, model_router, sortable_table |
| Avatar | kit Avatar, AvatarGroup | Avatar 12, AvatarGroup 0 | 5 files have their own `initials` and circle: comments_panel, permission_prompt, assignment_board, project_summary_card, reach_rings. identity_avatar has its own stack |
| Pill | kit Tag, Badge; `extra/status_badge.rs` | Tag 16, Badge 0, status_badge 0 | 17 files have their own pill or chip function: step_trail, prompt_composer, commit_trail, pricing_plans, agent_workbench, assignment_board and others |
| Status and risk words | `Tone` in `extra/common.rs` | 37 files | 63 separate public status, state and risk enums, each with its own words and colours; six of them are risk (E3) |
| Bar | kit Progress, Meter, SegmentedBar | Progress 11, Meter 0, SegmentedBar 0 | About 20 files size a filled box by a share for a small bar; agent_finder, agent_router, agent_metro_map, model_picker, voice_session have a function for it. total_breakdown_card draws one bar in parts, which is SegmentedBar |
| Ring and dial | kit ProgressCircle, base plot shapes | ProgressCircle 1, base plot 1 | 6 files with their own polar helper (E26), plus `paint_share_ring` in `common` (agent_fleet, petri_net) |
| Chart | kit charts | AreaChart 1, PieChart 1, bar and line 0 | 66 files paint on a canvas and 44 build paths. Most are diagrams with no kit equivalent; stacked_breakdown_chart, diverging_bars, metric_trend_card and stat_grid (its trend line) are charts the kit could draw |
| Time axis | none shared | | 7 files work out their own tick steps: agent_time_split, agent_timing, event_log_brush, hourly_delivery_heatmap, run_window, tick_gauge, version_score_timeline |
| Wires | `wire_stroke`, `wire_port`, `wire_light` in `common` | 9 files | Layout, node boxes and hit testing are rebuilt in each: the routers, the state machine, the graph group (E16 to E18) |
| Timeline | kit Timeline | 0 | step_trail, reasoning_steps_panel, run_steering_panel, checkpoint_timeline, commit_trail |
| Stepper | kit Stepper | 0 | step_form_wizard |
| Diff | kit diff | 0 | file_change_review, inline_diff_review, edit_timeline, the diff preview in permission_prompt |
| Attachment | kit Attachment | 1 (sent_message) | prompt_composer and file_dropzone draw their own file rows |
| Message | kit Message, Bubble, MessageScroller | Bubble 2, Message 0, MessageScroller 0 | chat_thread scrolls and groups by day itself; agent_message_stream, comment_thread and comments_panel draw their own message rows |
| Formatted text | kit text view | 0 | streamed_answer has its own markup parser (`streamed_answer/markup.rs`) |
| Text entry | kit Input on the base text input | Input 31 | verification_code_field reads keys and paste by hand (K3) |
| Numbers, money, time | kit FormattedValue | 0 | 28 files have their own `format_cost`, `format_duration`, `format_tokens` or similar |
| Dates | kit calendar and date utilities | 0 | due_date_picker, period_picker, renewal_clock and chat_thread do their own date arithmetic |
| Empty state | kit Empty, `extra/empty_state_panel.rs` | Empty 2, panel 0 | |
| Loading shape | kit Skeleton, `extra/loading_placeholder.rs` | 0 and 0 | |
| Link | kit Link | 0 | 7 files give a box a link role: path_breadcrumb, result_carousel, entity_preview_card, app_directory, invoice_credit, trace_timeline, agent_finder |

The components that rebuild the most, to take first:

| Component | Lines | Rebuilds |
|---|---:|---|
| `extra/agent_finder.rs` | 1,854 | tree, list box, dialog, radio, link, bar, canvas |
| `extra/task_board.rs` | 1,789 | dialog panel, three plain scroll areas, own cards and columns |
| `extra/deep_research_progress.rs` | 1,740 | dialog, list box, floating layer, five canvases |
| `extra/agent_org_chart.rs` | 1,722 | tree, dialog, canvas layout |
| `extra/agent_workbench.rs` | 1,662 | dialog, floating layer, pills, three canvases |
| `extra/streamed_answer/` | 1,384 | markup parser, floating layer, disclosure, source cards (again in sourced_answer) |
| `extra/file_change_review.rs` | 1,148 | diff hunks, tree, disclosure |
| `extra/sortable_table.rs` | 805 | table header and rows, text filter |
| `extra/due_date_picker.rs` | 722 | calendar grid, date arithmetic |
| `extra/profile_menu.rs`, `extra/filter_menu.rs` | 448, 822 | menu, list of options, popup |
| `extra/verification_code_field.rs` | 299 | text entry |

What the kit itself lacks, so the extra crate could not compose it: a shared
surface (K28), a node-and-edge canvas (E18), a time axis, one status and risk
type (E3), and a deck (E25). Building those five first removes the most
repeated code.

## What was decided

See [Decision](#decision): nothing is deleted, no component code is merged,
and each row of section 1 has a gallery page that shows its members side by
side. Section 2 stays as the work list for the modularity job.
