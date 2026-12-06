// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The duplicate sets of `docs/review/duplicates-for-approval.md`, section 1:
//! one entry per row, with the members that render side by side on its page.
//! A member is shown by its own story, whole, so nothing here draws a
//! component a second way. Nothing is merged or removed: every member keeps
//! its own page too.

use super::shell_sample;
use crate::Story;
use crate::stories::*;
use isonomic_ui::{AnyElement, AnyView, App, Window};

/// Which crate a member is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `crates/component` on `crates/base`.
    Kit,
    /// `crates/extra`.
    Extra,
}

/// The gallery story that draws a member.
#[derive(Clone, Copy)]
pub(crate) struct MemberStory {
    pub(crate) title: fn() -> &'static str,
    /// The story's type name, which says which component it shows. Only
    /// the tests read it, to check the story against the member's source.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) klass: fn() -> &'static str,
    pub(crate) build: fn(&mut Window, &mut App) -> AnyView,
    /// The story's own `on_active`, which the page passes on.
    pub(crate) on_active: fn(AnyView, bool, &mut Window, &mut App),
}

impl MemberStory {
    const fn of<S: Story + 'static>() -> Self {
        Self {
            title: S::title,
            klass: S::klass,
            build: story_view::<S>,
            on_active: S::on_active_any,
        }
    }
}

/// What draws a member on the page.
#[derive(Clone, Copy)]
pub(crate) enum Shown {
    /// The member's gallery story.
    Story(MemberStory),
    /// A member with no story of its own, drawn here.
    Sample(fn(&App) -> AnyElement),
}

/// One member of a duplicate set.
pub(crate) struct Member {
    /// The component's name as the duplicates list writes it.
    pub(crate) name: &'static str,
    pub(crate) crate_kind: Kind,
    /// Its file or folder, from the repository root.
    pub(crate) source: &'static str,
    pub(crate) shown_by: Shown,
}

/// One row of the duplicates list.
pub(crate) struct DuplicateSet {
    /// The row's number in the list: `K1`, `W3`, `E12`.
    pub(crate) id: &'static str,
    /// The page's name in the sidebar.
    pub(crate) title: &'static str,
    /// The page's story type name, which panels are saved and placed by.
    pub(crate) klass: &'static str,
    pub(crate) members: &'static [Member],
}

fn story_view<S: Story + 'static>(window: &mut Window, cx: &mut App) -> AnyView {
    S::new_view(window, cx).into()
}

macro_rules! kit {
    ($name:literal, $source:literal, $story:ty) => {
        Member {
            name: $name,
            crate_kind: Kind::Kit,
            source: $source,
            shown_by: Shown::Story(MemberStory::of::<$story>()),
        }
    };
}

macro_rules! extra {
    ($name:literal, $source:literal, $story:ty) => {
        Member {
            name: $name,
            crate_kind: Kind::Extra,
            source: $source,
            shown_by: Shown::Story(MemberStory::of::<$story>()),
        }
    };
}

macro_rules! set {
    ($id:literal, $subject:literal, [$($member:expr),+ $(,)?]) => {
        DuplicateSet {
            id: $id,
            title: concat!("Duplicates ", $id, ": ", $subject),
            klass: concat!("Duplicates", $id, "Story"),
            members: &[$($member),+],
        }
    };
}

