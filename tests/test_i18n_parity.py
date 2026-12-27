# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
"""Every visible UI string must exist in French and English."""
import re
from pathlib import Path

UI = Path(__file__).resolve().parent.parent / "ui"
LANGS = ("fr", "en")


def dict_keys(source, name, indent):
    """Keys of each language block of `const <name> = { fr: {...}, en: {...} }`.

    The dictionaries are plain object literals formatted one key per line, so a
    key is an identifier at the block's indentation followed by a colon.
    """
    source = source.replace("\r\n", "\n")
    body = re.search(rf"const {name} = \{{\n(.*?)\n{indent[:-2]}\}};", source, re.S)
    assert body, f"{name} not found"
    blocks = {}
    for lang in LANGS:
        block = re.search(
            rf"^{indent}{lang}: \{{\n(.*?)\n{indent}\}},", body.group(1), re.S | re.M
        )
        assert block, f"{name}.{lang} not found"
        blocks[lang] = set(re.findall(rf"^{indent}  (\w+):", block.group(1), re.M))
    return blocks


def assert_same_keys(blocks, label):
    only_fr = sorted(blocks["fr"] - blocks["en"])
    only_en = sorted(blocks["en"] - blocks["fr"])
    assert not only_fr and not only_en, f"{label}: fr only {only_fr}, en only {only_en}"


def test_app_dictionary_has_same_keys():
    assert_same_keys(dict_keys((UI / "i18n.js").read_text("utf-8"), "DICT", "  "), "i18n.js")


def test_crypto_dictionaries_have_same_keys():
    source = (UI / "support-crypto.js").read_text("utf-8")
    assert_same_keys(dict_keys(source, "I18N", "    "), "support-crypto.js I18N")
    assert_same_keys(dict_keys(source, "NOTE_LABELS", "    "), "support-crypto.js NOTE_LABELS")


def test_used_keys_exist_in_both_languages():
    keys = dict_keys((UI / "i18n.js").read_text("utf-8"), "DICT", "  ")
    html = (UI / "index.html").read_text("utf-8")
    used = set(re.findall(r'data-i18n(?:-aria|-placeholder|-title)?="(\w+)"', html))
    for name in ("app.js", "tools-ui.js"):
        used |= set(re.findall(r'\bt\("(\w+)"', (UI / name).read_text("utf-8")))
    # Reports of the tools, and errors sent by the app, are translated from their key.
    used |= set(re.findall(r'\bkey: "(\w+)"', (UI / "tools-ui.js").read_text("utf-8")))
    used |= set(re.findall(r'\bproblem\("(\w+)"', (UI / "tools.js").read_text("utf-8")))
    for path in [*UI.parent.glob("src-tauri/src/*.rs"), *UI.parent.glob("crates/*/src/*.rs")]:
        used |= set(re.findall(r'"(err_\w+)', path.read_text("utf-8")))
    for lang in LANGS:
        missing = sorted(used - keys[lang])
        assert not missing, f"keys used but missing in {lang}: {missing}"


def test_crypto_notes_have_labels():
    source = (UI / "support-crypto.js").read_text("utf-8")
    labels = dict_keys(source, "NOTE_LABELS", "    ")
    notes = set(re.findall(r'note: "(\w+)"', source))
    for lang in LANGS:
        assert notes <= labels[lang], f"notes without a {lang} label: {sorted(notes - labels[lang])}"


def test_legal_documents_exist_in_both_languages():
    for doc in ("terms", "privacy", "mentions", "notices"):
        for lang in LANGS:
            assert (UI / "legal" / f"{doc}.{lang}.md").is_file(), f"missing legal/{doc}.{lang}.md"
