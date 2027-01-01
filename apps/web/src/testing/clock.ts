import { vi } from "vitest"

/** Longer than any wait of the test tools, which keep the real timers. */
const SHORTEST_DEADLINE_MS = 2000

/** Controls the monotonic clock and the deadlines, leaving every other timer alone. */
export function stubClock() {
  const { setTimeout: startReal, clearTimeout: cancelReal } = globalThis
  const deadlines = new Map<unknown, { at: number; expire: () => void }>()
  let now = 123.25

  vi.spyOn(performance, "now").mockImplementation(() => now)
  vi.stubGlobal("setTimeout", (callback: () => void, delay = 0) => {
    if (delay < SHORTEST_DEADLINE_MS) return startReal(callback, delay)
    const id = Symbol("deadline")
    deadlines.set(id, { at: now + delay, expire: callback })
    return id
  })
  vi.stubGlobal("clearTimeout", (id: Parameters<typeof cancelReal>[0]) => {
    if (!deadlines.delete(id)) cancelReal(id)
  })

  const settle = () => new Promise<void>((resolve) => setImmediate(resolve))

  return {
    /** Lets what already happened take effect. */
    settle,
    /** Moves the clock, leaving a due timer for later, as when another event is delivered first. */
    move: (milliseconds: number) => {
      now += milliseconds
    },
    /** Moves the clock and fires the timers that are due. */
    pass: async (milliseconds: number) => {
      now += milliseconds
      for (const [id, { at, expire }] of deadlines) {
        if (at > now) continue
        deadlines.delete(id)
        expire()
      }
      await settle()
    },
    pending: () => deadlines.size,
  }
}
