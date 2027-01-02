export interface ResponseFixture {
  status: number
  headers: Record<string, string>
  body: unknown
}

export interface Fixture {
  name: string
  request: { method: string; path: string; headers: Record<string, string[]>; body?: unknown }
  response: ResponseFixture
}

export const fixtures = Object.values(
  import.meta.glob<Fixture>("../../../../contracts/fixtures/*.json", { eager: true, import: "default" }),
)

export function fixture(name: string): Fixture {
  const found = fixtures.find((candidate) => candidate.name === name)
  if (!found) throw new Error(`unknown fixture: ${name}`)
  return structuredClone(found)
}

export const toResponse = ({ status, headers, body }: ResponseFixture) =>
  new Response(JSON.stringify(body), { status, headers })

type Fields = Record<string, unknown>

const status = (value: number) => (response: ResponseFixture) => {
  response.status = value
}
const header = (name: string, value?: string) => (response: ResponseFixture) => {
  if (value === undefined) delete response.headers[name]
  else response.headers[name] = value
}
const body = (value: unknown) => (response: ResponseFixture) => {
  response.body = value
}
const field = (name: string, value: unknown) => (response: ResponseFixture) => {
  response.body = { ...(response.body as Fields), [name]: value }
}
const state = (name: string, value: unknown) => (response: ResponseFixture) => {
  const session = response.body as { state: Fields }
  response.body = { ...session, state: { ...session.state, [name]: value } }
}
const without = (name: string) => (response: ResponseFixture) => {
  const { [name]: _, ...rest } = response.body as Fields
  response.body = rest
}

/** Each entry breaks exactly one rule of the contract in an otherwise valid response. */
const changes: [label: string, source: string, change: (response: ResponseFixture) => void][] = [
  ["status: success outside the contract", "put-created", status(202)],
  ["status: 201 to a GET", "get-recorded", status(201)],
  ["status: session as an error", "get-recorded", status(503)],
  ["status: error as a success", "get-unknown", status(200)],
  ["status: another one for the code", "put-internal-error", status(503)],
  ["code: another one for the status", "put-unconfirmed", field("code", "internal_error")],
  ["code: unknown", "get-unknown", field("code", "gone")],
  [
    "code: missing session to a PUT",
    "put-unconfirmed",
    (response) => Object.assign(response, fixture("get-unknown").response),
  ],
  ["type: null body", "get-recorded", body(null)],
  ["type: list body", "get-recorded", body([])],
  ["type: text body", "get-unknown", body("session_not_found")],
  ["type: numeric id", "get-recorded", field("id", 1)],
  ["type: null state", "get-recorded", field("state", null)],
  ["type: text square", "get-recorded", state("square", "7")],
  ["type: text version", "get-recorded", field("formatVersion", "1")],
  ["type: numeric instant", "get-recorded", field("createdAt", 1798804800123)],
  ["limit: uppercase id", "get-recorded", field("id", "00000000-0000-4000-8000-00000000000A")],
  ["limit: id of another UUID version", "get-recorded", field("id", "00000000-0000-1000-8000-000000000001")],
  ["limit: name outside the list", "get-recorded", field("name", "Vento 42")],
  ["limit: name numbered zero", "get-recorded", field("name", "Brisa 0")],
  ["limit: name numbered one hundred", "get-recorded", field("name", "Brisa 100")],
  ["limit: unknown pawn color", "get-recorded", state("pawnColor", "yellow")],
  ["limit: square zero", "get-recorded", state("square", 0)],
  ["limit: square twenty-one", "get-recorded", state("square", 21)],
  ["limit: fractional square", "get-recorded", state("square", 7.5)],
  ["limit: another version", "get-recorded", field("formatVersion", 2)],
  ["limit: instant without milliseconds", "get-recorded", field("createdAt", "2027-01-01T12:00:00Z")],
  ["limit: instant with an offset", "get-recorded", field("createdAt", "2027-01-01T12:00:00.123+00:00")],
  ["limit: hour twenty-four", "get-recorded", field("createdAt", "2027-01-01T24:00:00.000Z")],
  ["limit: February 30", "get-recorded", field("createdAt", "2028-02-30T12:00:00.123Z")],
  ["limit: February 29 in a common year", "get-recorded", field("createdAt", "2027-02-29T12:00:00.123Z")],
  ["limit: April 31", "get-recorded", field("createdAt", "2027-04-31T12:00:00.123Z")],
  ["extra field: session", "get-recorded", field("owner", "someone")],
  ["extra field: state", "get-recorded", state("turn", 1)],
  ["extra field: error", "put-internal-error", field("detail", "something")],
  ["missing field: session", "get-recorded", without("createdAt")],
  ["missing field: error", "get-unknown", without("code")],
  ["header: no Cache-Control in a session", "put-created", header("Cache-Control")],
  ["header: no Cache-Control in an error", "get-unknown", header("Cache-Control")],
  ["header: another Cache-Control", "get-recorded", header("Cache-Control", "no-cache")],
  ["header: extended Cache-Control", "get-recorded", header("Cache-Control", "no-store, max-age=60")],
  ["header: another Content-Type", "get-recorded", header("Content-Type", "text/html")],
  ["header: no Allow", "method-not-allowed", header("Allow")],
]

export const divergences = changes.map(([label, source, change]) => {
  const { request, response } = fixture(source)
  change(response)
  return { label, method: request.method, path: request.path, response }
})
