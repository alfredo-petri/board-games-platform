# ESP-001 — Cenários de Jogar

Consulte ao especificar ou testar sala, partida, replay ou biblioteca. Faz parte da [ESP-001](001-piloto.md), que define vocabulário, situação e pendências (P). As linhas M estão em [permissões](../aicontext/modulos/permissoes.md) e as regras, em [mesa](../aicontext/modulos/mesa.md). `#N` é a issue responsável. Nomes e valores são fictícios.

### J01 — Entrar por convite · #8, #14

- **Contexto:** Sala. Convidado sem conta. M01.
- **Dado** um convite vigente, **quando** Bia abre o link e informa o apelido, **então** seu pedido é registrado sem cadastro nem instalação.
- **Negativa:** convite vencido ou revogado não cria pedido.
- **Recuperação:** a mensagem orienta a pedir outro link.
- **Vê:** nome da sala e situação do pedido. **Não vê:** mesa, participantes e conversa.
- **Situação:** aprovada; prazo do convite em P02.

### J02 — Esperar a admissão · #14

- **Contexto:** Sala. Convidado desconhecido; anfitrião. M02, M03.
- **Dado** o pedido de Bia, **quando** o anfitrião a admite, **então** ela passa a ver a sala e pode ocupar um assento livre.
- **Negativa:** antes disso, nenhuma resposta traz dados da mesa. Recusada ou removida, não volta pelo link nem pela conexão antiga.
- **Recuperação:** novo pedido e nova admissão.
- **Vê:** a espera. **Não vê:** jogo, assentos e quem está na sala.
- **Situação:** aprovada; critério de conhecido em P02 e visão sem assento em P12.

### J03 — Cair, voltar e transferir a administração · #10, #14

- **Contexto:** Sala e Partida. Jogador; anfitrião. M01, M04, M06.
- **Dado** Caio com uma escolha secreta confirmada, **quando** a conexão cai e ele volta, **então** recupera o mesmo assento, a última ação confirmada e a própria visão. O anfitrião pode transferir a administração a outra pessoa admitida.
- **Negativa:** duas reconexões não criam dois controles. Quem recebe a administração não recebe assento nem segredo.
- **Recuperação:** sem confirmação da escolha, Caio a faz de novo, sem efeito duplicado.
- **Vê:** a própria visão. **Não vê:** o que os outros escolheram.
- **Situação:** aprovada; reserva e sucessão em P02, substituição por bot em P03.

### J04 — Recusar ação indevida · #10

- **Contexto:** Partida. Jogador ou bot. M07.
- **Dado** uma partida em versão fixa, na vez de Ana, **quando** ela envia uma ação legal, **então** o servidor a registra uma vez e atualiza cada visão.
- **Negativa:** ação ilegal, repetida, vencida, fora do turno ou de outro assento não muda o estado.
- **Recuperação:** o cliente recebe o estado atual da própria visão e as ações permitidas.
- **Vê:** o motivo ligado à própria ação. **Não vê:** segredo alheio ou próximo sorteio na mensagem de erro.
- **Situação:** aprovada.

### J05 — Bônus, empate e virada nos dados · #13, #15

- **Contexto:** Partida. Dois jogadores. M07, M23.
- **Dado** o exemplo de dados com resultados controlados, **quando** a última rodada termina, **então** os placares são os de E1 a E5, em qualquer ordem de jogada.
- **Negativa:** sem terceira rolagem em E2; sem virada em E3 e E4; sem bônus em E5. Fora do ambiente de teste, ninguém escolhe o resultado.
- **Recuperação:** ao voltar durante a animação, a pessoa vê o placar confirmado, sem nova rolagem.
- **Vê:** dados e placar, públicos nesse jogo. **Não vê:** rolagem futura.
- **Situação:** aprovados o bônus único, o empate, a virada e E1 a E4; texto completo da regra e E5 são proposta.

### J06 — Blefar e contestar na expedição · #6, #19

- **Contexto:** Partida. De 3 a 6 assentos. M07, M08.
- **Dado** que Ana alega ter um recurso, **quando** Caio contesta, **então** só a prova necessária é revelada e a consequência é aplicada. Se a missão falha, todos perdem; se é cumprida, prestígio e tesouros definem o resultado individual.
- **Negativa:** a contestação não abre o restante da mão. Voltar ao acampamento não elimina o jogador.
- **Recuperação:** queda durante a escolha não a revela nem a repete.
- **Vê:** alegação, prova e consequência. **Não vê:** demais recursos de Ana.
- **Situação:** aprovada; conteúdo da prova em P08, sem a qual a contestação não é implementada.
- **Proposta, sem efeito até o aceite:** regras na [ESP-004](004-expedicao.md); exemplos em [EX01 a EX24](004-cenarios-expedicao.md) e na [partida narrada](004-partida-narrada.md).

### J07 — Jogar com bot sem vantagem oculta · #24

