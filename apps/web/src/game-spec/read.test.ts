import { describe, expect, it } from "vitest"
import { CODES } from "./problems"
import { readGameSpec } from "./read"
import { cases, casesOf, codes, documentOf, expectedReading } from "./testing/cases"

const scenarios: [id: string, rule: string][] = [
  ["GS01", "a valid document has one canonical reading"],
  ["GS03", "a name must exist in the right section"],
  ["GS04", "no cycle goes on without a limit"],
  ["GS05", "only format 1 is read"],
  ["GS06", "code is never a rule"],
  ["GS07", "only resources of the catalog are accepted"],
  ["GS08", "each field has one shape"],
  ["GS09", "each number has its range"],
  ["GS10", "the document has a size and a depth"],
  ["GS11", "the collections have limits"],
  ["GS12", "the operations are counted at each use"],
  ["GS13", "the errors have an order and a limit"],
  ["GS14", "numbers are read as in Rust"],
  ["GS15", "text is read as in Rust"],
  ["GS16", "a stage with errors stops the next ones"],
]

describe.each(scenarios)("%s: %s", (id) => {
  it.each(casesOf(id))("$name", (each) => {
    const reading = readGameSpec(documentOf(each))

    if (each.errors.length > 0) {
      expect(reading).toEqual({ ok: false, problems: each.errors })
      return
    }
    expect(reading).toMatchObject({ ok: true })
    const expected = expectedReading(each)
    if (expected !== undefined && reading.ok) expect(reading.canonical).toBe(expected)
  })
})

describe("GS20: the cases and the code agree", () => {
  it("has the codes of the contract, in the same order", () => {
    expect(CODES).toEqual(codes)
  })

  it("has a case for each code and a scenario for each case", () => {
    const used = new Set(cases.flatMap(({ errors }) => errors.map(({ code }) => code)))

    expect([...used].sort()).toEqual([...codes].sort())
    expect([...new Set(cases.map(({ scenario }) => scenario))]).toEqual(scenarios.map(([id]) => id))
  })

  it("reads the canonical text as itself", () => {
    const readings = cases.filter(({ reading }) => reading !== undefined).map(expectedReading)

    expect(readings.length).toBeGreaterThan(0)
    for (const text of readings) expect(readGameSpec(text as string)).toMatchObject({ canonical: text })
  })
})
