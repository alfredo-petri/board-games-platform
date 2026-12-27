import assert from "node:assert/strict"
import { spawnSync } from "node:child_process"
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { afterEach, beforeEach, test } from "node:test"

import { PACKAGE_FILES, packageFoundation, sha256 } from "./package-foundation.mts"
import { verifyApproval, verifyDispatch, verifyEnvironment, verifyOrigin, verifyPackage } from "./verify-promotion.mts"

const repository = "owner/repo"
const sha = "a".repeat(40)
const candidate = { repository, sha, runId: "42" }

const run = {
  id: 42,
  path: ".github/workflows/ci.yml",
  event: "push",
  head_branch: "main",
  head_sha: sha,
  status: "completed",
  conclusion: "success",
  repository: { full_name: repository },
  head_repository: { full_name: repository },
}

const environment = {
  name: "technical-validation",
  protection_rules: [
    { type: "branch_policy" },
    { type: "required_reviewers", prevent_self_review: true, reviewers: [{ type: "User" }] },
  ],
  deployment_branch_policy: { protected_branches: false, custom_branch_policies: true },
}

const approval = { state: "approved", environments: [{ name: "technical-validation" }] }

const files = ["README.md", "docs/guide.md"]

let base: string
let root: string
let dir: string
let manifestSha256: string

const expected = () => ({ repository, sha, manifestSha256, root, files })

/** Rewrites the manifest and returns its new digest, as an attacker who controls the whole artifact would. */
function forge(change: (manifest: any) => void, canonical = false): string {
  const manifest = JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8"))
  change(manifest)
  const json = Buffer.from(canonical ? `${JSON.stringify(manifest, null, 2)}\n` : JSON.stringify(manifest))
  writeFileSync(join(dir, "manifest.json"), json)
  writeFileSync(join(dir, "manifest.sha256"), `${sha256(json)}  manifest.json\n`)
  return sha256(json)
}

beforeEach(() => {
  base = mkdtempSync(join(tmpdir(), "promotion-"))
  root = join(base, "repo")
  dir = join(base, "package")
  mkdirSync(join(root, "docs"), { recursive: true })
  writeFileSync(join(root, "README.md"), "# Readme")
  writeFileSync(join(root, "docs/guide.md"), "# Guide")
  manifestSha256 = packageFoundation({ root, out: dir, repository, sha, files })
})

afterEach(() => rmSync(base, { recursive: true, force: true }))

test("accepts an intact package", () => {
  assert.deepEqual(verifyPackage(dir, expected()), [])
})

test("rejects a changed, missing or additional file", () => {
  writeFileSync(join(dir, "README.md"), "# Changed")
  rmSync(join(dir, "docs/guide.md"))
  writeFileSync(join(dir, "docs/extra.md"), "extra")
  assert.deepEqual(verifyPackage(dir, expected()), [
    "README.md: content differs from the manifest",
    "docs/guide.md: missing from the package",
    "docs/extra.md: not in the manifest",
  ])
})

test("rejects a symbolic link", () => {
  rmSync(join(dir, "README.md"))
  symlinkSync(join(base, "repo/README.md"), join(dir, "README.md"))
  assert.deepEqual(verifyPackage(dir, expected()), ["README.md: not a regular file"])
})

test("rejects a manifest that is not the approved one, even when consistent with itself", () => {
  writeFileSync(join(dir, "README.md"), "# Changed")
  forge((manifest) => (manifest.files[0].sha256 = sha256(Buffer.from("# Changed"))))
  assert.deepEqual(verifyPackage(dir, expected()), ["manifest.json: SHA-256 differs from the approved one"])
})

test("rejects a forged package whose new digest was informed as the approved one", () => {
  writeFileSync(join(dir, "README.md"), "# Changed")
  const digest = forge((manifest) => (manifest.files[0].sha256 = sha256(Buffer.from("# Changed"))), true)
  assert.deepEqual(verifyPackage(dir, { ...expected(), manifestSha256: digest }), [
    "README.md: content differs from the commit",
  ])
})

test("rejects a package that omits or adds files to the authorized list", () => {
  const problem = ["manifest.json: not the authorized list of files"]
  assert.deepEqual(verifyPackage(dir, { ...expected(), files: ["README.md"] }), problem)
  assert.deepEqual(verifyPackage(dir, { ...expected(), files: [...files, "docs/other.md"] }), problem)
})

