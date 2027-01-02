import Ajv from "ajv/dist/2020"
import { expect, it } from "vitest"
import schema from "../../../../contracts/game-spec/v1.schema.json?raw"
import { cases, documentOf } from "./testing/cases"

const validate = new Ajv({ strict: true, strictRequired: false }).compile(JSON.parse(schema))

it.each(cases.filter((each) => each.schema !== null))("GS20: the schema judges: $name", (each) => {
  expect(validate(JSON.parse(documentOf(each)))).toBe(each.schema)
})
