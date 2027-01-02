import { read } from "./api"
import type { Address } from "./invite"

export type VisitController = ReturnType<typeof createVisitController>

/** Not implemented yet: reads the visit and ignores the answer. */
export function createVisitController(_address: Address) {
  const state = { screen: "opening" }
  return {
    open: async () => {
      await read()
    },
    submit: async (_text?: string) => {},
    go: (_screen: "visit" | "rename" | "leave") => {},
    getState: () => state,
    subscribe: (_listener: () => void) => () => {},
  }
}
