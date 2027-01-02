import {
  type FormEvent,
  type ReactNode,
  useCallback,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from "react"
import { text } from "../texts"
import type { VisitController } from "./controller"
import { present } from "./view"

/** Keeps the direction of a nickname from changing the text around it. */
const isolate = (nickname: string) => `\u2068${nickname}\u2069`

const moment = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "short" })

export function VisitPage({ controller }: { controller: VisitController }) {
  const state = useSyncExternalStore(controller.subscribe, controller.getState)
  const [repetitions, setRepetitions] = useState(0)
  const { title, notice, content, field, button, isPending, canGoBack } = present(state)
  const visit = "visit" in state ? state.visit : undefined
  const nickname = visit && isolate(visit.nickname)
  const heading = useRef<HTMLHeadingElement>(null)
  const previousScreen = useRef(state.screen)

  // A mount or a remount (the `key` below) focuses the new heading and keeps the reference. The
  // callback keeps its identity, so it runs only when the element appears or disappears.
  const keepHeading = useCallback((element: HTMLHeadingElement | null) => {
    heading.current = element
    element?.focus()
  }, [])

  // Leaving the reopening removes the focused button only when the new state does not keep it
  // (the `visit.check` button remains in `unavailable`). The title does not change then, so the
  // heading does not remount: move the focus back to it by hand only when the button is gone.
  useEffect(() => {
    const left = previousScreen.current
    previousScreen.current = state.screen
    if (left === "reopening" && state.screen !== "reopening" && button !== "visit.check") {
      heading.current?.focus()
    }
  }, [state.screen, button])

  function submit(name?: string) {
    if (isPending) setRepetitions(repetitions + 1)
    else controller.submit(name)
  }

  const actions = (
    <>
      {button && (
        <button
          type={field ? "submit" : "button"}
          aria-disabled={isPending || undefined}
          aria-describedby={isPending ? "notice" : undefined}
          onClick={field ? undefined : () => submit()}
        >
          {text(button)}
        </button>
      )}
      {canGoBack && (
        <button type="button" onClick={() => controller.go("visit")}>
          {text("visit.back")}
        </button>
      )}
    </>
  )

  return (
    <main>
      {/* A new screen brings a new title, which takes the focus when it appears. */}
      <h1 key={title} ref={keepHeading} tabIndex={-1}>
        {text(title)}
      </h1>
      {/* The region stays; replacing its content announces even a repeated notice. */}
      <div role="status" id="notice">
        {notice && <p key={`${notice} ${repetitions}`}>{text(notice, { nickname: nickname ?? "" })}</p>}
      </div>
      {content && <p>{text(content)}</p>}
      {field ? (
        <NicknameForm
          key={`form ${title}`}
          initial={state.screen === "rename" ? state.visit.nickname : ""}
          isReadOnly={field.isReadOnly}
          problem={field.problem && text(field.problem)}
          attempt={state}
          onSubmit={submit}
        >
          {actions}
        </NicknameForm>
      ) : (
        actions
      )}
      {state.screen === "visit" && (
        <>
          <p>{text("visit.details_name", { nickname: nickname ?? "" })}</p>
          <p>{text("visit.details_until", { time: moment.format(new Date(state.visit.expiresAt)) })}</p>
          <button type="button" onClick={() => controller.go("rename")}>
            {text("visit.rename")}
          </button>
          <button type="button" onClick={() => controller.go("leave")}>
            {text("visit.leave")}
          </button>
        </>
      )}
    </main>
  )
}

interface NicknameFormProps {
  initial: string
  isReadOnly: boolean
  problem?: string
  /** Changes with each result, so that a repeated problem also brings the focus back. */
  attempt: object
  onSubmit: (nickname: string) => void
  children: ReactNode
}

/** Keeps what the person wrote through every notice of the same screen. */
function NicknameForm({ initial, isReadOnly, problem, attempt, onSubmit, children }: NicknameFormProps) {
  const [nickname, setNickname] = useState(initial)
  const input = useRef<HTMLInputElement>(null)

  // biome-ignore lint/correctness/useExhaustiveDependencies: each attempt with a problem moves the focus.
  useEffect(() => {
    if (problem) input.current?.focus()
  }, [problem, attempt])

  function submit(event: FormEvent) {
    event.preventDefault()
    onSubmit(nickname)
  }

  return (
    <form onSubmit={submit} noValidate>
      <label htmlFor="nickname">{text("visit.nickname")}</label>
      <input
        ref={input}
        id="nickname"
        autoComplete="off"
        value={nickname}
        readOnly={isReadOnly}
        aria-invalid={problem ? true : undefined}
        aria-describedby={problem ? "problem" : undefined}
        onChange={(event) => setNickname(event.target.value)}
      />
      {problem && <p id="problem">{problem}</p>}
      {children}
    </form>
  )
}
