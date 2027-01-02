import { checkComputedCycles, checkPhaseCycles, usesOf } from "./cycles"
import { parseDocument } from "./document"
import { LIMITS } from "./limits"
import { inOrder, type Problem } from "./problems"
import { checkReferences } from "./references"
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
  const { spec } = shaped
  for (const check of [checkReferences, checkCycles]) {
    const problems = check(spec)
    if (problems.length > 0) return refuse(problems)
  }
  return { ok: true, spec, canonical: "" }
}

const checkCycles = (spec: GameSpec) => [...checkPhaseCycles(spec), ...checkComputedCycles(usesOf(spec))]

const refuse = (problems: readonly Problem[]): Reading => ({
  ok: false,
  problems: inOrder(problems).slice(0, LIMITS.problems),
})
