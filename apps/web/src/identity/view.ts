import type { TextId } from "../texts"
import type { State, Step } from "./controller"

interface View {
  title: TextId
  notice?: TextId
  /** What the screen says besides the notice. */
  content?: TextId
  /** The field of the nickname, which only accepts changes before a request or after its refusal. */
  field?: { isReadOnly: boolean; problem?: TextId }
  button?: TextId
  isPending?: boolean
  canGoBack?: boolean
}

const isPending = (step: Step) => step === "sending" || step === "interrupted" || step === "checking"

const NOTICES: Record<"entry" | "rename" | "leave", Partial<Record<Step, TextId>>> = {
  entry: {
    sending: "visit.entering",
    interrupted: "visit.enter_interrupted",
    missing: "visit.enter_missing",
    registered: "visit.enter_registered",
  },
  rename: {
    sending: "visit.renaming",
    interrupted: "visit.rename_interrupted",
    missing: "visit.rename_missing",
    registered: "visit.renamed",
  },
  leave: {
    sending: "visit.leaving",
    interrupted: "visit.leave_interrupted",
    missing: "visit.leave_missing",
  },
}

const ACTIONS = { entry: "visit.enter", rename: "visit.save", leave: "visit.confirm_leave" } as const

/** What each state shows, as in the table of states of the specification. */
export function present(state: State): View {
  const title = "visit.title"
  switch (state.screen) {
    case "opening":
      return { title, notice: "visit.opening" }
    case "reopening":
      return { title, notice: "visit.checking", button: "visit.check", isPending: true }
    case "unavailable":
      return { title, notice: "visit.unavailable", button: "visit.check" }
    case "no_invite":
      return { title, notice: "visit.no_invite" }
    case "entry":
      return {
        title,
        ...progress("entry", state.step),
        content: "visit.intro",
        field: { isReadOnly: state.step !== "ready", problem: state.problem },
      }
    case "visit":
      return { title: "visit.active", notice: state.notice && `visit.${state.notice}` }
    case "rename":
      return {
        title: "visit.rename_title",
        ...progress("rename", state.step),
        field: {
          isReadOnly: state.step !== "ready" && state.step !== "missing",
          problem: state.problem,
        },
        canGoBack: state.step === "ready" || state.step === "missing",
      }
    case "leave":
      return {
        title: "visit.leave_title",
        ...progress("leave", state.step),
        content: "visit.leave_effect",
        canGoBack: state.step === "ready" || state.step === "missing",
      }
    case "left":
      return { title: "visit.left", content: "visit.left_effect" }
    case "over":
      return { title: "visit.over", content: "visit.over_effect" }
    case "unsupported":
      return { title: "visit.unsupported" }
    case "invite_expired":
      return { title: "invite.expired" }
    case "invite_invalid":
      return { title: "invite.invalid" }
  }
}

function progress(action: keyof typeof ACTIONS, step: Step) {
  return { notice: notice(action, step), button: button(action, step), isPending: isPending(step) }
}

function notice(action: keyof typeof ACTIONS, step: Step): TextId | undefined {
  if (step === "unknown") return "visit.unknown"
  if (step === "checking") return "visit.checking"
  return NOTICES[action][step]
}

function button(action: keyof typeof ACTIONS, step: Step): TextId {
  if (step === "registered") return "visit.continue"
  if (step === "unknown") return "visit.check"
  if (step === "missing" && action === "entry") return "visit.retry"
  return ACTIONS[action]
}
