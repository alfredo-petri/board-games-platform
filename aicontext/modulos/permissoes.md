# Permissões

Consulte ao implementar qualquer ação que dependa de quem pede, da versão ou do que pode ser visto. **Situação: especificadas; no código, só as negativas de M14, M15 e M19 para a [visita](identidade.md).** Vocabulário e pendências (P01 a P15) estão na [ESP-001](../../specs/001-piloto.md).

## Como decidir

1. O servidor decide, com a identidade da sessão ou da conta. Navegador, desktop, SDK, MCP, bot e assistência recebem a mesma resposta.
2. A ação só é aceita se **papel, versão, modalidade e audiência** permitirem ao mesmo tempo.
3. Sem regra que permita, a resposta é não. Pendência também é não.
4. O bloqueio da versão vale para todos os papéis: acumular papéis soma ações, nunca remove um bloqueio.
5. A permissão é conferida a cada pedido, inclusive ao reconectar, reabrir o histórico ou usar um link antigo.
6. A recusa explica o próximo passo a quem pode dá-lo, sem revelar conteúdo, segredo nem a existência de projeto alheio.

## Papéis

| Papel | Quem é |
| --- | --- |
| Convidado | Pessoa com identidade de sessão, sem conta |
| Anfitrião | Pessoa que administra uma sala |
| Jogador | Pessoa que controla um assento em uma partida |
| Bot | Participante automático, identificado, sem modelo generativo |
| Autor | Conta dona de um projeto |
| Revisor | Pessoa autorizada a examinar um pacote que lhe foi atribuído |

A **equipe editorial** não é um dos papéis de uso: só aparece em M24. Fazer parte da equipe não dá acesso a projeto, sala ou partida.

## Matriz

**Sim**: permitido. **Cond.**: permitido se a condição da linha for cumprida. **Não**: negado. **Pnn**: pendente, portanto negado até a decisão. Cada coluna considera o papel sozinho. Uma pendência citada na condição nega só o ponto que ela indica, até a decisão.

### Sala e partida

| ID | Ação | Convidado | Anfitrião | Jogador | Bot | Autor | Revisor | Condição |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| M01 | Entrar na sala | Cond. | Sim | Cond. | Não | Não | Não | Convite vigente e admissão; jogador retorna ao próprio lugar |
| M02 | Ver a mesa sem ter sido admitido | Não | Não | Não | Não | Não | Não | — |
| M03 | Admitir, recusar ou remover pessoas; revogar convite | Não | Sim | Não | Não | Não | Não | Só na própria sala |
| M04 | Transferir a administração | Não | Cond. | Não | Não | Não | Não | Para pessoa admitida. Sucessão automática: P02 |
| M05 | Iniciar partida, revanche ou troca de jogo | Não | Cond. | Não | Não | Não | Não | Versão liberada para todos os assentos |
| M06 | Ocupar assento | Cond. | Cond. | Cond. | Cond. | Não | Não | Pessoa admitida e assento livre; jogador só retoma o seu; bot só em lugar criado para ele (P03, P13) |
| M07 | Executar ação de jogo | Não | Não | Cond. | Cond. | Não | Não | Próprio assento, ação legal e estado atual |
| M08 | Ver segredo de outro assento ou sorteio futuro | Não | Não | Não | Não | Não | Não | Só deixa de ser segredo o que a regra do jogo revelar |
| M09 | Propor e votar correção | Não | Não | Cond. | P13 | Não | Não | Unanimidade dos assentos sobre o estado atual |
| M10 | Iniciar simulação ou adotar variação | Não | P01 | P01 | Não | Não | Não | Parâmetro liberado pelo autor |
| M11 | Rever replay e destaques | Não | Não | Cond. | Não | Não | Não | Partida em que jogou, com a visão do próprio assento |
| M12 | Guardar favoritos e histórico | Não | Cond. | Cond. | Não | Cond. | Cond. | Conta própria e acesso vigente à versão |
| M13 | Usar texto e voz da sala | Cond. | Sim | Cond. | Não | Não | Não | Pessoa admitida; voz só com adesão explícita |

### Autoria e publicação

| ID | Ação | Convidado | Anfitrião | Jogador | Bot | Autor | Revisor | Condição |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| M14 | Criar projeto ou importar ideia | Não | Não | Não | Não | Cond. | Não | Conta e modalidade escolhida antes |
| M15 | Editar, comparar, desfazer, validar e ver estaticamente | Não | Não | Não | Não | Sim | Não | Só projeto próprio, nas duas modalidades |
| M16 | Jogar ou executar cenários de Preview | Cond. | Cond. | Cond. | P13 | Cond. | Não | Aceite vigente, versão validada, não submetida nem reprovada (P14). Para jogar, sala de teste aberta pelo autor; só o autor executa cenários |
| M17 | Jogar ou executar cenários de Projeto privado não publicado | Não | Não | Não | Não | Não | Não | A única exceção é o teste de revisão, em M19 |
| M18 | Submeter, contestar e reenviar versão | Não | Não | Não | Não | Sim | Não | Só projeto próprio |
| M19 | Examinar e testar pacote congelado | Não | Não | Não | Não | Não | Cond. | Pacote atribuído, nunca de projeto próprio. Abrir o conteúdo e testar só após análise satisfatória, em ambiente isolado e auditado; antes, só identificação e motivo do bloqueio |
| M20 | Aprovar ou reprovar para um destino | Não | Não | Não | Não | Não | Cond. | Mesmo pacote que examinou, nunca de projeto próprio (P11). Aprovar só depois de P07 e, para audiência restrita, também de P06 |
| M21 | Suspender versão insegura | Não | Não | Não | Não | Não | P07 | — |
| M22 | Jogar versão em publicação restrita | Cond. | Cond. | Cond. | P13 | Cond. | Não | Pessoa na audiência aprovada, depois de P06 e P07 |
| M23 | Jogar versão do catálogo | Cond. | Cond. | Cond. | Cond. | Cond. | Cond. | Participante do piloto; bot conforme M06. Versão de autor só depois de P07 |
| M24 | Selecionar conceito ou mecânica como inspiração | Não | Não | Não | Não | Não | Não | Só equipe editorial, em Preview com aceite vigente e registro da seleção, depois de P15 |
| M25 | Usar assistência de IA | Não | Não | Cond. | Não | Cond. | Não | Titular, no desktop, com envio confirmado; em grupo, só regras e ações legais |

