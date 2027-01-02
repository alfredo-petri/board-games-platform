import { isDeepStrictEqual } from "node:util"
import { expect } from "@playwright/test"
import { text } from "../src/texts"
import { test } from "./fixtures"
import { answerTo, create, details, intercept, loseAnswer, recover } from "./session"

/** Compares every field without printing them when they differ. */
const expectSame = (actual: unknown, expected: unknown) =>
  expect(isDeepStrictEqual(actual, expected), "every field of the session is the same").toBe(true)

test("S03: another page of the same profile recovers the session", async ({
  context,
  page,
  created,
  sent,
}) => {
  const session = await create(page)
  await page.close()

  expectSame(await recover(context), session)

  expect(sent).toEqual(["PUT", "GET"])
  expect(created()).toBe(1)
})

test("S04: another process of the API recovers the session", async ({
  context,
  page,
  api,
  created,
  sent,
}) => {
  const session = await create(page)
  await page.close()
  await api.stop()
  await api.start()

  expectSame(await recover(context), session)

  expect(sent).toEqual(["PUT", "GET"])
  expect(created()).toBe(1)
})

test("S05: two pages that create at the same time share one session", async ({
  context,
  page,
  created,
  sent,
}) => {
  const other = await context.newPage()
  const pages = [page, other]
  for (const each of pages) await each.goto("/")
  const requests = [await intercept(context), await intercept(context)]
  const answers = Promise.all(pages.map((each) => answerTo(each, "PUT")))

  for (const each of pages) await each.getByRole("button", { name: text("example.create") }).click()
  // Neither request leaves the browser before both exist.
  const routes = await Promise.all(requests.map(({ arrived }) => arrived))
  await Promise.all(routes.map((route) => route.continue()))

  const [first, second] = await answers
  expect([first?.status, second?.status].sort()).toEqual([200, 201])
  expectSame(first?.session, second?.session)
  for (const each of pages) {
    await expect(each.getByRole("heading", { level: 1 })).toHaveText(text("example.confirmed"))
  }
  expectSame(await recover(context), first?.session)
  expect(sent).toEqual(["PUT", "PUT", "GET"])
  expect(created()).toBe(1)
})

test("S07: a lost confirmation is checked and only Continue opens the session", async ({
  context,
  page,
  created,
  sent,
}) => {
  await page.goto("/")
  const put = await intercept(context)
  const checked = answerTo(page, "GET")
  await page.getByRole("button", { name: text("example.create") }).click()
  expect(await loseAnswer(await put.arrived)).toBe(201)

  const { session } = await checked
  await expect(page.getByRole("status")).toHaveText(text("example.confirmed"))
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(text("example.title"))
  await expect(page.getByText(details(session))).toBeHidden()
  await page.getByRole("button", { name: text("example.continue") }).click()

  await expect(page.getByRole("heading", { level: 1 })).toHaveText(text("example.recovered"))
  await expect(page.getByText(details(session))).toBeVisible()
  expect(sent).toEqual(["PUT", "GET"])
  expect(created()).toBe(1)
})
