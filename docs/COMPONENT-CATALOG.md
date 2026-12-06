# Component catalog

Every component in this repository, grouped, with the ones that overlap and
which to keep. Written on 6 December 2026 from `main` at `3cd4728` and
checked again against `main` at `07898bc`. The duplicates list that follows
from it is [review/duplicates-for-approval.md](review/duplicates-for-approval.md).
It was decided there that nothing is deleted and no component code is merged:
"which to keep" below is a record of the proposal, and the gallery shows each
duplicate set on one page, listed by the "Duplicate sets" entry of its
category filter.

- **Kit** is `isonomic-ui-component` (`crates/component`): the styled
  components. Names are the public types, except two families with no type of
  that name: "Resizable" is `ResizablePanelGroup`, made with `h_resizable` and
  `v_resizable`, and "Speech" is `SpeechButton` and `Microphone` with their
  indicator and waveform.
- **Extra** is `isonomic-ui-extra` (`crates/extra`): one component per file in
  `src/`, built on the kit. Names are the modules.
- `isonomic-ui-base` holds the headless behaviour under the kit (text editing,
  focus, overlays, virtual lists, motion, plot shapes). It draws nothing of
  its own, so it is not counted.

The gallery (`crates/gallery`) shows 95 kit panels (the Welcome panel and 94
story panels; 94 at `3cd4728`, before the title bar story was added), one
story per extra component (199) and 7 whole screens, in one flat list. After
them the same list has 66 duplicate-set pages, one per row of section 1 of
[the duplicates list](review/duplicates-for-approval.md), each showing its
row's members side by side. They add no component, are not counted below, and
are left out of the story list the QA runs and the screenshot tests walk.

## Counts

| Category | Kit | Extra | Total |
|---|---:|---:|---:|
| Buttons and actions | 7 | 5 | 12 |
| Text entry | 8 | 6 | 14 |
| Choice controls | 10 | 9 | 19 |
| Date and time | 5 | 3 | 8 |
| Forms and settings | 2 | 6 | 8 |
| Menus, overlays and notices | 16 | 8 | 24 |
| Navigation | 11 | 4 | 15 |
| Layout and containers | 12 | 5 | 17 |
| Data display | 19 | 10 | 29 |
| Progress and loading | 7 | 6 | 13 |
| Motion and decoration | 0 | 6 | 6 |
| Charts and metrics | 8 | 20 | 28 |
| Conversation | 5 | 19 | 24 |
| Approval and review | 0 | 15 | 15 |
| Run status | 0 | 11 | 11 |
| Agent maps and flow diagrams | 0 | 27 | 27 |
| Timelines and schedules | 0 | 13 | 13 |
| Usage, cost and code maps | 0 | 8 | 8 |
| Boards and queues | 0 | 9 | 9 |
| Onboarding, integrations and billing | 0 | 9 | 9 |
| **Total** | **110** | **199** | **309** |

A kit family with several public parts (Carousel and its slots, Dialog and its
header and footer, the Sidebar parts) counts once. Chart types, Button
variants with their own type, and the Avatar and Radio groups count
separately.

## Components by category

### Buttons and actions

Kit: Button, ButtonGroup, DropdownButton, Toggle, ToggleGroup, Clipboard, Link.

Extra: action_button, labelled_icon_button, toggle_button_set, reaction_bar, described_dropdown.

### Text entry

Kit: Input, Textarea, Editor, NumberInput, OtpInput, InputGroup, ListInput, InlineEdit.

Extra: amount_stepper, autosave_notes, checked_text_field, tag_input, verification_code_field, quick_edit_popover.

### Choice controls

Kit: Checkbox, Radio, RadioGroup, Switch, Slider, Rating, Select, Combobox, ColorPicker, Questionnaire.

Extra: select_all_checklist, score_rating, form_select, search_picker, contrast_color_picker, segmented_switcher, filter_menu, model_picker, autonomy_level_control.

### Date and time

Kit: Calendar, DateField, DatePicker, TimeField, TimePicker.

Extra: due_date_picker, period_picker, time_slot_picker.

### Forms and settings

Kit: Form, Settings.

Extra: labelled_field, setting_toggle_row, form_card, step_form_wizard, integration_settings_card, billing_phase_editor.

