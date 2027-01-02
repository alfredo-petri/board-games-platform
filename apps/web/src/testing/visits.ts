import type { Fixture, ResponseFixture } from "./fixtures"

export const visitFixtures = Object.values(
  import.meta.glob<Fixture>("../../../../contracts/identity/*.json", { eager: true, import: "default" }),
)

export function visitFixture(name: string): Fixture {
  const found = visitFixtures.find((candidate) => candidate.name === name)
  if (!found) throw new Error(`unknown fixture: ${name}`)
  return structuredClone(found)
}

/** The active visit under another nickname. */
export function visitOf(nickname: string): ResponseFixture {
  const { response } = visitFixture("read-active")
  return { ...response, body: { ...(response.body as object), nickname } }
}
