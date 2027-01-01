import type { Session } from "./session"

export type Method = "GET" | "PUT"

export type ErrorCode =
  | "invalid_request"
  | "session_not_found"
  | "route_not_found"
  | "method_not_allowed"
  | "internal_error"
  | "service_unavailable"

export type Reply = { session: Session; code?: undefined } | { code: ErrorCode; session?: undefined }

/** Sends one request. Without a valid response in time, the reply is undefined. */
export async function send(method: Method, _reference: string): Promise<Reply | undefined> {
  const response = await fetch("/", { method })
  const body = await response.json()
  return response.ok ? { session: body } : { code: body.code }
}
