import { describe, expect, it } from "vitest"
import source from "../../../../contracts/identity.openapi.yaml?raw"
import { readContract } from "../testing/contract"
import { visitFixtures } from "../testing/visits"
import { findProblem } from "./nickname"

const { conforms, resolve, matchesContract } = readContract(source)
const nickname = resolve({ $ref: "#/components/schemas/Nickname" })
const entry = resolve({ $ref: "#/components/schemas/Entry" })

describe("contract of visits", () => {
  it.each(visitFixtures)("I23: the response of $name follows the document", ({ request, response }) => {
    expect(matchesContract(request.method, request.path, response)).toBe(true)
  })

  it("I23: only the fixture answered with 400 sends an invalid entry", () => {
    const entries = visitFixtures.filter(({ request }) => request.method === "POST" && request.body)

    expect(entries.length).toBeGreaterThan(0)
    for (const { name, request, response } of entries) {
      expect(conforms(entry, request.body), name).toBe(response.status !== 400)
    }
  })
})

describe("nickname", () => {
  it.each(["B", "Bia Lua", "José", "李雷", "Bia 🎲", "❤\u{fe0f}", "ã".repeat(30), "🎲".repeat(30)])(
    "I17: the page and the document accept %j",
    (text) => {
      expect(findProblem(text)).toBeUndefined()
      expect(conforms(nickname, text)).toBe(true)
    },
  )

  it.each([
    "a".repeat(31),
    "🎲".repeat(31),
    " ",
    " Bia",
    "Bia ",
    "\u{a0}Bia",
    "Bia\n",
    "Bia\r",
    "Bia\u{2028}",
    "Bi\u{0}a",
    "Bi\na",
    "Bi\u{7f}a",
    "Bi\u{85}a",
    "Bi\u{ad}a",
    "Bi\u{200d}a",
    "\u{202e}Bia",
    "Bi\u{2066}a",
    "\u{2800}",
    "\u{3164}",
    "Bi\u{feff}a",
    "Bi\u{e0041}a",
  ])("I17: the page and the document refuse %j", (text) => {
    expect(findProblem(text)).toBe("visit.name_invalid")
    expect(conforms(nickname, text)).toBe(false)
  })

  it("I17: an empty nickname has its own explanation", () => {
    expect(findProblem("")).toBe("visit.name_required")
  })
})