### Menus, overlays and notices

Kit: PopupMenu, ContextMenu, DropdownMenu, AppMenuBar, NativeMenu, Command, Popover, HoverCard, Tooltip, Dialog, AlertDialog, Sheet, Notification, Alert, Tour, LoadingOverlay.

Extra: command_palette, row_actions_menu, explained_tooltip, entity_preview_card, typed_confirm_dialog, toast_queue, notice_stack, profile_menu.

### Navigation

Kit: TabBar, TabPanels, Breadcrumb, Pagination, Sidebar, Stepper, Tree, AppBar, Toolbar, StatusBar, TitleBar.

Extra: path_breadcrumb, page_navigator, folder_tree, conversation_list.

### Layout and containers

Kit: Accordion, Collapsible, GroupBox, Separator, ResizablePanelGroup (`h_resizable`, `v_resizable`), Dock, GridLayout, AspectRatio, Scrollable, VirtualList, Carousel, WindowBorder.

Extra: card, split_view, fading_scroll_area, labelled_divider, result_carousel.

### Data display

Kit: List, Table, DataTable, DescriptionList, Timeline, Badge, Tag, Label, Kbd, Icon, Avatar, AvatarGroup, Marker, FormattedValue, RollingNumber, ImageGrid, Empty, TextView, Diff.

Extra: sortable_table, data_tree_viewer, media_list_row, status_badge, shortcut_keys, identity_avatar, empty_state_panel, wordmark, code_block, terminal_output.

### Progress and loading

Kit: Progress, ProgressCircle, SegmentedBar, Meter, Spinner, Skeleton, ShimmerText.

Extra: progress_ring, loading_placeholder, phase_loader, thinking_indicator, background_tasks_pill, tick_gauge.

### Motion and decoration

Extra: crossfade, gradient_floor, gradient_text, grid_background, text_reveal, tilt_card.

### Charts and metrics

Kit: AreaChart, BarChart, CandlestickChart, LineChart, PieChart, RadarChart, SankeyChart, Plot.

Extra: chart_card, stacked_breakdown_chart, diverging_bars, dot_histogram, hexagon_density_map, isometric_stacked_bars, mirrored_dot_strips, radial_dot_cycle, fit_field, reach_rings, hourly_delivery_heatmap, sender_triage_scatter, stat_grid, metric_trend_card, metric_change_list, total_breakdown_card, renewal_clock, stage_stopwatch, latency_range, negotiation_range_card.

### Conversation

Kit: Message, Bubble, MessageScroller, Attachment, SpeechButton and Microphone (the speech family, counted once).

Extra: chat_thread, sent_message, prompt_composer, run_control_composer, prompt_suggestions, prompt_template_library, message_action_bar, streamed_answer, sourced_answer, comment_thread, comments_panel, agent_message_stream, voice_session, voice_call_monitor, writing_assistant_card, file_dropzone, artifact_panel, live_cursors_overlay, catch_up_summary.

### Approval and review

Extra: approval_card, approval_stack, confirmation_card, permission_prompt, question_card, quick_decision_list, draft_review_card, review_queue_workspace, recommendation_card, plan_editor, file_change_review, inline_diff_review, change_ledger, memory_manager_panel, variant_comparison_card.

### Run status

Extra: run_status_bar, run_monitor_card, run_steering_panel, reasoning_steps_panel, reasoning_summary, step_trail, tool_call_card, deep_research_progress, findings_feed, checkpoint_timeline, activity_recap.

### Agent maps and flow diagrams

Extra: agent_finder, agent_fleet, agent_hierarchy_cards, agent_org_chart, agent_network_graph, agent_metro_map, agent_loop, agent_router, agent_state_machine, agent_workbench, agent_run_tree, agent_issue_stack, multi_agent_dashboard, petri_net, flow_builder, decision_table, fault_tree, option_tree, handoff_relay, handoff_swimlanes, sequence_diagram, model_router, fallback_route_view, tool_fanout_graph, tool_reach_map, guardrail_funnel, elimination_bracket.

### Timelines and schedules

