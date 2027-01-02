import { type Operation, operationsIn, rulesOf } from "./operations"
import { type Problem, pointer } from "./problems"
import type { GameSpec } from "./spec"

type Section = "parameters" | "components" | "counters" | "computed" | "actions" | "phases"
type Reference = readonly [section: Section, name: string, path: string]

/** Every name must exist in its section. */
export function checkReferences(spec: GameSpec): Problem[] {
  return [...referencesOf(spec)]
    .filter(([section, name]) => !Object.hasOwn(spec[section], name))
    .map(([, , path]) => ({ path, code: "unknown_reference" }))
}

function* referencesOf(spec: GameSpec): Generator<Reference> {
  yield ["phases", spec.firstPhase, "/firstPhase"]
  yield ["counters", spec.end.ranking.counter, "/end/ranking/counter"]
  for (const [name, phase] of Object.entries(spec.phases)) {
    yield* phaseReferences(phase, pointer("/phases", name))
  }
  for (const [name, value] of Object.entries(spec.computed)) {
    yield* ruleReferences(value, pointer("/computed", name))
  }
  for (const [rule, path] of rulesOf(spec)) yield* ruleReferences(rule, path)
}

function* phaseReferences(phase: GameSpec["phases"][string], path: string): Generator<Reference> {
  if (phase.mode === "turns") {
    for (const [index, name] of phase.actions.entries()) yield ["actions", name, `${path}/actions/${index}`]
  }
  const { next } = phase
  if (typeof next === "string") yield ["phases", next, `${path}/next`]
  else if (next !== null) {
    yield ["phases", next.repeat, `${path}/next/repeat`]
    if (next.then !== null) yield ["phases", next.then, `${path}/next/then`]
  }
}

function* ruleReferences(...rule: Parameters<typeof operationsIn>): Generator<Reference> {
  for (const [operation, path] of operationsIn(...rule)) yield* operationReferences(operation, path)
}

function* operationReferences(operation: Operation, path: string): Generator<Reference> {
  switch (operation.op) {
    case "parameter":
      yield ["parameters", operation.id, `${path}/id`]
      break
    case "counter":
    case "highest":
      yield ["counters", operation.id, `${path}/id`]
      break
    case "computed":
      yield ["computed", operation.id, `${path}/id`]
      break
    case "played":
      yield ["phases", operation.id, `${path}/id`]
      break
    case "roll":
      yield ["components", operation.component, `${path}/component`]
      yield ["counters", operation.into, `${path}/into`]
      break
    case "increase":
    case "set":
      yield ["counters", operation.counter, `${path}/counter`]
      break
  }
}