- **Contexto:** Partida. Bot identificado; treino solo ou mesa mista. M06 a M08.
- **Dado** a mesma visão e o mesmo sorteio, **quando** só um segredo alheio muda, **então** a decisão do bot é a mesma. Ele pode blefar e contestar.
- **Negativa:** o bot não recebe segredo alheio, não usa modelo generativo e não divide o controle de um assento.
- **Recuperação:** com o provedor de IA fora do ar, o bot joga normalmente.
- **Vê:** o que uma pessoa naquele assento veria. **Não vê:** outros assentos e sorteio futuro.
- **Situação:** aprovada; substituição em P03, jogos de autores em P13.

### J08 — Rever sem revelar · #10, #25

- **Contexto:** Histórico. Jogador que participou. M11.
- **Dado** uma partida encerrada, **quando** Ana revê uma contestação, **então** versão, eventos e resultado são os originais, na visão do assento dela. Pode pular ou rever o destaque.
- **Negativa:** anfitrião, autor ou link antigo não ampliam a visão. Conversa, voz e vídeo não aparecem.
- **Recuperação:** ao recarregar, volta ao mesmo resultado final; movimento reduzido mostra o destaque em texto.
- **Vê:** o que podia ver na partida e o que a regra revelou. **Não vê:** segredos alheios que não foram revelados ao seu assento.
- **Situação:** aprovada; outros espectadores em P12, versão suspensa em P07.

### J09 — Corrigir por unanimidade · #20

- **Contexto:** Partida casual. Todos os assentos. M09.
- **Dado** um erro percebido, **quando** alguém propõe uma compensação e todos aceitam após ver o impacto, **então** ela é aplicada uma vez, como novo evento, e a partida fica marcada.
- **Negativa:** recusa, voto ausente ou estado alterado descartam a proposta. Nenhum evento é apagado, e o que foi revelado continua conhecido.
- **Recuperação:** a partida segue como estava; uma nova proposta parte do estado atual.
- **Vê:** impacto público da proposta. **Não vê:** segredo que a compensação envolva.
- **Situação:** aprovada; mesa com bot em P13.

### J10 — Experimentar uma variação · #26

- **Contexto:** Partida, em cópia. Papel que inicia: P01. M10.
- **Dado** um parâmetro liberado pelo autor e nenhuma simulação aberta na sala, **quando** a simulação começa, **então** usa o estado público, segredos fictícios e outro sorteio.
- **Negativa:** segunda simulação ou parâmetro não liberado são recusados. Partida, histórico e versão original não mudam. Pedir o segredo ou o sorteio real falha, porque a cópia não os contém.
- **Recuperação:** posição incompatível leva à oferta de uma partida nova.
- **Vê:** a cópia e as diferenças privadas. **Não vê:** segredos reais.
- **Situação:** aprovada nos limites; início e adoção pendentes em P01, portanto indisponíveis.

### J11 — Ver a mesma partida em 2D e 3D · #15, #32

- **Contexto:** Mesa. Jogador. M08, M11.
- **Dado** um ponto do histórico, **quando** Caio alterna entre 2D e 3D, **então** placar, objetos, assentos e segredos permitidos são iguais.
- **Negativa:** movimento de peças não sorteia, não decide e não executa jogada.
- **Recuperação:** se o 3D falhar, volta ao mesmo ponto em 2D, respeitando movimento reduzido.
- **Vê:** a própria visão nas duas formas. **Não vê:** objeto secreto alheio, nem como item oculto na cena.
- **Situação:** aprovada.

### J12 — Conversar com ou sem voz · #16

- **Contexto:** Sala. Pessoas admitidas. M03, M13.
- **Dado** o microfone desligado, **quando** Bia aceita usar voz, **então** pode falar, silenciar e voltar ao texto. Trocar de jogo mantém a conversa.
- **Negativa:** nada é gravado automaticamente. Quem foi removido não volta à mídia pela conexão antiga.
- **Recuperação:** sem microfone, sem adesão ou com a voz fora do ar, texto e partida continuam.
- **Vê:** a conversa da própria sala. **Não vê:** conversa de antes da admissão ou de outra sala.
- **Situação:** aprovada; esconder a conversa anterior à admissão é proposta.

### J13 — Reencontrar jogos e turma · #29

- **Contexto:** Histórico e catálogo. Conta; visitante. M12, M22, M23.
- **Dado** uma conta com histórico, **quando** Ana abre **Jogar**, **então** encontra jogos permitidos, favoritos e salas anteriores. Um visitante experimenta o exemplo de dados sem conta.
- **Negativa:** rascunho, teste e publicação restrita não aparecem no catálogo. Com o acesso revogado, favorito, histórico e link não reabrem a versão.
- **Recuperação:** biblioteca vazia indica um exemplo permitido.
- **Vê:** itens com acesso vigente. **Não vê:** existência de versão restrita a outros.
- **Situação:** aprovada; suspensão no histórico em P07.
