# ESP-003 — Roteiro de Criar

Consulte ao desenhar ou testar escolha de modalidade, editor, validação, teste e submissão. Faz parte da [ESP-003](003-jornadas-acessiveis.md), que explica os campos e a conferência. Regras em [criação](../aicontext/modulos/criacao.md), limites em [permissões](../aicontext/modulos/permissoes.md), teclas e foco em [acessibilidade](../aicontext/modulos/acessibilidade.md). A revisão continua no [roteiro próprio](003-roteiro-revisao.md). Pessoas e textos são fictícios.

**Situação inicial.** Lia nunca programou, tem conta e abriu **Criar**. Não usa IA em nenhuma etapa. Os passos comuns servem às duas modalidades; CR08 e CR11 usam um projeto em Preview e CR09, outro projeto, privado.

### CR01 — Entrar na conta

- **Contexto:** Lia sem sessão iniciada.
- **Interface:** título “Entre para criar”; “Criar exige uma conta, para guardar seus projetos. Para jogar com um convite, você não precisa de conta.” Botão **Entrar**.
- **Teclado:** `Tab` até **Entrar**, `Enter`.
- **Foco:** título → botão → título de CR02 depois de entrar.
- **Resultado:** `auth.signed_in`: “Você entrou na sua conta.”
- **Vê:** a explicação. **Não vê:** campo de ideia, arquivo ou importação.
- **Recuperação:** `auth.failed`: “Não foi possível entrar. Nenhuma ideia foi enviada. Tente de novo.” Foco no botão. Forma de entrada: #8.
- **Referência:** C01; M14.

### CR02 — Escolher a modalidade

- **Contexto:** conta ativa, nenhum projeto aberto.
- **Interface:** título “Como você quer criar?”; a comparação abaixo, em texto; grupo **Modalidade** com as duas opções no mesmo tamanho e destaque, **nenhuma marcada**; botão **Continuar**. Não há campo de ideia, arquivo ou importação.

| | Preview compartilhado com a equipe | Projeto privado |
| --- | --- | --- |
| Sua ideia | A equipe pode se inspirar em conceitos e mecânicas, inclusive para uso comercial e sem exclusividade, só com seu aceite. Hoje ela não abre nem seleciona projetos (P15) | A equipe não reutiliza |
| Seus textos, nomes, arte, código e arquivos | Continuam seus | Continuam seus |
| Crédito e pagamento | Crédito opcional. Não há royalties automáticos | Não se aplica |
| Quando jogar | Com a regra validada, o aceite vigente e a versão ainda não enviada para revisão, em sala de teste com quem você admitir | Só depois de aprovação humana e publicação restrita. Até lá, nem você joga; existe apenas o teste de revisão autorizado |
| Catálogo | Nunca automático | Nunca automático |

- **Aviso nas duas:** `mode.fixed`: “Por enquanto, a modalidade não pode ser trocada depois.” (P05)
- **Teclado:** `Tab` entra no grupo sem marcar; `Espaço` marca a opção em foco; setas passam à outra e a marcam; `Tab` até **Continuar**, `Enter`.
- **Foco:** título → grupo → **Continuar** → título de CR03.
- **Resultado:** a opção mostra “Marcada”, com símbolo. Marcar não envia nem aceita nada.
- **Vê:** direitos, espera e consequências, antes de escrever. **Não vê:** recomendação ou opção sugerida.
- **Recuperação:** **Continuar** sem escolha, `mode.required`: “Escolha uma das duas modalidades para continuar.” Foco no grupo, ainda sem marca.
- **Referência:** C01; M14.

### CR03 — Confirmar direitos e espera

- **Contexto:** modalidade marcada, nada enviado.
- **Interface, Preview:** título “Preview compartilhado com a equipe”; caixa desmarcada **Aceito que a equipe se inspire nos conceitos e mecânicas deste projeto**; “Você pode retirar o aceite depois. Ele não autoriza pesquisa e não trata dos seus dados pessoais: são decisões separadas. Hoje a equipe não abre nem seleciona projetos, porque essa regra ainda não foi definida.” (P15) Botões **Aceitar e continuar** e **Voltar**.
- **Interface, Projeto privado:** título “Projeto privado”; “Você pode editar, validar e ver a mesa parada. Para jogar, será preciso esperar a revisão. Ainda não há prazo. A revisão não dá à equipe direito de usar sua ideia.” Botões **Continuar** e **Voltar**.
- **Teclado:** no Preview, `Tab`, `Espaço` na caixa, `Tab`, `Enter`. No Projeto privado, `Tab` até **Continuar**, `Enter`.
- **Foco:** título → controles → título de CR04. **Voltar** leva ao grupo de CR02.
- **Resultado:** `consent.recorded`: “Aceite registrado.” ou `project.private_created`: “Projeto privado criado.”
- **Vê:** Lia, o texto e a versão do aceite. **Não vê:** a equipe não recebe conteúdo.
- **Recuperação:** sem marcar a caixa, `consent.required`: “Para criar em Preview, é preciso aceitar. Você também pode voltar e escolher Projeto privado.” Foco na caixa. **Voltar** mantém só a marca feita por Lia. Ao sair de **Criar** antes de confirmar, nada é guardado e a escolha recomeça sem marca.
- **Referência:** C01, C09; M14, M24.