Extra: trace_timeline, critical_path, agent_timeline_lanes, agent_timing, agent_time_split, planned_vs_actual_timeline, edit_timeline, event_log_brush, commit_trail, version_score_timeline, run_window, run_schedule_board, rate_limit_scheduler.

### Usage, cost and code maps

Extra: usage_meter, context_treemap, context_usage_grid, cost_breakdown_waterfall, token_flow, tool_activity, repo_map, merge_conflict_matrix.

### Boards and queues

Extra: task_board, assignment_board, task_inbox_board, job_queue_view, task_cell_grid, evaluation_case_grid, evaluation_track, attempt_comparison_list, project_summary_card.

### Onboarding, integrations and billing

Extra: onboarding_checklist, grouped_setup_checklist, tips_grid, app_directory, integration_picker, tool_server_list, pricing_plans, invoice_credit, client_context.

## Overlaps

How this was judged: each component's module documentation, its public
builder methods and what it imports. The imports of all 199 extra components
were read again for the list for approval: one extra component imports
another (explained_tooltip uses shortcut_keys), and no extra component
imports the kit component named beside it in the first table below. "Rebuilds" means the extra component
does not import the kit component that does the same job, so the two are
separate implementations. Nothing is removed by this document.

The rule behind every verdict: the kit owns the primitive. An extra component
stays when it adds behaviour on top of a kit component, and goes when it draws
the same thing again.

### Extra rebuilds a kit component: keep the kit one

| Extra | Kit | Verdict |
|---|---|---|
| progress_ring | ProgressCircle | Keep ProgressCircle. Move the centre percent, the label and the success tint into it. Remove the ring. |
| score_rating | Rating | Keep Rating. Add half steps, read-only and the count. Remove score_rating. |
| verification_code_field | OtpInput | Keep OtpInput: it already groups boxes and sits on the base text input. Add locked, error and resend, or keep the field as a thin wrapper round OtpInput. |
| loading_placeholder | Skeleton | Keep both names, one implementation: the placeholder's shapes become presets drawn with Skeleton. |
| empty_state_panel | Empty | Same: Empty keeps the slots, the panel becomes the four reasons as presets over it. |
| path_breadcrumb | Breadcrumb | Keep Breadcrumb. Add the folded middle and the copy button. Remove path_breadcrumb. |
| page_navigator | Pagination | Keep Pagination (sortable_table already uses it). Add the row range and the page-size menu. Remove page_navigator. |
| toast_queue | Notification | Keep Notification: it has actions, auto-hide, system delivery and a folded stack per corner. Move "+N more", the loading state and swipe into it. Remove toast_queue. |
| status_badge | Tag, Badge | Keep Tag for a word in a pill and Badge for a count or dot on something else. Add the live dot, capped count and remove button to Tag, then make status_badge the tone presets over Tag or remove it. |
| split_view | ResizablePanelGroup | Keep ResizablePanelGroup (any number of panes, both axes; its handle already takes a double-click listener). Add fold-shut and keyboard nudging. Remove split_view. |
| folder_tree | Tree | Keep Tree. The folder look (guide lines, counts) becomes a Tree preset. |
| sortable_table | DataTable, Table | Keep DataTable (virtualised, selection). Move sorting headers, totals and copy as CSV into it. Remove sortable_table once DataTable has them. |
| toggle_button_set | ToggleGroup | Keep ToggleGroup: it already has single and many modes. Remove the set. |
| labelled_divider | Separator | Keep Separator (it has a label). Keep only the day-heading helper and the trailing action. |
| labelled_field | Form field | Keep one field wrapper. The kit's has label, description and required; the extra's has hint, error and count. Merge into the kit's and use it in both. |
| form_select | Select | Keep Select: it has groups, a placeholder, clearing and an invalid state. Add the required mark and the error line. Remove form_select. |
| search_picker | Combobox | Keep Combobox: it already picks many. Add "create" and the fuzzy ranking. Remove search_picker. |
| command_palette | Command | Keep Command. Add recents and the greyed reason. Remove the palette or keep it as a preset of Command. |
| due_date_picker, period_picker | DatePicker, Calendar | Keep DatePicker and Calendar: they already do ranges and presets. Add earliest, latest and weekends-off. Both extras become preset lists. |
| amount_stepper | NumberInput | Keep NumberInput (prefix, suffix, stepper). Add paste parsing, limits and grouping. Remove amount_stepper. |
| result_carousel | Carousel | Keep Carousel. The result card stays as a card; the scrolling and arrows come from Carousel. |
| fading_scroll_area | Scrollable | Keep the kit scroll area and the base edge mask. Add "back to top" there. Remove the extra. |
| step_form_wizard | Stepper | Keep both: the wizard is a real composition, but its step bar should be the kit Stepper. |
| stacked_breakdown_chart, diverging_bars | BarChart | Keep BarChart as the one stacked bar. Both extras draw their own bars; rebuild them on it, or fold diverging into a BarChart option. |
| tick_gauge | Meter | Keep both: Meter is the bar, tick_gauge the arc. Share the level and target logic. |
| file_change_review | Diff | Keep both, but the review should draw its hunks with the kit Diff, not its own. |
| file_dropzone | Attachment | Keep both, but the upload rows should be kit Attachments. |
| time_slot_picker | TimePicker | Separate implementations with different jobs: TimePicker sets a time of day; the slot picker books a free slot across days and time zones. It does not use TimePicker. Keep both. |
| contrast_color_picker | ColorPicker | Separate implementations with different jobs: ColorPicker picks any colour from a popover; the contrast picker offers swatches and checks each against a background. It does not use ColorPicker. Keep both, and share the swatch. |
| card | GroupBox | Three surfaces: card, GroupBox, and the `shell` helper in extra's `common` that about 50 extra files use; no other extra uses card. Keep card as the one surface, move it into the kit and draw `shell` with it. Keep GroupBox for titled groups in forms only. |

