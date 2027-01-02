import { operationsIn } from "./operations"
import { type Problem, pointer } from "./problems"
import type { GameSpec, Phase, Value } from "./spec"

/** The names of the computed values that each one uses, once for each use. */
export type Uses = ReadonlyMap<string, readonly string[]>

export const usesOf = ({ computed }: GameSpec): Uses =>
  new Map(Object.entries(computed).map(([name, value]) => [name, computedIn(value)]))

const computedIn = (value: Value): string[] =>
  [...operationsIn(value, "")].flatMap(([operation]) => (operation.op === "computed" ? [operation.id] : []))

/** The computed values that depend on themselves, not those that only use one of them. */
export function checkComputedCycles(uses: Uses): Problem[] {
  return [...uses.keys()]
    .filter((name) => dependsOnItself(name, uses))
    .map((name) => ({ path: pointer("/computed", name), code: "computed_cycle" }))
}

function dependsOnItself(name: string, uses: Uses): boolean {
  const seen = new Set<string>()
  const pending = [...(uses.get(name) ?? [])]
  for (let used = pending.pop(); used !== undefined; used = pending.pop()) {
    if (used === name) return true
    if (seen.has(used)) continue
    seen.add(used)
    pending.push(...(uses.get(used) ?? []))
  }
  return false
}

/** The phases that come back to themselves without going through a repetition, which has a maximum. */
export function checkPhaseCycles({ phases }: GameSpec): Problem[] {
  const followers = new Map(Object.entries(phases).map(([name, phase]) => [name, followerOf(phase)]))
  return [...followers]
    .filter(([name]) => comesBack(name, followers))
    .map(([name, { field }]) => ({ path: `${pointer("/phases", name)}/${field}`, code: "unbounded_cycle" }))
}

interface Follower {
  readonly name: string | null
  readonly field: "next" | "next/then"
}

/** The phase that comes next without a limit. */
const followerOf = ({ next }: Phase): Follower =>
  next === null || typeof next === "string"
    ? { name: next, field: "next" }
    : { name: next.then, field: "next/then" }

function comesBack(name: string, followers: ReadonlyMap<string, Follower>): boolean {
  let current = followers.get(name)?.name
  // A path longer than the number of phases is going around a cycle that does not include this one.
  for (let steps = 0; steps < followers.size; steps++) {
    if (current === name) return true
    if (current === null || current === undefined) return false
    current = followers.get(current)?.name
  }
  return false
}
