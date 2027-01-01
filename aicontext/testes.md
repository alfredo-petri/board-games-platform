# Testes e CI

Consulte ao escrever testes ou alterar workflows. Contratos e cenários estão na [ESP-000](../specs/000-fundacao.md).

## O que existe

| Workflow e job | Quando | O que faz |
| --- | --- | --- |
| CI · `docs` | PR e `main` | Testes de todos os scripts e verificação dos documentos |
| CI · `workflows` | PR e `main` | `actionlint` |
| CI · `rust` | PR e `main` | Testes sem banco, clippy, formato e build; uma falha não esconde as outras |
| CI · `web` | PR e `main` | Lint, tipos, testes e build do cliente |
| CI · `db` | PR e `main` | Só os testes que exigem PostgreSQL real |
| CI · `ci` | PR e `main` | Portão: aprova só se os jobs acima passarem |
| CI · `package` | Push na `main`, depois do portão | Gera o pacote técnico, guardado por 7 dias |
| Promotion rehearsal · `verify` e `promote` | Disparo manual na `main` | Confere o candidato, espera aprovação e registra o resultado |

O cache do Cargo é gravado só na `main`; o PR apenas o lê. Nenhum job publica produto. Não crie job para componente que ainda não existe.

## O que roda em cada momento

| Momento | O que roda |
| --- | --- |
| Durante o desenvolvimento | Só o arquivo de teste em edição, com caminho explícito |
| PR | Suíte completa e, quando houver produto, lint, formato, tipos, build e testes de regra, componente, contrato e banco |
| `main` | O mesmo, mais artefatos e, quando houver interface, navegador, acessibilidade e regressão visual |

**Interface após o merge.** Vale durante o piloto, enquanto não houver usuários em produção. Se a `main` ficar vermelha, nenhum outro PR de interface entra antes da correção ou da reversão. No primeiro ambiente público, os fluxos críticos passam a rodar no PR.

## Projetos previstos

| Projeto | Conteúdo | Ferramenta |
| --- | --- | --- |
| `rust` | Domínio, motor de regras e contratos | `cargo nextest`, clippy e rustfmt |
| `functional` | Regras e schemas em TypeScript | Vitest |
| `dom` | Componentes | Vitest e Testing Library |
| `db` | Persistência, permissões e concorrência | PostgreSQL real |
| `e2e` | Fluxos críticos e acessibilidade | Playwright e axe, na `main` |

Proposta: crie o projeto junto com o primeiro teste dele.

## Orçamento da CI

- O plano gratuito permite 20 jobs simultâneos por conta, somando todos os repositórios. Meta: **até 8 jobs por PR**.
- Todo job tem prazo. PR novo cancela a execução anterior; na `main`, nada é cancelado.
- Artefatos com retenção curta: o plano gratuito inclui 500 MB.
- O tempo real ainda não foi medido. Registre a primeira execução antes de afirmar que a meta de 5 minutos foi atingida.

## Portão `ci`

É o único resultado a exigir para o merge. Reprova se um job obrigatório falhar, for cancelado ou pulado. `package` fica fora do portão porque não roda em PR. Exigir o portão depende da proteção da `main`, ainda pendente. Cada reprovação é provada em branch descartável, nunca integrada.

## Permissões

- Workflow com `contents: read`. `actions: read` só na promoção, para ler a execução e o artefato.
- Checkout com `submodules: false` e `persist-credentials: false`. Nenhum segredo além do token automático de leitura.
- Action de terceiros fixada por SHA, com a versão em comentário. Entrada manual chega ao script por variável de ambiente, nunca interpolada no comando.

## Critérios

- Teste vale se falhar quando a regra é quebrada. Confirme com uma mutação nas regras críticas.
- Teste instável tem causa: sem nova tentativa automática nem prazo maior para esconder a falha.
- Relógio, sorteio e portas são controlados pelo teste.
- Todo adaptador passa pela suíte do contrato que implementa.
- Teste de banco fica no alvo `db` do crate, atrás da feature `database-tests`. Sem `DATABASE_URL` ele falha, nunca é pulado. Cada teste cria e remove o próprio banco.