### Extra wraps a kit component: fine, with one note each

| Extra | Kit | Verdict |
|---|---|---|
| segmented_switcher | TabBar | Keep. It is the tab bar's segmented look plus counts. Use it for "exactly one", ToggleGroup for "any number". |
| action_button | Button | Keep. It adds working, done, failed and confirm. |
| labelled_icon_button | Button, Tooltip | Fold into Button: an icon-only constructor that demands a name. It does not use Button today. |
| explained_tooltip | Tooltip | Fold title, body and shortcut into Tooltip, or keep as its preset. |
| shortcut_keys | Kbd | Fold sequences and alternatives into Kbd, which already writes keys per platform. |
| identity_avatar | Avatar, AvatarGroup | Move presence and the working ring into Avatar. Its stack repeats AvatarGroup: keep AvatarGroup. |
| entity_preview_card | HoverCard | Keep. A fixed inside for the kit hover card. |
| row_actions_menu | ContextMenu, DropdownMenu | Keep. One action list behind both right-click and a visible button. |
| described_dropdown | PopupMenu | Keep, or make the second line an option of the menu item. |
| quick_edit_popover | InlineEdit, Popover | Keep both: InlineEdit for a title edited where it stands, the popover (built on Popover and Input, not on InlineEdit) when a save can fail. |
| setting_toggle_row | Switch, Settings | The Settings page has its own on-off row. Keep one: give the Settings row the saving and locked states and reuse it. |
| select_all_checklist, checked_text_field, autosave_notes, tag_input, typed_confirm_dialog | Checkbox, Input, Textarea, Input, AlertDialog | Keep. Each adds one behaviour. tag_input should use the kit's inline tokens. typed_confirm_dialog is built on Input and Button and does not use AlertDialog: its content should be shown in AlertDialog. |

### Extra components that overlap each other

