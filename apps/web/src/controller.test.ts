import { IDBObjectStore } from "fake-indexeddb"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { type Controller, createController } from "./controller"
import { readOrCreateReference, readReference } from "./reference"
import { stubClock } from "./testing/clock"
import { stubDatabase } from "./testing/database"
import { divergences, fixture } from "./testing/fixtures"
import { stubTransport } from "./testing/transport"

const session = fixture("put-created").response.body

let database: ReturnType<typeof stubDatabase>
let transport: ReturnType<typeof stubTransport>

beforeEach(() => {
  database = stubDatabase()
  transport = stubTransport()
})

afterEach(() => vi.useRealTimers())

function openPage(reopenPage = () => {}) {
  const controller = createController(reopenPage)
  const history = [controller.getState().status]
  controller.subscribe(() => history.push(controller.getState().status))
  return { controller, history, opened: controller.open() }
}

async function openWithoutReference() {
  const page = openPage()
  await page.opened
  expect(page.controller.getState()).toEqual({ status: "initial" })
  return page
}

/** Opens a page with a stored reference and answers its first query. */
async function openWithReference(answer: string) {
  const reference = await readOrCreateReference()
  const page = openPage()
  await reply("GET", answer)
  await page.opened
  return { ...page, reference }
}

async function reply(method: string, answer: string) {
  const exchange = await transport.next()
  expect(exchange.method).toBe(method)
  exchange.respond(answer)
}

const status = (controller: Controller) => controller.getState().status

describe("opening", () => {
  it("S01: neither sends nor stores anything in an empty profile", async () => {
    const { history } = await openWithoutReference()

    expect(history).toEqual(["opening", "initial"])
    expect(transport.methods()).toEqual([])
    expect(await database.storedValues()).toEqual([])
  })

  it("S03: recovers the same session with a single GET", async () => {
    const { controller, history, reference } = await openWithReference("get-recorded")

    expect(history).toEqual(["opening", "loading", "recovered"])
    expect(controller.getState()).toEqual({ status: "recovered", session })
    expect(transport.methods()).toEqual(["GET"])
    expect(transport.references()).toEqual(new Set([reference]))
  })

  it("S11: offers the creation, without starting it, when the session is missing", async () => {
    const { controller } = await openWithReference("get-unknown")

    expect(controller.getState()).toEqual({ status: "missing" })
    expect(transport.methods()).toEqual(["GET"])
  })

  it.each(["get-unavailable", "get-internal-error", "get-short-reference", "route-not-found"])(
    "S14: does not take the response %s for a missing session",
    async (answer) => {
      const { controller } = await openWithReference(answer)

      expect(controller.getState()).toEqual({ status: "unavailable" })
      expect(transport.methods()).toEqual(["GET"])
    },
  )

  it("S10: recovers after the database returns, without a PUT", async () => {
    const { controller, history } = await openWithReference("get-unavailable")

    const checked = controller.activate()
    await reply("GET", "get-recorded")
    await checked
    transport.goDown()
    await controller.activate()

    expect(history).toEqual(["opening", "loading", "unavailable", "checking", "registered", "continued"])
    expect(controller.getState()).toEqual({ status: "continued", session })
    expect(transport.methods()).toEqual(["GET", "GET"])
  })
})

describe("creating", () => {
  it("S01: sends the PUT only after storing its reference", async () => {
    const { controller, history } = await openWithoutReference()

    const created = controller.activate()
    expect(controller.getState()).toEqual({ status: "creating", action: "create" })
    expect(transport.methods()).toEqual([])

    const exchange = await transport.next()
    expect(exchange.method).toBe("PUT")
    expect(await readReference()).toBe(exchange.reference)
    exchange.respond("put-created")
    await created

    expect(controller.getState()).toEqual({ status: "confirmed", session })
    expect(history).toEqual(["opening", "initial", "creating", "confirmed"])
    expect(transport.methods()).toEqual(["PUT"])
  })

  it("S05: two tabs create with one reference and an idle tab does not change", async () => {
    const [first, second, idle] = [
      await openWithoutReference(),
      await openWithoutReference(),
      await openWithoutReference(),
    ]

    const created = [first.controller.activate(), second.controller.activate()]
    await reply("PUT", "put-created")
    await reply("PUT", "put-repeated")
    await Promise.all(created)

    expect(first.controller.getState()).toEqual({ status: "confirmed", session })
    expect(second.controller.getState()).toEqual({ status: "confirmed", session })
    expect(status(idle.controller)).toBe("initial")
    expect(transport.references().size).toBe(1)
    expect(await database.storedValues()).toEqual([...transport.references()])
  })

  it("S14: reports a refused request without checking or repeating it", async () => {
    const { controller } = await openWithoutReference()

    const created = controller.activate()
    await reply("PUT", "put-invalid-alphabet")
    await created

    expect(controller.getState()).toEqual({ status: "refused" })
    expect(transport.methods()).toEqual(["PUT"])
  })
})

