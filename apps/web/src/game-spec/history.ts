import type { Problem } from "./problems"
import { readGameSpec } from "./read"

/** A valid version of a game. Neither the text nor its reading ever changes. */
export interface Revision {
  readonly number: number
  readonly text: string
  readonly canonical: string
}

/** The revisions of a game, from 1. */
export type History = readonly Revision[]

export type Proposal =
  | { readonly ok: true; readonly history: History }
  | { readonly ok: false; readonly problems: readonly Problem[] }

export const EMPTY_HISTORY: History = Object.freeze([])

/** Returns another history with the next revision. The given one stays as it was. */
export function proposeRevision(history: History, text: string): Proposal {
  const reading = readGameSpec(text)
  if (!reading.ok) return reading
  const revision = Object.freeze({ number: history.length + 1, text, canonical: reading.canonical })
  return { ok: true, history: Object.freeze([...history, revision]) }
}

export const findRevision = (history: History, number: number): Revision | undefined => history[number - 1]
