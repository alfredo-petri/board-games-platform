import { existsSync, readFileSync, readdirSync } from "node:fs"
import { dirname, join, relative, resolve, sep } from "node:path"
import { pathToFileURL } from "node:url"

const INDEX = "aicontext/INDEX.md"
const WORD_LIMIT = 2000
const IGNORED = new Set([".git", "node_modules", "target", "dist"])
const PRIVATE = "private"

function markdownFiles(root: string): string[] {
  const walk = (dir: string): string[] =>
    readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
      if (IGNORED.has(entry.name)) return []
      const path = join(dir, entry.name)
      if (relative(root, path) === PRIVATE) return []
      if (entry.isDirectory()) return walk(path)
      return entry.name.endsWith(".md") ? [relative(root, path)] : []
    })
  return walk(root).sort()
}

function relativeLinks(markdown: string): string[] {
  const prose = markdown.replace(/^```[\s\S]*?^```/gm, "").replace(/`[^`\n]*`/g, "")
  const inline = prose.matchAll(/\]\(<?([^)\s>]+)>?(?:\s+["'][^)]*)?\)/g)
  const references = prose.matchAll(/^\[[^\]^][^\]]*\]:\s*<?([^\s>]+)>?/gm)
  return [...inline, ...references]
    .map((match) => match[1])
    .filter((link) => !/^([a-z][a-z+.-]*:|#)/i.test(link))
}

const target = (file: string, link: string) => join(dirname(file), decodeURI(link.split("#")[0]))

export function checkDocs(root: string): string[] {
  const indexed = new Set(
    relativeLinks(readFileSync(join(root, INDEX), "utf8")).map((link) => target(INDEX, link)),
  )
  const problems: string[] = []

  for (const file of markdownFiles(root)) {
    const content = readFileSync(join(root, file), "utf8")

    for (const link of relativeLinks(content)) {
      const path = target(file, link)
      if (path.split(sep)[0] === PRIVATE) problems.push(`${file}: link to private content ${link}`)
      else if (path.startsWith("..")) problems.push(`${file}: link leaves the repository ${link}`)
      else if (!existsSync(join(root, path))) problems.push(`${file}: broken link ${link}`)
    }

    if (file === INDEX || !/^(aicontext|specs)\//.test(file)) continue
    if (!indexed.has(file)) problems.push(`${file}: missing from ${INDEX}`)
    const words = content.split(/\s+/).filter(Boolean).length
    if (words > WORD_LIMIT) problems.push(`${file}: ${words} words, limit is ${WORD_LIMIT}`)
  }

  return problems
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const problems = checkDocs(resolve(import.meta.dirname, ".."))
  for (const problem of problems) console.error(problem)
  if (problems.length > 0) process.exit(1)
  console.log("Documentation is consistent.")
}
