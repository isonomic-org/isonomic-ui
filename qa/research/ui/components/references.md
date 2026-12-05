<!-- Copyright 2026 Anud Inc. SPDX-License-Identifier: GPL-3.0-or-later -->
# Reference originals

Written by `qa/research/gen_features.py`; edit the script, not this file.

Every component is compared with one reference original: a component from
public, open-source web code, rebuilt in the private parity harness and
served under a harness name. This public copy names the harness entry and the
kind of original only. Which product, package and version each entry is
built from is recorded in the private research repository, next to the
harness, and nowhere else.

- **mapped**: the pair is in `qa/parity/references.yaml`, so `scaffold.py`
  can draft a parity spec and the nightly run compares the two.
- **proposed**: the harness name to add. Choosing the original, adding it to
  the harness and to `references.yaml` comes first; the QA checks C1 to C11
  run meanwhile.

293 components: 80 mapped, 213 proposed.

## Agents and orchestration (34)

Original: an agent dashboard block from an open-source assistant interface kit.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `agent-finder` | Agent finder | `agent-finder` | proposed |
| `agent-fleet` | Agent fleet | `agent-fleet` | proposed |
| `agent-hierarchy-cards` | Agent hierarchy cards | `agent-hierarchy-cards` | proposed |
| `agent-issue-stack` | Agent issue stack | `agent-issue-stack` | proposed |
| `agent-loop` | Agent loop | `agent-loop` | proposed |
| `agent-metro-map` | Agent metro map | `agent-metro-map` | proposed |
| `agent-network-graph` | Agent network graph | `agent-network-graph` | proposed |
| `agent-org-chart` | Agent org chart | `agent-org-chart` | proposed |
| `agent-router` | Agent router | `agent-router` | proposed |
| `agent-run-tree` | Agent run tree | `agent-run-tree` | proposed |
| `agent-state-machine` | Agent state machine | `agent-state-machine` | proposed |
| `agent-time-split` | Agent time split | `agent-time-split` | proposed |
| `agent-timeline-lanes` | Agent timeline lanes | `agent-timeline-lanes` | proposed |
| `agent-timing` | Agent timing | `agent-timing` | proposed |
| `agent-workbench` | Agent workbench | `agent-workbench` | proposed |
| `assignment-board` | Assignment board | `assignment-board` | proposed |
| `background-tasks-pill` | Background tasks pill | `background-tasks-pill` | proposed |
| `flow-builder` | Flow builder | `flow-builder` | proposed |
| `handoff-relay` | Handoff relay | `handoff-relay` | proposed |
| `handoff-swimlanes` | Handoff swimlanes | `handoff-swimlanes` | proposed |
| `job-queue-view` | Job queue view | `job-queue-view` | proposed |
| `model-router` | Model router | `model-router` | proposed |
| `multi-agent-dashboard` | Multi-agent dashboard | `background-agents` | mapped |
| `petri-net` | Petri net | `petri-net` | proposed |
| `review-queue-workspace` | Review queue workspace | `review-queue-workspace` | proposed |
| `run-monitor-card` | Run monitor card | `run-monitor-card` | proposed |
| `run-schedule-board` | Run schedule board | `run-schedule-board` | proposed |
| `run-status-bar` | Run status bar | `agent-status` | mapped |
| `run-steering-panel` | Run steering panel | `run-steering-panel` | proposed |
| `run-window` | Run window | `run-window` | proposed |
| `sequence-diagram` | Sequence diagram | `sequence-diagram` | proposed |
| `task-board` | Task board | `task-board` | proposed |
| `task-cell-grid` | Task cell grid | `task-cell-grid` | proposed |
| `task-inbox-board` | Task inbox board | `task-inbox-board` | proposed |

## Charts and data visualisation (17)

