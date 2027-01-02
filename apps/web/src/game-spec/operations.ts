import { pointer } from "./problems"
import type { Condition, Effect, GameSpec, Value } from "./spec"

export type Rule = Value | Condition | Effect
export type Operation = Exclude<Rule, number>

/** A rule and where it is. */
export type Located<Node> = readonly [node: Node, path: string]

/** The rule and every operation inside it. */
export function* operationsIn(rule: Rule, path: string): Generator<Located<Operation>> {
  if (typeof rule === "number") return
  yield [rule, path]
  if ("args" in rule) {
    for (const [index, argument] of rule.args.entries()) {
      yield* operationsIn(argument, `${path}/args/${index}`)
    }
  }
  if ("by" in rule) yield* operationsIn(rule.by, `${path}/by`)
  if ("to" in rule) yield* operationsIn(rule.to, `${path}/to`)
  if ("when" in rule && rule.when !== undefined) yield* operationsIn(rule.when, `${path}/when`)
}

/** The rules that a match evaluates. Computed values are evaluated only where one of these uses them. */
export function* rulesOf({ actions, phases, end }: GameSpec): Generator<Located<Rule>> {
  for (const [name, { when, effects }] of Object.entries(actions)) {
    const path = pointer("/actions", name)
    if (when !== undefined) yield [when, `${path}/when`]
    yield* located(effects, `${path}/effects`)
  }
  for (const [name, phase] of Object.entries(phases)) {
    if (phase.mode === "automatic") yield* located(phase.effects, `${pointer("/phases", name)}/effects`)
  }
  for (const [name, { when }] of Object.entries(end.highlights)) {
    yield [when, `${pointer("/end/highlights", name)}/when`]
  }
}

function* located(effects: readonly Effect[], path: string): Generator<Located<Effect>> {
  for (const [index, effect] of effects.entries()) yield [effect, pointer(path, index)]
}
