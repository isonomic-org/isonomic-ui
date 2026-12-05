#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
"""Build the component research inventory from the sources.

  python3 -I qa/research/gen_features.py [--check]

Writes qa/research/ui/components/features.tsv: one row per gallery story
(the same slugs the component QA uses), with what the sources say about its
interactions, states, keyboard paths and motion, the edge cases to test, the
cursor, hover and pressed audit, and a QA plan. `--check` fails if the file
on disk differs from what the sources give, so the inventory cannot drift.

Category notes and edge cases come from the tables below; everything else is
read from the code: the story's title and description, the component's
sources in the component, base and extra crates, the QA scripts, the parity
specs and references, and the cursor rule's baseline.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "qa/research/ui/components/features.tsv"
REF_OUT = ROOT / "qa/research/ui/components/references.md"
STORIES = ROOT / "crates/gallery/src/stories"
GALLERY = ROOT / "crates/gallery/src/gallery.rs"
COMPONENT = ROOT / "crates/component/src"
BASE = ROOT / "crates/base/src"
EXTRA = ROOT / "crates/extra/src"
SCRIPTS = ROOT / "qa/scripts"
SPECS = ROOT / "qa/parity/specs"
REFS = ROOT / "qa/parity/references.yaml"
BASELINE = ROOT / "crates/ui/tests/cursor_rule_baseline.txt"

# Base stories whose component lives under another name.
BASE_SOURCES = {
    "alert_dialog": ["dialog/alert_dialog", "alert_dialog"], "dialog": ["dialog", "dialog"],
    "app_bar": ["app_bar"], "calendar": ["time/calendar", "calendar"], "chart": ["chart", "plot"],
    "data_table": ["table/data_table", "table/column", "table"], "table": ["table/table", "table"],
    "date_field": ["time/date_field", "date_field"], "date_picker": ["time/date_picker", "date_picker"],
    "time_field": ["time/time_field", "time_field"], "time_picker": ["time/time_picker"],
    "button": ["button/button", "button/button_group", "button/button_icon", "button"],
    "dropdown_button": ["button/dropdown_button"], "toggle": ["button/toggle", "toggle", "toggle_group"],
    "editor": ["input/editor", "highlighter"], "input": ["input/input", "input/state", "input/clear_button"],
    "input_group": ["input/group"], "number_input": ["input/number_input", "number_input"],
    "otp_input": ["input/otp_input", "otp_input"], "textarea": ["input/textarea"],
    "image": ["image_grid"], "layout_direction": ["root", "layout_direction"], "markdown": ["text"],
    "scrollbar": ["scroll", "scrollbar"], "settings": ["setting"], "tabs": ["tab", "tabs"],
    "theme": ["theme"], "typography": ["label", "text/style"], "welcome": [],
    "radio": ["radio", "radio_group"], "tour": ["tour"], "progress": ["progress"],
}

# Category of each story, first matching rule wins; OVERRIDES win over rules.
CATEGORIES = [
    ("Conversation and messages", r"chat|message|prompt|composer|sent-|streamed|answer|bubble|conversation|"
     r"reaction|voice|speech|question|suggestion|thinking|reasoning|catch-up|text-reveal|comment"),
    ("Tools, approvals and safety", r"tool|approval|permission|confirm|guardrail|autonomy|terminal|file-change|"
     r"diff|merge|code-block|draft-review"),
    ("Agents and orchestration", r"agent|handoff|fleet|router|run-|job-|background|task|assignment|flow-builder|"
     r"petri|state-machine|sequence|workbench|review-queue|live-cursors"),
    ("Planning and progress", r"plan|step|checklist|onboarding|phase|checkpoint|timeline|progress|stepper|"
     r"research|critical-path|schedule|tour|loader"),
    ("Observability and evaluation", r"trace|evaluation|event-log|latency|fault|findings|commit-trail|ledger|"
     r"edit-timeline|version-score|stopwatch|token-flow|fanout|attempt|variant"),
    ("Charts and data visualisation", r"chart|plot|heatmap|histogram|scatter|bars|treemap|waterfall|gauge|ring|"
     r"density|dot|meter|breakdown|trend|metric|stat-|radial|mirrored|isometric|reach|bracket|metro|"
     r"network|org-chart|hierarchy|graph|map|funnel|matrix|clock"),
    ("Settings, usage and billing", r"usage|rate-limit|pricing|billing|invoice|renewal|memory|integration|"
     r"app-directory|profile|client-context|cost|setting|theme"),
    ("Inputs and forms", r"input|field|select|combobox|checkbox|radio|switch|toggle|slider|rating|picker|date|"
     r"time|otp|number|form|textarea|editor|color|dropzone|verification|questionnaire|inline-edit|search|"
     r"checked|dropdown|finder|option-tree|range|amount|decision"),
    ("Overlays and feedback", r"dialog|sheet|popover|tooltip|hover-card|notification|toast|alert|notice|loading|"
     r"empty|overlay|placeholder|skeleton|spinner|shimmer|badge|status"),
    ("Navigation and layout", r"sidebar|tabs|breadcrumb|app-bar|toolbar|title-bar|dock|resizable|split|menu|"
     r"command|navigator|layout|accordion|collapsible|group-box|scroll|pagination|window|divider|separator|"
     r"aspect|grid-layout"),
    ("Data display and collections", r"table|list|tree|grid|description|card|carousel|image|pagination|virtual|"
     r"folder|media|entity|project|total|tips|board|inbox|recap|row"),
    ("Decoration and motion", r"gradient|tilt|crossfade|wordmark|rolling-number|fading|marker"),
    ("Foundations", r"."),
]
OVERRIDES = {
    "base-introduction": "Gallery pages", "base-theme-colors": "Gallery pages", "base-typography": "Foundations",
    "base-icon": "Foundations", "base-label": "Foundations", "base-kbd": "Foundations",
    "shortcut-keys": "Foundations", "base-button": "Inputs and forms", "action-button": "Inputs and forms",
    "labelled-icon-button": "Inputs and forms", "toggle-button-set": "Inputs and forms",
    "segmented-switcher": "Inputs and forms", "base-avatar": "Foundations", "identity-avatar": "Foundations",
    "base-tag": "Foundations", "status-badge": "Overlays and feedback", "card": "Data display and collections",
    "base-progress": "Overlays and feedback", "progress-ring": "Overlays and feedback",
    "base-timeline": "Data display and collections", "base-markdown": "Foundations",
    "base-clipboard": "Inputs and forms", "base-product-tour": "Overlays and feedback",
    "base-message": "Conversation and messages", "base-attachment": "Conversation and messages",
    "base-chart": "Charts and data visualisation", "chart-card": "Charts and data visualisation",
    "tick-gauge": "Charts and data visualisation", "score-rating": "Inputs and forms",
    "repo-map": "Data display and collections", "context-usage-grid": "Settings, usage and billing",
    "context-treemap": "Settings, usage and billing", "model-picker": "Conversation and messages",
    "row-actions-menu": "Navigation and layout", "profile-menu": "Navigation and layout",
    "filter-menu": "Inputs and forms", "path-breadcrumb": "Navigation and layout",
    "page-navigator": "Navigation and layout", "split-view": "Navigation and layout",
    "fading-scroll-area": "Navigation and layout", "grid-background": "Decoration and motion",
    "gradient-floor": "Decoration and motion", "base-rolling-number": "Decoration and motion",
    "result-carousel": "Data display and collections", "data-tree-viewer": "Data display and collections",
    "stat-grid": "Charts and data visualisation", "explained-tooltip": "Overlays and feedback",
    "quick-edit-popover": "Overlays and feedback", "notice-stack": "Overlays and feedback",
    "toast-queue": "Overlays and feedback", "run-window": "Agents and orchestration",
    "base-sidebar": "Navigation and layout", "base-statusbar": "Navigation and layout",
    "run-status-bar": "Agents and orchestration", "base-inspector": "Navigation and layout",
    "client-context": "Settings, usage and billing", "base-descriptionlist": "Data display and collections",
    "base-formatted-values": "Foundations", "base-meter": "Charts and data visualisation",
    "negotiation-range-card": "Inputs and forms", "period-picker": "Inputs and forms",
    "due-date-picker": "Inputs and forms", "time-slot-picker": "Inputs and forms",
    "writing-assistant-card": "Conversation and messages", "autosave-notes": "Inputs and forms",
    "fit-field": "Inputs and forms", "tag-input": "Inputs and forms", "base-speech": "Conversation and messages",
    "voice-call-monitor": "Conversation and messages", "artifact-panel": "Conversation and messages",
    "recommendation-card": "Conversation and messages", "quick-decision-list": "Inputs and forms",
    "decision-table": "Data display and collections", "sortable-table": "Data display and collections",
    "integration-settings-card": "Settings, usage and billing", "setting-toggle-row": "Settings, usage and billing",
    "base-settings": "Settings, usage and billing", "prompt-template-library": "Conversation and messages",
    "search-picker": "Inputs and forms", "described-dropdown": "Inputs and forms",
    "form-select": "Inputs and forms", "form-card": "Inputs and forms", "step-form-wizard": "Inputs and forms",
    "select-all-checklist": "Inputs and forms", "base-loading-overlay": "Overlays and feedback",
    "loading-placeholder": "Overlays and feedback", "empty-state-panel": "Overlays and feedback",
    "thinking-indicator": "Conversation and messages", "phase-loader": "Planning and progress",
    "base-image-grid": "Data display and collections", "base-image": "Data display and collections",
    "media-list-row": "Data display and collections", "labelled-divider": "Navigation and layout",
    "tool-reach-map": "Tools, approvals and safety", "tool-fanout-graph": "Observability and evaluation",
    "agent-network-graph": "Agents and orchestration", "agent-metro-map": "Agents and orchestration",
    "agent-org-chart": "Agents and orchestration", "agent-hierarchy-cards": "Agents and orchestration",
    "elimination-bracket": "Observability and evaluation", "reach-rings": "Charts and data visualisation",
    "renewal-clock": "Settings, usage and billing", "merge-conflict-matrix": "Tools, approvals and safety",
    "hourly-delivery-heatmap": "Observability and evaluation", "sender-triage-scatter": "Charts and data visualisation",
    "guardrail-funnel": "Tools, approvals and safety", "task-cell-grid": "Agents and orchestration",
    "attempt-comparison-list": "Observability and evaluation", "variant-comparison-card": "Observability and evaluation",
    "planned-vs-actual-timeline": "Planning and progress", "checkpoint-timeline": "Planning and progress",
    "edit-timeline": "Observability and evaluation", "version-score-timeline": "Observability and evaluation",
    "event-log-brush": "Observability and evaluation", "trace-timeline": "Observability and evaluation",
    "agent-timeline-lanes": "Agents and orchestration",
    "billing-phase-editor": "Settings, usage and billing", "invoice-credit": "Settings, usage and billing",
    "cost-breakdown-waterfall": "Settings, usage and billing", "base-colorpicker": "Inputs and forms",
    "contrast-color-picker": "Inputs and forms", "base-tree": "Data display and collections",
    "folder-tree": "Data display and collections", "option-tree": "Inputs and forms",
    "base-command": "Navigation and layout", "command-palette": "Navigation and layout",
    "base-datepicker": "Inputs and forms", "base-calendar": "Inputs and forms",
    "base-nativemenu": "Navigation and layout", "base-dropdownbutton": "Inputs and forms",
    "base-hovercard": "Overlays and feedback", "base-shimmer": "Overlays and feedback",
    "text-reveal": "Decoration and motion", "gradient-text": "Decoration and motion",
    "live-cursors-overlay": "Decoration and motion", "base-virtuallist": "Data display and collections",
    "base-resizable": "Navigation and layout", "base-groupbox": "Navigation and layout",
    "base-gridlayout": "Navigation and layout", "base-layout-direction": "Navigation and layout",
    "base-aspect-ratio": "Navigation and layout", "base-scrollbar": "Navigation and layout",
    "base-dock": "Navigation and layout", "base-carousel": "Data display and collections",
    "base-questionnaire": "Inputs and forms", "base-stepper": "Planning and progress",
    "amount-stepper": "Inputs and forms", "base-diff": "Tools, approvals and safety",
    "inline-diff-review": "Tools, approvals and safety", "base-editor": "Inputs and forms",
    "pricing-plans": "Settings, usage and billing", "rate-limit-scheduler": "Settings, usage and billing",
    "usage-meter": "Settings, usage and billing", "fallback-route-view": "Navigation and layout",
    "permission-prompt": "Tools, approvals and safety", "tilt-card": "Decoration and motion",
    "base-marker": "Foundations", "wordmark": "Foundations", "base-appbar": "Navigation and layout",
    "base-toolbar": "Navigation and layout", "base-tooltip": "Overlays and feedback",
    "base-alertdialog": "Overlays and feedback", "base-messagescroller": "Conversation and messages",
    "base-datatable": "Data display and collections", "base-input-group": "Inputs and forms",
}

# What every story in a category must also be tested against.
EDGES = {
    "Foundations": "long and short labels; CJK, emoji and right-to-left text; text scale 0.8x to 2x; both themes",
    "Gallery pages": "every story link resolves; window from 360 px wide; both themes",
    "Inputs and forms": "empty, maximum length and pasted multi-line values; IME composition; disabled and "
    "read-only; invalid then corrected; focus kept after an update",
    "Navigation and layout": "one item and hundreds of items; labels that overflow; window at 360 px; "
    "right-to-left order; nested levels",
    "Overlays and feedback": "opened near each window edge; window smaller than the overlay; two open at once; "
    "dismissed while animating; reduced motion",
    "Data display and collections": "no rows, one row and 10,000 rows; very long cell text; missing values; "
    "sort ties; selection kept across updates",
    "Conversation and messages": "empty and very long messages; stream cut off mid-token; very fast tokens; "
    "code, tables and links in content; right-to-left text; retry after an error",
    "Tools, approvals and safety": "very long arguments and output; output with control characters; timed "
    "out, failed and cancelled calls; a decision made twice; focus never lands on the risky action by default",
    "Agents and orchestration": "zero, one and 50 agents or runs; a run that fails, retries or is cancelled; "
    "names that overflow; live updates while the user is interacting",
    "Planning and progress": "no steps, one step and 40 steps; a step that fails or is skipped; progress past "
    "100% or below 0; very long step titles",
    "Observability and evaluation": "no events, one event and 10,000 events; overlapping spans; zero and huge "
    "durations; clock skew; live data arriving while hovering",
    "Charts and data visualisation": "empty series; one point; all zero; negative and very large values; "
    "outliers; labels that collide; colour-blind safe series; values announced to assistive technology",
    "Settings, usage and billing": "zero usage, exactly at the limit and over it; currencies and locales; "
    "very large numbers; a save that fails",
    "Decoration and motion": "reduced motion; window resized mid-animation; long text; both themes; "
    "no change in layout while animating",
}

# The kind of original each category is compared against. The originals
# themselves are named only in the private research repository.
REF_KIND = {
    "Foundations": "a primitive from an open-source web component library",
    "Gallery pages": "none: gallery pages are compositions, checked by C1 to C3 only",
    "Inputs and forms": "an accessible web form control and its documented keyboard model",
    "Navigation and layout": "a web navigation or layout primitive and its keyboard model",
    "Overlays and feedback": "a web overlay or feedback primitive (focus trap, dismissal, stacking)",
    "Data display and collections": "a web data-display block (table, list, tree, card)",
    "Conversation and messages": "a block from an open-source assistant interface kit",
    "Tools, approvals and safety": "a tool-call or approval block from an open-source assistant interface kit",
    "Agents and orchestration": "an agent dashboard block from an open-source assistant interface kit",
    "Planning and progress": "a plan, checklist or progress block from an open-source interface kit",
    "Observability and evaluation": "a trace, log or evaluation view from an open-source observability kit",
    "Charts and data visualisation": "an example from an open-source web charting library",
    "Settings, usage and billing": "a settings or usage block from an open-source dashboard kit",
    "Decoration and motion": "an effect from an open-source web motion library",
}

KEY_NAMES = r"enter|escape|tab|space|up|down|left|right|home|end|pageup|pagedown|backspace|delete|f2|f10"
KEY_RX = re.compile(r'"((?:(?:cmd|ctrl|alt|shift|secondary|super|fn)-)*(?:' + KEY_NAMES + r')|'
                    r'(?:(?:cmd|ctrl|alt|shift|secondary|super)-)+[a-z0-9/.,\[\]=-])"')

SIGNALS = {
    "interactions": [
        ("click", r"\.on_click\(|on_mouse_down\(MouseButton::Left|\.on_press\("),
        ("double click", r"click_count\s*[=>]=?\s*2|on_double_click"),
        ("right click / context menu", r"MouseButton::Right|context_menu"),
        ("drag", r"on_drag\(|on_drag_move|on_drop\(|drag_over|MouseMoveEvent.*pressed|dragging"),
        ("hover", r"\.on_hover\(|\.hover\(|group_hover|tooltip\("),
        ("scroll", r"on_scroll_wheel|ScrollHandle|overflow_y_scroll|scroll_to"),
        ("text entry", r"InputState|EntityInputHandler|InputEvent::Change"),
        ("file drop", r"ExternalPaths|FileDropEvent"),
        ("resize", r"Resizable|resize|ResizeEdge"),
        ("copy", r"write_to_clipboard|Clipboard"),
    ],
    "states": [
        ("disabled", r"disabled"), ("loading", r"loading|is_loading|pending"), ("error", r"\berror\b|Error|failed"),
        ("empty", r"\bEmpty\b|empty_state|\bempty\("), ("selected", r"selected"), ("checked", r"checked"),
        ("expanded/collapsed", r"expanded|collapsed|\bopen\b"), ("read-only", r"read_only|readonly"),
        ("invalid", r"invalid|validation"), ("streaming", r"stream"), ("done", r"\bDone\b|finished|complete"),
        ("cancelled", r"cancel"), ("indeterminate", r"indeterminate"),
    ],
    "motion": [
        ("animation", r"with_animation|Animation::new|AnimationExt"), ("timer", r"Timer::after|timer\("),
        ("hover fade", r"hover_fade"), ("spring/ease", r"ease_|spring|bezier"),
        ("reduced motion", r"reduce_motion|reduced_motion|prefers_reduced"),
        ("shimmer/pulse", r"pulsating|shimmer|pulse"),
    ],
}
FOCUS_RX = re.compile(r"track_focus|focus_handle|FocusHandle|tab_index|tab_stop")
PRESS_RX = re.compile(r"\.on_click\(|on_mouse_down\(|\.on_press\(")
POINT_RX = re.compile(r"\.pressable\(|cursor_pointer|PointingHand|\.grabbable\(")
HOVER_RX = re.compile(r"press_tint|hovered|tracked_hover|\.hover\(|group_hover|hover_fade")
HELD_RX = re.compile(r"press_tint|\.active\(|group_active|is_pressed|\bpressed\b|\bheld\b")
CONTROL_RX = re.compile(r"\b(Button|Checkbox|Radio|Switch|Toggle|Link|Tab|Select|Input)::new\(")


def title_and_description(path: Path) -> tuple[str, str]:
    text = path.read_text()
    t = re.search(r'fn title\(\)[^{]*\{\s*"((?:[^"\\]|\\.)*)"', text)
    d = re.search(r'fn description\(\)[^{]*\{\s*"((?:[^"\\]|\\.)*)"', text, re.S)
    return (t[1] if t else path.stem), (" ".join(d[1].split()) if d else "")


def slugify(name: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def sources_for(paths: list[Path]) -> list[Path]:
    out: list[Path] = []
    for p in paths:
        if p.with_suffix(".rs").is_file():
            out.append(p.with_suffix(".rs"))
        if p.is_dir():
            out += sorted(p.rglob("*.rs"))
    return out


def base_stories() -> list[dict]:
    """The gallery's own stories in gallery order, from gallery.rs."""
    order = re.findall(r"StoryContainer::panel::<(\w+)>", GALLERY.read_text())
    files = {}
    for f in STORIES.glob("*.rs"):
        for s in re.findall(r"pub struct (\w+Story)\b", f.read_text()):
            files[s] = f
    for d in STORIES.iterdir():
        if d.is_dir() and d.name not in ("extra", "screens"):
            for f in d.rglob("*.rs"):
                for s in re.findall(r"pub struct (\w+Story)\b", f.read_text()):
                    files.setdefault(s, f)
    rows = []
    for struct in order:
        f = files.get(struct)
        if f is None:
            continue
        title, desc = title_and_description(f)
        stem = f.stem.removesuffix("_story")
        if f.parent.name not in ("stories",):
            stem = f.parent.name.removesuffix("_story")
        names = BASE_SOURCES.get(stem, [stem])
        src = sources_for([COMPONENT / n for n in names] + [BASE / n for n in names])
        story = [f] + (sorted(f.with_suffix("").rglob("*.rs")) if f.with_suffix("").is_dir() else [])
        rows.append({"slug": "base-" + slugify(title), "layer": "component", "title": title, "summary": desc,
                     "src": src, "story": story})
    return rows


