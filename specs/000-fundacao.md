# ESP-000 — Fundação e entrega contínua

**Estado:** F0 e o ensaio técnico implementados no repositório. A prova no GitHub (CI, proteção da `main` e promoção) está pendente. F2 a F4 são propostas.

## Objetivo

Todo código do produto nasce em um repositório público com CI, documentação verificada, controle de promoção e uso limitado da máquina compartilhada.

**Fora do escopo:** funcionalidades de jogo, contas de usuário, workspaces de produto, imagens, instaladores, releases, ambiente público e prévia de aplicativo. O submódulo `private/` não é lido, exigido nem alterado.

## Fatias

| Fatia | Entrega | Situação |
| --- | --- | --- |
| F0 | Documentos, verificador, limitador local e workflow de CI | Implementada |
| F1 | Repositório público e proteção da `main` | Repositório criado; proteção pendente |
| Ensaio de CD | Pacote técnico e promoção manual, sem publicar produto | Implementado; execução pendente |
| F2 | Workspaces Rust e TypeScript com uma regra real cada | Proposta; antecipada só na sessão de exemplo e no `GameSpec` |
| F3 | Imagens e testes de navegador na `main` | Proposta; navegador antecipado só na sessão de exemplo |
| F4 | Entrega no servidor, com volta ao digest anterior | Proposta |

F2 depende do aceite da especificação do piloto, a [ESP-001](001-piloto.md). F3 e F4 acompanham a primeira tela jogável.

