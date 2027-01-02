const TEXTS = {
  "example.title": "Sessão de exemplo",
  "example.create": "Criar sessão de exemplo",
  "example.retry": "Tentar novamente",
  "example.check": "Conferir de novo",
  "example.continue": "Continuar",
  "example.reload": "Reabrir página",
  "example.opening": "Abrindo a sessão de exemplo…",
  "example.loading": "Buscando a sessão de exemplo…",
  "example.creating": "Criando a sessão…",
  "example.confirmed": "A sessão foi registrada.",
  "example.interrupted": "Não foi possível confirmar a gravação. Vamos conferir.",
  "example.checking": "Conferindo a sessão…",
  "example.missing":
    "Nesta consulta, a sessão ainda não estava registrada. Você pode tentar novamente: o pedido será o mesmo e não criará uma segunda sessão.",
  "example.unknown": "Ainda não foi possível conferir a sessão.",
  "example.unavailable": "Não foi possível consultar a sessão.",
  "example.storage":
    "Não foi possível usar os dados deste navegador. Verifique o armazenamento e reabra a página.",
  "example.refused": "O pedido de criação é inválido. Reabra a página para conferir se há uma sessão.",
  "example.recovered": "Sua sessão foi recuperada.",
  "example.details": "{name}. Peão {color} na casa {square}.",
  "example.color.blue": "azul",
  "example.color.green": "verde",
  "example.color.red": "vermelho",
} as const

export type TextId = keyof typeof TEXTS

export function text(id: TextId, variables: Record<string, string | number> = {}): string {
  return TEXTS[id].replace(/\{(\w+)\}/g, (_, name: string) => String(variables[name]))
}
