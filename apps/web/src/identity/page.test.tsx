import { act, render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { beforeEach, describe, expect, it, vi } from "vitest"
import type { ResponseFixture } from "../testing/fixtures"
import { stubTransport } from "../testing/transport"
import { visitFixture, visitOf } from "../testing/visits"
import { type TextId, text } from "../texts"
import { createVisitController } from "./controller"
import { readAddress } from "./invite"
import { VisitPage } from "./page"

const INVITE = "B".padEnd(43, "A")

let transport: ReturnType<typeof stubTransport>

beforeEach(() => {
  transport = stubTransport()
  window.history.replaceState(null, "", "/entrar")
})

const title = () => screen.getByRole("heading", { level: 1 })
const notice = () => screen.getByRole("status").textContent
const field = () => screen.getByRole<HTMLInputElement>("textbox", { name: text("visit.nickname") })
const button = (id: TextId) => screen.getByRole("button", { name: text(id) })
const buttons = () => screen.queryAllByRole("button").map(({ textContent }) => textContent)
const named = (...ids: TextId[]) => ids.map((id) => text(id))
const expectFocus = (element: HTMLElement) => expect(document.activeElement).toBe(element)
const plain = (content: string | null) => content?.replace(/[\u2068\u2069]/g, "")

/** Opens the page as `main.tsx` does, at the link of an invite unless told otherwise. */
function openPage(fragment = `#${INVITE}`) {
  window.history.replaceState(null, "", `/entrar${fragment}`)
  const controller = createVisitController(readAddress())
  controller.open()
  return render(<VisitPage controller={controller} />)
}

/** Takes the next request, checks its method and answers it. Returns what it sent. */
async function reply(method: string, answer: string | ResponseFixture) {
  const exchange = await transport.next()
  expect(exchange.method).toBe(method)
  await act(async () => {
    if (answer === "network failure") exchange.fail()
    else exchange.respond(typeof answer === "string" ? visitFixture(answer).response : answer)
  })
  return exchange.body as Record<string, string>
}

async function openForm() {
  openPage()
  await reply("GET", "read-session-required")
}

async function openVisit() {
  openPage("")
  await reply("GET", "read-active")
}

/** Reaches the button with Tab, from wherever the focus is, and activates it. */
async function activate(id: TextId, key = "{Enter}") {
  const target = button(id)
  for (let steps = 0; document.activeElement !== target; steps++) {
    expect(steps, `${id} is reachable`).toBeLessThan(8)
    await userEvent.tab()
  }
  await userEvent.keyboard(key)
}

async function write(nickname: string) {
  while (document.activeElement !== field()) await userEvent.tab()
  await userEvent.clear(field())
  await userEvent.keyboard(nickname)
}

/** Records what the live region announces, even if equal to the last text. */
function listen() {
  const announced: (string | null)[] = []
  new MutationObserver((changes) => {
    for (const { addedNodes } of changes) for (const node of addedNodes) announced.push(node.textContent)
  }).observe(screen.getByRole("status"), { childList: true, subtree: true })
  return announced
}

describe("opening", () => {
  it("I24: asks the server first and keeps the focus on the title", async () => {
    openPage()
    const heading = title()

    expect(heading.textContent).toBe("Entrar no piloto")
    expectFocus(heading)
    expect(notice()).toBe(text("visit.opening"))
    expect(buttons()).toEqual([])

    await reply("GET", "read-session-required")
    expect(title()).toBe(heading)
    expectFocus(heading)
    expect(notice()).toBe("")
    expect(screen.getByText(text("visit.intro"))).toBeTruthy()
    expect(buttons()).toEqual(named("visit.enter"))
  })

  it("I24: without an invite explains how to get in", async () => {
    openPage("")
    await reply("GET", "read-session-required")

    expect(notice()).toBe(text("visit.no_invite"))
    expect(screen.queryByRole("textbox")).toBeNull()
    expect(buttons()).toEqual([])
  })

  it.each(["#AAAA", `#${INVITE}=`, `#${"B".repeat(43)}`, "#%00"])(
    "I24: takes %s as an invalid invite without sending it",
    async (fragment) => {
      openPage(fragment)
      await reply("GET", "read-session-required")

      expect(title().textContent).toBe(text("invite.invalid"))
      expectFocus(title())
      expect(buttons()).toEqual([])
      expect(transport.methods()).toEqual(["GET"])
    },
  )

  it("I24: shows an active visit under a new title", async () => {
    await openVisit()

    expect(title().textContent).toBe("Sua visita")
    expectFocus(title())
    expect(plain(document.body.textContent)).toContain("Apelido: Bia")
    expect(document.body.textContent).toMatch(/Válida até 01\/01\/2027,? \d{2}:\d{2}\./)
    expect(buttons()).toEqual(named("visit.rename", "visit.leave"))
  })

  it("I22: offers another check when the server does not answer", async () => {
    openPage()
    await reply("GET", "enter-unconfirmed")
    expect(notice()).toBe(text("visit.unavailable"))
    expectFocus(title())

    await activate("visit.check")
    expect(notice()).toBe(text("visit.checking"))
    expect(button("visit.check").getAttribute("aria-disabled")).toBe("true")
    await reply("GET", "read-session-required")
    expect(buttons()).toEqual(named("visit.enter"))
    // The focused button was removed with the unavailable state: the title keeps the focus.
    expectFocus(title())
  })

  it("I24: leaves the unavailable state for the no-invite screen without losing the focus", async () => {
    openPage("")
    await reply("GET", "enter-unconfirmed")
    expect(notice()).toBe(text("visit.unavailable"))

    await activate("visit.check")
    await reply("GET", "read-session-required")

    expect(notice()).toBe(text("visit.no_invite"))
    expectFocus(title())
  })

  it("I22: keeps the focus on the check button when the new check stays unavailable", async () => {
    openPage()
    await reply("GET", "enter-unconfirmed")
    expect(notice()).toBe(text("visit.unavailable"))

    await activate("visit.check")
    expect(notice()).toBe(text("visit.checking"))
    await reply("GET", "enter-unconfirmed")

    // The button is still there: the focus must not jump to the title.
    expect(notice()).toBe(text("visit.unavailable"))
    expectFocus(button("visit.check"))
  })
})

describe("entry", () => {
  it("I01: sends the invite, a random attempt and the nickname without white space around it", async () => {
    await openForm()
    await write("  Bia ")
    await userEvent.keyboard("{Enter}")
    expect(notice()).toBe(text("visit.entering"))
    const sent = await reply("POST", "enter-created")

    expect(sent).toEqual({ invite: INVITE, attempt: expect.any(String), nickname: "Bia" })
    expect(sent.attempt).toMatch(/^[A-Za-z0-9_-]{42}[AEIMQUYcgkosw048]$/)
    expect(title().textContent).toBe("Sua visita")
    expectFocus(title())
    expect(notice()).toBe("Você entrou.")
  })

  it.each([
    ["{Enter}", "visit.name_required"],
    ["   ", "visit.name_required"],
    ["a".repeat(31), "visit.name_invalid"],
  ] as const)("I17: refuses %j beside the field and sends nothing", async (typed, problem) => {
    await openForm()
    await userEvent.tab()
    await userEvent.keyboard(typed)
    await activate("visit.enter")

    expectFocus(field())
    expect(field().getAttribute("aria-invalid")).toBe("true")
    const description = document.getElementById(field().getAttribute("aria-describedby") ?? "")
    expect(description?.textContent).toBe(text(problem))
    expect(notice()).toBe("")

    // The same problem again also brings the focus back.
    await activate("visit.enter")
    expectFocus(field())
    expect(transport.methods()).toEqual(["GET"])
  })

  it("I17: a nickname that only the server refuses stays in the field", async () => {
    await openForm()
    await write("Bia")
    await activate("visit.enter")
    await reply("POST", "enter-invalid-nickname")

    expectFocus(field())
    expect(field().value).toBe("Bia")
    expect(field().readOnly).toBe(false)
    expect(screen.getByText(text("visit.name_invalid"))).toBeTruthy()
  })

  it.each([
    ["enter-invite-invalid", "invite.invalid"],
    ["enter-invite-expired", "invite.expired"],
    ["enter-cross-origin", "visit.unsupported"],
  ] as const)("I24: %s ends with its explanation as the title", async (answer, expected) => {
    await openForm()
    await write("Bia")
    await activate("visit.enter")
    await reply("POST", answer)

    expect(title().textContent).toBe(text(expected))
    expectFocus(title())
    expect(buttons()).toEqual([])
    expect(screen.queryByRole("textbox")).toBeNull()
  })

  it("I10: a visit that already exists is shown, not replaced", async () => {
    await openForm()
    await write("Lua")
    await activate("visit.enter")
    await reply("POST", "enter-visit-active")
    expect(notice()).toBe(text("visit.checking"))
    await reply("GET", "read-active")

    expect(title().textContent).toBe("Sua visita")
    expect(notice()).toBe(text("visit.already"))
    expect(plain(document.body.textContent)).toContain("Apelido: Bia")
  })

  it("I07: repeats exactly the same request after a check finds no visit", async () => {
    await openForm()
    await write("Bia")
    await activate("visit.enter")
    const enterButton = button("visit.enter")
    const first = await reply("POST", "network failure")
    expect(notice()).toBe(text("visit.enter_interrupted"))
    expectFocus(enterButton)
    expect(field().readOnly).toBe(true)
    await reply("GET", "read-session-required")

    expect(notice()).toBe(text("visit.enter_missing"))
    expectFocus(enterButton)
    expect(enterButton.textContent).toBe("Tentar novamente")
    expect(field().readOnly).toBe(true)
    await userEvent.keyboard("{Enter}")
    const second = await reply("POST", "enter-repeated")

    expect(second).toEqual(first)
    expect(title().textContent).toBe("Sua visita")
  })

  it("I07: an entry found by the check waits for the person to continue", async () => {
    await openForm()
    await write("Bia")
    await activate("visit.enter")
    await reply("POST", "enter-unconfirmed")
    await reply("GET", "read-active")

    expect(notice()).toBe(text("visit.enter_registered"))
    expect(title().textContent).toBe("Entrar no piloto")
    expect(buttons()).toEqual(named("visit.continue"))
    await userEvent.keyboard("{Enter}")
    expect(title().textContent).toBe("Sua visita")
    expectFocus(title())
    expect(transport.methods()).toEqual(["GET", "POST", "GET"])
  })

  it("I22: an unknown result is checked again and never sent again by itself", async () => {
    await openForm()
    await write("Bia")
    await activate("visit.enter")
    await reply("POST", "network failure")
    await reply("GET", "network failure")
    expect(notice()).toBe(text("visit.unknown"))

    await activate("visit.check")
    expect(notice()).toBe(text("visit.checking"))
    await reply("GET", "read-active")
    expect(notice()).toBe(text("visit.enter_registered"))
    expect(transport.methods()).toEqual(["GET", "POST", "GET", "GET"])
  })

  it("I24: a pending button explains itself again and sends nothing", async () => {
    await openForm()
    await write("Bia")
    const announced = listen()
    await activate("visit.enter")
    expect(button("visit.enter").getAttribute("aria-disabled")).toBe("true")
    expect(button("visit.enter").getAttribute("aria-describedby")).toBe(screen.getByRole("status").id)

    await userEvent.keyboard("{Enter}")
    await userEvent.keyboard(" ")
    await vi.waitFor(() => expect(announced).toEqual(Array(3).fill(text("visit.entering"))))
    expect(transport.methods()).toEqual(["GET", "POST"])
  })
})

describe("correction", () => {
  async function openCorrection() {
    await openVisit()
    await activate("visit.rename")
  }

  it("I03: starts from the current nickname and returns to the visit with the new one", async () => {
    await openCorrection()
    expect(title().textContent).toBe("Corrigir apelido")
    expectFocus(title())
    expect(field().value).toBe("Bia")
    expect(buttons()).toEqual(named("visit.save", "visit.back"))

    await write("Bia Lua")
    await activate("visit.save")
    expect(notice()).toBe(text("visit.renaming"))
    expect(buttons()).toEqual(named("visit.save"))
    expect(await reply("PATCH", "rename-saved")).toEqual({ nickname: "Bia Lua" })

    expect(title().textContent).toBe("Sua visita")
    expectFocus(title())
    expect(notice()).toBe("Apelido corrigido.")
    expect(plain(document.body.textContent)).toContain("Apelido: Bia Lua")
  })

  it("I24: going back changes nothing", async () => {
    await openCorrection()
    await write("Outra")
    await activate("visit.back")

    expect(title().textContent).toBe("Sua visita")
    expectFocus(title())
    expect(plain(document.body.textContent)).toContain("Apelido: Bia")
    expect(transport.methods()).toEqual(["GET"])
  })

  it("I22: tells a saved correction from one that was not there yet", async () => {
    await openCorrection()
    await write("Bia Lua")
    await activate("visit.save")
    await reply("PATCH", "network failure")
    expect(notice()).toBe(text("visit.rename_interrupted"))
    await reply("GET", "read-active")

    expect(plain(notice())).toBe("Nesta consulta, seu apelido ainda era Bia. Você pode salvar novamente.")
    expect(field().value).toBe("Bia Lua")
    expect(field().readOnly).toBe(false)
    await activate("visit.save")
    await reply("PATCH", "enter-unconfirmed")
    await reply("GET", visitOf("Bia Lua"))

    expect(notice()).toBe("Apelido corrigido.")
    await activate("visit.continue")
    expect(title().textContent).toBe("Sua visita")
    expect(plain(document.body.textContent)).toContain("Apelido: Bia Lua")
  })

  it("I12: a visit that ended takes the place of the screen", async () => {
    await openCorrection()
    await write("Lua")
    await activate("visit.save")
    await reply("PATCH", "read-session-required")

    expect(title().textContent).toBe(text("visit.over"))
    expectFocus(title())
    expect(buttons()).toEqual([])
    expect(plain(document.body.textContent)).not.toContain("Bia")
  })
})

describe("exit", () => {
  async function openExit() {
    await openVisit()
    await activate("visit.leave")
  }

  it("I04: explains the effect, asks for confirmation and only then erases", async () => {
    await openExit()
    expect(title().textContent).toBe(text("visit.leave_title"))
    expectFocus(title())
    expect(screen.getByText(text("visit.leave_effect"))).toBeTruthy()
    expect(buttons()).toEqual(named("visit.confirm_leave", "visit.back"))
    expect(transport.methods()).toEqual(["GET"])

    await activate("visit.confirm_leave", " ")
    expect(notice()).toBe(text("visit.leaving"))
    await reply("DELETE", "leave-erased")

    expect(title().textContent).toBe("Visita encerrada")
    expectFocus(title())
    expect(screen.getByText(text("visit.left_effect"))).toBeTruthy()
    expect(buttons()).toEqual([])
    expect(plain(document.body.textContent)).not.toContain("Bia")
  })

  it("I22: after a lost answer, a visit still there can be left again", async () => {
    await openExit()
    await activate("visit.confirm_leave")
    await reply("DELETE", "network failure")
    expect(notice()).toBe(text("visit.leave_interrupted"))
    await reply("GET", "read-active")

    expect(notice()).toBe(text("visit.leave_missing"))
    expect(buttons()).toEqual(named("visit.confirm_leave", "visit.back"))
    await activate("visit.confirm_leave")
    await reply("DELETE", "leave-erased")
    expect(title().textContent).toBe("Visita encerrada")
  })

  it("I22: after a lost answer, a missing visit does not claim that the data was erased", async () => {
    await openExit()
    await activate("visit.confirm_leave")
    await reply("DELETE", "network failure")
    await reply("GET", "read-session-required")

    expect(title().textContent).toBe(text("visit.over"))
    expectFocus(title())
    expect(document.body.textContent).not.toContain("apagados")
  })
})

describe("secrecy", () => {
  it("I24: the invite leaves the address with the entry, and no secret is ever shown", async () => {
    const methods = ["debug", "error", "info", "log", "trace", "warn"] as const
    const consoles = methods.map((method) => vi.spyOn(console, method).mockImplementation(() => {}))
    const entries = window.history.length
    await openForm()
    expect(window.location.hash).toBe(`#${INVITE}`)

    await write("Bia")
    await activate("visit.enter")
    const { attempt = "" } = await reply("POST", "enter-created")

    expect(window.location.href).not.toContain(INVITE)
    expect(window.location.pathname).toBe("/entrar")
    expect(window.history.length).toBe(entries)
    for (const secret of [INVITE, attempt]) {
      expect(document.documentElement.outerHTML).not.toContain(secret)
      expect(window.location.href).not.toContain(secret)
    }
    for (const spy of consoles) expect(spy).not.toHaveBeenCalled()
  })

  it("I24: a visit found by a check also removes the invite from the address", async () => {
    await openForm()
    await write("Bia")
    await activate("visit.enter")
    await reply("POST", "network failure")
    expect(window.location.hash).toBe(`#${INVITE}`)
    await reply("GET", "read-active")

    expect(window.location.hash).toBe("")
  })

  it("I24: the page neither asks for an age nor shows a legal text", async () => {
    await openForm()

    expect(document.body.textContent).not.toMatch(/\bidade\b|\banos\b|\btermos?\b|aceito|consentimento/i)
    expect(screen.queryByRole("checkbox")).toBeNull()
  })
})
