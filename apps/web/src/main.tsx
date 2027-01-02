import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { App } from "./app"
import { createController } from "./controller"
import "./styles.css"

const controller = createController(() => window.location.reload())
controller.open()

createRoot(document.getElementById("root") as HTMLElement).render(
  <StrictMode>
    <App controller={controller} />
  </StrictMode>,
)
