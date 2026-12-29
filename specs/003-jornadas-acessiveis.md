# ESP-003 — Jornadas acessíveis de Jogar e Criar

**Estado:** proposta v1 para #5, aguardando revisão independente e aceite do proprietário. Nada implementado. Depende da [ESP-001](001-piloto.md).

## Objetivo

Descrever as jornadas do piloto de modo que uma pessoa revisora consiga percorrê-las só com o teclado, no papel, e responder em cada etapa: onde estou, o que faço agora, onde está o foco, quem vê isto e como continuo se falhar.

| Documento | O que define |
| --- | --- |
| Esta spec | Leitura das etapas, casos, conferência, lacunas e aceite |
| [Roteiro de Jogar](003-roteiro-jogar.md) | JG01 a JG08 e comparação de duas visões |
| [Roteiro de Criar](003-roteiro-criar.md) | CR01 a CR11 |
| [Roteiro de revisão](003-roteiro-revisao.md) | RV01 a RV08: análise, reprovação, contestação e reenvio |
| [Acessibilidade](../aicontext/modulos/acessibilidade.md) | Teclado, foco, zonas, contraste, zoom, movimento, avisos e textos |

São **27 etapas**. As regras de domínio continuam na ESP-001, na [matriz](../aicontext/modulos/permissoes.md) e nos guias de [mesa](../aicontext/modulos/mesa.md) e [criação](../aicontext/modulos/criacao.md). Se um roteiro divergir delas, elas prevalecem e o roteiro é corrigido.

**Para quem:** jogador convidado sem conta, criador iniciante e revisor. Computador, navegador ou aplicativo Windows, em PT-BR com textos preparados para tradução.

**Fora da entrega:** telas finais, identidade visual, código, biblioteca de tradução, celular, pesquisa com pessoas e qualquer afirmação de conformidade já alcançada.

## Como ler uma etapa

| Campo | Responde |
| --- | --- |
| Contexto | Papel, modalidade, versão e estado inicial |
| Interface | O que aparece, com o texto em PT-BR |
| Teclado | O que pressionar para avançar |
| Foco | Onde começa e onde termina |
| Resultado | O que é mostrado e anunciado |
| Vê / Não vê | Quem recebe a informação e quem não recebe |
| Recuperação | O que pode falhar, o que se preserva e o próximo passo |
| Referência | Cenário da ESP-001 e linha da matriz |

`invite.expired` e semelhantes são identificadores estáveis de mensagem. O texto entre aspas é proposta de redação. Botões aparecem em **negrito**.

Uma negativa por pendência (P) ou lacuna (L) é mostrada como indisponível, com explicação e sem prazo. O roteiro não a transforma em permissão.

## Casos de conferência