Original: an example from an open-source web charting library.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-meter` | Meter | `meter` | proposed |
| `base-chart` | Chart | `radar-chart` | mapped |
| `chart-card` | Chart card | `chart-card` | mapped |
| `diverging-bars` | Diverging bars | `diverging-bars` | mapped |
| `dot-histogram` | Dot histogram | `dot-histogram` | mapped |
| `hexagon-density-map` | Hexagon density map | `hex-density` | mapped |
| `isometric-stacked-bars` | Isometric stacked bars | `iso-bars` | mapped |
| `metric-change-list` | Metric change list | `metric-change-list` | proposed |
| `metric-trend-card` | Metric trend card | `metric-trend-card` | proposed |
| `mirrored-dot-strips` | Mirrored dot strips | `mirror-strips` | mapped |
| `radial-dot-cycle` | Radial dot cycle | `radial-dots` | mapped |
| `reach-rings` | Reach rings | `blast-radius` | mapped |
| `sender-triage-scatter` | Sender triage scatter | `inbox-cleanup` | mapped |
| `stacked-breakdown-chart` | Stacked breakdown chart | `stacked-breakdown-chart` | proposed |
| `stat-grid` | Stat grid | `stat-grid` | mapped |
| `tick-gauge` | Tick gauge | `tick-gauge` | mapped |
| `total-breakdown-card` | Total breakdown card | `total-breakdown-card` | proposed |

## Conversation and messages (30)

Original: a block from an open-source assistant interface kit.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-attachment` | Attachment | `attachment-preview` | mapped |
| `base-bubble` | Bubble | `bubble` | proposed |
| `base-message` | Message | `message` | proposed |
| `base-messagescroller` | MessageScroller | `messagescroller` | proposed |
| `base-speech` | Speech | `speech` | proposed |
| `agent-message-stream` | Agent message stream | `agent-message-stream` | proposed |
| `artifact-panel` | Artifact panel | `artifact-panel` | mapped |
| `catch-up-summary` | Catch-up summary | `catch-up-summary` | proposed |
| `chat-thread` | Chat thread | `chat-thread` | mapped |
| `comment-thread` | Comment thread | `comment-thread` | proposed |
| `comments-panel` | Comments panel | `comments-panel` | proposed |
| `conversation-list` | Conversation list | `conversation-list` | mapped |
| `message-action-bar` | Message action bar | `message-branches` | mapped |
| `model-picker` | Model picker | `model-picker` | mapped |
| `prompt-composer` | Prompt composer | `agent-composer` | mapped |
| `prompt-suggestions` | Prompt suggestions | `prompt-suggestions` | mapped |
| `prompt-template-library` | Prompt template library | `prompt-template-library` | proposed |
| `question-card` | Question card | `agent-question` | mapped |
| `reaction-bar` | Reaction bar | `reaction-bar` | proposed |
| `reasoning-steps-panel` | Reasoning steps panel | `reasoning-steps-panel` | proposed |
| `reasoning-summary` | Reasoning summary | `reasoning-summary` | proposed |
| `recommendation-card` | Recommendation card | `recommendation-card` | proposed |
| `run-control-composer` | Run control composer | `run-control-composer` | proposed |
| `sent-message` | Sent message | `user-message` | mapped |
| `sourced-answer` | Sourced answer | `source-list` | mapped |
| `streamed-answer` | Streamed answer | `streaming-message` | mapped |
| `thinking-indicator` | Thinking indicator | `loader` | mapped |
| `voice-call-monitor` | Voice call monitor | `voice-call-monitor` | proposed |
| `voice-session` | Voice session | `voice-session` | mapped |
| `writing-assistant-card` | Writing assistant card | `tone-rewrite` | mapped |

## Data display and collections (22)

