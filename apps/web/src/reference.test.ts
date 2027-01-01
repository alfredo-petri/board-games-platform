import { IDBDatabase, IDBObjectStore, IDBTransaction } from "fake-indexeddb"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { readOrCreateReference, readReference, StorageUnavailable } from "./reference"
import { stubClock } from "./testing/clock"
import { done, stubDatabase } from "./testing/database"

const CANONICAL = /^[A-Za-z0-9_-]{42}[AEIMQUYcgkosw048]$/
const VALID = `${"A".repeat(42)}E`

const operations = [
  ["reading", readReference],
  ["creating", readOrCreateReference],
] as const

let database: ReturnType<typeof stubDatabase>

beforeEach(() => {
  database = stubDatabase()
})

describe("reading the reference", () => {
  it("S01: finds nothing and creates nothing in an empty profile", async () => {
    const random = vi.spyOn(crypto, "getRandomValues")

    await expect(readReference()).resolves.toBeUndefined()

    expect(random).not.toHaveBeenCalled()
    expect(await database.storedValues()).toEqual([])
  })

  it("S03: returns what an earlier page stored", async () => {
    const created = await readOrCreateReference()

    expect(created).toMatch(CANONICAL)
    await expect(readReference()).resolves.toBe(created)
  })
})

describe("creating the reference", () => {
  it("S01: encodes 32 random bytes as canonical unpadded base64url", async () => {
    const random = vi.spyOn(crypto, "getRandomValues").mockImplementation((bytes) => {
      ;(bytes as Uint8Array).fill(0xfb)
      return bytes
    })

    await expect(readOrCreateReference()).resolves.toBe("-_v7".repeat(10).concat("-_s"))

    expect(random).toHaveBeenCalledOnce()
    expect(random.mock.calls[0]?.[0]).toHaveLength(32)
  })

  it("S05: gives two concurrent tabs the same single reference", async () => {
    const [first, second] = await Promise.all([readOrCreateReference(), readOrCreateReference()])

    expect(first).toMatch(CANONICAL)
    expect(second).toBe(first)
    expect(await database.storedValues()).toEqual([first])
  })

  it("S05: reuses the stored reference without drawing another", async () => {
    const created = await readOrCreateReference()
    const random = vi.spyOn(crypto, "getRandomValues")

    await expect(readOrCreateReference()).resolves.toBe(created)

    expect(created).toMatch(CANONICAL)
    expect(random).not.toHaveBeenCalled()
  })

  it("S01: resolves only after the transaction completes", async () => {
    const order: string[] = []
    const add = IDBObjectStore.prototype.add
    vi.spyOn(IDBObjectStore.prototype, "add").mockImplementation(function (this: IDBObjectStore, ...args) {
      const request = add.apply(this, args)
      request.addEventListener("success", () => order.push("written"))
      this.transaction.addEventListener("complete", () => order.push("complete"))
      return request
    })

    await readOrCreateReference().then(() => order.push("resolved"))

    expect(order).toEqual(["written", "complete", "resolved"])
  })
})

describe("unavailable storage", () => {
  it.each(operations)("S16: %s rejects when the browser has no IndexedDB", async (_, operation) => {
    vi.stubGlobal("indexedDB", undefined)

    await expect(operation()).rejects.toBeInstanceOf(StorageUnavailable)
  })

  it.each(operations)("S16: %s rejects when the database cannot be opened", async (_, operation) => {
    ;(await done(database.factory.open("example-session", 9))).close()

    await expect(operation()).rejects.toBeInstanceOf(StorageUnavailable)
  })

  it.each(operations)(
    "S16: %s rejects while another connection blocks the database",
    async (_, operation) => {
      const other = await done(database.factory.open("example-session", 1))
      const open = database.factory.open.bind(database.factory)
      vi.spyOn(database.factory, "open").mockImplementation((name) => open(name, 2))

      await expect(operation()).rejects.toBeInstanceOf(StorageUnavailable)

      other.close()
      const next = await done(open("example-session", 3))
      expect(next.version).toBe(3)
      next.close()
    },
  )

  it.each([
    ["another type", 7],
    ["a short text", "AAAA"],
    ["padding", `${"A".repeat(43)}=`],
    ["nonzero pad bits", `${"A".repeat(42)}B`],
    ["a trailing line break", `${VALID}\n`],
  ])("S16: keeps and refuses a stored value with %s", async (_, value) => {
    await database.store(value)

    await expect(readReference()).rejects.toBeInstanceOf(StorageUnavailable)
    await expect(readOrCreateReference()).rejects.toBeInstanceOf(StorageUnavailable)

    expect(await database.storedValues()).toEqual([value])
  })

  it("S16: rejects and keeps nothing when the transaction aborts after the write", async () => {
    await readReference()
    const add = IDBObjectStore.prototype.add
    vi.spyOn(IDBObjectStore.prototype, "add").mockImplementation(function (this: IDBObjectStore, ...args) {
      const request = add.apply(this, args)
      request.addEventListener("success", () => this.transaction.abort())
      return request
    })

    await expect(readOrCreateReference()).rejects.toBeInstanceOf(StorageUnavailable)

    expect(await database.storedValues()).toEqual([])
  })
})

