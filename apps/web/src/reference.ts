const DATABASE = "example-session"
const STORE = "reference"
const KEY = "current"
const DEADLINE_MS = 6000

export class StorageUnavailable extends Error {}

/** Looks for the reference without ever creating one. */
export const readReference = () => access("readonly")

/** Returns the stored reference, creating it in the same transaction when there is none. */
export const readOrCreateReference = () => access("readwrite") as Promise<string>

/** Ends within one deadline, counted from the opening. The clock decides, even if the timer is late. */
async function access(mode: IDBTransactionMode): Promise<string | undefined> {
  const endsAt = performance.now() + DEADLINE_MS
  const isLate = () => performance.now() >= endsAt
  const expiry = new AbortController()
  const timer = setTimeout(() => expiry.abort(), DEADLINE_MS)
  let database: IDBDatabase | undefined
  try {
    database = await open(expiry.signal)
    if (isLate()) throw new StorageUnavailable()
    const reference = await runTransaction(database, mode, expiry.signal, isLate)
    if (isLate()) throw new StorageUnavailable()
    return reference
  } catch {
    throw new StorageUnavailable()
  } finally {
    clearTimeout(timer)
    database?.close()
  }
}

function open(signal: AbortSignal): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1)
    // Stays in place after giving up: a database created late still needs its store.
    request.onupgradeneeded = () => request.result.createObjectStore(STORE)
    request.onsuccess = () => resolve(request.result)
    request.onerror = reject

    const giveUp = () => {
      reject()
      request.onsuccess = () => request.result.close()
    }
    request.onblocked = giveUp
    signal.onabort = giveUp
  })
}

function runTransaction(
  database: IDBDatabase,
  mode: IDBTransactionMode,
  signal: AbortSignal,
  isLate: () => boolean,
): Promise<string | undefined> {
  return new Promise((resolve, reject) => {
    const transaction = database.transaction(STORE, mode, { durability: "strict" })
    const store = transaction.objectStore(STORE)
    const stored = store.get(KEY)
    let reference: string | undefined

    stored.onsuccess = () => {
      if (isLate()) {
        transaction.abort()
      } else if (isReference(stored.result)) {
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
    signal.onabort = () => {
      reject()
      try {
        transaction.abort()
      } catch {
        // Already committing: the reference may have been stored, and the next reading decides.
      }
    }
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
