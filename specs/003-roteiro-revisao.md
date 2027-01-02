# ESP-003 — Roteiro de revisão, reprovação e reenvio

Consulte ao desenhar ou testar a área do revisor e o retorno ao autor. Continua o [roteiro de Criar](003-roteiro-criar.md) e faz parte da [ESP-003](003-jornadas-acessiveis.md), que explica os campos e a conferência. Regras em [criação](../aicontext/modulos/criacao.md#revisão-e-publicação), limites em [permissões](../aicontext/modulos/permissoes.md), teclas e foco em [acessibilidade](../aicontext/modulos/acessibilidade.md). Pessoas e textos são fictícios.

**Situação inicial.** Lia enviou a versão 3 de um Projeto privado, com destino de publicação restrita. Davi é o revisor atribuído e não é autor do projeto. Nenhuma versão pode ser aprovada até P07 e, para audiência restrita, também P06.

## Três respostas diferentes

| Resposta | Quem dá | Quando | O que Lia faz |
| --- | --- | --- | --- |
| Erro de validação | Validador | Antes de existir versão (CR07) | Corrige o campo |
| Bloqueio na análise | Análise do pacote | Depois do envio, antes de uma pessoa abrir | Espera nova análise ou envia outra versão |
| Reprovação | Revisor | Depois do teste de revisão | Corrige, contesta ou reenvia |

Uma repetição sem limite é barrada na validação e não chega ao revisor. Por isso, o exemplo de reprovação usa um problema que só uma pessoa percebe. Ele ilustra o texto e não define critério de revisão.

## Percurso

### RV01 — Abrir a lista de revisão

- **Contexto:** Davi, com acesso de revisor.
- **Interface:** título “Pacotes atribuídos a você”; item “Pacote 07, versão 3, destino: publicação restrita, análise em andamento”.
- **Teclado:** `Tab` até a lista, setas, `Enter`.
- **Foco:** título → item → título do pacote.
- **Resultado:** abre a identificação do pacote e a situação da análise.
- **Vê:** só pacotes atribuídos e, antes da análise satisfatória, só identificação e motivo do bloqueio. **Não vê:** nome e conteúdo do projeto, outros projetos de Lia e outros pacotes.
- **Recuperação:** lista vazia, `review.none`: “Nenhum pacote atribuído a você.” Endereço de outro pacote, `content.not_found`: “Não encontramos este conteúdo.”, sem confirmar que existe. Projeto próprio, `review.own_project`: “Você não pode examinar, testar nem decidir sobre um projeto seu.”, sem abrir o pacote (M19, P11)
- **Referência:** C06, C10; M19, M20.

### RV02 — Conferir a análise

- **Contexto:** pacote congelado, resultado disponível.
- **Interface, Davi:** “Análise: satisfatória” e botão **Abrir teste de revisão**; ou `analysis.inconclusive`: “Análise inconclusiva. O conteúdo e o teste continuam bloqueados até uma nova análise deste pacote.” Análise insatisfatória ou indisponível também bloqueia, com o motivo.
- **Interface, Lia:** no projeto, `analysis.author_inconclusive`: “A análise da versão 3 não chegou a um resultado. Ainda não há decisão. Seu rascunho não mudou.” ou `analysis.author_blocked`: “A análise bloqueou a versão 3: {motivo}. Corrija o rascunho e envie outra versão.”
- **Teclado:** `Tab` entre situação, motivo e ações disponíveis.
- **Foco:** no título; resultado que chega com a tela aberta é anunciado sem mover o foco.
- **Resultado:** situação por escrito, com símbolo.
- **Vê:** Davi e Lia, situação e motivo em linguagem comum. **Não vê:** Davi não recebe conteúdo; Lia não recebe detalhe que exponha a proteção.
- **Recuperação:** Davi volta à lista e aguarda; Lia continua editando. Quem pede nova análise: L03. Não há atalho para abrir o conteúdo.
- **Referência:** C06; M18, M19.

### RV03 — Testar a versão

- **Contexto:** análise satisfatória do pacote exato.
- **Interface:** “Você vai testar a versão 3 em ambiente isolado. O acesso fica registrado.” Botões **Abrir teste de revisão** e, durante o teste, **Encerrar teste**.
- **Teclado:** `Enter`; na mesa, as teclas de JG04 e JG05.
- **Foco:** botão → título da mesa de teste → volta ao botão ao encerrar.
- **Resultado:** `review.test_closed`: “Teste encerrado. Registre sua decisão.”
- **Vê:** Davi, a versão 3. **Não vê:** outras versões ou projetos. Lia e convidados não ganham acesso para jogar.
- **Recuperação:** pacote alterado, `analysis.outdated`: “Este pacote não corresponde ao que foi analisado. O teste foi bloqueado.” Ambiente indisponível, `review.test_unavailable`: “O teste não abriu. Nada foi mostrado.” Nos dois casos, foco no título da mensagem. No segundo, `Tab` até **Abrir teste de revisão** para tentar de novo; no primeiro, Davi volta à lista e aguarda nova análise (L03).
- **Referência:** C06; M17, M19.

### RV04 — Decidir

- **Contexto:** Davi terminou o teste.
- **Interface:** título “Decisão sobre a versão 3, publicação restrita”; grupo **Decisão**, sem marca. **Aprovar** aparece indisponível, com o texto “A aprovação ainda não está disponível no piloto.” **Reprovar** pede **Motivo**, **Onde corrigir** e **O que comprova**.
- **Teclado:** `Tab`, setas e `Espaço`; `Tab` entre campos; **Registrar decisão**, `Enter`; confirmar na sobreposição. A opção indisponível recebe foco, mas não pode ser marcada.
- **Foco:** título → grupo → campos → título da confirmação → título do resultado.
- **Resultado:** `review.rejected`: “Versão 3 reprovada para publicação restrita. O autor já pode ver o motivo.”
- **Vê:** Davi, o texto que Lia vai receber, antes de confirmar. **Não vê:** Davi não recebe outros projetos de Lia. Identidade entre os dois: L05.
- **Recuperação:** sem motivo, `review.reason_required`: “Explique o motivo e onde corrigir.” Foco no primeiro campo vazio. Sem resposta, `review.decision_unknown`: “Não foi possível confirmar a decisão. Seu texto continua aqui.” Foco em **Registrar decisão**; segue a [conferência comum](../aicontext/modulos/acessibilidade.md#retorno-das-ações), e **Continuar** leva ao resultado.
- **Referência:** C07, C10; M20.

### RV05 — Receber a reprovação

- **Contexto:** Lia abre **Meus projetos**, onde o projeto mostra “Versão 3: não aprovada”.
- **Interface:** título “A versão 3 não foi aprovada”; `review.rejected_author`: “Destino pedido: publicação restrita. Motivo: o texto de ajuda da regra Segunda chance pede o telefone de quem joga. Trecho: ‘Informe seu telefone’. Retire o pedido antes de reenviar. Seu rascunho está preservado.” Botões **Corrigir regra**, **Contestar decisão** e **Ver histórico**.
- **Teclado:** setas na lista de projetos, `Enter`; `Tab` entre os três botões.
- **Foco:** item da lista → título da reprovação.
- **Resultado:** Lia sabe a versão, o destino, o motivo, a evidência mínima, o lugar e o que fazer.
- **Vê:** Lia e Davi, o motivo. **Não vê:** demais pessoas não recebem nada; Lia não recebe dados de outros projetos. Identidade entre os dois: L05.
- **Recuperação:** se o motivo não carregar, `review.reason_unavailable`: “Não foi possível abrir o motivo. A decisão e seu rascunho estão guardados.” O foco continua no título; `Tab` até **Tentar de novo**, `Enter`. Se carregar, o motivo e os três botões aparecem na mesma tela, com o foco no título. Se não, a mensagem se repete e o foco fica no botão.
- **Referência:** C10; M18, M20.

### RV06 — Corrigir sem perder o trabalho

- **Contexto:** Lia ativou **Corrigir regra**.
- **Interface:** editor no rascunho atual, regra “Segunda chance”, campo **Texto de ajuda**, com o motivo ao lado.
- **Teclado:** editar; `Tab` até **Salvar**, `Enter`; após a confirmação, `Tab` até **Validar**, `Enter`.
- **Foco:** botão → campo indicado → **Salvar** → **Validar** → título do resultado.
- **Resultado:** `draft.saved` e, depois, `version.created`: “Versão 4 criada.” A versão 3 continua igual no histórico.
- **Vê:** só Lia. **Não vê:** Davi não acompanha a edição.
- **Recuperação:**
  - Rascunho mudou depois do envio, `draft.newer`: “Seu rascunho tem mudanças posteriores à versão 3. Nada foi substituído.”
  - A regra não existe mais, `rule.missing`: “Esta regra não está mais no rascunho.” Foco na lista de regras.
  - Lia pode restaurar a versão 3 como nova revisão do rascunho e continuar dela.
- **Referência:** C02, C08, C10; M15.

### RV07 — Contestar

- **Contexto:** Lia discorda da decisão.
- **Interface:** título “Contestar a decisão sobre a versão 3”; “A decisão continua valendo durante a contestação e fica no histórico.” Campo **Por que você discorda** e botão **Enviar contestação**.
- **Teclado:** `Tab`, digitar, `Tab`, `Enter`.
- **Foco:** título → campo → botão → título do histórico.
- **Resultado:** `dispute.sent`: “Contestação enviada.” O histórico liga a contestação à versão 3 e mantém a decisão original.
- **Vê:** Lia, o próprio texto e a situação. **Não vê:** demais pessoas não recebem nada. Contestar não libera o jogo.
- **Recuperação:** `dispute.unknown`: “Não foi possível confirmar a contestação. Seu texto continua aqui.” Foco em **Enviar contestação**; segue a conferência comum, e **Continuar** leva ao histórico. `Esc` não apaga o texto. Quem responde, em quanto tempo e se cabe reenviar durante a contestação: L04. A interface não promete prazo e, até a decisão, mostra o reenvio como indisponível.
- **Referência:** C10; M18.

### RV08 — Reenviar

- **Contexto:** Lia escolheu corrigir, sem contestação aberta. Versão 4 validada.
- **Interface:** o envio de CR10, com `review.new_analysis`: “A versão 4 passará por nova análise. A decisão sobre a versão 3 não vale para ela.”
- **Teclado:** o de CR10.
- **Foco:** o de CR10, até o título do estado do envio.
- **Resultado:** `review.submitted`, com a versão 4. **Histórico:** “Versão 3: não aprovada, motivo disponível” e “Versão 4: enviada, em análise”.
- **Vê:** Lia, as duas versões. **Não vê:** o revisor da versão 4, antes de análise satisfatória, só recebe a identificação.
- **Recuperação:** reenviar a mesma versão 3, `review.same_version`: “A versão 3 já foi avaliada para este destino. Corrija o rascunho e valide outra versão.” (L04) Nada é enviado. O foco fica no título da mensagem, e **Corrigir regra** leva a RV06, para validar e só então enviar. RV02 só começa com o envio da versão 4 confirmado. Sem resposta no envio, vale CR10.
- **Referência:** C06, C10; M18, M19.
