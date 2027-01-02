# ESP-007 — Cenários do GameSpec

Consulte ao testar a validação. Faz parte da [ESP-007](007-gamespec.md), que define as regras. Tudo é sintético.

Os documentos e erros exatos estão em [`cases.json`](../contracts/game-spec/cases.json); aqui fica a intenção. **Rust** e **TS** indicam onde o cenário é testado.

## Casos comuns

| ID | Cenário | Resultado | Onde |
| --- | --- | --- | --- |
| GS01 | Exemplo de dados, menor jogo possível e documento com todas as operações | Válidos; leitura canônica idêntica byte a byte | Rust, TS |
| GS03 | Nome inexistente em cada tipo de campo, nome de outra seção e nome que todo objeto JavaScript possui (`constructor`) | `unknown_reference` no campo que cita | Rust, TS |
| GS04 | Fases ou calculados que voltam ao começo; repetição sem máximo ou com máximo vindo de parâmetro | Recusados no ponto do ciclo. Repetição dentro de repetição é aceita | Rust, TS |
| GS05 | Formato 2, 0, em texto ou ausente | Recusado; nada mais é julgado | Rust, TS |
| GS06 | Código no lugar de regra, operação fora da lista, campo `script`, operação no lugar errado, `verdict` | Recusados. Título com aparência de código é só texto | Rust, TS |
| GS07 | Endereço, arquivo local, conteúdo embutido, recurso ou campo desconhecido | Recusados | Rust, TS |
| GS08 | Tipo errado, campo ausente ou a mais, opção, nome, título e tamanho de lista inválidos | Um erro por problema, no campo | Rust, TS |
| GS09 | Números no limite e um além; faixa invertida | No limite, válido; além, erro com o limite | Rust, TS |
| GS10 | 65.536 e 65.537 bytes; 16 e 17 níveis; 20 mil listas abertas; colchetes dentro de texto | No limite, válido; além, um só erro, sem interromper o processo | Rust, TS |
| GS11 | 32 e 33 fases; 64 e 65 ações; 32 e 33 efeitos; 300 e 301 peças; 100 e 101 repetições | No limite, válido; um a mais, erro com o limite | Rust, TS |
| GS12 | 2.000 e 2.001 operações; calculados que se multiplicam além de qualquer inteiro; os mesmos sem uso; 900 calculados encadeados | O custo é somado a cada uso e para ao passar do limite | Rust, TS |
| GS13 | 51 erros; posições 2 e 10 de uma lista | Saem os 50 primeiros, na ordem de texto | Rust, TS |
| GS14 | `6.0`, `600E-2`, `-0`, `6.000000000000001`, `1e400`, inteiros acima de 2^53 e de 64 bits | A mesma leitura ou o mesmo erro | Rust, TS |
| GS15 | Par Unicode pela metade, campo repetido, marca de ordem de bytes, vírgula a mais, comentário, texto vazio, campo reservado pela biblioteca de Rust | A mesma leitura ou o mesmo erro | Rust, TS |
| GS16 | Problemas de etapas diferentes no mesmo documento | Só os da primeira etapa com erro | Rust, TS |

## Versões e mensagens

### GS02 — Corrigir e obter a versão seguinte

- **Dado** o exemplo validado como revisão 1, **quando** Lia envia outra regra com um contador inexistente, **então** recebe o campo exato. Corrigido só esse campo, surge a revisão 2.
- **Onde:** Rust e TS.

### GS17 — Candidata inválida não substitui

- **Dado** um histórico com a revisão 1, **quando** chega candidata com referência inválida, ciclo sem limite, formato 2 ou texto que não é JSON, **então** saem os erros, e a última continua sendo a 1.
- **Borda:** em histórico vazio, a candidata inválida não cria revisão.
- **Onde:** Rust e TS.

### GS18 — Revisão antiga não muda

- **Dado** uma partida que fixou a revisão 1, **quando** a 2 é aceita, **então** a 1 mantém os mesmos bytes, inclusive espaços, e a mesma leitura. Validar de novo o texto guardado dá resultado idêntico. O histórico anterior continua só com a 1.
- **Borda:** revisão 0 ou ainda inexistente não é encontrada.
- **Onde:** Rust e TS.

### GS19 — Mensagem que aponta e orienta

- **Dado** cada erro dos casos comuns, **quando** vira mensagem, **então** traz o caminho do campo em linguagem comum e o que corrigir, com o limite quando houver. Não mostra código, chave de texto nem lacuna por preencher. Formato incompatível diz qual é aceito, não um máximo.
- **Exemplo:** “Ações › rollDie › efeito 2 › contador: este nome não existe. Escolha um item já criado ou crie-o antes.”
- **Borda:** campo desconhecido aparece com o nome escrito pela pessoa, como texto.
- **Onde:** TS.

### GS20 — Contrato coerente

- **Dado** o schema e os casos comuns, **então** o schema aceita ou recusa cada documento como `schema` indica; `null` marca texto que não chega a ser lido como JSON. A lista de códigos é igual nas duas linguagens, e cada código aparece em ao menos um caso.
- **Onde:** schema em TS; lista de códigos em Rust e TS.

## Como ler um caso

O documento sai do exemplo de dados ou de um texto próprio.

| Campo | Significado |
| --- | --- |
| `changes` | Mudanças no exemplo, em ordem: `set` cria ou troca; `remove` retira; `fill` completa um objeto (`extra1`, `extra2`…) ou uma lista até `upTo` itens iguais a `value`; `chain` cria de `link1` a `link<upTo>`, cada calculado apontando para o seguinte, e o último vale 1 |
| `replace` | Troca um trecho, que aparece uma só vez, no **texto** do exemplo |
| `text` | Texto completo |
| `padTo` | Exemplo seguido de espaços até esse número de bytes |
| `nest` | Essa quantidade de listas, uma dentro da outra |
| `reading` | Leitura canônica esperada; `dice` é a do exemplo |
| `errors` | Lista completa e na ordem. Vazia, o documento é válido |

## Conferência

Fixe o SHA e use a CI dele. Registre no PR:

| Indicador | Forma | Esperado |
| --- | --- | --- |
| Validados após correção | validados / corrigidos | 1 / 1 em cada linguagem |
| Incompatíveis aceitos | quantidade | 0 |
| Casos iguais nas duas linguagens | iguais / 126 | 126 / 126 |
| Observações com pessoas | contadas à parte | 0 nesta entrega |

É ensaio sintético: mostra que a regra é a mesma nos casos listados, não que uma pessoa entende a mensagem nem que não exista divergência fora deles.
