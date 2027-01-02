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
| CI, por disparo manual em uma branch | Prova de teste em falha ou de mutação | Os mesmos jobs do PR, sem `e2e` nem `package` |
| CI · `e2e` | Push na `main`, depois do portão | Testes em Chromium com cliente, API e PostgreSQL reais |
| CI · `package` | Push na `main`, depois do portão e do `e2e` | Gera o pacote técnico, guardado por 7 dias |
| Promotion rehearsal · `verify` e `promote` | Disparo manual na `main` | Confere o candidato, espera aprovação e registra o resultado |

O cache do Cargo é gravado só na `main`; o PR apenas o lê. Nenhum job publica produto. Não crie job para componente que ainda não existe.

## O que roda em cada momento

| Momento | O que roda |
| --- | --- |
| Durante o desenvolvimento | Só o arquivo de teste em edição, com caminho explícito |
| PR | Suíte completa e, quando houver produto, lint, formato, tipos, build e testes de regra, componente, contrato e banco |
| `main` | O mesmo, mais artefatos e, quando houver interface, navegador, acessibilidade e regressão visual |

**Interface após o merge.** O `e2e` não roda no PR, que só confere os tipos e o lint dos testes de navegador. Vale durante o piloto, enquanto não houver usuários em produção. Se a `main` ficar vermelha, nenhum outro PR de interface entra antes da correção ou da reversão. No primeiro ambiente público, os fluxos críticos passam a rodar no PR.

## Projetos previstos

| Projeto | Conteúdo | Ferramenta |
| --- | --- | --- |
| `rust` | Domínio, motor de regras e contratos | `cargo nextest`, clippy e rustfmt |
| `functional` | Regras e schemas em TypeScript | Vitest |
| `dom` | Componentes | Vitest e Testing Library |
| `db` | Persistência, permissões e concorrência | PostgreSQL real |
| `e2e` | Fluxos críticos e acessibilidade | Playwright e axe, na `main` |

Proposta: crie o projeto junto com o primeiro teste dele. Já existem os testes de Rust, `db` e `e2e`; os de `apps/web/src` reúnem regra e componente em um só projeto do Vitest.

## Testes de navegador

Ficam em `apps/web/e2e`. Cada teste usa um perfil novo do navegador e inicia e encerra o próprio processo da API. Os de visita emitem e revogam convites pelo comando `access`. A contagem de linhas vem do `psql` do executor e compara o antes e o depois do teste.

| Falha em | Comece por |
| --- | --- |
| Build, migração ou instalação do Chromium | A etapa do job; nenhum teste chegou a rodar |
| `the API must become ready` | Diagnóstico da API no log, só com a categoria; depois, `DATABASE_URL` e a porta 3000 |
| `content in reading order` | Diferença entre a tela e o estado esperado; veja a captura do estado anterior |
| `focus`, `axe` ou `320 px` | O nome do estado vem na mensagem |

- As capturas de cada estado, em 1280 e em 320 px, ficam por 7 dias no artefato `e2e-screenshots-<sha>`, para a [conferência manual](modulos/acessibilidade.md#como-verificar). A captura só existe se as verificações anteriores daquele estado passaram.
- Não ative trace, vídeo ou HAR nem publique o restante de `test-results`: podem conter a referência da sessão.
- Um estado pendente dura até 6 segundos, o prazo do cliente. Verificação nova nesses estados precisa caber nele.

## Orçamento da CI

- O plano gratuito permite 20 jobs simultâneos por conta, somando todos os repositórios. Meta: **até 8 jobs por PR**.
- Todo job tem prazo. PR novo cancela a execução anterior; na `main`, nada é cancelado.
- Artefatos com retenção curta: o plano gratuito inclui 500 MB.
- O tempo real ainda não foi medido. Registre a primeira execução antes de afirmar que a meta de 5 minutos foi atingida.

## Portão `ci`

É o único resultado a exigir para o merge. Reprova se um job obrigatório falhar, for cancelado ou pulado. `e2e` e `package` ficam fora do portão porque não rodam em PR. Exigir o portão depende da proteção da `main`, ainda pendente. Cada reprovação é provada em branch descartável, nunca integrada.

## Permissões

- Workflow com `contents: read`. `actions: read` só na promoção, para ler a execução e o artefato.
- Checkout com `submodules: false` e `persist-credentials: false`. Nenhum segredo além do token automático de leitura.
- Action de terceiros fixada por SHA, com a versão em comentário. Entrada manual chega ao script por variável de ambiente, nunca interpolada no comando.

## Critérios

- Teste vale se falhar quando a regra é quebrada. Confirme com uma mutação nas regras críticas.
- Teste instável tem causa: sem nova tentativa automática nem prazo maior para esconder a falha.
- Relógio, sorteio e portas são controlados pelo teste.
- Log se confere com `Logs::capture`. Ele mantém vivos dois capturadores silenciosos: com menos de dois, o `tracing` deixa um teste sem captura calar o evento dos que rodam em paralelo.
- Todo adaptador passa pela suíte do contrato que implementa.
- Teste de banco fica no alvo `db` do crate, atrás da feature `database-tests`. Sem `DATABASE_URL` ele falha, nunca é pulado. Cada teste cria e remove o próprio banco.
