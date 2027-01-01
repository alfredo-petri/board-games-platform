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
| `crates/api` | Configuração, rotas, diagnóstico e composição |

## Como verificar

Siga os [cenários S01 a S20](../../specs/005-cenarios-sessao.md) e compare mensagens, foco e próximos passos com a [tabela de estados](../../specs/005-sessao-recuperavel.md#estados-e-foco).