| ID | Caso | Onde | Passa se | Falha se |
| --- | --- | --- | --- | --- |
| CT01 | Convite válido até o fim da primeira rodada | JG01–JG06 | Cada passo tem tecla, foco e próximo passo | Uma etapa exige mouse ou fica sem saída |
| CT02 | Convite expirado ou revogado | JG01 | Só a mensagem e a orientação aparecem | Sala, mesa, jogo ou pessoas aparecem |
| CT03 | Espera, recusa, remoção e nova admissão | JG01–JG03 | Antes da admissão, só nome da sala e situação do pedido; depois de recusa ou remoção, novo pedido e nova admissão | O link antigo reabre a sala |
| CT04 | Ação fora da vez ou vencida | JG04, JG05 | A tentativa não tem efeito; motivo e visão atual são mostrados | A tentativa altera o jogo ou o foco some |
| CT05 | Queda depois da confirmação no servidor | JG07, JG08 | Mesmo assento, visão e resultado | A rolagem se repete |
| CT06 | Queda antes de a jogada chegar | JG07, JG08 | A pessoa sabe que pode jogar, uma vez | Há dúvida ou efeito duplo |
| CT07 | Duas visões da mesma situação | [Comparação](003-roteiro-jogar.md#duas-visões-da-mesma-situação) | Nenhum texto traz segredo alheio | Título, descrição, aviso ou erro o revela |
| CT08 | Continuar sem escolher modalidade | CR02 | Nenhuma opção marcada, nenhum campo de ideia | Conteúdo é aceito ou há sugestão |
| CT09 | Criar sem IA | CR04–CR07 | Alterar, comparar, desfazer, salvar e reabrir | Um passo depende de IA |
| CT10 | Falha ao salvar e ao validar | CR06, CR07 | Edição preservada e foco no ponto certo | Trabalho perdido ou erro sem lugar |
| CT11 | Preview permitido e impedido | CR03, CR08, CR10, CR11 | Só abre nas condições de M16 | Abre sem aceite, inválido, submetido ou reprovado, fora do teste de revisão (M19) |
| CT12 | Projeto privado não publicado | CR09 | A autora edita e vê a mesa parada; não joga. Os demais recebem a resposta de algo inexistente | Há caminho para jogar em qualquer canal ou a negativa confirma que o projeto existe |
| CT13 | Análise inconclusiva, insatisfatória ou indisponível; pacote divergente | RV01–RV03 | Conteúdo e teste bloqueados | Há atalho para abrir |
| CT14 | Reprovação e reenvio | CR10, RV02–RV06, RV08 | Motivo, lugar e rascunho preservado; novo pacote em análise | A versão 4 herda análise ou decisão, ou a pessoa fica sem próximo passo |
| CT15 | Contestação | RV07 | Decisão original e histórico mantidos | Contestar libera o jogo ou apaga a decisão |
| CT16 | Zoom, movimento reduzido e sem cor | Todas, com o [guia](../aicontext/modulos/acessibilidade.md) | Roteiro e guia descrevem texto equivalente, alternativa à cor e à animação e critério de zoom | Uma informação depende só de cor, posição ou animação |
| CT17 | Autora que também é anfitriã | CR08, CR09 | O bloqueio da versão vale | Ser anfitriã permite jogar ou executar cenários de versão bloqueada |

## Conferência

1. Fixe o SHA e use só os documentos dele.
2. Percorra as 27 etapas na ordem. Uma etapa está **coberta** se cada caminho descrito, inclusive o de recuperação, permite identificar comando de teclado, foco inicial e final, resultado, visibilidade e próximo passo. Esperar é um comando válido se a etapa diz o que se espera e onde o aviso aparece.
3. Em cada uma, aponte **perda de foco** ou **perda de contexto**, conforme o [guia](../aicontext/modulos/acessibilidade.md#foco).
4. Execute CT01 a CT17. Compare cada “Vê / Não vê” com a matriz.
5. Registre no PR, sem dado pessoal ou privado:

| Indicador | Forma |
| --- | --- |
| Etapas concluíveis por teclado | cobertas / 27 |
| Casos conferidos | aprovados / conferidos / 17 |
| Perdas de foco | quantidade e etapas |
| Perdas de contexto | quantidade, etapas e recuperação |
| Falhas de privacidade | quantidade e caso |
| Lacunas | critério, motivo e entrega responsável |
| Observações autorizadas | contadas à parte; nesta entrega, 0 |

Texto novo em um roteiro exige refazer as etapas afetadas no novo SHA.

### Três evidências que não se somam

| Evidência | O que mostra | Situação |
| --- | --- | --- |
| Ensaio documental | O percurso está completo e coerente no papel | Esta entrega |
| Verificação funcional | A tela se comporta como descrito | Ainda não há interface; #8, #11, #14, #15, #17, #18, #21 e #22 |
| Observação com pessoas | Alguém consegue usar | Só com autorização; [ESP-002](002-protocolo-avaliacao.md) e P09 |

Contraste, zoom, leitor de tela e movimento só podem ser medidos em interface real. Aqui são requisitos, não resultados. O ensaio cobre apenas os casos listados e não estima sucesso de usuários.

## Lacunas encontradas

Não têm regra aprovada e **não concedem permissão**. Cabem ao proprietário.

| ID | O que falta decidir | Até decidir | Entrega |
| --- | --- | --- | --- |
| L01 | Onde e como a pessoa confirma ter 18 anos ou mais | Roteiro não mostra a etapa; sem pessoas reais | #8 |
| L02 | Qual janela fica com o assento aberto em duas | Só uma controla; a escolha não é prometida | #14 |
| L03 | Quem pede nova análise de um pacote inconclusivo | Pacote continua bloqueado | #18 |
| L04 | Quem responde à contestação, em que prazo, e se cabe reenviar durante ela ou repetir a mesma versão para o mesmo destino | Decisão mantida, sem prazo na tela; reenvio simultâneo e da mesma versão indisponíveis | #22 |
| L05 | Se autor e revisor veem a identidade um do outro | Nenhum dos dois a recebe | #22 |
| L06 | Como resolver edições concorrentes do rascunho e trocar o modelo depois da primeira edição | Sem sobrescrita nem troca; o trabalho é preservado e o bloqueio, informado | #17 |
| L07 | Retorno ao assento por outro navegador, sem a sessão anterior | Assento e visão não são recuperados; entrada nova segue M01 e M06, sem herdar identidade | #8, #14 |
| L08 | Texto final do aceite e dos avisos de direitos | Redação dos roteiros é ilustrativa | #8, #11 |

As pendências da [ESP-001](001-piloto.md#decisões-pendentes) aparecem nos roteiros assim: P02, P03 e P12 em Jogar; P04 a P07, P14 e P15 em Criar; P06, P07, P11 e P14 na revisão. P09 impede dado real e P10 condiciona o aceite da ESP-001.

## Rastreabilidade

| Critério da #5 | Etapas | Cenários | Matriz | Casos |
| --- | --- | --- | --- | --- |
| Convite e primeira jogada | JG01–JG06 | J01, J02, J04, J05, J12 | M01–M03, M05–M08, M13, M23 | CT01–CT04 |
| Queda e retorno | JG07, JG08 | J03–J05 | M01, M06–M08 | CT05, CT06 |
| Criação | CR04–CR10 | C01–C08, C10, C11 | M05, M08, M14–M19 | CT09–CT12, CT17 |
| Decisão de compartilhamento | CR01–CR03, CR11 | C01, C09 | M14, M16, M24 | CT08, CT11 |
| Reprovação e reenvio | CR10, RV01–RV08 | C02, C06–C08, C10 | M15, M17–M20 | CT13–CT15 |
| Teclado, foco, contraste, zoom, movimento, zonas e retorno | Todas | T01 | A da ação | CT01, CT16 |
| Público e privado | Todas | T01 | M02, M08, M17 | CT07, CT12 |

M21 e M22 não têm percurso de liberação. M23 aparece só no exemplo de dados da equipe, conforme a proposta da matriz; versões de autor dependem de P07. A igualdade entre navegador e aplicativo (T04) será conferida em #23. De T05, vale só o limite: nenhuma coleta.

Para a #8, os pontos de partida são JG01, JG02 e JG08 (sessão, recusa e retorno), CR01 a CR03 e CR11 (conta, modalidade e aceites separados) e RV01 (acesso restrito do revisor).

## Critérios de aceite

1. As 27 etapas estão cobertas e nenhuma termina sem próximo passo.
2. Os 17 casos passam na conferência documental do mesmo SHA, sem falha de privacidade.
3. Nenhuma perda de foco ou de contexto fica sem tratamento.
4. As duas modalidades, com direitos e espera, são explicadas antes de qualquer campo de ideia, sem opção marcada.
5. Público e pessoal se distinguem por rótulo, símbolo e contorno, sem depender da cor.
6. Nenhuma pendência ou lacuna aparece como permissão.
7. Uma revisão independente registra as contagens e o SHA examinado.

## Decisões a confirmar

O proprietário ainda precisa aceitar WCAG 2.2 AA e os critérios adicionais, as teclas, a regra de que evento alheio não move o foco, o segredo fora dos avisos automáticos, a conferência quando o servidor não responde, a redação das mensagens e as respostas provisórias de L01 a L08. Motivos em [decisões](../aicontext/decisoes.md).

## Reversão

Antes do merge, fechar o PR. Depois, reverter juntos, por PR, spec, roteiros, guia, referências, índice e lista do pacote; a CI confere. Não há dado nem infraestrutura a desfazer. Se a #8 já usar os roteiros, reavaliá-la antes.
