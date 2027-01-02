import { useSyncExternalStore } from "react"
import type { VisitController } from "./controller"

/** Not implemented yet: shows nothing. */
export function VisitPage({ controller }: { controller: VisitController }) {
  useSyncExternalStore(controller.subscribe, controller.getState)
  return (
    <main>
      <h1>…</h1>
      <div role="status" id="notice" />
    </main>
  )
}
