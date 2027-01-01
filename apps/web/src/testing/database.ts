import { IDBFactory } from "fake-indexeddb"
import { vi } from "vitest"

export const done = <T>(request: IDBRequest<T>) =>
  new Promise<T>((resolve, reject) => {
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error)
  })

/** Gives the test an empty browser profile and access to what the page stored in it. */
export function stubDatabase() {
  const factory = new IDBFactory()
  vi.stubGlobal("indexedDB", factory)

  async function inspect<T>(use: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
    const request = factory.open("example-session", 1)
    request.onupgradeneeded = () => request.result.createObjectStore("reference")
    const database = await done(request)
    const result = await done(use(database.transaction("reference", "readwrite").objectStore("reference")))
    database.close()
    return result
  }

  return {
    factory,
    storedValues: () => inspect((store) => store.getAll()),
    store: (value: unknown) => inspect((store) => store.put(value, "current")),
    clear: () => inspect((store) => store.clear()),
  }
}
