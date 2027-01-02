const LONGEST = 30

/** Characters that control, hide or reorder text. The contract has the same list. */
const HIDDEN =
  /[\p{Cc}\u{AD}\u{61C}\u{115F}\u{1160}\u{180E}\u{200B}-\u{200F}\u{2028}-\u{202E}\u{2060}-\u{206F}\u{2800}\u{3164}\u{FEFF}\u{FFA0}\u{FFF9}-\u{FFFB}\u{E0000}-\u{E007F}]/u

/** Counted in code points, as the server does. */
const isShort = (text: string) => [...text].length <= LONGEST

export type NicknameProblem = "visit.name_required" | "visit.name_invalid"

/** What is wrong with a nickname, if anything. Whoever calls removes the white space around it. */
export function findProblem(nickname: string): NicknameProblem | undefined {
  if (nickname === "") return "visit.name_required"
  const isPlain = nickname.trim() === nickname && !HIDDEN.test(nickname)
  return isShort(nickname) && isPlain ? undefined : "visit.name_invalid"
}
