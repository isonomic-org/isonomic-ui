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

| Component | Harness reference | Status |
| --- | --- | --- |
| `agent-finder` | `agent-finder` | proposed |
| `agent-fleet` | `agent-fleet` | proposed |
| `agent-hierarchy-cards` | `agent-hierarchy-cards` | proposed |
| `agent-issue-stack` | `agent-issue-stack` | proposed |
| `agent-loop` | `agent-loop` | proposed |
| `agent-metro-map` | `agent-metro-map` | proposed |
| `agent-network-graph` | `agent-network-graph` | proposed |
| `agent-org-chart` | `agent-org-chart` | proposed |
| `agent-router` | `agent-router` | proposed |
| `agent-run-tree` | `agent-run-tree` | proposed |
| `agent-state-machine` | `agent-state-machine` | proposed |
| `agent-time-split` | `agent-time-split` | proposed |
| `agent-timeline-lanes` | `agent-timeline-lanes` | proposed |
| `agent-timing` | `agent-timing` | proposed |
| `agent-workbench` | `agent-workbench` | proposed |
| `assignment-board` | `assignment-board` | proposed |
| `background-tasks-pill` | `background-tasks-pill` | proposed |
| `flow-builder` | `flow-builder` | proposed |
| `handoff-relay` | `handoff-relay` | proposed |
| `handoff-swimlanes` | `handoff-swimlanes` | proposed |
| `job-queue-view` | `job-queue-view` | proposed |
| `model-router` | `model-router` | proposed |
| `multi-agent-dashboard` | `background-agents` | mapped |
| `petri-net` | `petri-net` | proposed |
| `review-queue-workspace` | `review-queue-workspace` | proposed |
| `run-monitor-card` | `run-monitor-card` | proposed |
| `run-schedule-board` | `run-schedule-board` | proposed |
| `run-status-bar` | `agent-status` | mapped |
| `run-steering-panel` | `run-steering-panel` | proposed |
| `run-window` | `run-window` | proposed |
| `sequence-diagram` | `sequence-diagram` | proposed |
| `task-board` | `task-board` | proposed |
| `task-cell-grid` | `task-cell-grid` | proposed |
| `task-inbox-board` | `task-inbox-board` | proposed |

## Charts and data visualisation (17)

Original: an example from an open-source web charting library.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-meter` | `meter` | proposed |
| `base-chart` | `radar-chart` | mapped |
| `chart-card` | `chart-card` | mapped |
| `diverging-bars` | `diverging-bars` | mapped |
| `dot-histogram` | `dot-histogram` | mapped |
| `hexagon-density-map` | `hex-density` | mapped |
| `isometric-stacked-bars` | `iso-bars` | mapped |
| `metric-change-list` | `metric-change-list` | proposed |
| `metric-trend-card` | `metric-trend-card` | proposed |
| `mirrored-dot-strips` | `mirror-strips` | mapped |
| `radial-dot-cycle` | `radial-dots` | mapped |
| `reach-rings` | `blast-radius` | mapped |
| `sender-triage-scatter` | `inbox-cleanup` | mapped |
| `stacked-breakdown-chart` | `stacked-breakdown-chart` | proposed |
| `stat-grid` | `stat-grid` | mapped |
| `tick-gauge` | `tick-gauge` | mapped |
| `total-breakdown-card` | `total-breakdown-card` | proposed |

## Conversation and messages (30)

Original: a block from an open-source assistant interface kit.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-attachment` | `attachment-preview` | mapped |
| `base-bubble` | `bubble` | proposed |
| `base-message` | `message` | proposed |
| `base-messagescroller` | `messagescroller` | proposed |
| `base-speech` | `speech` | proposed |
| `agent-message-stream` | `agent-message-stream` | proposed |
| `artifact-panel` | `artifact-panel` | mapped |
| `catch-up-summary` | `catch-up-summary` | proposed |
| `chat-thread` | `chat-thread` | mapped |
| `comment-thread` | `comment-thread` | proposed |
| `comments-panel` | `comments-panel` | proposed |
| `conversation-list` | `conversation-list` | mapped |
| `message-action-bar` | `message-branches` | mapped |
| `model-picker` | `model-picker` | mapped |
| `prompt-composer` | `agent-composer` | mapped |
| `prompt-suggestions` | `prompt-suggestions` | mapped |
| `prompt-template-library` | `prompt-template-library` | proposed |
| `question-card` | `agent-question` | mapped |
| `reaction-bar` | `reaction-bar` | proposed |
| `reasoning-steps-panel` | `reasoning-steps-panel` | proposed |
| `reasoning-summary` | `reasoning-summary` | proposed |
| `recommendation-card` | `recommendation-card` | proposed |
| `run-control-composer` | `run-control-composer` | proposed |
| `sent-message` | `user-message` | mapped |
| `sourced-answer` | `source-list` | mapped |
| `streamed-answer` | `streaming-message` | mapped |
| `thinking-indicator` | `loader` | mapped |
| `voice-call-monitor` | `voice-call-monitor` | proposed |
| `voice-session` | `voice-session` | mapped |
| `writing-assistant-card` | `tone-rewrite` | mapped |

