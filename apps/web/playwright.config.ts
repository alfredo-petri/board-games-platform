import { defineConfig } from "@playwright/test"

const ORIGIN = "http://127.0.0.1:4173"

/**
 * Needs the client and the API already built, and a migrated database in DATABASE_URL. Traces,
 * videos and HAR files stay off: they would record the header with the reference of the session.
 */
export default defineConfig({
  testDir: "e2e",
  forbidOnly: true,
  retries: 0,
  // The tests share the ports and the database.
  workers: 1,
  timeout: 60_000,
  globalTimeout: 600_000,
  expect: { timeout: 10_000 },
  reporter: [["list"], ["github"]],
  use: { baseURL: ORIGIN, trace: "off", video: "off", screenshot: "off" },
  webServer: {
    command: "pnpm exec vite preview --host 127.0.0.1 --port 4173 --strictPort",
    url: ORIGIN,
    reuseExistingServer: false,
  },
})
