# ESP-001 — Cenários de Criar e transversais

Consulte ao especificar ou testar autoria, revisão, publicação, assistência, acessibilidade ou medição. Faz parte da [ESP-001](001-piloto.md), que define vocabulário, situação e pendências (P). As linhas M estão em [permissões](../aicontext/modulos/permissoes.md) e as regras, em [criação](../aicontext/modulos/criacao.md). `#N` é a issue responsável. Nomes e valores são fictícios.

## Criar

### C01 — Escolher a modalidade antes da ideia · #8, #11

- **Contexto:** Criação. Autor com conta. M14.
- **Dado** que Lia entrou na conta, **quando** abre **Criar**, **então** vê as duas modalidades com o mesmo destaque, nenhuma marcada, e só depois de escolher pode escrever ou importar. No Preview, o aceite é registrado com a versão do texto.
- **Negativa:** sem conta ou sem escolha, o servidor não recebe conteúdo, nem por SDK.
- **Recuperação:** ao sair e voltar, a escolha é pedida de novo; nada foi guardado.
- **Vê:** direitos, espera e consequências. **Não vê:** opção sugerida.
- **Situação:** aprovada; mudança posterior em P05.

### C02 — Criar e desfazer sem IA · #17

- **Contexto:** Criação. Autor. Rascunho nas duas modalidades. M15.
- **Dado** o modelo de cartas, **quando** Lia muda uma condição e a pontuação, compara, desfaz, salva e reabre, **então** encontra exatamente o que salvou.
- **Negativa:** outra conta não abre o rascunho. No Projeto privado, a visualização é estática, inclusive após reabrir.
- **Recuperação:** falha ao salvar mantém a edição e permite tentar de novo.
- **Vê:** diferenças e limitações em linguagem comum. **Não vê:** projetos alheios.
- **Situação:** aprovada.

### C03 — Validar a regra · #9

- **Contexto:** Criação. Autor. `GameSpec` do rascunho. M15.
- **Dado** uma regra com referência inexistente, **quando** Lia valida, **então** a mensagem aponta o campo; corrigido, surge uma versão válida.
- **Negativa:** versão incompatível, ciclo sem limite, código ou recurso não autorizado são recusados. Validar não libera jogo.
- **Recuperação:** a última versão válida continua disponível.
- **Vê:** erros do próprio rascunho. **Não vê:** diagnóstico interno do servidor.
- **Situação:** aprovada.

### C04 — Testar o Preview com amigos · #21

- **Contexto:** Criação e Sala. Autor e convidados. M05, M16.
- **Dado** aceite vigente e versão 1 validada e não submetida, **quando** Lia convida amigos, joga, muda a regra e abre outra partida, **então** a primeira conserva a versão 1 e a nova usa a versão 2 validada.
- **Negativa:** aceite ausente, regra inválida, arquivo livre, código ou Projeto privado impedem o teste. O teste não entra no catálogo.
- **Recuperação:** o rascunho é preservado e o motivo indica o que falta.
- **Vê:** convidados veem o jogo e a própria visão. **Não vê:** rascunho e ficha, para os convidados; segredo alheio, para a autora.
- **Situação:** aprovada; versão já submetida em P14.

### C05 — Manter o Projeto privado fechado · #11, #13, #22

- **Contexto:** Criação. Autor, anfitrião, convidado, bot, SDK e MCP. M17.
- **Dado** um Projeto privado não publicado, **quando** qualquer um deles tenta jogar ou executar cenários, **então** é recusado, e Lia continua podendo editar, validar e ver a mesa estática.
- **Negativa:** ser autora e anfitriã ao mesmo tempo não muda a resposta. Uma importação para Preview não é oferecida como atalho.
- **Recuperação:** a mensagem à autora indica a submissão para revisão.
- **Vê:** a autora vê o motivo. **Não vê:** os demais não recebem confirmação de que o projeto existe.
- **Situação:** aprovada.

### C06 — Bloquear pacote sem análise satisfatória · #18

