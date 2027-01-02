import { type RenderResult, render, screen } from "@testing-library/react"
import { expect } from "vitest"
import { App } from "../app"
import { createController } from "../controller"
import type { stubTransport } from "./transport"

/** Opens the page as `main.tsx` does. Reopening it mounts a new one over the same browser data. */
export function openPage(): RenderResult {
  const controller = createController(() => {
    page.unmount()
    openPage()
  })
  controller.open()
  const page = render(<App controller={controller} />)
  return page
}

export const title = () => screen.getByRole("heading", { level: 1 })
export const button = () => screen.getByRole("button")
export const notice = () => screen.getByRole("status").textContent

export const expectFocus = (element: HTMLElement) => expect(document.activeElement).toBe(element)

/** Waits for a notice to be on display, whatever the element that announces it. */
export const shown = (text: string | RegExp) => screen.findByText(text)

/** Takes the next request, checks its method and answers it with a fixture or a network failure. */
export async function reply(transport: ReturnType<typeof stubTransport>, method: string, answer: string) {
  const exchange = await transport.next()
  expect(exchange.method).toBe(method)
  if (answer === "network failure") exchange.fail()
  else exchange.respond(answer)
}
