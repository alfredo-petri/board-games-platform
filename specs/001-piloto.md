# ESP-001 — Piloto: Jogar e Criar

**Estado:** proposta, aguardando revisão independente e aceite do proprietário. Nada implementado. Depende da [ESP-000](000-fundacao.md).

## Objetivo

Definir o piloto de modo que qualquer pessoa consiga decidir, para cada caso, quem pode agir, sobre qual versão e o que cada um vê. Promessa do produto: **inventar uma regra e jogar com os amigos na mesma noite.**

| Documento | O que define |
| --- | --- |
| Esta spec | Recorte, vocabulário, jornadas, jogos, pendências e rastreabilidade |
| [Cenários de Jogar](001-cenarios-jogar.md) | J01 a J13 |
| [Cenários de Criar e transversais](001-cenarios-criar.md) | C01 a C11 e T01 a T05 |
| [ESP-002](002-protocolo-avaliacao.md) | Protocolo de avaliação e registro de decisões |
| [ESP-003](003-jornadas-acessiveis.md) | Percursos e acessibilidade |
| [ESP-004](004-expedicao.md) | Expedição, proposta |
| [Permissões](../aicontext/modulos/permissoes.md) | Matriz M01 a M25, visibilidade e acúmulo de papéis |
| [Criação](../aicontext/modulos/criacao.md) | Modalidades, versões, direitos, revisão e publicação |
| [Mesa](../aicontext/modulos/mesa.md) | Sala, partida, bots, correção, simulação e replay |

## Recorte

- Pessoas de 18 anos ou mais, com acesso fechado. Grupos de 3 a 6 amigos e partidas de 20 a 45 minutos: são alvos, não resultados medidos.
- Aplicativo Windows e navegador no computador. Interface em PT-BR, com textos preparados para tradução.
- Mesa principal em 2D, acessível. A demonstração 3D mostra a mesma partida.
- Editor visual completo sem IA. Assistência opcional, só no desktop.

**Fora do piloto:** Steam, celular, vídeo, rankings, competição pública, monetização, catálogo aberto ao público e execução de código externo.

**Fora desta entrega:** código de produto, schemas, APIs, telas finais, regras completas da expedição, recrutamento e coleta de dados.

## Vocabulário

| Termo | Significado |
| --- | --- |
| Sala | Grupo reunido, com administração e conversa. Continua ao trocar de jogo |
| Convite | Link temporário e revogável para pedir entrada em uma sala |
| Partida | Execução de uma versão fixa de um jogo dentro de uma sala |
| Assento | Lugar na partida, com visão própria e um só controle por vez |
| Rascunho | Trabalho editável do autor |
| Revisão do rascunho | Cada estado salvo, que pode ser comparado e recuperado |
| Versão | Revisão identificada e imutável, com `GameSpec` validado |
| Pacote congelado | Versão submetida, com tudo o que será analisado, sem alteração possível |
| Execução de cenários | Rodar casos com resultados controlados, pelo editor ou SDK |
| Simulação de variação | Cópia descartável do estado público de uma partida, com outro parâmetro |
| Teste | Partida de uma versão ainda não publicada |
| Publicação restrita | Liberação de uma versão para uma audiência definida |
| Catálogo | Lista de versões oferecidas a todos os participantes do piloto |

`GameSpec` está definido na [arquitetura](../aicontext/arquitetura.md).

### Não confundir

| Isto | Não é isto |
| --- | --- |
| Identidade de sessão: apelido, sem cadastro | Conta de autoria: durável e obrigatória para criar |
| Estar na sala | Poder jogar a versão escolhida |
| Administrar a sala | Ver segredos de outro assento |
| Regra permanente: nova versão feita pelo autor | Variação: diferença privada. Correção: compensação única em uma partida |
| Revisão de segurança | Direito de explorar a ideia |
| Validação do `GameSpec` | Permissão para jogar |
| Aprovação de uma versão para um destino | Aprovação da versão seguinte ou de outro destino |

## Três jogos, três finalidades

| Elemento | Finalidade | Entregas |
| --- | --- | --- |
| **Dados: exemplo didático** | Ensinar a criar, alterar, validar, pontuar e rever com regras curtas. Dois participantes, três rodadas | #13, #15 |
| **Expedição: jogo de referência** | Provar a experiência completa: risco, cooperação, blefe, contestação e segredo, com 3 a 6 participantes | #6, #19 |
| **Cartas: modelo reutilizável** | Ponto de partida para compor zonas privadas, editar, exportar e importar. Não é um terceiro jogo completo | #9, #17, #28 |

