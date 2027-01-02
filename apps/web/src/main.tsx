import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { App } from "./app"
import { createController } from "./controller"
import { createVisitController } from "./identity/controller"
import { readAddress } from "./identity/invite"
import { VisitPage } from "./identity/page"
import { text } from "./texts"
import "./styles.css"

function openPage() {
  if (window.location.pathname === "/entrar") {
    document.title = text("visit.title")
    const controller = createVisitController(readAddress())
    controller.open()
    return <VisitPage controller={controller} />
  }
  const controller = createController(() => window.location.reload())
  controller.open()
  return <App controller={controller} />
}

createRoot(document.getElementById("root") as HTMLElement).render(<StrictMode>{openPage()}</StrictMode>)
