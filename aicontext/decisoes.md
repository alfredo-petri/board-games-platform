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
| 2026-12-29 | WCAG 2.2 AA como referência, com critérios próprios para a mesa | Só a norma não cobre segredo por assento nem mesa espacial; o nível AAA inteiro não cabe no piloto | Proposta; [critérios](modulos/acessibilidade.md) |
| 2026-12-29 | Evento de outra pessoa ou do servidor avisa, mas não move o foco | Levar o foco à novidade interromperia quem digita ou lê | Proposta; [foco](modulos/acessibilidade.md#foco) |
| 2026-12-29 | O próprio segredo não entra em aviso automático | Anunciá-lo seria mais direto, mas o som pode ser ouvido por quem está perto | Proposta; [avisos](modulos/acessibilidade.md#leitor-de-tela-e-segredo) |
| 2026-12-29 | Sem resposta do servidor, conferir a situação antes de dizer que falhou | Pedir nova tentativa logo seria mais simples, mas repetiria envios e esconderia o que foi registrado | Proposta; [retorno](modulos/acessibilidade.md#retorno-das-ações) |
| 2026-12-29 | Público e pessoal com rótulo, símbolo e contorno juntos | Só cor ou posição se perde com zoom, leitor de tela ou daltonismo | Proposta; [zonas](modulos/acessibilidade.md#zonas-da-mesa) |
| 2026-12-29 | Marcar a modalidade, confirmar e aceitar são passos separados | Um passo só confundiria mover a seleção com conceder direito | Proposta; [CR02 e CR03](../specs/003-roteiro-criar.md#cr02--escolher-a-modalidade) |
| 2026-12-29 | Distinguir erro de validação, bloqueio na análise e reprovação humana | Uma mensagem única deixaria a pessoa sem saber quem decidiu e o que corrigir | Proposta; [respostas](../specs/003-roteiro-revisao.md#três-respostas-diferentes) |
| 2026-12-29 | Expedição Faróis da Maré: três faróis em até cinco rodadas | Um mapa livre daria mais variedade, mas dificultaria garantir fim e conferir no papel | Proposta; [regras](../specs/004-expedicao.md#rodada) |
| 2026-12-29 | Prova mínima só com veredito e consequência | Mostrar a carta convenceria mais, mas a identificaria; um símbolo não acrescenta prova. Vereditos ainda permitem deduzir a mão de quem nunca buscou e se uma alegação aceita antes era verdade | Proposta; responde a P08, que segue pendente; [comparação](../specs/004-expedicao.md#prova-mínima-p08) |
| 2026-12-29 | A mesa nunca publica se uma alegação aceita era blefe, nem no fim | Abrir as mãos daria um desfecho divertido, mas exporia segredo sem contestação | Proposta; [regra](../specs/004-expedicao.md#alegação-e-contestação) |
| 2026-12-29 | Contestar certo rende 1 e errar custa 1, com uma contestação válida por alegação | Sem ganho, contestar só atrasaria a missão; somar várias puniria duas vezes o mesmo blefe | Proposta; [regra](../specs/004-expedicao.md#alegação-e-contestação) |
| 2026-12-29 | Equipamento gasto em segredo e tamanho da mão oculto | Mostrar a contagem seria mais simples, mas denunciaria quem falou a verdade | Proposta; [visibilidade](modulos/expedicao.md#vazamentos-a-evitar) |
| 2026-12-29 | Retorno definitivo ao acampamento, com apoio, registro e contestação | Permitir sair de novo reduziria o peso da escolha; só assistir seria eliminação disfarçada | Proposta; [regra](../specs/004-expedicao.md#acampamento) |
| 2026-12-29 | Quem fica fora no fim perde o melhor tesouro | Sem risco, não haveria motivo para voltar; perder tudo desestimularia terminar a missão | Proposta; [resultado](../specs/004-expedicao.md#resultado-individual) |
| 2026-12-29 | Prestígio mais tesouros, desempate por prestígio e vitória compartilhada | Desempatar por assento ou sorteio decidiria sem relação com o jogo | Proposta; [resultado](../specs/004-expedicao.md#resultado-individual) |
| 2027-01-01 | Exceção técnica à F2 só para a BGP-7 | Esperar o aceite do piloto adiaria a prova de integração que não depende de identidade nem de papéis | Aprovada; [limites](../specs/005-sessao-recuperavel.md#exceção-técnica-à-f2) |
| 2027-01-01 | Obter ou criar a referência no IndexedDB | `localStorage` não oferece operação atômica entre abas; Web Locks exige contexto seguro | Aprovada; [cliente](../specs/005-sessao-recuperavel.md#cliente) |
| 2027-01-01 | Repetir PUT com a mesma referência e sem sobrescrita | Gerar outra após 404 pode duplicar uma gravação que ainda vai terminar | Aprovada; [registro](../specs/005-sessao-recuperavel.md#registro) |
| 2027-01-01 | Migrar por comando separado e verificar o histórico na prontidão | Migrar ao iniciar acoplaria a abertura da API à disponibilidade do banco e à mudança do esquema | Aprovada; [operação](../specs/005-sessao-recuperavel.md#operação) |
| 2027-01-01 | Prazo absoluto de 6 segundos por operação do IndexedDB, independente do HTTP | Reiniciar a contagem por etapa prolongaria a espera; limitar só o HTTP deixaria a tela presa antes do envio | Aprovada; [cliente](../specs/005-sessao-recuperavel.md#cliente) |
| 2027-01-01 | Responder 503 em erro interno de prontidão, inclusive pânico | Responder 500 quebraria o contrato da verificação: sem comprovar prontidão, o serviço deve se declarar indisponível | Aprovada; [operação](../specs/005-sessao-recuperavel.md#operação) |
| 2027-01-02 | API e banco sem TLS na sessão de exemplo | TLS traria dependências com outras licenças para um ensaio local; um banco remoto exigirá rever | Proposta; [limites](modulos/sessao-exemplo.md#limites) |
| 2027-01-02 | Aceitar a ESP-001 como base técnica, com duas revisões para autorização e privacidade (P10) | Uma exceção à F2 por entrega repetiria a mesma discussão; aceitar tudo daria como decidido o que segue proposto ou pendente | Aprovada por delegação; [spec](../specs/001-piloto.md) |
| 2027-01-02 | Ninguém examina nem testa, como revisor, o próprio projeto | Vetar só a decisão deixaria o autor jogar o Projeto privado antes da publicação | Aprovada por delegação; [M19](modulos/permissoes.md) |
| 2027-01-02 | Token da visita derivado de sorteio do servidor e da tentativa do navegador | Trocar o token a cada repetição derrubaria a visita se o pedido atrasado terminasse depois | Proposta; [ESP-006](../specs/006-identidade.md#visita) |
| 2027-01-02 | Conferir a mesma origem por `Sec-Fetch-Site` | Comparar `Origin` e `Host` falha atrás de intermediário que troca `Host` | Proposta; [ESP-006](../specs/006-identidade.md#mesma-origem) |
| 2027-01-02 | Passkey na conta, com contrato que permita trocar | Link por e-mail e senha exigem e-mail; conta externa envolve terceiro | Aprovada; entrega na BGP-38 |

As decisões de produto ainda sem resposta (P01 a P15, exceto P10) estão na [ESP-001](../specs/001-piloto.md#decisões-pendentes); as lacunas de percurso (L01 a L08), na [ESP-003](../specs/003-jornadas-acessiveis.md#lacunas-encontradas); as da expedição (X01 a X04), no [guia](modulos/expedicao.md#lacunas).
