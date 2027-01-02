export type NicknameProblem = "visit.name_required" | "visit.name_invalid"

/** Not implemented yet: accepts everything. */
export function findProblem(_nickname: string): NicknameProblem | undefined {
  return undefined
}
