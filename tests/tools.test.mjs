// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import test from "node:test";

const { diffLines, formatJson, parseEnv, sortEnv, formatLua, checkLua } = createRequire(import.meta.url)(
  "../ui/tools.js",
);
const keys = (items) => items.map((item) => item.key);

test("diff pairs changed lines and keeps numbering", () => {
  const rows = diffLines("a\nb\nc\nd\n", "a\nB\nc\nd\ne\n");
  assert.deepEqual(rows.map((r) => r.type), ["same", "change", "same", "same", "add"]);
  assert.deepEqual([rows[1].left, rows[1].right, rows[4].rightNo], ["b", "B", 5]);
});

test("diff ignores line endings, and spaces on request", () => {
  assert.ok(diffLines("a\r\nb", "a\nb\n").every((r) => r.type === "same"));
  assert.equal(diffLines("a  b", " a b")[0].type, "change");
  const row = diffLines("a  b", " a b", { ignoreSpace: true })[0];
  assert.deepEqual([row.type, row.left, row.right], ["same", "a  b", " a b"]);
});

test("diff always rebuilds both texts, with the fewest edits", () => {
  let seed = 7;
  const random = (n) => (seed = (seed * 48271) % 2147483647) % n;
  const lcs = (a, b) => {
    const t = Array.from({ length: a.length + 1 }, () => new Array(b.length + 1).fill(0));
    for (let i = 1; i <= a.length; i += 1)
      for (let j = 1; j <= b.length; j += 1)
        t[i][j] = a[i - 1] === b[j - 1] ? t[i - 1][j - 1] + 1 : Math.max(t[i - 1][j], t[i][j - 1]);
    return t[a.length][b.length];
  };
  for (let round = 0; round < 500; round += 1) {
    const make = () => Array.from({ length: random(14) }, () => "xyz"[random(3)]);
    const [a, b] = [make(), make()];
    const rows = diffLines(a.join("\n"), b.join("\n"));
    assert.deepEqual(rows.filter((r) => r.left !== null).map((r) => r.left), a);
    assert.deepEqual(rows.filter((r) => r.right !== null).map((r) => r.right), b);
    assert.equal(rows.filter((r) => r.type === "same").length, lcs(a, b), `${a} / ${b}`);
  }
});

test("diff copes with large, unrelated files", () => {
  const make = (p) => Array.from({ length: 8000 }, (_, i) => `${p}${i}`).join("\n");
  assert.equal(diffLines(make("a"), make("b")).length, 8000);
});

test("json keeps numbers, key order and duplicates as written", () => {
  const source = '{"b":12345678901234567890,"1":1.0,"b":[],"o":{},"s":"a, {\\"x\\": 1}","l":[1,{"k":null}]}';
  const pretty = formatJson(source).text;
  assert.equal(
    pretty,
    '{\n  "b": 12345678901234567890,\n  "1": 1.0,\n  "b": [],\n  "o": {},\n  "s": "a, {\\"x\\": 1}",\n  "l": [\n    1,\n    {\n      "k": null\n    }\n  ]\n}\n',
  );
  assert.equal(formatJson(pretty, true).text, source);
});

test("json errors give a position", () => {
  assert.deepEqual(formatJson('{\n  "a": x\n}').error, { key: "jsonBad", vars: { line: 2, col: 8 } });
  assert.deepEqual(formatJson('{"a": 1').error.vars, { line: 1, col: 8 });
  assert.equal(formatJson("  ").error.key, "jsonEmpty");
  for (const [bad, col] of [["[1,]", 4], ["[1 2]", 4], ['{"a":1,}', 8], ["{} x", 4], ['["\\q"]', 2], ["[01]", 2], ["]", 1]]) {
    assert.deepEqual(formatJson(bad).error.vars, { line: 1, col }, bad);
  }
});

test("env sort keeps comments, repeated keys and multi-line values", () => {
  const source = '# file\n\n# the port\nPORT = 3000\nKEY="one\n  two"\nexport API=x=y\nKEY=last\n';
  assert.equal(
    sortEnv(source).text,
    '# file\n\nexport API=x=y\nKEY="one\n  two"\nKEY=last\n# the port\nPORT=3000\n',
  );
});

test("env check names each problem, and sort never drops a bad line", () => {
  const bad = 'A=1\nnope\n=2\nA=3\n9X=1\nQ="open\n';
  assert.deepEqual(keys(parseEnv(bad).errors), [
    "envNoEquals",
    "envEmptyKey",
    "envDuplicate",
    "envBadKey",
    "envQuote",
  ]);
  assert.equal(sortEnv(bad).text, undefined);
  assert.deepEqual(parseEnv("A=1\nB='x y'\n").errors, []);
});

test("lua indentation", () => {
  const source = `local t = {
a = 1,
}
if x then
foo(function()
return [[
  raw   
end
]]
end)
elseif y then
for i = 1, 2 do print(i) end
else
repeat
i = i + 1 -- end
until i > 3
end`;
  const expected = `local t = {
  a = 1,
}
if x then
  foo(function()
    return [[
  raw   
end
]]
  end)
elseif y then
  for i = 1, 2 do print(i) end
else
  repeat
    i = i + 1 -- end
  until i > 3
end`;
  assert.equal(formatLua(source), expected);
  assert.equal(formatLua(expected), expected);
  assert.deepEqual(checkLua(source), []);
});

test("lua structure check", () => {
  assert.deepEqual(checkLua("if x then\nfoo()\n"), [{ key: "luaUnclosed", vars: { line: 1, token: "if" } }]);
  assert.deepEqual(checkLua("local constructor = toString.valueOf"), []);
  assert.deepEqual(checkLua("foo())"), [{ key: "luaUnexpected", vars: { line: 1, token: ")" } }]);
  assert.deepEqual(keys(checkLua("a = 'x\n")), ["luaString"]);
  assert.deepEqual(keys(checkLua("--[[ x")), ["luaLong"]);
  assert.deepEqual(checkLua("s = 'a\\'b' .. \"end\" t[1] = [==[ ]] ]==]"), []);
});
