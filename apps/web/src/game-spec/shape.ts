import { LIMITS } from "./limits"
import { type Code, type Problem, pointer } from "./problems"
import type { GameSpec } from "./spec"

type Fields = Record<string, unknown>
type Report = (path: string, code: Code, limit?: number) => void
type Check = (node: unknown, path: string, report: Report) => void

export type Shaped =
  | { readonly ok: true; readonly spec: GameSpec }
  | { readonly ok: false; readonly problems: readonly Problem[] }

/** Checks the version and then the fields, types, options, names and ranges. */
export function checkShape(document: unknown): Shaped {
  const problems: Problem[] = []
  const report: Report = (path, code, limit) => {
    // Adding zero takes the sign away from -0, which an author can write as a limit.
    problems.push(limit === undefined ? { path, code } : { path, code, limit: limit + 0 })
  }
  if (!isObject(document)) report("", "expected_object")
  else if (isSupported(document, report)) gameSpec(document, "", report)
  return problems.length === 0 ? { ok: true, spec: document as GameSpec } : { ok: false, problems }
}

/** In another format, no other field can be judged. */
function isSupported(document: Fields, report: Report): boolean {
  const path = "/formatVersion"
  const version = own(document, "formatVersion")
  if (version === undefined) report(path, "missing_field")
  else if (!Number.isInteger(version)) report(path, "expected_integer")
  else if (version !== 1) report(path, "unsupported_version", 1)
  return version === 1
}

const isObject = (node: unknown): node is Fields =>
  typeof node === "object" && node !== null && !Array.isArray(node)

const own = (fields: Fields, key: string) => (Object.hasOwn(fields, key) ? fields[key] : undefined)

const checked: Check = () => {}

const boolean: Check = (node, path, report) => {
  if (typeof node !== "boolean") report(path, "expected_boolean")
}

const isWithin = (node: unknown, min: number, max: number): node is number =>
  typeof node === "number" && Number.isInteger(node) && node >= min && node <= max

const integer =
  (min: number, max: number): Check =>
  (node, path, report) => {
    if (typeof node !== "number" || !Number.isInteger(node)) report(path, "expected_integer")
    else if (node < min) report(path, "below_minimum", min)
    else if (node > max) report(path, "above_maximum", max)
  }

const number = integer(-LIMITS.number, LIMITS.number)

const isId = (text: string) => /^[a-z][a-zA-Z0-9]{0,39}$/.test(text)

const id: Check = (node, path, report) => {
  if (typeof node !== "string") report(path, "expected_text")
  else if (!isId(node)) report(path, "invalid_id")
}

const title: Check = (node, path, report) => {
  if (typeof node !== "string") report(path, "expected_text")
  else if (!isTitle(node)) report(path, "invalid_text")
}

function isTitle(text: string): boolean {
  const points = [...text]
  return (
    points.length >= 1 &&
    points.length <= LIMITS.title &&
    !points.some(isControl) &&
    points.at(0) !== " " &&
    points.at(-1) !== " "
  )
}

const isControl = (point: string) => point <= "\u001f" || (point >= "\u007f" && point <= "\u009f")

const option =
  (options: readonly string[], unknown: Code = "unknown_option"): Check =>
  (node, path, report) => {
    if (typeof node !== "string") report(path, "expected_text")
    else if (!options.includes(node)) report(path, unknown)
  }

const object =
  (fields: Record<string, Check>, optional: readonly string[] = []): Check =>
  (node, path, report) => {
    if (!isObject(node)) {
      report(path, "expected_object")
      return
    }
    for (const key of Object.keys(node)) {
      if (!Object.hasOwn(fields, key)) report(pointer(path, key), "unknown_field")
    }
    for (const [key, check] of Object.entries(fields)) {
      if (Object.hasOwn(node, key)) check(node[key], pointer(path, key), report)
      else if (!optional.includes(key)) report(pointer(path, key), "missing_field")
    }
  }

/** Items that the author named. */
const items =
  (check: Check): Check =>
  (node, path, report) => {
    if (!isObject(node)) {
      report(path, "expected_object")
      return
    }
    for (const [key, item] of Object.entries(node)) {
      if (!isId(key)) report(pointer(path, key), "invalid_id")
      check(item, pointer(path, key), report)
    }
  }

const list =
  (check: Check, min: number, max = Number.POSITIVE_INFINITY): Check =>
  (node, path, report) => {
    if (!Array.isArray(node)) {
      report(path, "expected_list")
      return
    }
    if (node.length < min) report(path, "too_few_items", min)
    if (node.length > max) report(path, "too_many_items", max)
    for (const [index, item] of node.entries()) check(item, pointer(path, index), report)
  }

