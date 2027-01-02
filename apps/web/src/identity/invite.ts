import { isSecret } from "../secret"

export interface Address {
  /** The secret of the invite, if the address has a well formed one. */
  invite?: string
  /** Whether the address has something else in its place. */
  isMalformed: boolean
  forgetInvite: () => void
}

/** The invite comes after the `#`, a part of the address that browsers never send to a server. */
export function readAddress(): Address {
  const fragment = window.location.hash.slice(1)
  const invite = isSecret(fragment) ? fragment : undefined
  return {
    invite,
    isMalformed: fragment !== "" && !invite,
    forgetInvite: () => {
      if (window.location.hash) window.history.replaceState(null, "", window.location.pathname)
    },
  }
}