describe("interruption", () => {
  async function interrupt(controller: Controller) {
    const created = controller.activate()
    const exchange = await transport.next()
    expect(exchange.method).toBe("PUT")
    exchange.fail()
    return created
  }

  it("S06: checks, then repeats only on command and with the same reference", async () => {
    const { controller, history } = await openWithoutReference()

    const created = interrupt(controller)
    await reply("GET", "get-unknown")
    await created
    expect(controller.getState()).toEqual({ status: "missing" })
    expect(transport.methods()).toEqual(["PUT", "GET"])

    const repeated = controller.activate()
    const second = await transport.next()
    expect(controller.getState()).toEqual({ status: "creating", action: "retry" })
    second.respond("put-created")
    await repeated

    expect(history).toEqual([
      "opening",
      "initial",
      "creating",
      "interrupted",
      "missing",
      "creating",
      "confirmed",
    ])
    expect(transport.methods()).toEqual(["PUT", "GET", "PUT"])
    expect(transport.references().size).toBe(1)
  })

  it("S07: reports the recorded session and waits for the person to continue", async () => {
    const { controller, history } = await openWithoutReference()

    const created = interrupt(controller)
    await reply("GET", "get-recorded")
    await created
    expect(controller.getState()).toEqual({ status: "registered", session })

    transport.goDown()
    await controller.activate()

    expect(history).toEqual(["opening", "initial", "creating", "interrupted", "registered", "continued"])
    expect(controller.getState()).toEqual({ status: "continued", session })
    expect(transport.methods()).toEqual(["PUT", "GET"])
  })

  it.each(["put-unconfirmed", "put-internal-error", "route-not-found"])(
    "S09: takes the response %s to a PUT as unconfirmed",
    async (answer) => {
      const { controller, history } = await openWithoutReference()

      const created = controller.activate()
      await reply("PUT", answer)
      await reply("GET", "get-unavailable")
      await created

      expect(history.slice(-3)).toEqual(["creating", "interrupted", "unknown"])
    },
  )

  it("S18: takes an invalid response to a PUT as unconfirmed", async () => {
    const { controller, history } = await openWithoutReference()
    const invalid = divergences.find(({ label }) => label === "header: no Cache-Control in a session")

    const created = controller.activate()
    const exchange = await transport.next()
    exchange.respond(invalid?.response ?? "unknown")
    await reply("GET", "get-recorded")
    await created

    expect(history.slice(-3)).toEqual(["creating", "interrupted", "registered"])
  })

  it("S09: ends each request at its deadline and lets the person check again", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
    const { controller } = await openWithoutReference()

    const created = controller.activate()
    await transport.next()
    await vi.advanceTimersByTimeAsync(6000)
    expect(controller.getState()).toEqual({ status: "interrupted", action: "create" })
    await transport.next()
    await vi.advanceTimersByTimeAsync(6000)
    await created
    expect(controller.getState()).toEqual({ status: "unknown" })

    const checked = controller.activate()
    await transport.next()
    await vi.advanceTimersByTimeAsync(6000)
    await checked
    expect(controller.getState()).toEqual({ status: "unknown" })
    expect(transport.methods()).toEqual(["PUT", "GET", "GET"])
  })

  it("S08: ignores the response of the first PUT after the second one", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
    const { controller, history } = await openWithoutReference()
    const other = fixture("put-created").response
    other.body = { ...(other.body as object), name: "Farol 7" }

    const created = controller.activate()
    const first = await transport.next()
    await vi.advanceTimersByTimeAsync(6000)
    await reply("GET", "get-unknown")
    await created
    const repeated = controller.activate()
    const second = await transport.next()

    first.respond(other)
    await vi.advanceTimersByTimeAsync(0)
    expect(controller.getState()).toEqual({ status: "creating", action: "retry" })

    second.respond("put-repeated")
    await repeated
    await vi.runAllTimersAsync()

    expect(controller.getState()).toEqual({ status: "confirmed", session })
    expect(history.slice(-2)).toEqual(["creating", "confirmed"])
    expect(second.reference).toBe(first.reference)
  })

  it("S17: sends nothing when activated while pending", async () => {
    const { controller, history } = await openWithoutReference()

    const created = controller.activate()
    controller.activate()
    expect(history).toEqual(["opening", "initial", "creating"])
    const put = await transport.next()
    controller.activate()
    put.fail()
    const get = await transport.next()
    controller.activate()
    get.fail()
    await created
    const checked = controller.activate()
    controller.activate()
    await reply("GET", "get-unavailable")
    await checked

    expect(history.slice(2)).toEqual(["creating", "interrupted", "unknown", "checking", "unknown"])
    expect(transport.methods()).toEqual(["PUT", "GET", "GET"])
  })
})