/// Every row of section 1 of the duplicates list, in its order: the kit and
/// extra pairs (K), the wrappers (W), then the extra components that repeat
/// each other (E).
pub(crate) static SETS: &[DuplicateSet] = &[
    set!(
        "K1",
        "progress ring",
        [
            kit!(
                "ProgressCircle",
                "crates/component/src/progress/progress_circle.rs",
                ProgressStory
            ),
            extra!(
                "progress_ring",
                "crates/extra/src/progress_ring.rs",
                extra::ProgressRingStory
            ),
        ]
    ),
    set!(
        "K2",
        "rating",
        [
            kit!("Rating", "crates/component/src/rating.rs", RatingStory),
            extra!(
                "score_rating",
                "crates/extra/src/score_rating.rs",
                extra::ScoreRatingStory
            ),
        ]
    ),
    set!(
        "K3",
        "code entry",
        [
            kit!(
                "OtpInput",
                "crates/component/src/input/otp_input.rs",
                OtpInputStory
            ),
            extra!(
                "verification_code_field",
                "crates/extra/src/verification_code_field.rs",
                extra::VerificationCodeFieldStory
            ),
        ]
    ),
    set!(
        "K4",
        "loading shapes",
        [
            kit!(
                "Skeleton",
                "crates/component/src/skeleton.rs",
                SkeletonStory
            ),
            extra!(
                "loading_placeholder",
                "crates/extra/src/loading_placeholder.rs",
                extra::LoadingPlaceholderStory
            ),
        ]
    ),
    set!(
        "K5",
        "empty state",
        [
            kit!("Empty", "crates/component/src/empty.rs", EmptyStory),
            extra!(
                "empty_state_panel",
                "crates/extra/src/empty_state_panel.rs",
                extra::EmptyStatePanelStory
            ),
        ]
    ),
    set!(
        "K6",
        "breadcrumb",
        [
            kit!(
                "Breadcrumb",
                "crates/component/src/breadcrumb.rs",
                BreadcrumbStory
            ),
            extra!(
                "path_breadcrumb",
                "crates/extra/src/path_breadcrumb.rs",
                extra::PathBreadcrumbStory
            ),
        ]
    ),
    set!(
        "K7",
        "pagination",
        [
            kit!(
                "Pagination",
                "crates/component/src/pagination.rs",
                PaginationStory
            ),
            extra!(
                "page_navigator",
                "crates/extra/src/page_navigator.rs",
                extra::PageNavigatorStory
            ),
        ]
    ),
    set!(
        "K8",
        "toasts",
        [
            kit!(
                "Notification",
                "crates/component/src/notification.rs",
                NotificationStory
            ),
            extra!(
                "toast_queue",
                "crates/extra/src/toast_queue.rs",
                extra::ToastQueueStory
            ),
        ]
    ),
    set!(
        "K9",
        "tag and badge",
        [
            kit!("Tag", "crates/component/src/tag.rs", TagStory),
            kit!("Badge", "crates/component/src/badge.rs", BadgeStory),
            extra!(
                "status_badge",
                "crates/extra/src/status_badge.rs",
                extra::StatusBadgeStory
            ),
        ]
    ),
    set!(
        "K10",
        "split panes",
        [
            kit!(
                "ResizablePanelGroup",
                "crates/component/src/resizable.rs",
                ResizableStory
            ),
            extra!(
                "split_view",
                "crates/extra/src/split_view.rs",
                extra::SplitViewStory
            ),
        ]
    ),
    set!(
        "K11",
        "tree",
        [
            kit!("Tree", "crates/component/src/tree.rs", TreeStory),
            extra!(
                "folder_tree",
                "crates/extra/src/folder_tree.rs",
                extra::FolderTreeStory
            ),
        ]
    ),
    set!(
        "K12",
        "table",
        [
            kit!(
                "DataTable",
                "crates/component/src/table/data_table.rs",
                DataTableStory
            ),
            kit!("Table", "crates/component/src/table/table.rs", TableStory),
            extra!(
                "sortable_table",
                "crates/extra/src/sortable_table.rs",
                extra::SortableTableStory
            ),
        ]
    ),
    set!(
        "K13",
        "toggle group",
        [
            kit!(
                "ToggleGroup",
                "crates/component/src/button/toggle.rs",
                ToggleStory
            ),
            extra!(
                "toggle_button_set",
                "crates/extra/src/toggle_button_set.rs",
                extra::ToggleButtonSetStory
            ),
        ]
    ),
    set!(
        "K14",
        "separator",
        [
            kit!(
                "Separator",
                "crates/component/src/separator.rs",
                SeparatorStory
            ),
            extra!(
                "labelled_divider",
                "crates/extra/src/labelled_divider.rs",
                extra::LabelledDividerStory
            ),
        ]
    ),
    set!(
        "K15",
        "form field",
        [
            kit!("Field", "crates/component/src/form/field.rs", FormStory),
            extra!(
                "labelled_field",
                "crates/extra/src/labelled_field.rs",
                extra::LabelledFieldStory
            ),
        ]
    ),
    set!(
        "K16",
        "select",
        [
            kit!("Select", "crates/component/src/select.rs", SelectStory),
            extra!(
                "form_select",
                "crates/extra/src/form_select.rs",
                extra::FormSelectStory
            ),
        ]
    ),
    set!(
        "K17",
        "combobox",
        [
            kit!(
                "Combobox",
                "crates/component/src/combobox.rs",
                ComboboxStory
            ),
            extra!(
                "search_picker",
                "crates/extra/src/search_picker.rs",
                extra::SearchPickerStory
            ),
        ]
    ),
    set!(
        "K18",
        "command list",
        [
            kit!("Command", "crates/component/src/command/", CommandStory),
            extra!(
                "command_palette",
                "crates/extra/src/command_palette.rs",
                extra::CommandPaletteStory
            ),
        ]
    ),
    set!(
        "K19",
        "date picker",
        [
            kit!(
                "DatePicker",
                "crates/component/src/time/date_picker.rs",
                DatePickerStory
            ),
            kit!(
                "Calendar",
                "crates/component/src/time/calendar.rs",
                CalendarStory
            ),
            extra!(
                "due_date_picker",
                "crates/extra/src/due_date_picker.rs",
                extra::DueDatePickerStory
            ),
            extra!(
                "period_picker",
                "crates/extra/src/period_picker.rs",
                extra::PeriodPickerStory
            ),
        ]
    ),
    set!(
        "K20",
        "number input",
        [
            kit!(
                "NumberInput",
                "crates/component/src/input/number_input.rs",
                NumberInputStory
            ),
            extra!(
                "amount_stepper",
                "crates/extra/src/amount_stepper.rs",
                extra::AmountStepperStory
            ),
        ]
    ),
    set!(
        "K21",
        "carousel",
        [
            kit!("Carousel", "crates/component/src/carousel/", CarouselStory),
            extra!(
                "result_carousel",
                "crates/extra/src/result_carousel.rs",
                extra::ResultCarouselStory
            ),
        ]
    ),
    set!(
        "K22",
        "scroll area",
        [
            kit!(
                "Scroll area and edge mask",
                "crates/component/src/scroll/",
                ScrollbarStory
            ),
            extra!(
                "fading_scroll_area",
                "crates/extra/src/fading_scroll_area.rs",
                extra::FadingScrollAreaStory
            ),
        ]
    ),
    set!(
        "K23",
        "stepper",
        [
            kit!("Stepper", "crates/component/src/stepper/", StepperStory),
            extra!(
                "step_form_wizard",
                "crates/extra/src/step_form_wizard.rs",
                extra::StepFormWizardStory
            ),
        ]
    ),
    set!(
        "K24",
        "bar chart",
        [
            kit!(
                "BarChart",
                "crates/component/src/chart/bar_chart.rs",
                ChartStory
            ),
            extra!(
                "stacked_breakdown_chart",
                "crates/extra/src/stacked_breakdown_chart.rs",
                extra::StackedBreakdownChartStory
            ),
            extra!(
                "diverging_bars",
                "crates/extra/src/diverging_bars.rs",
                extra::DivergingBarsStory
            ),
        ]
    ),
    set!(
        "K25",
        "meter and gauge",
        [
            kit!("Meter", "crates/component/src/meter.rs", MeterStory),
            extra!(
                "tick_gauge",
                "crates/extra/src/tick_gauge.rs",
                extra::TickGaugeStory
            ),
        ]
    ),
    set!(
        "K26",
        "diff review",
        [
            kit!("Diff", "crates/component/src/diff/", DiffStory),
            extra!(
                "file_change_review",
                "crates/extra/src/file_change_review.rs",
                extra::FileChangeReviewStory
            ),
        ]
    ),
    set!(
        "K27",
        "attachments",
        [
            kit!(
                "Attachment",
                "crates/component/src/attachment.rs",
                AttachmentStory
            ),
            extra!(
                "file_dropzone",
                "crates/extra/src/file_dropzone.rs",
                extra::FileDropzoneStory
            ),
        ]
    ),
    set!(
        "K28",
        "surface",
        [
            kit!(
                "GroupBox",
                "crates/component/src/group_box.rs",
                GroupBoxStory
            ),
            extra!("card", "crates/extra/src/card.rs", extra::CardStory),
            Member {
                name: "shell",
                crate_kind: Kind::Extra,
                source: "crates/extra/src/common.rs",
                shown_by: Shown::Sample(shell_sample),
            },
        ]
    ),
    set!(
        "K29",
        "time picker",
        [
            kit!(
                "TimePicker",
                "crates/component/src/time/time_picker.rs",
                TimePickerStory
            ),
            extra!(
                "time_slot_picker",
                "crates/extra/src/time_slot_picker.rs",
                extra::TimeSlotPickerStory
            ),
        ]
    ),
    set!(
        "K30",
        "colour picker",
        [
            kit!(
                "ColorPicker",
                "crates/component/src/color_picker.rs",
                ColorPickerStory
            ),
            extra!(
                "contrast_color_picker",
                "crates/extra/src/contrast_color_picker.rs",
                extra::ContrastColorPickerStory
            ),
        ]
    ),
    set!(
        "W1",
        "icon button",
        [
            kit!("Button", "crates/component/src/button/", ButtonStory),
            extra!(
                "labelled_icon_button",
                "crates/extra/src/labelled_icon_button.rs",
                extra::LabelledIconButtonStory
            ),
        ]
    ),
    set!(
        "W2",
        "avatar",
        [
            kit!(
                "Avatar and AvatarGroup",
                "crates/component/src/avatar/",
                AvatarStory
            ),
            extra!(
                "identity_avatar",
                "crates/extra/src/identity_avatar.rs",
                extra::IdentityAvatarStory
            ),
        ]
    ),
    set!(
        "W3",
        "key hints",
        [
            kit!("Kbd", "crates/component/src/kbd.rs", KbdStory),
            extra!(
                "shortcut_keys",
                "crates/extra/src/shortcut_keys.rs",
                extra::ShortcutKeysStory
            ),
        ]
    ),
    set!(
        "W4",
        "tooltip",
        [
            kit!("Tooltip", "crates/component/src/tooltip.rs", TooltipStory),
            extra!(
                "explained_tooltip",
                "crates/extra/src/explained_tooltip.rs",
                extra::ExplainedTooltipStory
            ),
        ]
    ),
    set!(
        "W5",
        "setting row",
        [
            kit!(
                "Settings row",
                "crates/component/src/setting/",
                SettingsStory
            ),
            extra!(
                "setting_toggle_row",
                "crates/extra/src/setting_toggle_row.rs",
                extra::SettingToggleRowStory
            ),
        ]
    ),
    set!(
        "W6",
        "confirm dialog",
        [
            kit!(
                "AlertDialog",
                "crates/component/src/dialog/",
                AlertDialogStory
            ),
            extra!(
                "typed_confirm_dialog",
                "crates/extra/src/typed_confirm_dialog.rs",
                extra::TypedConfirmDialogStory
            ),
        ]
    ),
    set!(
        "W7",
        "tag input",
        [
            kit!(
                "Input tokens",
                "crates/component/src/input/token.rs",
                InputStory
            ),
            extra!(
                "tag_input",
                "crates/extra/src/tag_input.rs",
                extra::TagInputStory
            ),
        ]
    ),
    set!(
        "E1",
        "approval card",
        [
            extra!(
                "approval_card",
                "crates/extra/src/approval_card.rs",
                extra::ApprovalCardStory
            ),
            extra!(
                "confirmation_card",
                "crates/extra/src/confirmation_card.rs",
                extra::ConfirmationCardStory
            ),
        ]
    ),
    set!(
        "E2",
        "approval queue",
        [
            extra!(
                "approval_stack",
                "crates/extra/src/approval_stack.rs",
                extra::ApprovalStackStory
            ),
            extra!(
                "review_queue_workspace",
                "crates/extra/src/review_queue_workspace.rs",
                extra::ReviewQueueWorkspaceStory
            ),
            extra!(
                "approval_card",
                "crates/extra/src/approval_card.rs",
                extra::ApprovalCardStory
            ),
        ]
    ),
    set!(
        "E3",
        "risk types",
        [
            extra!(
                "ApprovalRisk in approval_card",
                "crates/extra/src/approval_card.rs",
                extra::ApprovalCardStory
            ),
            extra!(
                "RequestRisk in approval_stack",
                "crates/extra/src/approval_stack.rs",
                extra::ApprovalStackStory
            ),
            extra!(
                "ProposalRisk in review_queue_workspace",
                "crates/extra/src/review_queue_workspace.rs",
                extra::ReviewQueueWorkspaceStory
            ),
            extra!(
                "PermissionRisk in permission_prompt",
                "crates/extra/src/permission_prompt.rs",
                extra::PermissionPromptStory
            ),
            extra!(
                "ActionRisk in autonomy_level_control",
                "crates/extra/src/autonomy_level_control.rs",
                extra::AutonomyLevelControlStory
            ),
            extra!(
                "BranchRisk in option_tree",
                "crates/extra/src/option_tree.rs",
                extra::OptionTreeStory
            ),
        ]
    ),
    set!(
        "E4",
        "permission prompt",
        [
            extra!(
                "permission_prompt",
                "crates/extra/src/permission_prompt.rs",
                extra::PermissionPromptStory
            ),
            extra!(
                "approval_card",
                "crates/extra/src/approval_card.rs",
                extra::ApprovalCardStory
            ),
            extra!(
                "confirmation_card",
                "crates/extra/src/confirmation_card.rs",
                extra::ConfirmationCardStory
            ),
        ]
    ),
    set!(
        "E5",
        "question card",
        [
            extra!(
                "question_card",
                "crates/extra/src/question_card.rs",
                extra::QuestionCardStory
            ),
            extra!(
                "quick_decision_list",
                "crates/extra/src/quick_decision_list.rs",
                extra::QuickDecisionListStory
            ),
            kit!(
                "Questionnaire",
                "crates/component/src/questionnaire/",
                QuestionnaireStory
            ),
        ]
    ),
    set!(
        "E6",
        "run steps",
        [
            extra!(
                "step_trail",
                "crates/extra/src/step_trail.rs",
                extra::StepTrailStory
            ),
            extra!(
                "reasoning_steps_panel",
                "crates/extra/src/reasoning_steps_panel.rs",
                extra::ReasoningStepsPanelStory
            ),
            extra!(
                "run_steering_panel",
                "crates/extra/src/run_steering_panel.rs",
                extra::RunSteeringPanelStory
            ),
            kit!(
                "Timeline",
                "crates/component/src/timeline.rs",
                TimelineStory
            ),
        ]
    ),
    set!(
        "E7",
        "working indicator",
        [
            extra!(
                "thinking_indicator",
                "crates/extra/src/thinking_indicator.rs",
                extra::ThinkingIndicatorStory
            ),
            extra!(
                "phase_loader",
                "crates/extra/src/phase_loader.rs",
                extra::PhaseLoaderStory
            ),
            extra!(
                "background_tasks_pill",
                "crates/extra/src/background_tasks_pill.rs",
                extra::BackgroundTasksPillStory
            ),
        ]
    ),
    set!(
        "E8",
        "composer",
        [
            extra!(
                "prompt_composer",
                "crates/extra/src/prompt_composer.rs",
                extra::PromptComposerStory
            ),
            extra!(
                "run_control_composer",
                "crates/extra/src/run_control_composer.rs",
                extra::RunControlComposerStory
            ),
        ]
    ),
    set!(
        "E9",
        "answer",
        [
            extra!(
                "streamed_answer",
                "crates/extra/src/streamed_answer.rs",
                extra::StreamedAnswerStory
            ),
            extra!(
                "sourced_answer",
                "crates/extra/src/sourced_answer.rs",
                extra::SourcedAnswerStory
            ),
        ]
    ),
    set!(
        "E10",
        "comments",
        [
            extra!(
                "comment_thread",
                "crates/extra/src/comment_thread.rs",
                extra::CommentThreadStory
            ),
            extra!(
                "comments_panel",
                "crates/extra/src/comments_panel.rs",
                extra::CommentsPanelStory
            ),
        ]
    ),
    set!(
        "E11",
        "agent hierarchy",
        [
            extra!(
                "agent_hierarchy_cards",
                "crates/extra/src/agent_hierarchy_cards.rs",
                extra::AgentHierarchyCardsStory
            ),
            extra!(
                "agent_org_chart",
                "crates/extra/src/agent_org_chart.rs",
                extra::AgentOrgChartStory
            ),
        ]
    ),
    set!(
        "E12",
        "agent totals",
        [
            extra!(
                "agent_fleet",
                "crates/extra/src/agent_fleet.rs",
                extra::AgentFleetStory
            ),
            extra!(
                "multi_agent_dashboard",
                "crates/extra/src/multi_agent_dashboard.rs",
                extra::MultiAgentDashboardStory
            ),
        ]
    ),
    set!(
        "E13",
        "run tree",
        [
            extra!(
                "agent_finder",
                "crates/extra/src/agent_finder.rs",
                extra::AgentFinderStory
            ),
            extra!(
                "agent_run_tree",
                "crates/extra/src/agent_run_tree.rs",
                extra::AgentRunTreeStory
            ),
        ]
    ),
    set!(
        "E14",
        "trace spans",
        [
            extra!(
                "trace_timeline",
                "crates/extra/src/trace_timeline.rs",
                extra::TraceTimelineStory
            ),
            extra!(
                "critical_path",
                "crates/extra/src/critical_path.rs",
                extra::CriticalPathStory
            ),
        ]
    ),
    set!(
        "E15",
        "lanes",
        [
            extra!(
                "agent_timeline_lanes",
                "crates/extra/src/agent_timeline_lanes.rs",
                extra::AgentTimelineLanesStory
            ),
            extra!(
                "handoff_swimlanes",
                "crates/extra/src/handoff_swimlanes.rs",
                extra::HandoffSwimlanesStory
            ),
        ]
    ),
    set!(
        "E16",
        "routers",
        [
            extra!(
                "agent_router",
                "crates/extra/src/agent_router.rs",
                extra::AgentRouterStory
            ),
            extra!(
                "model_router",
                "crates/extra/src/model_router.rs",
                extra::ModelRouterStory
            ),
            extra!(
                "fallback_route_view",
                "crates/extra/src/fallback_route_view.rs",
                extra::FallbackRouteViewStory
            ),
        ]
    ),
    set!(
        "E17",
        "state diagrams",
        [
            extra!(
                "agent_state_machine",
                "crates/extra/src/agent_state_machine.rs",
                extra::AgentStateMachineStory
            ),
            extra!(
                "agent_loop",
                "crates/extra/src/agent_loop.rs",
                extra::AgentLoopStory
            ),
            extra!(
                "petri_net",
                "crates/extra/src/petri_net.rs",
                extra::PetriNetStory
            ),
        ]
    ),
    set!(
        "E18",
        "node graphs",
        [
            extra!(
                "agent_network_graph",
                "crates/extra/src/agent_network_graph.rs",
                extra::AgentNetworkGraphStory
            ),
            extra!(
                "tool_fanout_graph",
                "crates/extra/src/tool_fanout_graph.rs",
                extra::ToolFanoutGraphStory
            ),
            extra!(
                "reach_rings",
                "crates/extra/src/reach_rings.rs",
                extra::ReachRingsStory
            ),
            extra!(
                "agent_metro_map",
                "crates/extra/src/agent_metro_map.rs",
                extra::AgentMetroMapStory
            ),
        ]
    ),
    set!(
        "E19",
        "context budget",
        [
            extra!(
                "context_treemap",
                "crates/extra/src/context_treemap.rs",
                extra::ContextTreemapStory
            ),
            extra!(
                "context_usage_grid",
                "crates/extra/src/context_usage_grid.rs",
                extra::ContextUsageGridStory
            ),
        ]
    ),
    set!(
        "E20",
        "boards",
        [
            extra!(
                "task_board",
                "crates/extra/src/task_board.rs",
                extra::TaskBoardStory
            ),
            extra!(
                "assignment_board",
                "crates/extra/src/assignment_board.rs",
                extra::AssignmentBoardStory
            ),
            extra!(
                "task_inbox_board",
                "crates/extra/src/task_inbox_board.rs",
                extra::TaskInboxBoardStory
            ),
        ]
    ),
    set!(
        "E21",
        "cell grids",
        [
            extra!(
                "task_cell_grid",
                "crates/extra/src/task_cell_grid.rs",
                extra::TaskCellGridStory
            ),
            extra!(
                "evaluation_case_grid",
                "crates/extra/src/evaluation_case_grid.rs",
                extra::EvaluationCaseGridStory
            ),
        ]
    ),
    set!(
        "E22",
        "metric changes",
        [
            extra!(
                "stat_grid",
                "crates/extra/src/stat_grid.rs",
                extra::StatGridStory
            ),
            extra!(
                "metric_change_list",
                "crates/extra/src/metric_change_list.rs",
                extra::MetricChangeListStory
            ),
        ]
    ),
    set!(
        "E23",
        "checklists",
        [
            extra!(
                "onboarding_checklist",
                "crates/extra/src/onboarding_checklist.rs",
                extra::OnboardingChecklistStory
            ),
            extra!(
                "grouped_setup_checklist",
                "crates/extra/src/grouped_setup_checklist.rs",
                extra::GroupedSetupChecklistStory
            ),
        ]
    ),
    set!(
        "E24",
        "integrations",
        [
            extra!(
                "integration_picker",
                "crates/extra/src/integration_picker.rs",
                extra::IntegrationPickerStory
            ),
            extra!(
                "app_directory",
                "crates/extra/src/app_directory.rs",
                extra::AppDirectoryStory
            ),
        ]
    ),
    set!(
        "E25",
        "stacked decks",
        [
            extra!(
                "notice_stack",
                "crates/extra/src/notice_stack.rs",
                extra::NoticeStackStory
            ),
            extra!(
                "approval_stack",
                "crates/extra/src/approval_stack.rs",
                extra::ApprovalStackStory
            ),
            extra!(
                "toast_queue",
                "crates/extra/src/toast_queue.rs",
                extra::ToastQueueStory
            ),
        ]
    ),
    set!(
        "E26",
        "dials and rings",
        [
            extra!(
                "renewal_clock",
                "crates/extra/src/renewal_clock.rs",
                extra::RenewalClockStory
            ),
            extra!(
                "stage_stopwatch",
                "crates/extra/src/stage_stopwatch.rs",
                extra::StageStopwatchStory
            ),
            extra!(
                "radial_dot_cycle",
                "crates/extra/src/radial_dot_cycle.rs",
                extra::RadialDotCycleStory
            ),
            extra!(
                "fit_field",
                "crates/extra/src/fit_field.rs",
                extra::FitFieldStory
            ),
            extra!(
                "tick_gauge",
                "crates/extra/src/tick_gauge.rs",
                extra::TickGaugeStory
            ),
            extra!(
                "progress_ring",
                "crates/extra/src/progress_ring.rs",
                extra::ProgressRingStory
            ),
        ]
    ),
    set!(
        "E27",
        "voice",
        [
            extra!(
                "voice_session",
                "crates/extra/src/voice_session.rs",
                extra::VoiceSessionStory
            ),
            extra!(
                "voice_call_monitor",
                "crates/extra/src/voice_call_monitor.rs",
                extra::VoiceCallMonitorStory
            ),
        ]
    ),
    set!(
        "E28",
        "change views",
        [
            extra!(
                "inline_diff_review",
                "crates/extra/src/inline_diff_review.rs",
                extra::InlineDiffReviewStory
            ),
            extra!(
                "edit_timeline",
                "crates/extra/src/edit_timeline.rs",
                extra::EditTimelineStory
            ),
            extra!(
                "file_change_review",
                "crates/extra/src/file_change_review.rs",
                extra::FileChangeReviewStory
            ),
            kit!("Diff", "crates/component/src/diff/", DiffStory),
        ]
    ),
    set!(
        "E29",
        "text effects",
        [
            extra!(
                "gradient_text",
                "crates/extra/src/gradient_text.rs",
                extra::GradientTextStory
            ),
            extra!(
                "text_reveal",
                "crates/extra/src/text_reveal.rs",
                extra::TextRevealStory
            ),
            kit!(
                "ShimmerText",
                "crates/component/src/shimmer.rs",
                ShimmerStory
            ),
        ]
    ),
];

