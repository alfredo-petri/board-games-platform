import { act, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { readOrCreateReference } from "./reference"
import { stubClock } from "./testing/clock"
import { stubDatabase } from "./testing/database"
import { button, expectFocus, notice, openPage, reply, shown, title } from "./testing/page"
import { stubTransport } from "./testing/transport"

const INTERRUPTED = "Não foi possível confirmar a gravação. Vamos conferir."
const MISSING = /^Nesta consulta, a sessão ainda não estava registrada\./
const UNKNOWN = "Ainda não foi possível conferir a sessão."
const STORAGE = "Não foi possível usar os dados deste navegador. Verifique o armazenamento e reabra a página."

let database: ReturnType<typeof stubDatabase>
let transport: ReturnType<typeof stubTransport>

beforeEach(() => {
  database = stubDatabase()
  transport = stubTransport()
})

/** Records what the live region announces: every text inserted in it, even if equal to the last one. */
function listen() {
  const announced: (string | null)[] = []
  new MutationObserver((changes) => {
    for (const { addedNodes } of changes) {
      for (const node of addedNodes) announced.push(node.textContent)
    }
  }).observe(screen.getByRole("status"), { childList: true, subtree: true, characterData: true })
  return announced
}

async function openWithoutReference() {
  openPage()
  await screen.findByRole("button", { name: "Criar sessão de exemplo" })
}

async function openWithReference(answer: string) {
  await readOrCreateReference()
  openPage()
  await shown("Buscando a sessão de exemplo…")
  await reply(transport, "GET", answer)
}

/** Reaches the button from the title and activates it. */
async function activate(key: "{Enter}" | " " = "{Enter}") {
  if (document.activeElement !== button()) await userEvent.tab()
  expectFocus(button())
  await userEvent.keyboard(key)
}

describe("rows of the table of states", () => {
  it("S17: opening and initial keep the focus on the title, one Tab away from the button", async () => {
    openPage()
    const heading = title()
    expectFocus(heading)
    expect(notice()).toBe("Abrindo a sessão de exemplo…")
    expect(screen.queryByRole("button")).toBeNull()

    await screen.findByRole("button", { name: "Criar sessão de exemplo" })
    expect(notice()).toBe("")
    expectFocus(heading)
    await userEvent.tab()
    expectFocus(button())
  })

  it("S17: loading and recovered keep the focus on the title and end there", async () => {
    await readOrCreateReference()
    openPage()
    const heading = title()
    await shown("Buscando a sessão de exemplo…")
    expectFocus(heading)
    expect(screen.queryByRole("button")).toBeNull()

    await reply(transport, "GET", "get-recorded")
    await shown("Sua sessão foi recuperada.")
    expectFocus(heading)
    expect(heading.textContent).toBe("Sessão de exemplo")
    await shown("Brisa 42. Peão azul na casa 7.")
    expect(screen.queryByRole("button")).toBeNull()
  })

  it("S17: creating keeps the focus on the button until the confirmed title takes it", async () => {
    await openWithoutReference()
    await activate("{Enter}")
    expect(notice()).toBe("Criando a sessão…")
    expectFocus(button())

    await reply(transport, "PUT", "put-created")
    await shown("A sessão foi registrada.")
    expectFocus(title())
    expect(title().textContent).toBe("A sessão foi registrada.")
    expect(notice()).toBe("")
  })

  it("S17: interrupted, missing and the repetition keep the focus on the same button", async () => {
    await openWithoutReference()
    await activate(" ")
    const same = button()
    await reply(transport, "PUT", "network failure")
    await shown(INTERRUPTED)
    expectFocus(same)
    expect(same.textContent).toBe("Criar sessão de exemplo")

    await reply(transport, "GET", "get-unknown")
    await shown(MISSING)
    expectFocus(same)
    expect(same.textContent).toBe("Tentar novamente")

    await activate(" ")
    expect(notice()).toBe("Criando a sessão…")
    expectFocus(same)
    expect(same.textContent).toBe("Tentar novamente")
    await reply(transport, "PUT", "put-repeated")
    await shown("A sessão foi registrada.")
    expectFocus(title())
  })

  it("S17: missing at the opening keeps the focus on the title", async () => {
    await openWithReference("get-unknown")
    await shown(MISSING)
    expectFocus(title())
    await activate()
    expect(notice()).toBe("Criando a sessão…")
  })

  it("S17: unavailable, checking, unknown and registered lead to the title of a new screen", async () => {
    await openWithReference("get-unavailable")
    const initialTitle = title()
    await shown("Não foi possível consultar a sessão.")
    expectFocus(initialTitle)

    await activate("{Enter}")
    const same = button()
    expect(notice()).toBe("Conferindo a sessão…")
    await reply(transport, "GET", "network failure")
    await shown(UNKNOWN)
    expectFocus(same)
    expect(same.textContent).toBe("Conferir de novo")

    await activate(" ")
    expect(notice()).toBe("Conferindo a sessão…")
    await reply(transport, "GET", "get-recorded")
    await shown("A sessão foi registrada.")
    expectFocus(same)
    expect(same.textContent).toBe("Continuar")
    expect(title()).toBe(initialTitle)

    await activate("{Enter}")
    expect(title().textContent).toBe("Sua sessão foi recuperada.")
    expectFocus(title())
    expect(notice()).toBe("")
    expect(screen.queryByRole("button")).toBeNull()
  })

  it("S17: refused keeps the button and reopens the page at its title", async () => {
    await openWithoutReference()
    await activate()
    const same = button()
    await reply(transport, "PUT", "put-invalid-alphabet")
    await shown("O pedido de criação é inválido. Reabra a página para conferir se há uma sessão.")
    expectFocus(same)
    expect(same.textContent).toBe("Reabrir página")

    await activate()
    expectFocus(title())
    await shown("Buscando a sessão de exemplo…")
    await reply(transport, "GET", "get-unknown")
    await shown(MISSING)
  })

  it("S17: unavailable storage keeps the button and reopens the page at its title", async () => {
    await openWithoutReference()
    vi.stubGlobal("indexedDB", undefined)
    await activate()
    const same = button()
    await shown(STORAGE)
    expectFocus(same)
    expect(same.textContent).toBe("Reabrir página")
    expect(transport.methods()).toEqual([])

    await activate()
    expectFocus(title())
  })
})

describe("focus and notices", () => {
  it("S17: a response respects the position chosen while waiting, until the screen changes", async () => {
    await openWithoutReference()
    await activate()
    const heading = title()
    heading.focus()

    await reply(transport, "PUT", "network failure")
    await shown(INTERRUPTED)
    expectFocus(heading)
    await reply(transport, "GET", "get-unknown")
    await shown(MISSING)
    expectFocus(heading)

    await activate()
    heading.focus()
    await reply(transport, "PUT", "put-created")
    await shown("A sessão foi registrada.")
    expect(title()).not.toBe(heading)
    expectFocus(title())
  })

  it("S17: a pending button explains itself again and sends nothing", async () => {
    await openWithoutReference()
    const announced = listen()
    expect(button().getAttribute("aria-disabled")).toBeNull()

    await activate()
    expect(button().getAttribute("aria-disabled")).toBe("true")
    expect(button().hasAttribute("disabled")).toBe(false)
    expect(button().getAttribute("aria-describedby")).toBe(screen.getByRole("status").id)
    await userEvent.keyboard("{Enter}")
    await userEvent.keyboard(" ")
    await userEvent.click(button())
    await vi.waitFor(() => expect(announced).toEqual(Array(4).fill("Criando a sessão…")))
    expectFocus(button())

    await reply(transport, "PUT", "network failure")
    await shown(INTERRUPTED)
    await userEvent.keyboard("{Enter}")
    await reply(transport, "GET", "get-unavailable")
    await shown(UNKNOWN)
    await userEvent.keyboard("{Enter}")
    await userEvent.keyboard("{Enter}")
    await reply(transport, "GET", "get-unavailable")
    await shown(UNKNOWN)

    expect(announced.slice(4)).toEqual([
      INTERRUPTED,
      INTERRUPTED,
      UNKNOWN,
      "Conferindo a sessão…",
      "Conferindo a sessão…",
      UNKNOWN,
    ])
    expect(button().getAttribute("aria-disabled")).toBeNull()
    expect(transport.methods()).toEqual(["PUT", "GET", "GET"])
  })

  it("S17: one polite live region announces every notice", async () => {
    openPage()
    const region = screen.getByRole("status")
    const announced = listen()
    await screen.findByRole("button")
    await activate()
    await reply(transport, "PUT", "network failure")
    await shown(INTERRUPTED)
    await reply(transport, "GET", "get-recorded")
    await shown("A sessão foi registrada.")

    expect(screen.getByRole("status")).toBe(region)
    expect(announced).toEqual(["Criando a sessão…", INTERRUPTED, "A sessão foi registrada."])
  })
})

describe("storage deadline", () => {
  /** Lets the withheld event arrive after the deadline, when nothing may change. */
  async function expectNoEffect(deliver: () => void, settle: () => Promise<void>, focused: HTMLElement) {
    await act(async () => {
      deliver()
      await settle()
    })
    expect(notice()).toBe(STORAGE)
    expect(button().textContent).toBe("Reabrir página")
    expectFocus(focused)
  }

  it("S17: an opening without answer keeps the focus on the title and leads to a new one", async () => {
    await readOrCreateReference()
    const clock = stubClock()
    const opening = database.holdOpening()
    openPage()
    const heading = title()
    const deliver = await opening

    await act(() => clock.pass(6000))
    expect(notice()).toBe(STORAGE)
    expectFocus(heading)
    await expectNoEffect(deliver, clock.settle, heading)
    expect(transport.methods()).toEqual([])

    await activate()
    expect(title()).not.toBe(heading)
    expectFocus(title())
    await shown("Buscando a sessão de exemplo…")
    await reply(transport, "GET", "get-recorded")
    await shown("Sua sessão foi recuperada.")
    expectFocus(title())
  })

  it("S17: a creation without confirmation keeps the focus on the button and leads to the title", async () => {
    await openWithoutReference()
    const clock = stubClock()
    const completion = database.holdCompletion()
    await activate()
    const same = button()
    const deliver = await completion

    await act(() => clock.pass(6000))
    expect(notice()).toBe(STORAGE)
    expect(button()).toBe(same)
    expectFocus(same)
    await expectNoEffect(deliver, clock.settle, same)
    expect(transport.methods()).toEqual([])

    await activate()
    expectFocus(title())
    await shown("Buscando a sessão de exemplo…")
    await reply(transport, "GET", "get-unknown")
    await shown(MISSING)
    expectFocus(title())
  })
})