- [Exceção técnica à F2 para a BGP-7 (#7)](005-sessao-recuperavel.md#exceção-técnica-à-f2): **aceita em 2027-01-01**, só para essa entrega.
- [Exceção técnica à F2 para a BGP-9 (#9)](007-gamespec.md#exceção-técnica-à-f2): **aceita em 2027-01-02**, só para o contrato e os validadores do `GameSpec`, com exemplos sintéticos.
- Para as demais entregas, a condição acima continua valendo.

## Requisitos

1. Histórico sem segredos antes da publicação, conferido por ferramenta.
2. Workflows com leitura por padrão, actions fixadas por SHA e nenhum segredo em PR de fork.
3. PR com até 8 jobs. Meta de 5 minutos, a medir.
4. Nenhuma etapa exige build de release ou suíte completa na máquina local.
5. O checkout público funciona sem o submódulo. Documento público não aponta para `private/`.

## Contrato do pacote técnico

O job `package` roda só no push da `main`, depois do portão `ci` e do teste de navegador `e2e`. Gera o artefato temporário `foundation-<sha>`, com retenção de 7 dias:

| Conteúdo | Regra |
| --- | --- |
| Arquivos da fundação | Exatamente a lista `PACKAGE_FILES`, em `scripts/package-foundation.mts` |
| `manifest.json` | `formatVersion` (1), `source.repository`, `source.sha` e `files`, com `path` e `sha256`, em ordem alfabética |
| `manifest.sha256` | SHA-256 de `manifest.json`, no formato do `sha256sum` |

- O mesmo commit gera sempre o mesmo manifesto: não há data nem dado do executor.
- O empacotamento falha com caminho absoluto, `..`, segmento iniciado por ponto, `private/`, arquivo repetido, arquivo ausente, link simbólico em qualquer parte do caminho ou pasta de saída já ocupada.
- Permissões de arquivo não fazem parte do contrato, porque o artefato do GitHub não as preserva.

O resumo da execução mostra os três valores que identificam o candidato: ID da execução (`run_id`, o número que aparece na URL, não o contador `#`), SHA do commit e SHA-256 do manifesto. Reexecutar a CI do mesmo commit gera o mesmo manifesto, e o artefato novo substitui o anterior.

## Contrato da promoção

O workflow `Promotion rehearsal` só tem disparo manual e recebe esses três valores. **Resultado máximo: candidato técnico validado.** Ele não publica pacote, não cria release e não acessa servidor.

1. **`verify`** reprova se qualquer condição abaixo falhar.
2. **`promote`** usa o ambiente `technical-validation`. O GitHub espera a aprovação de um revisor antes de iniciar o job.
3. Depois da aprovação, `promote` baixa o artefato de novo, repete a verificação, confere o registro de aprovação e escreve o resumo.

| Verificação | Condição |
| --- | --- |
| Disparo | A partir da `main`, com proteção ativa, na primeira tentativa da execução |
| Execução de origem | Deste repositório, workflow de CI, push na `main`, concluída com sucesso, com o SHA informado |
| Manifesto | SHA-256 igual ao informado; formato, repositório e SHA corretos; bytes idênticos aos que o empacotador geraria |
| Arquivos | Conjunto idêntico ao do manifesto e a `PACKAGE_FILES` da `main` atual; caminhos seguros, sem link simbólico, inclusive no manifesto |
| Conteúdo | Cada arquivo igual ao do próprio commit, lido em um checkout que nunca é executado |
| Ambiente | Existe, exige revisor e restringe as branches que podem usá-lo |
| Aprovação (só em `promote`) | Existe registro `approved` para o ambiente nesta execução e nenhum `rejected` |

O SHA-256 informado identifica o que está sendo aprovado, mas não prova a origem, porque é digitado por quem dispara. A prova é a comparação com o commit. Se `PACKAGE_FILES` mudar, candidatos anteriores deixam de valer: use o pacote mais recente da `main`.

Reexecuções da promoção são recusadas: o histórico de aprovações do GitHub não informa a tentativa, e uma aprovação antiga valeria para a nova. Para tentar de novo, faça outro disparo.

A conferência do ambiente é necessária porque o GitHub cria, sem proteção, um ambiente que não existe. Sem ela, o disparo manual passaria por aprovação. Se quem dispara também puder aprovar, o resumo informa isso: há aprovação explícita, mas não independente.

## Cenários

| ID | Cenário | Resultado esperado | Onde se prova |
| --- | --- | --- | --- |
| T01 | Documentação consistente e indexada | Aprova | Teste e CI |
| T02 | Guia fora do índice ou link inexistente | Reprova e aponta o arquivo | Teste e CI |
| T03 | Checkout sem submódulo | Aprova | GitHub |
| T04 | `private/` local com documentos inválidos | Ignora o conteúdo | Teste |
| T05 | Documento público aponta para `private/` | Reprova, com ou sem submódulo | Teste |
| T06 | Workflows válidos | `actionlint` aprova | GitHub |
| T07 | Todos os jobs obrigatórios aprovados | `ci` verde | GitHub |
| T08 | Link quebrado em PR descartável | `ci` vermelho e merge bloqueado | GitHub |
| T09 | Job obrigatório falho, cancelado ou pulado | `ci` reprova | GitHub |
| T10 | Pacote autorizado e íntegro | Manifesto e hashes válidos | Teste e GitHub |
| T11 | Arquivo proibido ou caminho externo | Empacotamento falha | Teste |
| T12 | Manifesto adulterado, mesmo com o novo hash informado, ou SHA divergente | Promoção reprova | Teste e GitHub |
| T13 | Origem incompatível, ambiente sem revisor, reexecução ou falta de aprovação | Promoção reprova | Teste e GitHub |
| T14 | Candidato íntegro e aprovado | Ensaio conclui sem publicar | GitHub |
| T15 | Comparação da árvore entregue | `.gitmodules` e o vínculo `private` intactos | Revisão |

**Interromper** diante de segredo ou conteúdo privado no diff, mudança no vínculo do submódulo, custo novo ou proteção que não possa ser configurada como descrito.

## Configuração do proprietário no GitHub

Depende de autorização específica e só acontece depois da primeira execução do `ci`, para exigir um check que existe.

1. **Ruleset da `main`:** exigir PR e o check `ci`, bloquear push direto, force push e exclusão, invalidar aprovação após novo commit e não ter exceções.
2. **Ambiente `technical-validation`:** revisor obrigatório, uso restrito à `main` e sem exceção para administradores. Em repositório público, está disponível no plano gratuito.

## Reversão

| Situação | Como voltar | Como conferir |
| --- | --- | --- |
| Antes do merge | Fechar o PR e apagar a branch | `main` sem alteração |
| Depois do merge | PR com o revert do merge | Árvore anterior e vínculo `private` iguais |
| Candidato inconsistente | Não aprovar, ou apagar o artefato | Promoção reprova |
| Proteção incorreta | O proprietário restaura a configuração anterior | Regras exibidas pelo GitHub |

Um revert que remova o workflow também remove o check `ci`. Nesse caso, o proprietário precisa antes retirar a exigência do check, ou o PR fica bloqueado. Nunca usar force push na `main`.

## Decisões do proprietário

- **Definido:** repositório público, sem licença. O código fica visível, mas ninguém recebe permissão de reutilizá-lo.
- **Pendente:** número de revisões obrigatórias em mudanças de CI/CD e licença própria para um futuro SDK.
