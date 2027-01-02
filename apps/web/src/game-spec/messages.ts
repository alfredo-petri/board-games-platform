import { LIMITS } from "./limits"
import type { Code, Problem } from "./problems"

/** Tells a person which field has the problem and what to correct. */
export function describeProblem(problem: Problem): string {
  const text = TEXTS[problem.code]
  return `${placeOf(problem)}: ${typeof text === "string" ? text : text(problem.limit ?? 0)}`
}

/** A part of the format: fields of the format, items that the author named or a list. */
type Place =
  | { readonly fields: Readonly<Record<string, Field>> }
  | { readonly named: Place }
  | { readonly each: string; readonly item?: Place }

type Field = readonly [label: string, inside?: Place]

/** Values, conditions and effects together, because the path does not say which operation it is. */
const RULE: Place = {
  fields: {
    op: ["operação"],
    id: ["nome citado"],
    among: ["comparar com"],
    component: ["componente"],
    into: ["contador que recebe"],
    counter: ["contador"],
    get by(): Field {
      return ["valor a somar", RULE]
    },
    get to(): Field {
      return ["novo valor", RULE]
    },
    get when(): Field {
      return ["condição", RULE]
    },
    get args(): Field {
      return ["partes", { each: "parte", item: RULE }]
    },
  },
}

const EFFECTS: Field = ["efeitos", { each: "efeito", item: RULE }]

const NEXT: Place = {
  fields: {
    repeat: ["fase repetida"],
    max: ["máximo de repetições"],
    // biome-ignore lint/suspicious/noThenProperty: a field of the contract, in an object that is never awaited.
    then: ["fase depois das repetições"],
  },
}

const PARAMETER: Place = {
  fields: { value: ["valor"], min: ["mínimo"], max: ["máximo"], variable: ["pode variar"] },
}

const COMPONENT: Place = {
  fields: { kind: ["tipo"], sides: ["lados"], count: ["quantidade"], resource: ["recurso"] },
}

const COUNTER: Place = {
  fields: { owner: ["dono"], visibility: ["visibilidade"], initial: ["valor inicial"] },
}

const ACTION: Place = { fields: { when: ["condição", RULE], effects: EFFECTS } }

const PHASE: Place = {
  fields: {
    mode: ["modo"],
    actions: ["ações", { each: "ação" }],
    effects: EFFECTS,
    next: ["próxima fase", NEXT],
  },
}

const END: Place = {
  fields: {
    ranking: ["classificação", { fields: { counter: ["contador"], order: ["ordem"], tie: ["empate"] } }],
    highlights: ["destaques", { named: { fields: { when: ["condição", RULE] } } }],
  },
}

const DOCUMENT: Place = {
  fields: {
    formatVersion: ["Versão do formato"],
    name: ["Título"],
    seats: ["Assentos", { fields: { min: ["mínimo"], max: ["máximo"] } }],
    parameters: ["Parâmetros", { named: PARAMETER }],
    components: ["Componentes", { named: COMPONENT }],
    counters: ["Contadores", { named: COUNTER }],
    computed: ["Valores calculados", { named: RULE }],
    actions: ["Ações", { named: ACTION }],
    phases: ["Fases", { named: PHASE }],
    firstPhase: ["Primeira fase"],
    end: ["Fim da partida", END],
  },
}

/** The JSON Pointer of the problem, in the words of the format and with the names that the author wrote. */
function placeOf({ path, code }: Problem): string {
  const keys = path
    .split("/")
    .slice(1)
    .map((key) => key.replaceAll("~1", "/").replaceAll("~0", "~"))
  const names: string[] = []
  let place: Place | undefined = DOCUMENT
  for (const [index, key] of keys.entries()) {
    if (place && "each" in place) {
      // The item replaces the name of its list.
      names[names.length - 1] = `${place.each} ${Number(key) + 1}`
      place = place.item
    } else if (place && "named" in place) {
      names.push(shortened(key))
      place = place.named
    } else {
      // An unknown field can have the name of a field that exists in another variant.
      const unknown = code === "unknown_field" && index === keys.length - 1
      const field: Field | undefined =
        !unknown && place && Object.hasOwn(place.fields, key) ? place.fields[key] : undefined
      names.push(field ? field[0] : `“${shortened(key)}”`)
      place = field?.[1]
    }
  }
  return names.join(" › ") || "Documento"
}