test("rejects a file that does not exist in the commit", () => {
  rmSync(join(root, "README.md"))
  assert.deepEqual(verifyPackage(dir, expected()), ["README.md: not in the commit"])
})

test("rejects a manifest that is a symbolic link, even with the approved content", () => {
  writeFileSync(join(base, "manifest.json"), readFileSync(join(dir, "manifest.json")))
  rmSync(join(dir, "manifest.json"))
  symlinkSync(join(base, "manifest.json"), join(dir, "manifest.json"))
  assert.deepEqual(verifyPackage(dir, expected()), ["manifest.json: not a regular file"])
})

test("rejects a manifest that the packager would not have written", () => {
  const original = readFileSync(join(dir, "manifest.json"))
  const cases: [name: string, change: (manifest: any) => void, canonicalFormat: boolean][] = [
    ["extra field", (manifest) => (manifest.note = "extra"), true],
    ["extra field in a file", (manifest) => (manifest.files[0].note = "extra"), true],
    ["another order", (manifest) => manifest.files.reverse(), true],
    ["another format", () => {}, false],
  ]
  for (const [name, change, canonicalFormat] of cases) {
    writeFileSync(join(dir, "manifest.json"), original)
    const digest = forge(change, canonicalFormat)
    const problems = verifyPackage(dir, { ...expected(), manifestSha256: digest })
    assert.deepEqual(problems, ["manifest.json: not in the canonical form"], name)
  }
})

test("rejects a missing manifest", () => {
  rmSync(join(dir, "manifest.json"))
  assert.deepEqual(verifyPackage(dir, expected()), ["manifest.json: missing from the package"])
})

test("rejects a changed or missing manifest checksum", () => {
  const problem = ["manifest.sha256: does not match the manifest"]
  writeFileSync(join(dir, "manifest.sha256"), `${"0".repeat(64)}  manifest.json\n`)
  assert.deepEqual(verifyPackage(dir, expected()), problem)
  rmSync(join(dir, "manifest.sha256"))
  assert.deepEqual(verifyPackage(dir, expected()), problem)
})

test("rejects a manifest with another format, source or an unsafe list", () => {
  const cases: [(manifest: any) => void, string][] = [
    [(manifest) => (manifest.formatVersion = 2), "manifest.json: unsupported format 2"],
    [(manifest) => (manifest.source.sha = "b".repeat(40)), "manifest.json: another commit"],
    [(manifest) => (manifest.source.repository = "other/repo"), "manifest.json: another repository"],
    [(manifest) => manifest.files.push({ path: "../repo/README.md", sha256: "" }), "../repo/README.md: path not allowed"],
    [(manifest) => manifest.files.push(manifest.files[0]), "README.md: listed more than once"],
    [(manifest) => (manifest.files = []), "manifest.json: no files"],
  ]
  const original = readFileSync(join(dir, "manifest.json"))
  for (const [change, problem] of cases) {
    writeFileSync(join(dir, "manifest.json"), original)
    const digest = forge(change)
    assert.ok(verifyPackage(dir, { ...expected(), manifestSha256: digest }).includes(problem), problem)
  }
})

test("accepts only a successful CI run of a push to main in this repository", () => {
  assert.deepEqual(verifyOrigin(run, candidate), [])
  assert.deepEqual(verifyOrigin({ ...run, path: `${run.path}@main` }, candidate), [])
  const cases: [object, string][] = [
    [{ id: 43 }, "run: another id"],
    [{ path: ".github/workflows/other.yml" }, "run: not the CI workflow"],
    [{ event: "pull_request" }, "run: not a push"],
    [{ head_branch: "feature" }, "run: not on main"],
    [{ head_sha: "b".repeat(40) }, "run: another commit"],
    [{ status: "in_progress", conclusion: null }, "run: not successful"],
    [{ conclusion: "failure" }, "run: not successful"],
    [{ repository: { full_name: "other/repo" } }, "run: another repository"],
    [{ head_repository: { full_name: "fork/repo" } }, "run: another repository"],
    [{ head_repository: null }, "run: another repository"],
  ]
  for (const [change, problem] of cases) {
    assert.deepEqual(verifyOrigin({ ...run, ...change }, candidate), [problem])
  }
})

