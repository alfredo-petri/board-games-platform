import { type BrowserContext, expect, type Page, type Route } from "@playwright/test"
import type { Session } from "../src/session"
import { text } from "../src/texts"

export const isSessionUrl = (url: URL) => url.pathname === "/api/v1/example-session"

export const details = ({ name, state }: Session) =>
  text("example.details", { name, color: text(`example.color.${state.pawnColor}`), square: state.square })

/** The session in the next answer to a method, with the status of the answer. */
export async function answerTo(page: Page, method: "GET" | "PUT") {
  const response = await page.waitForResponse(
    (candidate) => isSessionUrl(new URL(candidate.url())) && candidate.request().method() === method,
  )
  return { status: response.status(), session: (await response.json()) as Session }
}

/** Holds the next request to the session until the test decides what happens to it. */
export async function intercept(context: BrowserContext) {
  const { promise, resolve } = Promise.withResolvers<Route>()
  await context.route(isSessionUrl, resolve, { times: 1 })
  return { arrived: promise }
}

/** Lets the API answer, but not the browser know it. Returns the status of the lost answer. */
export async function loseAnswer(route: Route): Promise<number> {
  // The original error would list the headers of the request, including the reference.
  const response = await route.fetch().catch(() => {
    throw new Error("the API did not answer the request")
  })
  await route.abort("connectionreset")
  return response.status()
}

/** Creates the session with the button and returns it, once the page confirms it. */
export async function create(page: Page): Promise<Session> {
  await page.goto("/")
  const answer = answerTo(page, "PUT")
  await page.getByRole("button", { name: text("example.create") }).click()
  const { status, session } = await answer
  expect(status).toBe(201)
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(text("example.confirmed"))
  await expect(page.getByText(details(session))).toBeVisible()
  return session
}

/** Opens another page of the same profile, which must recover the session by itself. */
export async function recover(context: BrowserContext): Promise<Session> {
  const page = await context.newPage()
  const answer = answerTo(page, "GET")
  await page.goto("/")
  const { status, session } = await answer
  expect(status).toBe(200)
  await expect(page.getByRole("status")).toHaveText(text("example.recovered"))
  await expect(page.getByText(details(session))).toBeVisible()
  return session
}
