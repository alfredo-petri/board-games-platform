import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join, relative, resolve } from "node:path"
import { afterEach, beforeEach, test } from "node:test"

import { checkDocs } from "./check-docs.mts"
import { PACKAGE_FILES, packageFoundation } from "./package-foundation.mts"

const source = { repository: "owner/repo", sha: "a".repeat(40) }
const sha256 = (content: string | Buffer) => createHash("sha256").update(content).digest("hex")

let base: string
let root: string
let out: string

function write(path: string, content: string) {
  const file = join(root, path)
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, content)
}

const pack = (files: readonly string[], overrides = {}) =>
  packageFoundation({ root, out, ...source, files, ...overrides })

beforeEach(() => {
  base = mkdtempSync(join(tmpdir(), "package-"))
  root = join(base, "repo")
  out = join(base, "out")
  write("README.md", "# Readme")
  write("docs/guide.md", "# Guide")
})

afterEach(() => rmSync(base, { recursive: true, force: true }))

test("packages the listed files with a verifiable manifest", () => {
  write("notes.md", "not listed")
  const digest = pack(["docs/guide.md", "README.md"])

  assert.deepEqual(readdirSync(out).sort(), ["README.md", "docs", "manifest.json", "manifest.sha256"])
  const manifest = readFileSync(join(out, "manifest.json"))
  assert.deepEqual(JSON.parse(manifest.toString()), {
    formatVersion: 1,
    source,
    files: [
      { path: "README.md", sha256: sha256("# Readme") },
      { path: "docs/guide.md", sha256: sha256("# Guide") },
    ],
  })
  assert.equal(digest, sha256(manifest))
  assert.equal(readFileSync(join(out, "manifest.sha256"), "utf8"), `${digest}  manifest.json\n`)
})

test("produces the same manifest for the same commit", () => {
  const first = pack(["README.md", "docs/guide.md"])
  assert.match(first, /^[0-9a-f]{64}$/)
  assert.equal(pack(["docs/guide.md", "README.md"], { out: join(base, "again") }), first)
})

test("rejects paths that are private, hidden, reserved or outside the repository", () => {
  write("private/handoff.md", "secret")
  write(".env", "secret")
  writeFileSync(join(base, "outside.md"), "secret")
  for (const path of [
    "private/handoff.md",
    "docs/../private/handoff.md",
    ".env",
    "docs/.env",
    "../outside.md",
    join(base, "outside.md"),
    "docs\\guide.md",
    "manifest.json",
    "",
  ]) {
    assert.throws(() => pack(["README.md", path]), /path not allowed/, path)
    assert.equal(existsSync(out), false, "nothing is written")
  }
})

test("rejects symbolic links, in the file or in a parent folder", () => {
  write("private/handoff.md", "secret")
  symlinkSync(join(root, "private/handoff.md"), join(root, "linked.md"))
  symlinkSync(join(root, "private"), join(root, "folder"))
  assert.throws(() => pack(["linked.md"]), /symbolic link/)
  assert.throws(() => pack(["folder/handoff.md"]), /symbolic link/)
})

test("rejects duplicates, folders, missing files and an empty list", () => {
  assert.throws(() => pack(["README.md", "README.md"]), /duplicate/)
  assert.throws(() => pack(["docs"]), /not a regular file/)
  assert.throws(() => pack(["gone.md"]), /gone\.md/)
  assert.throws(() => pack([]), /no files/)
})

test("rejects an occupied output folder", () => {
  mkdirSync(out)
  writeFileSync(join(out, "stale.md"), "stale")
  assert.throws(() => pack(["README.md"]), /not empty/)
})

test("rejects an invalid source identity", () => {
  assert.throws(() => pack(["README.md"], { sha: "main" }), /commit SHA/)
  assert.throws(() => pack(["README.md"], { repository: "" }), /repository/)
})

test("packages every contract file that the specs rely on", () => {
  const root = resolve(import.meta.dirname, "..")
  const contracts = readdirSync(join(root, "contracts"), { recursive: true, withFileTypes: true })
    .filter((entry) => !entry.isDirectory())
    .map((entry) => relative(root, join(entry.parentPath, entry.name)))
  assert.ok(contracts.length > 0)
  assert.deepEqual(contracts.filter((path) => !PACKAGE_FILES.includes(path)), [])
})

test("packages this repository without private content and with consistent documents", () => {
  packageFoundation({ root: resolve(import.meta.dirname, ".."), out, ...source })
  assert.equal(existsSync(join(out, "private")), false)
  assert.equal(PACKAGE_FILES.length, new Set(PACKAGE_FILES).size)
  assert.deepEqual(checkDocs(out), [])
})
