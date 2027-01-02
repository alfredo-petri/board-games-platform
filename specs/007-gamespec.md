# ESP-007 — GameSpec: formato 1 e validação

**Estado:** parte 1, para #9. Formato 1 **em elaboração**: só congela na #40. Até lá, nenhuma partida o usa.

## Exceção técnica à F2

**Aceita em 2027-01-02** por delegação do proprietário. Só para a #9, permitir o contrato e os validadores em Rust e TypeScript, com exemplos sintéticos, antes do aceite da [ESP-001](001-piloto.md). Não aceita a ESP-001, não concede permissão do piloto e não altera P01 a P15.

## Objetivo

Descrever um jogo como dados e dizer a quem cria **qual campo** impede a validação. Rust e TypeScript aceitam, recusam e leem igual. Cobre [C03 e C08](001-cenarios-criar.md).

| Documento | O que define |
| --- | --- |
| Esta spec | Formato, validação, limites, versões e divisão das partes |
| [Cenários](007-cenarios-gamespec.md) | GS01 a GS20 e conferência |
| [Schema](../contracts/game-spec/v1.schema.json) | Campos, tipos e listas fechadas |
| [Exemplo de dados](../contracts/game-spec/dice.json) e sua [leitura canônica](../contracts/game-spec/dice.canonical.json) | Jogo completo de referência |
| [Casos comuns](../contracts/game-spec/cases.json) | Documento, erros esperados e leitura, usados pelas duas linguagens |

