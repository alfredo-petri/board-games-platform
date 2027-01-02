# ESP-005 — Cenários da sessão de exemplo

**Estado:** aceitos. Integram a [ESP-005](005-sessao-recuperavel.md) (situação por camada). Estados e mensagens conforme a [interface](005-sessao-recuperavel.md#estados-e-foco). Dados sintéticos.

## Onde provar

No PR e na `main`, `ci` exige `docs`, `workflows`, `rust` (núcleo, memória, API e contrato), `web` (TypeScript, contrato e componentes em DOM simulado) e `db` (PostgreSQL real). Falha, cancelamento ou omissão reprovam. Valem os demais [controles](../aicontext/testes.md).

Só no push da `main`, após `ci`, `e2e` usa Playwright e axe com navegador, cliente, API e banco reais. `package` depende de `ci` e `e2e`. **S03, S04, S07 e S17: prova em navegador só após merge.** PR sem navegador; etapas futuras não contam como aprovadas. Falha de interface na `main` bloqueia integrações de interface até correção ou reversão.

Controlar relógio, valores gerados, portas e dados iniciais. Usar falha injetada, barreira explícita ou trava observável no banco, nunca pausa arbitrária. API sem controles de teste expostos. Conferir todos os campos, inclusive representação do instante. 404 de sessão exige `session_not_found`.

## Casos

| ID | Dado | Quando | Então | Prova no PR: job e camada | Falha se |
| --- | --- | --- | --- | --- | --- |
| S01 | Perfil vazio, banco pronto | Abrir e ativar **Criar sessão de exemplo** | Antes da ação, nenhuma referência ou chamada; após concluir a transação, PUT sem corpo, 201 e dados válidos | `web` armazenamento e componente; `rust` domínio e HTTP; `db` linha persistida | Envia cedo, aceita dados do cliente ou persiste referência em claro |
| S02 | Sessão gravada | Consultar pela mesma referência | GET 200 idêntico, sem escrita | `rust` contrato em memória e HTTP; `db` mesmo contrato | Muda campo, precisão ou quantidade de linhas |
| S03 | Criação confirmada | Fechar e reabrir página no mesmo perfil e origem | Só GET, Recuperada, dados idênticos | `web` remontagem, armazenamento preservado, transporte simulado | Exige criar, envia PUT ou troca referência |
| S04 | Sessão persistida | Reiniciar API em novo processo, mesmo banco | GET recupera tudo | `db` reinício e leitura HTTP | Depende da memória anterior, migra ao iniciar ou altera resultado |
| S05 | Duas abas simultâneas sem chave | Ambas criam com [barreira](#barreira-de-gravação); repetir depois com mesma referência | Uma chave, um 201, demais 200, resultado idêntico, uma linha | `web` transações concorrentes; `rust` contrato em memória; `db` contrato e concorrência entre conexões | Abas divergem, há sobrescrita, erro de conflito ou duplicação |
| S06 | Primeiro PUT em trânsito | Interromper antes da gravação, conferir e ativar **Tentar novamente** | GET 404, Ausente, novo PUT com mesma referência, 201 | `rust` falha antes do adaptador; `web` pedidos em sequência e foco | Afirma falha definitiva, repete automaticamente ou omite botão |
| S07 | PUT confirmado no banco | Descartar resposta antes da entrega | GET 200, Registrada; só **Continuar** abre Recuperada | `db` confirmação e leitura; `web` perda simulada, aviso, foco e botão | Segundo PUT, aviso desloca foco ou tela muda automaticamente |
| S08 | Primeira inserção presa na [barreira](#barreira-de-gravação), resposta interrompida no cliente | Conferir, reenviar após 404, observar a espera do segundo PUT e liberar a primeira; repetir com as [variantes](#variantes-obrigatórias) | GET não vê a linha; segundo PUT espera, retorna 200 com o primeiro registro; uma linha | `db` trava de unicidade e leitura posterior; `web` resposta tardia controlada | GET cria, repetição perde a linha concorrente ou resposta tardia substitui a tela atual |
| S09 | Banco inacessível na inicialização ou instrução bloqueada | Consultar saúde, enviar PUT válido; simular também cliente sem resposta | `live` 200; banco inacessível: `ready` 503; operação limitada, 503; PUT incerto leva a GET; sem resposta, Incerta | `db` prazos e cancelamento no servidor; `web` relógio e avisos | Porta fechada, prazo excedido, trava ilimitada ou diagnóstico na tela |
| S10 | Sessão existente, API viva, banco indisponível | Reabrir página, observar Indisponível, restaurar banco migrado e ativar **Conferir de novo** | `ready` e GET 200; **Continuar** mostra dados idênticos | `db` reconexão e saúde; `web` recuperação | Exige reiniciar API, recarregar ou emitir PUT após restauração |
| S11 | Banco vazio e referência local válida | Iniciar API, verificar saúde, executar `migrate` e abrir página | Antes: `live` 200, `ready` e sessão 503; depois: `ready` 200, GET 404, estado Ausente | `db` inicialização e esquema; `web` abertura | Servidor cria tabelas, fica pronto cedo ou cliente cria sozinho |
| S12 | Migrações aplicadas e sessão criada | Executar `migrate` novamente | Sucesso sem reaplicar; histórico e sessão idênticos | `db` comando e histórico | Duplica versão, altera checksum ou perde registro |
| S13 | Migração inválida ou histórico divergente | Falhar no meio da migração; separadamente omitir versão, marcar incompleta, alterar checksum ou acrescentar versão desconhecida | Reversão transacional da migração inválida; toda incompatibilidade dá `ready` 503 | `db` atomicidade e versões | Efeito parcial, comparação só da última versão ou reparo automático |
| S14 | Referência ausente, repetida, malformada ou válida desconhecida | GET e PUT inválidos; GET da desconhecida | Inválidos: 400 antes do banco; desconhecida: 404 sem escrita | `rust` cabeçalhos e adaptador observado; `db` ausência; `web` decisão por código | Aceita preenchimento, bits não canônicos, listas ou confunde rota inexistente com sessão ausente |
| S15 | Configuração inválida | URL ausente ou imprópria, vazio, valor fora da faixa ou prazos incompatíveis | Encerrar antes de escutar, citando variável e regra; controles válidos nos limites e padrões | `rust` configuração e inicialização | Imprime valor, abre porta ou substitui erro por padrão |
| S16 | IndexedDB indisponível, leitura inválida ou transação abortada | Abrir ou criar; incluir aborto entre escrita local e conclusão | Local, **Reabrir página**, sem HTTP nessa operação | `web` armazenamento e componente | PUT antecipado, referência substituída ou aviso sem saída |
| S17 | Fluxos normal, interrompido, recusado e indisponível | Percorrer a tabela só por teclado, inclusive reativar botão pendente | Avisos, rótulos, foco e próximos passos previstos; reativação explica sem enviar | `web` teclado, semântica e foco em componentes | Perde foco ou contexto, prende navegação, exige mouse ou repete o envio |
| S18 | Contrato e fixtures de referência | Comparar API e leitor do cliente; introduzir isoladamente status, código, tipo, limite, campo extra ou cabeçalho divergente | Originais passam; cada divergência reprova a verificação correspondente; resposta inválida ao PUT leva à conferência | `rust` HTTP e OpenAPI; `web` validação e transporte | Um lado aceita divergência, inclusive ausência de `no-store` em erro ou saúde, ou ignora rota e método desconhecidos |
| S19 | Falha interna com marcadores sintéticos | Injetar erro inesperado na sessão; inspecionar resposta, diagnósticos, avisos e indicadores | 500 com código público; diagnóstico só por categoria; PUT segue para conferência | `rust` HTTP e logs; `db` driver; `web` mensagens | Vaza marcador ou dado proibido, inclusive em rastreamento automático |
| S20 | Suíte verde, banco descartável | Após migrar, remover só a unicidade do resumo, repetir S05 concorrente com barreira e restaurar a restrição em base limpa | Ambas as inserções chegam à barreira; S05 reprova por duas linhas com mesmo resumo; passa novamente sem mutação | `db` mutação e suíte comum de armazenamento | Mutante passa ou reprova só por preparação, checksum ou causa alheia à unicidade |

## Barreira de gravação

Só no banco descartável, gatilho `AFTER INSERT` por linha pede trava consultiva transacional já tomada pelo teste. Linha e entrada no índice existem sem confirmação. Liberar permite concluir. Avançar só após observar cada espera nas visões do PostgreSQL:

- com a restrição, uma inserção espera na trava consultiva e a outra, no conflito de unicidade;
- sem ela (S20), as duas esperam na trava consultiva, com `id` distintos.

Usar 4 conexões, `DB_STATEMENT_TIMEOUT_MS` 3000 e `REQUEST_TIMEOUT_MS` 5000; liberar antes desses prazos. S05 e S20: ambos conectados até receberem resposta. Só em S08 o primeiro desconecta após alcançar a barreira; a tarefa continua.

## Variantes obrigatórias

| Cenário | Variante | Resultado | Prova no PR |
| --- | --- | --- | --- |
| S08 | Primeira transação confirma | Segundo PUT 200 com o primeiro registro; uma linha | `db` |
| S08 | Cancelar primeira transação; liberar trava consultiva só após observar a segunda inserção nela | Segundo PUT 201; só a segunda linha | `db` |
| S08 | Sem gatilho, teste insere primeira linha em conexão própria sem `statement_timeout`, mantendo transação aberta até vencer `DB_STATEMENT_TIMEOUT_MS` do PUT da API | PUT 503 sem informar criação; após confirmar a primeira, GET 200 com ela, linha única | `db` |
| S09 | Aquisição e instruções respeitam limites individuais, mas somadas excedem a requisição | 503 no prazo da requisição; gravação termina depois, dentro do teto da tarefa; GET a encontra | `rust` relógio controlado e adaptador de teste |
| S09 | Banco para de responder durante PUT | 503 no prazo da requisição; tarefa termina no teto, diagnóstico `unconfirmed`, conexão descartada; novo pedido funciona após retorno | `rust` relógio controlado e adaptador sem resposta; `db` intermediário TCP de teste interrompe repasse |
| S09 | Intermediário retém resposta de inserção executada | PUT 503; conexão sem transação aberta nem trava no PostgreSQL; repetição em nova conexão: 200, mesma sessão | `db` |
| S09 | Extremos válidos da configuração, inclusive uma conexão | Nenhuma espera passa do prazo da requisição | `rust` prazos; `db` uma conexão ocupada |
| S09 | PUT sem fim de corpo | Referência inválida: 400 imediato; válida: 400 no primeiro byte ou, sem byte, 503 no prazo absoluto (`deadline`). Nenhum acesso ao armazenamento ou gravação, inclusive se desconectar antes do fim | `rust` relógio controlado, armazenamento observado |
| S16 | Abertura nunca responde ao ler ou criar | Local aos 6 s, sem HTTP; referência existente preservada | `web` relógio controlado |
| S16 | Abertura leva 2 s; transação nunca termina | Local aos 6 s totais, sem reinício; abortar transação ativa, fechar conexão, sem HTTP | `web` relógio controlado |
| S16 | Abertura termina após vencimento | Fechar conexão sem uso nem HTTP; banco novo permanece utilizável com repositório da chave | `web` relógio controlado |
| S16 | Transação termina após vencimento | Resultado ignorado, conclusão única, referência anterior preservada, sem PUT, mudança de tela ou foco | `web` relógio controlado |
| S16 | Transação conclui aos 5.999 ms e, separadamente, aos 6.000 ms, com o evento entregue antes do temporizador | 5.999: resultado vale; 6.000: Local, sem HTTP | `web` relógio controlado |
| S16 | Reabrir após vencimento durante confirmação | Reler: sem chave, Inicial; com chave válida, Buscar | `web` relógio controlado |
| S17 | Prazo do IndexedDB vence ao abrir ou criar por teclado | Local: foco permanece no título ou botão, respectivamente. `Tab` se necessário, `Enter` em **Reabrir página** → título | `web` relógio controlado, foco |
| S19 | `id` gerado colide com o de outra sessão, resumo distinto | “Não confirmada”, 503; a outra sessão fica intacta e não é devolvida; repetir com outro `id` cria | `rust` memória e HTTP; `db` mesma suíte |
| S19 | Injetar erro interno e pânico na prontidão | Ambos: `ready` 503 `service_unavailable`, diagnóstico `internal`; `live` 200 | `rust` HTTP e logs |

## Conferência após o merge

`e2e`: fechar e abrir outra página no mesmo contexto persistente (S03); repetir trocando o processo da API, mantendo o banco (S04). Abrir duas abas concorrentes (S05). Em S07, obter sucesso do PUT na API antes de interromper a entrega ao navegador. Confirmar contagem no banco.

S17: percorrer estados no navegador, verificar foco visível e ordem de leitura, executar axe. Conferir manualmente teclado, anúncios, contraste, zoom, espaçamento, movimento reduzido e textos ampliados conforme o [guia](../aicontext/modulos/acessibilidade.md#como-verificar). Registrar conferências e pendências por SHA. Automação isolada não comprova acessibilidade.
