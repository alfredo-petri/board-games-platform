# ESP-006 — Cenários de identidade

**Estado:** parte 8A, com a mesma situação da [ESP-006](006-identidade.md). Completam a [tela da visita](006-tela-visita.md). Pessoas, convites e apelidos são fictícios.

## Onde provar

No PR: `rust` (domínio, memória, HTTP, contrato, configuração e comandos sem banco), `db` (PostgreSQL real) e `web` (contrato, transporte e tela em DOM simulado). Na `main`, depois do portão: `e2e`. O `workflow_dispatch` roda os mesmos jobs do PR em uma branch, sem `e2e` nem `package`.

Cada teste prepara o estado direto no armazenamento e verifica primeiro a própria regra, para que a falha de uma operação não esconda a de outra. Relógio, sorteio e disputa são controlados; nenhuma pausa arbitrária.

## Casos

| ID | Dado | Quando | Então | Prova | Falha se |
| --- | --- | --- | --- | --- | --- |
| I01 | Convite vigente | Entrar com apelido | 201, apelido, prazo e cookie completo; sem conta | `rust`, `db` | Pede cadastro, devolve identificador ou grava segredo em claro |
| I02 | Visita ativa | Consultar | 200 só com apelido e prazo; nada muda | `rust`, `db` | Prolonga o prazo ou mostra campo a mais |
| I03 | Visita ativa | Corrigir o apelido | 200 com o novo; prazo igual | `rust`, `db` | Altera outra visita ou o prazo |
| I04 | Visita ativa | Sair e apagar | 200, cookie removido, nenhuma linha da visita; o convite não volta a valer | `rust`, `db` | Resta apelido ou resumo, ou o convite reabre |
| I05 | Convite que vence em *t* | Entrar em *t* − 1 ms e em *t* | Antes: 201; em *t*: 410, sem visita | `rust`, `db` | Aceita no instante do vencimento |
| I06 | Convite desconhecido, usado ou revogado | Entrar | 404 idêntico nos três | `rust`, `db` | Resposta distingue os casos |
| I07 | Entrada registrada | Repetir com a mesma tentativa, com outra e após sair | Mesma visita e token; 404; 404 | `rust`, `db` | Cria outra visita, troca o token ou outra pessoa a recebe |
| I08 | Um convite, duas pessoas | Entrar ao mesmo tempo, com [disputa controlada](#disputa-controlada) | Uma entra; a outra espera e recebe 404; uma visita | `db` | Duas visitas ou erro de conflito |
| I09 | Um convite, mesma tentativa | Repetir enquanto a primeira não confirma | 201 e 200, mesmo token; uma visita | `db` | O segundo invalida o primeiro |
| I10 | Navegador com visita ativa | Entrar com outro convite: vigente, vencido e usado | 409, e o convite continua sem uso; 410; 404 | `rust`, `db` | Troca de identidade ou gasta o convite |
| I11 | Visita que vence em *t* | Consultar, corrigir e sair em *t* − 1 ms e em *t* | Antes: 200; em *t*: 401, sem gravar | `rust`, `db` | Aceita no instante do vencimento |
| I12 | Entrada, correção ou saída em andamento | Revogar, com disputa controlada | Nenhuma visita ativa ao final; a correção ou a saída que esperou não grava nem apaga | `db` | Visita sobrevive à revogação |
| I13 | Cookie ausente, repetido, malformado, forjado, vencido, revogado ou de visita apagada | Consultar, corrigir, sair e criar projeto | O mesmo 401, byte a byte, sem `Set-Cookie` | `rust` | Alguma diferença indica o motivo |
| I14 | Duas visitas | Cada uma consulta, corrige e sai | Só a própria é lida, mudada ou apagada | `rust`, `db` | Uma alcança a outra |
| I15 | Visita ativa; sem visita | Criar projeto | 403 `account_required`; 401. No domínio, M15 e M19 negados como inexistente | `rust` | Visita cria, ou a recusa revela conteúdo |
| I16 | `Sec-Fetch-Site` ausente, repetido, `cross-site`, `same-site` ou `none` | Cada escrita | 403 antes do corpo, do cookie e do banco | `rust` | Escrita de outra origem chega ao banco |
| I17 | Corpo com outro tipo, acima do limite, campo a mais, ausente ou repetido; segredo ou apelido inválido | Entrar e corrigir | 400 antes do banco | `rust` | Aceita, corta ou corrige em silêncio |
| I18 | Trava fechada | Usar as rotas; emitir convite | Rotas iguais a caminho inexistente; emissão recusada; exemplo e saúde funcionam; revogar e expurgar continuam | `rust`, `db` | Rota responde ou convite nasce |
| I19 | Modo desconhecido, prazo ausente ou fora da faixa | Iniciar; emitir | Encerra citando variável e regra, sem valor | `rust` | Assume padrão ou mostra o valor |
| I20 | Convites e visitas em cada situação | Emitir, revogar, repetir, revogar desconhecido e expurgar | Segredo escrito uma vez e só o resumo no banco; revogação repetível; desconhecido falha; expurgo preserva só o que está ativo ou ainda pode ser usado | `rust`, `db` | Segredo persistido, ativo apagado ou vencido mantido |
| I21 | Marcadores em apelido, convite, tentativa e cookie | Percorrer sucesso, recusa e falha em todo nível de log | Só a categoria, `access` nas recusas | `rust`, `db` | Marcador, resumo ou identificador aparece |
| I22 | Banco lento, fora, sem confirmar, divergente ou com erro inesperado | Cada rota | 503 no prazo; erro inesperado e pânico, 500; só a categoria | `rust`, `db` | Passa do prazo ou afirma que gravou |
| I23 | Contrato e exemplos | Comparar API e leitor da tela; introduzir divergências | Originais passam; cada divergência reprova | `rust`, `web` | Um lado aceita divergência |
| I24 | Cada linha da tabela de estados | Percorrer por teclado; buscar segredos na página | Avisos, foco e próximos passos previstos; convite fora do endereço depois da entrada | `web`; `e2e` após o merge | Foco ou contexto perdido, envio repetido ou segredo visível |

## Disputa controlada

O próprio teste faz a primeira mudança em uma transação que mantém aberta: marca o convite e escreve a visita, ou revoga. Depois inicia a operação em prova em outra conexão e confirma a transação só quando a observa esperar por `transactionid` nas visões do PostgreSQL. Se a operação terminar sem esperar, o teste confirma e verifica o resultado do mesmo jeito: primeiro o resultado, depois a espera. Assim, uma operação ausente reprova pela própria regra, e uma que não espera também reprova.

Os prazos do banco precisam ser maiores que a observação, como na [ESP-005](005-cenarios-sessao.md#barreira-de-gravação).

## Mutações obrigatórias

Em branch descartável, uma por vez; cada uma precisa reprovar o cenário indicado na asserção da própria regra.

| Mutação | Reprova |
| --- | --- |
| Visita pode criar projeto; abrir projeto; examinar pacote | I15 |
| Comparar o vencimento com `>=` em vez de `>`, no convite e na visita | I05, I11 |
| Retirar a condição de revogado na consulta, na correção e na saída | I12, I13 |
| Retirar a condição de não usado no convite | I08 |
| Revogar convite e visita na mesma instrução | I12 |
| Ignorar a visita ativa ao entrar | I10 |
| Aceitar repetição com qualquer tentativa | I07 |
| Retirar a conferência de mesma origem | I16 |
| Montar as rotas com a trava fechada | I18 |

## Conferência após o merge

No Chromium, com API e banco reais: entrar por link emitido pelo comando, recarregar, corrigir, sair; perder a resposta da entrada e repetir; revogar com a página aberta. Conferir que o cookie não é legível pela página, que o endereço não guarda o convite e que nenhum pedido o leva na URL. Depois, a conferência manual de acessibilidade.
