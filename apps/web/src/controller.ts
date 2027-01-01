import { send } from "./api"
import { readOrCreateReference, readReference } from "./reference"
import type { Session } from "./session"

export type State =
  | {
      status:
        | "opening"
        | "initial"
        | "loading"
        | "unavailable"
        | "missing"
        | "unknown"
        | "checking"
        | "storage"
        | "refused"
    }
  | { status: "creating" | "interrupted"; action: "create" | "retry" }
  | { status: "registered" | "confirmed" | "recovered" | "continued"; session: Session }

export type Controller = ReturnType<typeof createController>

export function createController(_reopenPage: () => void) {
  let state: State = { status: "opening" }
  const listeners = new Set<() => void>()

  function show(next: State) {
    state = next
    for (const listener of listeners) listener()
  }

  async function check(reference: string) {
    const reply = await send("GET", reference)
    show(reply?.session ? { status: "recovered", session: reply.session } : { status: "missing" })
  }

  return {
    getState: (): State => state,
    subscribe: (listener: () => void) => {
      listeners.add(listener)
      return () => {
        listeners.delete(listener)
      }
    },
    open: async () => {
      const reference = await readReference().catch(() => undefined)
      if (!reference) return show({ status: "initial" })
      show({ status: "loading" })
      await check(reference)
    },
    activate: async () => {
      show({ status: "creating", action: "create" })
      const reference = await readOrCreateReference().catch(() => "")
      const reply = await send("PUT", reference)
      if (reply?.session) return show({ status: "confirmed", session: reply.session })
      if (reply?.code === "invalid_request") return show({ status: "missing" })
      show({ status: "interrupted", action: "create" })
      await check(reference)
    },
  }
}