Os dois participantes do exemplo de dados não mudam o alvo de 3 a 6 da expedição.

### Exemplo de dados

Cada participante rola um dado de seis faces por rodada e soma os resultados. Na terceira rodada, quem **começou a rodada** estritamente atrás e tira seis ganha uma única rolagem extra, somada ao total. Maior total vence; empate é resultado válido. Há destaque de virada quando quem começou a última rodada atrás termina sozinho em primeiro.

| Caso | Placar antes da última rodada (A × B) | Rolagens | Resultado |
| --- | --- | --- | --- |
| E1 | 4 × 9 | A: 6, extra 3; B: 2 | 13 × 11, com virada |
| E2 | 4 × 9 | A: 6, extra 6; B: 2 | 16 × 11, com virada e sem terceira rolagem |
| E3 | 4 × 9 | A: 6, extra 1; B: 2 | 11 × 11, empate sem virada |
| E4 | 7 × 7 | A: 6; B: 5 | 13 × 12, sem bônus nem virada |
| E5 | 4 × 9 | A: 5; B: 6 | 9 × 15: A não tirou seis e B não estava atrás |

Os resultados E1 a E4 vêm do plano aprovado; o texto da regra e E5 são **proposta**, a confirmar no aceite. A ordem das jogadas não muda quem tem direito ao bônus. Resultados controlados só existem em ambiente de teste.

## Jornadas

**Jogar:** entrada → experiência permitida → convite ou sala → admissão → assento → partida → resultado → replay, revanche ou troca de jogo.

**Criar:** conta → escolha da modalidade → modelo ou mesa vazia → edição → validação → teste (Preview) ou submissão → decisão humana → publicação no destino aprovado.

A escolha entre **Preview compartilhado com a equipe** e **Projeto privado** vem antes do primeiro texto ou importação, com o mesmo destaque e sem opção marcada. A promessa da mesma noite vale para o Preview; o Projeto privado espera a revisão, e a interface diz isso antes da escolha.

## Como ler a situação de uma regra

- **Aprovada:** decidida pelo proprietário. O texto que a descreve ainda depende do aceite desta spec.
- **Proposta:** redigida nesta entrega para completar uma regra aprovada; precisa de confirmação.
- **Pendente:** sem decisão. **Não concede permissão** e não pode ser implementada por inferência.

## Decisões pendentes

Todas cabem ao proprietário. P01 a P10 vieram do planejamento; P11 a P15 surgiram ao montar e revisar a matriz.

