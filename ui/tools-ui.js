/**
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (C) 2026 Mr-Aurevo-X
 * The "Tools" tab: screens for the functions of tools.js, plus the snippets kept by the app.
 * Uses the helpers of app.js (call, tag, clear, setMessage, askConfirm, copyText).
 */
const MAX_FILE_BYTES = 5 * 1024 * 1024;
const MAX_DIFF_ROWS = 4000;
const DIFF_CONTEXT = 3;

const toolState = {
  reports: {}, // tool -> { kind, items: [{ key, vars }] }, kept to follow a language change
  diffRows: null,
  snippets: [],
  selected: "",
  saved: { name: "", tags: "", text: "" },
};

const $ = (selector) => document.querySelector(selector);

function report(tool, kind, items) {
  toolState.reports[tool] = { kind, items };
  renderReport(tool);
}

function renderReport(tool) {
  const node = $(`#${tool}Report`);
  const current = toolState.reports[tool];
  if (!node) {
    return;
  }
  clear(node);
  node.className = `tool-report ${current?.kind || ""}`;
  for (const item of current?.items || []) {
    node.append(tag("div", "", t(item.key, item.vars)));
  }
}

/** Replaces the whole text while keeping Ctrl+Z, except on very large texts. */
function replaceText(area, text) {
  if (area.value.replace(/\r\n/g, "\n") === text) {
    return;
  }
  area.focus();
  area.select();
  if (text.length > 200000 || !text || !document.execCommand("insertText", false, text)) {
    area.value = text;
  }
  area.setSelectionRange(0, 0);
  area.scrollTop = 0;
}

async function readTextFile(file) {
  if (file.size > MAX_FILE_BYTES) {
    setMessage(t("fileTooBig", { name: file.name }), "error");
    return null;
  }
  const bytes = new Uint8Array(await file.arrayBuffer());
  let encoding = "utf-8";
  if (bytes[0] === 0xff && bytes[1] === 0xfe) {
    encoding = "utf-16le";
  } else if (bytes[0] === 0xfe && bytes[1] === 0xff) {
    encoding = "utf-16be";
  } else if (bytes.includes(0)) {
    setMessage(t("fileBinary", { name: file.name }), "error");
    return null;
  } else {
    try {
      return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    } catch {
      encoding = "windows-1252";
    }
  }
  return new TextDecoder(encoding).decode(bytes);
}

/** Buttons with data-open="<textarea id>" fill that text area from a chosen file. */
function wireFileButtons() {
  document.querySelectorAll("[data-open]").forEach((button) => {
    const input = document.createElement("input");
    input.type = "file";
    input.hidden = true;
    button.after(input);
    button.addEventListener("click", () => input.click());
    input.addEventListener("change", async () => {
      const file = input.files[0];
      input.value = "";
      const text = file ? await readTextFile(file) : null;
      if (text !== null) {
        const area = document.getElementById(button.dataset.open);
        area.value = text;
        area.scrollTop = 0;
        area.dispatchEvent(new Event("input"));
      }
    });
  });
  document.querySelectorAll("[data-copy]").forEach((button) => {
    button.addEventListener("click", async () => {
      await copyText(document.getElementById(button.dataset.copy).value);
      setMessage(t("textCopied"), "ok");
    });
  });
}

// ---------- diff

function compareTexts() {
  const rows = DevTools.diffLines($("#diffLeft").value, $("#diffRight").value, {
    ignoreSpace: $("#diffIgnoreSpace").checked,
  });
  toolState.diffRows = rows;
  const count = (type) => rows.filter((row) => row.type === type).length;
  const changed = count("change");
  const added = count("add");
  const removed = count("del");
  if (changed + added + removed === 0) {
    report("diff", "ok", [{ key: "diffSame" }]);
  } else {
    report("diff", "", [{ key: "diffSummary", vars: { changed, added, removed } }]);
  }
  renderDiff();
}

