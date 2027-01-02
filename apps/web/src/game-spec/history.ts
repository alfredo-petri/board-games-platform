import type { Problem } from "./problems"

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
export function proposeRevision(_history: History, _text: string): Proposal {
  return { ok: false, problems: [] }
}

export function findRevision(_history: History, _number: number): Revision | undefined {
  return undefined
}
