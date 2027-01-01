# ESP-005 — Sessão de exemplo recuperável

**Estado:** aceita para a BGP-7 (#7). Cliente web implementado, sem prova em navegador. API e persistência: só esqueleto e testes em falha.

## Exceção técnica à F2

**Aceita em 2027-01-01** por delegação do proprietário, após duas revisões independentes. Só para a BGP-7, permitir os workspaces de [F2](000-fundacao.md#fatias) antes do aceite da [ESP-001](001-piloto.md) e antecipar a prova desta tela em navegador na `main`. Não aceita a ESP-001, não decide P10 nem altera P01–P15.

## Objetivo e limites

Criar no navegador uma sessão sintética, gravá-la no PostgreSQL e recuperar os mesmos dados depois de fechar a página ou reiniciar a API. Se a confirmação se perder, conferir e permitir nova tentativa sem duplicar.

Vale no mesmo perfil e origem, com armazenamento preservado. Limpar os dados locais rompe o vínculo. Quem copiar a referência pode consultar o exemplo. Sem limite de criação nem expiração, o ensaio é inadequado a ambiente público.

Não há identidade de convidado (#8), concessão na [matriz](../aicontext/modulos/permissoes.md), conta, autenticação, convite, sala, `GameSpec`, WebSocket, Electron, implantação ou coleta real.

## Fronteiras

- `crates/session-core`: domínio, casos de uso e contrato de armazenamento (criar ou devolver a existente; consultar). Adaptador em memória só para teste. A mesma suíte verifica ambos os adaptadores.
- `crates/session-postgres`: adaptador SQLx e migrações. `crates/api`: composição, HTTP em Rust com Axum/Tokio, configuração e saúde. Dependências apontam para dentro; o núcleo desconhece HTTP e SQL.
- `apps/web`: React, TypeScript e Vite. Mesma origem da API, sem CORS.
- [Contrato](../contracts/example-session.openapi.yaml): OpenAPI 3.1 define métodos, campos, limites, cabeçalhos e códigos. Rust e TypeScript leem os mesmos exemplos em `contracts/fixtures/*.json`. Cada arquivo contém nome, pedido e resposta. No pedido, cada valor da lista representa uma ocorrência do cabeçalho; corpo omitido significa zero bytes. Contrato e exemplos entram no pacote técnico da fundação; o código do produto, não.

## Registro

Na rota `/api/v1/example-session`, exigir um único `Example-Session-Reference`: 32 bytes de `crypto.getRandomValues`, em base64url canônico sem preenchimento (43 caracteres). Validar inclusive os bits finais. Ausência, repetição, formato inválido ou corpo não vazio no PUT: 400 antes do banco. Nunca incluir a referência em URL, log, resposta, indicador ou mensagem. Toda resposta, inclusive erro e saúde, leva `Cache-Control: no-store`. Erro público: JSON só com `code`; texto no cliente. Para rota ou método inexistente, consultar `x-fallback-responses` no contrato.

`PUT` sem corpo. O servidor gera UUID v4, nome fictício da lista fixa com número, estado fictício (cor do peão e casa), versão 1 e instante UTC truncado a milissegundos antes de gravar. Persistir o estado em JSONB, o instante em `timestamptz(3)` e, da referência, somente SHA-256 dos bytes **decodificados**, com 32 bytes, obrigatório e único. Serializar o registro persistido em ambas as operações, com instante RFC 3339, três casas e `Z`.

Executar `INSERT … ON CONFLICT DO NOTHING RETURNING …` atômico, sem indicar alvo: quem garante a criação única é a restrição do banco, e retirá-la precisa aparecer como duplicação (S20). A API nunca abre transação explícita: a instrução se confirma sozinha, sem deixar transação ociosa nem trava se a conexão cair. Se inseriu, responder 201 só depois da confirmação. Sem linha retornada, ler pelo resumo em **outra instrução** e responder 200, sem atualizar. Em `READ COMMITTED`, o índice único espera a transação concorrente: se ela abortar, a inserção pode prosseguir; se confirmar, a linha pode estar fora da visão inicial. A instrução seguinte ganha nova visão e a encontra. Não há exclusão. Se mesmo assim faltar o registro, como numa colisão de `id` com outra sessão, o contrato de armazenamento devolve “não confirmada” (503): nunca informa criação nem devolve a sessão alheia; a repetição gera outro `id`. `GET` só lê: 200 ou 404 no instante da consulta.

## Operação

Validar toda a configuração de ambiente antes de abrir porta. Padrões só para variáveis ausentes; números inteiros decimais, limites inclusivos. Erro encerra o processo e cita variável e regra, nunca valor.

| Variável | Regra | Padrão |
| --- | --- | --- |
| `DATABASE_URL` | URL absoluta `postgres` ou `postgresql` aceita pelo SQLx, com host e banco | Obrigatória, sem padrão |
| `HOST` | Endereço IP literal de escuta | 127.0.0.1 |
| `PORT` | 1–65535 | 3000 |
| `LOG_LEVEL` | `error`, `warn` ou `info`; nenhum nível libera dado proibido | `info` |
| `DB_MAX_CONNECTIONS` | 1–16 | 4 |
| `DB_ACQUIRE_TIMEOUT_MS` | 100–2000 | 500 |
| `DB_STATEMENT_TIMEOUT_MS` | 100–3000 | 1000 |
| `REQUEST_TIMEOUT_MS` | 500–5000 | 4000 |

Cada prazo do banco deve ser menor que o da requisição. Este é absoluto: cobre aquisição, prontidão, instruções e confirmação somadas, e prevalece mesmo que reste prazo individual. Cada instrução, inclusive à espera de trava, tem `statement_timeout` por conexão no PostgreSQL. O PUT roda em tarefa própria: prazo vencido ou cliente desconectado encerra a espera, não a gravação. A tarefa tem teto absoluto de `REQUEST_TIMEOUT_MS` + `DB_STATEMENT_TIMEOUT_MS` desde o início do pedido, inclusive se o banco deixar de responder; ao vencê-lo, termina como não confirmada. GET e prontidão terminam no prazo da requisição. Quem é interrompido com instrução em curso descarta a conexão, sem devolvê-la ao conjunto. Prazo esgotado, banco indisponível ou gravação sem confirmação: 503. Erro interno inesperado: 500.

Somente o comando explícito `migrate` aplica migrações versionadas, cada uma em transação. Ele usa só `DATABASE_URL` e `LOG_LEVEL`, sem os prazos da API, e termina com código diferente de zero em falha. Repetir preserva dados. A API inicia sem conectar, nunca migra e volta a conectar sob demanda. `GET /health/live`: 200 sem consultar o banco. `GET /health/ready`: 200 só com conexão e correspondência exata entre versões e checksums aplicados com sucesso e os embutidos. Banco inacessível, histórico ausente, incompleto, alterado ou desconhecido: 503; bloquear operações de sessão válidas com 503 até normalizar.

Diagnóstico interno de falhas limitado a `configuration`, `request`, `connection`, `statement`, `deadline`, `migration`, `unconfirmed`, `internal`. Só configuração acrescenta variável e regra. Nem rastreamento automático inclui referência, resumo, ID, nome, SQL, mensagem do driver ou endereço.

## Cliente

Ao abrir, apenas ler o IndexedDB. Sem referência, nenhuma requisição à API nem geração até **Criar sessão de exemplo**. Com referência, somente GET. Ao criar, ler e, se faltar, gerar e guardar sob chave única em **uma transação de leitura e escrita**, sem esperar nada alheio ao IndexedDB dentro dela. Só enviar PUT após a conclusão da transação. Duas abas serializam esse acesso: ambas usam a mesma referência; quem chegar primeiro ao registro recebe 201, a outra recebe 200 e vê os mesmos dados. Uma aba ociosa não muda de tela.

Repetições reutilizam a referência original; conferir a mesma chave antes de reenviar. Se divergir, sumir durante repetição, for inválida ou o armazenamento estiver indisponível, avisar sem enviar nem substituir.

Cada pedido HTTP tem 6 segundos até terminar a leitura; cancelar ao vencer e ignorar retornos tardios. Validar status, cabeçalhos e corpo, inclusive calendário de `createdAt`. No PUT, qualquer 5xx, tempo esgotado, resposta inválida ou falha de rede significa **não confirmado**: fazer um GET. Só `404 session_not_found` permite oferecer criação após consulta. A gravação anterior ainda pode terminar; por isso `missing` fala só da consulta feita e substitui, neste percurso, o texto de `action.not_recorded` do [guia](../aicontext/modulos/acessibilidade.md#retorno-das-ações).

### Textos

Identificadores estáveis com prefixo `example.`. Título inicial `title`: “Sessão de exemplo”. Botões `create`: **Criar sessão de exemplo**; `retry`: **Tentar novamente**; `check`: **Conferir de novo**; `continue`: **Continuar**; `reload`: **Reabrir página**.

| Identificador | Texto |
| --- | --- |
| `opening` | Abrindo a sessão de exemplo… |
| `loading` | Buscando a sessão de exemplo… |
| `creating` | Criando a sessão… |
| `confirmed` | A sessão foi registrada. |
| `interrupted` | Não foi possível confirmar a gravação. Vamos conferir. |
| `checking` | Conferindo a sessão… |
| `missing` | Nesta consulta, a sessão ainda não estava registrada. Você pode tentar novamente: o pedido será o mesmo e não criará uma segunda sessão. |
| `unknown` | Ainda não foi possível conferir a sessão. |
| `unavailable` | Não foi possível consultar a sessão. |
| `storage` | Não foi possível usar os dados deste navegador. Verifique o armazenamento e reabra a página. |
| `refused` | O pedido de criação é inválido. Reabra a página para conferir se há uma sessão. |
| `recovered` | Sua sessão foi recuperada. |
| `details` | {name}. Peão {color} na casa {square}. |

`color.blue`: “azul”; `color.green`: “verde”; `color.red`: “vermelho”.

### Estados e foco

Aplicar [acessibilidade](../aicontext/modulos/acessibilidade.md). **Ativar** = `Tab` até o botão se necessário, `Enter` ou `Espaço`. B é o mesmo botão, mesmo quando muda de rótulo; T é o título. Avisos persistem abaixo de T, anunciados sem mover foco. “Atual” preserva a posição escolhida, inclusive ao chegar resposta. Enquanto pendente, B permanece focável e indisponível; ativar repete o aviso, sem novo envio. Os códigos na tabela pressupõem respostas válidas; “demais” inclui interrupção e resposta inválida.

| Estado | Aparece | Tecla | Foco inicial → final | Próximo passo |
| --- | --- | --- | --- | --- |
| Abrir | `opening` | Esperar leitura local | T → T | Sem chave: inicial; com chave: buscar; erro: local |
| Inicial | `create` | Ativar | T → B | Criar |
| Buscar | `loading` | Esperar GET | T → T | 200: recuperada; 404: ausente; demais: indisponível |
| Indisponível | `unavailable`, `check` | Ativar | T → B | Reconferir |
| Ausente | `missing`, `retry` | Ativar | Atual → B | Criar com a mesma referência |
| Criar | `creating`, B pendente | Esperar transação e PUT | B → atual | Erro local: local; 201/200: confirmada; 400: recusada; demais: conferir |
| Conferir | `interrupted`, B pendente | Esperar GET | Atual → atual | 200: registrada; 404: ausente; demais: incerta |
| Incerta | `unknown`, `check` | Ativar | Atual → B | Reconferir |
| Reconferir | `checking`, B pendente | Esperar GET | B → atual | 200: registrada; 404: ausente; demais: incerta |
| Registrada | `confirmed`, `continue` | Ativar | Atual → B → novo T | Recuperada |
| Local ou recusada | `storage` ou `refused`, `reload` | Ativar | Atual → B → T | Abrir |
| Confirmada | T `confirmed`, `details` | Nenhuma | Atual → novo T | Ler; fim |
| Recuperada | `recovered`, `details` | Nenhuma | T → T | Ler; fim |

Na abertura automática, `recovered` é aviso sob o título inicial. Após **Continuar**, é o título da nova tela. Só o sucesso direto do PUT troca a tela de criação sem esse botão, como resultado da ação da pessoa. A tela final mostra o nome e a posição do peão por escrito, sem depender da cor. Nenhuma aba recebe eventos da outra.

## Aceite e evidência

Exigir [S01–S20](005-cenarios-sessao.md), revisão independente e provas por SHA. Para cada comportamento, registrar cenário, teste, SHA vermelho e motivo esperado, depois SHA verde e resultado do mesmo teste. Falha de montagem não prova a regra. Para reproduzir a contraprova, retirar só a mudança de comportamento em cópia descartável, mantendo o teste; exigir a mesma falha e restaurar o verde. Registrar a mutação de S20. No PR, discriminar as provas pendentes da `main`; fechar o aceite técnico só após conferi-las.

Por SHA e camada, registrar apenas totais sintéticos:

- Recuperações idênticas / tentativas de recuperar registro conhecido; separar lacunas. Denominador zero: indefinido.
- Por PUT, confirmadas (200/201), não confirmadas (interrupção) e recusadas (400). Das interrompidas, discriminar encontrada, ainda ausente ou inconclusiva ao fim da conferência.
- Duplicações, divergências de contrato, exposições indevidas, violações de acessibilidade e perdas de foco ou contexto: zero. Informar contratos e percursos aprovados/conferidos/previstos, lacunas e motivos. Interromper diante de exposição.

Uso real: nenhuma observação. Não inferir usabilidade nem retorno ([avaliação](../aicontext/modulos/avaliacao.md)).

## Reversão

Antes do merge, fechar o PR. Depois, reverter por PR os componentes afetados, contrato, documentação, índice e pacote juntos. Conferir árvore anterior e CI. Reverter código não desfaz migrações: descartar só a base sintética isolada do ensaio e os dados locais correspondentes; repetir em base limpa.