/// The set whose page has the story type name `klass`.
pub(crate) fn set_for(klass: &str) -> Option<&'static DuplicateSet> {
    SETS.iter().find(|set| set.klass == klass)
}

#[cfg(test)]
mod tests {
    use super::{Kind, SETS, Shown, set_for};
    use crate::categories::panel_key;
    use std::collections::HashSet;
    use std::path::Path;

    const LIST: &str = include_str!("../../../../../docs/review/duplicates-for-approval.md");

    /// The rows of section 1: their number and their members cell.
    fn rows() -> Vec<(&'static str, &'static str)> {
        LIST.lines()
            .filter_map(|line| {
                let mut cells = line.strip_prefix("| ")?.split(" | ");
                let id = cells.next()?;
                let numbered = id.starts_with(['K', 'W', 'E'])
                    && id.len() > 1
                    && id[1..].bytes().all(|b| b.is_ascii_digit());
                numbered.then_some((id, cells.next()?))
            })
            .collect()
    }

    #[test]
    fn every_row_of_the_list_has_one_page_in_its_order() {
        let listed: Vec<_> = rows().into_iter().map(|(id, _)| id).collect();
        let paged: Vec<_> = SETS.iter().map(|set| set.id).collect();
        assert_eq!(listed.len(), 66, "30 pairs, 7 wrappers, 29 extra groups");
        assert_eq!(paged, listed);
    }

