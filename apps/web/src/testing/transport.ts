import { vi } from "vitest"
import { fixture, type ResponseFixture, toResponse } from "./fixtures"

interface Exchange {
  method: string
  reference: string
  /** The content sent, already parsed. */
  body: unknown
  /** Answers with a fixture, by name, or with a response built by the test. */
  respond: (response: string | ResponseFixture | Response) => void
  fail: () => void
}

/**
 * Leaves every request pending until the test answers it. It does not react to
 * cancellation, so a test can also deliver a response after the deadline.
 */
export function stubTransport() {
  const exchanges: Exchange[] = []
  const waiting: ((exchange: Exchange) => void)[] = []
  let taken = 0
  let down = false

  const send: typeof fetch = (_url, init) => {
    const { promise, resolve, reject } = Promise.withResolvers<Response>()
    const exchange: Exchange = {
      method: init?.method ?? "GET",
      reference: new Headers(init?.headers).get("Example-Session-Reference") ?? "",
      body: typeof init?.body === "string" ? JSON.parse(init.body) : undefined,
      respond: (response) => {
        if (typeof response === "string") resolve(toResponse(fixture(response).response))
        else resolve(response instanceof Response ? response : toResponse(response))
      },
      fail: () => reject(new TypeError("network")),
    }
    exchanges.push(exchange)
    if (down) exchange.fail()
    waiting.shift()?.(exchange)
    return promise
  }
  vi.stubGlobal("fetch", send)

  return {
    /** Methods of all requests so far, in order. */
    methods: () => exchanges.map(({ method }) => method),
    references: () => new Set(exchanges.map(({ reference }) => reference)),
    /** From now on, records each request and fails it at once. */
    goDown: () => {
      down = true
    },
    /** The next request not yet taken by the test, waiting for it if needed. */
    next: (): Promise<Exchange> => {
      const exchange = exchanges[taken++]
      if (exchange) return Promise.resolve(exchange)
      return new Promise((resolve) => waiting.push(resolve))
    },
  }
}
