/** The codes of contracts/game-spec/cases.json, in the same order. */
export const CODES = [
  "document_too_large",
  "document_too_deep",
  "invalid_json",
  "unsupported_version",
  "missing_field",
  "unknown_field",
  "expected_object",
  "expected_list",
  "expected_text",
  "expected_integer",
  "expected_boolean",
  "expected_value",
  "expected_condition",
  "expected_next",
  "invalid_id",
  "invalid_text",
  "unknown_option",
  "unauthorized_resource",
  "unknown_operation",
  "misplaced_operation",
  "unavailable_operation",
  "below_minimum",
  "above_maximum",
  "too_few_items",
  "too_many_items",
  "duplicate_item",
  "unknown_reference",
  "unbounded_cycle",
  "computed_cycle",
  "too_many_pieces",
  "too_many_repeats",
  "too_many_operations",
] as const

export type Code = (typeof CODES)[number]

/** What prevents a document from being valid, and in which field. */
export interface Problem {
  /** JSON Pointer. Empty for the whole document. */
  readonly path: string
  readonly code: Code
  /** The broken limit or, for `unsupported_version`, the supported format. */
  readonly limit?: number
}

/** The pointer to a field or to a position inside the path. */
export const pointer = (path: string, key: string | number) =>
  `${path}/${String(key).replaceAll("~", "~0").replaceAll("/", "~1")}`

/** In the order of the contract, by path and then by code. */
export const inOrder = (problems: readonly Problem[]): Problem[] =>
  [...problems].sort((a, b) => compareText(a.path, b.path) || compareText(a.code, b.code))

/** Compares by code point. The operators of the language compare by UTF-16 unit. */
function compareText(a: string, b: string): number {
  let index = 0
  while (index < a.length && a[index] === b[index]) index++
  return (a.codePointAt(index) ?? -1) - (b.codePointAt(index) ?? -1)
}
