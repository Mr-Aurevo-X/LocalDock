/**
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (C) 2026 Mr-Aurevo-X
 * Text tools: diff, JSON, .env and Lua. Pure functions, no DOM, tested by tests/tools.test.mjs.
 * Problems are { key, vars } pairs, translated by the UI.
 */
const DevTools = (() => {
  "use strict";

  const problem = (key, vars) => ({ key, vars });
  const toLines = (text) => text.split(/\r\n|\r|\n/);

  // ---------- diff

  /** Line pairs { type: "same" | "del" | "add" | "change", left, right, leftNo, rightNo }. */
  function diffLines(leftText, rightText, { ignoreSpace = false } = {}) {
    const split = (text) => {
      const lines = toLines(text);
      if (lines[lines.length - 1] === "") {
        lines.pop();
      }
      return lines;
    };
    const left = split(leftText);
    const right = split(rightText);
    const norm = (line) => (ignoreSpace ? line.trim().replace(/\s+/g, " ") : line);
    const a = left.map(norm);
    const b = right.map(norm);

    let start = 0;
    while (start < a.length && start < b.length && a[start] === b[start]) {
      start += 1;
    }
    let endA = a.length;
    let endB = b.length;
    while (endA > start && endB > start && a[endA - 1] === b[endB - 1]) {
      endA -= 1;
      endB -= 1;
    }

    const rows = [];
    let dels = [];
    let adds = [];
    const flush = () => {
      for (let i = 0; i < Math.max(dels.length, adds.length); i += 1) {
        const l = dels[i];
        const r = adds[i];
        rows.push({
          type: l === undefined ? "add" : r === undefined ? "del" : "change",
          left: l === undefined ? null : left[l],
          leftNo: l === undefined ? null : l + 1,
          right: r === undefined ? null : right[r],
          rightNo: r === undefined ? null : r + 1,
        });
      }
      dels = [];
      adds = [];
    };
    const same = (l, r) => {
      flush();
      rows.push({ type: "same", left: left[l], leftNo: l + 1, right: right[r], rightNo: r + 1 });
    };

    for (let i = 0; i < start; i += 1) {
      same(i, i);
    }
    for (const [op, l, r] of editScript(a.slice(start, endA), b.slice(start, endB))) {
      if (op === "same") {
        same(start + l, start + r);
      } else if (op === "del") {
        dels.push(start + l);
      } else {
        adds.push(start + r);
      }
    }
    for (let i = 0; endA + i < a.length; i += 1) {
      same(endA + i, endB + i);
    }
    flush();
    return rows;
  }

  /** Myers' shortest edit script. Past maxEdits, everything is shown as replaced. */
  function editScript(a, b, maxEdits = 2500) {
    const n = a.length;
    const m = b.length;
    const limit = Math.min(n + m, maxEdits);
    const v = new Int32Array(2 * limit + 3);
    const mid = limit + 1;
    const trace = [];
    let edits = -1;
    for (let d = 0; d <= limit && edits < 0; d += 1) {
      trace.push(v.slice(mid - d - 1, mid + d + 2));
      for (let k = -d; k <= d; k += 2) {
        let x = k === -d || (k !== d && v[mid + k - 1] < v[mid + k + 1]) ? v[mid + k + 1] : v[mid + k - 1] + 1;
        while (x < n && x - k < m && a[x] === b[x - k]) {
          x += 1;
        }
        v[mid + k] = x;
        if (x >= n && x - k >= m) {
          edits = d;
          break;
        }
      }
    }
    if (edits < 0) {
      return [...a.map((_, i) => ["del", i, null]), ...b.map((_, i) => ["add", null, i])];
    }
    const out = [];
    let x = n;
    let y = m;
    for (let d = edits; d > 0; d -= 1) {
      const prev = trace[d];
      const at = (k) => prev[k + d + 1];
      const k = x - y;
      const down = k === -d || (k !== d && at(k - 1) < at(k + 1));
      const prevX = down ? at(k + 1) : at(k - 1);
      const prevY = prevX - (down ? k + 1 : k - 1);
      const afterX = down ? prevX : prevX + 1;
      while (x > afterX) {
        x -= 1;
        y -= 1;
        out.push(["same", x, y]);
      }
      out.push(down ? ["add", null, prevY] : ["del", prevX, null]);
      x = prevX;
      y = prevY;
    }
    while (x > 0) {
      x -= 1;
      out.push(["same", x, x]);
    }
    return out.reverse();
  }

  // ---------- JSON

  /** Works on the text itself: big numbers, key order and duplicate keys stay as written. */
  function formatJson(text, minify = false) {
    const source = text.replace(/^\uFEFF/, "");
    try {
      JSON.parse(source);
    } catch {
      return { error: jsonProblem(source) };
    }
    const tokens = source.match(/"(?:[^"\\]|\\.)*"|[{}[\],:]|[^\s{}[\],:"]+/g) || [];
    if (minify) {
      return { text: tokens.join("") };
    }
    let out = "";
    let depth = 0;
    const newline = () => `\n${"  ".repeat(depth)}`;
    tokens.forEach((token, i) => {
      const previous = tokens[i - 1];
      if (token === "}" || token === "]") {
        depth -= 1;
        out += previous === "{" || previous === "[" ? token : newline() + token;
      } else if (token === ",") {
        out += token;
      } else if (token === ":") {
        out += ": ";
      } else {
        if (previous === "{" || previous === "[" || previous === ",") {
          out += newline();
        }
        out += token;
        if (token === "{" || token === "[") {
          depth += 1;
        }
      }
    });
    return { text: `${out}\n` };
  }

  function jsonProblem(source) {
    if (!source.trim()) {
      return problem("jsonEmpty");
    }
    const before = toLines(source.slice(0, jsonErrorAt(source)));
    return problem("jsonBad", { line: before.length, col: before[before.length - 1].length + 1 });
  }

  /** Offset of the first mistake: the engine's own message does not always give it. */
  function jsonErrorAt(source) {
    const token =
      /[ \t\r\n]*(?:([{}[\],:])|("(?:[^"\\\u0000-\u001f]|\\(?:["\\/bfnrt]|u[0-9a-fA-F]{4}))*")|(?:-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?|true|false|null)(?![\w.+-]))/y;
    const stack = [];
    let expect = "value"; // value, first (value or "]"), key, firstKey (key or "}"), colon, after
    let at = 0;
    for (;;) {
      let start = at;
      while (start < source.length && " \t\r\n".includes(source[start])) {
        start += 1;
      }
      token.lastIndex = at;
      const found = token.exec(source);
      if (!found) {
        return start;
      }
      const [, mark, string] = found;
      const top = stack[stack.length - 1];
      const isValue = !mark || mark === "{" || mark === "[";
      if ((expect === "value" || expect === "first") && isValue) {
        if (mark) {
          stack.push(mark);
        }
        expect = mark === "{" ? "firstKey" : mark === "[" ? "first" : "after";
      } else if ((expect === "key" || expect === "firstKey") && string) {
        expect = "colon";
      } else if (expect === "colon" && mark === ":") {
        expect = "value";
      } else if (expect === "after" && mark === "," && top) {
        expect = top === "{" ? "key" : "value";
      } else if (
        (mark === "}" && top === "{" && (expect === "after" || expect === "firstKey")) ||
        (mark === "]" && top === "[" && (expect === "after" || expect === "first"))
      ) {
        stack.pop();
        expect = "after";
      } else {
        return start;
      }
      at = token.lastIndex;
    }
  }

  // ---------- .env

  function closesQuote(text, quote) {
    for (let i = 0; i < text.length; i += 1) {
      if (text[i] === "\\" && quote === '"') {
        i += 1;
      } else if (text[i] === quote) {
        return true;
      }
    }
    return false;
  }

  /** Entries keep their raw lines and the comments written just above them. */
  function parseEnv(text) {
    const lines = toLines(text.replace(/^\uFEFF/, ""));
    const entries = [];
    const header = [];
    const errors = [];
    const seen = new Map();
    let comments = [];
    for (let i = 0; i < lines.length; i += 1) {
      const line = lines[i].trim();
      const no = i + 1;
      if (!line) {
        // A comment block followed by a blank line belongs to the file, not to a key.
        header.push(...comments);
        comments = [];
        continue;
      }
      if (line.startsWith("#")) {
        comments.push(line);
        continue;
      }
      const eq = line.indexOf("=");
      if (eq < 0) {
        errors.push(problem("envNoEquals", { line: no }));
        continue;
      }
      const key = line.slice(0, eq).trim().replace(/^export\s+/, "");
      if (!key) {
        errors.push(problem("envEmptyKey", { line: no }));
        continue;
      }
      if (!/^[A-Za-z_][A-Za-z0-9_.-]*$/.test(key)) {
        errors.push(problem("envBadKey", { line: no, key }));
      }
      if (seen.has(key)) {
        errors.push(problem("envDuplicate", { line: no, key, first: seen.get(key) }));
      } else {
        seen.set(key, no);
      }
      const value = line.slice(eq + 1).trim();
      const raw = [`${line.slice(0, eq).trim()}=${value}`];
      if (/^["'`]/.test(value) && !closesQuote(value.slice(1), value[0])) {
        let end = i + 1;
        while (end < lines.length && !closesQuote(lines[end], value[0])) {
          end += 1;
        }
        if (end < lines.length) {
          raw[0] = `${line.slice(0, eq).trim()}=${lines[i].slice(lines[i].indexOf("=") + 1).trimStart()}`;
          raw.push(...lines.slice(i + 1, end + 1));
          i = end;
        } else {
          errors.push(problem("envQuote", { line: no, key }));
        }
      }
      entries.push({ key, raw, comments });
      comments = [];
    }
    return { entries, header, footer: comments, errors };
  }

  const BLOCKS_SORT = new Set(["envNoEquals", "envEmptyKey", "envQuote"]);

  /** Sorts keys with their comments. Repeated keys keep their order: the last one still wins. */
  function sortEnv(text) {
    const { entries, header, footer, errors } = parseEnv(text);
    const blocking = errors.filter((item) => BLOCKS_SORT.has(item.key));
    if (blocking.length > 0) {
      return { errors: blocking };
    }
    entries.sort((x, y) => (x.key < y.key ? -1 : x.key > y.key ? 1 : 0));
    const out = [];
    if (header.length > 0) {
      out.push(...header, "");
    }
    for (const entry of entries) {
      out.push(...entry.comments, ...entry.raw);
    }
    if (footer.length > 0) {
      out.push("", ...footer);
    }
    return { errors: [], text: out.length > 0 ? `${out.join("\n")}\n` : "" };
  }

  // ---------- Lua

  // A Map: with a plain object, a Lua name such as "constructor" would match an inherited property.
  const LUA_CLOSERS = new Map([
    ["end", ["function", "if", "do"]],
    ["until", ["repeat"]],
    ["}", ["{"]],
    [")", ["("]],
    ["]", ["["]],
  ]);
  const LUA_OPENERS = new Set(["function", "if", "do", "repeat", "{", "(", "["]);

  function scanLua(text) {
    const tokens = [];
    const errors = [];
    let line = 1;
    let i = 0;
    const longOpen = /\[(=*)\[/y;
    const word = /[A-Za-z_][A-Za-z0-9_]*/y;
    const push = (value, from, to) => {
      const first = line;
      for (let p = from; p < to; p += 1) {
        if (text[p] === "\n") {
          line += 1;
        }
      }
      tokens.push({ value, line: first, endLine: line });
      i = to;
    };
    const long = (from, at) => {
      longOpen.lastIndex = at;
      const open = longOpen.exec(text);
      if (!open) {
        return false;
      }
      const close = `]${open[1]}]`;
      const end = text.indexOf(close, at + open[0].length);
      if (end < 0) {
        errors.push(problem("luaLong", { line }));
      }
      push(null, from, end < 0 ? text.length : end + close.length);
      return true;
    };
    while (i < text.length) {
      const char = text[i];
      if (char === "\n") {
        line += 1;
        i += 1;
      } else if (/\s/.test(char)) {
        i += 1;
      } else if (text.startsWith("--", i)) {
        if (!long(i, i + 2)) {
          const end = text.indexOf("\n", i);
          push(null, i, end < 0 ? text.length : end);
        }
      } else if (char === "[" && long(i, i)) {
        // consumed
      } else if (char === '"' || char === "'") {
        let end = i + 1;
        while (end < text.length && text[end] !== char && text[end] !== "\n") {
          if (text[end] !== "\\") {
            end += 1;
          } else if (text[end + 1] === "z") {
            end += 2;
            while (end < text.length && /\s/.test(text[end])) {
              end += 1;
            }
          } else {
            end += 2;
          }
        }
        end = Math.min(end, text.length);
        if (text[end] === char) {
          push(null, i, end + 1);
        } else {
          errors.push(problem("luaString", { line }));
          push(null, i, end);
        }
      } else {
        word.lastIndex = i;
        const found = word.exec(text);
        const value = found ? found[0] : char;
        push(value, i, i + value.length);
      }
    }
    return { tokens, errors };
  }

  function formatLua(source) {
    const text = source.replace(/\r\n?/g, "\n");
    const { tokens } = scanLua(text);
    const lines = text.split("\n");
    const byLine = new Map();
    const inside = new Set(); // lines that start within a long string or comment
    const open = new Set(); // lines whose last token goes on below
    for (const token of tokens) {
      if (!byLine.has(token.line)) {
        byLine.set(token.line, []);
      }
      byLine.get(token.line).push(token.value);
      for (let no = token.line + 1; no <= token.endLine; no += 1) {
        inside.add(no);
      }
      if (token.endLine > token.line) {
        open.add(token.line);
      }
    }
    const stack = []; // indent of the line that opened each block
    return lines
      .map((raw, index) => {
        const no = index + 1;
        const values = byLine.get(no) || [];
        let indent = stack.length > 0 ? stack[stack.length - 1] + 1 : 0;
        let rest = 0;
        if (!inside.has(no)) {
          if ((values[0] === "else" || values[0] === "elseif") && stack.length > 0) {
            indent = stack[stack.length - 1];
          }
          while (rest < values.length && LUA_CLOSERS.has(values[rest]) && stack.length > 0) {
            indent = stack.pop();
            rest += 1;
          }
        }
        for (const value of values.slice(rest)) {
          if (LUA_OPENERS.has(value)) {
            stack.push(indent);
          } else if (LUA_CLOSERS.has(value)) {
            stack.pop();
          }
        }
        if (inside.has(no)) {
          return raw;
        }
        const body = open.has(no) ? raw.trimStart() : raw.trim();
        return body ? "  ".repeat(indent) + body : "";
      })
      .join("\n");
  }

  /** Blocks, brackets and strings only: not a full Lua parser. */
  function checkLua(source) {
    const { tokens, errors } = scanLua(source.replace(/\r\n?/g, "\n"));
    const stack = [];
    for (const { value, line } of tokens) {
      if (LUA_OPENERS.has(value)) {
        stack.push({ value, line });
      } else if (LUA_CLOSERS.has(value)) {
        const top = stack[stack.length - 1];
        if (!top || !LUA_CLOSERS.get(value).includes(top.value)) {
          errors.push(problem("luaUnexpected", { line, token: value }));
          return errors;
        }
        stack.pop();
      }
    }
    for (const { value, line } of stack) {
      errors.push(problem("luaUnclosed", { line, token: value }));
    }
    return errors;
  }

  return { diffLines, formatJson, parseEnv, sortEnv, formatLua, checkLua };
})();

if (typeof module !== "undefined") {
  module.exports = DevTools;
}
