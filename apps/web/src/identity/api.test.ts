import { afterEach, describe, expect, it, vi } from "vitest"
import { type ResponseFixture, toResponse } from "../testing/fixtures"
import { visitFixture, visitFixtures } from "../testing/visits"
import { enter, leave, type Method, type Reply, read, rename } from "./api"

const ENTRY = { invite: "B".padEnd(43, "A"), attempt: "C".padEnd(43, "A"), nickname: "Bia" }

const calls: Record<Method, () => Promise<Reply>> = {
  POST: () => enter(ENTRY),
  GET: read,
  PATCH: () => rename("Bia Lua"),
  DELETE: leave,
}

const transport = vi.fn<typeof fetch>()

function answer(response: Response | Promise<Response>) {
  transport.mockReset().mockReturnValue(Promise.resolve(response))
  vi.stubGlobal("fetch", transport)
}

afterEach(() => vi.useRealTimers())

describe("request", () => {
  it.each([
    ["POST", "enter-created", ENTRY],
    ["GET", "read-active", undefined],
    ["PATCH", "rename-saved", { nickname: "Bia Lua" }],
    ["DELETE", "leave-erased", undefined],
  ] as const)("I23: %s sends only what the contract asks for", async (method, name, body) => {
    answer(toResponse(visitFixture(name).response))

    await calls[method]()

    expect(transport).toHaveBeenCalledOnce()
    const [url, init] = transport.mock.calls[0] ?? []
    expect(url).toBe("/api/v1/visit")
    expect(init).toMatchObject({ method, credentials: "same-origin", redirect: "error", cache: "no-store" })
    expect(init?.body && JSON.parse(init.body as string)).toEqual(body)
    expect(new Headers(init?.headers).get("Content-Type")).toBe(body ? "application/json" : null)
  })
})

describe("response", () => {
  const ofVisit = visitFixtures.filter(
    ({ request }) => request.path === "/api/v1/visit" && request.method !== "PUT",
  )

  it.each(ofVisit)("I23: accepts the fixture $name", async ({ request, response }) => {
    answer(toResponse(response))

    const { body, status } = response
    const erased = request.method === "DELETE"
    const expected = status >= 300 ? body : erased ? { erased: true } : { visit: body }
    await expect(calls[request.method as Method]()).resolves.toEqual(expected)
  })

  const changes: [label: string, method: Method, source: string, change: Partial<ResponseFixture>][] = [
    ["another success", "GET", "read-active", { status: 206 }],
    ["201 to a reading", "GET", "read-active", { status: 201 }],
    ["a visit as an error", "GET", "read-active", { status: 401 }],
    ["an error as a success", "GET", "read-session-required", { status: 200 }],
    ["a code with another status", "GET", "read-session-required", { status: 403 }],
    ["an unknown code", "GET", "read-session-required", { body: { code: "session_expired" } }],
    [
      "an extra field",
      "GET",
      "read-session-required",
      { body: { code: "session_required", why: "revoked" } },
    ],
    ["a visit without an end", "GET", "read-active", { body: { nickname: "Bia" } }],
    [
      "an impossible end",
      "GET",
      "read-active",
      { body: { nickname: "Bia", expiresAt: "2027-02-30T12:00:00.123Z" } },
    ],
    [
      "an identifier",
      "GET",
      "read-active",
      { body: { nickname: "Bia", expiresAt: "2027-01-01T13:00:00.123Z", id: 1 } },
    ],
    [
      "a hidden character",
      "GET",
      "read-active",
      { body: { nickname: "\u{202e}a", expiresAt: "2027-01-01T13:00:00.123Z" } },
    ],
    ["no required header", "GET", "read-active", { headers: { "Content-Type": "application/json" } }],
    [
      "another type",
      "GET",
      "read-active",
      { headers: { "Cache-Control": "no-store", "Content-Type": "text/html" } },
    ],
    ["a missing session to an entry", "POST", "read-session-required", {}],
    ["an invalid invite to a correction", "PATCH", "enter-invite-invalid", {}],
    ["another origin to a reading", "GET", "enter-cross-origin", {}],
    ["a visit to an exit", "DELETE", "read-active", {}],
    ["an erasure to a correction", "PATCH", "leave-erased", {}],
  ]

  it.each(changes)("I23: takes %s as no response", async (_, method, source, change) => {
    answer(toResponse({ ...visitFixture(source).response, ...change }))

    await expect(calls[method]()).resolves.toBeUndefined()
  })

  it("I22: takes a network failure as no response", async () => {
    answer(Promise.reject(new TypeError("network")))

    await expect(enter(ENTRY)).resolves.toBeUndefined()
  })

  it("I22: gives up at 6 seconds and ignores a late response", async () => {
    vi.useFakeTimers()
    const late = Promise.withResolvers<Response>()
    answer(late.promise)
    const listener = vi.fn()
    enter(ENTRY).then(listener)

    await vi.advanceTimersByTimeAsync(5999)
    expect(listener).not.toHaveBeenCalled()
    await vi.advanceTimersByTimeAsync(1)
    expect(listener).toHaveBeenCalledExactlyOnceWith(undefined)
    expect(transport.mock.calls[0]?.[1]?.signal?.aborted).toBe(true)

    late.resolve(toResponse(visitFixture("enter-created").response))
    await vi.runAllTimersAsync()
    expect(listener).toHaveBeenCalledOnce()
  })
})
