# ESP-002 — Protocolo de avaliação e registro de decisões

**Estado:** proposta v1 para #4. Depende da [ESP-001](001-piloto.md). Apenas ensaio sintético. P09 impede coleta real.

## Objetivo e hipóteses

Comparar maneiras de desenvolver o produto, observar se iniciantes conseguem mudar uma regra e saber se os amigos voltam por vontade própria. Cada pergunta tem sua própria unidade no [guia de avaliação](../aicontext/modulos/avaliacao.md).

| Dimensão | Hipótese exploratória | Comparação |
| --- | --- | --- |
| Engenharia | Assistência reduz tempo humano e custo por tarefa aceita sem aumentar erros | E0 a E3, por série equivalente |
| Usabilidade | 4 de 5 iniciantes criam e alteram sem ajuda humana | Por condição atribuída; comparar também os pares da mesma pessoa |
| Retorno | 2 de 3 grupos independentes voltam espontaneamente em 14 dias | Primeiro retorno por grupo |

São metas para aprender, nunca critérios de merge. Aceite técnico não prova usabilidade. Retorno não compensa falha de segurança ou privacidade.

**Fora da entrega:** recrutamento, observação real, implementação de instrumentos, contratação de serviços, publicação de evidências e mudança das regras do piloto.

## Método