Original: a web data-display block (table, list, tree, card).

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-timeline` | Timeline | `timeline` | proposed |
| `base-image-grid` | Image Grid | `image-grid` | proposed |
| `base-carousel` | Carousel | `carousel` | proposed |
| `base-datatable` | DataTable | `datatable` | proposed |
| `base-descriptionlist` | DescriptionList | `descriptionlist` | proposed |
| `base-image` | Image | `image` | proposed |
| `base-list` | List | `list` | proposed |
| `base-table` | Table | `table` | proposed |
| `base-tree` | Tree | `tree` | proposed |
| `base-virtuallist` | VirtualList | `virtuallist` | proposed |
| `activity-recap` | Activity recap | `activity-recap` | proposed |
| `card` | Card | `surface` | mapped |
| `data-tree-viewer` | Data tree viewer | `json-viewer` | mapped |
| `decision-table` | Decision table | `decision-table` | proposed |
| `entity-preview-card` | Entity preview card | `entity-preview-card` | proposed |
| `folder-tree` | Folder tree | `folder-tree` | proposed |
| `media-list-row` | Media list row | `media-list-row` | proposed |
| `project-summary-card` | Project summary card | `project-summary-card` | proposed |
| `repo-map` | Repo map | `repo-map` | proposed |
| `result-carousel` | Result carousel | `result-carousel` | mapped |
| `sortable-table` | Sortable table | `data-table` | mapped |
| `tips-grid` | Tips grid | `tips-grid` | proposed |

## Decoration and motion (8)

Original: an effect from an open-source web motion library.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-rolling-number` | Rolling number | `rolling-number` | mapped |
| `crossfade` | Crossfade | `crossfade` | proposed |
| `gradient-floor` | Gradient floor | `gradient-floor` | proposed |
| `gradient-text` | Gradient text | `gradient-text` | proposed |
| `grid-background` | Grid background | `grid-background` | proposed |
| `live-cursors-overlay` | Live cursors overlay | `live-cursors-overlay` | proposed |
| `text-reveal` | Text reveal | `text-reveal` | proposed |
| `tilt-card` | Tilt card | `tilt-card` | proposed |

## Foundations (12)

Original: a primitive from an open-source web component library.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-formatted-values` | Formatted Values | `formatted-values` | proposed |
| `base-avatar` | Avatar | `avatar` | proposed |
| `base-icon` | Icon | `icon` | proposed |
| `base-kbd` | Kbd | `kbd` | proposed |
| `base-label` | Label | `label` | proposed |
| `base-markdown` | Markdown | `markdown` | proposed |
| `base-marker` | Marker | `marker` | proposed |
| `base-tag` | Tag | `tag` | proposed |
| `base-typography` | Typography | `typography` | proposed |
| `identity-avatar` | Identity avatar | `agent-avatar` | mapped |
| `shortcut-keys` | Shortcut keys | `key-hint` | mapped |
| `wordmark` | Wordmark | `wordmark` | proposed |

## Gallery pages (2)

Original: none: gallery pages are compositions, checked by C1 to C3 only.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-introduction` | Introduction | `introduction` | proposed |
| `base-theme-colors` | Theme Colors | `theme-colors` | proposed |

## Inputs and forms (53)

