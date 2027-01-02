import react from "@vitejs/plugin-react"
import { defineConfig } from "vitest/config"

const api = process.env.API_PROXY_TARGET ?? "http://127.0.0.1:3000"

export default defineConfig({
  plugins: [react()],
  // The preview server uses the same proxy.
  server: { proxy: { "/api": api, "/health": api } },
  test: {
    // The browser tests in e2e belong to Playwright.
    include: ["src/**/*.test.{ts,tsx}"],
    environment: "jsdom",
    // Testing Library registers its cleanup and act environment through the global hooks.
    globals: true,
    restoreMocks: true,
    unstubGlobals: true,
  },
})
