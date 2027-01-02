const PATH = "/api/v1/visit"

export interface Visit {
  nickname: string
  expiresAt: string
}

/** What starts a visit. Sending the same one again never starts another. */
export interface Entry {
  invite: string
  attempt: string
  nickname: string
}

export type Method = "POST" | "GET" | "PATCH" | "DELETE"

type ErrorCode =
  | "invalid_request"
  | "session_required"
  | "cross_origin"
  | "invite_invalid"
  | "route_not_found"
  | "method_not_allowed"
  | "visit_active"
  | "invite_expired"
  | "internal_error"
  | "service_unavailable"

/** Undefined stands for the lack of a valid response, which says nothing about what happened. */
export type Reply = { visit?: Visit; erased?: true; code?: ErrorCode } | undefined

export const enter = (entry: Entry) => send("POST", entry)
export const read = () => send("GET")
export const rename = (nickname: string) => send("PATCH", { nickname })
export const leave = () => send("DELETE")

/** Not implemented yet: sends nothing of the request and trusts any answer. */
async function send(_method: Method, _body?: object): Promise<Reply> {
  const response = await fetch(PATH)
  const content = await response.json()
  if (response.status >= 300) return { code: content.code }
  return content.status === "erased" ? { erased: true } : { visit: content }
}
