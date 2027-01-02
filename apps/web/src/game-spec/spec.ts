/** Format 1, as read from a valid document. The meaning of each field is in specs/007-gamespec.md. */
export interface GameSpec {
  readonly formatVersion: 1
  readonly name: string
  readonly seats: { readonly min: number; readonly max: number }
  readonly parameters: Items<Parameter>
  readonly components: Items<Die>
  readonly counters: Items<Counter>
  readonly computed: Items<Value>
  readonly actions: Items<Action>
  readonly phases: Items<Phase>
  readonly firstPhase: string
  readonly end: {
    readonly ranking: {
      readonly counter: string
      readonly order: "highest" | "lowest"
      readonly tie: "shared"
    }
    readonly highlights: Items<{ readonly when: Condition }>
  }
}

type Items<Item> = Readonly<Record<string, Item>>

export interface Parameter {
  readonly value: number
  readonly min: number
  readonly max: number
  readonly variable: boolean
}

export interface Die {
  readonly kind: "die"
  readonly sides: number
  readonly count: number
  readonly resource: "die-plain"
}

export interface Counter {
  readonly owner: "seat"
  readonly visibility: "public"
  readonly initial: number
}

export type Value =
  | number
  | { readonly op: "parameter" | "counter" | "computed" | "played"; readonly id: string }
  | { readonly op: "highest"; readonly id: string; readonly among: "all" | "others" }
  | { readonly op: "add" | "subtract" | "multiply"; readonly args: readonly Value[] }

export type Condition =
  | { readonly op: "equal" | "less"; readonly args: readonly Value[] }
  | { readonly op: "all" | "any" | "not"; readonly args: readonly Condition[] }

export type Effect = { readonly when?: Condition } & (
  | { readonly op: "roll"; readonly component: string; readonly into: string }
  | { readonly op: "increase"; readonly counter: string; readonly by: Value }
  | { readonly op: "set"; readonly counter: string; readonly to: Value }
)

export interface Action {
  readonly when?: Condition
  readonly effects: readonly Effect[]
}

export type Phase =
  | { readonly mode: "turns"; readonly actions: readonly string[]; readonly next: Next }
  | { readonly mode: "automatic"; readonly effects: readonly Effect[]; readonly next: Next }

export type Next =
  string | null | { readonly repeat: string; readonly max: number; readonly then: string | null }
