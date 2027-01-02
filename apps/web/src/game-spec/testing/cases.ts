import casesText from "../../../../../contracts/game-spec/cases.json?raw"
import canonicalText from "../../../../../contracts/game-spec/dice.canonical.json?raw"
import diceText from "../../../../../contracts/game-spec/dice.json?raw"
import type { Problem } from "../problems"

type Change =
  | { set: string; value: unknown }
  | { remove: string }
  | { fill: string; upTo: number; value: unknown }
  | { chain: string; upTo: number }

export interface Case {
  scenario: string
  name: string
  changes?: Change[]
  replace?: [from: string, to: string]
  text?: string
  padTo?: number
  nest?: number
  /** Whether the JSON Schema accepts the document. Null when it is never read as JSON. */
  schema: boolean | null
  reading?: string
  errors: Problem[]
}

type Container = Record<string, unknown>

export const dice = diceText
export const diceCanonical = canonicalText.trimEnd()

export const { codes, cases } = JSON.parse(casesText) as { codes: string[]; cases: Case[] }

export const casesOf = (scenario: string) => cases.filter((each) => each.scenario === scenario)

/** The canonical reading that the case expects, when it has one. */
export const expectedReading = ({ reading }: Case) => (reading === "dice" ? diceCanonical : reading)

/** The text of the document that the case describes. */
export function documentOf({ name, changes, replace, text, padTo, nest }: Case): string {
  if (changes) return changed(...changes)
  if (replace) return replaced(...replace)
  if (padTo !== undefined) return dice + " ".repeat(padTo - new TextEncoder().encode(dice).length)
  if (nest !== undefined) return "[".repeat(nest) + "]".repeat(nest)
  if (text === undefined) throw new Error(`no document in the case: ${name}`)
  return text
}

/** The dice example with one part of its text replaced. */
export function replaced(from: string, to: string): string {
  if (dice.split(from).length !== 2) throw new Error(`not exactly once in the example: ${from}`)
  return dice.replace(from, () => to)
}

/** The dice example after the changes. */
export function changed(...changes: Change[]): string {
  const document: unknown = JSON.parse(dice)
  for (const change of changes) apply(document, change)
  return JSON.stringify(document)
}

function apply(document: unknown, change: Change) {
  if ("set" in change) {
    const [parent, key] = parentOf(document, change.set)
    // A plain assignment to `__proto__` would not create a field.
    Object.defineProperty(parent, key, {
      value: change.value,
      configurable: true,
      enumerable: true,
      writable: true,
    })
  } else if ("remove" in change) {
    const [parent, key] = parentOf(document, change.remove)
    if (!Object.hasOwn(parent, key)) throw new Error(`nothing to remove: ${change.remove}`)
    delete parent[key]
  } else if ("fill" in change) {
    fill(containerAt(document, keysOf(change.fill)), change.upTo, change.value)
  } else {
    const computed = containerAt(document, keysOf(change.chain))
    for (let number = 1; number <= change.upTo; number++) {
      const next = { op: "computed", id: `link${number + 1}` }
      computed[`link${number}`] = number < change.upTo ? next : 1
    }
  }
}

function fill(target: Container, upTo: number, value: unknown) {
  if (Array.isArray(target)) {
    while (target.length < upTo) target.push(structuredClone(value))
    return
  }
  for (let number = 1; Object.keys(target).length < upTo; number++)
    target[`extra${number}`] = structuredClone(value)
}

const keysOf = (path: string) =>
  path
    .split("/")
    .slice(1)
    .map((key) => key.replaceAll("~1", "/").replaceAll("~0", "~"))

function parentOf(document: unknown, path: string): [parent: Container, key: string] {
  const keys = keysOf(path)
  const key = keys.pop()
  if (key === undefined) throw new Error("the document itself cannot be changed")
  return [containerAt(document, keys), key]
}

function containerAt(document: unknown, keys: string[]): Container {
  let node = document
  for (const key of keys) node = (node as Container)[key]
  if (typeof node !== "object" || node === null) throw new Error(`not a container: /${keys.join("/")}`)
  return node as Container
}
