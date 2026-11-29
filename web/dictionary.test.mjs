// The dictionary page (tools/dictionary.mjs): it builds, holds every entry,
// and every link between entries goes somewhere.
//
//   node --test web/dictionary.test.mjs

import { test } from "node:test";
import assert from "node:assert/strict";
import { buildPage, readEntries } from "../tools/dictionary.mjs";

const entries = readEntries();
const page = buildPage(entries);

test("the page has an article for every entry", () => {
  const articles = page.match(/<article id="/g) ?? [];
  assert.equal(articles.length, entries.length);
  assert.ok(entries.length > 100);
});

test("every link between entries reaches an entry", () => {
  const ids = new Set([...page.matchAll(/<article id="([^"]+)"/g)].map((m) => m[1]));
  const broken = [...page.matchAll(/href="#([^"]+)"/g)].map((m) => m[1]).filter((id) => !ids.has(id));
  assert.deepEqual([...new Set(broken)], []);
});

test("names and examples are escaped", () => {
  assert.ok(page.includes("<h3>&lt;&gt;</h3>"), "the <> operator's name");
  assert.ok(!/<pre[^>]*>[^<]*<script/.test(page));
});
