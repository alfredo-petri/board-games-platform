const DEADLINE_MS = 6000

/** Runs one exchange with the server. Without a valid result in time, cancels it and gives undefined. */
export function within<Result>(
  exchange: (signal: AbortSignal) => Promise<Result | undefined>,
): Promise<Result | undefined> {
  return new Promise((resolve) => {
    const aborter = new AbortController()
    const deadline = setTimeout(() => {
      aborter.abort()
      resolve(undefined)
    }, DEADLINE_MS)

    exchange(aborter.signal)
      .catch(() => undefined)
      .then((result) => {
        clearTimeout(deadline)
        resolve(result)
      })
  })
}
