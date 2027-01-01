import { useSyncExternalStore } from "react"
import type { Controller } from "./controller"
import { text } from "./texts"
import { present } from "./view"

export function App({ controller }: { controller: Controller }) {
  const state = useSyncExternalStore(controller.subscribe, controller.getState)
  const { title, notice, button, pending } = present(state)

  return (
    <main>
      <h1>{text(title)}</h1>
      {notice && <p role="status">{text(notice)}</p>}
      {button && (
        <button key={button} type="button" disabled={pending} onClick={controller.activate}>
          {text(button)}
        </button>
      )}
    </main>
  )
}
