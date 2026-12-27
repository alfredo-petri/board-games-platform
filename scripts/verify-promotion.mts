import { lstatSync, readFileSync, readdirSync } from "node:fs"
import { join, relative } from "node:path"
import { pathToFileURL } from "node:url"

import {
  FORMAT_VERSION,
  MANIFEST,
  MANIFEST_SUM,
  PACKAGE_FILES,
  isPackagePath,
  manifestJson,
  readSource,
  sha256,
} from "./package-foundation.mts"
import type { Manifest, Source } from "./package-foundation.mts"

const CI_WORKFLOW = ".github/workflows/ci.yml"
const ENVIRONMENT = "technical-validation"

/** Subset of the GitHub API responses that the checks depend on. */
interface Run {
  id: number
  path: string
  event: string
  head_branch: string | null
  head_sha: string
  status: string
  conclusion: string | null
  repository: { full_name: string }
  head_repository: { full_name: string } | null
}
interface Environment {
  name: string
  protection_rules: { type: string; prevent_self_review?: boolean; reviewers?: unknown[] }[]
  deployment_branch_policy: object | null
}
interface Approval {
  state: string
  environments: { name: string }[]
}

const problemsIn = (checks: [ok: boolean, problem: string][]) =>
  checks.filter(([ok]) => !ok).map(([, problem]) => problem)

function sourceDigest(root: string, path: string): string | undefined {
  try {
    return sha256(readSource(root, path))
  } catch {
    return undefined
  }
}

/**
 * The digest identifies what the reviewer approves, but it is typed by whoever starts the promotion.
 * Origin is proven by comparing every file with `root`, a checkout of the commit itself.
 */
export function verifyPackage(
  dir: string,
  expected: Source & { manifestSha256: string; root: string; files?: readonly string[] },
): string[] {
  const { root, files = PACKAGE_FILES } = expected
  const stat = lstatSync(join(dir, MANIFEST), { throwIfNoEntry: false })
  if (!stat) return [`${MANIFEST}: missing from the package`]
  if (!stat.isFile()) return [`${MANIFEST}: not a regular file`]
  const json = readFileSync(join(dir, MANIFEST))
  if (sha256(json) !== expected.manifestSha256) return [`${MANIFEST}: SHA-256 differs from the approved one`]

  const manifest: Manifest = JSON.parse(json.toString())
  const problems = problemsIn([
    [manifest.formatVersion === FORMAT_VERSION, `${MANIFEST}: unsupported format ${manifest.formatVersion}`],
    [manifest.source.sha === expected.sha, `${MANIFEST}: another commit`],
    [manifest.source.repository === expected.repository, `${MANIFEST}: another repository`],
    [manifest.files.length > 0, `${MANIFEST}: no files`],
    [
      JSON.stringify(manifest.files.map(({ path }) => path).sort()) === JSON.stringify([...files].sort()),
      `${MANIFEST}: not the authorized list of files`,
    ],
  ])

  const entries = readdirSync(dir, { recursive: true, withFileTypes: true }).filter((entry) => !entry.isDirectory())
  const present = new Map(entries.map((entry) => [relative(dir, join(entry.parentPath, entry.name)), entry]))
  const sum = present.get(MANIFEST_SUM)
  if (!sum?.isFile() || readFileSync(join(dir, MANIFEST_SUM), "utf8") !== `${sha256(json)}  ${MANIFEST}\n`) {
    problems.push(`${MANIFEST_SUM}: does not match the manifest`)
  }
  present.delete(MANIFEST)
  present.delete(MANIFEST_SUM)

  const listed = new Set<string>()
  for (const { path, sha256: digest } of manifest.files) {
    if (listed.has(path)) problems.push(`${path}: listed more than once`)
    listed.add(path)
    const entry = present.get(path)
    if (!isPackagePath(path)) problems.push(`${path}: path not allowed`)
    else if (!entry) problems.push(`${path}: missing from the package`)
    else if (!entry.isFile()) problems.push(`${path}: not a regular file`)
    else if (sha256(readFileSync(join(dir, path))) !== digest) {
      problems.push(`${path}: content differs from the manifest`)
    } else {
      const committed = sourceDigest(root, path)
      if (committed === undefined) problems.push(`${path}: not in the commit`)
      else if (committed !== digest) problems.push(`${path}: content differs from the commit`)
    }
  }
  for (const path of present.keys()) if (!listed.has(path)) problems.push(`${path}: not in the manifest`)
  if (problems.length === 0 && !json.equals(manifestJson(expected, manifest.files))) {
    problems.push(`${MANIFEST}: not in the canonical form`)
  }
  return problems
}

