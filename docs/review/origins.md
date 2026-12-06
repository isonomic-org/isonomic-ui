# Origins of the extra components

Which original each component was checked against, by code name. This is the
evidence for the origin column of
[duplicates-for-approval.md](duplicates-for-approval.md), which explains the
code names and how the two tables were told apart.

- **Reference B** column: the original's page on the Reference B site, from
  the table of originals of the component specs. "copy" means ours copies it;
  "closest" means ours is our own design and that page is only the nearest
  thing Reference B has.
- **Reference C** column: the original's registry name, from
  [`qa/parity/references.yaml`](../../qa/parity/references.yaml), which stays
  the source for that column.
- A dash means the table has no entry. A component with two dashes is ours.

## Extra components (`crates/extra/src`)

| Component | Reference B | Reference C |
|---|---|---|
| `action_button` | `components/button`, closest | `action-button` |
| `activity_recap` | `components/agent-recap`, copy | – |
| `agent_finder` | `components/agent-finder`, copy | – |
| `agent_fleet` | `components/agent-fleet`, copy | – |
| `agent_hierarchy_cards` | `components/agent-crew`, copy | – |
| `agent_issue_stack` | `components/agent-issue-stack`, copy | – |
| `agent_loop` | `components/agent-loop`, copy | – |
| `agent_message_stream` | `components/collaboration-stream`, copy | – |
| `agent_metro_map` | `components/agent-metro-map`, copy | – |
| `agent_network_graph` | `components/agent-graph`, copy | – |
| `agent_org_chart` | `components/agent-org-chart`, copy | – |
| `agent_router` | `components/agent-router`, copy | – |
| `agent_run_tree` | `components/agent-tree`, closest | – |
| `agent_state_machine` | `components/agent-state-machine`, copy | – |
| `agent_time_split` | `components/agent-time-split`, copy | – |
| `agent_timeline_lanes` | `components/agent-lanes`, copy | – |
| `agent_timing` | `components/agent-timing`, copy | – |
| `agent_workbench` | `components/agent-workbench`, copy | – |
| `amount_stepper` | `components/number-input`, closest | – |
| `app_directory` | `blocks/app-directory`, copy | – |
| `approval_card` | `components/approval-card`, copy | – |
| `approval_stack` | `components/approval-gates`, copy | `tool-approval-queue` |
| `artifact_panel` | – | `artifact-panel` |
| `assignment_board` | `components/delegate-board`, copy | – |
| `attempt_comparison_list` | `components/parallel-attempts`, copy | – |
| `autonomy_level_control` | `components/autonomy-dial`, copy | – |
| `autosave_notes` | `components/text-area`, closest | – |
| `background_tasks_pill` | `components/running-now`, copy | – |
| `billing_phase_editor` | `components/billing-schedule`, copy | – |
| `card` | `components/card`, copy | `surface` |
| `catch_up_summary` | `components/away-summary`, copy | – |
| `change_ledger` | `components/agent-ledger`, copy | – |
| `chart_card` | `components/trend-chart`, closest | `chart-card` |
| `chat_thread` | – | `chat-thread` |
| `checked_text_field` | `components/text-field`, closest | – |
| `checkpoint_timeline` | `components/agent-checkpoints`, copy | `checkpoint-timeline` |
| `client_context` | `blocks/client-context`, copy | – |
| `code_block` | `components/code-block`, copy | `code-block` |
| `command_palette` | `components/command-menu`, copy | – |
| `comment_thread` | `components/comment-thread`, copy | – |
| `comments_panel` | `components/comments-panel`, copy | – |
| `commit_trail` | `components/commit-trail`, copy | – |
| `confirmation_card` | – | `confirmation-card` |
| `context_treemap` | `components/context-map`, copy | – |
| `context_usage_grid` | `components/context-window`, copy | `context-window-meter` |
| `contrast_color_picker` | `components/color-picker`, closest | – |
| `conversation_list` | – | `conversation-list` |
| `cost_breakdown_waterfall` | `components/cost-waterfall`, copy | – |
| `critical_path` | `components/critical-path`, copy | – |
| `crossfade` | `motion/blur-crossfade`, copy | – |
| `data_tree_viewer` | – | `json-viewer` |
| `decision_table` | `components/decision-table`, copy | – |
| `deep_research_progress` | `components/deep-research-progress`, copy | – |
| `described_dropdown` | `components/dropdown-menu`, closest | – |
| `diverging_bars` | – | `diverging-bars` |
| `dot_histogram` | – | `dot-histogram` |
| `draft_review_card` | `components/email-draft`, copy | – |
| `due_date_picker` | `components/date-picker`, closest | `date-field` |
| `edit_timeline` | `components/diff-timeline`, copy | – |
| `elimination_bracket` | `components/judge-bracket`, copy | – |
| `empty_state_panel` | `components/empty-state`, copy | `empty-state` |
| `entity_preview_card` | `components/hover-card`, closest | – |
| `evaluation_case_grid` | – | `eval-results` |
| `evaluation_track` | – | `eval-race` |
| `event_log_brush` | – | `message-log` |
| `explained_tooltip` | `components/tooltip`, closest | – |
| `fading_scroll_area` | `components/scroll-area`, closest | – |
| `fallback_route_view` | `components/fallback-chain`, copy | – |
| `fault_tree` | `components/root-cause-tree`, copy | – |
| `file_change_review` | – | `file-changes` |
| `file_dropzone` | `components/dropzone`, copy | `drop-zone` |
| `filter_menu` | `components/filter-menu`, copy | – |
| `findings_feed` | `components/agent-findings`, copy | – |
| `fit_field` | – | `match-field` |
| `flow_builder` | `components/flow-builder`, copy | – |
| `folder_tree` | `components/tree-view`, copy | – |
| `form_card` | – | `form-card` |
| `form_select` | `components/select`, closest | – |
| `gradient_floor` | `motion/gradient-floor`, copy | – |
| `gradient_text` | `motion/gradient-text`, copy | – |
| `grid_background` | `motion/grid-background`, copy | – |
| `grouped_setup_checklist` | `components/setup-guide`, copy | – |
| `guardrail_funnel` | `components/guardrail-funnel`, copy | – |
| `handoff_relay` | `components/handoff-relay`, copy | – |
| `handoff_swimlanes` | `components/handoff-swimlanes`, copy | – |
| `hexagon_density_map` | – | `hex-density` |
| `hourly_delivery_heatmap` | – | `delivery-heatmap` |
| `identity_avatar` | `components/avatar`, closest | `agent-avatar` |
| `inline_diff_review` | `components/inline-diff`, copy | – |
| `integration_picker` | `components/integration-picker`, copy | – |
| `integration_settings_card` | `components/integration-settings`, copy | – |
| `invoice_credit` | `blocks/invoice-credit`, copy | – |
| `isometric_stacked_bars` | – | `iso-bars` |
| `job_queue_view` | `components/agent-queue`, copy | – |
| `labelled_divider` | `components/separator`, closest | – |
| `labelled_field` | `components/form-field`, copy | `text-field` |
| `labelled_icon_button` | `components/icon-button`, closest | – |
| `latency_range` | `components/latency-range`, copy | – |
| `live_cursors_overlay` | `components/agent-cursors`, copy | – |
| `loading_placeholder` | `components/skeleton`, copy | `loading-skeleton` |
| `media_list_row` | – | – |
| `memory_manager_panel` | `components/memory-panel`, copy | `memory-panel` |
| `merge_conflict_matrix` | `components/conflict-radar`, copy | – |
| `message_action_bar` | `components/message-actions`, copy | `message-branches` |
| `metric_change_list` | `components/change-summary`, copy | – |
| `metric_trend_card` | `components/kpi-chart`, copy | – |
| `mirrored_dot_strips` | – | `mirror-strips` |
| `model_picker` | `components/model-picker`, copy | `model-picker` |
| `model_router` | `components/model-router`, copy | – |
| `multi_agent_dashboard` | – | `background-agents` |
| `negotiation_range_card` | – | `clause-playbook` |
| `notice_stack` | `components/notification-stack`, copy | – |
| `onboarding_checklist` | `components/progress-tracker`, copy | – |
| `option_tree` | `components/decision-tree`, copy | – |
| `page_navigator` | `components/pagination`, copy | – |
| `path_breadcrumb` | `components/breadcrumb`, copy | – |
| `period_picker` | `components/date-range-picker`, closest | – |
| `permission_prompt` | `components/permission-request`, copy | – |
| `petri_net` | `components/petri-net`, copy | – |
| `phase_loader` | `components/thinking-loader`, copy | – |
| `plan_editor` | `components/agent-plan`, copy | – |
| `planned_vs_actual_timeline` | `components/plan-vs-actual`, copy | – |
| `pricing_plans` | `blocks/pricing-plans`, copy | – |
| `profile_menu` | `components/profile-menu`, copy | – |
| `progress_ring` | – | – |
| `project_summary_card` | `components/project-card`, copy | – |
| `prompt_composer` | `components/chat-composer`, copy | `agent-composer` |
| `prompt_suggestions` | – | `prompt-suggestions` |
| `prompt_template_library` | `components/prompt-library`, copy | – |
| `question_card` | `components/decision-card`, copy | `agent-question` |
| `quick_decision_list` | `components/decision-inbox`, copy | – |
| `quick_edit_popover` | `components/popover`, closest | – |
| `radial_dot_cycle` | – | `radial-dots` |
| `rate_limit_scheduler` | `components/rate-limit-planner`, copy | `rate-limits` |
| `reach_rings` | – | `blast-radius` |
| `reaction_bar` | `components/reaction-bar`, copy | – |
| `reasoning_steps_panel` | `components/thinking-state`, copy | – |
| `reasoning_summary` | `components/reasoning-summary`, copy | – |
| `recommendation_card` | `components/smart-recommendation`, copy | – |
| `renewal_clock` | – | `renewal-rings` |
| `repo_map` | `components/repo-map`, copy | – |
| `result_carousel` | – | `result-carousel` |
| `review_queue_workspace` | `components/review-center`, copy | – |
| `row_actions_menu` | `components/context-menu`, closest | – |
| `run_control_composer` | `components/run-controls`, copy | – |
| `run_monitor_card` | `components/agent-monitor`, copy | – |
| `run_schedule_board` | `components/scheduled-runs`, copy | – |
| `run_status_bar` | – | `agent-status` |
| `run_steering_panel` | `components/agent-steering`, copy | – |
| `run_window` | `components/run-window`, copy | – |
| `score_rating` | `components/rating`, copy | – |
| `search_picker` | `components/combobox`, closest | – |
| `segmented_switcher` | `components/segmented-control`, copy | `segmented-control` |
| `select_all_checklist` | `components/checkbox`, closest | – |
| `sender_triage_scatter` | – | `inbox-cleanup` |
| `sent_message` | – | `user-message` |
| `sequence_diagram` | `components/agent-sequence`, copy | – |
| `setting_toggle_row` | `components/switch`, closest | – |
| `shortcut_keys` | `components/kbd`, copy | `key-hint` |
| `sortable_table` | `components/data-table`, closest | `data-table` |
| `sourced_answer` | `components/cited-answer`, copy | `source-list` |
| `split_view` | `components/resizable`, closest | – |
| `stacked_breakdown_chart` | `components/breakdown-chart`, copy | – |
| `stage_stopwatch` | – | `lap-timer` |
| `stat_grid` | `components/stat-card`, copy | `stat-grid` |
| `status_badge` | `components/badge`, copy | `status-pill` |
| `step_form_wizard` | `components/stepper-form`, copy | – |
| `step_trail` | `components/agent-trail`, copy | – |
| `streamed_answer` | `components/ai-answer`, copy | `streaming-message` |
| `tag_input` | `components/tag-input`, copy | – |
| `task_board` | `blocks/task-board`, copy | – |
| `task_cell_grid` | `components/fan-out-grid`, copy | – |
| `task_inbox_board` | `components/agent-inbox`, copy | – |
| `terminal_output` | – | `terminal-output` |
| `text_reveal` | `motion/text-reveal`, copy | – |
| `thinking_indicator` | `components/thinking-loader`, closest | `loader` |
| `tick_gauge` | – | `tick-gauge` |
| `tilt_card` | `motion/tilt-card`, copy | – |
| `time_slot_picker` | `components/time-picker`, closest | `slot-picker` |
| `tips_grid` | `components/tips-panel`, copy | – |
| `toast_queue` | `components/toaster`, copy | `toast-stack` |
| `toggle_button_set` | `components/toggle-group`, copy | – |
| `token_flow` | `components/token-flow`, copy | – |
| `tool_activity` | `components/tool-activity`, copy | – |
| `tool_call_card` | `components/tool-call-card`, copy | `tool-call-block` |
| `tool_fanout_graph` | – | `tool-call-graph` |
| `tool_reach_map` | `components/tool-access-map`, copy | – |
| `tool_server_list` | – | `mcp-servers` |
| `total_breakdown_card` | `components/compact-breakdown`, copy | – |
| `trace_timeline` | `components/trace-waterfall`, copy | `run-trace` |
| `typed_confirm_dialog` | `components/dialog`, closest | – |
| `usage_meter` | `components/usage-meter`, copy | `usage-summary` |
| `variant_comparison_card` | `components/experiment-card`, copy | – |
| `verification_code_field` | `components/otp-input`, copy | – |
| `version_score_timeline` | – | `deploy-timeline` |
| `voice_call_monitor` | `components/voice-session`, closest | – |
| `voice_session` | `components/voice-session`, copy | `voice-session` |
| `wordmark` | – | – |
| `writing_assistant_card` | `components/writing-assistant`, copy | `tone-rewrite` |

