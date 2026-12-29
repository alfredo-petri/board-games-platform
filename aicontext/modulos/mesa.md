# Mesa

Consulte ao trabalhar em sala, partida, informação privada, bots, correção, simulação ou replay. **Situação: regras do piloto especificadas, nada implementado.** Quem pode o quê está em [permissões](permissoes.md); vocabulário e pendências (P01 a P15), na [ESP-001](../../specs/001-piloto.md). Zonas, teclado, foco e avisos: [acessibilidade](acessibilidade.md).

## Sala

- A pessoa entra por link temporário e revogável, com apelido, sem instalar nada nem criar conta. Quem é desconhecido espera a admissão **sem receber dados da mesa**. Enquanto P02 não definir quem é conhecido, todos esperam.
- Convite vencido ou revogado não dá acesso e não mostra a mesa. A mensagem orienta a pedir outro link.
- Remover alguém encerra a conexão, a mídia e o direito de voltar pelo link antigo. O retorno exige nova admissão.
- A sala continua ao trocar de jogo e na revanche, com o mesmo grupo e a mesma conversa.
- Administrar a sala é organizar pessoas e partidas. Transferir a administração não transfere assento nem visão. Prazos e sucessão automática: P02.

**Texto e voz.** O microfone começa desligado, e a voz exige adesão explícita. Cada pessoa controla volume, silencia, bloqueia e denuncia; o anfitrião remove. Sem voz, texto e partida continuam. Não há gravação automática, e conversas não entram em replay, assistência nem registro editorial.

## Partida

- A partida fixa a versão do jogo ao começar. Edições posteriores não a alteram.
- O servidor aceita só ação legal, do assento certo e sobre o estado atual. Ação repetida, vencida ou fora do turno é recusada e não produz efeito.
- Cada assento tem um só controle. Duas reconexões simultâneas resultam em um controle, nunca dois.
- Quem reconecta recupera o próprio lugar, a última ação confirmada e apenas a sua visão. Uma escolha secreta em andamento não é revelada nem duplicada.
- Animação, física visual e apresentação 2D ou 3D mostram o resultado oficial; não sorteiam nem decidem. Se o 3D falhar, a pessoa volta ao mesmo ponto em 2D.

## Expedição

Regras já decididas:

- Risco, cooperação e blefe sobre recursos. Uma alegação pode ser contestada.
- A contestação revela só a prova necessária, não toda a informação privada. O conteúdo da prova: P08.
- Ninguém é eliminado cedo: quem volta ao acampamento continua influenciando.
- Se a missão falhar, todos perdem. Se for cumprida, prestígio e tesouros definem o resultado individual.

**Proposta, sem efeito até o aceite:** mecânicas completas na [ESP-004](../../specs/004-expedicao.md), inclusive a resposta para P08; visibilidade, exceções e lacunas no [guia da expedição](expedicao.md).

## Bots

- São sempre identificados. Podem blefar e contestar.
- Recebem a mesma visão que uma pessoa naquele assento e usam o mesmo contrato de ações. Mudar um segredo que o bot não vê não pode mudar sua decisão, com a mesma visão e o mesmo sorteio.
- Não usam modelo generativo. O treino solo é conectado ao servidor.
- Substituição de pessoa ausente: P03. Jogos de autores e voto em correções: P13.

## Três formas de mudar algo

| | Correção | Simulação de variação | Nova versão |
| --- | --- | --- | --- |
| Para quê | Compensar um erro na partida casual | Experimentar outro parâmetro | Mudar o jogo |
| Quem | Todos os assentos, por unanimidade | P01 | Autor |
| Onde age | Na partida atual, uma vez | Em cópia descartável | Em partidas futuras |
| Partida original | Ganha um evento novo; nada é apagado | Não muda | Não muda |

**Correção.** Todos veem o impacto antes de votar. Recusa, voto ausente ou mudança do estado descartam a proposta e preservam o jogo. O que foi revelado continua conhecido. A partida corrigida fica marcada e não vale para competição futura.

**Simulação de variação.**

- Uma por sala. A segunda é recusada enquanto houver outra.
- Usa cópia do estado público, segredos fictícios e sorteio independente. Os segredos reais nunca são copiados.
- Aceita só parâmetros liberados pelo autor. Se a posição for incompatível, oferece uma partida nova.
- As diferenças são privadas, ligadas à versão de origem. Não podem ser republicadas, reaproveitadas pela equipe nem usadas para alterar a versão original.
- Segue a permissão de jogar da versão: não abre Projeto privado não publicado.

## Replay, destaques e biblioteca

- O replay é reconstruído com a versão e os eventos da partida e mostra só o que aquele assento podia ver. Uma revelação final só existe se a regra do jogo a definir.
- Destaque segue o mesmo filtro. Pode ser pulado ou revisto, respeita movimento reduzido e não muda o placar.
- Não há vídeo, áudio nem conversa.
- Favoritos e histórico pertencem à conta. Se o acesso à versão deixar de valer, favorito e link antigo não a reabrem. Efeito da suspensão no histórico: P07.
- O catálogo mostra só versões aprovadas para ele. Rascunho, teste e publicação restrita não aparecem.

## Assistência durante a partida

| Momento | Pode | Não pode |
| --- | --- | --- |
| Em grupo | Explicar regras e ações legais da própria visão | Sugerir estratégia, avaliar blefe ou falar de segredo alheio |
| Treino solo e depois da partida | Também estratégia, com os dados que a pessoa já podia ver | Usar dados de outro assento |

Conversas e comportamento nunca são enviados. O tutorial funciona sem IA.

## Como verificar

Compare respostas, eventos, erros e textos acessíveis de dois assentos na mesma partida: nenhum contém segredo do outro. Repita após queda, replay, correção e simulação. Confirme que a partida original é idêntica antes e depois de simular. Cenários: [roteiro de Jogar](../../specs/003-roteiro-jogar.md), [J01 a J13](../../specs/001-cenarios-jogar.md) e [T03](../../specs/001-cenarios-criar.md).