export function verifyOrigin(run: Run, expected: Source & { runId: string }): string[] {
  const sameRepository = [run.repository, run.head_repository].every(
    (repository) => repository?.full_name === expected.repository,
  )
  return problemsIn([
    [String(run.id) === expected.runId, "run: another id"],
    [sameRepository, "run: another repository"],
    [run.path.split("@")[0] === CI_WORKFLOW, "run: not the CI workflow"],
    [run.event === "push", "run: not a push"],
    [run.head_branch === "main", "run: not on main"],
    [run.head_sha === expected.sha, "run: another commit"],
    [run.status === "completed" && run.conclusion === "success", "run: not successful"],
  ])
}

export function verifyDispatch(ref: string, refProtected: string, attempt: string): string[] {
  return problemsIn([
    [ref === "refs/heads/main", "dispatch: not from main"],
    [refProtected === "true", "dispatch: main is not protected"],
    // The approval history does not tell attempts apart.
    [attempt === "1", "dispatch: re-run, an earlier approval could be reused"],
  ])
}

const reviewRule = (environment: Environment) =>
  environment.protection_rules.find((rule) => rule.type === "required_reviewers" && rule.reviewers?.length)

/** GitHub creates a missing environment without protection, so naming it in the workflow proves nothing. */
export function verifyEnvironment(environment: Environment): string[] {
  return problemsIn([
    [environment.name === ENVIRONMENT, `environment: not ${ENVIRONMENT}`],
    [reviewRule(environment) !== undefined, "environment: no required reviewer"],
    [Boolean(environment.deployment_branch_policy), "environment: any branch can use it"],
  ])
}

export function verifyApproval(approvals: Approval[]): string[] {
  const states = approvals
    .filter(({ environments }) => environments.some(({ name }) => name === ENVIRONMENT))
    .map(({ state }) => state)
  return problemsIn([
    [states.includes("approved"), "approval: not approved"],
    [!states.includes("rejected"), "approval: rejected"],
  ])
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const [dir, root, runFile, environmentFile, approvalsFile] = process.argv.slice(2)
  if (!dir || !root || !runFile || !environmentFile) {
    throw new Error(
      "usage: node scripts/verify-promotion.mts <package> <commit checkout> <run.json> <environment.json> [approvals.json]",
    )
  }
  const read = (file: string) => JSON.parse(readFileSync(file, "utf8"))
  const env = (name: string) => process.env[name] ?? ""
  const source = { repository: env("GITHUB_REPOSITORY"), sha: env("SHA") }
  const environment: Environment = read(environmentFile)

  const problems = [
    ...verifyDispatch(env("GITHUB_REF"), env("GITHUB_REF_PROTECTED"), env("GITHUB_RUN_ATTEMPT")),
    ...verifyOrigin(read(runFile), { ...source, runId: env("RUN_ID") }),
    ...verifyEnvironment(environment),
    ...verifyPackage(dir, { ...source, manifestSha256: env("MANIFEST_SHA256"), root }),
    ...(approvalsFile ? verifyApproval(read(approvalsFile)) : []),
  ]
  for (const problem of problems) console.error(problem)
  if (problems.length > 0) process.exit(1)

  console.log(`### Technical candidate ${approvalsFile ? "validated" : "awaiting approval"}

- Commit: \`${source.sha}\`
- CI run: \`${env("RUN_ID")}\`
- Manifest SHA-256: \`${env("MANIFEST_SHA256")}\`

This is a rehearsal: nothing was published, released or deployed.`)
  if (!reviewRule(environment)?.prevent_self_review) {
    console.log("\nWhoever starts this workflow can also approve it, so the approval is explicit but not independent.")
  }
}
