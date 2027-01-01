import { IDBDatabase, IDBFactory } from "fake-indexeddb"
import { onTestFinished, vi } from "vitest"

const NAME = "example-session"
const STORE = "reference"

export const done = <T>(request: IDBRequest<T>) =>
  new Promise<T>((resolve, reject) => {
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error)
  })

/** Withholds an event. When it is ready, hands over the function that delivers it. */
function withhold(target: EventTarget, type: string, ready: (deliver: () => void) => void) {
  const dispatch = target.dispatchEvent.bind(target)
  target.dispatchEvent = (event) => {
    if (event.type !== type) return dispatch(event)
    ready(() => dispatch(event))
    return true
  }
}

/** Gives the test an empty browser profile and access to what the page stored in it. */
export function stubDatabase() {
  const factory = new IDBFactory()
  vi.stubGlobal("indexedDB", factory)

  function connect(): Promise<IDBDatabase> {
    const request = factory.open(NAME, 1)
    request.onupgradeneeded = () => request.result.createObjectStore(STORE)
    return done(request)
  }

  async function inspect<T>(use: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
    const database = await connect()
    const result = await done(use(database.transaction(STORE, "readwrite").objectStore(STORE)))
    database.close()
    return result
  }

  return {
    factory,
    storedValues: () => inspect((store) => store.getAll()),
    store: (value: unknown) => inspect((store) => store.put(value, "current")),
    clear: () => inspect((store) => store.clear()),

    /** Withholds the result of the next opening. */
    holdOpening: () => {
      const { promise, resolve } = Promise.withResolvers<() => void>()
      const open = factory.open.bind(factory)
      vi.spyOn(factory, "open").mockImplementationOnce((name, version) => {
        const request = open(name, version)
        withhold(request, "success", resolve)
        return request
      })
      return promise
    },

    /** Withholds the completion of the next transaction, already past the point of aborting. */
    holdCompletion: () => {
      const { promise, resolve } = Promise.withResolvers<() => void>()
      const begin = IDBDatabase.prototype.transaction
      vi.spyOn(IDBDatabase.prototype, "transaction").mockImplementationOnce(function (
        this: IDBDatabase,
        ...args
      ) {
        const transaction = begin.apply(this, args)
        withhold(transaction, "complete", resolve)
        return transaction
      })
      return promise
    },

    /** Makes every opening wait, and then create the database, until the returned function is called. */
    delayCreation: async () => {
      const connection = await done(factory.open(NAME, 1))
      const release = () => connection.close()
      onTestFinished(release)
      factory.deleteDatabase(NAME)
      return release
    },

    /** Keeps later transactions waiting, still active, until the returned function is called. */
    occupy: async () => {
      const connection = await connect()
      const store = connection.transaction(STORE, "readwrite").objectStore(STORE)
      let occupied = true
      const keepBusy = () => {
        if (occupied) store.count().onsuccess = keepBusy
      }
      keepBusy()
      const release = () => {
        occupied = false
        connection.close()
      }
      onTestFinished(release)
      return release
    },

    /** Tells whether some connection is still open. It upgrades the database, so it must come last. */
    isInUse: () =>
      new Promise<boolean>((resolve) => {
        const request = factory.open(NAME, 2)
        request.onblocked = () => resolve(true)
        request.onsuccess = () => {
          request.result.close()
          resolve(false)
        }
      }),
  }
}
