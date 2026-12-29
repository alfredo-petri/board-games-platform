# Criação

Consulte ao trabalhar em autoria, versões, direitos, revisão, publicação ou assistência de IA. **Situação: regras do piloto especificadas, nada implementado.** Quem pode o quê está em [permissões](permissoes.md); vocabulário e pendências (P01 a P15), na [ESP-001](../../specs/001-piloto.md). Teclado, foco, avisos e textos: [acessibilidade](acessibilidade.md).

## Escolha da modalidade

Criar exige conta. Antes de receber texto, arquivo ou importação, a interface apresenta as duas opções com o mesmo destaque, sem nenhuma marcada, e explica as consequências. Sem escolha, nenhum conteúdo é recebido.

| | Preview compartilhado com a equipe | Projeto privado |
| --- | --- | --- |
| Uso pela equipe | Inspiração comercial não exclusiva, só em conceitos e mecânicas, após aceite explícito. O que a equipe pode abrir: P15 | Nenhum reaproveitamento |
| Textos, nomes, arte, código e arquivos do autor | Continuam do autor; o aceite não os inclui | Continuam do autor |
| Crédito e pagamento | Crédito opcional; sem royalties automáticos, e isso é avisado antes | Não se aplica |
| Primeira partida | Assim que a versão for validada, com convidados | Só após aprovação humana e publicação restrita, inclusive para o autor |
| Catálogo | Nunca automático | Nunca automático |

- O aceite registra versão do texto, data, projeto e retirada. A ficha do projeto fica acessível ao autor e guarda origem, versões, aceites, testes e custos conhecidos; não guarda conversa, voz, vídeo nem prompts brutos.
- A retirada impede novas seleções. Não apaga dados, não muda a modalidade e não tem outro efeito presumido (P04, P05).
- São decisões separadas, cada uma com seu próprio registro: **autorização editorial**, **tratamento de dados pessoais** e **participação em pesquisa**. Aceitar ou retirar uma não altera as outras.

## Operações

Cada operação produz um resultado e não concede a seguinte.

| Operação | Usa | Produz | Não permite |
| --- | --- | --- | --- |
| Edição | Rascunho próprio, componentes e parâmetros | Nova revisão do rascunho, reversível | Alterar partida ou versão existente |
| Validação | `GameSpec` declarativo | Versão válida ou erros por campo | Jogar, publicar ou executar código |
| Visualização estática | Componentes e regra do rascunho | Imagem da mesa, sem jogadas | Executar turno, sorteio ou efeito |
| Execução de cenários | Versão validada e não submetida de Preview (P14), aceite vigente e resultados controlados | Caso reproduzível | Rodar Projeto privado não publicado |
| Teste de Preview | Versão validada e não submetida (P14), aceite vigente e pessoas admitidas | Partida de teste e resultado na ficha | Catálogo, arquivos livres ou código |
| Análise | Pacote congelado | Satisfatória, insatisfatória ou inconclusiva | Teste humano, se não for satisfatória |
| Teste de revisão | Pacote atribuído, com análise satisfatória | Registro do revisor | Acesso antecipado do autor ou de convidados |
| Publicação restrita | Decisão humana para versão e audiência | Versão jogável por essa audiência | Entrar no catálogo |
| Catálogo | Outra decisão humana, para esse destino | Versão listada para o piloto | Listar rascunho, teste ou versão restrita |

**Simulação de variação** não faz parte da autoria: acontece em uma sala, sobre uma partida, e está em [mesa](mesa.md).

## Edição e versões

- O editor visual é completo sem IA: definir condição, ação e pontuação, comparar, desfazer, salvar e reabrir. Começa de um modelo combinável ou de uma mesa vazia.
- Editor, SDK e ferramentas de agente alteram o mesmo rascunho, com as mesmas permissões.
- Uma regra inválida mantém a edição e aponta o campo. A última versão válida continua disponível.
- Versão é imutável. Mudar uma regra cria outra; partidas e pacotes anteriores continuam com a versão que fixaram.
- A validação recusa versão incompatível, referência inválida, ciclo sem limite, código e recurso não autorizado.
- O autor indica quais parâmetros podem variar. O que não for indicado não varia.

## Revisão e publicação

```text
versão validada → submetida (congelada) → análise → teste de revisão → decisão
                                            │                           ├─ aprovada: restrita ou catálogo
                                            └─ insatisfatória ou        └─ reprovada → correção ou contestação
                                               inconclusiva: bloqueada
aprovada → suspensa
```

O caminho é o mesmo para as duas modalidades. Aprovar para qualquer destino só fica disponível depois de P07; publicação restrita depende também de P06.

1. **Congelar.** O pacote submetido tem identificação própria. Qualquer mudança invalida a análise e exige novo envio.
2. **Analisar.** Ferramentas especializadas conferem manifesto, dependências, arquivos, limites e isolamento. Falha, ferramenta indisponível ou resultado inconclusivo bloqueiam o teste humano, e o conteúdo não é aberto para contornar o bloqueio. Código externo é recusado sem ser executado. Material privado não vai a IA externa por padrão.
3. **Testar.** Só o revisor atribuído, em ambiente isolado, com acesso mínimo e auditado.
4. **Decidir.** Uma pessoa aprova ou reprova **aquela versão para aquele destino**. Restrita e catálogo são decisões distintas.
5. **Reprovar com saída.** O autor recebe motivo, evidência mínima e caminho para corrigir, contestar ou reenviar. O rascunho não se perde. O reenvio passa por nova análise.
6. **Suspender.** Versão insegura deixa de iniciar partidas e seus links perdem efeito. A última versão segura já aprovada continua disponível. Quem suspende e o efeito em partidas em andamento e no histórico: P07.

Aprovar a segurança não dá à equipe direito de usar a ideia.

## Assistência de IA

- Opcional e só no aplicativo desktop. O cliente fala direto com o provedor autorizado pelo titular; a chave fica no cofre local ou na memória.
- O titular inicia cada uso e vê antes destino, campos enviados e custo. Não há uso em segundo plano, pela equipe, por jogos ou na moderação.
- A resposta é uma **proposta**: mostra suposições e diferenças, passa pela mesma validação e só entra no rascunho se for aceita. Pode ser desfeita.
- Sem cota, conexão ou resposta válida, o rascunho fica como estava e o trabalho segue manual. Não há troca de provedor nem cobrança automática.
- Os limites durante a partida estão em [mesa](mesa.md).

## Como verificar

Confirme que nenhum conteúdo chega ao servidor antes da escolha, que o Projeto privado recusa jogo e execução em todos os canais, que alterar um pacote derruba a análise e que cada decisão aponta para uma única versão e um único destino. Cenários: [C01 a C11 e T02](../../specs/001-cenarios-criar.md). Percursos: [Criar](../../specs/003-roteiro-criar.md) e [revisão](../../specs/003-roteiro-revisao.md).