## Data display and collections (22)

Original: a web data-display block (table, list, tree, card).

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-timeline` | `timeline` | proposed |
| `base-image-grid` | `image-grid` | proposed |
| `base-carousel` | `carousel` | proposed |
| `base-datatable` | `datatable` | proposed |
| `base-descriptionlist` | `descriptionlist` | proposed |
| `base-image` | `image` | proposed |
| `base-list` | `list` | proposed |
| `base-table` | `table` | proposed |
| `base-tree` | `tree` | proposed |
| `base-virtuallist` | `virtuallist` | proposed |
| `activity-recap` | `activity-recap` | proposed |
| `card` | `surface` | mapped |
| `data-tree-viewer` | `json-viewer` | mapped |
| `decision-table` | `decision-table` | proposed |
| `entity-preview-card` | `entity-preview-card` | proposed |
| `folder-tree` | `folder-tree` | proposed |
| `media-list-row` | `media-list-row` | proposed |
| `project-summary-card` | `project-summary-card` | proposed |
| `repo-map` | `repo-map` | proposed |
| `result-carousel` | `result-carousel` | mapped |
| `sortable-table` | `data-table` | mapped |
| `tips-grid` | `tips-grid` | proposed |

## Decoration and motion (8)

Original: an effect from an open-source web motion library.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-rolling-number` | `rolling-number` | mapped |
| `crossfade` | `crossfade` | proposed |
| `gradient-floor` | `gradient-floor` | proposed |
| `gradient-text` | `gradient-text` | proposed |
| `grid-background` | `grid-background` | proposed |
| `live-cursors-overlay` | `live-cursors-overlay` | proposed |
| `text-reveal` | `text-reveal` | proposed |
| `tilt-card` | `tilt-card` | proposed |

## Foundations (12)

Original: a primitive from an open-source web component library.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-formatted-values` | `formatted-values` | proposed |
| `base-avatar` | `avatar` | proposed |
| `base-icon` | `icon` | proposed |
| `base-kbd` | `kbd` | proposed |
| `base-label` | `label` | proposed |
| `base-markdown` | `markdown` | proposed |
| `base-marker` | `marker` | proposed |
| `base-tag` | `tag` | proposed |
| `base-typography` | `typography` | proposed |
| `identity-avatar` | `agent-avatar` | mapped |
| `shortcut-keys` | `key-hint` | mapped |
| `wordmark` | `wordmark` | proposed |

## Gallery pages (2)

Original: none: gallery pages are compositions, checked by C1 to C3 only.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-introduction` | `introduction` | proposed |
| `base-theme-colors` | `theme-colors` | proposed |

## Inputs and forms (53)

