import { parseDocument } from "./document"
import { LIMITS } from "./limits"
import { inOrder, type Problem } from "./problems"
import { checkShape } from "./shape"
import type { GameSpec } from "./spec"

export type Reading =
  | { readonly ok: true; readonly spec: GameSpec; readonly canonical: string }
  | { readonly ok: false; readonly problems: readonly Problem[] }

/** Reads the text of a game description, or tells which fields prevent it. */
export function readGameSpec(text: string): Reading {
  const parsed = parseDocument(text)
  if (!parsed.ok) return refuse([parsed.problem])
  const shaped = checkShape(parsed.document)
  if (!shaped.ok) return refuse(shaped.problems)
  return { ok: true, spec: shaped.spec, canonical: "" }
}

const refuse = (problems: readonly Problem[]): Reading => ({
  ok: false,
  problems: inOrder(problems).slice(0, LIMITS.problems),
})