**Fora:** executar partida (#10), editor (#17), SDK (#13), rota HTTP, gravação em banco e permissão de jogar. Validar não libera jogo.

## Partes

| Parte | Entrega |
| --- | --- |
| 1, #9 | Base, dados, erros, limites, ciclos e versões |
| 2, #40 | Zonas, cartas, segredo, escolha simultânea, acampamento e término antecipado. Congela o formato 1 e libera a #10 |
| 3, #41 | Alegação e contestação. Depende de P08 |

## Formato

Objeto JSON. Todo campo é obrigatório, mesmo vazio, exceto `when`, cuja ausência significa “sempre”. Nomes de itens seguem `[a-z][a-zA-Z0-9]{0,39}`. Números são inteiros entre −1.000.000 e 1.000.000, salvo limite menor.

| Campo | Conteúdo |
| --- | --- |
| `formatVersion` | 1 |
| `name` | Título: 1 a 80 pontos de código Unicode, sem caractere de controle (U+0000–001F, U+007F–009F) nem espaço (U+0020) nas pontas |
| `seats` | `min` e `max`, de 2 a 6 |
| `parameters` | Valor, faixa e `variable`, que só registra a indicação do autor. Não libera variação (P01) |
| `components` | Dado: `sides` de 2 a 100, `count` e `resource` |
| `counters` | Número por assento, com valor inicial. Nesta parte, sempre público |
| `computed` | Valor com nome, recalculado a cada uso |
| `actions` | Condição e efeitos, em ordem |
| `phases`, `firstPhase` | Fases e a primeira delas |
| `end` | Classificação e destaques |

### Significado

- **Fase `turns`:** cada assento, em ordem, faz uma ação permitida da fase. Sem nenhuma permitida, passa. Cada efeito vê o resultado do anterior.
- **Fase `automatic`:** um efeito por vez. Cada um é calculado para todos os assentos com o mesmo estado e gravado junto; só então vem o seguinte.
- **`next`:** outra fase, `null` para encerrar ou uma repetição. A repetição volta a `repeat` no máximo `max` − 1 vezes **na partida inteira** e depois segue `then`. `max: 3` dá três rodadas.
- **`end`:** o contador ordena os assentos, e o empate é compartilhado. Cada destaque é avaliado por assento, no fim.

### Operações

Regras são árvores de objetos com `op`. A lista é fechada.

| Onde | Operações |
| --- | --- |
| Valor | Número literal; `parameter`, `counter`, `computed`; `played`, vezes que a fase citada já começou na partida, zero se nenhuma; `highest`, maior contador entre `all` ou `others`; `add` (2 a 8), `subtract`, `multiply` |
| Condição | `equal`, `less`; `all`, `any` (2 a 8); `not` |
| Efeito | `roll`, que rola todas as peças do componente e grava a soma em `into`; `increase`; `set`. Todos aceitam `when` |
| Reservada | `verdict`: recusada como indisponível até P08 |

`counter` é o do assento avaliado. Efeito muda só o próprio assento.

**Código e recursos.** Texto no lugar de regra é erro, e título é sempre texto, nunca interpretado. `resource` só aceita o catálogo do formato, hoje `die-plain`; endereço, arquivo ou conteúdo embutido são recusados sem ser abertos.

## Validação

Entrada: o texto. Saída: a descrição com sua leitura canônica, ou de 1 a 50 erros.

| Etapa | Confere |
| --- | --- |
| 1. Documento | Tamanho, profundidade e JSON válido, nesta ordem; para no primeiro erro. A profundidade é medida no texto, fora das aspas; fechamento sem abertura não desconta |
| 2. Versão | Raiz é objeto e `formatVersion` é 1. Em outra versão, nada mais é julgado |
| 3. Forma | Campos, tipos, listas fechadas, nomes, faixas e quantidade de argumentos |
| 4. Referências | Todo nome citado existe na seção certa |
| 5. Ciclos e limites | Repetição de fases, calculados e totais |
| 6. Visibilidade | Parte 2 |

Uma etapa com erro impede as seguintes. Dentro dela, os erros são reunidos, ordenados por `path` e depois `code`, por ponto de código Unicode, e cortados em 50. Posições de lista também são ordenadas como texto.

**Erro:** `path` em JSON Pointer (RFC 6901), vazio para o documento; `code` da lista em `cases.json`; `limit` só nos códigos abaixo. O texto em português fica no cliente. O erro não traz o valor recusado nem diagnóstico interno.

| `limit` | Códigos |
| --- | --- |
| Limite violado | `below_minimum`, `above_maximum`, `too_few_items`, `too_many_items`, `too_many_pieces`, `too_many_repeats`, `too_many_operations`, `document_too_large`, `document_too_deep` |
| Formato aceito, não um máximo | `unsupported_version` |

- Campo ausente e campo desconhecido apontam para o próprio campo. Nome de item fora do padrão aponta para o item, e seu conteúdo também é conferido.
- `mode`, `kind` ou `op` ausente ou inválido é o único erro daquele objeto.
- Valor que não é texto em campo de nome ou de opção: `expected_text`.
- Lista de tamanho errado também tem os itens conferidos. Ação repetida na fase: `duplicate_item` em cada repetição, só para nome válido.
- `seats.max` menor que `min`: erro em `max`, com `limit` igual a `min`. Em parâmetro, o mesmo; se a faixa for válida, confere-se `value`. Só quando os números envolvidos são válidos.
- Operação existente no lugar errado: `misplaced_operation`.

### Ciclos

- **Fases:** sem contar o retorno da repetição, o caminho por `next` e `then` não pode voltar à mesma fase, nem em fase nunca alcançada. O erro fica em cada `next` ou `then` do ciclo. Como cada retorno tem máximo na partida inteira, o número de fases é finito.
- **Calculados:** nenhum pode depender de si mesmo. O erro fica em cada um que participa do ciclo, não em quem só o usa.

### Limites iniciais

Podem mudar até a #40.

| Limite | Valor | Erro em |
| --- | --- | --- |
| Texto em UTF-8 | 65.536 bytes | Documento |
| Objetos e listas aninhados, contando a raiz | 16 | Documento |
| Fases | 32 | `/phases` |
| Ações | 64 | `/actions` |
| Efeitos por ação ou fase | 32 | A lista |
| Soma de `count` | 300 | `/components` |
| Soma de `max` das repetições | 100 | `/phases` |
| Operações | 2.000 | Documento |
| Zonas | 32 | Parte 2 |

**Operações:** cada objeto com `op` em ações, fases e destaques vale 1. `computed` vale 1 mais o custo do que calcula, **a cada uso**: sem isso, poucas linhas virariam bilhões de contas. O custo de cada calculado é obtido uma só vez e para de crescer ao passar do limite. Calculado sem uso não conta. Com ciclo entre calculados, a soma não é feita.

## Leitura igual nas duas linguagens

**Leitura canônica:** o mesmo documento em JSON sem espaços, campos em ordem alfabética, listas na ordem original, inteiros em decimal. No texto, só `"` e `\` levam escape; o resto, inclusive U+2028, fica como é. Compara-se byte a byte.

| Diferença conhecida | Regra comum |
| --- | --- |
| `6.0`, `0.6e1` | Inteiros, se o valor for inteiro depois do arredondamento para precisão dupla (IEEE 754). Em Rust exige `float_roundtrip`, do `serde_json` |
| `-0` | Zero |
| `1e400` | JSON inválido, mesmo em campo repetido |
| Metade de par Unicode (`\ud83c`) | JSON inválido, mesmo em nome de campo ou campo repetido. Como no caso anterior, o `JSON.parse` aceita: o texto é conferido à parte |
| Inteiro acima de 2^53 | Fora da faixa |
| Campo repetido | Vale o último. O navegador não informa a repetição |
| Campo `$serde_json::private::RawValue` | Campo comum. Em Rust exige leitor próprio: com `raw_value`, ligado pelo SQLx, o `serde_json` leria o conteúdo como outro documento |

## Versões

- **Formato não é revisão.** `formatVersion` diz como ler. A revisão numera as versões validadas de um jogo, a partir de 1, e fica fora do documento.
- **Histórico:** sequência imutável de revisões, em memória. Cada uma guarda o texto recebido, sem alteração, e a leitura canônica. Candidata válida gera **outro** histórico, com a revisão seguinte; inválida só devolve os erros.
- **Partida** fixa o número da revisão. As posteriores não mudam as anteriores.
- **Depois do congelamento:** documento aceito continua aceito, com a mesma leitura. O formato 1 pode aceitar mais; mudar o sentido ou recusar o que era aceito exige outro número, e o leitor do 1 permanece.

## Dois validadores

Um em `crates/game-spec`, com `serde` e `serde_json`; outro em `apps/web/src/game-spec`, sem dependência. O `ajv`, só em testes, confere o schema. Divergência encontrada vira caso comum. Alternativas em [decisões](../aicontext/decisoes.md).

## Capacidades da expedição

Mapa da [passagem](../aicontext/modulos/expedicao.md#passagem-para-o-gamespec). As regras da [ESP-004](004-expedicao.md) continuam propostas; isto não as aceita.

| Capacidade | Nesta parte | Falta |
| --- | --- | --- |
| Componentes | `components` e `counters` por assento | 2: cartas e contador da mesa |
| Quantidade variável | Expressões e `seats` | 2: número de assentos como valor |
| Zonas | — | 2: dono, quem vê conteúdo e quem vê quantidade, em separado |
| Fases | `turns`, `automatic` e repetição limitada | 2: escolha simultânea e revelação. 3: resposta |
| Ações | `when` por assento | 2: situação do assento, com contador ou zona |
| Condições | `start`, no exemplo, guarda um valor do início da rodada | 2: posse. 3: posse no momento fixado |
| Efeitos | Soma e gravação simultâneas em `automatic` | 2: compra em ordem definida. 3: gasto secreto |
| Visibilidade | `visibility` explícita e restrita a `public` | 2: segredo não alcança saída pública, nem por condição. 3: `verdict` |
| Término | Fim por `null`, classificação e empate compartilhado | 2: precedência, derrota coletiva, alcance, maré e desempate |
| Limites | `max` das repetições; uma ação por assento na fase | 3: uma resposta e uma contestação válida |

## Critérios de aceite

1. Os casos de `cases.json` dão o mesmo resultado em Rust e TypeScript, e cada código tem ao menos um caso.
2. A mensagem diz o campo e o que corrigir, sem código interno.
3. Nada incompatível é aceito (GS03 a GS07) e o histórico não muda (GS17, GS18).
4. Retirar a checagem de ciclo, de referência ou de versão reprova ao menos um teste em cada linguagem.

## Lacunas

| ID | O que falta | Até decidir | Entrega |
| --- | --- | --- | --- |
| G01 | Conta que passa de 64 bits durante a partida | O validador não promete que não ocorre | #10 |
| G02 | Fase, ação ou calculado sem uso | Aceito, sem aviso | #17 |
| G03 | Caractere que inverte ou oculta texto no título | Aceito; quem exibe isola o texto | #17 |
| G04 | Clareza dos erros para iniciantes | Não medida | #17 |

## Reversão

Antes do merge, fechar o PR. Depois, reverter o merge por PR. Não há banco nem dado a desfazer.
