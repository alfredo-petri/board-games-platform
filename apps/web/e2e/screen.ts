import { join } from "node:path"
import AxeBuilder from "@axe-core/playwright"
import { expect, type Locator, type Page } from "@playwright/test"
import { type TextId, text } from "../src/texts"

const SCREENSHOTS = join(import.meta.dirname, "../test-results/screenshots")
const WIDE = { width: 1280, height: 720 }
const NARROW = { width: 320, height: 640 }
const RULES = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"]

interface Screen {
  title?: TextId
  notice?: TextId
  details?: string
  button?: TextId
  pending?: boolean
  focus: "title" | "button"
}

/** Checks a state as a whole and photographs it, under the given name, for the manual check. */
export async function checkScreen(page: Page, name: string, screen: Screen) {
  const { title = "example.title", notice, details, button, pending = false, focus } = screen
  const reading = [text(title), notice && text(notice), details, button && text(button)]
  await expect
    .poll(() => readInOrder(page), { message: `${name}: content in reading order` })
    .toEqual(reading.filter(Boolean))

  const control = page.getByRole("button")
  if (button) await expect(control).toBeEnabled({ enabled: !pending })

  await checkLayout(page, name, focus === "title" ? page.getByRole("heading", { level: 1 }) : control)
}

/** Checks the focus, the automatic rules and the width of a state, and photographs it. */
export async function checkLayout(page: Page, name: string, focused: Locator) {
  await expect(focused).toBeFocused()
  await expect(focused).toBeInViewport({ ratio: 1 })
  const outline = await focused.evaluate(measureOutline)
  expect(outline.style, `${name}: outline of the focus`).toBe("solid")
  expect(outline.width, `${name}: width of the focus`).toBeGreaterThanOrEqual(2)
  expect(outline.contrast, `${name}: contrast of the focus`).toBeGreaterThanOrEqual(3)

  const { violations } = await new AxeBuilder({ page }).withTags(RULES).analyze()
  const found = violations.map(({ id, nodes }) => ({ id, targets: nodes.map(({ target }) => target) }))
  expect(found, `${name}: violations found by axe`).toEqual([])

  const animations = await page.evaluate(() => document.getAnimations().length)
  expect(animations, `${name}: animations with reduced motion`).toBe(0)

  await page.screenshot({ path: join(SCREENSHOTS, `${name}.png`) })
  await page.setViewportSize(NARROW)
  const contentWidth = await page.evaluate(() => document.documentElement.scrollWidth)
  expect(contentWidth, `${name}: width of the content at 320 px`).toBeLessThanOrEqual(NARROW.width)
  await page.screenshot({ path: join(SCREENSHOTS, `${name}-320.png`) })
  await page.setViewportSize(WIDE)
}

async function readInOrder(page: Page): Promise<string[]> {
  const content = await page.getByRole("main").innerText()
  return content.split("\n").filter(Boolean)
}

/** Runs in the page. The outline is drawn over the background of the document. */
function measureOutline(element: Element) {
  const luminance = (color: string) => {
    const channels = (color.match(/[\d.]+/g) ?? []).slice(0, 3).map((channel) => Number(channel) / 255)
    const [red = 0, green = 0, blue = 0] = channels.map((channel) =>
      channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4,
    )
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue
  }
  const { outlineStyle, outlineWidth, outlineColor } = getComputedStyle(element)
  const outline = luminance(outlineColor)
  const background = luminance(getComputedStyle(document.documentElement).backgroundColor)
  return {
    style: outlineStyle,
    width: Number.parseFloat(outlineWidth),
    contrast: (Math.max(outline, background) + 0.05) / (Math.min(outline, background) + 0.05),
  }
}
