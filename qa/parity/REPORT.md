# Parity and QA report

Written by `qa/parity/summary.py`. Every component of the gallery, worst first: by parity
diff score where the reference was played, then by QA findings.

This run was made on one Linux machine under virtual displays (six in parallel): the scripts and the C5 and C7 checks at 960 px in the light theme, C1 to C3 at 360, 960 and 1440 px in both themes. The reference harness lives in a private repository that was not available here, so no step was played against the reference and no component has a diff score yet; every row is ranked by its QA findings. To fill the Score column, serve the harness, set PARITY_REF_URL, run parity.py, then run this script again with --parity. C11 covers the components of crates/extra only. C5 and C7 were rerun after the full run, C7 with blinking carets and clocks masked out, score-rating after its hover fix.

## Counts

| | Count |
| --- | ---: |
| Components (gallery stories) | 293 |
| With a parity spec | 293 |
| With a behaviour script | 293 |
| Mapped to a reference | 82 |
| Of those, spec still drafted from our side only | 70 |
| No reference counterpart (spec plays our side alone) | 211 |
| With a parity diff score from this run | 0 |
| QA checks run in this run | 293 |
| C1: pass / warn / fail / not run | 293 / 0 / 0 / 0 |
| C2: pass / warn / fail / not run | 217 / 76 / 0 / 0 |
| C3: pass / warn / fail / not run | 266 / 27 / 0 / 0 |
| C4: pass / warn / fail / not run | 209 / 0 / 29 / 55 |
| C5: pass / warn / fail / not run | 112 / 122 / 0 / 59 |
| C6: pass / warn / fail / not run | 209 / 19 / 39 / 26 |
| C7: pass / warn / fail / not run | 168 / 125 / 0 / 0 |
| C8: pass / warn / fail / not run | 288 / 0 / 0 / 5 |
| C9: pass / warn / fail / not run | 285 / 8 / 0 / 0 |
| C10: pass / warn / fail / not run | 247 / 46 / 0 / 0 |
| C11: pass / warn / fail / not run | 198 / 1 / 0 / 94 |
| Controls keeping the arrow cursor (C5) | 146 |
| Controls with no visible hover state (C5) | 456 |
| Controls with no visible pressed state (C5) | 327 |
| Scripted steps that failed | 98 |

## Components, worst first

Score: share of pixels that differ from the reference, in per cent (failed steps / judged steps).
QA: C1 to C11 in order (ok, warn, FAIL, info, - for not run). Gaps: controls without a cursor /
hover / pressed state.