function renderDiff() {
  const box = $("#diffResult");
  clear(box);
  const rows = toolState.diffRows;
  if (!rows || rows.every((row) => row.type === "same")) {
    return;
  }
  const near = new Uint8Array(rows.length);
  rows.forEach((row, i) => {
    if (row.type !== "same") {
      near.fill(1, Math.max(0, i - DIFF_CONTEXT), i + DIFF_CONTEXT + 1);
    }
  });
  const table = tag("table", "diff-table");
  let shown = 0;
  for (let i = 0; i < rows.length; i += 1) {
    if (shown >= MAX_DIFF_ROWS) {
      table.append(diffNote(t("diffCut", { n: MAX_DIFF_ROWS })));
      break;
    }
    if (!near[i]) {
      let end = i;
      while (end < rows.length && !near[end]) {
        end += 1;
      }
      table.append(diffNote(t("diffHidden", { n: end - i })));
      i = end - 1;
      continue;
    }
    const row = rows[i];
    const line = tag("tr", `diff-${row.type}`);
    line.append(
      tag("td", "diff-no", row.leftNo ?? ""),
      tag("td", row.left === null ? "diff-none" : "diff-left", row.left ?? ""),
      tag("td", "diff-no", row.rightNo ?? ""),
      tag("td", row.right === null ? "diff-none" : "diff-right", row.right ?? ""),
    );
    table.append(line);
    shown += 1;
  }
  box.append(table);
}

function diffNote(text) {
  const row = tag("tr", "diff-note");
  const cell = tag("td", "", text);
  cell.colSpan = 4;
  row.append(cell);
  return row;
}

// ---------- JSON, .env, Lua

function formatJsonText(minify) {
  const area = $("#jsonText");
  const result = DevTools.formatJson(area.value, minify);
  if (result.error) {
    report("json", "error", [result.error]);
    return;
  }
  replaceText(area, result.text);
  report("json", "ok", [{ key: "jsonOk" }]);
}

function sortEnvText() {
  const area = $("#envText");
  const result = DevTools.sortEnv(area.value);
  if (result.errors.length > 0) {
    report("env", "error", [{ key: "envNotSorted" }, ...result.errors]);
    return;
  }
  replaceText(area, result.text);
  report("env", "ok", [{ key: "envSorted" }]);
}

function checkEnvText() {
  const { entries, errors } = DevTools.parseEnv($("#envText").value);
  if (errors.length > 0) {
    report("env", "error", errors);
  } else {
    report("env", "ok", [{ key: "envOk", vars: { n: entries.length } }]);
  }
}

function formatLuaText() {
  const area = $("#luaText");
  const errors = DevTools.checkLua(area.value);
  if (errors.length > 0) {
    report("lua", "error", [{ key: "luaNotFormatted" }, ...errors]);
    return;
  }
  replaceText(area, DevTools.formatLua(area.value));
  report("lua", "ok", [{ key: "luaFormatted" }]);
}

async function checkLuaText() {
  const text = $("#luaText").value;
  const errors = DevTools.checkLua(text);
  if (errors.length > 0) {
    report("lua", "error", errors);
    return;
  }
  const luac = await call("check_lua", { text });
  if (luac.error) {
    report("lua", "error", [{ key: "luaSyntax", vars: { detail: luac.error } }]);
  } else {
    report("lua", "ok", [{ key: luac.available ? "luaOk" : "luaStructureOk" }]);
  }
}

// ---------- snippets

const snippetForm = () => ({
  name: $("#snippetName").value.trim(),
  tags: $("#snippetTags").value.trim(),
  text: $("#snippetText").value,
});

function snippetChanged() {
  const form = snippetForm();
  return Object.keys(form).some((key) => form[key] !== toolState.saved[key]);
}

function fillSnippet(snippet) {
  // Text areas always give line endings back as \n.
  const text = snippet.text.replace(/\r\n?/g, "\n");
  toolState.selected = snippet.name;
  toolState.saved = { name: snippet.name, tags: snippet.tags.trim(), text };
  $("#snippetName").value = snippet.name;
  $("#snippetTags").value = snippet.tags;
  $("#snippetText").value = text;
  renderSnippets();
}

async function openSnippet(snippet) {
  if (snippetChanged() && !(await askConfirm(t("snippetDiscard")))) {
    return;
  }
  fillSnippet(snippet);
}

