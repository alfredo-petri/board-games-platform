# GameSpec

Consulte ao mudar o formato, a validação ou as mensagens da descrição de um jogo. **Situação:** parte 1 implementada em Rust e TypeScript, sem uso no produto. O formato 1 está em elaboração e só congela na #40; até lá, nenhuma partida o usa. Regras, limites e lacunas: [ESP-007](../../specs/007-gamespec.md).

## Orientação

| Onde | O que contém |
| --- | --- |
| `contracts/game-spec/` | Schema, exemplo de dados, leitura canônica e casos comuns |
| `crates/game-spec/src` | `document.rs` (texto e JSON), `shape.rs` (forma), `references.rs`, `cycles.rs`, `totals.rs`, `canonical.rs`, `history.rs` |
| `apps/web/src/game-spec` | Os mesmos módulos em TypeScript, mais `spec.ts` (tipos) e `messages.ts` (textos em português) |

As duas entradas são `GameSpec::read` e `readGameSpec`. Validar não concede permissão de jogar: isso continua em [permissões](permissoes.md) e [criação](criacao.md).

### Ao alterar

1. Mude a spec e, se a forma mudar, o schema.
2. Acrescente o caso em `cases.json`, com o erro escrito à mão a partir da regra, nunca copiado da saída de um validador.
3. Veja o caso falhar nas **duas** linguagens e só então implemente nas duas.
4. Código de erro novo entra na lista de `cases.json`, nos dois validadores e em `messages.ts`.
5. Divergência entre as linguagens é defeito: vira caso antes da correção.

### Cuidados

- **Nome escrito pela pessoa** pode ser `constructor` ou `__proto__`. Em TypeScript, use `Object.hasOwn` ou `Map`, nunca acesso direto.
- **`JSON.parse`** aceita metade de par Unicode e transforma número enorme em infinito. `document.ts` confere o texto à parte.
- **`serde_json::Value`** não lê a entrada diretamente: o SQLx liga `raw_value` no workspace inteiro, e uma chave reservada viraria outro documento. Use `document.rs`.
- **`float_roundtrip`** precisa continuar ligado; `arbitrary_precision`, desligado.
- **Calculados** podem formar cadeias longas. Percorra com pilha própria, não com recursão, e pare a soma ao passar do limite.
- **Mensagem** usa só `path`, `code` e `limit`. Quem a exibir trata o nome como texto e o isola, porque pode conter caractere que inverte a leitura (G03).

## Limites

- Igualdade provada nos casos comuns, não para todo documento possível.
- Clareza das mensagens sem observação com pessoas. Opção ou operação inválida ainda não lista as válidas.
- O histórico vive em memória; gravar cabe a #10 e #11.
- O campo `then` da repetição faz o Biome alertar sobre objeto parecido com promessa. Aqui é sempre texto ou nulo; rever o nome na #40, antes de congelar.

## Como verificar

Siga os [cenários GS01 a GS20](../../specs/007-cenarios-gamespec.md). Confirme com mutações: retirar a checagem de ciclo, de referência ou de versão precisa reprovar nas duas linguagens.