function shortened(name: string): string {
  const points = [...name]
  if (points.length === 0) return "(nome vazio)"
  return points.length > 40 ? `${points.slice(0, 40).join("")}…` : name
}

const number = (value: number) => value.toLocaleString("pt-BR")

const itemCount = (amount: number) => `${number(amount)} ${amount === 1 ? "item" : "itens"}`

const TEXTS: Record<Code, string | ((limit: number) => string)> = {
  document_too_large: (limit) =>
    `o texto passa do tamanho máximo, de ${number(limit)} bytes. Reduza o conteúdo.`,
  document_too_deep: (limit) =>
    `há partes demais uma dentro da outra; o máximo é de ${number(limit)} níveis. Simplifique os trechos mais encaixados.`,
  invalid_json:
    "o texto não pôde ser lido. Confira aspas, vírgulas, chaves e colchetes e retire comentários, símbolos incompletos ou números enormes.",
  unsupported_version: (limit) => `esta versão não é compatível. O formato aceito é o ${number(limit)}.`,
  missing_field: "este campo é obrigatório. Preencha-o.",
  unknown_field: "este campo não é aceito neste lugar. Retire-o ou confira o nome.",
  expected_object: "é preciso um grupo de campos aqui. Coloque o conteúdo entre chaves.",
  expected_list: "é preciso uma lista aqui. Coloque os itens entre colchetes.",
  expected_text: "é preciso um texto aqui. Escreva-o entre aspas.",
  expected_integer: "é preciso um número inteiro aqui. Escreva só o número, sem aspas nem casas decimais.",
  expected_boolean: "é preciso dizer sim ou não aqui. Use true para sim ou false para não, sem aspas.",
  expected_value:
    "é preciso um número ou uma conta aqui. Escreva o número sem aspas ou monte a conta com as operações do formato.",
  expected_condition:
    "é preciso uma condição aqui. Monte-a com uma comparação ou uma combinação de condições.",
  expected_next:
    "não dá para saber o que vem depois. Informe o nome de uma fase ou null, sem aspas, para encerrar a partida.",
  invalid_id:
    "este nome não segue o padrão. Comece com letra minúscula e use até 40 letras sem acento ou números, sem espaços.",
  invalid_text: `este texto não é aceito. Escreva de 1 a ${LIMITS.title} caracteres, sem espaço nas pontas, quebra de linha ou tabulação.`,
  unknown_option: "esta opção não é aceita neste campo. Escolha uma das opções do formato.",
  unauthorized_resource:
    "este recurso não está no catálogo. Use um recurso do catálogo; endereços e arquivos não são aceitos.",
  unknown_operation: "esta operação não existe. Escolha uma das operações do formato.",
  misplaced_operation:
    "esta operação não cabe neste lugar. Use uma conta onde vai um número, uma comparação onde vai uma condição e uma mudança no jogo onde vai um efeito.",
  unavailable_operation:
    "esta operação ainda não está disponível, porque depende de uma decisão. Retire-a ou escolha outra.",
  below_minimum: (limit) =>
    `o número é menor que o mínimo aceito aqui, que é ${number(limit)}. Use ${number(limit)} ou mais.`,
  above_maximum: (limit) =>
    `o número é maior que o máximo aceito aqui, que é ${number(limit)}. Use ${number(limit)} ou menos.`,
  too_few_items: (limit) => `a lista precisa de pelo menos ${itemCount(limit)}. Acrescente o que falta.`,
  too_many_items: (limit) =>
    `há itens demais; o máximo aqui é de ${itemCount(limit)}. Retire o que passa disso.`,
  duplicate_item: "este item já aparece antes nesta lista. Retire a repetição.",
  unknown_reference: "este nome não existe. Escolha um item já criado ou crie-o antes.",
  unbounded_cycle:
    "este caminho volta à mesma fase sem um máximo de repetições. Use uma repetição com máximo ou aponte para outra fase.",
  computed_cycle:
    "este valor depende dele mesmo, direta ou indiretamente. Mude a conta para que ela não volte a este valor.",
  too_many_pieces: (limit) =>
    `a soma das peças passa do máximo de ${number(limit)}. Reduza a quantidade de peças.`,
  too_many_repeats: (limit) =>
    `a soma dos máximos de repetições passa de ${number(limit)}. Reduza o máximo de uma ou mais repetições.`,
  too_many_operations: (limit) =>
    `as regras passam do máximo de ${number(limit)} operações, contando cada uso de um valor calculado. Simplifique as regras ou use menos esses valores.`,
}