describe("deadline", () => {
  let clock: ReturnType<typeof stubClock>

  beforeEach(() => {
    clock = stubClock()
  })

  /** Collects how an operation ended. Empty while it is pending. */
  function observe(operation: Promise<string | undefined>) {
    const ends: unknown[] = []
    operation.then(
      (reference) => ends.push(reference),
      (error) => ends.push(error),
    )
    return ends
  }

  const unavailable = [expect.any(StorageUnavailable)]

  it.each(operations)("S16: %s ends at 6 seconds when the opening never answers", async (_, operation) => {
    await database.store(VALID)
    const opening = database.holdOpening()

    const ends = observe(operation())
    await opening
    await clock.pass(5999)
    expect(ends).toEqual([])
    await clock.pass(1)

    expect(ends).toEqual(unavailable)
    expect(await database.storedValues()).toEqual([VALID])
  })

  it.each(
    operations.flatMap(([name, operation]) => [
      { name, operation, order: "after", advance: () => clock.pass(6000) },
      { name, operation, order: "before", advance: () => clock.move(6000) },
    ]),
  )(
    "S16: $name closes, unused, a connection received at 6 seconds $order the timer",
    async ({ operation, advance }) => {
      await database.store(VALID)
      const begin = vi.spyOn(IDBDatabase.prototype, "transaction")
      const opening = database.holdOpening()

      const ends = observe(operation())
      const deliver = await opening
      await advance()
      deliver()
      await clock.settle()

      expect(ends).toEqual(unavailable)
      expect(begin).not.toHaveBeenCalled()
      expect(clock.pending()).toBe(0)
      expect(await database.storedValues()).toEqual([VALID])
      expect(await database.isInUse()).toBe(false)
    },
  )

  it.each(operations)("S16: %s leaves a database created late with its store", async (_, operation) => {
    const release = await database.delayCreation()

    const ends = observe(operation())
    await clock.pass(6000)
    expect(ends).toEqual(unavailable)
    release()

    const next = await done(database.factory.open("example-session", 1))
    expect([...next.objectStoreNames]).toEqual(["reference"])
    next.close()
    expect(await database.storedValues()).toEqual([])
    expect(await database.isInUse()).toBe(false)
  })

  it.each(operations)(
    "S16: %s counts the opening and aborts a transaction that does not end",
    async (_, operation) => {
      const release = await database.occupy()
      const abort = vi.spyOn(IDBTransaction.prototype, "abort")
      const opening = database.holdOpening()

      const ends = observe(operation())
      const deliver = await opening
      await clock.pass(2000)
      deliver()
      await clock.pass(3999)
      expect(ends).toEqual([])
      await clock.pass(1)

      expect(ends).toEqual(unavailable)
      expect(abort).toHaveBeenCalledOnce()
      release()
      expect(await database.storedValues()).toEqual([])
      expect(await database.isInUse()).toBe(false)
    },
  )

  it.each(operations)("S16: %s ignores a transaction that completes late", async (_, operation) => {
    await database.store(VALID)
    const completion = database.holdCompletion()

    const ends = observe(operation())
    const deliver = await completion
    await clock.pass(6000)
    expect(ends).toEqual(unavailable)
    deliver()
    await clock.settle()

    expect(ends).toEqual(unavailable)
    expect(await database.storedValues()).toEqual([VALID])
    expect(await database.isInUse()).toBe(false)
  })

  it("S16: finds, when reading again, a reference whose confirmation came late", async () => {
    await readReference()
    const completion = database.holdCompletion()

    const ends = observe(readOrCreateReference())
    await completion
    await clock.pass(6000)

    expect(ends).toEqual(unavailable)
    expect(await database.storedValues()).toEqual([await readReference()])
  })

  it.each(operations)("S16: %s accepts a completion at 5,999 ms", async (_, operation) => {
    await database.store(VALID)
    const completion = database.holdCompletion()

    const ends = observe(operation())
    const deliver = await completion
    clock.move(5999)
    deliver()
    await clock.settle()

    expect(ends).toEqual([VALID])
    expect(clock.pending()).toBe(0)
  })

  it.each(operations)(
    "S16: %s refuses a completion at 6,000 ms, even before the timer",
    async (_, operation) => {
      await database.store(VALID)
      const completion = database.holdCompletion()

      const ends = observe(operation())
      const deliver = await completion
      clock.move(6000)
      deliver()
      await clock.settle()

      expect(ends).toEqual(unavailable)
      expect(clock.pending()).toBe(0)
      expect(await database.storedValues()).toEqual([VALID])
    },
  )

  it("S16: writes nothing when the reading ends at 6,000 ms, even before the timer", async () => {
    const get = IDBObjectStore.prototype.get
    vi.spyOn(IDBObjectStore.prototype, "get").mockImplementation(function (this: IDBObjectStore, ...args) {
      const request = get.apply(this, args)
      request.addEventListener("success", () => clock.move(6000))
      return request
    })

    await expect(readOrCreateReference()).rejects.toBeInstanceOf(StorageUnavailable)

    expect(await database.storedValues()).toEqual([])
  })

  it.each(operations)("S16: %s leaves no timer behind when it ends early", async (_, operation) => {
    await operation()
    expect(clock.pending()).toBe(0)

    await database.store("AAAA")
    await expect(operation()).rejects.toBeInstanceOf(StorageUnavailable)
    expect(clock.pending()).toBe(0)

    vi.stubGlobal("indexedDB", undefined)
    await expect(operation()).rejects.toBeInstanceOf(StorageUnavailable)
    expect(clock.pending()).toBe(0)
  })
})
