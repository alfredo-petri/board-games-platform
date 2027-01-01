import { IDBFactory, IDBObjectStore } from "fake-indexeddb"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { readOrCreateReference, readReference, StorageUnavailable } from "./reference"

const CANONICAL = /^[A-Za-z0-9_-]{42}[AEIMQUYcgkosw048]$/
const VALID = `${"A".repeat(42)}E`

let factory: IDBFactory

beforeEach(() => {
  factory = new IDBFactory()
  vi.stubGlobal("indexedDB", factory)
})

const done = <T>(request: IDBRequest<T>) =>
  new Promise<T>((resolve, reject) => {
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error)
  })

/** Uses the stored data from outside the module under test. */
async function inspect<T>(use: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const request = factory.open("example-session", 1)
  request.onupgradeneeded = () => request.result.createObjectStore("reference")
  const database = await done(request)
  const result = await done(use(database.transaction("reference", "readwrite").objectStore("reference")))
  database.close()
  return result
}

const storedValues = () => inspect((store) => store.getAll())
const store = (value: unknown) => inspect((store) => store.put(value, "current"))

describe("reading the reference", () => {
  it("S01: finds nothing and creates nothing in an empty profile", async () => {
    const random = vi.spyOn(crypto, "getRandomValues")

    await expect(readReference()).resolves.toBeUndefined()

    expect(random).not.toHaveBeenCalled()
    expect(await storedValues()).toEqual([])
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
    expect(await storedValues()).toEqual([first])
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
  const operations = [
    ["reading", readReference],
    ["creating", readOrCreateReference],
  ] as const

  it.each(operations)("S16: %s rejects when the browser has no IndexedDB", async (_, operation) => {
    vi.stubGlobal("indexedDB", undefined)

    await expect(operation()).rejects.toBeInstanceOf(StorageUnavailable)
  })

  it.each(operations)("S16: %s rejects when the database cannot be opened", async (_, operation) => {
    ;(await done(factory.open("example-session", 9))).close()

    await expect(operation()).rejects.toBeInstanceOf(StorageUnavailable)
  })

  it.each(operations)(
    "S16: %s rejects while another connection blocks the database",
    async (_, operation) => {
      const other = await done(factory.open("example-session", 1))
      const open = factory.open.bind(factory)
      vi.spyOn(factory, "open").mockImplementation((name) => open(name, 2))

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
    await store(value)

    await expect(readReference()).rejects.toBeInstanceOf(StorageUnavailable)
    await expect(readOrCreateReference()).rejects.toBeInstanceOf(StorageUnavailable)

    expect(await storedValues()).toEqual([value])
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

    expect(await storedValues()).toEqual([])
  })
})
