import { hasExactly, isInstant } from "../session"
import { within } from "../within"
import { findProblem } from "./nickname"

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

/** The status of each error and the methods that may receive it. */
const ERRORS = {
  invalid_request: [400, ["POST", "PATCH"]],
  session_required: [401, ["GET", "PATCH", "DELETE"]],
  cross_origin: [403, ["POST", "PATCH", "DELETE"]],
  invite_invalid: [404, ["POST"]],
  route_not_found: [404, ["POST", "GET", "PATCH", "DELETE"]],
  method_not_allowed: [405, ["POST", "GET", "PATCH", "DELETE"]],
  visit_active: [409, ["POST"]],
  invite_expired: [410, ["POST"]],
  internal_error: [500, ["POST", "GET", "PATCH", "DELETE"]],
  service_unavailable: [503, ["POST", "GET", "PATCH", "DELETE"]],
} as const satisfies Record<string, readonly [number, readonly Method[]]>

type ErrorCode = keyof typeof ERRORS

/** Undefined stands for the lack of a valid response, which says nothing about what happened. */
export type Reply = { visit?: Visit; erased?: true; code?: ErrorCode } | undefined

export const enter = (entry: Entry) => send("POST", entry)
export const read = () => send("GET")
export const rename = (nickname: string) => send("PATCH", { nickname })
export const leave = () => send("DELETE")

const send = (method: Method, body?: object): Promise<Reply> =>
  within((signal) => exchange(method, body, signal))

async function exchange(method: Method, body: object | undefined, signal: AbortSignal): Promise<Reply> {
  const response = await fetch(PATH, {
    method,
    ...(body && { headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) }),
    cache: "no-store",
    credentials: "same-origin",
    redirect: "error",
    referrerPolicy: "no-referrer",
    signal,
  })
  const content: unknown = JSON.parse(await response.text())
  return hasContractHeaders(response) ? readReply(method, response.status, content) : undefined
}

function hasContractHeaders({ status, headers }: Response): boolean {
  return (
    headers.get("Cache-Control") === "no-store" &&
    headers.get("Content-Type") === "application/json" &&
    (status !== 405 || headers.get("Allow") === "DELETE, GET, PATCH, POST")
  )
}

function readReply(method: Method, status: number, content: unknown): Reply {
  if (status === 200 && method === "DELETE") {
    return hasExactly(content, ["status"]) && content.status === "erased" ? { erased: true } : undefined
  }
  if (status === 200 || (status === 201 && method === "POST")) {
    return isVisit(content) ? { visit: content } : undefined
  }
  if (!hasExactly(content, ["code"]) || !isErrorCode(content.code)) return undefined
  const [expected, methods]: readonly [number, readonly Method[]] = ERRORS[content.code]
  const isExpected = status === expected && methods.some((candidate) => candidate === method)
  return isExpected ? { code: content.code } : undefined
}

const isErrorCode = (value: unknown): value is ErrorCode =>
  typeof value === "string" && Object.hasOwn(ERRORS, value)

const isVisit = (value: unknown): value is Visit =>
  hasExactly(value, ["nickname", "expiresAt"]) &&
  typeof value.nickname === "string" &&
  findProblem(value.nickname) === undefined &&
  isInstant(value.expiresAt)
