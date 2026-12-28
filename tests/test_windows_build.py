# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
"""Mistakes that the build accepts without a word."""
import re
from pathlib import Path

TAURI = Path(__file__).resolve().parent.parent / "src-tauri"


def test_release_build_has_no_console_window():
    main = (TAURI / "src" / "main.rs").read_text("utf-8")
    assert '#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]' in main


def test_installer_hooks_exist_in_tauri():
    # Tauri ignores a hook with an unknown name.
    known = {f"NSIS_HOOK_{when}{what}" for when in ("PRE", "POST") for what in ("INSTALL", "UNINSTALL")}
    hooks = (TAURI / "installer-hooks.nsh").read_text("utf-8")
    used = set(re.findall(r"^!macro (NSIS_HOOK_\w+)", hooks, re.M))
    assert used and used <= known


def test_installer_functions_do_not_use_late_defines():
    # Tauri includes the hooks before its own !define lines: a function would get the raw text.
    hooks = (TAURI / "installer-hooks.nsh").read_text("utf-8")
    macros = dict(re.findall(r"^!macro (\w+)[^\n]*\n(.*?)^!macroend", hooks, re.M | re.S))
    functions = re.findall(r"^Function .*?^FunctionEnd", hooks, re.M | re.S)
    assert functions
    for body in functions:
        for name in re.findall(r"!insertmacro (\w+)", body):
            body += macros[name]
        assert not re.search(r"\$\{(PRODUCTNAME|MAINBINARYNAME|UNINSTKEY)\}", body)