| ID | O que falta decidir | Até decidir | Resolver antes de |
| --- | --- | --- | --- |
| P01 | Quem inicia uma simulação e quem aprova adotar o parâmetro na revanche | Simulação e adoção indisponíveis | #26 |
| P02 | Prazos de convite e de reserva; ordem de sucessão; se anfitrião precisa de conta; quem conta como conhecido | Toda pessoa espera admissão; administração não muda sozinha | #14 |
| P03 | Substituição de ausente por bot e retorno da pessoa | Bot não assume assento de pessoa | #24 |
| P04 | Efeito da retirada do aceite sobre testes, seleções anteriores e obras iniciadas | Sem nova seleção e sem novo teste | #11, #21 |
| P05 | Mudança explícita de modalidade | Projeto fica na modalidade escolhida | #11 |
| P06 | Quem compõe a audiência restrita, inclusive se o autor entra automaticamente | Publicação restrita indisponível | #22 |
| P07 | Quem suspende uma versão e o efeito em partidas em andamento, histórico e replay | Nenhum papel suspende e nenhuma versão de autor é publicada | #22, #25 |
| P08 | Prova mínima de cada contestação: [proposta](004-expedicao.md#prova-mínima-p08) | Contestação não é implementada | #6 |
| P09 | Retenção e exclusão de fichas, auditoria e evidências: [matriz proposta](../aicontext/modulos/avaliacao.md#retenção-e-exclusão) | Sem dados reais | Coleta real; #8, #33 |
| P10 | Número de revisões independentes para specs de autorização e privacidade | ESP-001 não é aceita | Aceite desta spec |
| P11 | Se um revisor pode decidir sobre projeto próprio | Não pode | #22 |
| P12 | O que vê quem está na sala sem assento | Só a sala, nunca a partida | #14, #25 |
| P13 | Bots em jogos de autores e voto de bot em correções | Bot só na expedição; mesa com bot não aplica correção | #20, #24 |
| P14 | Se a versão de Preview submetida ou reprovada continua testável pelo autor | Ninguém a joga, salvo o teste de revisão; outra versão validada segue testável | #18, #21, #22 |
| P15 | O que a equipe editorial pode abrir em um Preview para selecionar conceitos | Nenhum acesso e nenhuma seleção | #11, #21 |

Mecânicas da expedição: #6; percursos e acessibilidade: #5. #4 entrega só o protocolo sintético: P09 deixa de condicioná-la, continua pendente e bloqueia coleta real, #8 e #33.

## Rastreabilidade

`#N` é a [issue pública](https://github.com/alfredo-petri/board-games-platform/issues) de mesmo número; a ordem e as dependências estão na [#1](https://github.com/alfredo-petri/board-games-platform/issues/1). As decisões têm motivo e alternativa em [decisões](../aicontext/decisoes.md).

| Decisão | Regra | Cenários | Matriz | Evidência esperada na entrega |
| --- | --- | --- | --- | --- |
| Convidado entra sem conta e é admitido | [Mesa](../aicontext/modulos/mesa.md) | J01–J03 | M01–M06 | Teste de acesso com convite válido, vencido e revogado |
| O servidor decide e filtra a visão | [Mesa](../aicontext/modulos/mesa.md) | J04, J05, J08, J11 | M07, M08, M11 | Comparação de respostas, eventos e erros de dois assentos |
| Blefe com prova limitada | [Mesa](../aicontext/modulos/mesa.md) | J06, J07 | M07, M08 | [Partida narrada](004-partida-narrada.md); teste por visão em #19 e #24 |
| Correção unânime e simulação isolada | [Mesa](../aicontext/modulos/mesa.md) | J09, J10 | M09, M10 | Partida original idêntica antes e depois |
| Voz opcional e biblioteca por acesso vigente | [Mesa](../aicontext/modulos/mesa.md) | J12, J13 | M12, M13 | Teste de queda de voz e de acesso revogado |
| Modalidade antes da ideia | [Criação](../aicontext/modulos/criacao.md) | C01, C04, C05, C09 | M14, M16, M17, M24 | Nenhum conteúdo recebido antes da escolha |
| Editor e validação declarativos | [Criação](../aicontext/modulos/criacao.md) | C02, C03, C08, C11 | M15 | Versão antiga intacta; ida e volta do modelo |
| Decisão humana por versão e destino | [Criação](../aicontext/modulos/criacao.md) | C06, C07, C10 | M18–M23 | Decisão ligada ao pacote exato |
| IA sob controle do titular | [Criação](../aicontext/modulos/criacao.md) | T02, T03 | M25 | Fluxo completo com o provedor fora do ar |
| Mesmas regras em todo cliente, com acessibilidade e coleta mínima | [Permissões](../aicontext/modulos/permissoes.md) | T01, T04, T05 | Todas | [Percurso por teclado](003-jornadas-acessiveis.md); mesma negativa em cada canal |
| Avaliação sem identificar | [Avaliação](../aicontext/modulos/avaliacao.md) | T05, [AV01–AV26](002-cenarios-avaliacao.md) | P09 | Classificação independente das fichas sintéticas |

## Critérios de aceite

1. Os seis papéis têm permissões, condições e negativas na matriz.
2. Edição, validação, simulação, teste, publicação restrita e catálogo estão separados, com os dados que atravessam cada [fronteira](../aicontext/arquitetura.md#fronteiras-do-piloto).
3. Os 29 cenários apontam para uma entrega responsável e para a matriz.
4. Uma revisão independente refaz E1 a E5 e os casos de acúmulo de papéis sobre o SHA examinado e chega às mesmas respostas.
5. Nenhuma pendência aparece como permissão.

As metas do piloto (4 de 5 iniciantes criam e alteram uma regra sem ajuda humana; 2 de 3 grupos voltam por conta própria em 14 dias) são hipóteses não medidas, nunca critério de merge.

## Reversão

Antes do merge, fechar o PR. Depois, reverter o merge por PR: documentos, índice e `PACKAGE_FILES` voltam juntos, e a CI confere. Não há dado nem infraestrutura a desfazer. Reavaliar as entregas que já usaram a spec.
