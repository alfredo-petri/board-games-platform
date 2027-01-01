const DATABASE = "example-session"
const STORE = "reference"
const KEY = "current"

export class StorageUnavailable extends Error {}

/** Looks for the reference without ever creating one. */
export const readReference = () => access("readonly")

/** Returns the stored reference, creating it in the same transaction when there is none. */
export const readOrCreateReference = () => access("readwrite") as Promise<string>

async function access(mode: IDBTransactionMode): Promise<string | undefined> {
  let database: IDBDatabase | undefined
  try {
    database = await open()
    return await runTransaction(database, mode)
  } catch {
    throw new StorageUnavailable()
  } finally {
    database?.close()
  }
}

function open(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1)
    request.onupgradeneeded = () => request.result.createObjectStore(STORE)
    request.onsuccess = () => resolve(request.result)
    request.onerror = reject
    request.onblocked = () => {
      reject()
      request.onsuccess = () => request.result.close()
    }
  })
}

function runTransaction(database: IDBDatabase, mode: IDBTransactionMode): Promise<string | undefined> {
  return new Promise((resolve, reject) => {
    const transaction = database.transaction(STORE, mode, { durability: "strict" })
    const store = transaction.objectStore(STORE)
    const stored = store.get(KEY)
    let reference: string | undefined

    stored.onsuccess = () => {
      if (isReference(stored.result)) {
        reference = stored.result
      } else if (stored.result !== undefined) {
        transaction.abort()
      } else if (mode === "readwrite") {
        reference = generateReference()
        store.add(reference, KEY)
      }
    }
    transaction.oncomplete = () => resolve(reference)
    transaction.onabort = reject
  })
}

function generateReference(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(32))
  return btoa(String.fromCharCode(...bytes))
    .replaceAll("+", "-")
    .replaceAll("/", "_")
    .replaceAll("=", "")
}

const isReference = (value: unknown): value is string =>
  typeof value === "string" && /^[A-Za-z0-9_-]{42}[AEIMQUYcgkosw048]$/.test(value)