Original: an accessible web form control and its documented keyboard model.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-inline-edit` | `inline-edit` | proposed |
| `base-button` | `button` | proposed |
| `base-calendar` | `calendar` | proposed |
| `base-checkbox` | `choice-controls` | mapped |
| `base-clipboard` | `clipboard` | proposed |
| `base-colorpicker` | `colorpicker` | proposed |
| `base-combobox` | `combobox` | proposed |
| `base-datefield` | `datefield` | proposed |
| `base-datepicker` | `datepicker` | proposed |
| `base-dropdownbutton` | `dropdownbutton` | proposed |
| `base-editor` | `editor` | proposed |
| `base-form` | `form` | proposed |
| `base-input` | `input` | proposed |
| `base-input-group` | `input-group` | proposed |
| `base-numberinput` | `numberinput` | proposed |
| `base-otpinput` | `otpinput` | proposed |
| `base-questionnaire` | `questionnaire` | proposed |
| `base-radio` | `radio` | proposed |
| `base-rating` | `rating` | proposed |
| `base-select` | `select-field` | mapped |
| `base-slider` | `range-slider` | mapped |
| `base-switch` | `switch` | proposed |
| `base-textarea` | `textarea` | proposed |
| `base-timefield` | `timefield` | proposed |
| `base-timepicker` | `timepicker` | proposed |
| `base-toggle` | `toggle` | proposed |
| `action-button` | `action-button` | mapped |
| `amount-stepper` | `amount-stepper` | proposed |
| `autosave-notes` | `autosave-notes` | proposed |
| `checked-text-field` | `checked-text-field` | proposed |
| `contrast-color-picker` | `contrast-color-picker` | proposed |
| `described-dropdown` | `described-dropdown` | proposed |
| `due-date-picker` | `date-field` | mapped |
| `file-dropzone` | `drop-zone` | mapped |
| `filter-menu` | `filter-menu` | proposed |
| `fit-field` | `match-field` | mapped |
| `form-card` | `form-card` | mapped |
| `form-select` | `form-select` | proposed |
| `labelled-field` | `text-field` | mapped |
| `labelled-icon-button` | `labelled-icon-button` | proposed |
| `negotiation-range-card` | `clause-playbook` | mapped |
| `option-tree` | `option-tree` | proposed |
| `period-picker` | `period-picker` | proposed |
| `quick-decision-list` | `quick-decision-list` | proposed |
| `score-rating` | `score-rating` | proposed |
| `search-picker` | `search-picker` | proposed |
| `segmented-switcher` | `segmented-control` | mapped |
| `select-all-checklist` | `select-all-checklist` | proposed |
| `step-form-wizard` | `step-form-wizard` | proposed |
| `tag-input` | `tag-input` | proposed |
| `time-slot-picker` | `slot-picker` | mapped |
| `toggle-button-set` | `toggle-button-set` | proposed |
| `verification-code-field` | `verification-code-field` | proposed |

## Navigation and layout (29)

Original: a web navigation or layout primitive and its keyboard model.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-accordion` | `disclosure` | mapped |
| `base-appbar` | `appbar` | proposed |
| `base-aspect-ratio` | `aspect-ratio` | proposed |
| `base-breadcrumb` | `breadcrumb` | proposed |
| `base-collapsible` | `collapsible` | proposed |
| `base-command` | `command` | proposed |
| `base-dock` | `dock` | proposed |
| `base-gridlayout` | `gridlayout` | proposed |
| `base-groupbox` | `groupbox` | proposed |
| `base-layout-direction` | `layout-direction` | proposed |
| `base-menu` | `action-menu` | mapped |
| `base-nativemenu` | `nativemenu` | proposed |
| `base-pagination` | `pagination` | proposed |
| `base-resizable` | `resizable` | proposed |
| `base-scrollbar` | `scrollbar` | proposed |
| `base-separator` | `separator` | proposed |
| `base-sidebar` | `sidebar` | proposed |
| `base-statusbar` | `statusbar` | proposed |
| `base-tabs` | `tab-panels` | mapped |
| `base-toolbar` | `toolbar` | proposed |
| `command-palette` | `command-palette` | proposed |
| `fading-scroll-area` | `fading-scroll-area` | proposed |
| `fallback-route-view` | `fallback-route-view` | proposed |
| `labelled-divider` | `labelled-divider` | proposed |
| `page-navigator` | `page-navigator` | proposed |
| `path-breadcrumb` | `path-breadcrumb` | proposed |
| `profile-menu` | `profile-menu` | proposed |
| `row-actions-menu` | `row-actions-menu` | proposed |
| `split-view` | `split-view` | proposed |

## Observability and evaluation (18)

Original: a trace, log or evaluation view from an open-source observability kit.

| Component | Harness reference | Status |
| --- | --- | --- |
| `attempt-comparison-list` | `attempt-comparison-list` | proposed |
| `change-ledger` | `change-ledger` | proposed |
| `commit-trail` | `commit-trail` | proposed |
| `edit-timeline` | `edit-timeline` | proposed |
| `elimination-bracket` | `elimination-bracket` | proposed |
| `evaluation-case-grid` | `eval-results` | mapped |
| `evaluation-track` | `eval-race` | mapped |
| `event-log-brush` | `message-log` | mapped |
| `fault-tree` | `fault-tree` | proposed |
| `findings-feed` | `findings-feed` | proposed |
| `hourly-delivery-heatmap` | `delivery-heatmap` | mapped |
| `latency-range` | `latency-range` | proposed |
| `stage-stopwatch` | `lap-timer` | mapped |
| `token-flow` | `token-flow` | proposed |
| `tool-fanout-graph` | `tool-call-graph` | mapped |
| `trace-timeline` | `run-trace` | mapped |
| `variant-comparison-card` | `variant-comparison-card` | proposed |
| `version-score-timeline` | `deploy-timeline` | mapped |

