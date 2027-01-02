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
  "aicontext/modulos/acessibilidade.md",
  "aicontext/modulos/avaliacao.md",
  "aicontext/modulos/criacao.md",
  "aicontext/modulos/expedicao.md",
  "aicontext/modulos/identidade.md",
  "aicontext/modulos/mesa.md",
  "aicontext/modulos/permissoes.md",
  "aicontext/modulos/privacidade.md",
  "aicontext/modulos/sessao-exemplo.md",
  "aicontext/testes.md",
  "constitution.md",
  "contracts/example-session.openapi.yaml",
  "contracts/fixtures/get-internal-error.json",
  "contracts/fixtures/get-missing-reference.json",
  "contracts/fixtures/get-padded-reference.json",
  "contracts/fixtures/get-recorded.json",
  "contracts/fixtures/get-short-reference.json",
  "contracts/fixtures/get-unavailable.json",
  "contracts/fixtures/get-unknown.json",
  "contracts/fixtures/health-method-not-allowed.json",
  "contracts/fixtures/live.json",
  "contracts/fixtures/method-not-allowed.json",
  "contracts/fixtures/not-ready.json",
  "contracts/fixtures/put-created.json",
  "contracts/fixtures/put-duplicate-reference.json",
  "contracts/fixtures/put-internal-error.json",
  "contracts/fixtures/put-invalid-alphabet.json",
  "contracts/fixtures/put-noncanonical-reference.json",
  "contracts/fixtures/put-repeated.json",
  "contracts/fixtures/put-unconfirmed.json",
  "contracts/fixtures/put-unexpected-body.json",
  "contracts/fixtures/ready.json",
  "contracts/fixtures/route-not-found.json",
  "contracts/identity.openapi.yaml",
  "contracts/identity/enter-created.json",
  "contracts/identity/enter-cross-origin.json",
  "contracts/identity/enter-invalid-nickname.json",
  "contracts/identity/enter-invite-expired.json",
  "contracts/identity/enter-invite-invalid.json",
  "contracts/identity/enter-repeated.json",
  "contracts/identity/enter-unconfirmed.json",
  "contracts/identity/enter-visit-active.json",
  "contracts/identity/leave-erased.json",
  "contracts/identity/project-account-required.json",
  "contracts/identity/read-active.json",
  "contracts/identity/read-internal-error.json",
  "contracts/identity/read-session-required.json",
  "contracts/identity/rename-saved.json",
  "contracts/identity/visit-method-not-allowed.json",
  "package.json",
  "scripts/check-docs.mts",
  "scripts/limited.sh",
  "scripts/package-foundation.mts",
  "scripts/verify-promotion.mts",
  "specs/000-fundacao.md",
  "specs/001-cenarios-criar.md",
  "specs/001-cenarios-jogar.md",
  "specs/001-piloto.md",
  "specs/002-cenarios-avaliacao.md",
  "specs/002-protocolo-avaliacao.md",
  "specs/003-jornadas-acessiveis.md",
  "specs/003-roteiro-criar.md",
  "specs/003-roteiro-jogar.md",
  "specs/003-roteiro-revisao.md",
  "specs/004-cenarios-expedicao.md",
  "specs/004-expedicao.md",
  "specs/004-partida-narrada.md",
  "specs/005-cenarios-sessao.md",
  "specs/005-sessao-recuperavel.md",
  "specs/006-cenarios-identidade.md",
  "specs/006-identidade.md",
  "specs/006-tela-visita.md",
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

/** The single byte representation of a package: fixed fields, sorted paths. */
export function manifestJson({ repository, sha }: Source, files: Manifest["files"]): Buffer {
  const manifest: Manifest = {
    formatVersion: FORMAT_VERSION,
    source: { repository, sha },
    files: files
      .map(({ path, sha256 }) => ({ path, sha256 }))
      .sort((a, b) => (a.path < b.path ? -1 : 1)),
  }
  return Buffer.from(`${JSON.stringify(manifest, null, 2)}\n`)
}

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

  const contents = files.map((path) => ({ path, content: readSource(root, path) }))

  mkdirSync(out, { recursive: true })
  if (readdirSync(out).length > 0) throw new Error(`output folder is not empty: ${out}`)
  for (const { path, content } of contents) {
    mkdirSync(dirname(join(out, path)), { recursive: true })
    writeFileSync(join(out, path), content)
  }

  const json = manifestJson(
    { repository, sha },
    contents.map(({ path, content }) => ({ path, sha256: sha256(content) })),
  )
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