### CR04 — Escolher o ponto de partida

- **Contexto:** modalidade confirmada.
- **Interface:** título “De onde começar?”; grupo com **Exemplo de dados**, **Modelo de cartas** e **Mesa vazia**, cada um com uma frase; botão **Importar arquivo**.
- **Teclado:** `Tab` até o grupo, setas, `Enter`.
- **Foco:** título → grupo → título do editor.
- **Resultado:** `draft.created`: “Rascunho criado a partir do Exemplo de dados.” O cabeçalho mostra a modalidade e “Quem vê este rascunho: só você”.
- **Vê:** só Lia. **Não vê:** demais contas.
- **Recuperação:** arquivo recusado, `import.invalid`: “O arquivo não foi importado: {motivo}. Seu projeto não mudou.” Foco em **Importar arquivo**. Antes da primeira edição, **Voltar** permite outro modelo. Depois dela, trocar o modelo não está disponível (L06), e o projeto fica intacto.
- **Referência:** C01, C02, C11; M14, M15.

### CR05 — Mudar uma regra

- **Contexto:** rascunho aberto, regra “Segunda chance”.
- **Interface:** lista **Regras**; ao abrir uma, campos **Quando**, **Fazer**, **Repetir no máximo**, **Pontuar** e **Texto de ajuda**, e a frase completa da regra. Botões **Comparar**, **Desfazer**, **Salvar** e **Validar**.
- **Teclado:** setas na lista, `Enter` abre; `Tab` até **Quando** e trocar 6 por 5; `Tab` até **Comparar**, `Enter`, `Esc`; `Tab` até **Desfazer**, `Enter`; refazer a troca. Peças na mesa parada são movidas por seleção, destino e confirmação.
- **Foco:** lista → primeiro campo; **Comparar** abre sobreposição e `Esc` volta ao botão.
- **Resultado:** `rule.changed`: “Face que dá a segunda chance: de 6 para 5.” **Desfazer** anuncia `rule.undone`: “Desfeito: a face voltou para 6.”
- **Vê:** diferenças em linguagem comum, só Lia. **Não vê:** projetos alheios; jogadores não recebem a edição em andamento.
- **Recuperação:** desfazer sem nada a desfazer, `rule.nothing_to_undo`: “Não há mudança para desfazer.” O foco fica no botão.
- **Referência:** C02, C08; M15.

### CR06 — Salvar e reabrir

