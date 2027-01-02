# Expedição

Consulte ao especificar, implementar ou testar o jogo de referência. **Situação: proposta pela [ESP-004](../../specs/004-expedicao.md), sem efeito até o aceite; nada implementado.** Regras e valores estão só na ESP-004. O que já foi aprovado sobre a expedição está em [mesa](mesa.md#expedição) e prevalece.

## Invariantes

1. A versão da partida é fixa do início ao fim.
2. A escolha só aparece quando todos confirmaram. Da resposta, só se publica a contestação válida ou “aceita”, também depois que todos responderam.
3. Blefar é ação legal. A mesa nunca avisa aos outros que a alegação é falsa antes de uma contestação.
4. Só o servidor consulta a mão para dar o veredito, e publica apenas o resultado.
5. Alegação aceita não é verificada em público, nem no encerramento.
6. Cada efeito ocorre uma vez. A ordem de envio não muda nada.
7. Todo assento tem escolha em toda rodada; ninguém é eliminado.
8. A partida termina em até cinco rodadas.
9. Sem missão cumprida, não há resultado individual.

## Quem vê o quê

“Todos” são os assentos da partida, inclusive no acampamento. Para quem está na sala sem assento, vale P12.

| Informação | Quem alegou | Quem contestou | Demais assentos |
| --- | --- | --- | --- |
| Faróis, progresso, prestígio, tesouros, quem está no acampamento e cartas restantes no baralho | Vê | Vê | Vê |
| Que um assento já escolheu ou respondeu | Vê | Vê | Vê |
| Ação e alegação, antes da revelação | Só a própria | Só a própria | Só a própria |
| Ação e alegação, depois da revelação | Vê | Vê | Vê |
| Resposta, antes de todos responderem | Só a própria | Só a própria | Só a própria |
| Contestação válida e veredito | Vê | Vê | Vê |
| Contestação que não foi usada | Só a própria | Só a própria | Só a própria |
| Se uma alegação aceita era verdadeira | Sabe pela própria mão | Não vê; pode deduzir depois | Não vê; pode deduzir depois |
| Equipamentos na mão, gastos ou achados | Só os próprios | Só os próprios | Só os próprios |
| Quantidade de cartas na mão de outro | Não vê | Não vê | Não vê |
| Ordem dos baralhos | Ninguém | Ninguém | Ninguém |

Por momento, a visão pública ganha só isto:

| Momento | Acrescenta |
| --- | --- |
| Antes da escolha | Farol, equipamento pedido e progresso |
| Escolha confirmada | “Escolha feita” |
| Revelação e alegação, juntas | Ação de cada assento e equipamento alegado |
| Durante as respostas | “Resposta feita”, igual para quem aceita e para quem contesta |
| Fim das respostas | Por alegação: “aceita” ou quem fez a contestação válida. Nada sobre as outras respostas |
| Veredito | “Confirmada” ou “refutada”, só para alegação contestada |
| Efeitos | Progresso, prestígio, tesouros, quem recebeu equipamento e retornos |
| Encerramento | Motivo e, se houver sucesso, totais. As mãos continuam fechadas |
| Replay | A mesma visão que o assento teve, sem nada a mais |

### Vazamentos a evitar

- **Tamanho da mão.** Um equipamento gasto denuncia alegação verdadeira. Não publique quantidade, gasto nem evento vazio.
- **Diferença entre aceitas.** Verdade e blefe aceitos têm mesmo texto, eventos, ordem e apresentação. O tempo de resposta não pode depender da mão.
- **Aviso ao blefar.** Um lembrete de que o equipamento falta só existe na própria visão, junto da área pessoal, e nunca como aviso automático ([acessibilidade](acessibilidade.md#leitor-de-tela-e-segredo)).
- **Identificador de carta.** Não aparece em veredito, erro, descrição acessível, log acessível a agentes nem replay alheio.

O que se deduz do que é público não é vazamento: por exemplo, quem nunca buscou recebeu só duas cartas, e uma alegação refutada mostra que não havia nenhuma unidade. De quem nunca buscou, vereditos posteriores podem revelar a mão e se uma alegação aceita antes era verdade ou blefe ([deduções acumuladas](../../specs/004-cenarios-expedicao.md#deduções-acumuladas)). A mesa não calcula nem destaca essa dedução; aceitar o limite cabe a P08.

## Exceções

| Situação | Regra |
| --- | --- |
| Queda durante escolha ou resposta | O que foi confirmado permanece, sem ser revelado. O que não chegou é escolhido de novo. Sem resposta do servidor, confere-se antes de repetir ([acessibilidade](acessibilidade.md#retorno-das-ações)) |
| Ação repetida, tardia, fora da fase ou da situação | Recusada, sem efeito e sem dado alheio |
| Baralho de equipamentos vazio | Busca dá só tesouro; ninguém perde a ação |
| Anfitrião | Vê só o próprio assento (M08) |
| Bot | Recebe a visão do assento, pode blefar e contestar e não usa modelo generativo ([mesa](mesa.md#bots)) |
| Assistência em grupo | Explica regra e ações legais; não avalia blefe nem sugere contestar (T03, M25) |
| Correção unânime | Segue [mesa](mesa.md#três-formas-de-mudar-algo). Não apaga veredito; a prévia não mostra mão alheia |
| Simulação de variação | Mãos e baralhos fictícios (P01) |

## Lacunas

Não têm regra aprovada e **não concedem permissão**.

| ID | O que falta | Até decidir | Entrega |
| --- | --- | --- | --- |
| X01 | O que fazer quando um assento não escolhe | A rodada espera; ninguém escolhe por ele e bot não assume (P02, P03). O limite é de rodadas, não de tempo | #14, #24 |
| X02 | Encerrar antes do fim por acordo ou decisão do anfitrião | Indisponível | #14, #19 |
| X03 | Como mostrar a todos o impacto de uma correção que toca uma mão secreta | Essa correção não é aplicada | #20 |
| X04 | Duração, equilíbrio e risco de quem está atrás sabotar a missão | Nenhuma afirmação | #19, #35 |

## Passagem para o GameSpec

O que o `GameSpec` precisa conseguir descrever. O que já cabe e o que falta está no [mapa da ESP-007](../../specs/007-gamespec.md#capacidades-da-expedição):

| Capacidade | Necessidade | Exemplo |
| --- | --- | --- |
| Componentes | Equipamentos, tesouros, faróis e contadores por assento | EX01 |
| Quantidade variável | Exigência e distribuição pelo número de assentos | EX01, EX02, EX03 |
| Zonas | Área comum, mão secreta, baralhos fechados e acampamento | EX10, EX12 |
| Fases | Escolha simultânea, revelação, resposta opcional e resolução | EX04 |
| Ações | Conjunto legal por situação do assento | EX12, EX22 |
| Condições | Posse em um momento fixado, farol, situação e progresso | EX07, EX08 |
| Efeitos | Soma simultânea, compra em ordem definida e gasto secreto | EX05, EX09, OA1, OA2 |
| Visibilidade | Resultado público calculado de dado secreto, sem expô-lo | EX06, EX11 |
| Término | Precedência, alcance, maré, desempate e vitória compartilhada | EX14 a EX20 |
| Limites | 5 rodadas, 1 ação e 1 resposta por assento, 1 contestação válida por alegação | EX09, EX19 |

**Atenção na #9:** publicar uma função do segredo e gastar uma carta em segredo não cabem em um modelo só de zonas públicas e privadas.

## Como verificar

Refaça a [partida narrada](../../specs/004-partida-narrada.md) e percorra os [cenários](../../specs/004-cenarios-expedicao.md#conferência). Na implementação, converta EX01 a EX24 em testes que falham primeiro e CP1 a CP4 em testes por visão: troque só o segredo e compare respostas, eventos, erros e textos acessíveis dos outros assentos. Confirme com uma mutação que publique o gasto do equipamento: CP1 e CP4 precisam reprovar.
