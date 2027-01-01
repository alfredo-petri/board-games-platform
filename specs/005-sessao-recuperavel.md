# ESP-005 — Sessão de exemplo recuperável

**Estado:** aceita para BGP-7 (#7). Cliente web implementado, salvo prazo do IndexedDB; sem prova em navegador. API e persistência: só esqueleto e testes em falha.

## Exceção técnica à F2

**Aceita em 2027-01-01** por delegação do proprietário. Só para a BGP-7, permitir os workspaces de [F2](000-fundacao.md#fatias) antes do aceite da [ESP-001](001-piloto.md) e antecipar a prova desta tela em navegador na `main`. Mudança nesta spec exige duas revisões independentes, sem achado em aberto, antes do código. Não aceita a ESP-001, não decide P10 nem altera P01–P15.

## Objetivo e limites

Criar no navegador uma sessão sintética, gravá-la no PostgreSQL e recuperar dados idênticos após fechar a página ou reiniciar a API. Sem confirmação, conferir e permitir repetição sem duplicar.

Exige mesmo perfil e origem, com armazenamento preservado: limpar dados locais rompe o vínculo. A referência copiada permite consulta. Sem limite de criação nem expiração, o ensaio é inadequado a ambiente público.

Não há identidade de convidado (#8), concessão na [matriz](../aicontext/modulos/permissoes.md), conta, autenticação, convite, sala, `GameSpec`, WebSocket, Electron, implantação ou coleta real.

## Fronteiras

- `crates/session-core`: domínio, casos de uso, contrato de armazenamento (criar ou devolver a existente; consultar), suíte comum aos adaptadores e adaptador em memória só para testes.
- `crates/session-postgres`: adaptador SQLx e migrações. `crates/api`: composição, HTTP em Rust com Axum/Tokio, configuração e saúde. Dependências apontam para dentro; o núcleo desconhece HTTP e SQL.
- `apps/web`: React, TypeScript e Vite. Mesma origem da API, sem CORS.
- [OpenAPI 3.1](../contracts/example-session.openapi.yaml): métodos, campos, limites, cabeçalhos e códigos. Rust e TypeScript compartilham `contracts/fixtures/*.json` (nome, pedido e resposta por arquivo). No pedido, cada item da lista representa uma ocorrência do cabeçalho; corpo omitido significa zero bytes. O pacote técnico da fundação inclui contrato e exemplos, não código do produto.

## Registro

`/api/v1/example-session` exige um único `Example-Session-Reference`: 32 bytes de `crypto.getRandomValues` em base64url canônico sem preenchimento (43 caracteres). Validar antes do banco e de esperar o corpo: ausência, repetição ou formato inválido, inclusive bits finais, dão 400 imediato. Nunca incluir a referência em URL, log, resposta, indicador ou mensagem. Toda resposta, inclusive erro e saúde, leva `Cache-Control: no-store`. Erro público: JSON só com `code`; texto no cliente. Rota ou método inexistente: `x-fallback-responses`.

`PUT` sem corpo: primeiro byte dá 400 imediato; sem byte nem fim, 503 no prazo absoluto da requisição, diagnóstico `deadline`. Só chamar o armazenamento ou iniciar gravação após receber o fim do corpo vazio; desconexão anterior impede ambos.

O servidor gera UUID v4, nome fictício da lista fixa com número, estado fictício (cor do peão e casa) em JSONB, versão 1 e instante UTC truncado a milissegundos antes de gravar em `timestamptz(3)`. Da referência, persistir só SHA-256 dos bytes **decodificados** (32 bytes, obrigatório, único). PUT e GET serializam o registro persistido (RFC 3339, três casas e `Z`).

`INSERT … ON CONFLICT DO NOTHING RETURNING …` atômico, sem alvo: retirar a restrição de unicidade deve duplicar a sessão (S20). Na API, confirmação automática, nunca transação explícita: sem transação ociosa nem trava se cair a conexão com o banco. Inserção: 201 só após confirmação. Sem linha retornada, ler pelo resumo em **outra instrução**: 200 sem atualizar.

Em `READ COMMITTED`, o índice único espera a transação concorrente. Se abortada, a inserção pode prosseguir; se confirmada, a instrução seguinte vê a linha mesmo que inicialmente invisível. Não há exclusão. Se faltar o registro (ex.: colisão de `id` entre sessões), o armazenamento devolve “não confirmada” (503), nunca criação ou sessão alheia; repetir gera outro `id`. `GET` só lê: 200 ou 404 no instante consultado.

## Operação

Validar toda a configuração de ambiente antes de escutar. Padrões só para variáveis ausentes; inteiros decimais, limites inclusivos. Erro encerra o processo citando variável e regra, nunca valor.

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

Cada prazo do banco deve ser menor que `REQUEST_TIMEOUT_MS`. Esse prazo absoluto prevalece sobre saldos individuais e cobre corpo, aquisição, prontidão, instruções e confirmação somados. No PostgreSQL, `statement_timeout` por conexão limita cada instrução, inclusive espera por trava. GET e prontidão terminam no prazo da requisição. Interrupção durante instrução descarta a conexão, sem reutilização.

Iniciada a tarefa própria de gravação do PUT, vencimento ou desconexão encerra só a espera. Mesmo sem resposta do banco, a tarefa termina como não confirmada ao atingir `REQUEST_TIMEOUT_MS` + `DB_STATEMENT_TIMEOUT_MS` desde o início do pedido. Prazo esgotado, banco indisponível ou gravação sem confirmação: 503. Erro interno inesperado: 500 só nas operações de sessão.

Só `migrate` explícito aplica migrações versionadas, uma transação por migração. Usa apenas `DATABASE_URL` e `LOG_LEVEL`, sem prazos da API. Falha: saída diferente de zero. Repetir preserva dados. A API inicia desconectada, nunca migra e reconecta sob demanda.

`GET /health/live`: sempre 200 sem consultar o banco. `GET /health/ready`: 200 só com conexão e correspondência exata entre versões e checksums aplicados com sucesso e os embutidos. Banco inacessível ou histórico ausente, incompleto, alterado ou desconhecido: 503 também nas operações válidas de sessão até normalizar. Erro interno na prontidão, inclusive pânico: 503 `service_unavailable`, nunca 500; diagnóstico `internal`.

Diagnóstico interno de falhas limitado a `configuration`, `request`, `connection`, `statement`, `deadline`, `migration`, `unconfirmed`, `internal`. Só configuração acrescenta variável e regra. Nem rastreamento automático inclui referência, resumo, ID, nome, SQL, mensagem do driver ou endereço.

## Cliente

Ao abrir, só ler o IndexedDB. Sem referência, nada gerar nem enviar até **Criar sessão de exemplo**; com referência válida, só GET. Ao criar, ler e, se faltar, gerar e guardar sob chave única em **uma transação de leitura e escrita**, sem esperas externas ao IndexedDB. PUT só após conclusão. Duas abas serializam o acesso e compartilham a referência: primeira a registrar recebe 201, outra 200, dados idênticos. Aba ociosa não muda de tela.

Antes de repetir, reler a chave e reutilizar a referência original. Divergência, desaparecimento na repetição, valor inválido ou armazenamento indisponível: Local, sem envio nem substituição.

Cada operação IndexedDB tem **6 segundos absolutos**, independentes do HTTP, da chamada de abertura ao fim da transação, sem reinício entre abertura, bloqueio, leitura, escrita e confirmação. Conclusão observada com 6 s ou mais, em relógio monotônico, é vencimento em qualquer ordem dos eventos. Ao vencer: Local, sem HTTP; nunca apagar nem substituir referência existente. Abortar transação ainda ativa e fechar a conexão. Se a abertura terminar depois, fechar a conexão recebida sem usá-la. Mesmo criado tardiamente, o banco deve ter o repositório da chave.

Cada operação termina uma vez. Ignorar eventos tardios: nenhuma mudança de tela ou foco, nenhum pedido. Escrita em confirmação pode ter persistido; nada afirmar. Ao reabrir, reler a chave.

Cada pedido HTTP tem 6 segundos até concluir a leitura; ao vencer, cancelar e ignorar retornos tardios. Validar status, cabeçalhos, corpo e calendário de `createdAt`. PUT com 5xx, prazo esgotado, resposta inválida ou falha de rede: **não confirmado**, fazer GET. Só `404 session_not_found` permite oferecer criação após consulta. Como a gravação pode terminar depois, `missing` descreve apenas essa consulta e substitui aqui `action.not_recorded` do [guia](../aicontext/modulos/acessibilidade.md#retorno-das-ações).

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

Aplicar [acessibilidade](../aicontext/modulos/acessibilidade.md). **Ativar**: `Tab` se necessário, `Enter` ou `Espaço`. T: título; B: mesmo botão apesar da troca de rótulo. Avisos persistem abaixo de T, anunciados sem mover foco. “Atual” preserva a posição escolhida mesmo ao receber resposta. B pendente continua focável e indisponível; ativar repete o aviso sem reenviar. Códigos pressupõem respostas válidas; “demais” inclui interrupção e resposta inválida.

| Estado | Aparece | Tecla | Foco inicial → final | Próximo passo |
| --- | --- | --- | --- | --- |
| Abrir | `opening` | Esperar leitura local | T → T | Chave ausente: inicial; válida: buscar; erro ou vencimento: local |
| Inicial | `create` | Ativar | T → B | Criar |
| Buscar | `loading` | Esperar GET | T → T | 200: recuperada; 404: ausente; demais: indisponível |
| Indisponível | `unavailable`, `check` | Ativar | T → B | Reconferir |
| Ausente | `missing`, `retry` | Ativar | Atual → B | Criar com a mesma referência |
| Criar | `creating`, B pendente | Esperar transação e PUT | B → atual | IndexedDB: erro ou vencimento, local; PUT 201/200: confirmada; 400: recusada; demais: conferir |
| Conferir | `interrupted`, B pendente | Esperar GET | Atual → atual | 200: registrada; 404: ausente; demais: incerta |
| Incerta | `unknown`, `check` | Ativar | Atual → B | Reconferir |
| Reconferir | `checking`, B pendente | Esperar GET | B → atual | 200: registrada; 404: ausente; demais: incerta |
| Registrada | `confirmed`, `continue` | Ativar | Atual → B → novo T | Recuperada |
| Local ou recusada | `storage` ou `refused`, `reload` | Ativar | Atual → B → T | Abrir |
| Confirmada | T `confirmed`, `details` | Nenhuma | Atual → novo T | Ler; fim |
| Recuperada | `recovered`, `details` | Nenhuma | T → T | Ler; fim |

`recovered`: aviso sob o título inicial na abertura automática; novo título após **Continuar**. Só o sucesso direto do PUT troca a tela de criação sem esse botão, por ação própria. Tela final: nome e posição do peão por escrito, independentes da cor. Abas não trocam eventos.

## Aceite e evidência

Exigir [S01–S20](005-cenarios-sessao.md) e duas revisões independentes do SHA final. Por comportamento, registrar cenário, teste, SHA vermelho com motivo esperado, depois SHA verde com resultado do mesmo teste. Falha de montagem não prova a regra. Em cópia descartável, retirar só a mudança de comportamento, manter o teste, reproduzir a falha e restaurar o verde. Registrar mutação S20. Listar no PR provas pendentes da `main`; aceite técnico só após conferência.

Por SHA e camada, registrar apenas totais sintéticos:

- Recuperações idênticas / tentativas de recuperar registro conhecido; separar lacunas. Denominador zero: indefinido.
- Por PUT, confirmadas (200/201), não confirmadas (interrupção) e recusadas (400). Das interrompidas, discriminar encontrada, ainda ausente ou inconclusiva ao fim da conferência.
- Duplicações, divergências de contrato, exposições indevidas, violações de acessibilidade e perdas de foco ou contexto: zero. Informar contratos e percursos aprovados/conferidos/previstos, lacunas e motivos. Interromper diante de exposição.

Uso real: nenhuma observação. Não inferir usabilidade nem retorno ([avaliação](../aicontext/modulos/avaliacao.md)).

## Reversão

Antes do merge, fechar o PR. Depois, reverter juntos por PR componentes afetados, contrato, documentação, índice e pacote. Conferir árvore anterior e CI. Migrações persistem: descartar só a base sintética isolada e respectivos dados locais; repetir em base limpa.