Antes da série, congele o protocolo, a classificação e as fichas de planejamento. Registre versões, hipóteses, unidades previstas, ordem, repetições, distribuição, critérios e limites. Separe quem executa de quem confere. Use o [modelo de ficha](../aicontext/modulos/avaliacao.md#modelo-de-ficha) para cada unidade autorizada, inclusive tarefas que não começaram. Compare resultados só dentro da mesma origem e série.

### Engenharia

Prepare tarefas de desenvolvimento diferentes, mas de complexidade comparável. Registre a justificativa: mesmo tipo de mudança, quantidade de regras, fronteiras, casos de erro e exigências de privacidade. Fixe versões da spec, código inicial, motor, ambiente e ferramentas. Liste cenários conhecidos e reserve outros de dificuldade equivalente para a conferência final, sem mostrá-los a quem executa.

| Condição | Recursos |
| --- | --- |
| E0 | Pessoa sem IA, com documentação básica |
| E1 | Agente com a mesma documentação |
| E2 | E1 com skills |
| E3 | E2 com ferramentas de domínio via MCP |

Distribua as variantes antes de começar. Proposta: primeira rodada E0, E1, E2, E3; a cada repetição passe a primeira condição para o fim. Registre quantas rodadas cabem e quem recebe cada variante. Parta de cópias limpas, sem compartilhar soluções. Mantenha dificuldade, motor, orçamento e aceite. Nas assistidas, fixe também modelo e configuração. Identifique orientação, edição e revisão humanas em cada tentativa.

Fixe tetos de minutos, tentativas, franquia e custo por tarefa. Orçamento adicional zero. Sem recurso para começar, marque **não executada** e explique. Cronometre da entrega das instruções até a entrega da solução ou parada. Separe trabalho humano, execução do agente, espera e revisão. Conte tentativas, correções, tempo de retrabalho, erros de domínio, regressões, divergências de replay, falhas de privacidade e isolamento. Registre consumo de franquia, preço conhecido e estimativas com suas premissas.

Aceite exige cumprir a spec e os cenários conhecidos e reservados, dentro dos limites, sem regressão, divergência de replay, quebra de isolamento ou exposição indevida. Aplique os mesmos critérios na revisão. Compare aceitas, rejeitadas, impedimentos, tempo e [custo por aceita](../aicontext/modulos/avaliacao.md#indicadores). Para comparar E0 a E3, refaça a conta com os custos e as aceitas de cada condição.

### Usabilidade

Use o mesmo editor, versão e desktop. Em **M**, sem IA. Em **I**, ofereça a assistência opcional do editor, só por iniciativa e confirmação do titular, conforme [criação](../aicontext/modulos/criacao.md#assistência-de-ia). Registre a sequência antes de apresentar a primeira tarefa.

| Sequência | Primeiro | Depois |
| --- | --- | --- |
| S1 | A em M | B em I |
| S2 | B em I | A em M |
| S3 | B em M | A em I |
| S4 | A em I | B em M |

Com cinco pessoas, atribua uma sequência a cada uma das quatro primeiras e fixe antes qual se repete. Proposta: repetir S1. Informe o desequilíbrio: três começam por M e três fazem A em M. Separe resultados por ordem e tarefa.

Leia as mesmas instruções. Dê até **30 min de trabalho por tarefa**, com 5 min de intervalo. Comece após as instruções. Pare na conclusão do roteiro, desistência, interrupção ou limite. Desconte e registre pausas e indisponibilidades. Se o trabalho segue à mão, o relógio continua. Anote o instante em que as duas etapas ficaram corretas.

1. Peça à pessoa que descreva a intenção e preveja um caso comum e um limite.
2. Peça que crie a regra, valide e confira os exemplos quando permitido.
3. Peça que explique o comportamento, altere a regra, valide e confira novamente.
4. Peça que restaure a primeira regra como nova revisão.

Só o autor vê o rascunho. Quem avalia não ganha papel nem acesso. A pessoa demonstra apenas os resultados permitidos. Não induza a escolha de Preview nem o aceite editorial. Só o autor executa cenários em Preview nas condições de M16. Projeto privado não publicado não executa cenários (M17). Validação e imagem estática não demonstram comportamento. A espera por revisão é restrição do fluxo, não erro do editor.

Registre à parte o tempo corrido desde o início da tarefa até terminar a primeira partida correta daquela criação com convidados, inclusive espera. Anote se ocorreu na mesma noite segundo a pessoa. Sem observação, indique o motivo. Esse tempo não entra nos 30 min.

## Tarefas equivalentes

Cada tarefa começa do zero no mesmo exemplo experimental: dois participantes, três rodadas, um dado de seis faces, uma rolagem por participante por rodada, soma simples, **sem bônus inicial**. Maior soma vence e pode haver empate. As variantes não mudam o [exemplo oficial](001-piloto.md#exemplo-de-dados).

- **A — Segunda chance.** Na última rodada, quem começou a rodada estritamente atrás e tira 5 ganha uma única rolagem extra. Some também essa rolagem. Outro 5 não dá nova chance.
- **B — Bônus de recuperação.** Na última rodada, quem começou a rodada estritamente atrás e tira 1 recebe mais 3 pontos, uma única vez. Não há rolagem extra.
- **Alteração de cada tarefa:** exigir que a pessoa tenha começado a última rodada **3 ou mais pontos atrás**. Mantenha as demais condições.

Resultados controlados só em teste. Placar e rolagens na ordem X:Y. Entre parênteses, valor reservado para a extra de X, usado somente se devida. Cada linha começa no início da terceira rodada, salvo A7 e B7. “Antes” é a regra criada; “depois”, a alterada.

| Caso | Placar inicial | Rolagens | Antes | Depois |
| --- | --- | --- | --- | --- |
| A1 | 4:9 | 5(+2):2 | 11:11 | 11:11 |
| A2 | 7:7 | 5(+3):2 | 12:9 | 12:9 |
| A3 | 6:7 | 5(+3):2 | 14:9 | 11:9 |
| A4 | 5:7 | 5(+1):2 | 11:9 | 10:9 |
| A5 | 4:7 | 5(+5):2 | 14:9 | 14:9 |
| A6 | 4:7 | 4:5 | 8:12 | 8:12 |
| A7 | 2:5 | 2ª: 5:2; 3ª: 2:2 | 9:9 | 9:9 |
| B1 | 4:9 | 1:2 | 8:11 | 8:11 |
| B2 | 7:7 | 1:2 | 8:9 | 8:9 |
| B3 | 6:7 | 1:2 | 10:9 | 7:9 |
| B4 | 5:7 | 1:2 | 9:9 | 6:9 |
| B5 | 4:7 | 1:2 | 8:9 | 8:9 |
| B6 | 4:7 | 4:1 | 8:8 | 8:8 |
| B7 | 2:5 | 2ª: 1:2; 3ª: 2:2 | 5:9 | 5:9 |

Em A5, 4 + 5 + 5 = 14, sem terceira rolagem. Em B3, 6 + 1 + 3 = 10 passa a 6 + 1 = 7. Repita cada linha invertendo a ordem de jogo, sem trocar os valores de X e Y. É erro mudar o placar esperado, aplicar ou omitir efeito indevidamente, repetir o efeito ou usar a diferença depois da primeira jogada.

Nas duas tarefas há três condições (rodada, diferença inicial, face), um efeito único, uma soma e a edição de um limite. As sete verificações cobrem caso comum, empate inicial, diferenças de 1, 2 e 3, líder com a face especial e rodada anterior. A pede outra rolagem; B soma uma constante. A dificuldade pode variar e há transferência de aprendizado.

## Retorno e limites

Acompanhe cada grupo pela [regra de retorno](../aicontext/modulos/avaliacao.md#retorno), sem lembretes nem incentivos. Registre cobertura da janela, iniciativa, desistências, perdas e sobreposição com criadores. Amostra pequena, composição variável, ordem, recusa de IA e restrições de acesso limitam a interpretação. Não infira causalidade nem generalize os resultados.

## Interrupção

Pare por pedido da pessoa, retirada de autorização, risco de exposição, esgotamento de limite ou impossibilidade de prosseguir. Registre etapa e motivo conforme a autorização. Mudança de modelo, ambiente ou acesso planejado interrompe a série ou abre outra. Uma indisponibilidade pontual em I admite continuação manual. Nunca substitua a condição depois de ver o resultado.

## Rastreabilidade

| Observar | [Criar](001-cenarios-criar.md) ou [Jogar](001-cenarios-jogar.md) | [Permissões](../aicontext/modulos/permissoes.md) ou referência |
| --- | --- | --- |
| Criar, alterar e restaurar | C02, C03, C08 | M15 |
| Preview e Projeto privado | C04, C05 | M16, M17 |
| Aceites e IA | C09, T02 | M25 para IA |
| Reconexão e biblioteca | J03, J13 | M06, M12 |
| Dados | J05 | E1–E5 da ESP-001 |
| Medição | T05 | P09 |

Sucessoras: #7, #8 (privacidade), #33 (indicadores), #35 e #36.

## Critérios de aceite

1. Outra pessoa classifica as [26 fichas](002-cenarios-avaliacao.md) sem consultar o gabarito. Reproduz rótulos, motivos e totais no mesmo SHA, inclusive as duas partes de cada ficha dupla.
2. Refaz as contas de A e B. Distingue IA de ajuda humana, restrição de erro, reconexão de retorno e ausência de custo conhecido de custo zero.
3. Consegue registrar uma decisão e identificar o que impede coleta real. Divergências ficam registradas para correção e nova conferência.

## Decisões a confirmar

O proprietário ainda precisa aceitar o método, inclusive equivalência, ordem, tempos, critérios, fronteira de sessão sem intervalo mínimo, continuidade da turma com ao menos uma pessoa e a leitura proposta de agendamento e bots em T05, que não vale até o aceite. P09 continua pendente. Ver [decisões](../aicontext/decisoes.md) e [matriz proposta](../aicontext/modulos/avaliacao.md#retenção-e-exclusão).

## Reversão

Antes do merge, fechar o PR. Depois, reverter juntos documentos, índice e lista do pacote por PR. Avisar as entregas sucessoras. Preservar a versão de referência das séries iniciadas conforme a retenção acordada.