    /// The sources a members cell names, from the repository root: its kit
    /// and extra paths, the extra modules it names in brackets (E3), and the
    /// sources of a row it names by number (E4 names E1). A `base/` path is
    /// what a kit member sits on, not a member.
    fn listed_sources(cell: &str, rows: &[(&str, &str)]) -> Vec<String> {
        let mut sources = Vec::new();
        for (ix, part) in cell.split('`').enumerate() {
            if ix % 2 == 1 {
                if let Some(path) = part.strip_prefix("extra/") {
                    sources.push(format!("crates/extra/src/{path}"));
                } else if let Some(path) = part.strip_prefix("component/") {
                    sources.push(format!("crates/component/src/{path}"));
                }
                continue;
            }
            let words = part
                .split(|ch: char| !(ch.is_ascii_alphanumeric() || "_()".contains(ch)))
                .filter(|word| !word.is_empty());
            for word in words {
                let module = word
                    .strip_prefix('(')
                    .and_then(|word| word.strip_suffix(')'))
                    .filter(|module| module.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
                if let Some(module) = module {
                    sources.push(format!("crates/extra/src/{module}.rs"));
                } else if let Some((_, other)) = rows.iter().find(|(id, _)| *id == word) {
                    sources.extend(listed_sources(other, rows));
                }
            }
        }
        sources
    }

    /// Whether a member's source is what the list names: the same file or
    /// folder (a module is `x.rs` with or without its folder `x/`), or a
    /// file inside a folder the list names.
    fn is_listed_as(source: &str, listed: &str) -> bool {
        let bare = |path: &str| {
            path.trim_end_matches(".rs")
                .trim_end_matches('/')
                .to_string()
        };
        bare(source) == bare(listed) || (listed.ends_with('/') && source.starts_with(listed))
    }

    #[test]
    fn the_list_reads_into_sources() {
        let rows = [
            ("E1", "`extra/a.rs` [7]; `extra/b/`"),
            ("E4", "`extra/c.rs` [1,313] against E1"),
        ];
        assert_eq!(
            listed_sources(
                "`component/x/y.rs` Y on `base/y.rs`; `z` in `extra/c.rs`",
                &rows
            ),
            ["crates/component/src/x/y.rs", "crates/extra/src/c.rs"]
        );
        assert_eq!(
            listed_sources("Types: `One` (a_b), `Two` (c)", &rows),
            ["crates/extra/src/a_b.rs", "crates/extra/src/c.rs"]
        );
        assert_eq!(
            listed_sources(rows[1].1, &rows),
            [
                "crates/extra/src/c.rs",
                "crates/extra/src/a.rs",
                "crates/extra/src/b/"
            ]
        );
        assert!(is_listed_as("crates/extra/src/b.rs", "crates/extra/src/b/"));
        assert!(is_listed_as(
            "crates/extra/src/b/c.rs",
            "crates/extra/src/b/"
        ));
        assert!(!is_listed_as(
            "crates/extra/src/bc.rs",
            "crates/extra/src/b/"
        ));
        assert!(!is_listed_as(
            "crates/extra/src/b/c.rs",
            "crates/extra/src/b.rs"
        ));
    }

    /// Both ways, kit and extra alike: a page shows nothing its row does not
    /// name, and leaves out nothing its row names.
    #[test]
    fn every_page_shows_exactly_the_members_its_row_names() {
        let rows = rows();
        for (id, cell) in &rows {
            let set = SETS.iter().find(|set| set.id == *id).expect("a page");
            assert!(set.members.len() >= 2, "{id} shows at least two members");
            let listed = listed_sources(cell, &rows);
            assert!(listed.len() >= 2, "{id}: the row names {listed:?}");
            for member in set.members {
                assert!(
                    listed
                        .iter()
                        .any(|listed| is_listed_as(member.source, listed)),
                    "{id}: the page shows {}, which the row does not name",
                    member.source
                );
            }
            for listed in &listed {
                assert!(
                    set.members
                        .iter()
                        .any(|member| is_listed_as(member.source, listed)),
                    "{id}: the row names {listed}, which the page does not show"
                );
            }
        }
    }

    /// A member is drawn by the story of its own component: an extra member
    /// by the story named after its module, a kit member by a kit story.
    #[test]
    fn every_member_is_drawn_by_a_story_of_its_own_crate() {
        let stories = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/stories");
        for set in SETS {
            for member in set.members {
                let Shown::Story(story) = member.shown_by else {
                    assert_eq!((set.id, member.name), ("K28", "shell"));
                    continue;
                };
                let key = panel_key((story.klass)());
                match member.crate_kind {
                    Kind::Extra => {
                        let module = Path::new(member.source)
                            .file_stem()
                            .and_then(|stem| stem.to_str())
                            .expect("a module name");
                        assert_eq!(key, module, "{}: {}", set.id, member.name);
                        assert!(
                            member.name.ends_with(module),
                            "{}: {} is named after {module}",
                            set.id,
                            member.name
                        );
                    }
                    Kind::Kit => assert!(
                        stories.join(format!("{key}_story.rs")).exists(),
                        "{}: {} is not drawn by a kit story",
                        set.id,
                        member.name
                    ),
                }
            }
        }
    }

    #[test]
    fn every_member_names_a_source_that_exists() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for set in SETS {
            let mut names = HashSet::new();
            for member in set.members {
                assert!(
                    names.insert(member.name),
                    "{}: {} twice",
                    set.id,
                    member.name
                );
                assert!(
                    root.join(member.source).exists(),
                    "{}: no {}",
                    set.id,
                    member.source
                );
                let in_extra = member.source.starts_with("crates/extra/");
                assert_eq!(
                    member.crate_kind == Kind::Extra,
                    in_extra,
                    "{}",
                    member.name
                );
            }
        }
    }

    #[test]
    fn pages_are_found_by_their_story_type_name() {
        let mut klasses = HashSet::new();
        for set in SETS {
            assert!(klasses.insert(set.klass), "{} twice", set.klass);
            assert_eq!(set_for(set.klass).map(|found| found.id), Some(set.id));
            assert!(set.title.starts_with("Duplicates "));
        }
        assert_eq!(SETS[0].klass, "DuplicatesK1Story");
        assert_eq!(SETS[0].title, "Duplicates K1: progress ring");
        assert!(set_for("ButtonStory").is_none());
    }
}
