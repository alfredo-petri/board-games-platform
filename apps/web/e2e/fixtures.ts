import { type ChildProcess, execFileSync, spawn } from "node:child_process"
import { once } from "node:events"
import { mkdtemp, rm } from "node:fs/promises"
import { tmpdir } from "node:os"
import { join, resolve } from "node:path"
import { test as base, expect } from "@playwright/test"
import { isSessionUrl } from "./session"

const API_BINARY = resolve(import.meta.dirname, "../../../target/debug/board-games-api")
const API_ORIGIN = "http://127.0.0.1:3000"

function databaseUrl(): string {
  const url = process.env.DATABASE_URL
  if (!url) throw new Error("DATABASE_URL must name a migrated and disposable database")
  return url
}

function countSessions(): number {
  const query = "SELECT count(*) FROM example_sessions"
  const options = [`--dbname=${databaseUrl()}`, "--no-psqlrc", "--tuples-only", "--no-align"]
  return Number(execFileSync("psql", [...options, `--command=${query}`], { encoding: "utf8" }))
}

async function readReadiness(): Promise<number | undefined> {
  try {
    // A connection kept open would delay the end of the process.
    const response = await fetch(`${API_ORIGIN}/health/ready`, { headers: { Connection: "close" } })
    await response.text()
    return response.status
  } catch {
    return undefined
  }
}

/** Controls one process of the API. Its diagnostics, which have only categories, go to the log. */
function createApi() {
  let server: ChildProcess | undefined

  async function start() {
    const started = spawn(API_BINARY, ["serve"], {
      env: { DATABASE_URL: databaseUrl(), PORT: "3000" },
      stdio: ["ignore", "ignore", "inherit"],
    })
    server = started
    await expect.poll(readReadiness, { message: "the API must become ready", timeout: 15_000 }).toBe(200)
    expect(started.exitCode, "the API that answers must be the one just started").toBeNull()
  }

  async function stop() {
    if (!server?.pid || server.exitCode !== null || server.signalCode !== null) return
    const ended = once(server, "exit")
    server.kill()
    await ended
  }

  return { start, stop }
}

interface Fixtures {
  /** Running from the start of each test. */
  api: ReturnType<typeof createApi>
  /** Counts the sessions stored since the start of the test. */
  created: () => number
  /** The methods of the requests to the session, in order. */
  sent: string[]
}

export const test = base.extend<Fixtures>({
  /** A new browser profile, kept on disk while the test closes and opens pages. */
  context: async ({ playwright, baseURL }, provide) => {
    const profile = await mkdtemp(join(tmpdir(), "example-session-"))
    try {
      const context = await playwright.chromium.launchPersistentContext(profile, {
        baseURL,
        reducedMotion: "reduce",
      })
      await provide(context)
      await context.close()
    } finally {
      await rm(profile, { recursive: true, force: true, maxRetries: 3 })
    }
  },

  api: [
    // biome-ignore lint/correctness/noEmptyPattern: Playwright reads the dependencies from this pattern.
    async ({}, provide) => {
      const api = createApi()
      try {
        await api.start()
        await provide(api)
      } finally {
        await api.stop()
      }
    },
    { auto: true },
  ],

  // biome-ignore lint/correctness/noEmptyPattern: Playwright reads the dependencies from this pattern.
  created: async ({}, provide) => {
    const before = countSessions()
    await provide(() => countSessions() - before)
  },

  sent: async ({ context }, provide) => {
    const methods: string[] = []
    context.on("request", (request) => {
      if (isSessionUrl(new URL(request.url()))) methods.push(request.method())
    })
    await provide(methods)
  },
})
