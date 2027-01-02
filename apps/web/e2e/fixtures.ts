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

function countRows(table: "example_sessions" | "visits"): number {
  const query = `SELECT count(*) FROM ${table}`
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

/** Runs a command of whoever operates the pilot and returns what it wrote. */
function operate(...action: string[]): string {
  const env = { DATABASE_URL: databaseUrl(), IDENTITY_MODE: "synthetic", INVITE_TTL_MINUTES: "60" }
  return execFileSync(API_BINARY, ["access", ...action], { encoding: "utf8", env })
}

function issueInvite() {
  const [id, path] = operate("issue").split("\n")
  if (!id?.startsWith("id=") || !path?.startsWith("path="))
    throw new Error("the command did not issue an invite")
  return { path: path.slice("path=".length), revoke: () => operate("revoke", id.slice("id=".length)) }
}

/** Controls one process of the API. Its diagnostics, which have only categories, go to the log. */
function createApi() {
  let server: ChildProcess | undefined

  async function start() {
    const started = spawn(API_BINARY, ["serve"], {
      env: {
        DATABASE_URL: databaseUrl(),
        PORT: "3000",
        IDENTITY_MODE: "synthetic",
        VISIT_TTL_MINUTES: "60",
      },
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
  /** A new invite: the path of its link and the command that revokes it. */
  invite: ReturnType<typeof issueInvite>
  /** Counts the visits stored since the start of the test. */
  visits: () => number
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
    const before = countRows("example_sessions")
    await provide(() => countRows("example_sessions") - before)
  },

  // biome-ignore lint/correctness/noEmptyPattern: Playwright reads the dependencies from this pattern.
  invite: async ({}, provide) => {
    await provide(issueInvite())
  },

  // biome-ignore lint/correctness/noEmptyPattern: Playwright reads the dependencies from this pattern.
  visits: async ({}, provide) => {
    const before = countRows("visits")
    await provide(() => countRows("visits") - before)
  },

  sent: async ({ context }, provide) => {
    const methods: string[] = []
    context.on("request", (request) => {
      if (isSessionUrl(new URL(request.url()))) methods.push(request.method())
    })
    await provide(methods)
  },
})
