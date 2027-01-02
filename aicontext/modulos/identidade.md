# Identidade

Consulte ao trabalhar em convite de acesso, visita, sessão, autorização ou nos comandos `access`. **Situação:** parte 8A implementada, só para dados sintéticos e com a trava fechada por padrão. Conta (BGP-38) e revisor (BGP-39) não existem. Regras na [ESP-006](../../specs/006-identidade.md); dados de pessoas em [privacidade](privacidade.md); quem pode o quê em [permissões](permissoes.md).

## Onde está

| Onde | O que contém |
| --- | --- |
| `crates/identity-core` | `authorize`, apelido, segredos e token, casos de uso, contratos `VisitStore` e `InviteStore` e suíte comum |
| `crates/session-postgres/src/identity.rs` | Adaptador PostgreSQL. Fica junto da sessão de exemplo porque a prontidão confere um único histórico de migrações |
| `crates/api/src/identity.rs` | Rotas, cookie, mesma origem e leitura do corpo |
| `crates/api/src/access.rs` | Comandos `access issue`, `revoke` e `purge` |
| `contracts/identity.openapi.yaml` e `contracts/identity/` | Contrato e exemplos lidos por Rust e TypeScript |
| `apps/web/src/identity` | `invite.ts` (endereço), `api.ts` (HTTP), `controller.ts` (estados), `view.ts` e `page.tsx` (tela) |

## Ao alterar

- **Ação nova na matriz:** acrescente a variante em `Action`. O `match` de `authorize` não compila sem a decisão; não use `_`.
- **Pessoa:** vem só do token conferido naquele pedido. Não aceite identificador de visita, conta ou papel em corpo, endereço ou cabeçalho.
- **Recusa:** 401 e 404 têm uma resposta única. Motivo novo não pode mudar corpo, cabeçalho ou status.
- **Escrita:** uma instrução por operação, com a condição de ativo dentro dela. Ler antes e gravar depois abre uma janela para a revogação.
- **Revogar:** convite e visita em duas instruções da mesma transação. Em uma só, a visita confirmada durante a espera não é vista e sobrevive.
- **Rota de escrita nova:** comece por `is_same_origin`.
- **Log:** `refused` e `failed` registram só a categoria. `Secret`, `SecretDigest`, `Seed` e `Nickname` não mostram o conteúdo em `Debug`; `reveal` é usado apenas no cookie e na saída de `access issue`.
- **Apelido:** a lista de caracteres recusados existe no domínio, na tela e no contrato. Mude os três; os testes comparam.

## Como usar em ensaio

```sh
export IDENTITY_MODE=synthetic INVITE_TTL_MINUTES=60 VISIT_TTL_MINUTES=60
cargo run --package api -- access issue        # id= e path=, mostrados uma única vez
cargo run --package api -- access revoke <id>
cargo run --package api -- access purge
```

Os prazos acima são exemplo, não proposta. Junte o `path` ao endereço do cliente. O cookie só é aceito em HTTPS ou em endereço local.

## Limites

- Sem limite de tentativas, TLS no banco ou expurgo automático: impróprio para ambiente público.
- Navegador que não envia `Sec-Fetch-Site` é recusado.
- Duas abas que entram ao mesmo tempo com convites diferentes criam duas visitas; a que perde o cookie dura até o prazo.
- Um expurgo que coincida com a entrada de um convite no instante em que ele vence pode falhar sem apagar nada a mais. Repita o comando.
- `identity-core` usa de `session-core` os tipos de falha e a fonte de relógio e sorteio. Quando a sessão de exemplo sair, mova-os.

## Como verificar

Siga [I01 a I24](../../specs/006-cenarios-identidade.md) e as mutações obrigatórias. A tela tem a própria [tabela de estados](../../specs/006-tela-visita.md#estados).
