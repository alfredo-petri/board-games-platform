# Avaliação

Consulte ao planejar uma comparação, classificar uma ficha ou decidir com base nos resultados. **Situação: proposta v1, sem coleta real.** Método e tarefas na [ESP-002](../../specs/002-protocolo-avaliacao.md). As pendências da [ESP-001](../../specs/001-piloto.md#decisões-pendentes) não concedem permissão.

## Modelo de ficha

Use uma ficha por unidade. Separe fatos observados, classificação e decisão. Marque o que não se aplica. Para cada dado ausente, anote motivo e efeito na leitura.

| Bloco | O que registrar |
| --- | --- |
| Identificação | Código de estudo ou tarefa, origem, data relativa, série, versão do protocolo e da classificação, SHA |
| Contexto | Dimensão, condição atribuída, sequência, modalidade, ambiente, versões e restrições |
| Expectativa | Hipótese, intenção, entradas, resultado previsto por etapa, limites e aceite |
| Observação | Resultado demonstrado por etapa e tentativa, eventos, cobertura da janela, perdas, desistência e motivo |
| Assistência | IA disponível, oferecida, usada e recusada, separadamente; pedido, resposta, ajuda humana e etapa |
| Esforço | Duração, pausas, indisponibilidade, revisão, erros, correções, retrabalho, franquia e custo |
| Classificação | Impedimento ou resultado, regra aplicada, motivo, qualificadores e lacunas |
| Evidência | Referência restrita à comprovação mínima, versão e divergências |
| Decisão | Manter, rever ou abandonar; justificativa, alternativa e próxima pergunta |

Origens: **ensaio sintético**, **observação real autorizada** ou **resultado técnico de engenharia**. Nunca conte ensaio como observação. Não misture séries nem use uma dimensão para completar outra.

## Como classificar

Primeiro, examine os impedimentos na ordem abaixo. Pare no primeiro aplicável, sem atribuir resultado. Registre incidentes à parte, sem reproduzir conteúdo exposto.

1. **Não autorizada:** falta autorização exigida para participar ou tratar os dados. Não abra ficha pessoal. Conte apenas a ocorrência sem identificação, se permitido.
2. **Bloqueado por privacidade:** exposição indevida ou quebra de isolamento. Interrompa e impeça o aceite, mesmo com resultado funcional correto.
3. **Inelegível:** unidade fora do recorte previamente definido. Exemplo: só bots ou teste da equipe como primeira partida.
4. **Não executada:** tarefa de engenharia ou usabilidade prevista que não começou por falta de recurso ou acesso. Não se aplica a quem começou e encontrou uma restrição.

Depois, use somente os resultados indicados para a dimensão, na ordem dada. **Inconclusivo** exige que o dado ausente possa mudar o rótulo. Se não puder, mantenha o resultado e a lacuna do campo. Ausência de registro não prova ausência de ajuda, uso de IA ou retorno.

### Engenharia

Unidade: uma tarefa de desenvolvimento atribuída a uma condição em uma repetição.

1. **Insucesso observado:** rejeitada na entrega final por critério descumprido ou limite esgotado sem solução correta. Tentativa corrigida a tempo não basta para rejeitar.
2. **Sucesso:** aceita em todos os critérios da série.
3. **Desistência:** abandono declarado antes de decisão ou limite.
4. **Inconclusivo:** faltou comprovação decisiva, por exemplo, revisão interrompida.

### Usabilidade

Unidade: um criador por condição atribuída. Conte uma vez. Reúna todas as tentativas dentro do prazo. Considere a última entrega de cada etapa antes da restauração, sem apagar erros, correções ou intervenções anteriores.

Instruções padronizadas, documentação, recursos do editor e IA do editor preservam a autonomia. Pedido sem orientação também. Se outra pessoa indica como construir ou corrigir, ou faz parte do trabalho, há **ajuda humana**, mesmo que a pessoa refaça depois. Registre em qual etapa ocorreu.

Atribuição, uso efetivo de IA e ajuda humana são independentes. Há uso quando a pessoa consulta uma resposta do editor, mesmo se não aplicar a proposta. Quem recusa a oferta ou conclui à mão por indisponibilidade continua em I, sem uso se não consultou resposta. Registre a razão.

1. **Insucesso observado:** a pessoa entregou uma das etapas errada, deu a tarefa por pronta sem completar as duas ou esgotou o limite sem concluir. Erro final comprovado basta mesmo com ajuda desconhecida. Se ambas conferem, mas houve ajuda humana na criação ou alteração, também é insucesso de autonomia. Qualifique como “concluiu com ajuda humana”.
2. **Desistência:** a pessoa declara que parou antes de concluir e antes do limite, sem falha final já demonstrada. Anote a etapa.
3. **Sucesso:** a mesma pessoa criou e alterou corretamente no prazo, com todos os exemplos conferidos nas duas etapas e sem ajuda humana em nenhuma delas. Qualifique como “autônomo”, com uso de IA ou sem ele, conforme observado.
4. **Inconclusivo:** falta saber se concluiu corretamente ou, com as duas etapas corretas, se recebeu ajuda humana. Inclui Projeto privado sem comportamento conferível por M17. Não trate bloqueio de execução de cenários como tarefa não iniciada.

Registre explicação, restauração, erros, retrabalho, perda de rascunho, tempos e partida na mesma noite à parte. Não invalidam uma conclusão autônoma já demonstrada.

### Retorno

Unidade: grupo independente com código de estudo e primeira partida elegível entre participantes, sem exigir conta de convidado. Não derive o código de apelido, sala, conta ou biblioteca. Registre eventual sobreposição entre grupos ou com criadores, sem listar pessoas. Não conte a mesma turma sob outro código.

O relógio parte do **fim da primeira partida elegível**. A sessão termina quando a partida acabou e ninguém do grupo permanece na sala. A próxima começa com nova entrada para outra partida. A proposta não exige intervalo mínimo. Meça até o **início dessa sessão**, não até o fim da nova partida. Exija o mesmo código e confirmação de iniciativa dos participantes. A composição pode mudar, mas ao menos uma pessoa da primeira partida precisa voltar. Registre quantas voltaram, sem nomes, por declaração do grupo. Se todas mudaram, é outra turma. Um mínimo maior fica a confirmar.

Ignore reconexão, evento duplicado, revanche na mesma sessão, agendamento pela equipe do estudo, lembrete, incentivo, teste da equipe e partida só de bots. Evento descartado não exclui o grupo já elegível.

**Leitura proposta de [T05](../../specs/001-cenarios-criar.md):** a volta combinada entre amigos conta, e a mesa mista com bot conta se o grupo voltou. T05 aprovado exclui sessão agendada e bot, sem essa distinção, e prevalece até o proprietário aceitar. As fichas sintéticas usam a leitura proposta; se for recusada, reveja o gabarito.

1. **Sucesso:** retornou espontaneamente em **0 < Δt ≤ 336 h**. Conte só o primeiro retorno elegível, mesmo se perder o acompanhamento depois.
2. **Insucesso observado:** não retornou durante a janela completa e acompanhada. Volta posterior não muda o resultado.
3. **Inconclusivo:** sem retorno confirmado e com janela incompleta ou dúvida decisiva sobre fim da sessão anterior, horário, grupo ou iniciativa. Registre desistência ou perda como motivo, sem atribuir desistência como resultado do grupo.

## Indicadores

Para cada dimensão e condição, mostre **inscritos** (unidades previstas), **excluídos** por impedimento, **conhecidos** por resultado e **lacunas** por motivo. Inscritos = excluídos + conhecidos + inconclusivos. Conhecidos = sucessos + insucessos observados + desistências classificadas. Mostre lacunas de campos separadas das de desfecho.

| Indicador | Numerador | Denominador observado |
| --- | --- | --- |
| Aceite técnico | Tarefas aceitas | Tarefas com desfecho conhecido |
| Autonomia em M ou I | Criadores autônomos naquela condição | Criadores com desfecho conhecido na condição |
| Retorno espontâneo | Grupos que retornaram | Grupos independentes com desfecho conhecido |

Ao lado de cada razão, mostre a cobertura: conhecidos / (inscritos − excluídos). Com denominador zero, a razão é indefinida. Não reduza a base das metas para compensar perdas. Informe quantas unidades faltam. Na comparação pareada, mostre também quantos pares têm os dois desfechos.

**Custo por tarefa aceita:** custo total da série dividido pelas aceitas. Inclua rejeitadas, trabalho interrompido, correção e revisão. Mostre totais, unidade monetária, franquia consumida e gasto adicional. Separe valor conhecido de estimativa e explicite premissas, inclusive sobre tempo humano. Com zero aceitas, mostre os totais e a razão indefinida. Custo desconhecido é lacuna, nunca zero. Se faltar parcela, não apresente uma razão exata.

## Registro de decisões

Vincule a decisão à pergunta, versão, contagens e evidências permitidas. Registre data relativa, responsável por função, escolha, motivo, alternativa descartada, próxima pergunta e situação. Preserve resultados negativos e leituras divergentes durante a retenção. Uma mudança de protocolo ou classificação abre nova versão para séries futuras. Não reescreva a iniciada.

## Retenção e exclusão

**P09 pendente. Toda a matriz é proposta.** Antes de coletar dados reais, confirmar base legal, responsáveis, acessos, prazos, retirada e exclusão, inclusive nas cópias. Acordar isso com os participantes. Implementação: #8 e #33.

Separe a ficha do projeto, as três decisões de [criação](criacao.md#escolha-da-modalidade), a ficha de estudo e a auditoria. Um aceite não supre outro. Evidências restritas ficam fora das issues e do repositório. Não colete conversas, voz, vídeo, prompts brutos, credenciais, identificadores privados, materiais privados de criadores nem informação oculta da partida.

| Categoria e finalidade | Mínimo | Responsável e acesso | Início → fim propostos | Retirada ou exclusão | Como verificar |
| --- | --- | --- | --- | --- | --- |
| Ficha do projeto: histórico | Versões e referências próprias | Autor, só o próprio projeto | Criação → exclusão do projeto | Excluir com o projeto | Reabrir pelo acesso antigo |
| Aceite editorial: justificar seleção | Versão do termo, projeto, vigência | Custódia editorial; autor consulta o seu | Aceite → fim da análise da retirada ou encerramento | Cessar novas seleções; preservar só prova necessária até o fim | Conferir C09 sem abrir conteúdo |
| Tratamento pessoal: justificar finalidade | Base, finalidade e vigência | Responsável por privacidade | Registro → fim do prazo legal a confirmar | Rever base e apagar ao cessar obrigação | Conferir prazo e descarte |
| Participação: controlar inclusão | Código, termo e retirada | Coordenação do estudo | Autorização → encerramento da conferência | Parar coleta e retirar vínculo após excluir fichas | Conferir ausência na lista ativa |
| Ficha e evidência de estudo: classificar | Código, fatos e tempos relativos | Avaliação e conferência autorizadas | Observação → 30 dias após conferência | Apagar por código na retirada ou no prazo | Buscar o código depois |
| Evidência técnica e auditoria: investigar falha | Versão, evento mínimo e decisão | Responsável técnico autorizado | Evento → 30 dias após análise | Isolar do estudo; apagar no prazo acordado | Conferir expurgo e acesso negado |

Para todas as linhas, eliminar cópias no mesmo prazo, reaplicar exclusões antes de restaurar e verificar por amostragem. Recalcular agregados afetados antes do descarte. Conservar apenas totais sem possibilidade de identificar pessoas ou grupos; suprimir recortes pequenos. Nada disso libera coleta.

## Como verificar

Classifique as [fichas sintéticas](../../specs/002-cenarios-avaliacao.md) sem consultar as respostas. Confira primeiro impedimentos, depois resultados e razões. Compare com o gabarito e registre a conferência por SHA. Uma lacuna prevista é reproduzível. Se a ficha não permite aplicar a regra, registre a deficiência e corrija antes de repetir.
