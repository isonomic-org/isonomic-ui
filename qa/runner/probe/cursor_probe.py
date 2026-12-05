#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""The pointer's current cursor on the X server, as JSON.

  python3 cursor_probe.py        ->  {"serial": 12, "w": 24, "h": 24, "xhot": 6, "yhot": 1, "hash": "...", "name": ""}

Reads the cursor the server is showing (the X fixes extension), so it reports
what a person would see under the pointer: the shape the window under it set,
not what the program meant to set. Two shapes are told apart by `hash`, a
digest of the cursor's pixels; `name` is only filled in when the program named
its cursor. Prints `null` when there is no display or no extension.
"""
from __future__ import annotations

import ctypes
import ctypes.util
import hashlib
import json
import os
import sys


class _CursorImage(ctypes.Structure):
    _fields_ = [("x", ctypes.c_short), ("y", ctypes.c_short), ("width", ctypes.c_ushort),
                ("height", ctypes.c_ushort), ("xhot", ctypes.c_ushort), ("yhot", ctypes.c_ushort),
                ("cursor_serial", ctypes.c_ulong), ("pixels", ctypes.POINTER(ctypes.c_ulong)),
                ("atom", ctypes.c_ulong), ("name", ctypes.c_char_p)]


def _libs():
    x11 = ctypes.util.find_library("X11")
    xfixes = ctypes.util.find_library("Xfixes")
    if not x11 or not xfixes:
        return None, None
    return ctypes.CDLL(x11), ctypes.CDLL(xfixes)


def current(display: str | None = None) -> dict | None:
    x11, xfixes = _libs()
    if x11 is None:
        return None
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    x11.XFree.argtypes = [ctypes.c_void_p]
    xfixes.XFixesGetCursorImage.restype = ctypes.POINTER(_CursorImage)
    xfixes.XFixesGetCursorImage.argtypes = [ctypes.c_void_p]
    name = (display or os.environ.get("DISPLAY") or "").encode() or None
    dpy = x11.XOpenDisplay(name)
    if not dpy:
        return None
    try:
        img = xfixes.XFixesGetCursorImage(dpy)
        if not img:
            return None
        c = img.contents
        n = c.width * c.height
        # Each pixel is one ARGB value in the low 32 bits of a long.
        pixels = bytes(b for i in range(n) for b in (c.pixels[i] & 0xFFFFFFFF).to_bytes(4, "little"))
        out = {"serial": c.cursor_serial, "w": c.width, "h": c.height, "xhot": c.xhot, "yhot": c.yhot,
               "hash": hashlib.sha1(pixels).hexdigest()[:16], "name": (c.name or b"").decode("utf-8", "replace")}
        x11.XFree(img)
        return out
    finally:
        x11.XCloseDisplay(dpy)


if __name__ == "__main__":
    print(json.dumps(current(sys.argv[1] if len(sys.argv) > 1 else None)))
