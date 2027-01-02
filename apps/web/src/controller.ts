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

/** Drives one page, independently of how it is displayed. */
export function createController(reopenPage: () => void) {
  let state: State = { status: "opening" }
  let reference = ""
  const listeners = new Set<() => void>()

  function show(next: State) {
    state = next
    for (const listener of listeners) listener()
  }

  async function open() {
    try {
      const stored = await readReference()
      if (!stored) return show({ status: "initial" })
      reference = stored
    } catch {
      return show({ status: "storage" })
    }

    show({ status: "loading" })
    const reply = await send("GET", reference)
    if (reply?.session) show({ status: "recovered", session: reply.session })
    else show({ status: reply?.code === "session_not_found" ? "missing" : "unavailable" })
  }

  async function create(action: "create" | "retry") {
    show({ status: "creating", action })
    try {
      if (action === "create") reference = await readOrCreateReference()
      else if ((await readReference()) !== reference) return show({ status: "storage" })
    } catch {
      return show({ status: "storage" })
    }

    const reply = await send("PUT", reference)
    if (reply?.session) return show({ status: "confirmed", session: reply.session })
    if (reply?.code === "invalid_request") return show({ status: "refused" })

    show({ status: "interrupted", action })
    await settle()
  }

  async function check() {
    show({ status: "checking" })
    await settle()
  }

  /** Finds out what happened to an earlier request. */
  async function settle() {
    const reply = await send("GET", reference)
    if (reply?.session) show({ status: "registered", session: reply.session })
    else show({ status: reply?.code === "session_not_found" ? "missing" : "unknown" })
  }

  /** Runs the command offered by the current state, if there is one. */
  async function activate() {
    switch (state.status) {
      case "initial":
        return create("create")
      case "missing":
        return create("retry")
      case "unavailable":
      case "unknown":
        return check()
      case "registered":
        return show({ status: "continued", session: state.session })
      case "storage":
      case "refused":
        return reopenPage()
    }
  }

  return {
    open,
    activate,
    getState: () => state,
    subscribe: (listener: () => void) => {
      listeners.add(listener)
      return () => {
        listeners.delete(listener)
      }
    },
  }
}
