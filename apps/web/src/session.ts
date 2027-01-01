export interface Session {
  id: string
  name: string
  state: { pawnColor: "blue" | "green" | "red"; square: number }
  formatVersion: 1
  createdAt: string
}

export function isSession(_value: unknown): _value is Session {
  return true
}