Original: an accessible web form control and its documented keyboard model.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-inline-edit` | Inline Edit | `inline-edit` | proposed |
| `base-button` | Button | `button` | proposed |
| `base-calendar` | Calendar | `calendar` | proposed |
| `base-checkbox` | Checkbox | `choice-controls` | mapped |
| `base-clipboard` | Clipboard | `clipboard` | proposed |
| `base-colorpicker` | ColorPicker | `colorpicker` | proposed |
| `base-combobox` | Combobox | `combobox` | proposed |
| `base-datefield` | DateField | `datefield` | proposed |
| `base-datepicker` | DatePicker | `datepicker` | proposed |
| `base-dropdownbutton` | DropdownButton | `dropdownbutton` | proposed |
| `base-editor` | Editor | `editor` | proposed |
| `base-form` | Form | `form` | proposed |
| `base-input` | Input | `input` | proposed |
| `base-input-group` | Input Group | `input-group` | proposed |
| `base-numberinput` | NumberInput | `numberinput` | proposed |
| `base-otpinput` | OtpInput | `otpinput` | proposed |
| `base-questionnaire` | Questionnaire | `questionnaire` | proposed |
| `base-radio` | Radio | `radio` | proposed |
| `base-rating` | Rating | `rating` | proposed |
| `base-select` | Select | `select-field` | mapped |
| `base-slider` | Slider | `range-slider` | mapped |
| `base-switch` | Switch | `switch` | proposed |
| `base-textarea` | Textarea | `textarea` | proposed |
| `base-timefield` | TimeField | `timefield` | proposed |
| `base-timepicker` | TimePicker | `timepicker` | proposed |
| `base-toggle` | Toggle | `toggle` | proposed |
| `action-button` | Action button | `action-button` | mapped |
| `amount-stepper` | Amount stepper | `amount-stepper` | proposed |
| `autosave-notes` | Autosave notes | `autosave-notes` | proposed |
| `checked-text-field` | Checked text field | `checked-text-field` | proposed |
| `contrast-color-picker` | Contrast colour picker | `contrast-color-picker` | proposed |
| `described-dropdown` | Described dropdown | `described-dropdown` | proposed |
| `due-date-picker` | Due date picker | `date-field` | mapped |
| `file-dropzone` | File dropzone | `drop-zone` | mapped |
| `filter-menu` | Filter menu | `filter-menu` | proposed |
| `fit-field` | Fit field | `match-field` | mapped |
| `form-card` | Form card | `form-card` | mapped |
| `form-select` | Form select | `form-select` | proposed |
| `labelled-field` | Labelled field | `text-field` | mapped |
| `labelled-icon-button` | Labelled icon button | `labelled-icon-button` | proposed |
| `negotiation-range-card` | Negotiation range card | `clause-playbook` | mapped |
| `option-tree` | Option tree | `option-tree` | proposed |
| `period-picker` | Period picker | `period-picker` | proposed |
| `quick-decision-list` | Quick decision list | `quick-decision-list` | proposed |
| `score-rating` | Score rating | `score-rating` | proposed |
| `search-picker` | Search picker | `search-picker` | proposed |
| `segmented-switcher` | Segmented switcher | `segmented-control` | mapped |
| `select-all-checklist` | Select-all checklist | `select-all-checklist` | proposed |
| `step-form-wizard` | Step form wizard | `step-form-wizard` | proposed |
| `tag-input` | Tag input | `tag-input` | proposed |
| `time-slot-picker` | Time slot picker | `slot-picker` | mapped |
| `toggle-button-set` | Toggle button set | `toggle-button-set` | proposed |
| `verification-code-field` | Verification code field | `verification-code-field` | proposed |

## Navigation and layout (29)

Original: a web navigation or layout primitive and its keyboard model.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-accordion` | Accordion | `disclosure` | mapped |
| `base-appbar` | AppBar | `appbar` | proposed |
| `base-aspect-ratio` | Aspect Ratio | `aspect-ratio` | proposed |
| `base-breadcrumb` | Breadcrumb | `breadcrumb` | proposed |
| `base-collapsible` | Collapsible | `collapsible` | proposed |
| `base-command` | Command | `command` | proposed |
| `base-dock` | Dock | `dock` | proposed |
| `base-gridlayout` | GridLayout | `gridlayout` | proposed |
| `base-groupbox` | GroupBox | `groupbox` | proposed |
| `base-layout-direction` | Layout Direction | `layout-direction` | proposed |
| `base-menu` | Menu | `action-menu` | mapped |
| `base-nativemenu` | NativeMenu | `nativemenu` | proposed |
| `base-pagination` | Pagination | `pagination` | proposed |
| `base-resizable` | Resizable | `resizable` | proposed |
| `base-scrollbar` | Scrollbar | `scrollbar` | proposed |
| `base-separator` | Separator | `separator` | proposed |
| `base-sidebar` | Sidebar | `sidebar` | proposed |
| `base-statusbar` | StatusBar | `statusbar` | proposed |
| `base-tabs` | Tabs | `tab-panels` | mapped |
| `base-toolbar` | Toolbar | `toolbar` | proposed |
| `command-palette` | Command palette | `command-palette` | proposed |
| `fading-scroll-area` | Fading scroll area | `fading-scroll-area` | proposed |
| `fallback-route-view` | Fallback route view | `fallback-route-view` | proposed |
| `labelled-divider` | Labelled divider | `labelled-divider` | proposed |
| `page-navigator` | Page navigator | `page-navigator` | proposed |
| `path-breadcrumb` | Path breadcrumb | `path-breadcrumb` | proposed |
| `profile-menu` | Profile menu | `profile-menu` | proposed |
| `row-actions-menu` | Row actions menu | `row-actions-menu` | proposed |
| `split-view` | Split view | `split-view` | proposed |