| Group | Keep | Why |
|---|---|---|
| approval_card, confirmation_card | approval_card | Both ask before one action and preview it. The itemised list becomes a variant. |
| permission_prompt | keep apart | One right, a risk and a duration, with the deliberate allow key. Not the same question as approving an action. |
| approval_stack, review_queue_workspace | both | A small deck in a conversation, and a full page sorted by risk. Neither uses approval_card for the request; both should. |
| question_card, quick_decision_list | question_card | A two-answer question is one layout of the question card. Check both against the kit Questionnaire. |
| step_trail, reasoning_steps_panel | step_trail | Both list the steps of a run with times. The panel's timer header becomes an option. |
| run_steering_panel | compose | It is step_trail plus a note field: build it from step_trail and the composer. |
| thinking_indicator, phase_loader, background_tasks_pill | thinking_indicator, background_tasks_pill | The loader and the indicator are both "spinner plus changing words". The pill stays: it opens a task list. |
| prompt_composer, run_control_composer | prompt_composer | The run controls become a mode of the one composer. They share no code today. |
| streamed_answer, sourced_answer | one answer | One component with a streaming state, keeping sourced_answer's citation marks. |
| comment_thread, comments_panel | both | The panel draws its own entries; it should use comment_thread. |
| agent_hierarchy_cards, agent_org_chart | agent_org_chart | Both are a tree of cards. The chart also has people and ownership. |
| agent_fleet, multi_agent_dashboard | multi_agent_dashboard | Both total a set of agents. Grouping by lead becomes an option. |
| agent_finder, agent_run_tree | agent_run_tree | Same data. The finder is a file-browser skin; keep it in the gallery at most. |
| trace_timeline, critical_path | trace_timeline | The critical chain is a highlight on the same spans. |
| agent_timeline_lanes, handoff_swimlanes | handoff_swimlanes | Both are a lane per actor with handoffs. Swimlanes also has approvals. |
| agent_timing, sequence_diagram | both | Different drawings. Low use expected for agent_timing. |
| agent_router, model_router, fallback_route_view | one router, plus fallback | Both routers are one source split across targets. The fallback view is an ordered try list and stays. |
| agent_state_machine, agent_loop, petri_net | agent_state_machine | Loops are transitions with counts. petri_net is a showcase; keep it only if a product needs it. |
| agent_network_graph, tool_fanout_graph, reach_rings, agent_metro_map | graph and fan-out | These four, the routers and the state machine share the wire strokes in `common` but each places its own nodes. Make one node-and-edge canvas and build on it. |
| context_treemap, context_usage_grid | context_usage_grid | Same budget drawn twice. Keep the treemap's before-and-after as a second view. |
| task_board, assignment_board, task_inbox_board | task_board | One board with a choice of column (status, assignee, need). job_queue_view stays. |
| task_cell_grid, evaluation_case_grid | both | Share one cell grid. Only the evaluation grid compares to a baseline. |
| stat_grid, metric_change_list | stat_grid | The list is the grid in rows. metric_trend_card and total_breakdown_card stay. |
| onboarding_checklist, grouped_setup_checklist | onboarding_checklist | Groups become optional. tips_grid stays. |
| integration_picker, app_directory | both | A popover and a page over the same data. Share the service row. |
| notice_stack, approval_stack, toast stacking | one deck | Three stacked-card behaviours. Make one deck and use it in all three. |
| renewal_clock, stage_stopwatch, radial_dot_cycle, fit_field | all | Different charts, but each does its own polar layout. Use the base plot arcs. |
| gradient_text, text_reveal, ShimmerText | all | Decoration, entrance, and "working". Say in each which one to use. |

### Kit components that look alike

Keep all of these; each needs one line in its documentation saying when to use it.

- Select, Combobox, ListInput and Command share one searchable list: pick a
  value, pick with a custom trigger, type freely with suggestions, run an action.
- ToggleGroup, TabBar (segmented), RadioGroup and Switch all choose between states.
- Table is static rows; DataTable is virtualised with selection.
- Progress is work done; Meter is a measured level; SegmentedBar is one
  total in parts; ProgressCircle is Progress in a ring.
- Badge sits on something; Tag is a word in a pill.
- Message is the row (avatar, header, content); Bubble is the balloon inside it.
- Alert is in the page; Notification is transient; AlertDialog blocks.

## Summary

309 components: 110 in the kit and 199 in extra. 32 extra components draw
again something the kit has: 17 can be removed once the kit component takes
their features, 13 should be rebuilt on the kit component, and 2
(time_slot_picker, contrast_color_picker) do a different job and stay. Among
the extras, about 20 more can merge into a neighbour. The largest saving is
one shared node-and-edge canvas for the diagram components: the largest are
agent_finder.rs at 1,854 lines, agent_org_chart.rs at 1,722 and
agent_workbench.rs at 1,662.