def extra_stories() -> list[dict]:
    rows = []
    for f in sorted(p for p in (STORIES / "extra").glob("*.rs") if p.stem != "mod"):
        title, desc = title_and_description(f)
        src = sources_for([EXTRA / f.stem])
        rows.append({"slug": f.stem.replace("_", "-"), "layer": "extra", "title": title, "summary": desc,
                     "src": src, "story": [f]})
    return rows


def references() -> dict[str, str]:
    out = {}
    for line in REFS.read_text().splitlines():
        m = re.match(r"^([a-z0-9-]+):\s*([a-z0-9-]+)\s*$", line)
        if m:
            out[m[1]] = m[2]
    return out


def baseline() -> dict[str, int]:
    out: dict[str, int] = {}
    for line in BASELINE.read_text().splitlines():
        m = re.match(r"^(\w+) (\d+) ([^:]+)::", line)
        if m:
            out[m[3]] = out.get(m[3], 0) + int(m[2])
    return out


def category(slug: str) -> str:
    if slug in OVERRIDES:
        return OVERRIDES[slug]
    bare = slug.removeprefix("base-")
    for name, rx in CATEGORIES:
        if re.search(rx, bare):
            return name
    return "Foundations"


def found(text: str, table: list[tuple[str, str]]) -> list[str]:
    return [name for name, rx in table if re.search(rx, text)]


