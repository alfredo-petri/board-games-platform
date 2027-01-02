const PAWN_COLORS = ["blue", "green", "red"] as const

export interface Session {
  id: string
  name: string
  state: { pawnColor: (typeof PAWN_COLORS)[number]; square: number }
  formatVersion: 1
  createdAt: string
}

export function isSession(value: unknown): value is Session {
  return (
    hasExactly(value, ["id", "name", "state", "formatVersion", "createdAt"]) &&
    matches(value.id, /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/) &&
    matches(value.name, /^(Brisa|Farol|Nuvem) [1-9][0-9]?$/) &&
    isState(value.state) &&
    value.formatVersion === 1 &&
    isInstant(value.createdAt)
  )
}

/** True for an object with these fields and no other. */
export function hasExactly<Field extends string>(
  value: unknown,
  fields: readonly Field[],
): value is Record<Field, unknown> {
  return (
    typeof value === "object" &&
    value !== null &&
    Object.keys(value).length === fields.length &&
    fields.every((field) => Object.hasOwn(value, field))
  )
}

function isState(value: unknown): value is Session["state"] {
  return (
    hasExactly(value, ["pawnColor", "square"]) &&
    PAWN_COLORS.some((color) => color === value.pawnColor) &&
    typeof value.square === "number" &&
    Number.isInteger(value.square) &&
    value.square >= 1 &&
    value.square <= 20
  )
}

export function isInstant(value: unknown): value is string {
  if (!matches(value, /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$/)) return false
  // Impossible dates are either invalid or roll over to another day.
  const instant = new Date(value)
  return !Number.isNaN(instant.getTime()) && instant.toISOString() === value
}

const matches = (value: unknown, pattern: RegExp): value is string =>
  typeof value === "string" && pattern.test(value)
