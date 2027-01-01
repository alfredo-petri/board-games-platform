import Ajv from "ajv/dist/2020"
import { describe, expect, it } from "vitest"
import { parse } from "yaml"
import source from "../../../contracts/example-session.openapi.yaml?raw"
import { divergences, fixtures, type ResponseFixture } from "./testing/fixtures"

interface Definition {
  $ref?: string
  [key: string]: unknown
}

const document = parse(source)
const ajv = new Ajv({ strict: true, strictRequired: false })
ajv.addVocabulary(["components", "example"])
ajv.addFormat("uuid", true)
ajv.addFormat("date-time", (text) => {
  const instant = new Date(text)
  return !Number.isNaN(instant.getTime()) && instant.toISOString() === text
})

const conforms = (schema: object, value: unknown) =>
  ajv.validate({ ...schema, components: document.components }, value)

function resolve(node: Definition): Definition {
  if (!node.$ref) return node
  const path = node.$ref.replace("#/", "").split("/")
  return path.reduce<Definition>((parent, key) => parent[key] as Definition, document)
}

function declaredResponse(method: string, path: string, status: number): Definition | undefined {
  const operation = document.paths[path]?.[method.toLowerCase()]
  const declared = operation?.responses[status] ?? document["x-fallback-responses"][status]
  return declared && resolve(declared)
}

function matchesContract(method: string, path: string, { status, headers, body }: ResponseFixture): boolean {
  const declared = declaredResponse(method, path, status)
  if (!declared) return false
  const headersMatch = Object.entries(declared.headers as Record<string, Definition>).every(
    ([name, node]) => {
      const { required, schema } = resolve(node)
      return headers[name] === undefined ? !required : conforms(schema as object, headers[name])
    },
  )
  const content = declared.content as Record<string, { schema: object }>
  const media = content[headers["Content-Type"] ?? ""]
  return headersMatch && media !== undefined && conforms(media.schema, body)
}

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
