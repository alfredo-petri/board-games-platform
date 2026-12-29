# ESP-004 — Cenários da expedição

Consulte ao especificar ou testar a expedição. Faz parte da [ESP-004](004-expedicao.md), que define as regras. **N3** é a [partida de três assentos](004-partida-narrada.md#partida-de-três-assentos), **N6** é a [de seis](004-partida-narrada.md#partida-de-seis-assentos) e **R** é a rodada. Tudo é fictício e proposto, sem efeito até o aceite.

Onde o cenário não diz outra coisa, valem mãos, ações e achados da partida citada. Cenários com contestação dependem de P08 para serem implementados.

## Preparação e escolha

| ID | Dado e quando | Então | Relação |
| --- | --- | --- | --- |
| EX01 | Três assentos ocupados; o anfitrião inicia | Faróis exigem 6; cada um tem 2 equipamentos secretos, 3 de prestígio e nenhum tesouro; restam 18 no baralho | M05, M08 |
| EX02 | Seis assentos ocupados; o anfitrião inicia | Faróis exigem 12; restam 12 no baralho; o resto é igual | M05, M08 |
| EX03 | Dois ou sete assentos; o anfitrião tenta iniciar | A partida não inicia, nada é distribuído e a sala continua. A recusa informa o limite de 3 a 6 | M05 |
| EX04 | N3 R1, com envio na ordem Ana, Bia, Caio e depois na inversa | Mesmo resultado: 5 de 6 e prestígio 3, 5, 4. Até a última confirmação, os outros só veem “escolha feita” | J04, M07 |

## Blefe e contestação

| ID | Dado e quando | Então | Relação |
| --- | --- | --- | --- |
| EX05 | N3 R3: Bia tem L, L, alega Lanterna e todos aceitam | +3 e +2; fica com uma L. Os outros leem só “alegação aceita” | J06 |
| EX06 | N3 R1: Bia não tem Corda, alega Corda e todos aceitam | +3 e +2; a mão não muda. Os outros leem o mesmo texto de EX05, com Corda | J06 |
| EX07 | N3 R3: Caio não tem Lanterna; Ana contesta | Refutada: sem progresso, Caio −2, Ana +1 | J06 |
| EX08 | N3 R2: Ana tem Corda; Bia contesta | Confirmada: +3 e +2 para Ana, Bia −1 | J06 |
| EX09 | N3 R3, mas Ana e Bia contestam Caio | Vale a de Ana, primeiro assento depois do 3. Caio perde 2 uma vez; Bia não ganha nem perde. N6 R5 mostra o mesmo com alegação verdadeira | J06 |
| EX10 | N3 R2 e R3; comparar as visões antes e depois do veredito | Acrescentam-se só quem contestou, o veredito, o progresso e o prestígio | J06, M08 |
| EX11 | Trocar um segredo que não decide a verificação ([contraprovas](#contraprovas)) | Textos, eventos e valores públicos idênticos | J07, M08 |

## Acampamento

| ID | Dado e quando | Então | Relação |
| --- | --- | --- | --- |
| EX12 | N3 R4: Ana está no acampamento | Pode Apoiar ou Registrar. Em R5, também pode contestar Caio. Buscar, Contribuir, Atalho e Retornar são recusados | J06 |
| EX13 | N3 R4: Ana escolhe Apoiar; na bifurcação, Registrar | Apoiar: 6 de 6, a partida segue. Registrar: 5 de 6, impasse e derrota | J06 |
| EX14 | Todos no acampamento, nos dois casos [abaixo](#todos-no-acampamento) | A partida segue enquanto for alcançável e encerra quando deixa de ser | J06 |

### Todos no acampamento

Três assentos, faróis na ordem Corda, Lanterna, Bússola. Cada um tem C e L. Ninguém contesta.

| Rodada | Ana | Bia | Caio | Fim |
| --- | --- | --- | --- | --- |
| 1 | Contribuir | Contribuir | Contribuir | 6 de 6: farol 1 aceso |
| 2 | Retornar | Contribuir | Atalho: Lanterna | 5 de 6 |
| 3 | Apoiar | Retornar | Retornar | 6 de 6: farol 2 aceso; todos no acampamento |

Faltam 6 e restam 2 rodadas, com até 3 por rodada: **alcançável**.

- **Caso a.** Todos apoiam nas rodadas 4 e 5: 3 de 6, depois 6 de 6. Missão cumprida na quinta rodada. Totais 4, 5 e 6: Caio vence.
- **Caso b.** Na rodada 4, Caio escolhe Registrar: 2 de 6. Na quinta, o máximo seria 5. **Inalcançável:** todos perdem no fim da rodada 4.
- **Caso c.** Se todos retornam na rodada 1, faltam 6 e a rodada 2 daria no máximo 3, o que já seria impasse. Todos perdem no fim da rodada 1.

## Encerramento e pontuação

| ID | Dado e quando | Então | Relação |
| --- | --- | --- | --- |
| EX15 | N3 cumpre a missão | Ana 9, Bia 8, Caio 5. Ana vence | J06 |
| EX16 | Bifurcação de N3: Ana tem 7 de prestígio e tesouro 3 | Todos perdem; nenhum total individual é calculado | J06 |
| EX17 | N6: Ana, Bia e Fábio têm 9 | Prestígio 7, 7 e 5: Fábio fica atrás | J06 |
| EX18 | N6: Ana e Bia têm 9 e prestígio 7 | Vitória compartilhada das duas | J06 |
| EX19 | Bifurcação de N3: rodadas 3 e 4 sem acender | Impasse no fim da rodada 4; não há quinta rodada | J06 |
| EX20 | N3 R5 chega a 6 de 6. Variação: Ana escolhe Registrar e fica em 5 de 6 | Com 6, sucesso antes do limite. Com 5, todos perdem por limite | J06 |

## Recuperação e acesso

| ID | Dado e quando | Então | Relação |
| --- | --- | --- | --- |
| EX21 | N3 R3: Caio confirma Atalho e cai antes da revelação | Se o servidor registrou, ele volta e vê a própria escolha confirmada. Se não registrou, escolhe de novo, uma vez. Enquanto não houver resposta, nada é repetido. Os outros veem só a situação da conexão e se a escolha foi feita | J03, M06 |
| EX22 | Segundo envio da mesma escolha; escolha depois da revelação; resposta em R4, sem alegação; contestar a si mesmo; ação após o encerramento | Tudo é recusado, sem mudar estado, custo ou visão alheia. A recusa fala só da própria ação | J04, M07 |
| EX23 | Partida encerrada: Bia revê N3 R1 e R3 | Vê a própria mão, o próprio blefe e o mesmo veredito sobre Caio, sem as cartas dele. No replay de Ana, a alegação de Bia em R1 continua só aceita | J08, M11 |
| EX24 | Anfitriã Ana ou um bot no assento 3 pede a mão de Bia, uma escolha não revelada ou o próximo achado | Negado; o dado não consta da resposta. Com a mesma visão e o mesmo sorteio, o bot decide igual quando só a mão de Bia muda | J07, M08 |

A apresentação 2D e a 3D mostram o mesmo resultado em todos os casos (J11). Corrigir um erro segue J09: o veredito já publicado continua conhecido.

## Contraprovas

Troque só o que está indicado, com as mesmas escolhas e respostas. A igualdade vale na rodada comparada; rodadas seguintes podem permitir [deduções](#deduções-acumuladas). Se algo público mudar, a regra falhou.

| ID | Situação | Mãos alternativas | Público, igual em todas |
| --- | --- | --- | --- |
| CP1 | R1: Bia alega Corda, aceita | L, L; C, L; C, C | “Alegação aceita”; +3 e +2 |
| CP2 | R2: Ana alega Corda, contestada | C, B, L; C, C, L; C, L, L | “Confirmada”; Ana +2, Bia −1 |
| CP3 | R3: Caio alega Lanterna, contestada | C, C, B; C, B, B; B, B, B | “Refutada”; Caio −2, Ana +1 |
| CP4 | R3: Bia alega Lanterna, aceita | L, L; L, B; B, B; só C | “Alegação aceita”; +3 e +2 |

São mãos no início da rodada, todas possíveis com o histórico público até ali. “Só C” é quem começou com C, C e gastou uma em R1. Em CP1 e CP4, o próprio assento percebe se gastou uma carta; os outros, não. **Falha se** aparecer para eles “equipamento gasto”, tamanho da mão, identificador de carta, aviso diferente ou evento a mais. CP2 e CP3 não comparam verdadeira com refutada: essa diferença é a própria prova.

## Deduções acumuladas

Limite conhecido da prova, levado à decisão sobre P08. Três assentos, faróis na ordem Corda, Lanterna, Bússola. O assento 1 nunca buscou.

| ID | Histórico público | O que todos deduzem |
| --- | --- | --- |
| DA1 | R1: alega Corda, confirmada; os outros buscam (3 de 6). R2: alega Corda, confirmada | Começou com C, C e está sem equipamentos |
| DA2 | R1: alega Corda, refutada; os outros fazem atalhos aceitos (6 de 6). R2: alega Lanterna, refutada | Tem B, B |
| DA3 | Só a R1 de DA1 | Começou com C e outra carta desconhecida: C, L ou B |
| DA4 | R1: alega Corda, **aceita**; os outros buscam (3 de 6). R2: alega Corda, confirmada | A alegação da R1 era verdadeira; começou com C, C e está sem equipamentos |
| DA5 | R1: alega Corda, **aceita**. R2: alega Lanterna, confirmada. R3: alega Bússola, confirmada. Os outros contribuem e cada rodada chega a 7 de 6 | Começou com L, B; a alegação da R1 era **blefe** |

O sigilo de uma alegação aceita vale para o que a mesa publica, não para o que um veredito posterior permite concluir. DA1, DA2, DA4 e DA5 decorrem dos vereditos e não são falha. **Falha se** a mesa entregar a dedução pronta ou publicar dado que a permita antes, como em DA3. Uma busca no meio devolve a dúvida, porque o tipo achado é secreto.

## Ordem dos achados

| ID | Situação | Ordem | Resultado |
| --- | --- | --- | --- |
| OA1 | Três assentos, R4; Ana e Bia buscam | 1, 2, 3 | Ana recebe primeiro; depois, Bia |
| OA2 | Seis assentos, R5; resta 1 equipamento; Bia e Fábio buscam | 5, 6, 1, 2, 3, 4 | Fábio recebe tesouro e equipamento; Bia, só tesouro |

## Conferência

1. Fixe o SHA e use só os documentos dele.
2. Refaça N3, a bifurcação e N6 a partir de mãos, escolhas, respostas e achados. Compare progresso, prestígio, tesouros e fim de cada rodada.
3. Percorra EX01 a EX24, CP1 a CP4, DA1 a DA5, OA1 e OA2. Compare cada visão com a [matriz](../aicontext/modulos/expedicao.md#quem-vê-o-quê).
4. Registre no PR, sem dado pessoal ou privado:

| Indicador | Forma | Esperado |
| --- | --- | --- |
| Desfechos reproduzidos | reproduzidos / 24 | 24 / 24 |
| Contraprovas | sem diferença pública / 4 | 4 / 4 |
| Deduções acumuladas e ordem | conferidas / 7 | 7 / 7 |
| Revelações indevidas | quantidade, caso e visão, sem contar DA1, DA2, DA4 e DA5 | 0 |
| Turnos sem participação | quantidade / 48 | 0 / 48 |
| Divergências de conta | quantidade e rodada | 0 |
| Ambiguidades bloqueantes | quantidade e cenário | 0 |
| Lacunas | caso e motivo | Listadas |
| Observações com pessoas | contadas à parte | 0 nesta entrega |

EX21 a EX24 descrevem comportamento de servidor, ainda inexistente. No papel, confere-se só se a regra dá uma resposta única; a verificação funcional cabe a #10, #19, #24 e #25. Pela [ESP-002](002-protocolo-avaliacao.md), isto é ensaio sintético e não se soma a observação real.