def rel(p: Path) -> str:
    return str(p.relative_to(ROOT))


def row(item: dict, refs: dict[str, str], gaps: dict[str, int]) -> list[str]:
    slug = item["slug"]
    code = "\n".join(p.read_text() for p in item["src"])
    story = "\n".join(p.read_text() for p in item["story"])
    both = code + "\n" + story
    cat = category(slug)
    inter = found(both, SIGNALS["interactions"])
    states = ["rest", "hover", "pressed", "focus-visible"] + found(code or story, SIGNALS["states"])
    motion = found(both, SIGNALS["motion"])
    keys = sorted(set(KEY_RX.findall(both)))
    focusable = bool(FOCUS_RX.search(both)) or bool(CONTROL_RX.search(both))
    pressable = bool(PRESS_RX.search(both)) or bool(CONTROL_RX.search(both))
    if focusable and "tab" not in keys:
        keys = ["tab", "shift-tab"] + keys
    if pressable and focusable:
        for k in ("enter", "space"):
            if k not in keys:
                keys.append(k)

    # Cursor, hover and pressed: the rule from docs/design-language.md, checked per source file.
    owed = sum(n for f, n in gaps.items() if any(rel(p).endswith(f) for p in item["src"]))
    points = bool(POINT_RX.search(both)) or bool(CONTROL_RX.search(both))
    controls = bool(CONTROL_RX.search(both))
    hovers = bool(HOVER_RX.search(both)) or controls
    held = bool(HELD_RX.search(both)) or controls
    if not pressable:
        if "hover" in inter or "drag" in inter:
            cursor = ("hover only: arrow cursor unless it can be pressed; the hovered part must show a visible "
                      "highlight" + ("" if hovers else " (none found in source: verify on screen)"))
        else:
            cursor = "n/a: nothing to press; arrow cursor, no hover"
    else:
        parts = ["pointing hand via pressable()" if points else "GAP: no pointing hand found in source",
                 "hover state" if hovers else "GAP: no hover style found in source",
                 "pressed state" if held else "GAP: no pressed style found in source"]
        if owed:
            parts.append(f"{owed} press handler(s) still listed in the cursor-rule baseline")
        parts.append("disabled shows the arrow and no wash")
        cursor = "; ".join(parts)

    script = SCRIPTS / f"{slug}.yaml"
    specs = sorted(p.stem for p in SPECS.glob(f"{slug}*.yaml") if p.stem == slug or p.stem.startswith(slug + "-"))
    ref = refs.get(slug, "")
    proposed = "" if ref else slug.removeprefix("base-")
    plan = ["C1 both themes at 360/960/1440", "C2 nothing past the window edge", "C3 no colour literals"]
    if inter:
        plan.append("C4 one script step per behaviour: " + ", ".join(inter))
    plan.append("C5 states: " + ", ".join(s for s in states[4:] or ["rest only"]))
    if focusable:
        plan.append("C6 tab path forward and back; " + ", ".join(k for k in keys if k not in ("tab", "shift-tab")))
    else:
        plan.append("C6 not a tab stop; check it is skipped")
    plan.append("C7 " + EDGES[cat].split(";")[0])
    plan.append("C8 comes to rest" + (" after " + ", ".join(motion) if motion else ""))
    plan.append("C9 role and name on every control")
    plan.append("C10 redraw cost vs empty window")
    plan.append("C11 code health")
    if pressable:
        plan.append("cursor: hover each target, read the cursor, screenshot hover and held press")
    if specs:
        plan.append("parity: run " + ", ".join(specs))
    elif ref:
        plan.append(f"parity: scaffold.py drafts a spec against {ref}")
    else:
        plan.append(f"parity: add {proposed} to the harness and references.yaml, then scaffold a spec")
    return [
        slug, cat, item["layer"], item["title"], item["summary"] or "-",
        " ".join(rel(p) for p in item["src"][:4]) + (" …" if len(item["src"]) > 4 else "") or "-",
        rel(item["story"][0]),
        ref or proposed, "mapped" if ref else "proposed",
        ", ".join(inter) or "none (static)",
        ", ".join(states),
        ", ".join(keys) or "none",
        ", ".join(motion) or "none",
        EDGES[cat],
        cursor,
        "yes" if script.exists() else "to write",
        ", ".join(specs) or "-",
        "; ".join(plan),
    ]


