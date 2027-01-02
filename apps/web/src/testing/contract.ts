import Ajv from "ajv/dist/2020"
import { parse } from "yaml"
import type { ResponseFixture } from "./fixtures"

interface Definition {
  $ref?: string
  [key: string]: unknown
}

/** Checks values against the OpenAPI document with this source. */
export function readContract(source: string) {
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

  function matchesContract(
    method: string,
    path: string,
    { status, headers, body }: ResponseFixture,
  ): boolean {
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

  return { conforms, resolve, matchesContract }
}