## Observability and evaluation (18)

Original: a trace, log or evaluation view from an open-source observability kit.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `attempt-comparison-list` | Attempt comparison list | `attempt-comparison-list` | proposed |
| `change-ledger` | Change ledger | `change-ledger` | proposed |
| `commit-trail` | Commit trail | `commit-trail` | proposed |
| `edit-timeline` | Edit timeline | `edit-timeline` | proposed |
| `elimination-bracket` | Elimination bracket | `elimination-bracket` | proposed |
| `evaluation-case-grid` | Evaluation case grid | `eval-results` | mapped |
| `evaluation-track` | Evaluation track | `eval-race` | mapped |
| `event-log-brush` | Event log brush | `message-log` | mapped |
| `fault-tree` | Fault tree | `fault-tree` | proposed |
| `findings-feed` | Findings feed | `findings-feed` | proposed |
| `hourly-delivery-heatmap` | Hourly delivery heatmap | `delivery-heatmap` | mapped |
| `latency-range` | Latency range | `latency-range` | proposed |
| `stage-stopwatch` | Stage stopwatch | `lap-timer` | mapped |
| `token-flow` | Token flow | `token-flow` | proposed |
| `tool-fanout-graph` | Tool fan-out graph | `tool-call-graph` | mapped |
| `trace-timeline` | Trace timeline | `run-trace` | mapped |
| `variant-comparison-card` | Variant comparison card | `variant-comparison-card` | proposed |
| `version-score-timeline` | Version score timeline | `deploy-timeline` | mapped |

## Overlays and feedback (24)

Original: a web overlay or feedback primitive (focus trap, dismissal, stacking).

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-alert` | Alert | `alert` | proposed |
| `base-alertdialog` | AlertDialog | `alertdialog` | proposed |
| `base-product-tour` | Product Tour | `product-tour` | proposed |
| `base-loading-overlay` | Loading Overlay | `loading-overlay` | proposed |
| `base-badge` | Badge | `badge` | proposed |
| `base-dialog` | Dialog | `modal-sheet` | mapped |
| `base-empty` | Empty | `empty` | proposed |
| `base-hovercard` | HoverCard | `hovercard` | proposed |
| `base-notification` | Notification | `notification` | proposed |
| `base-popover` | Popover | `popover-panel` | mapped |
| `base-progress` | Progress | `progress-bar` | mapped |
| `base-sheet` | Sheet | `sheet` | proposed |
| `base-shimmer` | Shimmer | `shimmer` | proposed |
| `base-skeleton` | Skeleton | `skeleton` | proposed |
| `base-spinner` | Spinner | `spinner` | proposed |
| `base-tooltip` | Tooltip | `tooltip-hint` | mapped |
| `empty-state-panel` | Empty state panel | `empty-state` | mapped |
| `explained-tooltip` | Explained tooltip | `explained-tooltip` | proposed |
| `loading-placeholder` | Loading placeholder | `loading-skeleton` | mapped |
| `notice-stack` | Notice stack | `notice-stack` | proposed |
| `progress-ring` | Progress ring | `progress-ring` | proposed |
| `quick-edit-popover` | Quick edit popover | `quick-edit-popover` | proposed |
| `status-badge` | Status badge | `status-pill` | mapped |
| `toast-queue` | Toast queue | `toast-stack` | mapped |

## Planning and progress (10)

Original: a plan, checklist or progress block from an open-source interface kit.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-stepper` | Stepper | `stepper` | proposed |
| `checkpoint-timeline` | Checkpoint timeline | `checkpoint-timeline` | mapped |
| `critical-path` | Critical path | `critical-path` | proposed |
| `deep-research-progress` | Deep research progress | `deep-research-progress` | proposed |
| `grouped-setup-checklist` | Grouped setup checklist | `grouped-setup-checklist` | proposed |
| `onboarding-checklist` | Onboarding checklist | `onboarding-checklist` | proposed |
| `phase-loader` | Phase loader | `phase-loader` | proposed |
| `plan-editor` | Plan editor | `plan-editor` | proposed |
| `planned-vs-actual-timeline` | Planned vs actual timeline | `planned-vs-actual-timeline` | proposed |
| `step-trail` | Step trail | `step-trail` | proposed |

