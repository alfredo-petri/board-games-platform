import { useState, useSyncExternalStore } from "react"
import type { Controller } from "./controller"
import { text } from "./texts"
import { present } from "./view"

const focus = (element: HTMLElement | null) => element?.focus()

export function App({ controller }: { controller: Controller }) {
  const state = useSyncExternalStore(controller.subscribe, controller.getState)
  const [repetitions, setRepetitions] = useState(0)
  const { title, notice, button, pending, session } = present(state)

  function activate() {
    if (pending) setRepetitions(repetitions + 1)
    else controller.activate()
  }

  return (
    <main>
      {/* A new screen brings a new title, which takes the focus when it appears. */}
      <h1 key={title} ref={focus} tabIndex={-1}>
        {text(title)}
      </h1>
      {/* The region stays; replacing its content announces even a repeated notice. */}
      <div role="status" id="notice">
        {notice && <p key={`${notice} ${repetitions}`}>{text(notice)}</p>}
      </div>
      {session && (
        <p>
          {text("example.details", {
            name: session.name,
            color: text(`example.color.${session.state.pawnColor}`),
            square: session.state.square,
          })}
        </p>
      )}
      {button && (
        <button
          type="button"
          aria-disabled={pending}
          aria-describedby={pending ? "notice" : undefined}
          onClick={activate}
        >
          {text(button)}
        </button>
      )}
    </main>
  )
}
