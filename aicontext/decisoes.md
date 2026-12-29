# Decisões

Consulte antes de rever uma escolha. Uma decisão substituída aponta para a sucessora.

| Data | Decisão | Alternativa e motivo | Situação |
| --- | --- | --- | --- |
| 2026-12-26 | MVP independente da Steam | Integrar desde o início atrasaria a validação | Aprovada |
| 2026-12-26 | Rust, PostgreSQL com JSONB, React, TypeScript e Electron | Tauri depende do WebView de cada sistema, o que varia o ambiente dos jogos | Aprovada |
| 2026-12-26 | `GameSpec` declarativo antes de código de terceiros | Gerar código para toda ideia aumenta risco e custo de revisão | Aprovada |
| 2026-12-26 | Repositório público, com CI e CD no GitHub desde o início | Suíte e build locais disputam o servidor compartilhado; executores padrão são gratuitos em repositório público | Aprovada |
| 2026-12-26 | Testes de interface na `main`, depois do merge | Em cada PR, atrasariam o ciclo sem proteger usuário real | Aprovada até haver produção; [regra](testes.md) |
| 2026-12-26 | Agente principal governa; subagentes implementam, testam e corrigem | Uma sessão única mistura decisão e execução e perde contexto | Aprovada; [papéis](agentes.md) |
| 2026-12-26 | Adiar Valkey, NATS e LiveKit próprio | Consomem memória permanente antes de existir uso | Proposta |
| 2026-12-26 | Uma revisão por PR comum e duas nas áreas críticas | Mais revisões em todo PR consomem cota sem risco que justifique | Proposta |
| 2026-12-27 | Repositório sem licença por enquanto | Licença permissiva deixaria terceiros venderem uma cópia da plataforma | Aprovada |
| 2026-12-27 | Material privado em submódulo, nunca exigido pela CI pública | Exigir o submódulo pediria credencial nos jobs e exporia sua estrutura | Aprovada; [contrato](../specs/000-fundacao.md) |
| 2026-12-27 | Ensaiar a promoção com um pacote técnico da fundação | Esperar o produto adiaria a prova do controle; publicar algo fictício confundiria ensaio com entrega | Aprovada; [contrato](../specs/000-fundacao.md) |
| 2026-12-27 | Aprovar a promoção em ambiente protegido do GitHub | O disparo manual sozinho não prova aprovação | Aprovada; configuração pendente |
| 2026-12-27 | Licenciar à parte um futuro SDK | Criadores precisarão de permissão de uso que a plataforma não concede | Proposta |
| 2026-12-27 | Duas modalidades de autoria, escolhidas antes da ideia e sem opção marcada | Um termo único ou uma escolha posterior esconderia da pessoa quem pode usar e jogar a criação | Aprovada; [regra](modulos/criacao.md) |
| 2026-12-27 | Projeto privado não é jogável antes da publicação restrita, nem pelo autor | Liberar só o autor criaria um caminho sem revisão; o custo é a espera, avisada antes | Aprovada; [regra](modulos/criacao.md) |
| 2026-12-27 | Aprovação humana por versão e por destino | Aprovar o projeto inteiro deixaria passar mudança não examinada | Aprovada; [regra](modulos/criacao.md) |
| 2026-12-27 | Expedição é o jogo de referência; dados ensinam e cartas são modelo | Só o jogo de dados não provaria blefe, segredo e cooperação | Aprovada; [spec](../specs/001-piloto.md) |
| 2026-12-27 | Convidado entra sem conta e desconhecido espera admissão | Exigir cadastro atrasa a partida; entrada direta exporia a mesa | Aprovada; [regra](modulos/mesa.md) |
| 2026-12-27 | Correção por unanimidade, como evento novo | Voltar no tempo devolveria segredo já revelado | Aprovada; [regra](modulos/mesa.md) |
| 2026-12-27 | IA opcional, só no desktop, com a chave e a iniciativa do titular | Chave no servidor daria à plataforma acesso e custo em nome da pessoa | Aprovada; [regra](modulos/criacao.md) |
| 2026-12-28 | O que está pendente é negado, e acumular papéis não remove bloqueio | Deixar cada entrega interpretar a lacuna criaria permissões diferentes | Negativa aprovada; regra de acúmulo proposta; [regra](modulos/permissoes.md) |
| 2026-12-28 | Contextos Identidade e Publicação separados de Sala e Criação | Juntar decisão de acesso à edição facilitaria contornar a revisão | Proposta; [fronteiras](arquitetura.md) |
| 2026-12-28 | Separar engenharia, usabilidade e retorno, com lacunas explícitas | Uma nota única esconderia problemas de segurança e confundiria perda de observação com fracasso | Proposta; [indicadores](modulos/avaliacao.md#indicadores) |
| 2026-12-28 | Comparar E0 a E3 com orçamento fixo e custo de toda a série | Contar só o trabalho aceito esconderia rejeições, retrabalho e revisão | Proposta; [método](../specs/002-protocolo-avaliacao.md#engenharia) |
| 2026-12-28 | Alternar tarefas e ordem de M e I com tempo igual | Repetir a mesma tarefa sempre na mesma ordem favoreceria a segunda condição | Proposta; [sequências](../specs/002-protocolo-avaliacao.md#usabilidade) |
| 2026-12-28 | Separar oferta de IA, uso e ajuda humana | Tratar toda assistência como intervenção humana impediria medir autonomia com o editor | Proposta; [classificação](modulos/avaliacao.md#usabilidade) |
| 2026-12-28 | Em T05, excluir agendamento pela equipe, mas aceitar combinação entre amigos | Excluir toda volta combinada descartaria iniciativa dos participantes | Proposta; [retorno](modulos/avaliacao.md#retorno) |
| 2026-12-28 | Em T05, descartar partida só de bots, mas aceitar a volta do grupo em mesa mista | Descartar toda partida com bot ignoraria pessoas que voltaram e completaram a mesa | Proposta; [retorno](modulos/avaliacao.md#retorno) |
| 2026-12-28 | Reconhecer a turma por código, iniciativa própria e ao menos uma pessoa da primeira partida | Exigir a mesma composição descartaria voltas reais; sem mínimo, outra turma poderia usar o código | Proposta; [retorno](modulos/avaliacao.md#retorno) |
| 2026-12-28 | Exigir encerramento e saída do grupo, sem intervalo mínimo entre sessões | Usar só tempo decorrido confundiria reconexão com retorno e excluiria voltas rápidas | Proposta; [retorno](modulos/avaliacao.md#retorno) |
| 2026-12-28 | Acordar retenção e exclusão por finalidade antes de coletar | Um prazo único misturaria estudo, aceites e auditoria | Proposta; [P09](modulos/avaliacao.md#retenção-e-exclusão) |

As decisões de produto ainda sem resposta (P01 a P15) estão na [ESP-001](../specs/001-piloto.md#decisões-pendentes).
