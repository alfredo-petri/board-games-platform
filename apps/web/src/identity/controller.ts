import { drawSecret } from "../secret"
import { type Entry, enter, leave, type Reply, read, rename, type Visit } from "./api"
import type { Address } from "./invite"
import { findProblem, type NicknameProblem } from "./nickname"

/** How far an action of the person got. Only `ready` and `missing` accept another attempt. */
export type Step =
  | "ready"
  | "sending"
  | "interrupted"
  | "missing"
  | "registered"
  | "unknown"
  /** Looking again, after `unknown`, or for the visit that prevented an entry. */
  | "checking"

export type State =
  | { screen: "opening" | "reopening" | "unavailable" | "no_invite" }
  | { screen: "entry"; step: Step; problem?: NicknameProblem }
  | { screen: "visit"; visit: Visit; notice?: "entered" | "already" | "renamed" }
  | { screen: "rename"; visit: Visit; step: Step; problem?: NicknameProblem }
  | { screen: "leave"; visit: Visit; step: Step }
  | { screen: "left" | "over" | "unsupported" | "invite_expired" | "invite_invalid" }

export type VisitController = ReturnType<typeof createVisitController>

/** Drives the page of the visit, independently of how it is displayed. */
export function createVisitController(address: Address) {
  let state: State = { screen: "opening" }
  /** The entry in course. Kept only in memory, to repeat exactly the same request. */
  let entry: Entry | undefined
  /** Finds out what happened to the last request. */
  let settle = async () => {}
  /** What follows a result that a check found. The person decides when. */
  let proceed = () => {}
  const listeners = new Set<() => void>()

  function show(next: State) {
    state = next
    for (const listener of listeners) listener()
  }

  /** From here on the invite has no use, so the address no longer shows it. */
  function showVisit(visit: Visit, notice?: "entered" | "already" | "renamed") {
    address.forgetInvite()
    show({ screen: "visit", visit, notice })
  }

  /** Shows the end that an answer brings to any action. Returns whether there was one. */
  function end(reply: Reply): boolean {
    if (reply?.code === "session_required") show({ screen: "over" })
    else if (reply?.code === "cross_origin") show({ screen: "unsupported" })
    else return false
    return true
  }

  async function open() {
    const reply = await read()
    if (reply?.visit) return showVisit(reply.visit)
    if (reply?.code !== "session_required") return show({ screen: "unavailable" })
    if (address.invite) return show({ screen: "entry", step: "ready" })
    show({ screen: address.isMalformed ? "invite_invalid" : "no_invite" })
  }

  function submitEntry(text: string) {
    const nickname = text.trim()
    const problem = findProblem(nickname)
    if (problem) return show({ screen: "entry", step: "ready", problem })
    entry = { invite: address.invite ?? "", attempt: drawSecret(), nickname }
    return sendEntry(entry)
  }

  async function sendEntry(request: Entry) {
    show({ screen: "entry", step: "sending" })
    const reply = await enter(request)
    if (reply?.visit) return showVisit(reply.visit, "entered")
    const code = reply?.code
    switch (code) {
      case "invalid_request":
        return show({ screen: "entry", step: "ready", problem: "visit.name_invalid" })
      case "invite_invalid":
      case "invite_expired":
        return show({ screen: code })
      case "visit_active":
        settle = settleExisting
        show({ screen: "entry", step: "checking" })
        return settle()
    }
    if (end(reply)) return
    settle = settleEntry
    show({ screen: "entry", step: "interrupted" })
    await settle()
  }

  async function settleEntry() {
    const reply = await read()
    if (reply?.visit) {
      address.forgetInvite()
      const { visit } = reply
      proceed = () => show({ screen: "visit", visit })
      return show({ screen: "entry", step: "registered" })
    }
    show({ screen: "entry", step: reply?.code === "session_required" ? "missing" : "unknown" })
  }

  async function settleExisting() {
    const reply = await read()
    if (reply?.visit) return showVisit(reply.visit, "already")
    show({ screen: "entry", step: reply?.code === "session_required" ? "missing" : "unknown" })
  }

  async function submitRename(visit: Visit, text: string) {
    const nickname = text.trim()
    const problem = findProblem(nickname)
    if (problem) return show({ screen: "rename", visit, step: "ready", problem })
    show({ screen: "rename", visit, step: "sending" })
    const reply = await rename(nickname)
    if (reply?.visit) return showVisit(reply.visit, "renamed")
    if (reply?.code === "invalid_request") {
      return show({ screen: "rename", visit, step: "ready", problem: "visit.name_invalid" })
    }
    if (end(reply)) return
    settle = () => settleRename(visit, nickname)
    show({ screen: "rename", visit, step: "interrupted" })
    await settle()
  }

  async function settleRename(before: Visit, nickname: string) {
    const reply = await read()
    if (end(reply)) return
    if (!reply?.visit) return show({ screen: "rename", visit: before, step: "unknown" })
    const { visit } = reply
    proceed = () => show({ screen: "visit", visit })
    show({ screen: "rename", visit, step: visit.nickname === nickname ? "registered" : "missing" })
  }

  async function submitLeave(visit: Visit) {
    show({ screen: "leave", visit, step: "sending" })
    const reply = await leave()
    if (reply?.erased) return show({ screen: "left" })
    if (end(reply)) return
    settle = () => settleLeave(visit)
    show({ screen: "leave", visit, step: "interrupted" })
    await settle()
  }

  async function settleLeave(before: Visit) {
    const reply = await read()
    if (end(reply)) return
    if (!reply?.visit) return show({ screen: "leave", visit: before, step: "unknown" })
    show({ screen: "leave", visit: reply.visit, step: "missing" })
  }

  /** Runs the main command of the current state, with the text of the field, if there is one. */
  async function submit(text = "") {
    if (state.screen === "unavailable") {
      show({ screen: "reopening" })
      return open()
    }
    if (!("step" in state)) return
    switch (state.step) {
      case "registered":
        return proceed()
      case "unknown":
        show({ ...state, step: "checking" })
        return settle()
      case "missing":
      case "ready":
        if (state.screen === "rename") return submitRename(state.visit, text)
        if (state.screen === "leave") return submitLeave(state.visit)
        return state.step === "missing" && entry ? sendEntry(entry) : submitEntry(text)
    }
  }

  /** Opens another screen over the same visit. */
  function go(screen: "visit" | "rename" | "leave") {
    if (!("visit" in state)) return
    const { visit } = state
    show(screen === "visit" ? { screen, visit } : { screen, visit, step: "ready" })
  }

  return {
    open,
    submit,
    go,
    getState: () => state,
    subscribe: (listener: () => void) => {
      listeners.add(listener)
      return () => {
        listeners.delete(listener)
      }
    },
  }
}
