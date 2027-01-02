import { type BrowserContext, expect, type Page } from "@playwright/test"
import { type TextId, text } from "../src/texts"
import { test } from "./fixtures"
import { checkScreen } from "./screen"
import { answerTo, create, details, intercept, loseAnswer } from "./session"

/**
 * Makes the page under test wait for its database: another page keeps a connection open and asks
 * for the deletion, which the browser has to finish first. Closing that page ends the wait.
 */
async function occupyStorage(context: BrowserContext) {
  const occupant = await context.newPage()
  await occupant.goto("/health/live")
  await occupant.evaluate(
    () =>
      new Promise<void>((resolve, reject) => {
        const opening = indexedDB.open("example-session")
        opening.onerror = () => reject(opening.error)
        opening.onsuccess = () => {
          // Without a reference, the browser could collect the connection and close it.
          Object.assign(window, { connection: opening.result })
          indexedDB.deleteDatabase("example-session").onblocked = () => resolve()
        }
      }),
  )
  return occupant
}

/** Waits for the button, reaches it with Tab if the focus is elsewhere, and presses the key. */
async function activate(page: Page, button: TextId, key: "Enter" | "Space" = "Enter") {
  const control = page.getByRole("button", { name: text(button) })
  await expect(control).toBeVisible()
  const focused = await control.evaluate((element) => element === document.activeElement)
  if (!focused) await page.keyboard.press("Tab")
  await expect(control).toBeFocused()
  await page.keyboard.press(key)
}

test("S17: creating and recovering", async ({ context, page, created, sent }) => {
  await page.goto("/")
  await checkScreen(page, "initial", { button: "example.create", focus: "title" })

  const put = await intercept(context)
  await activate(page, "example.create")
  const creating = await put.arrived
  await page.keyboard.press("Enter")
  await page.keyboard.press("Space")
  await checkScreen(page, "creating", {
    notice: "example.creating",
    button: "example.create",
    pending: true,
    focus: "button",
  })
  expect(sent).toEqual(["PUT"])

  const answer = answerTo(page, "PUT")
  await creating.continue()
  const { session } = await answer
  await checkScreen(page, "confirmed", {
    title: "example.confirmed",
    details: details(session),
    focus: "title",
  })

  const get = await intercept(context)
  await page.reload()
  const loading = await get.arrived
  await checkScreen(page, "loading", { notice: "example.loading", focus: "title" })
  await loading.continue()
  await checkScreen(page, "recovered", {
    notice: "example.recovered",
    details: details(session),
    focus: "title",
  })
  expect(sent).toEqual(["PUT", "GET"])
  expect(created()).toBe(1)
})

test("S17: interruption, repetition and checks", async ({ context, page, created, sent }) => {
  await page.goto("/")
  const firstPut = await intercept(context)
  await activate(page, "example.create", "Space")
  const neverSent = await firstPut.arrived
  const firstGet = await intercept(context)
  await neverSent.abort("connectionreset")
  const checkingFirst = await firstGet.arrived
  await page.keyboard.press("Enter")
  await checkScreen(page, "interrupted", {
    notice: "example.interrupted",
    button: "example.create",
    pending: true,
    focus: "button",
  })
  expect(sent).toEqual(["PUT", "GET"])
  await checkingFirst.continue()
  await checkScreen(page, "missing", {
    notice: "example.missing",
    button: "example.retry",
    focus: "button",
  })
  expect(created()).toBe(0)

  const secondPut = await intercept(context)
  await activate(page, "example.retry")
  const confirmed = await secondPut.arrived
  const secondGet = await intercept(context)
  expect(await loseAnswer(confirmed)).toBe(201)
  await (await secondGet.arrived).abort("connectionreset")
  await checkScreen(page, "unknown", {
    notice: "example.unknown",
    button: "example.check",
    focus: "button",
  })

  const thirdGet = await intercept(context)
  await activate(page, "example.check")
  const checkingAgain = await thirdGet.arrived
  await page.keyboard.press("Space")
  await checkScreen(page, "checking", {
    notice: "example.checking",
    button: "example.check",
    pending: true,
    focus: "button",
  })
  const answer = answerTo(page, "GET")
  await checkingAgain.continue()
  const { session } = await answer
  await checkScreen(page, "registered", {
    notice: "example.confirmed",
    button: "example.continue",
    focus: "button",
  })

  await activate(page, "example.continue")
  await checkScreen(page, "continued", {
    title: "example.recovered",
    details: details(session),
    focus: "title",
  })
  expect(sent).toEqual(["PUT", "GET", "PUT", "GET", "GET"])
  expect(created()).toBe(1)
})

test("S10, S17: the API is down at the opening and then returns", async ({ page, api, created, sent }) => {
  const session = await create(page)
  await api.stop()
  await page.reload()
  await checkScreen(page, "unavailable", {
    notice: "example.unavailable",
    button: "example.check",
    focus: "title",
  })

  await api.start()
  await activate(page, "example.check")
  await expect(page.getByRole("status")).toHaveText(text("example.confirmed"))
  await activate(page, "example.continue")

  await expect(page.getByRole("heading", { level: 1 })).toHaveText(text("example.recovered"))
  await expect(page.getByText(details(session))).toBeVisible()
  expect(sent).toEqual(["PUT", "GET", "GET"])
  expect(created()).toBe(1)
})

test("S17: a refused request", async ({ context, page, created, sent }) => {
  await page.goto("/")
  const put = await intercept(context)
  await activate(page, "example.create")
  const route = await put.arrived
  // The page never sends an invalid reference, so the test spoils it for the API to refuse.
  await route.continue({ headers: { ...route.request().headers(), "example-session-reference": "AAAA" } })
  await checkScreen(page, "refused", {
    notice: "example.refused",
    button: "example.reload",
    focus: "button",
  })
  expect(created()).toBe(0)

  await activate(page, "example.reload")
  await checkScreen(page, "missing-at-opening", {
    notice: "example.missing",
    button: "example.retry",
    focus: "title",
  })
  expect(sent).toEqual(["PUT", "GET"])
})

test("S16, S17: the browser database does not answer", async ({ context, page, sent }) => {
  const occupant = await occupyStorage(context)
  await page.goto("/")
  await checkScreen(page, "opening", { notice: "example.opening", focus: "title" })

  // The page gives up by itself, six seconds after it opened.
  await checkScreen(page, "storage", {
    notice: "example.storage",
    button: "example.reload",
    focus: "title",
  })
  expect(sent).toEqual([])

  await occupant.close()
  await activate(page, "example.reload")
  await expect(page.getByRole("button", { name: text("example.create") })).toBeVisible()
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused()
  expect(sent).toEqual([])
})