test("accepts only the first attempt of a dispatch from a protected main", () => {
  assert.deepEqual(verifyDispatch("refs/heads/main", "true", "1"), [])
  assert.deepEqual(verifyDispatch("refs/heads/main", "false", "1"), ["dispatch: main is not protected"])
  assert.deepEqual(verifyDispatch("refs/tags/main", "true", "1"), ["dispatch: not from main"])
  assert.deepEqual(verifyDispatch("refs/heads/main", "true", "2"), [
    "dispatch: re-run, an earlier approval could be reused",
  ])
})

test("requires an environment with reviewers and a branch restriction", () => {
  assert.deepEqual(verifyEnvironment(environment), [])
  assert.deepEqual(verifyEnvironment({ name: environment.name, protection_rules: [], deployment_branch_policy: null }), [
    "environment: no required reviewer",
    "environment: any branch can use it",
  ])
  const empty = { ...environment, protection_rules: [{ type: "required_reviewers", reviewers: [] }] }
  assert.deepEqual(verifyEnvironment(empty), ["environment: no required reviewer"])
  assert.deepEqual(verifyEnvironment({ ...environment, deployment_branch_policy: undefined } as any), [
    "environment: any branch can use it",
  ])
  assert.deepEqual(verifyEnvironment({ ...environment, name: "other" }), ["environment: not technical-validation"])
})

test("requires an approval of this environment and no rejection", () => {
  assert.deepEqual(verifyApproval([approval]), [])
  assert.deepEqual(verifyApproval([]), ["approval: not approved"])
  assert.deepEqual(verifyApproval([{ ...approval, environments: [{ name: "other" }] }]), ["approval: not approved"])
  assert.deepEqual(verifyApproval([approval, { ...approval, state: "rejected" }]), ["approval: rejected"])
})

/** The command always uses the real list, so the package is built from this repository. */
function cli(input: { approvals?: unknown; environment?: unknown }, env = {}) {
  root = join(import.meta.dirname, "..")
  rmSync(dir, { recursive: true })
  manifestSha256 = packageFoundation({ root, out: dir, repository, sha, files: PACKAGE_FILES })
  const save = (name: string, content: unknown) => {
    const file = join(base, name)
    writeFileSync(file, JSON.stringify(content))
    return file
  }
  const args = [dir, root, save("run.json", run), save("environment.json", input.environment ?? environment)]
  if (input.approvals) args.push(save("approvals.json", input.approvals))
  return spawnSync(process.execPath, [join(import.meta.dirname, "verify-promotion.mts"), ...args], {
    encoding: "utf8",
    env: {
      GITHUB_REPOSITORY: repository,
      GITHUB_REF: "refs/heads/main",
      GITHUB_REF_PROTECTED: "true",
      GITHUB_RUN_ATTEMPT: "1",
      RUN_ID: "42",
      SHA: sha,
      MANIFEST_SHA256: manifestSha256,
      ...env,
    },
  })
}

test("the command distinguishes a candidate awaiting approval from an approved one", () => {
  const waiting = cli({})
  assert.equal(waiting.status, 0, waiting.stderr)
  assert.match(waiting.stdout, /awaiting approval/i)
  const approved = cli({ approvals: [approval] })
  assert.equal(approved.status, 0, approved.stderr)
  assert.match(approved.stdout, /validated/i)
  assert.match(approved.stdout, /nothing was published/i)
})

test("the command fails without approval and with any mismatched input", () => {
  assert.equal(cli({ approvals: [] }).status, 1)
  for (const env of [{ RUN_ID: "42/../43" }, { SHA: "" }, { MANIFEST_SHA256: "" }, { GITHUB_REF_PROTECTED: "" }, { GITHUB_RUN_ATTEMPT: "2" }]) {
    const result = cli({}, env)
    assert.equal(result.status, 1, JSON.stringify(env))
    assert.equal(result.stdout, "")
  }
})

test("the command says when the approval may not be independent", () => {
  const rules = [{ type: "required_reviewers", prevent_self_review: false, reviewers: [{ type: "User" }] }]
  assert.match(cli({ environment: { ...environment, protection_rules: rules } }).stdout, /not independent/)
  assert.doesNotMatch(cli({}).stdout, /not independent/)
})
