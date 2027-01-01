import react from "@vitejs/plugin-react"
import { defineConfig } from "vitest/config"

const api = process.env.API_PROXY_TARGET ?? "http://127.0.0.1:3000"
const proxy = { "/api": api, "/health": api }

export default defineConfig({
  plugins: [react()],
  server: { proxy },
  preview: { proxy },
  test: {
    environment: "jsdom",
    // Testing Library registers its cleanup and act environment through the global hooks.
    globals: true,
    restoreMocks: true,
    unstubGlobals: true,
  },
})
