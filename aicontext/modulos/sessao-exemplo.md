# Sessão de exemplo

Consulte ao trabalhar na integração entre navegador, API e banco da BGP-7. **Situação:** a da [ESP-005](../../specs/005-sessao-recuperavel.md).

## Orientação

A spec delimita o ensaio sintético, indica o contrato e define a recuperação. Para identidade de convidado e acesso ao piloto, consulte a [ESP-001](../../specs/001-piloto.md) e as [permissões](permissoes.md).

| Onde | O que contém |
| --- | --- |
| `contracts/` | Contrato HTTP e exemplos lidos pelos testes de Rust e TypeScript |
| `apps/web/src` | `reference.ts` (IndexedDB), `api.ts` (HTTP), `controller.ts` (estados), `view.ts` e `texts.ts` (tela e textos) |
| `crates/session-core` | Domínio, casos de uso, contrato de armazenamento e suíte comum |
| `crates/session-postgres` | Adaptador PostgreSQL, barreira e bancos descartáveis de teste |
| `crates/api` | Comandos `serve` e `migrate`, configuração, rotas, respostas e diagnóstico |
| `apps/web/e2e` | Testes no navegador com API e banco reais |

### Ao alterar

- **Conexão interrompida** é fechada, nunca devolvida ao conjunto: o SQLx esperaria sem limite por um servidor calado.
- **Diagnóstico** recebe só a categoria. `Session` e `Creation` têm `Debug` com `id` e nome para os testes: não os registre.
- **Pânico** não mostra a mensagem: o processo a troca por `internal`.
- **Uma linha por falha:** se o prazo do PUT vence, quem registra o fim é a tarefa de gravação.
- **Comando inválido ou porta indisponível** saem como `configuration`, sem o valor.

## Limites

- Sem TLS entre API e banco: `sslmode=require` é recusado, e o padrão segue sem criptografia. Serve só para banco na mesma máquina ou rede isolada.
- Pedido HTTP malformado ou com cabeçalhos grandes demais é respondido pelo servidor HTTP, sem `no-store` nem o formato do contrato.
- Sem limite de criação nem expiração, conforme a spec.
- O armazenamento simulado dos testes não reproduz gravação em disco, aba suspensa nem transação já em confirmação.

## Como verificar

Siga os [cenários S01 a S20](../../specs/005-cenarios-sessao.md) e compare mensagens, foco e próximos passos com a [tabela de estados](../../specs/005-sessao-recuperavel.md#estados-e-foco).