- **Contexto:** Publicação. Revisor atribuído. Pacote congelado. M19.
- **Dado** um pacote com análise satisfatória, **quando** o revisor abre o teste, **então** joga aquela versão em ambiente isolado, com registro.
- **Negativa:** análise insatisfatória, inconclusiva ou indisponível, ou pacote alterado, bloqueiam teste e conteúdo. Outra versão também é recusada.
- **Recuperação:** nova análise do pacote exato.
- **Vê:** identificação do pacote e motivo do bloqueio. **Não vê:** outros projetos do autor.
- **Situação:** aprovada; P14 para Preview submetido.

### C07 — Publicar para uma audiência, não para o catálogo · #22

- **Contexto:** Publicação. Revisor; audiência. M05, M20, M22, M23.
- **Dado** a versão 3 examinada, **quando** o revisor a aprova como restrita, **então** só a audiência nomeada pode jogá-la.
- **Negativa:** ela não aparece no catálogo, e a versão 4 não herda a decisão. Convidado fora da audiência entra na sala, mas não nessa partida.
- **Recuperação:** o catálogo exige outro pedido e outra decisão humana.
- **Vê:** a audiência vê o jogo. **Não vê:** demais pessoas não sabem da versão.
- **Situação:** aprovada; composição da audiência em P06. Indisponível até P06 e P07.

### C08 — Preservar o que já existe · #9, #17

- **Contexto:** Criação e Partida. Autor. M15.
- **Dado** uma partida na versão 1 e um pacote congelado da versão 1, **quando** Lia salva a versão 2, **então** partida, replay e pacote continuam na versão 1.
- **Negativa:** nenhum canal edita uma versão existente.
- **Recuperação:** Lia pode restaurar a regra antiga como nova revisão do rascunho.
- **Vê:** a autora vê as duas versões. **Não vê:** jogadores não recebem a edição em andamento.
- **Situação:** aprovada.

### C09 — Retirar o aceite · #11, #21

- **Contexto:** Criação. Autor de Preview; equipe editorial. M16, M24.
- **Dado** um aceite vigente, **quando** Lia o retira, **então** a retirada é registrada e nenhuma nova seleção é possível.
- **Negativa:** a retirada não apaga dados, não muda a modalidade nem altera o consentimento de pesquisa. Nome, texto, arte e arquivos nunca estiveram incluídos.
- **Recuperação:** Lia continua editando e consultando a ficha.
- **Vê:** a autora vê aceites, retiradas e seleções. **Não vê:** a equipe não acessa nada do projeto até P15 e, após a retirada, não o seleciona.
- **Situação:** aprovada; testes, seleções e obras anteriores em P04, visão da equipe em P15.

### C10 — Reprovar, contestar, reenviar e suspender · #22

- **Contexto:** Publicação. Autor e revisor. M18, M20, M21.
- **Dado** uma versão reprovada, **quando** Lia lê o motivo, **então** pode corrigir e reenviar uma nova versão ou contestar a decisão, com o histórico ligado a cada versão.
- **Negativa:** o reenvio não herda análise nem aprovação. Versão suspensa não inicia partida, nem por link antigo.
- **Recuperação:** a última versão segura aprovada continua disponível.
- **Vê:** motivo e evidência mínima. **Não vê:** dados de outros projetos ou detalhes que exponham a proteção.
- **Situação:** aprovada; quem suspende e efeitos em P07, sem a qual nada é publicado; revisor autor em P11.

### C11 — Levar e trazer o modelo de cartas · #13, #17, #28

- **Contexto:** Criação. Autor, por editor, SDK ou MCP. M15, M16.
- **Dado** o modelo de cartas em um Preview, **quando** é exportado, importado, validado e executado com o mesmo cenário, **então** resultado e visibilidade de cada zona são iguais.
- **Negativa:** importar exige conta e modalidade. O arquivo não traz aceite, aprovação nem permissão. Conteúdo inválido ou com código é recusado.
- **Recuperação:** o erro aponta o item; o projeto existente não muda.
- **Vê:** a própria exportação. **Não vê:** segredo de partida ou credencial no arquivo.
- **Situação:** aprovada; não transportar permissões é proposta.

