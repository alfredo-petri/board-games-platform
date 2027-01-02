# ESP-004 — Expedição: Faróis da Maré

**Estado:** proposta v1 para #6, **sem efeito até o aceite do proprietário**. Nada implementado. Depende da [ESP-001](001-piloto.md). A contestação continua bloqueada por P08.

## Objetivo

Fechar as regras do jogo de referência, com 3 a 6 participantes, de modo que outra pessoa refaça uma partida no papel, chegue ao mesmo resultado e diga o que cada assento podia ver em cada momento.

| Documento | O que define |
| --- | --- |
| Esta spec | Regras, parâmetros, proposta para P08 e aceite |
| [Partida narrada](004-partida-narrada.md) | Partida de três assentos, bifurcação, visões e partida de seis |
| [Cenários](004-cenarios-expedicao.md) | EX01 a EX24, contraprovas e conferência |
| [Guia da expedição](../aicontext/modulos/expedicao.md) | Invariantes, visibilidade, exceções e passagem para #9 |

**Fora da entrega:** código, schema, API, telas, arte, balanceamento e medição de duração. Os 20 a 45 minutos são hipótese; nada foi cronometrado.

## O jogo

A maré vai cobrir um arquipélago. O grupo precisa acender três faróis, em ordem, para abrir a rota de saída. Cada pessoa pode ajudar, procurar tesouros, tentar um atalho dizendo ter o equipamento certo ou voltar ao acampamento. Se a rota não abrir, todos perdem. Se abrir, vence quem reuniu mais prestígio e tesouros.

| Termo | Significado |
| --- | --- |
| Explorador | Assento que ainda está fora do acampamento |
| Farol atual | O primeiro ainda apagado |
| Progresso | Pontos acumulados no farol atual |
| Equipamento | Carta secreta: Corda, Lanterna ou Bússola |
| Tesouro | Carta pública de valor 1, 2 ou 3 |
| Prestígio | Pontos públicos de reconhecimento; podem ficar negativos |
| Alegação | Dizer “tenho o equipamento deste farol” ao tentar um atalho |
| Blefe | Alegação feita sem ter o equipamento |
| Contestação | Pedir a verificação de uma alegação alheia |
| Veredito | Resposta pública da verificação: confirmada ou refutada |

## Preparação

1. A partida exige de 3 a 6 assentos ocupados. Com outro número, não inicia.
2. Os três faróis são sorteados em ordem. Cada um pede um equipamento diferente. Ordem e equipamentos ficam públicos desde o início.
3. Cada farol exige progresso igual a **2 × número de assentos**: 6, 8, 10 ou 12.
4. O baralho de equipamentos tem 24 cartas, 8 de cada tipo. Cada assento recebe 2, em segredo.
5. O baralho de tesouros tem 30 cartas, 10 de cada valor. Como há no máximo 30 buscas, ele nunca acaba.
6. Todos começam como exploradores, com 3 de prestígio e sem tesouros.

## Rodada

São no máximo **cinco rodadas**. Cada uma segue esta ordem:

