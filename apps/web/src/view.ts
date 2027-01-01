import type { State } from "./controller"
import type { Session } from "./session"
import type { TextId } from "./texts"

export interface View {
  title: TextId
  notice?: TextId
  button?: TextId
  pending?: boolean
  session?: Session
}

/** What each state shows, as in the table of states of the specification. */
export function present(state: State): View {
  const title = "example.title"
  switch (state.status) {
    case "opening":
      return { title, notice: "example.opening" }
    case "initial":
      return { title, button: "example.create" }
    case "loading":
      return { title, notice: "example.loading" }
    case "unavailable":
      return { title, notice: "example.unavailable", button: "example.check" }
    case "missing":
      return { title, notice: "example.missing", button: "example.retry" }
    case "creating":
      return { title, notice: "example.creating", button: `example.${state.action}`, pending: true }
    case "interrupted":
      return { title, notice: "example.interrupted", button: `example.${state.action}`, pending: true }
    case "unknown":
      return { title, notice: "example.unknown", button: "example.check" }
    case "checking":
      return { title, notice: "example.checking", button: "example.check", pending: true }
    case "registered":
      return { title, notice: "example.confirmed", button: "example.continue" }
    case "storage":
      return { title, notice: "example.storage", button: "example.reload" }
    case "refused":
      return { title, notice: "example.refused", button: "example.reload" }
    case "confirmed":
      return { title: "example.confirmed", session: state.session }
    case "recovered":
      return { title, notice: "example.recovered", session: state.session }
    case "continued":
      return { title: "example.recovered", session: state.session }
  }
}
