import { act, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import html from "../index.html?raw"
import { readOrCreateReference } from "./reference"
import { stubDatabase } from "./testing/database"
import { fixture } from "./testing/fixtures"
import { button, notice, openPage, reply, shown, title } from "./testing/page"
import { stubTransport } from "./testing/transport"

const DETAILS = "Brisa 42. Peão azul na casa 7."
const MISSING =
  "Nesta consulta, a sessão ainda não estava registrada. Você pode tentar novamente: o pedido será o mesmo e não criará uma segunda sessão."

let database: ReturnType<typeof stubDatabase>
let transport: ReturnType<typeof stubTransport>

beforeEach(() => {
  database = stubDatabase()
  transport = stubTransport()
})

afterEach(() => vi.useRealTimers())

const press = async () => userEvent.click(button())

async function openWithoutReference() {
  const page = openPage()
  await screen.findByRole("button", { name: "Criar sessão de exemplo" })
  return page
}

describe("session", () => {
  it("S01: creates only on command and shows the confirmed session in writing", async () => {
    await openWithoutReference()
    expect(title().textContent).toBe("Sessão de exemplo")
    expect(transport.methods()).toEqual([])
    expect(await database.storedValues()).toEqual([])

    await press()
    expect(notice()).toBe("Criando a sessão…")
    await reply(transport, "PUT", "put-created")

    await shown("A sessão foi registrada.")
    expect(title().textContent).toBe("A sessão foi registrada.")
    expect(screen.getByText(DETAILS)).toBeTruthy()
    expect(screen.queryByRole("button")).toBeNull()
  })

  it("S03: recovers the same session after the page is closed and opened again", async () => {
    const { unmount } = await openWithoutReference()
    await press()
    await reply(transport, "PUT", "put-created")
    await shown(DETAILS)
    unmount()

    openPage()
    await shown("Buscando a sessão de exemplo…")
    await reply(transport, "GET", "get-recorded")

    await shown(DETAILS)
    expect(title().textContent).toBe("Sessão de exemplo")
    expect(notice()).toBe("Sua sessão foi recuperada.")
    expect(screen.queryByRole("button")).toBeNull()
    expect(transport.methods()).toEqual(["PUT", "GET"])
    expect(transport.references().size).toBe(1)
  })

  it.each([
    ["blue", "Brisa 42. Peão azul na casa 7."],
    ["green", "Brisa 42. Peão verde na casa 7."],
    ["red", "Brisa 42. Peão vermelho na casa 7."],
  ])("S17: names the %s pawn", async (pawnColor, details) => {
    await readOrCreateReference()
    const { response } = fixture("get-recorded")
    response.body = { ...(response.body as object), state: { pawnColor, square: 7 } }

    openPage()
    await shown("Buscando a sessão de exemplo…")
    const exchange = await transport.next()
    exchange.respond(response)

    await shown(details)
  })

  it("S17: declares the language and the title of the document", () => {
    const page = new DOMParser().parseFromString(html, "text/html")

    expect(page.documentElement.lang).toBe("pt-BR")
    expect(page.title).toBe("Sessão de exemplo")
  })
})

describe("failure", () => {
  it("S06: says that the session was not there yet and repeats on command", async () => {
    await openWithoutReference()
    await press()
    await reply(transport, "PUT", "network failure")
    await shown("Não foi possível confirmar a gravação. Vamos conferir.")
    await reply(transport, "GET", "get-unknown")

    await shown(MISSING)
    expect(button().textContent).toBe("Tentar novamente")
    await press()
    await reply(transport, "PUT", "put-created")

    await shown(DETAILS)
    expect(transport.methods()).toEqual(["PUT", "GET", "PUT"])
    expect(transport.references().size).toBe(1)
  })

  it("S07: keeps the screen until the person continues", async () => {
    await openWithoutReference()
    await press()
    await reply(transport, "PUT", "network failure")
    await shown("Não foi possível confirmar a gravação. Vamos conferir.")
    await reply(transport, "GET", "get-recorded")

    await shown("A sessão foi registrada.")
    expect(title().textContent).toBe("Sessão de exemplo")
    expect(screen.queryByText(DETAILS)).toBeNull()
    expect(button().textContent).toBe("Continuar")
    await press()

    expect(title().textContent).toBe("Sua sessão foi recuperada.")
    expect(screen.getByText(DETAILS)).toBeTruthy()
    expect(transport.methods()).toEqual(["PUT", "GET"])
  })

  it("S09: explains a connection without response, at the deadline of each request", async () => {
    await openWithoutReference()
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
    const pass = (milliseconds: number) => act(() => vi.advanceTimersByTimeAsync(milliseconds))

    await act(async () => {
      button().click()
      await transport.next()
    })
    await pass(5999)
    expect(notice()).toBe("Criando a sessão…")
    await pass(1)
    expect(notice()).toBe("Não foi possível confirmar a gravação. Vamos conferir.")
    await pass(6000)

    expect(notice()).toBe("Ainda não foi possível conferir a sessão.")
    expect(button().textContent).toBe("Conferir de novo")
    expect(transport.methods()).toEqual(["PUT", "GET"])
  })

  it("S10: recovers from an unavailable service without reloading", async () => {
    await readOrCreateReference()
    openPage()
    await shown("Buscando a sessão de exemplo…")
    await reply(transport, "GET", "get-unavailable")
    await shown("Não foi possível consultar a sessão.")

    await press()
    expect(notice()).toBe("Conferindo a sessão…")
    await reply(transport, "GET", "get-recorded")
    await shown("A sessão foi registrada.")
    await press()

    expect(screen.getByText(DETAILS)).toBeTruthy()
    expect(transport.methods()).toEqual(["GET", "GET"])
  })

  it("S16: explains unavailable storage and reopens the page", async () => {
    vi.stubGlobal("indexedDB", undefined)
    openPage()

    await shown(
      "Não foi possível usar os dados deste navegador. Verifique o armazenamento e reabra a página.",
    )
    expect(button().textContent).toBe("Reabrir página")
    expect(transport.methods()).toEqual([])

    vi.stubGlobal("indexedDB", database.factory)
    await press()
    await screen.findByRole("button", { name: "Criar sessão de exemplo" })
  })
})

describe("secrecy", () => {
  const MARKER = "synthetic-marker"

  function spyOnConsole() {
    const methods = ["debug", "error", "info", "log", "trace", "warn"] as const
    return methods.map((method) => vi.spyOn(console, method).mockImplementation(() => {}))
  }

  it.each([
    ["text", `<h1>${MARKER}</h1>`, "text/html"],
    ["an extra field", `{"code":"internal_error","detail":"${MARKER}"}`, "application/json"],
    ["an unknown code", `{"code":"${MARKER}"}`, "application/json"],
  ])("S19: never shows or logs a marker sent as %s in an error", async (_, body, type) => {
    const consoles = spyOnConsole()
    const failure = () =>
      new Response(body, {
        status: 500,
        statusText: MARKER,
        headers: { "Cache-Control": "no-store", "Content-Type": type, "X-Detail": MARKER },
      })

    await openWithoutReference()
    await press()
    const put = await transport.next()
    put.respond(failure())
    await shown("Não foi possível confirmar a gravação. Vamos conferir.")
    const get = await transport.next()
    get.respond(failure())
    await shown("Ainda não foi possível conferir a sessão.")

    expect(document.documentElement.outerHTML).not.toContain(MARKER)
    for (const spy of consoles) expect(spy).not.toHaveBeenCalled()
  })

  it("S19: never shows or logs the reference or the id of the session", async () => {
    const consoles = spyOnConsole()
    const { id } = fixture("put-created").response.body as { id: string }

    await openWithoutReference()
    await press()
    const put = await transport.next()
    put.respond("put-created")
    await shown(DETAILS)

    for (const secret of [put.reference, id]) {
      expect(document.documentElement.outerHTML).not.toContain(secret)
      expect(window.location.href).not.toContain(secret)
    }
    for (const spy of consoles) expect(spy).not.toHaveBeenCalled()
  })
})
