import assert from "node:assert/strict"
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join } from "node:path"
import { afterEach, beforeEach, test } from "node:test"

import { checkDocs } from "./check-docs.mts"

let root: string

function write(path: string, content: string) {
  const file = join(root, path)
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, content)
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "docs-"))
  write("aicontext/INDEX.md", "[Rules](rules.md) [Spec](../specs/001-a.md)")
  write("aicontext/rules.md", "# Rules")
  write("specs/001-a.md", "# Spec")
})

afterEach(() => rmSync(root, { recursive: true, force: true }))

test("accepts a consistent set of documents", () => {
  assert.deepEqual(checkDocs(root), [])
})

test("reports a relative link to a missing file", () => {
  write("README.md", "[Gone](aicontext/gone.md#section)")
  assert.deepEqual(checkDocs(root), ["README.md: broken link aicontext/gone.md#section"])
})

test("reports a link that leaves the repository", () => {
  write("README.md", "[Private](../handoff.md)")
  assert.deepEqual(checkDocs(root), ["README.md: link leaves the repository ../handoff.md"])
})

test("ignores external links, anchors and code", () => {
  write("README.md", "[Web](https://example.com) [Here](#here) `[x](no.md)`\n```md\n[y](no.md)\n```\n")
  assert.deepEqual(checkDocs(root), [])
})

test("reports a guide or a spec missing from the index", () => {
  write("aicontext/modulos/room.md", "# Room")
  write("specs/002-b.md", "# Spec")
  assert.deepEqual(checkDocs(root), [
    "aicontext/modulos/room.md: missing from aicontext/INDEX.md",
    "specs/002-b.md: missing from aicontext/INDEX.md",
  ])
})

test("reports a guide above the word limit, and only above it", () => {
  write("aicontext/rules.md", "word ".repeat(2000))
  assert.deepEqual(checkDocs(root), [])
  write("aicontext/rules.md", "word ".repeat(2001))
  assert.deepEqual(checkDocs(root), ["aicontext/rules.md: 2001 words, limit is 2000"])
})

test("fails when the index does not exist", () => {
  rmSync(join(root, "aicontext/INDEX.md"))
  assert.throws(() => checkDocs(root), /INDEX\.md/)
})

test("ignores the private submodule, whatever it contains", () => {
  write("private/handoff.md", "[Gone](gone.md) [Out](../../secret.md)")
  assert.deepEqual(checkDocs(root), [])
})

test("checks a folder named private that is not the submodule", () => {
  write("aicontext/private/a.md", "[Gone](gone.md)")
  assert.deepEqual(checkDocs(root), [
    "aicontext/private/a.md: broken link gone.md",
    "aicontext/private/a.md: missing from aicontext/INDEX.md",
  ])
})

test("reports a public link to private content, present or not", () => {
  const expected = [
    "README.md: link to private content private",
    "README.md: link to private content aicontext/../private/handoff.md#next",
  ]
  write("README.md", "[Folder](private) [File](aicontext/../private/handoff.md#next)")
  assert.deepEqual(checkDocs(root), expected)
  write("private/handoff.md", "# Handoff")
  assert.deepEqual(checkDocs(root), expected)
})

test("checks links with a title, in angle brackets and by reference", () => {
  write("README.md", '[A](a.md "Title") [B](<b.md>) [C][c]\n\n[c]: private/c.md\n')
  assert.deepEqual(checkDocs(root), [
    "README.md: broken link a.md",
    "README.md: broken link b.md",
    "README.md: link to private content private/c.md",
  ])
})
