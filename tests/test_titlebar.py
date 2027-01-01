# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
"""Title bar: app name then its version, no MX logo, no publisher name."""
import re
from pathlib import Path

UI = Path(__file__).resolve().parent.parent / "ui"


def test_title_bar_shows_name_and_version_slot():
    html = (UI / "index.html").read_text("utf-8")
    bar = re.search(r'<header class="tool-titlebar".*?</header>', html, re.S).group(0)
    assert re.search(r'>PC Command \| Dev<span class="hub-tool-version" id="hubVersion"[^>]*></span>', bar)
    assert "Mr-Aurevo-X" not in bar and not re.search(r"\bMX\b", bar)
    app = (UI / "app.js").read_text("utf-8")
    assert 'call("get_app_version")' in app and 'getElementById("hubVersion")' in app
