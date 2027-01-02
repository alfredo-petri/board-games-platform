# Desenvolvimento

Consulte em toda tarefa.

## Fluxo

1. **Spec** com objetivo, exclusões, contratos, cenários e critérios de aceite. Revisada antes do código. Uma spec por fatia que possa ser entregue sozinha.
2. **Domínio e contratos.** Identifique o contexto responsável e suas invariantes. Crie contrato só onde há troca real de tecnologia ou de processo.
3. **Teste que falha** pelo motivo esperado, implementação mínima e refatoração.
4. **PR pequeno**, com um único escritor por branch. A CI decide.
5. **Guia atualizado** no mesmo PR.
6. **Evidências e pendências** registradas ao encerrar.

## Revisão

- Quem escreve não aprova. A revisão vale para um SHA e lê a CI desse SHA; commit novo exige nova revisão.
- Publicar, integrar, configurar proteção e promover dependem de autorização do proprietário.
- O PR informa spec, cenários cobertos, teste que falhou antes, resultado da CI, como reverter e o que ficou pendente. Distinga versão local, publicada e implantada.
- Evidência pública não contém conta, credencial, dado do servidor nem conteúdo privado.

## Uso da máquina

A máquina é compartilhada com outras pessoas e outros projetos.

| Pode rodar local | Fica no GitHub |
| --- | --- |
| O arquivo de teste em edição, com caminho explícito | Suíte completa, tipos e lint do projeto |
| Formatação do arquivo alterado | Verificação de todos os documentos e dos workflows |
| Servidor de desenvolvimento em uso | Builds, imagens, instaladores, navegador e desempenho |

- Não rode testes por pasta nem com seleção automática.
- Todo comando pesado passa por `scripts/limited.sh`: um por vez, 2 CPUs e 4 GB. `LIMIT_CPUS` e `LIMIT_MEMORY` ajustam uma exceção justificada.
- Uma worktree por escritor, removida após o merge. O submódulo `private/` não precisa ser inicializado.
- Use somente o Docker do próprio usuário, com contêineres de prefixo próprio e limite de memória. Não toque em processo ou contêiner que você não criou.
- Encerre servidor, contêiner e navegador ao terminar a tarefa.

## Workspaces

| Pasta | Ferramenta | Regra |
| --- | --- | --- |
| `crates/` | Cargo, com a versão de `rust-toolchain.toml` | Dependências apontam para `session-core`, que não conhece HTTP nem SQL. `game-spec` não depende de outro crate |
| `apps/web` | pnpm | Só `react` e `react-dom` chegam ao navegador |
| `contracts/` | Nenhuma | Rust e TypeScript testam contra os mesmos arquivos; mudar o contrato exige mudar a spec |

- Versões exatas nos manifestos. A CI usa `--locked` e `--frozen-lockfile`: mudança de dependência leva o lockfile no mesmo commit.
- Sem Rust na máquina, compilação e testes dos crates ficam na CI. Prova vermelha só vale com compilação, lint e formato aprovados e falha na asserção da própria regra.
- Migração aplicada não é editada: mudança de esquema é uma migração nova.

## Convenções

- Código, commits e PRs em inglês, com Conventional Commits. `pnpm` para TypeScript e `cargo` para Rust, com lockfiles versionados.
- Dependência nova precisa de motivo, licença compatível e manutenção ativa.