Convidado sem conta pode experimentar o exemplo de dados (M23). Proposta: o exemplo de dados e a expedição são da equipe, chegam com as próprias entregas e não dependem de P07; nenhuma versão de autor é publicada antes dessa decisão.

## Quem pode jogar cada versão

Vale para versões de autores. As linhas de aprovação e suspensão descrevem o funcionamento **depois de P07**; até lá, nenhuma versão chega a esses estados.

| Estado da versão | Preview compartilhado | Projeto privado |
| --- | --- | --- |
| Rascunho ou `GameSpec` inválido | Ninguém | Ninguém |
| Validada e não submetida | Com aceite vigente, autor e pessoas admitidas na sala de teste | Ninguém, nem o autor |
| Congelada, sem análise satisfatória | Ninguém joga essa versão (P14) | Ninguém |
| Congelada, com análise satisfatória | Só o revisor, no teste de revisão; autor e convidados: P14 | Só o revisor, no teste de revisão |
| Aprovada para publicação restrita | A audiência aprovada | A audiência aprovada |
| Aprovada para catálogo | Participantes do piloto | Participantes do piloto |
| Reprovada | Ninguém joga essa versão (P14) | Ninguém |
| Suspensa | Nenhuma partida nova; em andamento: P07 | Nenhuma partida nova; em andamento: P07 |

Cada linha vale para uma versão: submeter uma não bloqueia o teste de outra versão validada do mesmo Preview. Toda alteração gera outra versão, que começa sem nenhuma aprovação.

## Visibilidade

| Informação | Quem vê | Quem não vê |
| --- | --- | --- |
| Nome da sala e situação do pedido de entrada | Quem pediu entrada | — |
| Mesa, participantes e conversa | Pessoas admitidas; partida para quem tem assento (P12) | Quem espera, foi recusado ou removido |
| Mão, escolha secreta e prova não revelada | O próprio assento | Todos os demais, inclusive anfitrião, autor, revisor e bot |
| Sorteio futuro | Ninguém | Todos, inclusive bot, simulação e assistência |
| Rascunho e diagnósticos | Autor | Todos os demais |
| Projeto em Preview | Autor; quem testa vê só o jogo | Demais pessoas e catálogo; equipe editorial até P15 |
| Pacote congelado | Autor; revisor atribuído, conforme M19 | Revisor de outro pacote e equipe editorial, nas duas modalidades |
| Motivo da reprovação | Autor e revisor | Demais pessoas |
| Chave de acesso à IA | Dispositivo do titular | Servidor, equipe, jogos, logs e navegador |

A filtragem acontece antes de serializar. Vale também para mensagens de erro, texto de acessibilidade, replay, destaques, logs e ferramentas de agente.

## Acúmulo de papéis

| Caso | Resposta | Regra |
| --- | --- | --- |
| Autor que é anfitrião tenta abrir seu Projeto privado | Negado; a edição continua | M05, M17 |
| Autor tenta o mesmo pelo SDK ou MCP | Negado, com a mesma explicação | M17 |
| Autor joga com amigos versão validada e não submetida do próprio Preview | Permitido com aceite vigente; vê só o próprio assento | M08, M16 |
| Autor joga versão de Preview já submetida ou reprovada | Negado; outra versão validada segue testável nas condições de M16 | M16, P14 |
| Anfitrião que também joga pede a mão de outro | Negado | M08 |
| Anfitrião da audiência restrita convida alguém de fora | A pessoa pode entrar na sala, mas a partida dessa versão não inicia com ela | M05, M22 |
| Revisor abre versão diferente da atribuída | Negado, sem confirmar que ela existe | M19 |
| Revisor joga a versão restrita com amigos | Negado como revisor; se estiver na audiência, joga como convidado ou jogador | M22 |
| Revisor é autor do pacote | Não examina, não testa nem decide | M17, M19, M20, P11 |
| Convidado removido volta com o link ou a conexão antiga | Negado; só com nova admissão | M01, M03 |
| Bot consulta estado de outro assento | Negado; a visão dele não contém esse dado | M08 |
| Simulação pede o sorteio real | Negado; o dado não existe na cópia | M08, M10 |
| Autor usa a aprovação da versão 1 para liberar a 2 | Negado; a versão 2 passa por nova análise | M18–M20 |
| Pessoa da equipe abre Projeto privado para se inspirar | Negado | M24 |

## Como verificar

Para cada linha da matriz, teste um caso permitido e um negado, no servidor e por mais de um canal. Troque um elemento por vez: papel, versão, modalidade ou audiência. Confirme também que a recusa não entrega o dado protegido.