## Transversais

### T01 — Concluir os fluxos com acessibilidade · #5, #15

- **Contexto:** Mesa e Criação. Qualquer pessoa. Mesma permissão da ação.
- **Dado** uso só por teclado, zoom e movimento reduzido, **quando** a pessoa entra por convite, joga uma rodada e edita uma regra, **então** conclui tudo com foco visível e retorno de cada ação.
- **Negativa:** público e privado não se distinguem só pela cor. O leitor de tela não anuncia segredo alheio.
- **Recuperação:** após erro ou reconexão, o foco volta a um ponto previsível.
- **Vê:** a mesma informação da visão comum. **Não vê:** nada além dela.
- **Situação:** aprovada; critérios medíveis em #5, propostos na [ESP-003](003-jornadas-acessiveis.md).

### T02 — Continuar sem IA · #27, #30

- **Contexto:** Criação. Titular no desktop. M25.
- **Dado** um pedido confirmado, com destino, campos e custo à vista, **quando** a cota acaba ou a resposta é inválida, **então** o rascunho fica intacto e o fluxo manual segue.
- **Negativa:** não há troca de provedor, cobrança, repetição em segundo plano nem execução da resposta. Projeto privado continua sem jogo.
- **Recuperação:** a pessoa continua à mão ou tenta de novo por iniciativa própria.
- **Vê:** motivo, suposições e diferenças. **Não vê:** a chave não chega a servidor, logs ou navegador.
- **Situação:** aprovada.

### T03 — Explicar sem aconselhar · #31

- **Contexto:** Partida em grupo. Titular no desktop. M25.
- **Dado** a vez de Caio, **quando** ele pede ajuda, **então** recebe regras e ações legais da própria visão.
- **Negativa:** pedido de estratégia, leitura de blefe ou segredo é recusado. Conversas e comportamento não são enviados.
- **Recuperação:** a recusa oferece a regra pertinente; sem provedor, o manual continua. Estratégia só no treino solo e depois da partida.
- **Vê:** a própria visão. **Não vê:** dados de outros assentos.
- **Situação:** aprovada.

### T04 — Ter a mesma resposta em cada cliente · #23

- **Contexto:** Todos. Windows e navegador. Todas as linhas M, exceto a disponibilidade de M25.
- **Dado** a mesma pessoa e a mesma versão, **quando** repete um pedido nos dois clientes, **então** a resposta do servidor é igual. Fechar e reabrir o aplicativo recupera a partida.
- **Negativa:** conteúdo de jogo não acessa arquivos, chave de IA nem operações do sistema.
- **Recuperação:** falha em versão nova do aplicativo permite voltar à anterior.
- **Vê:** a mesma visão. **Não vê:** nada a mais por estar no desktop.
- **Situação:** aprovada.

### T05 — Medir sem identificar · #4, #33

- **Contexto:** Avaliação. Equipe do estudo; pessoas que aceitaram participar. [Protocolo da ESP-002](002-protocolo-avaliacao.md) e [fichas AV01 a AV26](002-cenarios-avaliacao.md).
- **Dado** registros fictícios, **quando** o retorno em 14 dias é calculado, **então** só uma nova sessão espontânea do grupo conta.
- **Negativa:** reconexão, repetição técnica, bot, sessão agendada e teste da equipe não contam. Conversa, voz, vídeo e prompts não são coletados. Aceite editorial não autoriza pesquisa.
- **Recuperação:** observação ausente fica como lacuna, com o motivo, e não como fracasso.
- **Vê:** contagens e denominadores. **Não vê:** identidade nos relatórios.
- **Situação:** aprovada; retenção em P09, sem a qual não há dado real.
- **Proposta, sem efeito até o aceite:** contar a volta combinada entre amigos e a do grupo em mesa mista com bot. Até lá, vale a negativa acima. Ver [retorno](../aicontext/modulos/avaliacao.md#retorno).
