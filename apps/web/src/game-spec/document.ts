import { LIMITS } from "./limits"
import type { Problem } from "./problems"

export type Parsed =
  { readonly ok: true; readonly document: unknown } | { readonly ok: false; readonly problem: Problem }

/** Reads the JSON, with the same result as the reader in Rust. */
export function parseDocument(text: string): Parsed {
  if (isTooLarge(text)) return refuse("document_too_large", LIMITS.bytes)
  if (depthOf(text) > LIMITS.depth) return refuse("document_too_deep", LIMITS.depth)
  try {
    const document: unknown = JSON.parse(text)
    return isPortable(text) ? { ok: true, document } : refuse("invalid_json")
  } catch {
    return refuse("invalid_json")
  }
}

function refuse(code: Problem["code"], limit?: number): Parsed {
  return { ok: false, problem: limit === undefined ? { path: "", code } : { path: "", code, limit } }
}

const isTooLarge = (text: string) =>
  text.length > LIMITS.bytes || new TextEncoder().encode(text).length > LIMITS.bytes

/** The deepest level of objects and lists, counted before the JSON is read. */
function depthOf(text: string): number {
  let depth = 0
  let deepest = 0
  let quoted = false
  for (let index = 0; index < text.length; index++) {
    const character = text[index]
    if (quoted) {
      if (character === "\\") index++
      else if (character === '"') quoted = false
    } else if (character === '"') {
      quoted = true
    } else if (character === "{" || character === "[") {
      depth++
      deepest = Math.max(deepest, depth)
    } else if ((character === "}" || character === "]") && depth > 0) {
      depth--
    }
  }
  return deepest
}

/**
 * `JSON.parse` accepts half of a surrogate pair and turns large numbers into infinity. Serde refuses both, even
 * in a repeated field, which is no longer in the parsed document. The text must already be valid JSON.
 */
function isPortable(text: string): boolean {
  if (!text.isWellFormed()) return false
  const tokens: string[] = text.match(/"(?:\\.|[^"\\])*"|[-\d][-+.\deE]*/g) ?? []
  return tokens.every((token) => {
    if (!token.startsWith('"')) return Number.isFinite(Number(token))
    return !token.includes("\\u") || (JSON.parse(token) as string).isWellFormed()
  })
}
