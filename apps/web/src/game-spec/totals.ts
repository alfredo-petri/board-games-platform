import { type Uses, usesOf } from "./cycles"
import { LIMITS } from "./limits"
import { operationsIn, type Rule, rulesOf } from "./operations"
import { type Code, type Problem, pointer } from "./problems"
import type { GameSpec } from "./spec"

/** The limits of the collections and of the whole document, except the operations. */
export function checkTotals({ actions, components, phases }: GameSpec): Problem[] {
  const problems: Problem[] = []
  const atMost = (limit: number, amount: number, path: string, code: Code) => {
    if (amount > limit) problems.push({ path, code, limit })
  }
  atMost(LIMITS.phases, Object.keys(phases).length, "/phases", "too_many_items")
  atMost(LIMITS.actions, Object.keys(actions).length, "/actions", "too_many_items")
  for (const [name, { effects }] of Object.entries(actions)) {
    atMost(LIMITS.effects, effects.length, `${pointer("/actions", name)}/effects`, "too_many_items")
  }
  let repeats = 0
  for (const [name, phase] of Object.entries(phases)) {
    if (phase.mode === "automatic") {
      atMost(LIMITS.effects, phase.effects.length, `${pointer("/phases", name)}/effects`, "too_many_items")
    }
    if (typeof phase.next === "object" && phase.next !== null) repeats += phase.next.max
  }
  atMost(LIMITS.repeats, repeats, "/phases", "too_many_repeats")
  const pieces = Object.values(components).reduce((total, { count }) => total + count, 0)
  atMost(LIMITS.pieces, pieces, "/components", "too_many_pieces")
  return problems
}

/** What a match evaluates, with each computed value counted again at each use. It must have no cycle. */
export function checkOperations(spec: GameSpec): Problem[] {
  const costs = costsOf(spec)
  let total = 0
  for (const [rule, path] of rulesOf(spec)) total = capped(total + costOf(rule, path, costs))
  return total > LIMITS.operations
    ? [{ path: "", code: "too_many_operations", limit: LIMITS.operations }]
    : []
}

/** One more than the limit says enough. Without this, the sum would go beyond any integer. */
const capped = (amount: number) => Math.min(amount, LIMITS.operations + 1)

function costOf(rule: Rule, path: string, costs: ReadonlyMap<string, number>): number {
  let cost = 0
  for (const [operation] of operationsIn(rule, path)) {
    cost = capped(cost + 1 + (operation.op === "computed" ? (costs.get(operation.id) ?? 0) : 0))
  }
  return cost
}

/** Costs each computed value once, after the ones it uses. A long chain must not become deep recursion. */
function costsOf(spec: GameSpec): ReadonlyMap<string, number> {
  const uses = usesOf(spec)
  const costs = new Map<string, number>()
  const users = usersOf(uses)
  const missing = new Map([...uses].map(([name, used]) => [name, used.length]))
  const ready = [...uses.keys()].filter((name) => missing.get(name) === 0)
  for (let name = ready.pop(); name !== undefined; name = ready.pop()) {
    costs.set(name, costOf(spec.computed[name] ?? 0, "", costs))
    for (const user of users.get(name) ?? []) {
      const left = (missing.get(user) ?? 0) - 1
      missing.set(user, left)
      if (left === 0) ready.push(user)
    }
  }
  return costs
}

/** The computed values that use each one, once for each use. */
function usersOf(uses: Uses): ReadonlyMap<string, readonly string[]> {
  const users = new Map<string, string[]>([...uses.keys()].map((name) => [name, []]))
  for (const [user, used] of uses) for (const name of used) users.get(name)?.push(user)
  return users
}
