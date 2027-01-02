/** The initial limits of format 1, from specs/007-gamespec.md. */
export const LIMITS = {
  bytes: 65_536,
  depth: 16,
  problems: 50,
  number: 1_000_000,
  seats: { min: 2, max: 6 },
  sides: { min: 2, max: 100 },
  title: 80,
  terms: { min: 2, max: 8 },
  pieces: 300,
  repeats: 100,
  phases: 32,
  actions: 64,
  effects: 32,
  operations: 2_000,
} as const
