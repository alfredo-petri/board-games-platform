# ESP-006 — Identidade, direitos e dados do piloto

**Estado:** parte 8A (#8) aprovada em duas revisões independentes, sem achado em aberto, e implementada; prova em navegador só após o merge. As partes 8B e 8C estão só delimitadas: cada uma detalha a própria spec antes do código. Depende da [ESP-001](001-piloto.md).

| Documento | O que define |
| --- | --- |
| Esta spec | Regras, segurança, operação e divisão em partes |
| [Tela da visita](006-tela-visita.md) | Estados, textos, teclado e foco |
| [Cenários](006-cenarios-identidade.md) | I01 a I24 e onde provar |
| [Contrato HTTP](../contracts/identity.openapi.yaml) | Métodos, campos, limites, cabeçalhos e códigos |
| [Privacidade](../aicontext/modulos/privacidade.md) | Mapa de dados, direitos e pendências, como proposta |

## Partes

| Parte | Entrega | Situação |
| --- | --- | --- |
| **8A Visita** | Convite de acesso, visita sem conta, autorização, expiração, revogação, corrigir apelido, sair e apagar | Detalhada aqui |
| **8B Conta** (BGP-38) | Entrada na conta, recuperação e projeto de ensaio só do dono | Delimitada |
| **8C Revisor e direitos** (BGP-39) | Pacotes atribuídos, consulta, exclusão da conta, retirada de autorização e canal | Delimitada |

A #8 só termina após a 8C.

**Fora da 8A:** conta, passkey, sala, convite de sala (#14), modalidade e aceite (#11), pacote (#18), publicação (#22), limite de tentativas, TLS, implantação e **qualquer dado real**.

## Vocabulário

| Termo | Significado |
| --- | --- |
| Convite de acesso | Link de uso único para entrar no piloto. Não é o convite de sala da #14 |
| Visita | Identidade de sessão de um convidado: apelido e prazo. Não é conta |
| Token | Segredo que prova a visita. Só o navegador o guarda |
| Tentativa | Segredo que o navegador sorteia ao enviar o formulário, para repetir o mesmo pedido |

Segredos têm 32 bytes, em base64url canônico sem preenchimento (43 caracteres).

## Trava

- Sem `IDENTITY_MODE=synthetic`, as rotas de identidade respondem como caminho inexistente e `access issue` se recusa a emitir. Outro valor impede a API de iniciar.
- O modo não torna um dado fictício: quem emite convites só os entrega para ensaio, e a tela pede apelido inventado. L01, L08 e P09 continuam pendentes e **impedem pessoas reais**.

## Convite

1. Só o comando `access issue` emite. O banco guarda identificador, SHA-256 do segredo, prazo e as marcas de usado e revogado.
2. O link é `/entrar#<segredo>`. O fragmento não é enviado ao servidor pelo navegador, portanto não chega a log de acesso nem a cabeçalho de origem. A tela o envia só no corpo do pedido e o retira do endereço quando a visita existe.
3. Vale uma vez, até o prazo. No instante do vencimento já não vale.
4. Usar o convite e criar a visita são uma única operação: ou as duas acontecem, ou nenhuma. Duas pessoas com o mesmo link resultam em uma visita.
5. Desconhecido, usado e revogado recebem a mesma resposta, `invite_invalid`. Só o vencido e ainda não usado recebe `invite_expired`, como em [JG01](003-roteiro-jogar.md#jg01--abrir-o-convite).

## Visita

1. Apelido: sem espaços nas pontas, de 1 a 30 caracteres Unicode, sem caractere de controle, invisível ou de direção de texto (lista no contrato). O servidor recusa, nunca ajusta. Não é único e não identifica a pessoa.
2. Entrar cria a visita com prazo absoluto, contado da entrada. Uso não a prolonga.
3. Navegador com visita ativa não troca de identidade: outro convite vigente recebe 409 `visit_active` e continua sem uso. É preciso sair antes. O convite é conferido primeiro: inválido ou vencido recebe a própria resposta, mesmo com visita ativa.
4. **Repetição.** O pedido com o mesmo convite e a mesma tentativa devolve a mesma visita e o mesmo token enquanto ela estiver ativa, mesmo depois do prazo do convite. O apelido enviado na repetição é ignorado. Com outra tentativa, o convite está usado.
5. **Token.** É o SHA-256 de `visit-token-v1`, 32 bytes sorteados pelo servidor e a tentativa, nessa ordem. O banco guarda os bytes sorteados e os resumos do token e da tentativa. Assim:
   - a repetição, mesmo tardia ou simultânea, não invalida o token já entregue;
   - o banco sozinho não permite refazer o token, porque falta a tentativa;
   - a página sozinha também não, porque faltam os bytes do servidor.
6. **Corrigir** troca só o apelido. **Sair e apagar** elimina a linha da visita: apelido, resumos e prazo. Sem conta não há como voltar, então guardar os dados depois de sair não teria finalidade.
7. Retornar por outro navegador sem o token não recupera a visita (L07).

### Cookie

`__Host-visit`, com `Path=/`, `Max-Age` até o prazo, `HttpOnly`, `Secure` e `SameSite=Strict`, sem `Domain`. Sair o remove. O navegador só o aceita em HTTPS ou em endereço local.

Cookie ausente, repetido, malformado, desconhecido, vencido, revogado ou de visita apagada recebe a **mesma** resposta: 401 `session_required`. Ela não apaga o cookie, para que uma resposta atrasada não derrube uma visita nova.

### Mesma origem

Toda escrita exige um único `Sec-Fetch-Site: same-origin`, que o navegador envia e a página não altera. Ausente, repetido ou diferente: 403 `cross_origin`, antes de ler o corpo ou o cookie. Comparar `Origin` com `Host` foi descartado, porque um intermediário costuma trocar `Host`. Navegador que não envia o cabeçalho é recusado.

### Ordem da decisão

Caminho e método → mesma origem → presença e forma do cookie → corpo → banco. O corpo é JSON de até 1.024 bytes, com exatamente os campos do contrato. A entrada não exige cookie. O prazo absoluto da requisição, da [ESP-005](005-sessao-recuperavel.md#operação), cobre tudo.

## Autorização

`authorize(pessoa, ação)` é função pura do domínio. Nega por padrão: ação nova só compila depois de receber decisão explícita. Na 8A a única pessoa é a visita.

| Ação | Matriz | Visita | Resposta |
| --- | --- | --- | --- |
| Criar projeto | M14 | Não | 403 `account_required` |
| Abrir ou editar projeto | M15 | Não | 404 `content_not_found`, igual a inexistente |
| Examinar pacote | M19 | Não | 404 `content_not_found`, igual a inexistente |

- A pessoa vem sempre do token conferido naquele pedido, nunca de campo enviado. Nenhuma rota recebe identificador de visita: não há como pedir a de outra pessoa.
- `POST /api/v1/trial-projects` existe na 8A só para provar M14: com visita ativa, 403; sem ela, 401. Não lê o corpo e não cria nada. Projeto e pacote ainda não têm rota; M15 e M19 são provados no domínio.
- Entrar no piloto não admite em sala: M01 e M02 continuam com a #14.

## Concorrência

| Disputa | Resultado |
| --- | --- |
| Dois usos do mesmo convite | Um cria; o outro espera a confirmação e recebe `invite_invalid` |
| Duas repetições da mesma tentativa | A mesma visita e o mesmo token |
| Revogar durante a entrada | Se a entrada confirmar antes, a visita nasce e é revogada em seguida; se depois, não nasce |
| Revogar durante a correção ou a saída | A operação que esperou a revogação é negada e não grava nem apaga |
| Duas abas, sem cookie, com convites diferentes | Duas visitas; o navegador fica com o último cookie e a outra vence no prazo |

Na API, cada escrita é uma instrução única, sem transação explícita. Só o comando de revogação usa transação: primeiro marca o convite e, em **outra** instrução, a visita, para enxergar a que foi confirmada durante a espera. O instante usado é lido antes de chegar ao banco; a espera por trava é limitada pelos prazos da ESP-005.

## Falhas

- Prazo esgotado, banco indisponível ou esquema divergente: 503. Conexão perdida durante a escrita: 503, sem afirmar se gravou. Erro inesperado: 500.
- O pedido interrompido fecha a conexão com o banco. Como a instrução é única, ou ela valeu inteira, ou não valeu.
- O navegador confere com GET antes de oferecer nova tentativa.
- Diagnóstico: as categorias da ESP-005 e `access`, para toda recusa 401, 403, 409 e de convite. Nenhum nível registra apelido, convite, tentativa, token, cookie, resumo, identificador ou endereço.

## Operação

| Comando | Efeito | Variáveis além de `DATABASE_URL` e `LOG_LEVEL` |
| --- | --- | --- |
| `access issue` | Emite um convite e escreve na saída padrão, uma única vez, `id=` e `path=` | `IDENTITY_MODE=synthetic`, `INVITE_TTL_MINUTES` |
| `access revoke <id>` | Revoga o convite e a visita que nasceu dele. Repetir é inofensivo; `id` desconhecido é erro | — |
| `access purge` | Apaga visitas vencidas ou revogadas e convites vencidos, usados ou revogados que não tenham visita. Escreve só as quantidades | — |

- Revogar e expurgar funcionam com a trava fechada, para permitir o encerramento.
- Revogar nega o acesso na consulta seguinte, mas não apaga. Os dados saem no próximo expurgo, que nesta entrega é manual. Periodicidade: P09 e #12.
- Quem opera precisa do banco. Não há tela administrativa.

| Variável | Regra | Padrão |
| --- | --- | --- |
| `IDENTITY_MODE` | Ausente ou `synthetic` | Ausente: trava fechada |
| `VISIT_TTL_MINUTES` | 1 a 1440, obrigatória em `serve` com a trava aberta | Sem padrão |
| `INVITE_TTL_MINUTES` | 1 a 10080, obrigatória em `access issue` | Sem padrão |

Os limites só evitam erro de digitação: **não são os prazos do piloto**, que dependem de P09.

## Fronteiras

- `crates/identity-core`: domínio, autorização, contratos de armazenamento e suíte comum. Usa de `session-core` só os tipos de falha e a fonte de relógio e sorteio.
- `crates/session-postgres`: módulo `identity`, porque a prontidão exige um único histórico de migrações. Migração `0002`.
- `crates/api`: rotas, comandos, configuração e cookie.
- `apps/web/src/identity`: tela em `/entrar`. A sessão de exemplo continua em `/`, sem mudança.

## Parte 8B: o que já está decidido

- Entrada por **passkey**, com códigos de recuperação de uso único. O contrato `AccountLogin` recebe a prova e devolve método e identificador, guardados fora da conta; um segundo adaptador, de teste, passa pela mesma suíte.
- Entrar na conta encerra a visita e troca o token, sem fundir identidades.
- Projeto de ensaio com conteúdo fictício gerado pelo servidor: nenhum texto do autor antes da #11. Projeto alheio e inexistente recebem o mesmo 404.

## Parte 8C: o que já está decidido

- O revisor é uma conta com pacotes atribuídos. Vê só identificação e situação da análise (RV01), nunca de projeto próprio (M19).
- Retirar autorização editorial não apaga dados, e apagar dados não depende dela.
- Consulta, exclusão da conta e canal de atendimento. P04, P07, P11 e P15 seguem negadas.

## Idade (L01)

O piloto é para maiores de 18 anos, mas **a tela não pergunta nem afirma a idade**. A [Lei 15.211/2025](https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2025/lei/l15211.htm), art. 9º, § 1º, veda a autodeclaração em serviços impróprios, inadequados ou proibidos para menores de 18 anos. Se o piloto se enquadra nesse artigo, ou em outro dever da lei, depende de **parecer jurídico antes de pessoas reais**. Não presumir nenhuma das respostas.

## Aceite da 8A

1. I01 a I24 passam, com a prova vermelha de cada regra e as mutações de autorização detectadas.
2. Duas revisões independentes do SHA final, sem achado em aberto.
3. Por SHA: entradas concluídas / tentativas válidas e acessos indevidos aceitos (meta: 0), contados nos testes. Uso real: nenhuma observação.

## Reversão

Antes do merge, fechar o PR. Depois, fechar a trava interrompe o acesso sem nova versão. Para remover, reverter por PR código, contrato, documentos, índice e pacote. A API anterior recusa o banco com a migração `0002`: recriar a base sintética.
