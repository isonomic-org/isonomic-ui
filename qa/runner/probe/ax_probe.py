# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""macOS counterpart of atspi_probe.py: reads the QA gallery's accessibility tree
through the system accessibility API and finds its window for screen capture.

Usage (needs pyobjc, and the Accessibility permission for the process that runs it):
  ax_probe.py tree <pid>              -> JSON list of nodes, same fields as atspi_probe.py
  ax_probe.py window <pid>            -> {"id": <window number>, "x", "y", "w", "h"}
  ax_probe.py action <pid> <id|label> [action-name]

Node boxes are in points, relative to the window's content area, like the
Linux probe's. Roles use the Linux probe's names where one fits, so specs and
the parity matcher see the same words on both platforms.
"""
import json
import sys

# AX role (and subrole) to the role names the Linux probe reports.
ROLES = {
    "AXApplication": "application",
    "AXWindow": "frame",
    "AXButton": "push button",
    "AXCheckBox": "check box",
    "AXRadioButton": "radio button",
    "AXSwitch": "toggle button",
    "AXToggle": "toggle button",
    "AXLink": "link",
    "AXList": "list box",
    "AXOutline": "tree",
    "AXRow": "list item",
    "AXOutlineRow": "tree item",
    "AXCell": "table cell",
    "AXTable": "table",
    "AXGroup": "panel",
    "AXStaticText": "label",
    "AXTextField": "entry",
    "AXTextArea": "text",
    "AXSearchField": "entry",
    "AXSecureTextField": "password text",
    "AXComboBox": "combo box",
    "AXPopUpButton": "combo box",
    "AXMenu": "menu",
    "AXMenuItem": "menu item",
    "AXMenuButton": "push button",
    "AXSlider": "slider",
    "AXIncrementor": "spin button",
    "AXProgressIndicator": "progress bar",
    "AXTabGroup": "page tab list",
    "AXRadioGroup": "page tab list",
    "AXTab": "page tab",
    "AXToolbar": "tool bar",
    "AXImage": "image",
    "AXScrollArea": "scroll pane",
    "AXSheet": "dialog",
    "AXDialog": "dialog",
    "AXHeading": "heading",
    "AXSplitter": "separator",
    "AXUnknown": "unknown",
}
SUBROLES = {
    "AXTabButton": "page tab",
    "AXSwitch": "toggle button",
    "AXToggle": "toggle button",
    "AXSearchField": "entry",
    "AXSecureTextField": "password text",
    "AXDialog": "dialog",
    "AXOutlineRow": "tree item",
}
# AX boolean attributes reported as states, under the Linux probe's names.
STATES = {
    "AXFocused": "focused",
    "AXEnabled": "enabled",
    "AXSelected": "selected",
    "AXExpanded": "expanded",
    "AXRequired": "required",
}


def role_name(role: str | None, subrole: str | None) -> str:
    if subrole in SUBROLES:
        return SUBROLES[subrole]
    if role in ROLES:
        return ROLES[role]
    return (role or "unknown").removeprefix("AX").lower()


class AX:
    """Thin wrapper over the accessibility calls, so the walk logic can be tested
    with a fake on any platform."""

    def __init__(self):
        import ApplicationServices as A  # noqa: N812 (pyobjc)
        self.A = A

    def trusted(self) -> bool:
        return bool(self.A.AXIsProcessTrusted())

    def app(self, pid: int):
        el = self.A.AXUIElementCreateApplication(pid)
        # Ask the app to build its tree, the way an assistive client does.
        for attr in ("AXManualAccessibility", "AXEnhancedUserInterface"):
            self.A.AXUIElementSetAttributeValue(el, attr, True)
        return el

    def get(self, el, attr):
        err, value = self.A.AXUIElementCopyAttributeValue(el, attr, None)
        return None if err else value

    def point(self, el, attr):
        v = self.get(el, attr)
        if v is None:
            return None
        ok, p = self.A.AXValueGetValue(v, self.A.kAXValueCGPointType, None)
        return (p.x, p.y) if ok else None

    def size(self, el, attr):
        v = self.get(el, attr)
        if v is None:
            return None
        ok, s = self.A.AXValueGetValue(v, self.A.kAXValueCGSizeType, None)
        return (s.width, s.height) if ok else None

    def actions(self, el) -> list[str]:
        err, names = self.A.AXUIElementCopyActionNames(el, None)
        return list(names or []) if not err else []

    def perform(self, el, action: str) -> bool:
        return self.A.AXUIElementPerformAction(el, action) == 0


def text_of(ax, el) -> str:
    for attr in ("AXTitle", "AXDescription", "AXLabel"):
        v = ax.get(el, attr)
        if v:
            return str(v)
    v = ax.get(el, "AXValue")
    return str(v) if isinstance(v, str) else ""


def node(ax, el, depth: int, origin: tuple[float, float]) -> dict:
    role, sub = ax.get(el, "AXRole"), ax.get(el, "AXSubrole")
    pos, size = ax.point(el, "AXPosition"), ax.size(el, "AXSize")
    x, y, w, h = 0, 0, 0, 0
    if pos and size:
        x, y = round(pos[0] - origin[0]), round(pos[1] - origin[1])
        w, h = round(size[0]), round(size[1])
    states = [name for attr, name in STATES.items() if ax.get(el, attr)]
    value = ax.get(el, "AXValue")
    if role in ("AXCheckBox", "AXRadioButton", "AXSwitch") and value in (1, True):
        states.append("checked")
    if ax.get(el, "AXEnabled") is not False and role not in ("AXStaticText", "AXGroup", "AXApplication", "AXWindow"):
        states.append("focusable")
    ident = ax.get(el, "AXIdentifier") or ""
    return {
        "id": str(ident),
        "role": role_name(role, sub),
        "ax_role": role or "",
        "name": text_of(ax, el),
        "description": str(ax.get(el, "AXHelp") or ""),
        "x": x, "y": y, "w": w, "h": h,
        "states": states,
        "actions": ax.actions(el),
        "attrs": {"subrole": str(sub)} if sub else {},
        "depth": depth,
    }


def content_origin(ax, app) -> tuple[float, float]:
    """Top left of the main window's content area, in screen points: the
    window's frame minus its title bar (the gap between frame and content)."""
    wins = ax.get(app, "AXWindows") or []
    if not wins:
        return 0.0, 0.0
    win = wins[0]
    pos, size = ax.point(win, "AXPosition") or (0, 0), ax.size(win, "AXSize") or (0, 0)
    # The content area is the window's only direct child that fills its width.
    for child in ax.get(win, "AXChildren") or []:
        cp, cs = ax.point(child, "AXPosition"), ax.size(child, "AXSize")
        if cp and cs and abs(cs[0] - size[0]) < 2 and cs[1] < size[1]:
            return cp
    return pos