1. **Desafio.** Ficam à vista o farol atual, o equipamento pedido e o progresso.
2. **Escolha.** Todos escolhem uma ação em segredo e confirmam. A confirmação é definitiva. Os outros veem só que a escolha foi feita.
3. **Revelação.** Com todas as confirmações, as ações aparecem juntas. Todo atalho traz sua alegação, sem recuo.
4. **Resposta.** Se houver alegação alheia, cada assento decide em segredo: aceitar todas ou contestar **uma**. Com todas as respostas, a mesa publica de uma vez, para cada alegação, só “aceita” ou a contestação válida. Sem alegação alheia, o assento não responde.
5. **Vereditos.** Cada alegação contestada é verificada com a mão que o assento tinha **no início da rodada**.
6. **Efeitos.** Somam-se todos os ganhos e perdas de prestígio e todo o progresso. Depois saem os achados das buscas e, por fim, os retornos se completam.
7. **Farol.** Se o progresso atingiu o exigido, o farol acende. O excedente se perde e o próximo farol começa em zero. Acende no máximo um por rodada.
8. **Encerramento.** Confere-se a [tabela](#encerramento). Se nada encerrar, começa outra rodada.

A ordem de envio nunca importa. Os achados saem um por assento, em ordem crescente, a partir do assento inicial: o 1 na primeira rodada e o seguinte a cada nova rodada, voltando ao 1 depois do último. Com três assentos, as rodadas 4 e 5 começam nos assentos 1 e 2.

## Ações

| Situação | Ação | Progresso | Prestígio | Outros efeitos |
| --- | --- | --- | --- | --- |
| Explorador | **Contribuir** | +2 | +1 | — |
| Explorador | **Buscar** | 0 | 0 | 1 tesouro público e 1 equipamento secreto |
| Explorador | **Atalho** | +3 | +2 | Exige alegação; pode ser contestado |
| Explorador | **Retornar** | 0 | 0 | Passa ao acampamento e guarda seus tesouros |
| Acampamento | **Apoiar** | +1 | 0 | — |
| Acampamento | **Registrar** | 0 | +1 | — |

- Toda ação da situação do assento é sempre legal, inclusive o atalho de quem não tem o equipamento. A mesa não avisa os outros disso.
- Equipamento achado entra na mão no fim da rodada e só vale na seguinte.
- Se o baralho de equipamentos acabar, a busca ainda dá tesouro. Quem recebeu carta é público; o tipo, não.

## Alegação e contestação

| Alegação | Ninguém contesta | Alguém contesta |
| --- | --- | --- |
| **Verdadeira** | +3 de progresso, +2 de prestígio; gasta 1 equipamento em segredo | Igual, e quem contestou perde 1 de prestígio |
| **Blefe** | +3 de progresso, +2 de prestígio; nada é gasto | Sem progresso; quem alegou perde 2, quem contestou ganha 1 |

- Qualquer assento pode contestar, inclusive no acampamento, na rodada em que retorna ou quando também fez um atalho. Ninguém contesta a própria alegação.
- Cada alegação admite **uma contestação válida**. Se várias pessoas contestarem a mesma, vale a do primeiro assento depois de quem alegou, em ordem crescente e voltando ao 1. As demais não têm custo, ganho nem anúncio; só quem enviou sabe que a sua não foi usada.
- Alegações diferentes são independentes. Como tudo é somado de uma vez, a ordem dos vereditos não muda o resultado.
- Sem contestação, a mesa registra “alegação aceita” e **nunca publica se era verdade**, nem no fim.
- Equipamento gasto sai do jogo e não volta ao baralho.
- Conversar é livre, mas o que alguém diz não é prova. O jogo não oferece mostrar a mão.

## Prova mínima (P08)

**Proposta, sem efeito até o aceite: publicar só o veredito e a consequência.** Exemplo da [rodada 2](004-partida-narrada.md#rodada-2): Ana alega ter Corda, Bia contesta e Ana tem Corda e Bússola.

| Opção | O que a mesa mostra | O que revela além do necessário |
| --- | --- | --- |
| **A. Só o veredito** (recomendada) | “Confirmada. Bia perde 1 de prestígio.” | Nada |
| B. Veredito e símbolo da Corda | O mesmo e um desenho de Corda | Nada novo, mas sugere que uma carta foi aberta |
| C. Mostrar a carta | A própria carta de Ana | Identidade da carta, que permite reconhecê-la depois |

**O que o veredito sempre informa.** Confirmada: havia pelo menos uma unidade no início da rodada. Refutada: não havia nenhuma. Isso é inseparável de responder à contestação. Sozinho, ele não informa quantas havia, se sobrou alguma nem quais são as outras cartas.

**O que o histórico soma.** De quem nunca buscou, vereditos posteriores podem revelar, [por dedução](004-cenarios-expedicao.md#deduções-acumuladas), a mão inteira e se uma alegação aceita antes era verdade ou blefe. Toda prova verdadeira tem esse efeito. Aceitar esse limite faz parte da decisão sobre P08. Alternativa: repor em segredo a carta gasta após uma confirmação, o que reduz a dedução sem eliminá-la.

## Acampamento

O retorno é definitivo e não elimina ninguém. Quem volta continua escolhendo uma ação por rodada, contestando e disputando o resultado. Perde buscas e atalhos; em troca, não corre o risco da maré. Um ponto de apoio pode decidir a missão, como na [rodada 4](004-partida-narrada.md#rodada-4).

## Encerramento

Confira nesta ordem, no fim de cada rodada. A primeira linha verdadeira encerra a partida.

| Ordem | Condição | Resultado |
| --- | --- | --- |
| 1 | Terceiro farol aceso | Missão cumprida, inclusive na quinta rodada |
| 2 | Fim da quinta rodada | Todos perdem, por limite |
| 3 | Segunda rodada seguida sem acender farol | Todos perdem, por impasse |
| 4 | Todos no acampamento e missão inalcançável | Todos perdem, por falta de alcance |

**Inalcançável:** suponha que todos apoiem em todas as rodadas restantes. Se nem assim o terceiro farol acende antes da linha 2 ou 3, a missão acabou. Se ainda for possível, a partida segue.

Depois de encerrada, a partida não aceita ações. Na derrota, nenhum resultado individual é calculado.

## Resultado individual

Só existe com a missão cumprida.

1. **Maré:** quem ainda explora perde o seu tesouro mais valioso. Se houver iguais, perde um. Quem está no acampamento guarda tudo.
2. **Total:** prestígio mais a soma dos tesouros que restaram.
3. **Desempate:** maior prestígio.
4. **Persistindo:** vitória compartilhada entre os empatados em primeiro.

A posição de assento, a ordem de envio e o número de blefes não desempatam.

## Regra ou parâmetro

| Estrutural: mudar exige nova spec | Experimental: valor para os exemplos |
| --- | --- |
| Escolhas simultâneas e secretas | 3 faróis e 5 rodadas |
| Blefe sempre legal e verificação só ao contestar | Exigência de 2 por assento |
| Veredito sem abrir a mão | 2 cartas iniciais; 24 equipamentos; 30 tesouros |
| Uma contestação válida por alegação | Valores de progresso, prestígio e tesouro |
| Acampamento com ação e contestação | Prestígio inicial de 3 |
| Derrota coletiva acima do resultado individual | Perda de um tesouro na maré |
| Fim em número finito de rodadas | Impasse após 2 rodadas |

Nenhum parâmetro está liberado para variação: isso exige decisão própria, além de P01. Mudar um valor exige refazer partida e cenários.

## Critérios de aceite

1. Uma pessoa refaz partidas, bifurcação e EX01 a EX24 com os mesmos resultados.
2. Blefe aceito e alegação verdadeira aceita têm a mesma apresentação para os outros assentos.
3. As visões antes e depois da contestação diferem só em quem contestou, no veredito e na consequência.
4. Todo assento tem ao menos duas ações de efeito diferente em toda rodada, inclusive no acampamento.
5. Todo estado final cai em uma única linha do encerramento.
6. O proprietário decide P08 e as decisões abaixo.

## Decisões a confirmar

Todas aguardam aceite. D02 bloqueia a contestação.

| ID | Proposta |
| --- | --- |
| D01 | Nome de trabalho Faróis da Maré e missão dos três faróis |
| D02 | Prova mínima só com veredito e consequência, com o limite das deduções (P08) |
| D03 | Prestígio mais tesouros, desempate por prestígio e vitória compartilhada |
| D04 | Retorno definitivo, com apoio, registro e contestação |
| D05 | Três faróis em até cinco rodadas e demais parâmetros, sem balanceamento |
| D06 | Duas revisões independentes, uma de regras e outra de privacidade, o mesmo número fixado depois por P10 |
| D07 | Ganho de 1 para quem contesta certo e uma só contestação válida |
| D08 | Maré leva o melhor tesouro de quem ficou fora |
| D09 | A mesa nunca publica se uma alegação aceita era blefe |

Motivos e alternativas em [decisões](../aicontext/decisoes.md).

## Limites conhecidos

- Exemplos sintéticos não provam duração, diversão nem equilíbrio.
- Quem está muito atrás pode preferir a derrota de todos. Atalho com o equipamento supera contribuir. Hipóteses para #19.
- As lacunas sem regra estão no [guia](../aicontext/modulos/expedicao.md#lacunas).

## Reversão

Antes do merge, fechar o PR. Depois, reverter juntos, por PR, os quatro documentos, referências, índice e lista do pacote; a CI confere. Não há dado nem infraestrutura a desfazer. Se a #9 já usar os exemplos, reavaliá-la antes.