## Settings, usage and billing (16)

Original: a settings or usage block from an open-source dashboard kit.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-settings` | Settings | `settings` | proposed |
| `app-directory` | App directory | `app-directory` | proposed |
| `billing-phase-editor` | Billing phase editor | `billing-phase-editor` | proposed |
| `client-context` | Client context | `client-context` | proposed |
| `context-treemap` | Context treemap | `context-treemap` | proposed |
| `context-usage-grid` | Context usage grid | `context-window-meter` | mapped |
| `cost-breakdown-waterfall` | Cost breakdown waterfall | `cost-breakdown-waterfall` | proposed |
| `integration-picker` | Integration picker | `integration-picker` | proposed |
| `integration-settings-card` | Integration settings card | `integration-settings-card` | proposed |
| `invoice-credit` | Invoice and credit note | `invoice-credit` | proposed |
| `memory-manager-panel` | Memory manager panel | `memory-panel` | mapped |
| `pricing-plans` | Pricing plans | `pricing-plans` | proposed |
| `rate-limit-scheduler` | Rate limit scheduler | `rate-limits` | mapped |
| `renewal-clock` | Renewal clock | `renewal-rings` | mapped |
| `setting-toggle-row` | Setting toggle row | `setting-toggle-row` | proposed |
| `usage-meter` | Usage meter | `usage-summary` | mapped |

## Tools, approvals and safety (18)

Original: a tool-call or approval block from an open-source assistant interface kit.

| Component | Title | Harness reference | Status |
| --- | --- | --- | --- |
| `base-diff` | Diff | `diff` | proposed |
| `approval-card` | Approval card | `approval-card` | proposed |
| `approval-stack` | Approval stack | `tool-approval-queue` | mapped |
| `autonomy-level-control` | Autonomy level control | `autonomy-level-control` | proposed |
| `code-block` | Code block | `code-block` | mapped |
| `confirmation-card` | Confirmation card | `confirmation-card` | mapped |
| `draft-review-card` | Draft review card | `draft-review-card` | proposed |
| `file-change-review` | File change review | `file-changes` | mapped |
| `guardrail-funnel` | Guardrail funnel | `guardrail-funnel` | proposed |
| `inline-diff-review` | Inline diff review | `inline-diff-review` | proposed |
| `merge-conflict-matrix` | Merge conflict matrix | `merge-conflict-matrix` | proposed |
| `permission-prompt` | Permission prompt | `permission-prompt` | proposed |
| `terminal-output` | Terminal output | `terminal-output` | mapped |
| `tool-activity` | Tool activity | `tool-activity` | proposed |
| `tool-call-card` | Tool call card | `tool-call-block` | mapped |
| `tool-reach-map` | Tool reach map | `tool-reach-map` | proposed |
| `tool-server-list` | Tool server list | `mcp-servers` | mapped |
| `typed-confirm-dialog` | Typed confirm dialog | `typed-confirm-dialog` | proposed |