199 components: 163 with a Reference B entry, 67 with a Reference C entry,
34 with both, 3 with neither.

## Kit modules (`crates/component/src`)

The kit crates derive from Reference A, not from either site. These entries
only say which original a kit module was compared with; in the Reference B
column every one is "closest".

| Kit module | Reference B | Reference C |
|---|---|---|
| `accordion` | – | `disclosure` |
| `attachment` | – | `attachment-preview` |
| `avatar` | `components/avatar`, closest | – |
| `badge` | `components/badge`, closest | – |
| `breadcrumb` | `components/breadcrumb`, closest | – |
| `button` | `components/button`, closest | – |
| `chart` | – | `radar-chart` |
| `checkbox` | `components/checkbox`, closest | `choice-controls` |
| `color_picker` | `components/color-picker`, closest | – |
| `combobox` | `components/combobox`, closest | – |
| `command` | `components/command-menu`, closest | – |
| `dialog` | `components/dialog`, closest | `modal-sheet` |
| `empty` | `components/empty-state`, closest | – |
| `form` | `components/form-field`, closest | – |
| `hover_card` | `components/hover-card`, closest | – |
| `input` | `components/text-field`, closest | – |
| `kbd` | `components/kbd`, closest | – |
| `menu` | `components/dropdown-menu`, closest | `action-menu` |
| `notification` | `components/toaster`, closest | – |
| `pagination` | `components/pagination`, closest | – |
| `popover` | `components/popover`, closest | `popover-panel` |
| `progress` | – | `progress-bar` |
| `rating` | `components/rating`, closest | – |
| `resizable` | `components/resizable`, closest | – |
| `rolling_number` | `motion/number-ticker`, closest | `rolling-number` |
| `scroll` | `components/scroll-area`, closest | – |
| `select` | `components/select`, closest | `select-field` |
| `separator` | `components/separator`, closest | – |
| `shimmer` | `motion/shimmer-loader`, closest | – |
| `skeleton` | `components/skeleton`, closest | – |
| `slider` | – | `range-slider` |
| `spinner` | `components/spinner`, closest | – |
| `switch` | `components/switch`, closest | – |
| `tabs` | – | `tab-panels` |
| `tag` | `components/badge`, closest | – |
| `time` | `components/date-picker`, closest | – |
| `tooltip` | `components/tooltip`, closest | `tooltip-hint` |
| `tree` | `components/tree-view`, closest | – |