/** An object whose other fields depend on one of them. Without it, they cannot be judged. */
const variant =
  (
    field: string,
    variants: Record<string, Check>,
    unknown: (name: string) => Code = () => "unknown_option",
    expected: Code = "expected_object",
  ): Check =>
  (node, path, report) => {
    if (!isObject(node)) {
      report(path, expected)
      return
    }
    const name = own(node, field)
    if (name === undefined) report(pointer(path, field), "missing_field")
    else if (typeof name !== "string") report(pointer(path, field), "expected_text")
    else if (!Object.hasOwn(variants, name)) report(pointer(path, field), unknown(name))
    else variants[name]?.(node, path, report)
  }

const operation = (fields: Record<string, Check>, optional?: readonly string[]) =>
  object({ op: checked, ...fields }, optional)

/** Reserved until the proof of a challenge is decided. */
const UNAVAILABLE = ["verdict"]

function unknownOperation(name: string): Code {
  if (UNAVAILABLE.includes(name)) return "unavailable_operation"
  const exists = [VALUES, CONDITIONS, EFFECTS].some((operations) => Object.hasOwn(operations, name))
  return exists ? "misplaced_operation" : "unknown_operation"
}

const value: Check = (node, path, report) => {
  if (typeof node === "number") number(node, path, report)
  else variant("op", VALUES, unknownOperation, "expected_value")(node, path, report)
}

const condition: Check = (node, path, report) =>
  variant("op", CONDITIONS, unknownOperation, "expected_condition")(node, path, report)

const pair = operation({ args: list(value, 2, 2) })
const named = operation({ id })

const VALUES: Record<string, Check> = {
  parameter: named,
  counter: named,
  computed: named,
  played: named,
  highest: operation({ id, among: option(["all", "others"]) }),
  add: operation({ args: list(value, LIMITS.terms.min, LIMITS.terms.max) }),
  subtract: pair,
  multiply: pair,
}

const several = operation({ args: list(condition, LIMITS.terms.min, LIMITS.terms.max) })

const CONDITIONS: Record<string, Check> = {
  equal: pair,
  less: pair,
  all: several,
  any: several,
  not: operation({ args: list(condition, 1, 1) }),
}

const EFFECTS: Record<string, Check> = {
  roll: operation({ component: id, into: id, when: condition }, ["when"]),
  increase: operation({ counter: id, by: value, when: condition }, ["when"]),
  set: operation({ counter: id, to: value, when: condition }, ["when"]),
}

const effects = list(variant("op", EFFECTS, unknownOperation), 1)

const seats: Check = (node, path, report) => {
  const { min, max } = LIMITS.seats
  object({ min: integer(min, max), max: integer(min, max) })(node, path, report)
  if (!isObject(node) || !isWithin(node.min, min, max) || !isWithin(node.max, min, max)) return
  if (node.max < node.min) report(pointer(path, "max"), "below_minimum", node.min)
}

const parameter: Check = (node, path, report) => {
  object({ value: number, min: number, max: number, variable: boolean })(node, path, report)
  const { number: limit } = LIMITS
  if (!isObject(node) || !isWithin(node.min, -limit, limit) || !isWithin(node.max, -limit, limit)) return
  if (node.max < node.min) report(pointer(path, "max"), "below_minimum", node.min)
  else if (isWithin(node.value, -limit, limit)) {
    integer(node.min, node.max)(node.value, pointer(path, "value"), report)
  }
}

const component = variant("kind", {
  die: object({
    kind: checked,
    sides: integer(LIMITS.sides.min, LIMITS.sides.max),
    count: integer(1, LIMITS.pieces),
    resource: option(["die-plain"], "unauthorized_resource"),
  }),
})

const target: Check = (node, path, report) => {
  if (typeof node === "string") id(node, path, report)
  else if (node !== null) report(path, "expected_next")
}

// biome-ignore lint/suspicious/noThenProperty: a field of the contract, in an object that is never awaited.
const repetition = object({ repeat: id, max: integer(1, LIMITS.repeats), then: target })

const next: Check = (node, path, report) =>
  isObject(node) ? repetition(node, path, report) : target(node, path, report)

const phaseActions: Check = (node, path, report) => {
  list(id, 1)(node, path, report)
  if (!Array.isArray(node)) return
  const seen = new Set<string>()
  for (const [index, name] of node.entries()) {
    if (typeof name !== "string" || !isId(name)) continue
    if (seen.has(name)) report(pointer(path, index), "duplicate_item")
    seen.add(name)
  }
}

const gameSpec = object({
  formatVersion: checked,
  name: title,
  seats,
  parameters: items(parameter),
  components: items(component),
  counters: items(object({ owner: option(["seat"]), visibility: option(["public"]), initial: number })),
  computed: items(value),
  actions: items(object({ when: condition, effects }, ["when"])),
  phases: items(
    variant("mode", {
      turns: object({ mode: checked, actions: phaseActions, next }),
      automatic: object({ mode: checked, effects, next }),
    }),
  ),
  firstPhase: id,
  end: object({
    ranking: object({
      counter: id,
      order: option(["highest", "lowest"]),
      tie: option(["shared"]),
    }),
    highlights: items(object({ when: condition })),
  }),
})