| # | Component | Reference | Spec steps | Script steps | Score | QA | Failed steps | Gaps |
| ---: | --- | --- | ---: | ---: | --- | --- | ---: | --- |
| 1 | file-change-review | file-changes | 34 | 21 | not played | ok warn ok FAIL warn FAIL warn ok ok ok ok | 3 | 1 / 6 / 6 |
| 2 | segmented-switcher | segmented-control | 6 | 19 | not played | ok warn ok FAIL warn FAIL warn ok ok ok ok | 2 | 0 / 3 / 3 |
| 3 | diverging-bars | diverging-bars | 23 | 17 | not played | ok ok ok FAIL warn FAIL ok ok ok ok ok | 3 | 0 / 7 / 6 |
| 4 | writing-assistant-card | tone-rewrite | 39 | 18 | not played | ok ok ok FAIL warn FAIL ok ok ok ok ok | 3 | 0 / 2 / 2 |
| 5 | agent-message-stream | - | 15 | 20 | no reference | ok ok ok FAIL warn FAIL ok ok ok ok ok | 2 | 0 / 1 / 1 |
| 6 | prompt-composer | agent-composer | 37 | 12 | not played | ok ok ok FAIL warn FAIL ok ok ok ok ok | 2 | 0 / 1 / 1 |
| 7 | client-context | - | 39 | 21 | no reference | ok warn warn FAIL warn warn warn ok ok warn ok | 1 | 0 / 2 / 2 |
| 8 | agent-router | - | 16 | 19 | no reference | ok warn warn ok warn FAIL warn ok ok warn ok | 1 | 2 / 0 / 0 |
| 9 | decision-table | - | 35 | 21 | no reference | ok warn warn ok warn FAIL warn ok ok ok ok | 2 | 6 / 7 / 7 |
| 10 | invoice-credit | - | 38 | 19 | no reference | ok warn warn FAIL warn ok warn ok ok ok ok | 2 | 0 / 7 / 7 |
| 11 | commit-trail | - | 31 | 17 | no reference | ok warn warn ok warn FAIL warn ok ok ok ok | 2 | 4 / 4 / 4 |
| 12 | event-log-brush | message-log | 38 | 21 | not played | ok ok ok ok warn FAIL warn ok ok warn ok | 3 | 7 / 15 / 7 |
| 13 | result-carousel | result-carousel | 30 | 13 | not played | ok warn ok ok warn FAIL warn ok ok ok ok | 2 | 2 / 5 / 2 |
| 14 | artifact-panel | artifact-panel | 39 | 14 | not played | ok warn ok ok warn FAIL warn ok ok ok ok | 2 | 0 / 4 / 4 |
| 15 | run-status-bar | agent-status | 39 | 10 | not played | ok ok ok ok warn FAIL warn info ok warn ok | 2 | 8 / 0 / 0 |
| 16 | assignment-board | - | 15 | 19 | no reference | ok warn ok FAIL warn ok warn ok ok ok ok | 1 | 1 / 8 / 8 |
| 17 | rate-limit-scheduler | rate-limits | 31 | 15 | not played | ok warn ok ok warn FAIL warn ok ok ok ok | 1 | 7 / 1 / 1 |
| 18 | base-tabs | tab-panels | 39 | 15 | not played | ok warn ok FAIL warn ok warn ok ok ok - | 1 | 0 / 4 / 4 |
| 19 | base-layout-direction | - | 35 | 21 | no reference | ok warn ok FAIL warn ok warn ok ok ok - | 1 | 0 / 2 / 1 |
| 20 | base-diff | - | 31 | 13 | no reference | ok warn ok FAIL warn ok warn ok ok ok - | 1 | 0 / 1 / 1 |
| 21 | base-editor | - | 18 | 14 | no reference | ok ok ok FAIL warn warn warn ok ok ok - | 1 | 0 / 1 / 1 |
| 22 | agent-workbench | - | 36 | 16 | no reference | ok warn ok ok ok FAIL warn ok ok warn ok | 1 | 0 / 0 / 0 |
| 23 | petri-net | - | 23 | 15 | no reference | ok warn ok FAIL ok ok warn ok ok ok ok | 3 | 0 / 0 / 0 |
| 24 | media-list-row | - | 17 | 18 | no reference | ok ok ok ok warn FAIL warn ok ok ok ok | 2 | 0 / 4 / 0 |
| 25 | due-date-picker | date-field | 39 | 18 | not played | ok ok ok ok warn FAIL warn ok ok ok ok | 2 | 1 / 1 / 1 |
| 26 | context-usage-grid | context-window-meter | 15 | 7 | not played | ok warn ok FAIL ok ok warn ok ok ok ok | 2 | 0 / 0 / 0 |
| 27 | memory-manager-panel | memory-panel | 39 | 16 | not played | ok ok ok FAIL warn warn ok ok ok ok ok | 1 | 2 / 3 / 3 |
| 28 | agent-fleet | - | 24 | 12 | no reference | ok ok ok ok warn FAIL ok ok ok warn ok | 1 | 0 / 3 / 3 |
| 29 | base-dock | - | 22 | 13 | no reference | ok ok ok FAIL warn ok warn ok ok ok - | 1 | 1 / 2 / 2 |
| 30 | hourly-delivery-heatmap | delivery-heatmap | 30 | 12 | not played | ok ok ok ok warn FAIL warn ok ok ok ok | 1 | 0 / 1 / 1 |
| 31 | agent-timeline-lanes | - | 19 | 15 | no reference | ok ok ok ok ok FAIL warn ok ok warn ok | 1 | 0 / 0 / 0 |
| 32 | base-numberinput | - | 14 | 21 | no reference | ok warn ok FAIL ok ok warn ok ok ok - | 1 | 0 / 0 / 0 |
| 33 | flow-builder | - | 23 | 18 | no reference | ok warn ok ok ok FAIL warn ok ok ok ok | 1 | 0 / 0 / 0 |
| 34 | isometric-stacked-bars | iso-bars | 2 | 5 | not played | ok ok warn - info FAIL ok ok ok warn ok | 1 | 0 / 0 / 0 |
| 35 | checkpoint-timeline | checkpoint-timeline | 18 | 21 | not played | ok ok ok ok warn FAIL ok ok ok ok ok | 3 | 10 / 0 / 0 |
| 36 | chart-card | chart-card | 37 | 16 | not played | ok ok ok ok warn FAIL ok ok ok ok ok | 2 | 0 / 9 / 2 |
| 37 | voice-session | voice-session | 8 | 13 | not played | ok ok ok ok warn FAIL ok ok ok ok ok | 2 | 4 / 3 / 3 |
| 38 | data-tree-viewer | json-viewer | 36 | 18 | not played | ok ok ok ok warn FAIL ok ok ok ok ok | 2 | 8 / 0 / 0 |
| 39 | code-block | code-block | 14 | 3 | not played | ok ok ok FAIL warn ok ok ok ok ok ok | 2 | 0 / 1 / 1 |
| 40 | sender-triage-scatter | inbox-cleanup | 7 | 11 | not played | ok ok ok ok warn FAIL ok ok ok ok ok | 2 | 0 / 1 / 0 |
| 41 | dot-histogram | dot-histogram | 2 | 5 | not played | ok ok ok - info FAIL ok ok ok warn ok | 2 | 0 / 0 / 0 |
| 42 | mirrored-dot-strips | mirror-strips | 2 | 5 | not played | ok ok ok - info FAIL ok ok ok warn ok | 2 | 0 / 0 / 0 |
| 43 | negotiation-range-card | clause-playbook | 2 | 5 | not played | ok ok ok - info FAIL warn ok ok ok ok | 2 | 0 / 0 / 0 |
| 44 | split-view | - | 3 | 7 | no reference | ok ok ok ok ok FAIL warn ok ok ok ok | 2 | 0 / 0 / 0 |
| 45 | version-score-timeline | deploy-timeline | 2 | 5 | not played | ok ok ok - info FAIL warn ok ok ok ok | 2 | 0 / 0 / 0 |
| 46 | cost-breakdown-waterfall | - | 20 | 8 | no reference | ok ok ok FAIL warn info ok ok ok ok ok | 1 | 0 / 10 / 10 |
| 47 | agent-finder | - | 26 | 21 | no reference | ok ok ok ok warn FAIL ok ok ok ok ok | 1 | 0 / 8 / 7 |
| 48 | message-action-bar | message-branches | 34 | 4 | not played | ok ok ok FAIL warn ok ok ok ok ok ok | 1 | 0 / 6 / 6 |
| 49 | toggle-button-set | - | 26 | 13 | no reference | ok ok ok FAIL warn ok ok ok ok ok ok | 1 | 0 / 4 / 4 |
| 50 | base-gridlayout | - | 22 | 15 | no reference | ok ok ok FAIL warn ok ok ok ok ok - | 1 | 0 / 4 / 1 |
| 51 | context-treemap | - | 21 | 15 | no reference | ok ok ok ok warn FAIL ok ok ok ok ok | 1 | 1 / 2 / 2 |
| 52 | approval-stack | tool-approval-queue | 34 | 15 | not played | ok ok ok FAIL warn ok ok ok ok ok ok | 1 | 0 / 1 / 1 |
| 53 | usage-meter | usage-summary | 19 | 2 | not played | ok ok ok FAIL warn ok ok ok ok ok ok | 1 | 0 / 1 / 1 |
| 54 | hexagon-density-map | hex-density | 2 | 5 | not played | ok ok ok - info FAIL warn ok ok ok ok | 1 | 0 / 0 / 0 |
| 55 | search-picker | - | 4 | 13 | no reference | ok ok ok ok ok FAIL warn ok ok ok ok | 1 | 0 / 0 / 0 |
| 56 | shortcut-keys | key-hint | 0 | 3 | not played | ok ok ok - info FAIL warn ok ok ok ok | 1 | 0 / 0 / 0 |
| 57 | tool-fanout-graph | tool-call-graph | 2 | 7 | not played | ok ok ok - info FAIL ok ok ok warn ok | 1 | 0 / 0 / 0 |
| 58 | base-alertdialog | - | 27 | 15 | no reference | ok ok ok FAIL ok ok ok ok ok ok - | 3 | 0 / 0 / 0 |
| 59 | findings-feed | - | 20 | 7 | no reference | ok ok ok FAIL ok ok ok ok ok ok ok | 1 | 0 / 0 / 0 |
| 60 | quick-decision-list | quick-decision-list | 7 | 4 | not played | ok ok ok FAIL ok ok ok ok ok ok ok | 1 | 0 / 0 / 0 |
| 61 | stacked-breakdown-chart | - | 3 | 3 | no reference | ok ok ok FAIL info ok ok ok ok ok ok | 1 | 0 / 0 / 0 |
| 62 | wordmark | - | 0 | 3 | no reference | ok ok ok - info FAIL ok ok ok ok ok | 1 | 0 / 0 / 0 |
| 63 | task-board | - | 33 | 23 | no reference | ok warn warn ok warn warn warn ok ok ok ok | 0 | 5 / 4 / 4 |
| 64 | model-router | - | 32 | 15 | no reference | ok warn warn ok warn ok warn ok ok warn ok | 0 | 0 / 4 / 2 |
| 65 | base-button | - | 34 | 15 | no reference | ok warn ok ok warn ok warn ok warn warn - | 0 | 0 / 3 / 2 |
| 66 | deep-research-progress | - | 32 | 20 | no reference | ok warn ok ok warn warn warn ok ok ok ok | 0 | 5 / 5 / 3 |
| 67 | agent-hierarchy-cards | - | 19 | 6 | no reference | ok warn ok ok warn info warn ok ok warn ok | 0 | 0 / 6 / 6 |
| 68 | base-questionnaire | - | 32 | 17 | no reference | ok warn ok ok warn warn warn ok ok ok - | 0 | 0 / 11 / 0 |
| 69 | base-attachment | attachment-preview | 11 | 15 | not played | ok warn ok ok warn ok warn ok ok warn - | 0 | 2 / 5 / 3 |
| 70 | base-textarea | - | 34 | 21 | no reference | ok warn ok ok warn warn warn ok ok ok - | 0 | 4 / 4 / 0 |
| 71 | handoff-swimlanes | - | 34 | 17 | no reference | ok warn ok ok warn ok warn ok ok warn ok | 0 | 0 / 4 / 3 |
| 72 | pricing-plans | - | 39 | 15 | no reference | ok warn warn ok warn ok warn ok ok ok ok | 0 | 0 / 2 / 2 |
| 73 | conversation-list | conversation-list | 39 | 19 | not played | ok warn ok ok warn ok warn ok ok warn ok | 0 | 0 / 2 / 0 |
| 74 | app-directory | - | 34 | 21 | no reference | ok warn warn ok ok warn warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 75 | period-picker | - | 30 | 15 | no reference | ok warn ok ok warn ok warn ok ok ok ok | 0 | 0 / 17 / 17 |
| 76 | base-datatable | - | 35 | 15 | no reference | ok warn ok ok warn ok warn ok ok ok - | 0 | 9 / 11 / 11 |
| 77 | permission-prompt | - | 34 | 6 | no reference | ok warn ok ok warn ok warn ok ok ok ok | 0 | 0 / 11 / 11 |
| 78 | background-tasks-pill | - | 19 | 6 | no reference | ok ok ok ok warn ok warn ok ok warn ok | 0 | 7 / 7 / 7 |
| 79 | base-checkbox | choice-controls | 29 | 15 | not played | ok ok warn ok warn ok warn ok ok ok - | 0 | 0 / 6 / 5 |
| 80 | trace-timeline | run-trace | 39 | 7 | not played | ok warn ok ok warn ok warn ok ok ok ok | 0 | 0 / 5 / 5 |
| 81 | base-sidebar | - | 34 | 5 | no reference | ok warn ok ok warn ok warn ok ok ok - | 0 | 0 / 4 / 4 |
| 82 | guardrail-funnel | - | 34 | 9 | no reference | ok ok warn ok warn ok ok ok ok warn ok | 0 | 0 / 4 / 3 |
| 83 | sortable-table | data-table | 34 | 16 | not played | ok warn ok ok warn ok warn ok ok ok ok | 0 | 0 / 3 / 3 |
| 84 | toast-queue | toast-stack | 20 | 11 | not played | ok warn ok ok warn ok warn ok ok ok ok | 0 | 2 / 2 / 2 |
| 85 | base-carousel | - | 28 | 15 | no reference | ok warn ok ok warn ok warn ok ok ok - | 0 | 1 / 2 / 2 |
| 86 | base-switch | - | 24 | 13 | no reference | ok warn ok ok warn ok warn ok ok ok - | 0 | 0 / 5 / 0 |
| 87 | token-flow | - | 28 | 7 | no reference | ok ok warn ok warn ok warn ok ok ok ok | 0 | 0 / 2 / 2 |
| 88 | base-groupbox | - | 29 | 15 | no reference | ok warn ok ok warn ok warn ok ok ok - | 0 | 0 / 3 / 0 |
| 89 | run-monitor-card | - | 10 | 7 | no reference | ok ok ok ok warn warn warn ok ok ok ok | 0 | 3 / 0 / 0 |
| 90 | thinking-indicator | loader | 9 | 9 | not played | ok warn ok ok warn ok warn info ok ok ok | 0 | 0 / 3 / 0 |
| 91 | base-calendar | - | 22 | 14 | no reference | ok warn ok ok warn info warn ok ok ok - | 0 | 0 / 1 / 1 |
| 92 | base-select | select-field | 21 | 18 | not played | ok ok ok ok warn warn warn ok ok ok - | 0 | 0 / 1 / 1 |
| 93 | evaluation-case-grid | eval-results | 33 | 18 | not played | ok ok ok ok warn ok warn ok ok warn ok | 0 | 0 / 1 / 1 |
| 94 | setting-toggle-row | - | 8 | 7 | no reference | ok warn ok ok warn ok warn ok ok ok ok | 0 | 0 / 2 / 0 |
| 95 | base-toolbar | - | 34 | 18 | no reference | ok warn ok ok warn ok warn ok ok ok - | 0 | 0 / 1 / 0 |
| 96 | integration-picker | - | 11 | 16 | no reference | ok ok warn ok warn ok warn ok ok ok ok | 0 | 0 / 1 / 0 |
| 97 | tick-gauge | tick-gauge | 3 | 5 | not played | ok warn ok ok warn ok warn ok ok ok ok | 0 | 0 / 1 / 0 |
| 98 | agent-metro-map | - | 29 | 15 | no reference | ok warn ok ok ok ok warn ok ok warn ok | 0 | 0 / 0 / 0 |
| 99 | agent-org-chart | - | 22 | 21 | no reference | ok warn ok ok ok ok warn ok ok warn ok | 0 | 0 / 0 / 0 |
| 100 | base-input | - | 26 | 21 | no reference | ok warn ok ok ok warn warn ok ok ok - | 0 | 0 / 0 / 0 |
| 101 | base-kbd | - | 0 | 2 | no reference | ok warn warn - info info warn ok ok ok - | 0 | 0 / 0 / 0 |
| 102 | base-theme-colors | - | 34 | 14 | no reference | ok warn warn ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 103 | base-virtuallist | - | 18 | 11 | no reference | ok warn ok ok ok ok warn ok ok warn - | 0 | 0 / 0 / 0 |
| 104 | labelled-field | text-field | 8 | 11 | not played | ok warn ok ok ok warn warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 105 | voice-call-monitor | - | 20 | 7 | no reference | ok warn ok ok ok warn warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 106 | question-card | agent-question | 32 | 6 | not played | ok ok warn ok warn ok ok ok ok ok ok | 0 | 11 / 11 / 11 |
| 107 | command-palette | - | 23 | 5 | no reference | ok ok ok ok warn warn ok ok ok ok ok | 0 | 5 / 6 / 6 |
| 108 | base-image-grid | - | 23 | 15 | no reference | ok ok warn ok warn ok ok ok ok ok - | 0 | 0 / 6 / 6 |
| 109 | fit-field | match-field | 16 | 7 | not played | ok ok ok ok warn ok ok ok ok warn ok | 0 | 0 / 5 / 5 |
| 110 | renewal-clock | renewal-rings | 16 | 15 | not played | ok ok ok ok warn ok ok ok ok warn ok | 0 | 0 / 5 / 5 |
| 111 | stat-grid | stat-grid | 15 | 13 | not played | ok ok ok ok warn ok warn ok ok ok ok | 0 | 0 / 5 / 4 |
| 112 | base-settings | - | 34 | 18 | no reference | ok ok ok ok warn ok warn ok ok ok - | 0 | 0 / 5 / 1 |
| 113 | action-button | action-button | 11 | 15 | not played | ok ok ok ok warn ok ok ok ok warn ok | 0 | 3 / 0 / 0 |
| 114 | base-collapsible | - | 29 | 9 | no reference | ok ok ok ok warn ok warn ok ok ok - | 0 | 0 / 2 / 1 |
| 115 | base-form | - | 19 | 15 | no reference | ok ok ok ok warn warn ok ok ok ok - | 0 | 0 / 2 / 1 |
| 116 | prompt-suggestions | prompt-suggestions | 9 | 15 | not played | ok ok ok ok warn ok warn ok ok ok ok | 0 | 0 / 3 / 0 |
| 117 | chat-thread | chat-thread | 8 | 7 | not played | ok ok ok ok warn warn ok ok ok ok ok | 0 | 0 / 2 / 0 |
| 118 | draft-review-card | - | 21 | 7 | no reference | ok ok ok ok warn ok warn ok ok ok ok | 0 | 0 / 1 / 1 |
| 119 | terminal-output | terminal-output | 4 | 7 | not played | ok ok ok ok warn ok ok ok ok warn ok | 0 | 0 / 2 / 0 |
| 120 | time-slot-picker | slot-picker | 33 | 12 | not played | ok ok ok ok warn ok warn ok ok ok ok | 0 | 0 / 1 / 1 |
| 121 | base-icon | - | 15 | 7 | no reference | ok ok ok ok warn ok warn ok ok ok - | 0 | 1 / 0 / 0 |
| 122 | base-rolling-number | rolling-number | 0 | 5 | not played | ok ok ok ok warn ok warn ok ok ok - | 0 | 0 / 1 / 0 |
| 123 | card | surface | 0 | 7 | not played | ok ok warn ok warn ok ok ok ok ok ok | 0 | 0 / 1 / 0 |
| 124 | form-card | form-card | 19 | 21 | not played | ok ok ok ok warn ok ok ok warn ok ok | 0 | 0 / 1 / 0 |
| 125 | agent-issue-stack | - | 15 | 17 | no reference | ok ok warn ok ok ok ok ok warn ok ok | 0 | 0 / 0 / 0 |
| 126 | agent-state-machine | - | 23 | 15 | no reference | ok warn ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 127 | autosave-notes | - | 5 | 8 | no reference | ok warn ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 128 | base-bubble | - | 15 | 7 | no reference | ok ok ok ok ok ok warn ok warn ok - | 0 | 0 / 0 / 0 |
| 129 | base-chart | radar-chart | 3 | 5 | not played | ok ok ok ok ok ok warn ok ok warn - | 0 | 0 / 0 / 0 |
| 130 | base-clipboard | - | 8 | 12 | no reference | ok warn ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 131 | base-colorpicker | - | 6 | 3 | no reference | ok warn ok - info ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 132 | base-hovercard | - | 24 | 5 | no reference | ok ok ok ok ok ok warn ok warn ok - | 0 | 0 / 0 / 0 |
| 133 | base-marker | - | 6 | 5 | no reference | ok ok ok ok ok ok ok ok warn warn - | 0 | 0 / 0 / 0 |
| 134 | base-pagination | - | 33 | 13 | no reference | ok warn ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 135 | base-progress | progress-bar | 0 | 5 | not played | ok warn ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 136 | base-radio | - | 17 | 9 | no reference | ok ok warn ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 137 | base-resizable | - | 16 | 15 | no reference | ok warn ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 138 | base-separator | - | 0 | 2 | no reference | ok warn ok - info info warn ok ok ok - | 0 | 0 / 0 / 0 |
| 139 | base-sheet | - | 23 | 18 | no reference | ok warn ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 140 | base-slider | range-slider | 19 | 5 | not played | ok warn ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 141 | base-speech | - | 8 | 11 | no reference | ok warn ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 142 | base-stepper | - | 6 | 3 | no reference | ok warn ok - info ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 143 | base-table | - | 8 | 3 | no reference | ok warn ok - info ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 144 | base-tree | - | 28 | 11 | no reference | ok warn ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 145 | checked-text-field | - | 9 | 11 | no reference | ok warn ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 146 | empty-state-panel | empty-state | 18 | 15 | not played | ok warn ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 147 | gradient-floor | - | 0 | 2 | no reference | ok ok ok - info info warn ok ok warn ok | 0 | 0 / 0 / 0 |
| 148 | labelled-divider | - | 3 | 4 | no reference | ok warn ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 149 | loading-placeholder | loading-skeleton | 0 | 2 | not played | ok warn ok - info info warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 150 | merge-conflict-matrix | - | 18 | 3 | no reference | ok warn ok - info ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 151 | option-tree | - | 9 | 9 | no reference | ok warn ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 152 | radial-dot-cycle | radial-dots | 2 | 5 | not played | ok ok ok - info warn ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 153 | reach-rings | blast-radius | 2 | 5 | not played | ok ok ok - info warn ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 154 | run-schedule-board | - | 3 | 5 | no reference | ok warn ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 155 | sequence-diagram | - | 6 | 10 | no reference | ok warn ok ok ok info warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 156 | streamed-answer | streaming-message | 24 | 3 | not played | ok ok warn ok ok ok ok ok ok ok warn | 0 | 0 / 0 / 0 |
| 157 | base-command | - | 32 | 21 | no reference | ok ok ok ok warn ok ok ok ok ok - | 0 | 16 / 6 / 6 |
| 158 | sourced-answer | source-list | 38 | 5 | not played | ok ok ok ok warn ok ok ok ok ok ok | 0 | 7 / 8 / 8 |
| 159 | base-accordion | disclosure | 23 | 15 | not played | ok ok ok ok warn ok ok ok ok ok - | 0 | 0 / 9 / 9 |
| 160 | agent-run-tree | - | 22 | 15 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 8 / 8 |
| 161 | folder-tree | - | 19 | 16 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 7 / 7 |
| 162 | contrast-color-picker | - | 23 | 15 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 7 / 3 |
| 163 | edit-timeline | - | 20 | 15 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 8 / 2 |
| 164 | review-queue-workspace | - | 19 | 11 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 5 / 5 |
| 165 | tool-server-list | mcp-servers | 34 | 16 | not played | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 6 / 4 |
| 166 | variant-comparison-card | - | 24 | 5 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 7 / 2 |
| 167 | base-datepicker | - | 33 | 9 | no reference | ok ok ok ok warn ok ok ok ok ok - | 0 | 0 / 4 / 4 |
| 168 | select-all-checklist | - | 15 | 11 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 3 / 3 |
| 169 | tool-call-card | tool-call-card | 12 | 3 | not played | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 6 / 0 |
| 170 | total-breakdown-card | - | 28 | 4 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 3 / 3 |
| 171 | autonomy-level-control | - | 23 | 4 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 2 / 2 |
| 172 | grouped-setup-checklist | - | 22 | 5 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 4 / 0 |
| 173 | reasoning-steps-panel | - | 9 | 4 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 2 / 1 |
| 174 | base-breadcrumb | - | 10 | 8 | no reference | ok ok ok ok warn info ok ok ok ok - | 0 | 0 / 1 / 1 |
| 175 | base-loading-overlay | - | 13 | 7 | no reference | ok ok ok ok warn ok ok ok ok ok - | 0 | 0 / 2 / 0 |
| 176 | base-toggle | - | 34 | 15 | no reference | ok ok ok ok warn ok ok ok ok ok - | 0 | 0 / 2 / 0 |
| 177 | file-dropzone | drop-zone | 27 | 5 | not played | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 2 / 0 |
| 178 | multi-agent-dashboard | background-agents | 38 | 18 | not played | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 1 / 1 |
| 179 | comment-thread | - | 9 | 6 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 1 / 0 |
| 180 | confirmation-card | confirmation-card | 19 | 15 | not played | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 1 / 0 |
| 181 | integration-settings-card | - | 8 | 5 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 1 / 0 |
| 182 | reaction-bar | - | 12 | 4 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 1 / 0 |
| 183 | recommendation-card | - | 9 | 6 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 1 / 0 |
| 184 | verification-code-field | - | 2 | 6 | no reference | ok ok ok ok warn ok ok ok ok ok ok | 0 | 0 / 1 / 0 |
| 185 | agent-loop | - | 23 | 15 | no reference | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 186 | agent-network-graph | - | 16 | 18 | no reference | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 187 | base-badge | - | 3 | 3 | no reference | ok ok warn - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 188 | base-empty | - | 26 | 19 | no reference | ok ok ok ok ok ok ok ok warn ok - | 0 | 0 / 0 / 0 |
| 189 | base-input-group | - | 34 | 17 | no reference | ok ok ok ok ok warn ok ok ok ok - | 0 | 0 / 0 / 0 |
| 190 | base-label | - | 11 | 8 | no reference | ok ok ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 191 | base-messagescroller | - | 31 | 18 | no reference | ok ok ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 192 | base-popover | popover-panel | 34 | 5 | not played | ok ok ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 193 | base-shimmer | - | 3 | 5 | no reference | ok ok ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 194 | base-skeleton | - | 0 | 2 | no reference | ok ok ok - info info warn ok ok ok - | 0 | 0 / 0 / 0 |
| 195 | base-spinner | - | 3 | 3 | no reference | ok ok ok - info ok ok ok ok warn - | 0 | 0 / 0 / 0 |
| 196 | base-statusbar | - | 15 | 13 | no reference | ok ok ok ok ok ok warn ok ok ok - | 0 | 0 / 0 / 0 |
| 197 | base-tooltip | tooltip-hint | 34 | 7 | not played | ok ok warn ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 198 | billing-phase-editor | - | 31 | 21 | no reference | ok ok ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 199 | critical-path | - | 2 | 4 | no reference | ok ok warn - info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 200 | crossfade | - | 4 | 7 | no reference | ok ok ok ok ok ok ok ok warn ok ok | 0 | 0 / 0 / 0 |
| 201 | elimination-bracket | - | 15 | 4 | no reference | ok ok ok ok ok ok ok info ok warn ok | 0 | 0 / 0 / 0 |
| 202 | evaluation-track | eval-race | 7 | 6 | not played | ok ok ok - info ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 203 | fallback-route-view | - | 3 | 2 | no reference | ok ok ok ok ok ok ok info ok warn ok | 0 | 0 / 0 / 0 |
| 204 | fault-tree | - | 34 | 15 | no reference | ok ok ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 205 | form-select | - | 9 | 5 | no reference | ok ok ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 206 | handoff-relay | - | 13 | 13 | no reference | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 207 | identity-avatar | agent-avatar | 0 | 2 | not played | ok ok ok - info info warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 208 | job-queue-view | - | 30 | 15 | no reference | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 209 | metric-trend-card | - | 2 | 6 | no reference | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 210 | onboarding-checklist | - | 16 | 4 | no reference | ok ok ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 211 | phase-loader | - | 6 | 3 | no reference | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 212 | planned-vs-actual-timeline | - | 18 | 3 | no reference | ok ok ok ok info info ok info ok warn ok | 0 | 0 / 0 / 0 |
| 213 | progress-ring | - | 0 | 2 | no reference | ok ok ok - info info warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 214 | reasoning-summary | - | 28 | 15 | no reference | ok ok warn ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 215 | run-control-composer | - | 12 | 11 | no reference | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 216 | run-window | - | 15 | 7 | no reference | ok ok ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 217 | score-rating | - | 24 | 15 | no reference | ok ok ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 218 | sent-message | user-message | 19 | 17 | not played | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 219 | stage-stopwatch | lap-timer | 15 | 7 | not played | ok ok ok ok ok ok ok ok ok warn ok | 0 | 0 / 0 / 0 |
| 220 | tilt-card | - | 0 | 2 | no reference | ok ok warn - info info ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 221 | tips-grid | - | 21 | 4 | no reference | ok ok ok ok ok ok warn ok ok ok ok | 0 | 0 / 0 / 0 |
| 222 | activity-recap | - | 8 | 9 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 223 | agent-time-split | - | 34 | 5 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 224 | agent-timing | - | 7 | 3 | no reference | ok ok ok - info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 225 | amount-stepper | - | 24 | 23 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 226 | approval-card | - | 16 | 11 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 227 | attempt-comparison-list | - | 3 | 3 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 228 | base-alert | - | 3 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 229 | base-appbar | - | 34 | 18 | no reference | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 230 | base-aspect-ratio | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok - | 0 | 0 / 0 / 0 |
| 231 | base-avatar | - | 3 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 232 | base-combobox | - | 29 | 15 | no reference | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 233 | base-datefield | - | 7 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 234 | base-descriptionlist | - | 6 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 235 | base-dialog | modal-sheet | 34 | 18 | not played | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 236 | base-dropdownbutton | - | 20 | 9 | no reference | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 237 | base-formatted-values | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok - | 0 | 0 / 0 / 0 |
| 238 | base-image | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok - | 0 | 0 / 0 / 0 |
| 239 | base-inline-edit | - | 8 | 10 | no reference | ok ok ok ok ok info ok ok ok ok - | 0 | 0 / 0 / 0 |
| 240 | base-introduction | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok - | 0 | 0 / 0 / 0 |
| 241 | base-list | - | 13 | 18 | no reference | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 242 | base-markdown | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok - | 0 | 0 / 0 / 0 |
| 243 | base-menu | action-menu | 12 | 2 | not played | ok ok ok ok info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 244 | base-message | - | 18 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 245 | base-meter | - | 5 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 246 | base-nativemenu | - | 3 | 5 | no reference | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 247 | base-notification | - | 34 | 15 | no reference | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 248 | base-otpinput | - | 6 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 249 | base-product-tour | - | 12 | 5 | no reference | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 250 | base-rating | - | 3 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 251 | base-scrollbar | - | 3 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 252 | base-tag | - | 3 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 253 | base-timefield | - | 7 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 254 | base-timeline | - | 21 | 3 | no reference | ok ok ok - info ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 255 | base-timepicker | - | 13 | 11 | no reference | ok ok ok ok ok ok ok ok ok ok - | 0 | 0 / 0 / 0 |
| 256 | base-typography | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok - | 0 | 0 / 0 / 0 |
| 257 | catch-up-summary | - | 10 | 4 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 258 | change-ledger | - | 20 | 3 | no reference | ok ok ok - info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 259 | comments-panel | - | 28 | 18 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 260 | described-dropdown | - | 5 | 3 | no reference | ok ok ok - info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 261 | entity-preview-card | - | 9 | 3 | no reference | ok ok ok - info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 262 | explained-tooltip | - | 6 | 3 | no reference | ok ok ok - info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 263 | fading-scroll-area | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 264 | filter-menu | filter-menu | 15 | 4 | not played | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 265 | gradient-text | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 266 | grid-background | - | 0 | 2 | no reference | ok ok ok - info info ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 267 | inline-diff-review | - | 13 | 9 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 268 | labelled-icon-button | - | 18 | 15 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 269 | latency-range | - | 5 | 5 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 270 | live-cursors-overlay | - | 8 | 6 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 271 | metric-change-list | - | 13 | 3 | no reference | ok ok ok ok ok info ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 272 | model-picker | model-picker | 9 | 7 | not played | ok ok ok ok info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 273 | notice-stack | - | 6 | 4 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 274 | page-navigator | - | 27 | 9 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 275 | path-breadcrumb | - | 17 | 11 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 276 | plan-editor | - | 18 | 8 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 277 | profile-menu | - | 16 | 4 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 278 | project-summary-card | - | 23 | 4 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 279 | prompt-template-library | - | 18 | 13 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 280 | quick-edit-popover | - | 6 | 5 | no reference | ok ok ok - info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 281 | repo-map | - | 14 | 11 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 282 | row-actions-menu | - | 9 | 3 | no reference | ok ok ok - info ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 283 | run-steering-panel | - | 21 | 9 | no reference | ok ok ok ok ok info ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 284 | status-badge | status-pill | 0 | 8 | not played | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 285 | step-form-wizard | - | 5 | 8 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 286 | step-trail | - | 3 | 5 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 287 | tag-input | - | 11 | 10 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 288 | task-cell-grid | - | 4 | 7 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 289 | task-inbox-board | - | 6 | 7 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 290 | text-reveal | - | 3 | 5 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 291 | tool-activity | - | 5 | 5 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 292 | tool-reach-map | - | 22 | 15 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |
| 293 | typed-confirm-dialog | - | 7 | 6 | no reference | ok ok ok ok ok ok ok ok ok ok ok | 0 | 0 / 0 / 0 |

