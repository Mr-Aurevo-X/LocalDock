// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// The "open" button reaches a server wherever it listens on this machine.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const source = readFileSync(new URL("../ui/app.js", import.meta.url), "utf8");
const body = source.match(/^function loopbackUrl\([\s\S]*?^\}$/m);
const loopbackUrl = body && new Function(`${body[0]}; return loopbackUrl;`)();
const on = (addr, port = 5173) => ({ addr, port });

test("127.0.0.1, unless the server only listens elsewhere", () => {
  assert.ok(loopbackUrl, "loopbackUrl not found in ui/app.js");
  assert.equal(loopbackUrl(5173, []), "http://127.0.0.1:5173");
  assert.equal(loopbackUrl(5173, [on("127.0.0.1")]), "http://127.0.0.1:5173");
  assert.equal(loopbackUrl(5173, [on("::1"), on("0.0.0.0")]), "http://127.0.0.1:5173");
  // Vite alone listens on "localhost", which Windows resolves to ::1.
  assert.equal(loopbackUrl(5173, [on("::1")]), "http://localhost:5173");
  assert.equal(loopbackUrl(5173, [on("::")]), "http://localhost:5173");
  assert.equal(loopbackUrl(5173, [on("::1", 4000)]), "http://127.0.0.1:5173");
});
