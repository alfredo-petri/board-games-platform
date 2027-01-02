# Índice de contexto

Abra os guias **Geral** e apenas os do assunto. Precedência: constituição → `AGENTS.md` → guias e specs aprovadas → README. O código mostra o estado atual; uma divergência não revoga a regra aprovada, precisa ser resolvida.

## Catálogo

| Quando consultar | Documento | O que contém |
| --- | --- | --- |
| **Geral** | [Constituição](../constitution.md) | Princípios obrigatórios |
| **Geral** | [Desenvolvimento](desenvolvimento.md) | Fluxo de entrega, revisão, uso da máquina e convenções |
| Definir limites, contratos ou dados | [Arquitetura](arquitetura.md) | Contextos, processos e adaptadores |
| Entender ou rever uma escolha | [Decisões](decisoes.md) | Motivo, alternativas e situação |
| Escrever testes ou mexer na CI | [Testes e CI](testes.md) | O que roda em cada momento, portão e promoção |
| Implantar ou dimensionar um serviço | [Infraestrutura](infraestrutura.md) | Orçamento do servidor, entrega e isolamento |
| Distribuir trabalho entre agentes | [Agentes](agentes.md) | Papéis, modelos e revisão |
| Preparar o repositório e a entrega contínua | [ESP-000](../specs/000-fundacao.md) | Fatias da fundação, contratos e critérios |
| Começar qualquer entrega do piloto | [ESP-001](../specs/001-piloto.md) | Recorte, vocabulário, jornadas, pendências e rastreabilidade |
| Especificar ou testar sala, partida e replay | [Cenários de Jogar](../specs/001-cenarios-jogar.md) | J01 a J13 |
| Especificar ou testar autoria, revisão, IA e acessibilidade | [Cenários de Criar e transversais](../specs/001-cenarios-criar.md) | C01 a C11 e T01 a T05 |
| Planejar a avaliação do piloto | [ESP-002](../specs/002-protocolo-avaliacao.md) | Hipóteses, condições, tarefas equivalentes e aceite |
| Conferir a classificação das fichas | [Cenários de avaliação](../specs/002-cenarios-avaliacao.md) | AV01 a AV26 e gabarito |
| Medir resultados ou registrar decisões | [Avaliação](modulos/avaliacao.md) | Ficha, classificação, indicadores e proposta de retenção |
| Desenhar ou testar uma jornada | [ESP-003](../specs/003-jornadas-acessiveis.md) | Leitura das etapas, CT01 a CT17, conferência e lacunas L01 a L08 |
| Seguir convite, primeira rodada e reconexão | [Roteiro de Jogar](../specs/003-roteiro-jogar.md) | JG01 a JG08 e comparação de duas visões |
| Seguir modalidade, editor, teste e envio | [Roteiro de Criar](../specs/003-roteiro-criar.md) | CR01 a CR11 |
| Seguir análise, reprovação e reenvio | [Roteiro de revisão](../specs/003-roteiro-revisao.md) | RV01 a RV08 |
| Criar tela, mensagem ou interação | [Acessibilidade](modulos/acessibilidade.md) | Teclado, foco, zonas, contraste, zoom, movimento, avisos e textos |
| Especificar ou implementar a expedição | [ESP-004](../specs/004-expedicao.md) | Regras, parâmetros, encerramento, proposta para P08 e decisões a confirmar |
| Refazer uma expedição ou comparar visões | [Partida narrada](../specs/004-partida-narrada.md) | Partidas de três e seis assentos e bifurcação de derrota |
| Testar a expedição | [Cenários da expedição](../specs/004-cenarios-expedicao.md) | EX01 a EX24, contraprovas e conferência |
| Integrar navegador, API e banco | [Sessão de exemplo](modulos/sessao-exemplo.md) | Situação e referências da BGP-7 |
| Definir criação e recuperação da sessão sintética | [ESP-005](../specs/005-sessao-recuperavel.md) | Exceção à F2, contrato, estados e aceite |
| Testar a sessão de exemplo | [Cenários da sessão](../specs/005-cenarios-sessao.md) | S01 a S20 e provas por camada |
| Mexer no código de identidade ou operar convites de ensaio | [Identidade](modulos/identidade.md) | Onde está, cuidados ao alterar, comandos e limites |
| Trabalhar em convite de acesso, visita, conta ou revogação | [ESP-006](../specs/006-identidade.md) | Partes 8A a 8C, regras, autorização, concorrência e operação |
| Mudar a tela da visita | [Tela da visita](../specs/006-tela-visita.md) | Estados, textos e foco |
| Testar identidade e autorização | [Cenários de identidade](../specs/006-cenarios-identidade.md) | I01 a I24, barreira e mutações |
| Coletar, registrar, reter ou apagar dado de pessoa | [Privacidade](modulos/privacidade.md) | Mapa LGPD proposto, direitos e pendências |
| Decidir quem pode agir ou ver | [Permissões](modulos/permissoes.md) | Matriz por papel, versão e visibilidade; acúmulo de papéis |
| Trabalhar em autoria, versões, direitos ou publicação | [Criação](modulos/criacao.md) | Modalidades, operações, revisão e assistência de IA |
| Trabalhar em blefe, contestação ou `GameSpec` da expedição | [Expedição](modulos/expedicao.md) | Invariantes, quem vê o quê, exceções, lacunas e capacidades |
| Trabalhar em sala, partida, bots ou simulação | [Mesa](modulos/mesa.md) | Regras de sala, partida, correção, simulação e replay |

## Onde salvar

| Informação | Destino |
| --- | --- |
| Regras de uma área do produto | `modulos/<tema>.md` |
| Contrato local com serviço externo | `integracoes/<servico>.md`, com link para o oficial |
| Escolha com alternativa relevante | `decisoes.md` |
| Requisitos e aceite de uma entrega | `../specs/<numero>-<tema>.md` |
| Uso por jogadores, criadores e SDK | `../docs/`, em inglês, quando houver o que usar |
| Andamento, contas, cotas, dados do servidor e material privado | Fora deste repositório |

## Como documentar

1. Registre só o que foi confirmado e ajuda uma tarefa futura. Uma definição em um lugar; os outros apontam para ela.
2. Distinga **implementado**, **aprovado** e **proposto**. Guia descreve o estado atual; o histórico fica no Git.
3. Interno em português; código, commits, PRs, README e manual em inglês. Arquivos em kebab-case, sem acentos.
4. Limite de 2.000 palavras por guia ou spec, verificado na CI. Passou disso, divida ou resuma.
5. Nunca grave segredos, dados pessoais ou configuração privada, nem aponte para `private/`: a CI reprova.
6. Documento novo entra neste índice e em `PACKAGE_FILES`, em `scripts/package-foundation.mts`.

## Modelo de guia

```md
# Assunto
Consulte quando ...
## Orientação
Regra, condições e exceções.
## Como verificar
Ação e resultado esperado.
```
