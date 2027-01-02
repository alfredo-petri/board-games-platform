import { canonicalOf } from "./canonical"
import { checkComputedCycles, checkPhaseCycles, usesOf } from "./cycles"
import { parseDocument } from "./document"
import { LIMITS } from "./limits"
import { inOrder, type Problem } from "./problems"
import { checkReferences } from "./references"
import { checkShape } from "./shape"
import type { GameSpec } from "./spec"
import { checkOperations, checkTotals } from "./totals"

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
  for (const check of [checkReferences, checkCyclesAndLimits]) {
    const problems = check(spec)
    if (problems.length > 0) return refuse(problems)
  }
  const canonical = canonicalOf(spec)
  // Without what the canonical text leaves out, such as the sign of zero.
  return { ok: true, spec: JSON.parse(canonical) as GameSpec, canonical }
}

function checkCyclesAndLimits(spec: GameSpec): Problem[] {
  const cycles = checkComputedCycles(usesOf(spec))
  // Computed values in a cycle have no cost to add.
  const operations = cycles.length === 0 ? checkOperations(spec) : []
  return [...checkPhaseCycles(spec), ...cycles, ...checkTotals(spec), ...operations]
}

const refuse = (problems: readonly Problem[]): Reading => ({
  ok: false,
  problems: inOrder(problems).slice(0, LIMITS.problems),
})
