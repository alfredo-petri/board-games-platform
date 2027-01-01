import { hasExactly, isSession, type Session } from "./session"

const PATH = "/api/v1/example-session"
const DEADLINE_MS = 6000

const STATUS_BY_CODE = {
  invalid_request: 400,
  session_not_found: 404,
  route_not_found: 404,
  method_not_allowed: 405,
  internal_error: 500,
  service_unavailable: 503,
}

export type Method = "GET" | "PUT"
export type ErrorCode = keyof typeof STATUS_BY_CODE
export type Reply = { session: Session; code?: undefined } | { code: ErrorCode; session?: undefined }

/** Sends one request. Without a valid response in time, the reply is undefined. */
export function send(method: Method, reference: string): Promise<Reply | undefined> {
  return new Promise((resolve) => {
    const aborter = new AbortController()
    const deadline = setTimeout(() => {
      aborter.abort()
      resolve(undefined)
    }, DEADLINE_MS)

    exchange(method, reference, aborter.signal)
      .catch(() => undefined)
      .then((reply) => {
        clearTimeout(deadline)
        resolve(reply)
      })
  })
}

async function exchange(method: Method, reference: string, signal: AbortSignal): Promise<Reply | undefined> {
  const response = await fetch(PATH, {
    method,
    headers: { "Example-Session-Reference": reference },
    cache: "no-store",
    credentials: "omit",
    redirect: "error",
    signal,
  })
  const body: unknown = JSON.parse(await response.text())
  return hasContractHeaders(response) ? readReply(method, response.status, body) : undefined
}

function hasContractHeaders({ status, headers }: Response): boolean {
  return (
    headers.get("Cache-Control") === "no-store" &&
    headers.get("Content-Type") === "application/json" &&
    (status !== 405 || headers.get("Allow") === "GET, PUT")
  )
}

function readReply(method: Method, status: number, body: unknown): Reply | undefined {
  if (status === 200 || (status === 201 && method === "PUT")) {
    return isSession(body) ? { session: body } : undefined
  }
  if (!hasExactly(body, ["code"]) || !isErrorCode(body.code) || STATUS_BY_CODE[body.code] !== status) {
    return undefined
  }
  if (body.code === "session_not_found" && method !== "GET") return undefined
  return { code: body.code }
}

const isErrorCode = (value: unknown): value is ErrorCode =>
  typeof value === "string" && Object.hasOwn(STATUS_BY_CODE, value)