- **Contexto:** edição ainda não salva; o cabeçalho diz “Há mudanças não salvas”.
- **Teclado:** `Tab` até **Salvar**, `Enter`. Para reabrir: **Meus projetos**, setas, `Enter`.
- **Foco:** permanece em **Salvar**; ao reabrir, título do editor.
- **Interface e resultado:** `draft.saved`: “Rascunho salvo.” Ao reabrir, a regra está exatamente como foi salva, com a mesma modalidade.
- **Vê:** só Lia. **Não vê:** outra conta com o endereço recebe `content.not_found`: “Não encontramos este conteúdo.”
- **Recuperação:**
  - `draft.save_unknown`: “Não foi possível confirmar o salvamento. Sua edição continua nesta tela.” Segue a [conferência comum](../aicontext/modulos/acessibilidade.md#retorno-das-ações).
  - Sessão encerrada, `auth.expired`: “Entre de novo para salvar. Sua edição continua nesta tela.” Depois de entrar, o foco volta a **Salvar**.
  - Sair com mudanças não salvas pede confirmação, e `Esc` mantém Lia no editor.
- **Referência:** C02; M15.

### CR07 — Validar

- **Contexto:** Lia apagou o valor de **Repetir no máximo**.
- **Interface:** `validation.failed`: título “1 problema para corrigir”; item “Segunda chance: informe quantas vezes a rolagem extra pode se repetir.” “Nenhuma versão foi criada. Seu rascunho está preservado.” Só se já houver versão válida, acrescenta: “A versão {n} continua disponível.”
- **Teclado:** `Enter` em **Validar**; `Tab` até o item, `Enter`; digitar 1; **Validar** de novo.
- **Foco:** botão → título do resumo → campo com o erro ao lado → título do resultado.
- **Resultado:** `version.created`: “Versão 1 criada.” e o próximo passo da modalidade: CR08 ou CR09. Validar não libera jogo por si só.
- **Vê:** Lia, os próprios erros. **Não vê:** diagnóstico interno.
- **Recuperação:** serviço fora do ar, `validation.unavailable`: “A validação não terminou. Seu rascunho está preservado. Tente de novo.” Foco em **Validar**.
- **Referência:** C03; M15.

### CR08 — Testar o Preview

- **Contexto:** Preview, versão 1 validada.
- **Interface:** título “Testar com amigos”; lista escrita: “Aceite: vigente”, “Versão 1: validada”, “Revisão: não enviada”. Botão **Abrir sala de teste**.
- **Teclado:** `Tab` até o botão, `Enter`; na sala, **Copiar convite**.
- **Foco:** título → botão → título da sala. Os convidados seguem JG01.
- **Resultado:** `test.opened`: “Sala de teste aberta com a versão 1.” Editar cria nova revisão do rascunho; validá-la gera a versão 2, para outra partida. A atual continua na 1.
- **Vê:** convidados, o jogo e a própria visão. **Não vê:** convidados não recebem rascunho nem ficha; Lia não recebe segredo alheio.
- **Recuperação:** **Abrir sala de teste** fica indisponível, mas focável, e diz a condição que falta. `test.consent_withdrawn`: “O aceite foi retirado. Novos testes não estão disponíveis.” `test.invalid`: “Valide a regra antes de testar.” `test.submitted`: “A versão 1 foi enviada para revisão e não pode ser testada. Outra versão pode, se estiver validada e não enviada.” (P14) Versão reprovada também não é testável. O rascunho não muda.
- **Referência:** C04, C08; M05, M08, M16.

### CR09 — Preparar o Projeto privado

- **Contexto:** Projeto privado, versão validada.
- **Interface:** título “Seu projeto está fechado”; `private.not_playable`: “Você ainda não pode jogar esta versão nem convidar pessoas. Ela precisa de aprovação humana e publicação restrita.” Botões **Ver mesa parada** e **Preparar envio**. Não há botão de jogar nem convite para trocar de modalidade.
- **Teclado:** `Tab`, `Enter`; na mesa parada, `Tab` entre zonas, setas dentro delas e `Esc` para sair.
- **Foco:** título → botão → título da mesa parada → volta ao botão.
- **Resultado:** “Imagem da mesa, sem jogadas.”
- **Vê:** só Lia. **Não vê:** os demais recebem `content.not_found`, igual a um projeto inexistente.
- **Recuperação:** por sala, SDK ou MCP, **Lia** recebe `private.not_playable`, mesmo como anfitriã, e segue por **Preparar envio**. **Qualquer outra pessoa** recebe só `content.not_found` nos mesmos canais.
- **Referência:** C05; M05, M15, M17.

### CR10 — Enviar para revisão

- **Contexto:** versão 3 validada, em qualquer das modalidades.
- **Interface:** título “Enviar a versão 3”; grupo **Destino**, sem marca: **Publicação restrita** ou **Catálogo**; “A versão 3 ficará congelada. Mudanças criam outra versão, com nova análise. A aprovação ainda não está disponível no piloto: a versão pode ser analisada e reprovada, mas não publicada.” (P06, P07) No Preview: “Depois do envio, você e seus convidados não poderão testar esta versão. Só haverá o teste de revisão.” (P14)
- **Teclado:** `Tab`, `Espaço`, `Tab` até **Enviar versão 3**, `Enter`; confirmar na sobreposição.
- **Foco:** título → grupo → botão → título da confirmação → título do estado do envio.
- **Resultado:** `review.submitted`: “Versão 3 enviada. Destino pedido: publicação restrita. Você pode continuar editando o rascunho.”
- **Vê:** Lia e, conforme M19, o revisor atribuído. **Não vê:** demais pessoas e equipe editorial, nas duas modalidades (P15).
- **Recuperação:** sem destino, `review.destination_required`: “Escolha um destino.” Foco no grupo. Sem resposta, `review.submit_unknown`: “Não foi possível confirmar o envio. Vamos conferir antes de permitir outro.” Foco em **Enviar versão 3**, indisponível; segue a conferência comum. Se foi recebida, surge `review.submitted`, uma só vez, e **Continuar** leva ao estado do envio. Se não foi, `review.not_submitted`: “A versão 3 não foi enviada nem congelada. Tente de novo.”, com o botão liberado.
- **Referência:** C06, C07, C10; M18, M19.

### CR11 — Retirar o aceite

- **Contexto:** ficha de um Preview com aceite vigente.
- **Interface:** **Retirar aceite** abre “Retirar o aceite deste projeto?”: “Novas seleções e novos testes deixam de ser possíveis. Seus dados não são apagados, a modalidade não muda e sua participação em pesquisa não é alterada.”
- **Teclado:** `Enter`, `Tab` até **Confirmar retirada**, `Enter`; `Esc` cancela.
- **Foco:** botão → título da sobreposição → título da ficha.
- **Resultado:** `consent.withdrawn`: “Aceite retirado. Você pode continuar editando.”
- **Vê:** Lia, aceites e retiradas. **Não vê:** a equipe não acessa o projeto.
- **Recuperação:** sem resposta, `consent.withdraw_unknown`: “Não foi possível confirmar a retirada. Vamos conferir.” A ficha mostra “em conferência”, e novos testes e seleções ficam bloqueados até a confirmação. A sobreposição fecha e o foco volta a **Retirar aceite**; segue a conferência comum, na própria ficha. Efeito sobre testes em andamento: P04.
- **Referência:** C09; M16, M24.