## Controls missing a cursor, hover or pressed state

From C5: every interactive element needs a pointer cursor and a visible hover and pressed
state. Up to six controls are named per gap.

| Component | Arrow cursor | No hover state | No pressed state |
| --- | --- | --- | --- |
| file-change-review | old_flyer.txt, deleted, 0 added, 2 removed | prices.toml, modified, 3 added, 2 removed, Keep, Revert, schedule.md, renamed, 1 added, 1 removed, old_flyer.txt, deleted, 0 added, 2 removed | prices.toml, modified, 3 added, 2 removed, Keep, Revert, schedule.md, renamed, 1 added, 1 removed, old_flyer.txt, deleted, 0 added, 2 removed |
| segmented-switcher | - | Unpaid, 12, Month, List | Unpaid, 12, Month, List |
| diverging-bars | - | Wheat, shown, Rye, shown, Rolls, shown, Unsold, shown, Other month, Deck oven, shown and 1 more | Wheat, shown, Rye, shown, Rolls, shown, Unsold, shown, Deck oven, shown, Rack oven, shown |
| writing-assistant-card | - | Quick, Shorter | Quick, Shorter |
| agent-message-stream | - | Show Everyone | Show Everyone |
| prompt-composer | - | Plan mode, on. Writes a plan for you to approve | Plan mode, on. Writes a plan for you to approve |
| client-context | - | Context | Context |
| agent-router | Billing, 1 in queue, Sales, 1 in queue | - | - |
| decision-table | Rule 1, did not match, Rule 2, did not match, Rule 3, did not match, Rule 4, matched, Rule 5, Rule 6 | Rule 2, matched, Rule 1, did not match, Rule 2, did not match, Rule 3, did not match, Rule 4, matched, Rule 5 and 1 more | Rule 2, matched, Rule 1, did not match, Rule 2, did not match, Rule 3, did not match, Rule 4, matched, Rule 5 and 1 more |
| invoice-credit | - | Invoice, Credit note, Team plan, Added seats, Second-year discount, Sync jobs (per 100) and 1 more | Invoice, Credit note, Team plan, Added seats, Second-year discount, Sync jobs (per 100) and 1 more |
| commit-trail | Speed up search over tags, by Ama Boateng, speed, 5h ago, Document the import format, by Ama Boateng, docs, 1d ago | Speed up search over tags, by Ama Boateng, speed, 5h ago, Document the import format, by Ama Boateng, docs, 1d ago | Speed up search over tags, by Ama Boateng, speed, 5h ago, Document the import format, by Ama Boateng, docs, 1d ago |
| event-log-brush | Info at 1:06.0, fetch, fetch-11: Fetched catalogue page 11. , Debug at 1:07.7, parse, parse-11: Page 11: 52 seed varieties, Info at 1:12.3, fetch, fetch-12: Fetched catalogue page 12. , Debug at 1:14.0, parse, parse-12: Page 12: 48 seed varieties, Info at 1:15.3, store, store-12: Saved pages 10 to 12. Succe, Info at 1:17.7, fetch, fetch-13: Fetched catalogue page 13.  and 1 more | Error 0, Warning 1, Info 15, Debug 13, fetch, parse and 9 more | Info at 1:06.0, fetch, fetch-11: Fetched catalogue page 11. , Debug at 1:07.7, parse, parse-11: Page 11: 52 seed varieties, Info at 1:12.3, fetch, fetch-12: Fetched catalogue page 12. , Debug at 1:14.0, parse, parse-12: Page 12: 48 seed varieties, Info at 1:15.3, store, store-12: Saved pages 10 to 12. Succe, Info at 1:17.7, fetch, fetch-13: Fetched catalogue page 13.  and 1 more |
| result-carousel | Old mill house, Select | Next results, Select, Old mill house | Old mill house, Select |
| artifact-panel | - | Preview, Source, v2 · Platform and hotel · Tuesday | Preview, Source, v2 · Platform and hotel · Tuesday |
| run-status-bar | Stop agent, Steer, Stop, Dismiss, Retry, Try again | - | - |
| assignment-board | Update the fixed asset register, 3 pt | Review the March accrual for rent, 2 pt, Chase the missing Harbour Supply receipt, 1 pt, Match 214 card payouts, 5 pt, Flag duplicate fuel charges, 2 pt, Low, Schedule Friday's supplier run, 3 pt, Urgent, Approve the write-off for invoice 2240, 2 pt, Urgent, waitin and 2 more | Review the March accrual for rent, 2 pt, Chase the missing Harbour Supply receipt, 1 pt, Match 214 card payouts, 5 pt, Flag duplicate fuel charges, 2 pt, Low, Schedule Friday's supplier run, 3 pt, Urgent, Approve the write-off for invoice 2240, 2 pt, Urgent, waitin and 2 more |
| rate-limit-scheduler | Pause Bank feed, Move Pull today's card payouts down, Drop Post 12 matched lines, Move Pull the savings account up, Move Send three payment reminders down, Drop Pull last month's statement and 1 more | Drop Post 12 matched lines | Drop Post 12 matched lines |
| base-tabs | - | Account | Account |
| base-layout-direction | - | الحساب, Notifications | الحساب |
| base-diff | - | Unified | Unified |
| base-editor | - | Code | Code |
| media-list-row | - | March bank statement for the operating account.csv, 18 KB · , Receipts Q1.zip, 2.4 MB · 214 receipts, Bank feed, Read only · synced 4 minutes ago, Mail, Drafts only | - |
| due-date-picker | Thu 14 May 2026 | Thu 14 May 2026 | Thu 14 May 2026 |
| memory-manager-panel | Edit: Lena prefers invoices summarised in one line., Pause: Lena prefers invoices summarised in one line. | All 7, Edit: Lena prefers invoices summarised in one line., Pause: Lena prefers invoices summarised in one line. | All 7, Edit: Lena prefers invoices summarised in one line., Pause: Lena prefers invoices summarised in one line. |
| agent-fleet | - | Matcher, Done, Accruals, Needs you, Reporter, Queued | Matcher, Done, Accruals, Needs you, Reporter, Queued |
| base-dock | DockStorySearch | DockStoryExplorer, DockStorySearch | DockStoryExplorer, DockStorySearch |
| hourly-delivery-heatmap | - | 24h | 24h |
| checkpoint-timeline | Read the reporting brief, turn 1, at 0:09, Pulled the trial balance, turn 2, 2 files, at 0:31, Mapped accounts to report lines, turn 3, 1 file, at 0:58, Drafted the profit and loss, turn 4, 3 files, at 1:35, Balance check failed by 412.00, failed, turn 5, at 2:01, cur | - | - |
| chart-card | - | Change season, Bar chart, Bread, shown, total 3k, Pastry, shown, total 1.6k, Coffee, shown, total 860, Donut chart and 3 more | Bar chart, Donut chart |
| voice-session | Mute, End | End, Mute | End, Mute |
| data-tree-viewer | Order lookup: {7}, open, order_id: "CER-20418", status: "packed", paid: true, gift_note: null, customer: {3}, closed and 2 more | - | - |
| code-block | - | Wrap long lines, on | Wrap long lines, on |
| sender-triage-scatter | - | Archive all | - |
| cost-breakdown-waterfall | - | Measure in cost, Measure in tokens, Plan the close, 18.5¢, Reconciler, 9.0¢, Card matcher, $1.12, Bank matcher, 63.0¢ and 4 more | Measure in cost, Measure in tokens, Plan the close, 18.5¢, Reconciler, 9.0¢, Card matcher, $1.12, Bank matcher, 63.0¢ and 4 more |
| agent-finder | - | Icons, List, Planner, Running, 2 subagents, 2 documents, Matcher, Running, 1 document, Ledger, Waiting, 1 subagent, 1 document, Reviewer, Waiting and 2 more | Icons, List, Planner, Running, 2 subagents, 2 documents, Ledger, Waiting, 1 subagent, 1 document, Reviewer, Waiting, Controller, Done and 1 more |
| message-action-bar | - | Version 1: First answer, Version 2: Shorter, Version 3: With a cause, Version 4: With a fix, showing, Version 1, Version 6 | Version 1: First answer, Version 2: Shorter, Version 3: With a cause, Version 4: With a fix, showing, Version 1, Version 6 |
| toggle-button-set | - | Date, on, Payee, on, Largest first, on, List, on | Date, on, Payee, on, Largest first, on, List, on |
| base-gridlayout | - | Vertical, Prevent collision, One column, Editable | Vertical |
| context-treemap | Free, 25.3k tokens | March ledger export, 38.4k tokens, Free, 25.3k tokens | March ledger export, 38.4k tokens, Free, 25.3k tokens |
| approval-stack | - | All risks, 7 waiting, shown | All risks, 7 waiting, shown |
| usage-meter | - | Tokens | Tokens |
| task-board | Star board, HB-121 Rewrite the gift card terms in plain words, In review, HB-105 Cap discount codes at one per basket, In review, High, HB-088 Remember the last pickup store in the app, In review,, Add a task to In review | HB-121 Rewrite the gift card terms in plain words, In review, HB-105 Cap discount codes at one per basket, In review, High, HB-088 Remember the last pickup store in the app, In review,, Add a task to In review | HB-121 Rewrite the gift card terms in plain words, In review, HB-105 Cap discount codes at one per basket, In review, High, HB-088 Remember the last pickup store in the app, In review,, Add a task to In review |
| model-router | - | Balanced, Fallback, Cost | Balanced, Cost |
| base-button | - | Secondary, Link | Link |
| deep-research-progress | Ten hacks to fund anything, blogspot.test, skipped, Dig deeper into What changes for riders and shops, Dig deeper into What to ask the council for, Sales on streets with lanes, localbiz.test, read, Lane maintenance report, publicworks.test, read | Ten hacks to fund anything, blogspot.test, skipped, Dig deeper into What to ask the council for, Sales on streets with lanes, localbiz.test, read, Lane maintenance report, publicworks.test, read | Dig deeper into What to ask the council for, Ten hacks to fund anything, blogspot.test, skipped, Lane maintenance report, publicworks.test, read |
| agent-hierarchy-cards | - | Close coordinator, Runs the March close, Waiting for two hel, Reconciler, Matches bank and card lines, Matching 214 card p, Bank matcher, Operating account, Done, Card matcher, Company cards, The March ledger is locked, Payables assistant, Supplier bills, Waiting on Maya's approv, Report writer, Drafts the close summary, Idle | Close coordinator, Runs the March close, Waiting for two hel, Reconciler, Matches bank and card lines, Matching 214 card p, Bank matcher, Operating account, Done, Card matcher, Company cards, The March ledger is locked, Payables assistant, Supplier bills, Waiting on Maya's approv, Report writer, Drafts the close summary, Idle |
| base-questionnaire | - | Delegation, Question prompts, Both together, Personal, Team, First choice and 2 more | - |
| base-attachment | Remove, Retry | Retry, Remove | Retry, Remove |
| base-textarea | /commit-pr, Alice, Image 1, isonomic-ui | /commit-pr, Alice, Image 1, isonomic-ui | - |
| handoff-swimlanes | - | Fix billing, start, You, Queued, Approve deploy, approval, You, Waiting, Shipped, end, You, Queued | Fix billing, start, You, Queued, Shipped, end, You, Queued |
| pricing-plans | - | Yearly, Monthly | Yearly, Monthly |
| conversation-list | - | New chat | - |
| period-picker | - | 1 March 2026, 2 March 2026, 3 March 2026, 4 March 2026, 5 March 2026, 6 March 2026 and 11 more | 1 March 2026, 2 March 2026, 3 March 2026, 4 March 2026, 5 March 2026, 6 March 2026 and 11 more |
| base-datatable | TTM, 0, HK, New World Development Co. Ltd., 0017.HK, +52.77, +7.2, 1, US, Canaan Inc. ADR, CAN.US, +6.10, +1.47%, 36.89M, 15.31, 2, US, HUYA Inc. ADR, HUYA.US, -0.70, -0.91%, 31.32M, 2.41B,, 3, US, Snap Inc., SNAP.US, +4.29, +1.57%, 15.99M, 4.37B, 24., 4, US, American Water Works Co. Inc., AWK.US, -5.80, -2.00%, and 3 more | ID, Market, Name, Symbol, Chg, Chg% and 5 more | ID, Market, Name, Symbol, Chg, Chg% and 5 more |
| permission-prompt | - | This once, This chat, 2 minutes, For good, 1 hour | This once, This chat, 2 minutes, For good, 1 hour |
| background-tasks-pill | Reconcile March, Matching card payouts, Pause Reconcile March, File receipts from the inbox, 18 of 43 filed, Pause File receipts from the inbox, Friday's supplier run, Waiting for your approval, Export the year-end packet, Paused by you and 1 more | Reconcile March, Matching card payouts, Pause Reconcile March, File receipts from the inbox, 18 of 43 filed, Pause File receipts from the inbox, Friday's supplier run, Waiting for your approval, Export the year-end packet, Paused by you and 1 more | Reconcile March, Matching card payouts, Pause Reconcile March, File receipts from the inbox, 18 of 43 filed, Pause File receipts from the inbox, Friday's supplier run, Waiting for your approval, Export the year-end packet, Paused by you and 1 more |
| base-checkbox | - | Remember this device, All weekly reports, Revenue by region, Hiring pipeline, Automatic updates, Accept the terms | Remember this device, All weekly reports, Revenue by region, Hiring pipeline, Automatic updates |
| trace-timeline | - | Timeline, Plan the close, 1.8 s, Time, Zoom out to Whole run, Zoom out to Reconciler | Timeline, Plan the close, 1.8 s, Time, Zoom out to Whole run, Zoom out to Reconciler |
| base-sidebar | - | Playground, Playground, current page, Pinned, March close checklist | Playground, Playground, current page, Pinned, March close checklist |
| guardrail-funnel | - | 24h, PII redacted, checks cards, emails, phones, 17,610 through, , 7d, Input check, 2,302 through, 8 blocked, 0.3% of all | 24h, PII redacted, checks cards, emails, phones, 17,610 through, , 7d |
| sortable-table | - | Amount, sorted down, Select Bayview Rentals, Select Harbour Supply | Amount, sorted down, Select Bayview Rentals, Select Harbour Supply |
| toast-queue | View, Undo | View, Undo | View, Undo |
| base-carousel | Next slide | Go to slide 1, Next slide | Go to slide 1, Next slide |
| base-switch | - | Product updates, Security alerts, Automatically transcribe downloaded episodes, Success, Destructive | - |
| token-flow | - | Tokens | Tokens |
| base-groupbox | - | Make profile private, Include private contributions | - |
| run-monitor-card | Stop, Pause, Fold run to a bar | - | - |
| thinking-indicator | - | Thought for 14 seconds, Thought for 9 seconds, Thought for 6 seconds | - |
| base-calendar | - | 2026-12-05 | 2026-12-05 |
| base-select | - | combo box | combo box |
| evaluation-case-grid | - | All | All |
| setting-toggle-row | - | Email receipts, Weekly digest | - |
| base-toolbar | - | B | - |
| integration-picker | - | Connect Bankfeed | - |
| tick-gauge | - | Next week | - |
| question-card | Next question, 1. Approve, 2. Decline, Ask both again, Previous question, Not now and 4 more | Next question, 1. Approve, 2. Decline, Ask both again, Previous question, Not now and 4 more | Next question, 1. Approve, 2. Decline, Ask both again, Previous question, Not now and 4 more |
| command-palette | Post matched lines, unavailable: March is locked, Unlock a period, New journal entry, Open profit and loss, Draft the close note | Reconcile an account, Post matched lines, unavailable: March is locked, Unlock a period, New journal entry, Open profit and loss, Draft the close note | Reconcile an account, Post matched lines, unavailable: March is locked, Unlock a period, New journal entry, Open profit and loss, Draft the close note |
| base-image-grid | - | Photo 1, Photo 2, Photo 3, Photo 4, Photo 5, Photo 6 | Photo 1, Photo 2, Photo 3, Photo 4, Photo 5, Photo 6 |
| fit-field | - | Jade Mensah, Operations, score 92, Ana Ruiz, Design, score 85, Eli Novak, Engineering, score 85, Fay Lindqvist, Engineering, score 83, Ivo Petrov, Operations, score 77 | Jade Mensah, Operations, score 92, Ana Ruiz, Design, score 85, Eli Novak, Engineering, score 85, Fay Lindqvist, Engineering, score 83, Ivo Petrov, Operations, score 77 |
| renewal-clock | - | Office lease: renews 15 Dec 2026, in 17 days; notice deadlin, Studio insurance: renews 20 Jan 2027, in 53 days; give notic, Phone plan: renews 1 Apr 2027, in 124 days; give notice by 1, Cleaning service: renews 1 Jul 2027, in 215 days; give notic, Archive storage: renews 10 Oct 2027, in 316 days; give notic | Office lease: renews 15 Dec 2026, in 17 days; notice deadlin, Studio insurance: renews 20 Jan 2027, in 53 days; give notic, Phone plan: renews 1 Apr 2027, in 124 days; give notice by 1, Cleaning service: renews 1 Jul 2027, in 215 days; give notic, Archive storage: renews 10 Oct 2027, in 316 days; give notic |
| stat-grid | - | Plants sold: 1,204, +8.4%, better vs last week, 80% of Goal , Wait at the till: 3.4 min, -12.0%, better vs last week, Returns: 38, +15.2%, worse mostly ferns, Seedlings in stock: 12.6k, flat no change, Other week | Plants sold: 1,204, +8.4%, better vs last week, 80% of Goal , Wait at the till: 3.4 min, -12.0%, better vs last week, Returns: 38, +15.2%, worse mostly ferns, Seedlings in stock: 12.6k, flat no change |
| base-settings | - | General, Dark Mode, resettable, Disable Settings, Foo | General |
| action-button | Sync 12 ledgers: Syncing…, Export: Exporting… | - | - |
| base-collapsible | - | Toggle details, Push notifications | Push notifications |
| base-form | - | Subscribe our newsletter, Use this color for future events | Use this color for future events |
| prompt-suggestions | - | Which glaze needs the hottest kiln?, Make it a table, What would a cheaper clay change? | - |
| chat-thread | - | Scroll to the start, A turn arrives | - |
| draft-review-card | - | Warm | Warm |
| terminal-output | - | Copy | - |
| time-slot-picker | - | Tuesday 18 November, 12 free slots, showing | Tuesday 18 November, 12 free slots, showing |
| base-icon | Searching | - | - |
| base-rolling-number | - | Next day | - |
| card | - | Review first | - |
| form-card | - | toggle button | - |
| base-command | Calendar, Search Emoji, Profile, Billing, Settings, New File and 9 more | Calendar, New File, Home, Copy, small-row | Calendar, New File, Home, Copy, small-row |
| sourced-answer | Open source, Copy quote, Follow up, All sources, shown, Source 1: March ledger, books.example · Apr 2, 2026, cited i, Source 2: Carrier contract, contracts.example · Feb 20, 2026 and 1 more | Source 2: Carrier contract, Open source, Copy quote, Follow up, All sources, shown, Source 1: March ledger, books.example · Apr 2, 2026, cited i and 2 more | Source 2: Carrier contract, Open source, Copy quote, Follow up, All sources, shown, Source 1: March ledger, books.example · Apr 2, 2026, cited i and 2 more |
| base-accordion | - | Is it accessible?, Can it hold any content?, Is it animated?, Monthly plan, Yearly plan, Pay as you go and 3 more | Is it accessible?, Can it hold any content?, Is it animated?, Monthly plan, Yearly plan, Pay as you go and 3 more |
| agent-run-tree | - | Thought, Work out what's unmatched for March, ok, 1.8 s, Helper, Card matcher, failed, 38.2 s, Tool call, ledger.list_unmatched(account="cards"), ok, 920 m, Tool call, match.by_amount_and_date(window=3d), ok, 6.3 s, Tool call, ledger.post_matches(count=201), failed, 410 ms, Helper, Bank matcher, ok, 22.9 s and 2 more | Thought, Work out what's unmatched for March, ok, 1.8 s, Helper, Card matcher, failed, 38.2 s, Tool call, ledger.list_unmatched(account="cards"), ok, 920 m, Tool call, match.by_amount_and_date(window=3d), ok, 6.3 s, Tool call, ledger.post_matches(count=201), failed, 410 ms, Helper, Bank matcher, ok, 22.9 s and 2 more |
| folder-tree | - | Clients, folder, open, Harbor Dental, folder, open, Engagement letter.pdf, 2026, folder, closed, Brightline Cafe, folder, closed, Templates, folder, closed and 1 more | Clients, folder, open, Harbor Dental, folder, open, Engagement letter.pdf, 2026, folder, closed, Brightline Cafe, folder, closed, Templates, folder, closed and 1 more |
| contrast-color-picker | - | Ink, contrast 15.5 to 1, readable, Slate, contrast 5.0 to 1, readable, Forest, contrast 5.5 to 1, readable, Rust, contrast 5.7 to 1, readable, Indigo, contrast 8.8 to 1, readable, Use again: Rust, contrast 5.7 to 1, readable and 1 more | Ink, contrast 15.5 to 1, readable, Indigo, contrast 8.8 to 1, readable, Use again: Ink, contrast 15.5 to 1, readable |
| edit-timeline | - | Reconciler at 0:12: Add the card-matching rule, +18 -0, Maya at 1:06: Widen the date window to 3 days, +2 -2, Coordinator at 3:10: Note the locked-period exception, +5 -0, Reconciler at 0:40: Mark 61 bank lines matched, +61 -61, Card matcher at 1:35: Mark 201 card lines matched, +201 -201, Card matcher at 2:30: Undo 3 matches on refunds, +3 -3 and 2 more | Coordinator at 3:10: Note the locked-period exception, +5 -0, Coordinator at 2:00: Draft the close note, +24 -0 |
| review-queue-workspace | - | Void invoice 2240, High risk, Pay Harbour Supply 1,240.50, High risk, Merge two contacts named Dana Whitlock, Medium risk, Move 3 fuel receipts to Vehicle costs, Low risk, Rename the tag 'misc' to 'Sundries', Low risk | Void invoice 2240, High risk, Pay Harbour Supply 1,240.50, High risk, Merge two contacts named Dana Whitlock, Medium risk, Move 3 fuel receipts to Vehicle costs, Low risk, Rename the tag 'misc' to 'Sundries', Low risk |
| tool-server-list | - | Stockroom, stdio, Connected, 3/4 tools, All tools on Stockroom, Till, http, Needs sign-in, 1/2 tools, Oven monitors, http, Error, 2/2 tools, Reconnect, Staff rota, stdio, Connecting, 1/1 tools | Stockroom, stdio, Connected, 3/4 tools, Till, http, Needs sign-in, 1/2 tools, Oven monitors, http, Error, 2/2 tools, Staff rota, stdio, Connecting, 1/1 tools |
| variant-comparison-card | - | Reminder email wording, Paid in 7 days, Replies, Days to pay, A, Plain reminder, 31.4%, control, B, Leads with the due date, 36.9%, +17.5% and 1 more | Replies, Days to pay |
| base-datepicker | - | 2026-12-05, 2026-12-06, 2026-12-07, 2026-12-08 | 2026-12-05, 2026-12-06, 2026-12-07, 2026-12-08 |
| select-all-checklist | - | Harbour Supply, invoice 2291, Northline Fuel, March, Bayview Rent, April | Harbour Supply, invoice 2291, Northline Fuel, March, Bayview Rent, April |
| tool-call-card | - | Used 3 tools, 1 failed, 4.1s, ledger.search, Searched March for unmatched payments, done i, fx.rate, Looked up the rate for 31 March, done in 380ms, journal.post, Could not post the journal entry, failed, invoices.list, Listed open invoices for Harbour Supply, done, notes.read, Read the close checklist, done in 95ms | - |
| total-breakdown-card | - | Week, Month, Quarter | Week, Month, Quarter |
| autonomy-level-control | - | Ask when risky, Stop every time before: Pay suppliers | Ask when risky, Stop every time before: Pay suppliers |
| grouped-setup-checklist | - | Company details, 0 of 3 done, Enter the legal name, Bank feeds, 0 of 2 done, Confirm the owner, 1 of 1 done | - |
| reasoning-steps-panel | - | Took 5s, Show 2 more sources | Show 2 more sources |
| base-breadcrumb | - | Current, current page | Current, current page |
| base-loading-overlay | - | Saving, Refreshing | - |
| base-toggle | - | Preview, Week | - |
| file-dropzone | - | Choose files. PDF, PNG, CSV and more · up to 25 MB each, Choose files. Images, PDF · up to 10 MB each · at most 3 fil | - |
| multi-agent-dashboard | - | All, 6 | All, 6 |
| comment-thread | - | Rates corrected | - |
| confirmation-card | - | Edit | - |
| integration-settings-card | - | Shopfront orders | - |
| reaction-bar | - | Save, 9 saves | - |
| recommendation-card | - | Backup schedule | - |
| verification-code-field | - | Verification code, 0 of 6 digits | - |