describe("unavailable storage", () => {
  it("S16: stops at the opening and offers to reopen the page", async () => {
    vi.stubGlobal("indexedDB", undefined)
    const reopenPage = vi.fn()
    const { controller, opened } = openPage(reopenPage)
    await opened

    expect(controller.getState()).toEqual({ status: "storage" })
    expect(reopenPage).not.toHaveBeenCalled()
    transport.goDown()
    await controller.activate()

    expect(reopenPage).toHaveBeenCalledOnce()
    expect(transport.methods()).toEqual([])
  })

  it("S16: sends nothing when the transaction aborts after the write", async () => {
    const { controller } = await openWithoutReference()
    const add = IDBObjectStore.prototype.add
    vi.spyOn(IDBObjectStore.prototype, "add").mockImplementation(function (this: IDBObjectStore, ...args) {
      const request = add.apply(this, args)
      request.addEventListener("success", () => this.transaction.abort())
      return request
    })
    transport.goDown()

    await controller.activate()

    expect(controller.getState()).toEqual({ status: "storage" })
    expect(transport.methods()).toEqual([])
    expect(await database.storedValues()).toEqual([])
  })

  it.each([
    ["changed", `${"A".repeat(42)}E`],
    ["became invalid", "AAAA"],
  ])("S16: does not repeat the request when the stored reference %s", async (_, value) => {
    const { controller } = await openWithReference("get-unknown")
    await database.store(value)
    transport.goDown()

    await controller.activate()

    expect(controller.getState()).toEqual({ status: "storage" })
    expect(transport.methods()).toEqual(["GET"])
    expect(await database.storedValues()).toEqual([value])
  })

  it("S16: does not replace a reference that disappeared before the repetition", async () => {
    const { controller } = await openWithReference("get-unknown")
    await database.clear()
    transport.goDown()

    await controller.activate()

    expect(controller.getState()).toEqual({ status: "storage" })
    expect(transport.methods()).toEqual(["GET"])
    expect(await database.storedValues()).toEqual([])
  })
})

describe("storage deadline", () => {
  it("S16: an opening without answer ends in storage, whatever arrives later", async () => {
    const reference = await readOrCreateReference()
    const clock = stubClock()
    const opening = database.holdOpening()

    const { history } = openPage()
    const deliver = await opening
    await clock.pass(5999)
    expect(history).toEqual(["opening"])
    await clock.pass(1)
    expect(history).toEqual(["opening", "storage"])

    deliver()
    expect(await database.storedValues()).toEqual([reference])
    expect(history).toEqual(["opening", "storage"])
    expect(transport.methods()).toEqual([])
  })

  it("S16: a creation confirmed late sends nothing and is found by the next page", async () => {
    const { controller, history } = await openWithoutReference()
    const clock = stubClock()
    const completion = database.holdCompletion()

    controller.activate()
    const deliver = await completion
    await clock.pass(6000)
    expect(history).toEqual(["opening", "initial", "creating", "storage"])

    deliver()
    const [reference] = await database.storedValues()
    expect(history).toEqual(["opening", "initial", "creating", "storage"])
    expect(transport.methods()).toEqual([])

    const next = openPage()
    await reply("GET", "get-unknown")
    await next.opened
    expect(next.history).toEqual(["opening", "loading", "missing"])
    expect(transport.references()).toEqual(new Set([reference]))
  })

  it("S16: a repetition without answer keeps the reference and sends nothing", async () => {
    const { controller, history, reference } = await openWithReference("get-unknown")
    const clock = stubClock()
    const opening = database.holdOpening()

    controller.activate()
    const deliver = await opening
    await clock.pass(6000)
    expect(history).toEqual(["opening", "loading", "missing", "creating", "storage"])

    deliver()
    expect(await database.storedValues()).toEqual([reference])
    expect(history).toEqual(["opening", "loading", "missing", "creating", "storage"])
    expect(transport.methods()).toEqual(["GET"])
  })

  it("S16: the time spent in storage does not shorten the deadline of the request", async () => {
    const { controller } = await openWithoutReference()
    const clock = stubClock()
    const completion = database.holdCompletion()

    const created = controller.activate()
    const deliver = await completion
    await clock.pass(5999)
    deliver()
    const exchange = await transport.next()
    await clock.pass(5999)
    expect(controller.getState()).toEqual({ status: "creating", action: "create" })
    exchange.respond("put-created")
    await created

    expect(controller.getState()).toEqual({ status: "confirmed", session })
    expect(transport.methods()).toEqual(["PUT"])
    expect(clock.pending()).toBe(0)
  })

  it("S16: a creation aborted at the deadline leaves the next page without a reference", async () => {
    const { controller, history } = await openWithoutReference()
    const release = await database.occupy()
    const clock = stubClock()
    const opening = database.holdOpening()

    controller.activate()
    const deliver = await opening
    await clock.pass(2000)
    deliver()
    await clock.pass(4000)
    expect(history).toEqual(["opening", "initial", "creating", "storage"])

    release()
    await openWithoutReference()
    expect(history).toEqual(["opening", "initial", "creating", "storage"])
    expect(transport.methods()).toEqual([])
  })
})
