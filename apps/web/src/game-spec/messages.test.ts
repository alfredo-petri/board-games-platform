import { describe, expect, it } from "vitest"
import { describeProblem } from "./messages"
import type { Problem } from "./problems"
import { cases } from "./testing/cases"

const problems = new Map(
  cases.flatMap(({ errors }) => errors).map((problem) => [JSON.stringify(problem), problem]),
)

describe("GS19: a message that points and guides", () => {
  it.each([...problems.values()])("is complete for $code in $path", (problem) => {
    const message = describeProblem(problem)

    expect(message).toMatch(/^.+: .+\.$/su)
    expect(message).not.toContain(problem.code)
    expect(message).not.toMatch(/undefined|null(?!, sem aspas)|NaN|\[object|\$?\{\w*\}/)
    if (problem.limit !== undefined) expect(message).toContain(problem.limit.toLocaleString("pt-BR"))
  })

  const examples: [problem: Problem, message: string][] = [
    [
      { path: "/actions/rollDie/effects/1/counter", code: "unknown_reference" },
      "Ações › rollDie › efeito 2 › contador: este nome não existe. Escolha um item já criado ou crie-o antes.",
    ],
    [
      { path: "/phases/bonus/next", code: "unbounded_cycle" },
      "Fases › bonus › próxima fase: este caminho volta à mesma fase sem um máximo de repetições. Use uma repetição com máximo ou aponte para outra fase.",
    ],
    [
      { path: "/phases/bonus/next/max", code: "missing_field" },
      "Fases › bonus › próxima fase › máximo de repetições: este campo é obrigatório. Preencha-o.",
    ],
    [
      { path: "/formatVersion", code: "unsupported_version", limit: 1 },
      "Versão do formato: esta versão não é compatível. O formato aceito é o 1.",
    ],
    [
      { path: "/components/d6/resource", code: "unauthorized_resource" },
      "Componentes › d6 › recurso: este recurso não está no catálogo. Use um recurso do catálogo; endereços e arquivos não são aceitos.",
    ],
    [
      { path: "", code: "document_too_large", limit: 65536 },
      "Documento: o texto passa do tamanho máximo, de 65.536 bytes. Reduza o conteúdo.",
    ],
    [
      { path: "/seats/a~1b~0c", code: "unknown_field" },
      "Assentos › “a/b~c”: este campo não é aceito neste lugar. Retire-o ou confira o nome.",
    ],
  ]

  it.each(examples)("says what to correct: %o", (problem, message) => {
    expect(describeProblem(problem)).toBe(message)
  })

  it("shortens a field name that a person wrote without end", () => {
    const path = `/seats/${"🎲".repeat(5000)}`

    const message = describeProblem({ path, code: "unknown_field" })

    expect(message).toContain(`“${"🎲".repeat(40)}…”`)
    expect(message.length).toBeLessThan(300)
  })

  it("does not take a name of the person for a field of the format", () => {
    expect(describeProblem({ path: "/phases/max/mode", code: "unknown_option" })).toMatch(
      /^Fases › max › modo: /,
    )
    expect(describeProblem({ path: "/counters/constructor/initial", code: "missing_field" })).toMatch(
      /^Contadores › constructor › valor inicial: /,
    )
  })
})
