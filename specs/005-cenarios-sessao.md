# ESP-005 — Cenários da sessão de exemplo

**Estado:** aceitos; a situação de cada camada está na spec. Fazem parte da [ESP-005](005-sessao-recuperavel.md). Os nomes de estados e mensagens remetem à [tabela da interface](005-sessao-recuperavel.md#estados-e-foco). Todos os dados são sintéticos.

## Onde provar

No PR e na `main`, `ci` exige sucesso de `docs`, `workflows`, `rust` (núcleo, memória, API e contrato), `web` (TypeScript, contrato e componentes em DOM simulado) e `db` (integração com PostgreSQL real). Job obrigatório falho, cancelado ou pulado reprova o portão. Aplicam-se os demais controles de [testes e CI](../aicontext/testes.md).

Somente no push da `main`, depois de `ci`, `e2e` usa Playwright e axe com navegador, cliente, API e banco reais. `package` depende de `ci` e de `e2e`. **S03, S04, S07 e S17 só têm prova no navegador após o merge.** A coluna de prova indica o que o PR verifica sem navegador. Não contar etapa futura como aprovada. Se a interface falhar na `main`, bloquear novas integrações de interface até corrigir ou reverter.

Controlar relógio, valores gerados, portas e dados iniciais. Usar falha injetada, barreira explícita ou trava observável no banco, nunca pausa arbitrária. Não expor controles de teste na API. Conferir todos os campos da sessão, inclusive a representação do instante. Cada ocorrência de “404” de sessão exige o código correspondente do contrato.

## Casos

| ID | Dado | Quando | Então | Prova no PR: job e camada | Falha se |
| --- | --- | --- | --- | --- | --- |
| S01 | Perfil vazio, banco pronto | Abrir e depois ativar **Criar sessão de exemplo** | Antes do comando, nenhuma referência ou chamada; após concluir a transação, PUT sem corpo, 201 e dados válidos | `web` armazenamento e componente; `rust` domínio e HTTP; `db` linha persistida | Envia cedo, aceita dados do cliente ou persiste referência em claro |
| S02 | Sessão gravada | Consultar pela mesma referência | GET 200 idêntico, sem escrita | `rust` contrato em memória e HTTP; `db` mesmo contrato | Muda campo, precisão ou quantidade de linhas |
| S03 | Criação confirmada | Fechar e reabrir a página no mesmo perfil e origem | Só GET, estado Recuperada e mesmos dados | `web` remontagem com armazenamento preservado e transporte simulado | Exige criar, envia PUT ou troca referência |
| S04 | Sessão persistida | Encerrar e iniciar outra instância da API com o mesmo banco | GET recupera todos os campos | `db` reinício da API e leitura HTTP | Depende da memória do processo, migra ao iniciar ou altera o resultado |
| S05 | Duas abas simultâneas sem chave inicial | Ambas criam, com a [barreira](#barreira-de-gravação) no banco; repetir depois com a mesma referência | Uma chave, um 201, demais 200, mesmo resultado e uma linha | `web` transações concorrentes; `rust` contrato em memória; `db` contrato e concorrência entre conexões | Abas divergem, há sobrescrita, erro de conflito ou duplicação |
| S06 | Primeiro PUT em trânsito | Interromper antes da gravação, conferir e ativar **Tentar novamente** | GET 404, estado Ausente, novo PUT com a mesma referência, 201 | `rust` falha antes do adaptador; `web` sequência de pedidos e foco | A interface afirma falha definitiva, repete sozinha ou não oferece o botão |
| S07 | PUT confirmado no banco | Descartar a resposta antes de entregá-la ao cliente | GET 200, estado Registrada; só **Continuar** abre Recuperada | `db` confirmação e leitura; `web` perda simulada, aviso, foco e botão | Segundo PUT, foco deslocado pelo aviso ou mudança automática de tela |
| S08 | Primeira inserção presa na [barreira](#barreira-de-gravação), resposta interrompida no cliente | Conferir, reenviar após 404, observar a espera do segundo PUT e liberar a primeira; repetir com as [variantes](#variantes-obrigatórias) | GET não vê a linha; segundo PUT espera, retorna 200 com o primeiro registro; uma linha | `db` trava de unicidade e leitura posterior; `web` resposta tardia controlada | GET cria, repetição perde a linha concorrente ou resposta tardia substitui a tela atual |
| S09 | Banco inacessível ao iniciar a API ou instrução bloqueada | Consultar saúde e enviar PUT válido; simular também conexão sem resposta no cliente | `live` 200; banco inacessível dá `ready` 503; operação limitada, 503; PUT incerto leva a GET; sem resposta, estado Incerta | `db` prazos e cancelamento no servidor; `web` relógio e avisos | Porta não abre, espera excede o prazo aplicável, trava persiste sem limite ou há diagnóstico na tela |
| S10 | Sessão existente, API viva, banco indisponível | Reabrir a página, observar Indisponível, restaurar o banco migrado e ativar **Conferir de novo** | `ready` 200 e GET 200, sem reiniciar a API; **Continuar** mostra os mesmos dados | `db` reconexão e saúde; `web` recuperação após indisponibilidade | Após a volta do banco precisa reiniciar, recarregar ou emitir PUT |
| S11 | Banco vazio e referência local válida | Iniciar API, verificar saúde, executar `migrate` e abrir página | Antes: `live` 200, `ready` e sessão 503; depois: `ready` 200, GET 404, estado Ausente | `db` inicialização e esquema; `web` abertura | Servidor cria tabelas, fica pronto cedo ou cliente cria sozinho |
| S12 | Migrações aplicadas e sessão criada | Executar `migrate` novamente | Sucesso sem reaplicar; histórico e sessão idênticos | `db` comando e histórico | Duplica versão, altera checksum ou perde registro |
| S13 | Migração inválida ou histórico divergente | Provocar erro no meio da migração; separadamente omitir versão, marcar incompleta, alterar checksum ou acrescentar versão desconhecida | Erro transacional desfaz a migração inválida; em cada caso incompatível, `ready` 503 | `db` atomicidade e comparação de versões | Sobra efeito parcial, somente a última versão é comparada ou há reparo automático |
| S14 | Referência ausente, repetida, malformada ou válida desconhecida | Exercitar GET e PUT inválidos; consultar a válida desconhecida | 400 antes do banco nos inválidos; GET desconhecido 404, sem escrita | `rust` cabeçalhos e adaptador observado; `db` ausência; `web` decisão por código | Aceita preenchimento, bits não canônicos, listas ou confunde rota inexistente com sessão ausente |
| S15 | Configuração inválida | Omitir URL, usar URL imprópria, vazio, valor fora da faixa ou prazos incompatíveis | Encerrar antes de escutar, citando variável e regra; controles válidos nos limites e padrões | `rust` configuração e inicialização | Imprime valor, abre porta ou substitui erro por padrão |
| S16 | IndexedDB indisponível, leitura inválida ou transação abortada | Abrir ou criar, inclusive abortar depois da escrita local antes da conclusão | Estado Local, **Reabrir página**, nenhuma chamada à API nessa operação | `web` armazenamento e componente | PUT antecipado, referência substituída ou aviso sem saída |
| S17 | Fluxos normal, interrompido, recusado e indisponível | Percorrer a tabela só por teclado, inclusive reativar botão pendente | Avisos, rótulos, foco e próximos passos previstos; reativação explica sem enviar | `web` teclado, semântica e foco em componentes | Perde foco ou contexto, prende navegação, exige mouse ou repete o envio |
| S18 | Contrato e fixtures de referência | Comparar API e leitor do cliente; introduzir isoladamente status, código, tipo, limite, campo extra ou cabeçalho divergente | Originais passam; cada divergência reprova a verificação correspondente; resposta inválida ao PUT leva à conferência | `rust` HTTP e OpenAPI; `web` validação e transporte | Um lado aceita divergência, inclusive ausência de `no-store` em erro ou saúde, ou ignora rota e método desconhecidos |
| S19 | Falha interna com marcadores sintéticos | Injetar erro inesperado e inspecionar resposta, diagnósticos, avisos e indicadores | 500 com código público; diagnóstico só por categoria; PUT segue para conferência | `rust` HTTP e captura de logs; `db` driver; `web` mensagens | Vaza marcador ou dado proibido, inclusive em rastreamento automático |
| S20 | Suíte verde e banco descartável | Remover apenas a unicidade do resumo após migrar, repetir a criação concorrente de S05 com a barreira e restaurar a restrição em base limpa | As duas inserções chegam à barreira e a verificação de S05 reprova com duas linhas para o mesmo resumo; volta a passar sem a mutação | `db` mutação e suíte comum de armazenamento | Mutante passa ou reprova só por preparação, checksum ou causa alheia à unicidade |

## Barreira de gravação

Só no banco descartável de teste: gatilho `AFTER INSERT` por linha que pede uma trava consultiva da transação, antes tomada pelo teste. Nesse ponto a linha e sua entrada no índice existem, sem confirmação. Liberar a trava deixa a transação terminar. O teste avança só depois de observar cada espera nas visões do PostgreSQL:

- com a restrição, uma inserção espera na trava consultiva e a outra, no conflito de unicidade;
- sem ela (S20), as duas esperam na trava consultiva, com `id` distintos.

Usar 4 conexões, `DB_STATEMENT_TIMEOUT_MS` 3000 e `REQUEST_TIMEOUT_MS` 5000, e liberar antes desses prazos. Em S05 e S20, os dois clientes ficam conectados até receber a resposta. Só em S08 o primeiro desconecta, depois de sua inserção chegar à barreira; a tarefa do servidor continua.

## Variantes obrigatórias

| Cenário | Variante | Resultado | Prova no PR |
| --- | --- | --- | --- |
| S08 | Primeira transação confirma | Segundo PUT 200 com o primeiro registro; uma linha | `db` |
| S08 | Teste cancela a primeira transação, observa a segunda inserção chegar à trava consultiva e então libera a trava | Segundo PUT 201; uma linha, a segunda | `db` |
| S08 | Sem o gatilho: o teste insere a primeira linha por conexão própria, sem `statement_timeout`, e mantém a transação aberta até o PUT da API vencer `DB_STATEMENT_TIMEOUT_MS` | PUT 503, sem criação informada; depois de o teste confirmar a primeira, GET 200 com ela e uma linha | `db` |
| S09 | Aquisição e instruções cabem nos próprios limites, mas somam mais que a requisição | 503 no prazo da requisição; a gravação termina depois, dentro do teto da tarefa, e o GET a encontra | `rust`, com relógio controlado e adaptador de teste |
| S09 | Banco deixa de responder com o PUT em curso | 503 no prazo da requisição; a tarefa termina no teto, com diagnóstico `unconfirmed`, e a conexão é descartada; com o banco de volta, novo pedido funciona | `rust`, com relógio controlado e adaptador que nunca responde; `db`, com intermediário TCP de teste que para de repassar dados |
| S09 | O intermediário retém a resposta de uma inserção já executada | PUT 503; no PostgreSQL, nenhuma transação aberta ou trava dessa conexão; repetir por conexão nova responde 200 com a mesma sessão | `db` |
| S09 | Extremos válidos da configuração, inclusive uma conexão | Nenhuma espera passa do prazo da requisição | `rust` prazos; `db` uma conexão ocupada |
| S19 | `id` gerado colide com o de outra sessão, resumo distinto | “Não confirmada”, 503; a outra sessão fica intacta e não é devolvida; repetir com outro `id` cria | `rust` memória e HTTP; `db` mesma suíte |

## Conferência após o merge

Em `e2e`, fechar e abrir outra página no mesmo contexto persistente (S03); repetir após trocar o processo da API, mantendo o banco (S04). Abrir também duas abas concorrentes (S05). Em S07, deixar o PUT chegar à API e obter a resposta de sucesso antes de interromper a entrega ao navegador. Confirmar a contagem no banco.

Para S17, percorrer os estados no navegador, verificar foco visível e ordem de leitura e executar axe. Complementar por conferência manual de teclado, anúncios, contraste, zoom, espaçamento, movimento reduzido e textos ampliados conforme o [guia](../aicontext/modulos/acessibilidade.md#como-verificar). Registrar por SHA o que foi conferido e o que falta. Automação sozinha não comprova acessibilidade.