HEADER = ["slug", "category", "layer", "title", "summary", "sources", "story", "reference", "reference_status",
          "interactions", "states", "keyboard", "motion", "edge_cases", "cursor_hover_pressed", "qa_script",
          "parity_specs", "qa_plan"]


REF_HEAD = """<!-- Copyright 2026 Anud Inc. SPDX-License-Identifier: GPL-3.0-or-later -->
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

"""


def build_references(text: str) -> str:
    rows = [line.split("\t") for line in text.splitlines()[1:]]
    out = [REF_HEAD]
    mapped = sum(1 for r in rows if r[8] == "mapped")
    out.append(f"{len(rows)} components: {mapped} mapped, {len(rows) - mapped} proposed.\n\n")
    for cat in sorted({r[1] for r in rows}):
        group = [r for r in rows if r[1] == cat]
        out.append(f"## {cat} ({len(group)})\n\nOriginal: {REF_KIND[cat]}.\n\n")
        out.append("| Component | Title | Harness reference | Status |\n| --- | --- | --- | --- |\n")
        for r in group:
            out.append(f"| `{r[0]}` | {r[3]} | `{r[7]}` | {r[8]} |\n")
        out.append("\n")
    return "".join(out).rstrip("\n") + "\n"


def build() -> str:
    refs, gaps = references(), baseline()
    items = base_stories() + extra_stories()
    lines = ["\t".join(HEADER)]
    seen = set()
    for item in items:
        if item["slug"] in seen:
            continue
        seen.add(item["slug"])
        cells = [c.replace("\t", " ").replace("\n", " ") for c in row(item, refs, gaps)]
        lines.append("\t".join(cells))
    return "\n".join(lines) + "\n"


def main() -> int:
    text = build()
    refs = build_references(text)
    if "--check" in sys.argv:
        for path, want in ((OUT, text), (REF_OUT, refs)):
            if not path.exists() or path.read_text() != want:
                print(f"{rel(path)} is out of date; run qa/research/gen_features.py", file=sys.stderr)
                return 1
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text)
    REF_OUT.write_text(refs)
    rows = text.count("\n") - 1
    counts: dict[str, int] = {}
    for line in text.splitlines()[1:]:
        c = line.split("\t")[1]
        counts[c] = counts.get(c, 0) + 1
    print(f"{rows} components")
    for c, n in sorted(counts.items(), key=lambda kv: -kv[1]):
        print(f"{n:4d}  {c}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
