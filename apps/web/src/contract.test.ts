import { describe, expect, it } from "vitest"
import source from "../../../contracts/example-session.openapi.yaml?raw"
import { readContract } from "./testing/contract"
import { divergences, fixtures } from "./testing/fixtures"

const { conforms, resolve, matchesContract } = readContract(source)

describe("contract", () => {
  it.each(fixtures)("S18: the response of $name follows the OpenAPI document", ({ request, response }) => {
    expect(matchesContract(request.method, request.path, response)).toBe(true)
  })

  it("S18: only the fixtures answered with 400 send an invalid request", () => {
    const { name, schema } = resolve({ $ref: "#/components/parameters/Reference" })
    const toSession = fixtures.filter(
      ({ request }) => request.path === "/api/v1/example-session" && request.method !== "POST",
    )

    expect(toSession.length).toBeGreaterThan(0)
    for (const { name: fixtureName, request, response } of toSession) {
      const values = request.headers[name as string] ?? []
      const valid = values.length === 1 && conforms(schema as object, values[0]) && !("body" in request)
      expect(valid, fixtureName).toBe(response.status !== 400)
    }
  })

  it.each(divergences)("S18: the OpenAPI document also rejects $label", ({ method, path, response }) => {
    expect(matchesContract(method, path, response)).toBe(false)
  })
})
