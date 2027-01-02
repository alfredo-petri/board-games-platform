import { type BrowserContext, expect, type Page, type Route } from "@playwright/test"
import { type TextId, text } from "../src/texts"
import { test } from "./fixtures"
import { checkLayout } from "./screen"

const isVisitUrl = (url: URL) => url.pathname === "/api/v1/visit"

const title = (page: Page) => page.getByRole("heading", { level: 1 })
const field = (page: Page) => page.getByRole("textbox", { name: text("visit.nickname") })
const button = (page: Page, id: TextId) => page.getByRole("button", { name: text(id) })

async function expectTitle(page: Page, id: TextId) {
  await expect(title(page)).toHaveText(text(id))
  await expect(title(page)).toBeFocused()
}

/** Goes forward with Tab until the button has the focus, and presses Enter. */
async function activate(page: Page, id: TextId) {
  const target = button(page, id)
  await expect(target).toBeVisible()
  for (let steps = 0; steps < 8; steps++) {
    if (await target.evaluate((element) => element === document.activeElement)) break
    await page.keyboard.press("Tab")
  }
  await expect(target).toBeFocused()
  await page.keyboard.press("Enter")
}

async function enter(page: Page, path: string, nickname: string) {
  await page.goto(path)
  await expect(button(page, "visit.enter")).toBeVisible()
  await page.keyboard.press("Tab")
  await expect(field(page)).toBeFocused()
  await page.keyboard.type(nickname)
  await page.keyboard.press("Enter")
}

/** Lets the API answer the next entry, but the browser gets neither the answer nor the cookie. */
async function loseNextEntry(context: BrowserContext) {
  const { promise, resolve } = Promise.withResolvers<number>()
  await context.route(
    isVisitUrl,
    async (route: Route) => {
      // The request leaves from outside the page, which would have declared its origin.
      const headers = { ...route.request().headers(), "sec-fetch-site": "same-origin" }
      const response = await route.fetch({ headers })
      await context.clearCookies()
      await route.abort("connectionreset")
      resolve(response.status())
    },
    { times: 1 },
  )
  return { status: promise }
}

test("I24: a guest enters, corrects the nickname and leaves, only with the keyboard", async ({
  context,
  page,
  invite,
  visits,
}) => {
  const secret = invite.path.split("#")[1] ?? ""
  const leaked: string[] = []
  page.on("request", (request) => {
    // Without the secret in the message of a failure.
    if (request.url().includes(secret)) leaked.push(request.method())
  })

  await page.goto(invite.path)
  await expect(button(page, "visit.enter")).toBeVisible()
  await checkLayout(page, "visit-form", title(page))
  await page.keyboard.press("Tab")
  await page.keyboard.press("Enter")
  await expect(page.getByText(text("visit.name_required"))).toBeVisible()
  await checkLayout(page, "visit-form-problem", field(page))
  await page.keyboard.type("Bia")
  await page.keyboard.press("Enter")

  await expectTitle(page, "visit.active")
  await expect(page.getByRole("status")).toHaveText(text("visit.entered"))
  await checkLayout(page, "visit-active", title(page))
  expect(new URL(page.url()).hash, "the invite left the address").toBe("")
  expect(leaked, "no request has the invite in its address").toEqual([])
  expect(await page.evaluate(() => document.cookie), "the page cannot read the cookie").toBe("")
  const cookies = await context.cookies()
  expect(
    cookies.map(({ name, httpOnly, secure, sameSite }) => ({ name, httpOnly, secure, sameSite })),
  ).toEqual([{ name: "__Host-visit", httpOnly: true, secure: true, sameSite: "Strict" }])
  expect(visits()).toBe(1)

  await page.reload()
  await expectTitle(page, "visit.active")
  await activate(page, "visit.rename")
  await expectTitle(page, "visit.rename_title")
  await checkLayout(page, "visit-rename", title(page))
  await page.keyboard.press("Tab")
  await page.keyboard.press("End")
  await page.keyboard.type(" Lua")
  await page.keyboard.press("Enter")
  await expectTitle(page, "visit.active")
  await expect(page.getByText("Bia Lua")).toBeVisible()

  await activate(page, "visit.leave")
  await expectTitle(page, "visit.leave_title")
  await checkLayout(page, "visit-leave", title(page))
  await activate(page, "visit.confirm_leave")
  await expectTitle(page, "visit.left")
  await checkLayout(page, "visit-left", title(page))
  expect(visits()).toBe(0)
  expect(await context.cookies()).toEqual([])
})

test("I07: a lost entry is repeated without a second visit", async ({ context, page, invite, visits }) => {
  await page.goto(invite.path)
  await expect(button(page, "visit.enter")).toBeVisible()
  // Only now, because the opening already read the visit.
  const lost = await loseNextEntry(context)
  await field(page).fill("Bia")
  await page.keyboard.press("Enter")

  expect(await lost.status).toBe(201)
  await expect(page.getByRole("status")).toHaveText(text("visit.enter_missing"))
  await checkLayout(page, "visit-missing", field(page))
  await activate(page, "visit.retry")

  await expectTitle(page, "visit.active")
  expect(visits()).toBe(1)
})

test("I12: a revoked guest loses the access with the page open", async ({ page, invite }) => {
  await enter(page, invite.path, "Bia")
  await expectTitle(page, "visit.active")
  await activate(page, "visit.rename")
  await expectTitle(page, "visit.rename_title")

  invite.revoke()
  await activate(page, "visit.save")

  await expectTitle(page, "visit.over")
  await checkLayout(page, "visit-over", title(page))
  await page.goto(invite.path)
  await expect(button(page, "visit.enter")).toBeVisible()
  await field(page).fill("Bia")
  await page.keyboard.press("Enter")
  await expectTitle(page, "invite.invalid")
  await checkLayout(page, "visit-invite-invalid", title(page))
})