## Overlays and feedback (24)

Original: a web overlay or feedback primitive (focus trap, dismissal, stacking).

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-alert` | `alert` | proposed |
| `base-alertdialog` | `alertdialog` | proposed |
| `base-product-tour` | `product-tour` | proposed |
| `base-loading-overlay` | `loading-overlay` | proposed |
| `base-badge` | `badge` | proposed |
| `base-dialog` | `modal-sheet` | mapped |
| `base-empty` | `empty` | proposed |
| `base-hovercard` | `hovercard` | proposed |
| `base-notification` | `notification` | proposed |
| `base-popover` | `popover-panel` | mapped |
| `base-progress` | `progress-bar` | mapped |
| `base-sheet` | `sheet` | proposed |
| `base-shimmer` | `shimmer` | proposed |
| `base-skeleton` | `skeleton` | proposed |
| `base-spinner` | `spinner` | proposed |
| `base-tooltip` | `tooltip-hint` | mapped |
| `empty-state-panel` | `empty-state` | mapped |
| `explained-tooltip` | `explained-tooltip` | proposed |
| `loading-placeholder` | `loading-skeleton` | mapped |
| `notice-stack` | `notice-stack` | proposed |
| `progress-ring` | `progress-ring` | proposed |
| `quick-edit-popover` | `quick-edit-popover` | proposed |
| `status-badge` | `status-pill` | mapped |
| `toast-queue` | `toast-stack` | mapped |

## Planning and progress (10)

Original: a plan, checklist or progress block from an open-source interface kit.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-stepper` | `stepper` | proposed |
| `checkpoint-timeline` | `checkpoint-timeline` | mapped |
| `critical-path` | `critical-path` | proposed |
| `deep-research-progress` | `deep-research-progress` | proposed |
| `grouped-setup-checklist` | `grouped-setup-checklist` | proposed |
| `onboarding-checklist` | `onboarding-checklist` | proposed |
| `phase-loader` | `phase-loader` | proposed |
| `plan-editor` | `plan-editor` | proposed |
| `planned-vs-actual-timeline` | `planned-vs-actual-timeline` | proposed |
| `step-trail` | `step-trail` | proposed |

## Settings, usage and billing (16)

Original: a settings or usage block from an open-source dashboard kit.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-settings` | `settings` | proposed |
| `app-directory` | `app-directory` | proposed |
| `billing-phase-editor` | `billing-phase-editor` | proposed |
| `client-context` | `client-context` | proposed |
| `context-treemap` | `context-treemap` | proposed |
| `context-usage-grid` | `context-window-meter` | mapped |
| `cost-breakdown-waterfall` | `cost-breakdown-waterfall` | proposed |
| `integration-picker` | `integration-picker` | proposed |
| `integration-settings-card` | `integration-settings-card` | proposed |
| `invoice-credit` | `invoice-credit` | proposed |
| `memory-manager-panel` | `memory-panel` | mapped |
| `pricing-plans` | `pricing-plans` | proposed |
| `rate-limit-scheduler` | `rate-limits` | mapped |
| `renewal-clock` | `renewal-rings` | mapped |
| `setting-toggle-row` | `setting-toggle-row` | proposed |
| `usage-meter` | `usage-summary` | mapped |

## Tools, approvals and safety (18)

Original: a tool-call or approval block from an open-source assistant interface kit.

| Component | Harness reference | Status |
| --- | --- | --- |
| `base-diff` | `diff` | proposed |
| `approval-card` | `approval-card` | proposed |
| `approval-stack` | `tool-approval-queue` | mapped |
| `autonomy-level-control` | `autonomy-level-control` | proposed |
| `code-block` | `code-block` | mapped |
| `confirmation-card` | `confirmation-card` | mapped |
| `draft-review-card` | `draft-review-card` | proposed |
| `file-change-review` | `file-changes` | mapped |
| `guardrail-funnel` | `guardrail-funnel` | proposed |
| `inline-diff-review` | `inline-diff-review` | proposed |
| `merge-conflict-matrix` | `merge-conflict-matrix` | proposed |
| `permission-prompt` | `permission-prompt` | proposed |
| `terminal-output` | `terminal-output` | mapped |
| `tool-activity` | `tool-activity` | proposed |
| `tool-call-card` | `tool-call-block` | mapped |
| `tool-reach-map` | `tool-reach-map` | proposed |
| `tool-server-list` | `mcp-servers` | mapped |
| `typed-confirm-dialog` | `typed-confirm-dialog` | proposed |
