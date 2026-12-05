# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Reads which pointer cursor the screen shows, for the interaction check (C12).

Usage:
  cursor_probe.py read                 -> {"cursor": <kind>, "raw": <platform detail>}
  cursor_probe.py read --at X Y        -> move the real pointer to screen point (X, Y) first

Kinds are the same words on every platform: arrow, pointing_hand, ibeam,
resize_lr, resize_ud, resize_all, open_hand, closed_hand, not_allowed,
crosshair, wait. A cursor the probe cannot name comes back as
"other:<fingerprint>", so a caller can still tell it apart from the arrow it
read over an empty part of the window; "unknown" means nothing could be read.

- Linux: the X server's current cursor through XFixes (needs DISPLAY). The
  pointer is moved by the driver with xdotool, so `--at` is not needed there.
- macOS: the system cursor through AppKit. `--at` warps the pointer and posts a
  mouse move, only when QA_CURSOR_POINTER=1 (set on the CI Macs, never on a
  person's machine).
- Windows: GetCursorInfo, compared with the shared system cursors. `--at` moves
  the pointer, under the same QA_CURSOR_POINTER=1 rule.
"""
from __future__ import annotations

import ctypes
import hashlib
import json
import os
import sys

KINDS = ("arrow", "pointing_hand", "ibeam", "resize_lr", "resize_ud", "resize_all", "open_hand",
         "closed_hand", "not_allowed", "crosshair", "wait")

# X cursor names (CSS names from cursor themes, then the core cursor font's) to kinds.
X_NAMES = {
    "default": "arrow", "left_ptr": "arrow", "arrow": "arrow", "top_left_arrow": "arrow",
    "pointer": "pointing_hand", "hand": "pointing_hand", "hand1": "pointing_hand", "hand2": "pointing_hand",
    "pointing_hand": "pointing_hand",
    "text": "ibeam", "xterm": "ibeam", "ibeam": "ibeam", "vertical-text": "ibeam",
    "col-resize": "resize_lr", "ew-resize": "resize_lr", "e-resize": "resize_lr", "w-resize": "resize_lr",
    "sb_h_double_arrow": "resize_lr", "h_double_arrow": "resize_lr", "size_hor": "resize_lr",
    "row-resize": "resize_ud", "ns-resize": "resize_ud", "n-resize": "resize_ud", "s-resize": "resize_ud",
    "sb_v_double_arrow": "resize_ud", "v_double_arrow": "resize_ud", "size_ver": "resize_ud",
    "move": "resize_all", "all-scroll": "resize_all", "fleur": "resize_all", "size_all": "resize_all",
    "grab": "open_hand", "openhand": "open_hand", "open_hand": "open_hand",
    "grabbing": "closed_hand", "closedhand": "closed_hand", "closed_hand": "closed_hand",
    "not-allowed": "not_allowed", "no-drop": "not_allowed", "crossed_circle": "not_allowed",
    "forbidden": "not_allowed", "circle": "not_allowed",
    "crosshair": "crosshair", "cross": "crosshair", "tcross": "crosshair",
    "wait": "wait", "watch": "wait", "progress": "wait", "left_ptr_watch": "wait",
}

# Windows system cursor ids (IDC_*) to kinds.
WIN_IDS = {32512: "arrow", 32649: "pointing_hand", 32513: "ibeam", 32644: "resize_lr", 32645: "resize_ud",
           32646: "resize_all", 32648: "not_allowed", 32515: "crosshair", 32514: "wait", 32650: "wait"}

# AppKit cursor constructors to kinds.
MAC_CURSORS = {"arrowCursor": "arrow", "pointingHandCursor": "pointing_hand", "IBeamCursor": "ibeam",
               "resizeLeftRightCursor": "resize_lr", "resizeUpDownCursor": "resize_ud",
               "openHandCursor": "open_hand", "closedHandCursor": "closed_hand",
               "operationNotAllowedCursor": "not_allowed", "crosshairCursor": "crosshair",
               "IBeamCursorForVerticalLayout": "ibeam"}


def kind_for_x_name(name: str) -> str | None:
    return X_NAMES.get((name or "").strip().lower())


def fingerprint(data: bytes) -> str:
    return "other:" + hashlib.sha256(data).hexdigest()[:12]


def pointer_allowed() -> bool:
    return os.environ.get("QA_CURSOR_POINTER") == "1"


# ---------------------------------------------------------------- Linux


class XFixesCursorImage(ctypes.Structure):
    _fields_ = [("x", ctypes.c_short), ("y", ctypes.c_short), ("width", ctypes.c_ushort),
                ("height", ctypes.c_ushort), ("xhot", ctypes.c_ushort), ("yhot", ctypes.c_ushort),
                ("cursor_serial", ctypes.c_ulong), ("pixels", ctypes.POINTER(ctypes.c_ulong)),
                ("atom", ctypes.c_ulong), ("name", ctypes.c_char_p)]


def read_x11() -> dict:
    try:
        x11 = ctypes.CDLL("libX11.so.6")
        xf = ctypes.CDLL("libXfixes.so.3")
    except OSError as err:
        return {"cursor": "unknown", "raw": f"no XFixes: {err}"}
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    x11.XFree.argtypes = [ctypes.c_void_p]
    xf.XFixesGetCursorImage.restype = ctypes.POINTER(XFixesCursorImage)
    xf.XFixesGetCursorImage.argtypes = [ctypes.c_void_p]
    dpy = x11.XOpenDisplay(None)
    if not dpy:
        return {"cursor": "unknown", "raw": "cannot open the X display"}
    try:
        img = xf.XFixesGetCursorImage(dpy)
        if not img:
            return {"cursor": "unknown", "raw": "XFixes returned no cursor"}
        c = img.contents
        name = (c.name or b"").decode("utf-8", "replace")
        n = int(c.width) * int(c.height)
        pixels = ctypes.string_at(c.pixels, n * ctypes.sizeof(ctypes.c_ulong)) if n else b""
        kind = kind_for_x_name(name) or fingerprint(pixels + bytes([c.xhot & 255, c.yhot & 255]))
        x11.XFree(img)
        return {"cursor": kind, "raw": name or f"{c.width}x{c.height} hot {c.xhot},{c.yhot}"}
    finally:
        x11.XCloseDisplay(dpy)


# ---------------------------------------------------------------- macOS


def read_mac(at: tuple[float, float] | None) -> dict:
    import AppKit  # pyobjc
    if at is not None:
        if not pointer_allowed():
            return {"cursor": "unknown", "raw": "moving the pointer needs QA_CURSOR_POINTER=1"}
        import time

        import Quartz
        Quartz.CGWarpMouseCursorPosition(at)
        ev = Quartz.CGEventCreateMouseEvent(None, Quartz.kCGEventMouseMoved, at, Quartz.kCGMouseButtonLeft)
        Quartz.CGEventPost(Quartz.kCGHIDEventTap, ev)
        time.sleep(0.15)
    cur = AppKit.NSCursor.currentSystemCursor()
    if cur is None:
        return {"cursor": "unknown", "raw": "no system cursor"}
    data = bytes(cur.image().TIFFRepresentation() or b"")
    hot = cur.hotSpot()
    for ctor, kind in MAC_CURSORS.items():
        ref = getattr(AppKit.NSCursor, ctor, None)
        if ref is None:
            continue
        r = ref()
        if bytes(r.image().TIFFRepresentation() or b"") == data and tuple(r.hotSpot()) == tuple(hot):
            return {"cursor": kind, "raw": ctor}
    return {"cursor": fingerprint(data), "raw": f"hot {hot.x:g},{hot.y:g}"}


# ---------------------------------------------------------------- Windows


class CURSORINFO(ctypes.Structure):
    _fields_ = [("cbSize", ctypes.c_uint32), ("flags", ctypes.c_uint32), ("hCursor", ctypes.c_void_p),
                ("ptScreenPos", ctypes.c_long * 2)]


def read_windows(at: tuple[float, float] | None) -> dict:
    user32 = ctypes.windll.user32
    user32.LoadCursorW.restype = ctypes.c_void_p
    user32.LoadCursorW.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    if at is not None:
        if not pointer_allowed():
            return {"cursor": "unknown", "raw": "moving the pointer needs QA_CURSOR_POINTER=1"}
        import time
        user32.SetCursorPos(int(at[0]), int(at[1]))
        time.sleep(0.15)
    info = CURSORINFO()
    info.cbSize = ctypes.sizeof(CURSORINFO)
    if not user32.GetCursorInfo(ctypes.byref(info)) or not info.hCursor:
        return {"cursor": "unknown", "raw": "GetCursorInfo failed or the cursor is hidden"}
    for idc, kind in WIN_IDS.items():
        if user32.LoadCursorW(None, ctypes.c_void_p(idc)) == info.hCursor:
            return {"cursor": kind, "raw": f"IDC {idc}"}
    return {"cursor": "other:" + format(info.hCursor, "x"), "raw": "not a system cursor"}


def read(at: tuple[float, float] | None = None) -> dict:
    try:
        if sys.platform == "darwin":
            return read_mac(at)
        if sys.platform == "win32":
            return read_windows(at)
        return read_x11()
    except Exception as err:  # noqa: BLE001 (a probe failure is a reading of "unknown", not a crash)
        return {"cursor": "unknown", "raw": f"{type(err).__name__}: {err}"}


def main(argv: list[str]) -> int:
    if len(argv) < 2 or argv[1] != "read":
        print(__doc__, file=sys.stderr)
        return 2
    at = None
    if len(argv) >= 5 and argv[2] == "--at":
        at = (float(argv[3]), float(argv[4]))
    print(json.dumps(read(at)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
