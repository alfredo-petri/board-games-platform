export interface Address {
  /** The secret of the invite, if the address has a well formed one. */
  invite?: string
  /** Whether the address has something else in its place. */
  isMalformed: boolean
  forgetInvite: () => void
}

/** Not implemented yet: finds no invite. */
export const readAddress = (): Address => ({ isMalformed: false, forgetInvite: () => {} })
