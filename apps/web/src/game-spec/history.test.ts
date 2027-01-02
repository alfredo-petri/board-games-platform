import { describe, expect, it } from "vitest"
import { EMPTY_HISTORY, findRevision, type History, proposeRevision } from "./history"
import { readGameSpec } from "./read"
import { changed, dice, diceCanonical } from "./testing/cases"

const anotherRule = { set: "/parameters/bonusFace/value", value: 5 }

/** The history after the text, which is the same one if the text is refused. */
function accepted(history: History, text: string): History {
  const proposal = proposeRevision(history, text)
  return proposal.ok ? proposal.history : history
}

describe("GS02: correct and get the next version", () => {
  it("points to the field and accepts the document once it is corrected", () => {
    const first = accepted(EMPTY_HISTORY, dice)
    const wrong = changed(anotherRule, { set: "/actions/rollDie/effects/1/counter", value: "totl" })

    expect(proposeRevision(first, wrong)).toEqual({
      ok: false,
      problems: [{ path: "/actions/rollDie/effects/1/counter", code: "unknown_reference" }],
    })

    const second = accepted(first, changed(anotherRule))
    expect(second.map(({ number }) => number)).toEqual([1, 2])
    expect(findRevision(second, 2)?.canonical).toBe(diceCanonical.replace('"value":6', '"value":5'))
  })
})

describe("GS17: an invalid candidate replaces nothing", () => {
  const candidates: [label: string, text: string, code: string][] = [
    ["invalid reference", changed({ set: "/firstPhase", value: "missing" }), "unknown_reference"],
    ["cycle without a limit", changed({ set: "/phases/roll/next", value: "roll" }), "unbounded_cycle"],
    ["another format", changed({ set: "/formatVersion", value: 2 }), "unsupported_version"],
    ["text that is not JSON", "{", "invalid_json"],
  ]

  it.each(candidates)("keeps the last version: %s", (_, text, code) => {
    const first = accepted(EMPTY_HISTORY, dice)

    expect(proposeRevision(first, text)).toMatchObject({ ok: false, problems: [{ code }] })
    expect(first).toEqual([{ number: 1, text: dice, canonical: diceCanonical }])
  })

  it.each(candidates)("creates no version in an empty history: %s", (_, text, code) => {
    expect(proposeRevision(EMPTY_HISTORY, text)).toMatchObject({ ok: false, problems: [{ code }] })
    expect(EMPTY_HISTORY).toEqual([])
  })
})

describe("GS18: an old version does not change", () => {
  it("keeps the text and the reading that a match fixed", () => {
    const text = `\n${dice}  `
    const first = accepted(EMPTY_HISTORY, text)
    const fixed = findRevision(first, 1)

    const second = accepted(first, changed(anotherRule))

    expect(findRevision(second, 1)).toEqual({ number: 1, text, canonical: diceCanonical })
    expect(findRevision(second, 1)).toEqual(fixed)
    expect(readGameSpec(text)).toMatchObject({ ok: true, canonical: diceCanonical })
    expect(first).toHaveLength(1)
  })

  it("cannot be edited in place", () => {
    const history = accepted(EMPTY_HISTORY, dice)

    expect(history).toHaveLength(1)
    expect(() => Object.assign(history[0] as object, { text: "{}" })).toThrow(TypeError)
    expect(() => (history as unknown[]).pop()).toThrow(TypeError)
  })

  it("finds only the versions that exist", () => {
    const history = accepted(EMPTY_HISTORY, dice)

    expect(findRevision(history, 1)?.number).toBe(1)
    for (const number of [0, 2, -1, 1.5]) expect(findRevision(history, number)).toBeUndefined()
  })
})
