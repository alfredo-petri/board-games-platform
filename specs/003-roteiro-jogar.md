# ESP-003 — Roteiro de Jogar

Consulte ao desenhar ou testar convite, sala, primeira rodada e reconexão. Faz parte da [ESP-003](003-jornadas-acessiveis.md), que explica os campos e a conferência. Regras em [mesa](../aicontext/modulos/mesa.md), limites em [permissões](../aicontext/modulos/permissoes.md), teclas e foco em [acessibilidade](../aicontext/modulos/acessibilidade.md). Pessoas, valores e textos são fictícios.

**Situação inicial.** Ana administra a sala “Sexta de jogos” e ocupa o assento 1. Bia recebeu um convite e não tem conta. O jogo é o exemplo de dados, versão 1: dois assentos, três rodadas, tudo público.

## Percurso

### JG01 — Abrir o convite

- **Contexto:** Bia, visitante, com link vigente, no navegador.
- **Interface:** título “Pedir entrada na sala”; “Você não precisa de conta. O anfitrião verá seu apelido e decidirá sobre sua entrada.”; campo **Seu apelido**; botão **Pedir para entrar**.
- **Teclado:** `Tab` até o campo, digitar, `Enter`.
- **Foco:** título → campo → título de JG02.
- **Resultado:** `join.sent`: “Pedido enviado à sala Sexta de jogos.”
- **Vê:** antes do pedido, só o convite; depois, nome da sala e situação do pedido. **Não vê:** mesa, participantes, assentos, jogo e conversa.
- **Recuperação:**
  - Link vencido, `invite.expired`: “Este convite expirou. Peça um novo link ao anfitrião.” Link revogado ou inexistente, `invite.invalid`: “Este convite não vale mais. Peça um novo link ao anfitrião.” O foco vai ao título da mensagem. Não aparecem campo, nome da sala ou mesa.
  - Apelido vazio, `join.name_required`: “Escreva um apelido para continuar.” Foco no campo.
  - Sem resposta, `join.unknown`: “Não foi possível confirmar seu pedido. Vamos conferir antes de permitir outro.” Apelido mantido e foco no botão; segue a [conferência comum](../aicontext/modulos/acessibilidade.md#retorno-das-ações). Se o pedido foi registrado, **Continuar** leva a JG02.
- **Referência:** J01; M01, M02.

### JG02 — Esperar a admissão

- **Contexto:** pedido registrado. Vale para toda pessoa enquanto P02 estiver pendente.
- **Interface, Bia:** título “Esperando o anfitrião”; “Quando ele responder, o aviso aparece aqui. Não precisa recarregar.”
- **Interface, Ana:** aviso “Bia pediu para entrar” e lista **Pedidos**, com **Aceitar Bia** e **Recusar Bia**.
- **Teclado:** Bia não precisa agir; após o aceite, `Tab` e `Enter` em **Ir para a sala**. Ana usa `Tab` até **Pedidos**, setas e `Enter`.
- **Foco:** o de Bia fica no título; o de Ana não sai de onde estava. Respondido o pedido, o de Ana vai ao próximo ou ao título da lista.
- **Resultado:** `join.accepted`: “Sua entrada foi aceita.” Surge **Ir para a sala**.
- **Vê:** Bia, o nome da sala e a situação do pedido. Ana, o apelido e o pedido. **Não vê:** Bia não recebe quem está na sala, assentos nem jogo.
- **Recuperação:**
  - Recusa, `join.refused`: “Seu pedido não foi aceito. Se foi engano, peça um novo link ao anfitrião.” A espera é substituída, e o foco vai ao título da mensagem.
  - Remoção posterior, `room.removed`: “Você saiu desta sala por decisão do anfitrião. Para voltar, peça um novo link.” A sala some e o foco vai ao título da mensagem. Link e conexão antigos não a reabrem; o novo pedido passa por nova admissão.
  - Queda durante a espera: ao voltar, Bia vê a situação atual do pedido, sem duplicá-lo.
- **Referência:** J02; M01–M03.

### JG03 — Ocupar um assento

- **Contexto:** Bia admitida, sem assento.
- **Interface:** título “Sala Sexta de jogos”; pessoas; conversa a partir da admissão (proposta de J12); grupo **Assentos**: “Assento 1, Ana” e “Assento 2, livre”.
- **Teclado:** `Tab` até o grupo, setas até o assento 2, `Enter`.
- **Foco:** título → grupo → permanece no assento escolhido.
- **Resultado:** `seat.taken_by_you`: “Você está no assento 2. Espere Ana iniciar a partida.”
- **Vê:** sala, pessoas e assentos. **Não vê:** partida e conversa anterior à admissão.
- **Recuperação:**
  - Outra pessoa chegou antes, `seat.unavailable`: “O assento 2 acabou de ser ocupado. Escolha outro lugar livre.” Foco no próximo livre.
  - Nenhum livre, `seat.none`: “Não há lugar livre agora. Você continua na sala e pode conversar.” Foco no título do grupo. Sem assento, a partida não é mostrada (P12).
- **Referência:** J02, J12; M06, M13.

### JG04 — Entender a mesa

- **Contexto:** Ana iniciou a partida. Só o anfitrião inicia (M05).
- **Interface:** aviso `match.started`: “A partida começou.” e botão **Ir para a mesa**. Na mesa: título “Dados, rodada 1 de 3”; turno “Vez de Ana”; ações; área comum; placar “Ana 0, Bia 0”; últimas jogadas.
- **Teclado:** `Enter` em **Ir para a mesa**; depois `Tab` entre zonas e setas dentro delas.
- **Foco:** não sai do lugar com o início da partida; após **Ir para a mesa**, título da mesa.
- **Resultado:** `turn.other`: “Vez de Ana. Você joga em seguida.”
- **Vê:** área comum, com o rótulo “Visível para todos na partida”. **Não vê:** rolagem futura. Não há área “Só você” neste jogo.
- **Recuperação:** **Rolar dado** está indisponível, mas recebe foco. Ao tentar ativá-lo, nada é enviado e aparece `action.not_your_turn`: “Ainda é a vez de Ana. Avisaremos quando for a sua.” O foco fica no botão.
- **Referência:** J04, J05; M05, M07, M08, M23.

### JG05 — Fazer a primeira jogada

- **Contexto:** Ana tirou 5. Vez de Bia.
- **Interface:** `turn.yours`: “Ana tirou 5. Sua vez: role o dado.” Botão **Rolar dado**.
- **Teclado:** `Tab` até **Rolar dado**, ou **Ir para ações** e `Enter`; `Enter` para rolar.
- **Foco:** não muda com o aviso; depois da ação, permanece em **Rolar dado**, agora indisponível e com o motivo.
- **Resultado:** pendente, `action.pending`: “Enviando sua jogada…”; confirmada, `roll.confirmed`: “Você tirou 4. Seu total é 4.”
- **Vê:** Ana e Bia recebem o mesmo dado e placar. **Não vê:** ninguém recebe a próxima rolagem.
- **Recuperação:**
  - Segundo `Enter` durante o envio: continua uma só jogada.
  - Estado mudou, `action.outdated`: “A mesa mudou antes da sua jogada. Nada foi registrado. Veja o que você pode fazer agora.” Foco nas ações atuais.
- **Referência:** J04, J05; M07, M08.

### JG06 — Terminar a primeira rodada

- **Contexto:** as duas jogadas foram confirmadas.
- **Interface:** `round.ended`: “Fim da rodada 1 de 3. Ana 5, Bia 4. Vez de Ana.” O texto fica em **Últimas jogadas**.
- **Teclado:** `Tab` até **Últimas jogadas** e setas para reler.
- **Foco:** permanece onde estava.
- **Resultado:** título passa a “Dados, rodada 2 de 3”. Com movimento reduzido, o dado já aparece na face final; texto, ordem e placar são os mesmos.
- **Vê:** placar e jogadas, iguais para as duas. **Não vê:** rolagem futura.
- **Recuperação:** quem perdeu o aviso o relê. Se a pessoa voltar durante a animação, vê o placar confirmado, sem nova rolagem.
- **Referência:** J05; M07, M08.

### JG07 — Perceber a queda

- **Contexto:** rodada 2. Bia ativou **Rolar dado** e a conexão caiu.
- **Interface:** `connection.lost`: “Conexão perdida. Estamos tentando voltar.” e, com jogada pendente, `action.unknown`: “Ainda não sabemos se sua jogada chegou. Vamos conferir antes de liberar outra.” Botão **Tentar agora**.
- **Teclado:** esperar, ou `Tab` até **Tentar agora** e `Enter`.
- **Foco:** permanece no controle em uso; as ações ficam indisponíveis, mas focáveis.
- **Resultado:** a mesa mostra o último estado confirmado, com o texto “Pode estar desatualizado”.
- **Vê:** Bia, a própria visão já recebida. Ana, “Bia está sem conexão”. **Não vê:** Ana não recebe a jogada pendente.
- **Recuperação:** `connection.retry_failed`: “Ainda sem conexão. Sua última jogada confirmada está guardada.” O tempo de reserva do assento não está definido (P02), e a interface não promete prazo. Bot não assume o lugar (P03). Se quem cai é Ana, a administração não muda sozinha.
- **Referência:** J03; M01, M06.

### JG08 — Voltar à partida

- **Contexto:** a conexão de Bia voltou, com a mesma sessão, acesso vigente e assento ainda reservado.
- **Interface e resultado:**
  - Jogada recebida, `reconnect.confirmed`: “Você voltou ao assento 2. Sua jogada foi registrada: 3. Seu total é 7. Vez de Ana.”
  - Jogada não recebida, `reconnect.not_received`: “Você voltou ao assento 2. Sua jogada não foi registrada. É a sua vez: role o dado.”
- **Teclado:** no primeiro caso, `Tab` até **Últimas jogadas** para conferir; no segundo, `Tab` até **Rolar dado**, se o foco não estiver nele, e `Enter`.
- **Foco:** no mesmo controle; se a página foi recarregada, no título da mesa.
- **Vê:** a visão atual do próprio assento e a última ação confirmada. **Não vê:** segredo ou jogada pendente de outro assento.
- **Recuperação:** nos quatro casos, a mensagem ocupa a tela e o foco vai ao título dela.
  - Sessão anterior não reconhecida, `reconnect.no_session`: “Não reconhecemos sua sessão. Para entrar, peça um novo link ao anfitrião.” Não recupera assento nem visão (L07).
  - Mesa aberta em duas janelas, `seat.other_window`: “Este assento está sendo usado em outra janela.” Só uma controla; a outra não envia ações (L02).
  - Partida encerrada durante a queda: título “Partida encerrada” e o resultado confirmado.
  - Removida durante a queda: vale JG02.
- **Referência:** J03, J04, J05; M01, M06–M08.

## Duas visões da mesma situação

O exemplo de dados não tem segredo. Este caso usa um jogo fictício de cartas, com três assentos, só para conferir a apresentação. Não define regra da expedição nem do modelo de cartas. Nele, quantidade de cartas e “já escolheu” são públicos; o conteúdo, não.

Ana administra a sala e joga. Bia tem Lua 3, Sol 7 e Rio 2 e escolhe Rio 2 em segredo. Caio ainda não escolheu.

| Elemento | Visão de Bia | Visão de Caio e de Ana |
| --- | --- | --- |
| Título da página | “Cartas, rodada 1” | “Cartas, rodada 1” |
| Área comum | “Bia: 3 cartas, escolha feita” | “Bia: 3 cartas, escolha feita” |
| Área pessoal | “Só você: Lua 3; Sol 7; Rio 2, escolhida” | “Só você” e as próprias cartas |
| Aviso automático | “Escolha confirmada. Só você pode vê-la.” | “Bia já escolheu.” |
| Descrição das cartas de Bia | Nome e valor, ao navegar até elas | “Carta virada para baixo”, igual nas três |
| Últimas jogadas | “Você fez sua escolha.” | “Bia já escolheu.” |
| Erro ao tentar trocar | “Sua escolha já foi confirmada.” | Nada é recebido |
| Bia cai e volta | “Você voltou ao assento 2. Sua escolha está confirmada.” | “Bia voltou.” |

**Falha se** “Rio”, “2” como valor da carta ou a posição da carta escolhida aparecer na coluna da direita, inclusive em descrição, erro ou identificador do elemento. Administrar a sala não dá a Ana nada além da visão do próprio assento (M08).