function renderSnippets() {
  const list = $("#snippetList");
  clear(list);
  const words = $("#snippetFilter").value.toLowerCase().split(/\s+/).filter(Boolean);
  const rows = toolState.snippets.filter((row) => {
    const text = `${row.name} ${row.tags} ${row.text}`.toLowerCase();
    return words.every((word) => text.includes(word));
  });
  if (rows.length === 0) {
    list.append(tag("p", "meta", words.length > 0 ? t("snippetNoMatch") : t("snippetNone")));
  }
  for (const row of rows) {
    const button = tag("button", row.name === toolState.selected ? "snippet-item is-active" : "snippet-item");
    button.type = "button";
    button.append(tag("span", "", row.name));
    if (row.tags) {
      button.append(tag("span", "meta", row.tags));
    }
    button.addEventListener("click", () => openSnippet(row));
    list.append(button);
  }
  $("#snippetDelete").disabled = !toolState.selected;
}

async function loadSnippets() {
  toolState.snippets = await call("list_snippets");
  renderSnippets();
}

async function saveSnippet() {
  const snippet = snippetForm();
  const previous = toolState.selected;
  const taken = toolState.snippets.some((row) => row.name === snippet.name);
  if (taken && snippet.name !== previous && !(await askConfirm(t("snippetReplace", { name: snippet.name })))) {
    return;
  }
  toolState.snippets = await call("save_snippet", { snippet });
  if (previous && previous !== snippet.name) {
    toolState.snippets = await call("delete_snippet", { name: previous });
  }
  fillSnippet(snippet);
  setMessage(t("snippetSaved", { name: snippet.name }), "ok");
}

async function deleteSnippet() {
  const name = toolState.selected;
  if (!name || !(await askConfirm(t("snippetConfirmDelete", { name })))) {
    return;
  }
  toolState.snippets = await call("delete_snippet", { name });
  fillSnippet({ name: "", tags: "", text: "" });
  setMessage(t("snippetDeleted", { name }), "ok");
}

async function importSnippets(event) {
  const file = event.target.files[0];
  event.target.value = "";
  const payload = file ? await readTextFile(file) : null;
  if (payload === null) {
    return;
  }
  const result = await call("import_snippets", { payload });
  toolState.snippets = result.snippets;
  renderSnippets();
  setMessage(t("snippetImported", { added: result.added, skipped: result.skipped }), "ok");
}

async function exportSnippets() {
  if (await call("export_snippets")) {
    setMessage(t("snippetExported"), "ok");
  }
}

// ---------- tab

function showTool(tool) {
  document.querySelectorAll("[data-tool-panel]").forEach((panel) => {
    panel.hidden = panel.dataset.toolPanel !== tool;
  });
  document.querySelectorAll("#toolSwitch [data-tool]").forEach((button) => {
    const active = button.dataset.tool === tool;
    button.classList.toggle("active", active);
    button.setAttribute("aria-selected", active ? "true" : "false");
  });
  if (tool === "snippets") {
    loadSnippets().catch(() => {});
  }
}

/** Called by app.js when the language changes. */
function renderTools() {
  Object.keys(toolState.reports).forEach(renderReport);
  renderDiff();
  renderSnippets();
}

function wireTools() {
  const on = (selector, action, event = "click") =>
    $(selector).addEventListener(event, (e) => Promise.resolve(action(e)).catch(() => {}));
  wireFileButtons();
  on("#toolSwitch", (event) => {
    const button = event.target.closest("[data-tool]");
    if (button) {
      showTool(button.dataset.tool);
    }
  });
  on("#diffRun", compareTexts);
  on("#diffIgnoreSpace", () => toolState.diffRows && compareTexts(), "change");
  on("#jsonPretty", () => formatJsonText(false));
  on("#jsonMinify", () => formatJsonText(true));
  on("#envSort", sortEnvText);
  on("#envCheck", checkEnvText);
  on("#luaFormat", formatLuaText);
  on("#luaCheck", checkLuaText);
  on("#snippetFilter", renderSnippets, "input");
  on("#snippetNew", () => openSnippet({ name: "", tags: "", text: "" }));
  on("#snippetSave", saveSnippet);
  on("#snippetDelete", deleteSnippet);
  on("#snippetExport", exportSnippets);
  on("#snippetImport", () => $("#snippetImportFile").click());
  on("#snippetImportFile", importSnippets, "change");
}

wireTools();