def walk(ax, el, depth: int, origin, out: list, seen: set):
    if id(el) in seen or depth > 64:
        return
    seen.add(id(el))
    out.append(node(ax, el, depth, origin))
    for child in ax.get(el, "AXChildren") or []:
        walk(ax, child, depth + 1, origin, out, seen)


def tree(ax, pid: int) -> list[dict]:
    app = ax.app(pid)
    origin = content_origin(ax, app)
    out: list[dict] = []
    walk(ax, app, 0, origin, out, set())
    if out:
        out[0]["name"] = out[0]["name"] or "qa-gallery"
    return out


def window(pid: int) -> dict | None:
    """The gallery's on-screen window: its number (for screencapture -l) and bounds."""
    import Quartz
    infos = Quartz.CGWindowListCopyWindowInfo(Quartz.kCGWindowListOptionOnScreenOnly, Quartz.kCGNullWindowID)
    best = None
    for info in infos or []:
        if int(info.get("kCGWindowOwnerPID", -1)) != pid or int(info.get("kCGWindowLayer", 1)) != 0:
            continue
        b = info.get("kCGWindowBounds") or {}
        cand = {"id": int(info["kCGWindowNumber"]), "x": b.get("X", 0), "y": b.get("Y", 0),
                "w": b.get("Width", 0), "h": b.get("Height", 0)}
        if best is None or cand["w"] * cand["h"] > best["w"] * best["h"]:
            best = cand
    return best


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print(__doc__, file=sys.stderr)
        return 2
    cmd, pid = argv[1], int(argv[2])
    if cmd == "window":
        print(json.dumps(window(pid)))
        return 0
    ax = AX()
    if not ax.trusted():
        print(json.dumps({"error": "this process lacks the Accessibility permission "
                                   "(System Settings, Privacy and Security, Accessibility)"}))
        return 1
    if cmd == "tree":
        print(json.dumps(tree(ax, pid)))
        return 0
    if cmd == "action":
        target, want = argv[3], (argv[4] if len(argv) > 4 else None)
        app = ax.app(pid)
        origin = content_origin(ax, app)
        stack = [(app, 0)]
        while stack:
            el, depth = stack.pop()
            n = node(ax, el, depth, origin)
            if target in (n["id"], n["name"]):
                for a in n["actions"]:
                    if want is None or a == want or a == f"AX{want.title()}":
                        ok = ax.perform(el, a)
                        print(json.dumps({"ok": ok, "node": n}))
                        return 0 if ok else 1
            stack.extend((c, depth + 1) for c in (ax.get(el, "AXChildren") or []))
        print(json.dumps({"ok": False, "error": f"no node {target!r} with action {want!r}"}))
        return 1
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
