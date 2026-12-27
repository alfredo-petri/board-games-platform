import { createHash } from "node:crypto"
import { lstatSync, mkdirSync, readFileSync, readdirSync, realpathSync, writeFileSync } from "node:fs"
import { dirname, join, resolve } from "node:path"
import { pathToFileURL } from "node:url"

export const FORMAT_VERSION = 1
export const MANIFEST = "manifest.json"
export const MANIFEST_SUM = "manifest.sha256"

/** The only content that may leave the repository in a package. */
export const PACKAGE_FILES: readonly string[] = [
  "AGENTS.md",
  "README.md",
  "aicontext/INDEX.md",
  "aicontext/agentes.md",
  "aicontext/arquitetura.md",
  "aicontext/decisoes.md",
  "aicontext/desenvolvimento.md",
  "aicontext/infraestrutura.md",
  "aicontext/testes.md",
  "constitution.md",
  "package.json",
  "scripts/check-docs.mts",
  "scripts/limited.sh",
  "scripts/package-foundation.mts",
  "scripts/verify-promotion.mts",
  "specs/000-fundacao.md",
]

export interface Source {
  repository: string
  sha: string
}

export interface Manifest {
  formatVersion: number
  source: Source
  files: { path: string; sha256: string }[]
}

export const sha256 = (content: Buffer) => createHash("sha256").update(content).digest("hex")

/** Relative, without hidden segments, `..`, private content or the names used by the package itself. */
export function isPackagePath(path: string): boolean {
  return (
    /^\w[\w.-]*(\/\w[\w.-]*)*$/.test(path) &&
    path.split("/")[0] !== "private" &&
    path !== MANIFEST &&
    path !== MANIFEST_SUM
  )
}

/** Reads a file of the repository, refusing any path that could lead outside it. */
export function readSource(root: string, path: string): Buffer {
  if (!isPackagePath(path)) throw new Error(`path not allowed: ${path}`)
  const file = join(root, path)
  if (realpathSync(file) !== join(realpathSync(root), path)) throw new Error(`symbolic link: ${path}`)
  if (!lstatSync(file).isFile()) throw new Error(`not a regular file: ${path}`)
  return readFileSync(file)
}

/** Copies the listed files and describes them in a manifest. Returns the SHA-256 of the manifest. */
export function packageFoundation(
  options: Source & { root: string; out: string; files?: readonly string[] },
): string {
  const { root, out, repository, sha, files = PACKAGE_FILES } = options
  if (!/^[0-9a-f]{40}$/.test(sha)) throw new Error(`not a commit SHA: ${sha}`)
  if (!/^[\w.-]+\/[\w.-]+$/.test(repository)) throw new Error(`not a repository: ${repository}`)
  if (files.length === 0) throw new Error("no files to package")
  if (new Set(files).size !== files.length) throw new Error("duplicate path in the list of files")

  const contents = [...files].sort().map((path) => ({ path, content: readSource(root, path) }))

  mkdirSync(out, { recursive: true })
  if (readdirSync(out).length > 0) throw new Error(`output folder is not empty: ${out}`)
  for (const { path, content } of contents) {
    mkdirSync(dirname(join(out, path)), { recursive: true })
    writeFileSync(join(out, path), content)
  }

  const manifest: Manifest = {
    formatVersion: FORMAT_VERSION,
    source: { repository, sha },
    files: contents.map(({ path, content }) => ({ path, sha256: sha256(content) })),
  }
  const json = Buffer.from(`${JSON.stringify(manifest, null, 2)}\n`)
  const digest = sha256(json)
  writeFileSync(join(out, MANIFEST), json)
  writeFileSync(join(out, MANIFEST_SUM), `${digest}  ${MANIFEST}\n`)
  return digest
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const out = process.argv[2]
  if (!out) throw new Error("usage: node scripts/package-foundation.mts <output folder>")
  console.log(
    packageFoundation({
      root: resolve(import.meta.dirname, ".."),
      out,
      repository: process.env.GITHUB_REPOSITORY ?? "",
      sha: process.env.GITHUB_SHA ?? "",
    }),
  )
}
