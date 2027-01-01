import { afterEach, describe, expect, it, vi } from "vitest"
import { type Method, send } from "./api"
import { divergences, fixture, fixtures, toResponse } from "./testing/fixtures"

const REFERENCE = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
const PATH = "/api/v1/example-session"

const transport = vi.fn<typeof fetch>()

function answer(response: Response | Promise<Response>) {
  transport.mockReset().mockReturnValue(Promise.resolve(response))
  vi.stubGlobal("fetch", transport)
}

afterEach(() => vi.useRealTimers())

describe("request", () => {
  it.each(["GET", "PUT"] as const)(
    "S01: %s carries the reference only in its header, without a body",
    async (method) => {
      answer(toResponse(fixture("get-recorded").response))

      await send(method, REFERENCE)

      expect(transport).toHaveBeenCalledOnce()
      const [url, init] = transport.mock.calls[0] ?? []
      expect(url).toBe(PATH)
      expect(init).toMatchObject({
        method,
        headers: { "Example-Session-Reference": REFERENCE },
        redirect: "error",
      })
      expect(init).not.toHaveProperty("body")
    },
  )
})

describe("response", () => {
  const ofSession = fixtures.filter(({ request }) => request.path === PATH && request.method !== "POST")
  const fallbacks = [fixture("route-not-found"), fixture("method-not-allowed")]

  it.each(ofSession)("S18: accepts the fixture $name", async ({ request, response }) => {
    answer(toResponse(response))

    const expected = response.status < 300 ? { session: response.body } : response.body
    await expect(send(request.method as Method, REFERENCE)).resolves.toEqual(expected)
  })

  it.each(fallbacks)("S14: tells the fixture $name apart from a missing session", async ({ response }) => {
    for (const method of ["GET", "PUT"] as const) {
      answer(toResponse(response))
      await expect(send(method, REFERENCE)).resolves.toEqual(response.body)
    }
  })

  it("S18: accepts February 29 in a leap year and the limits of each field", async () => {
    const { response } = fixture("get-recorded")
    response.body = {
      id: "ffffffff-ffff-4fff-bfff-ffffffffffff",
      name: "Nuvem 99",
      state: { pawnColor: "red", square: 20 },
      formatVersion: 1,
      createdAt: "2028-02-29T23:59:59.999Z",
    }
    answer(toResponse(response))

    await expect(send("GET", REFERENCE)).resolves.toEqual({ session: response.body })
  })

  it.each(divergences)("S18: rejects $label", async ({ method, response }) => {
    answer(toResponse(response))

    await expect(send(method === "PUT" ? "PUT" : "GET", REFERENCE)).resolves.toBeUndefined()
  })

  it("S18: rejects a body that is not JSON", async () => {
    const { headers } = fixture("put-created").response
    answer(new Response("<html>", { status: 201, headers }))

    await expect(send("PUT", REFERENCE)).resolves.toBeUndefined()
  })

  it("S06: gives no reply when the network fails", async () => {
    answer(Promise.reject(new TypeError("network")))

    await expect(send("PUT", REFERENCE)).resolves.toBeUndefined()
  })
})

describe("deadline", () => {
  const settled = (reply: Promise<unknown>) => {
    const listener = vi.fn()
    reply.then(listener, listener)
    return listener
  }

  it("S09: cancels at 6 seconds when no response arrives and ignores a late one", async () => {
    vi.useFakeTimers()
    const late = Promise.withResolvers<Response>()
    answer(late.promise)

    const listener = settled(send("PUT", REFERENCE))
    await vi.advanceTimersByTimeAsync(5999)
    expect(listener).not.toHaveBeenCalled()
    expect(transport.mock.calls[0]?.[1]?.signal?.aborted).toBe(false)

    await vi.advanceTimersByTimeAsync(1)
    expect(listener).toHaveBeenCalledExactlyOnceWith(undefined)
    expect(transport.mock.calls[0]?.[1]?.signal?.aborted).toBe(true)

    late.resolve(toResponse(fixture("put-created").response))
    await vi.runAllTimersAsync()
    expect(listener).toHaveBeenCalledOnce()
  })

  it("S09: includes the time to read the body", async () => {
    vi.useFakeTimers()
    const { status, headers } = fixture("get-recorded").response
    answer(new Response(new ReadableStream(), { status, headers }))

    const listener = settled(send("GET", REFERENCE))
    await vi.advanceTimersByTimeAsync(5999)
    expect(listener).not.toHaveBeenCalled()

    await vi.advanceTimersByTimeAsync(1)
    expect(listener).toHaveBeenCalledExactlyOnceWith(undefined)
  })

  it("S09: leaves no timer behind after a response", async () => {
    vi.useFakeTimers()
    answer(toResponse(fixture("get-recorded").response))

    await send("GET", REFERENCE)

    expect(transport.mock.calls[0]?.[1]?.signal).toBeInstanceOf(AbortSignal)
    expect(vi.getTimerCount()).toBe(0)
  })
})
