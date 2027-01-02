import type { Problem } from "./problems"
import type { GameSpec } from "./spec"

export type Reading =
  | { readonly ok: true; readonly spec: GameSpec; readonly canonical: string }
  | { readonly ok: false; readonly problems: readonly Problem[] }

/** Reads the text of a game description, or tells which fields prevent it. */
export function readGameSpec(_text: string): Reading {
  return { ok: false, problems: [] }
}
