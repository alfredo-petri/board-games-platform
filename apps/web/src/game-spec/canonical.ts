/** The same text for every valid document with the same content. Its keys have only ASCII letters and digits. */
export function canonicalOf(node: unknown): string {
  if (Array.isArray(node)) return `[${node.map(canonicalOf).join(",")}]`
  if (typeof node !== "object" || node === null) return JSON.stringify(node)
  const fields = Object.entries(node).sort(([a], [b]) => (a < b ? -1 : 1))
  return `{${fields.map(([key, value]) => `${JSON.stringify(key)}:${canonicalOf(value)}`).join(",")}}`
}
