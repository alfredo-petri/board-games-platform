# Acessibilidade

Consulte ao desenhar, implementar ou testar tela, mensagem ou interação. **Situação: critérios propostos pela [ESP-003](../../specs/003-jornadas-acessiveis.md), ainda não aceitos.** Só a [sessão de exemplo](sessao-exemplo.md) e a [visita](../../specs/006-tela-visita.md) têm tela: teclado, foco, avisos e textos verificados em DOM simulado; contraste, 320 px e axe, só no navegador, após o merge. Mesa, zonas e segredo: nada implementado. Quem pode ver cada informação está em [permissões](permissoes.md); este guia só define como ela é apresentada.

## Referência

[WCAG 2.2](https://www.w3.org/TR/WCAG22/), nível AA, em toda a interface no computador. Os itens marcados com **+** vão além do nível AA e são próprios deste produto. Cumprir a lista não prova que uma pessoa consegue usar a mesa: isso depende de observação autorizada.

## Teclado

Toda ação essencial é concluída sem mouse. **+** Nenhuma depende de tempo de reação.

| Tecla | Uso |
| --- | --- |
| `Tab` e `Shift+Tab` | Ir ao próximo ou ao anterior controle, grupo ou zona |
| Setas | Percorrer itens dentro de um grupo ou zona; em opções de escolha única, também marcam |
| `Enter` | Ativar botão ou link; enviar formulário curto |
| `Espaço` | Ativar botão; marcar opção ou caixa |
| `Esc` | Fechar sobreposição ou cancelar movimento, sem efeito no jogo |

- Cada zona é uma única parada de `Tab`; as setas percorrem o conteúdo. O primeiro controle da mesa é **Ir para ações**.
- **Mover sem arrastar:** `Enter` seleciona a peça, as setas escolhem entre os destinos permitidos, `Enter` confirma e `Esc` devolve ao lugar. Com mouse ou toque, vale o mesmo em cliques separados: peça, destino e confirmação. Arrastar é opcional, nunca a única forma, nem no teclado nem no ponteiro.
- **+** Nenhum atalho de uma só letra. Comando do navegador ou do leitor de tela não é substituído.
- Escolher uma opção não a envia. Ação com efeito sobre direitos, versão ou decisão tem botão próprio e confirmação.
- **+** Limite de tempo não está previsto. Um jogo que precise dele exige decisão e forma de ajustar o prazo.

## Foco

1. **Sempre visível**, com contraste de 3:1 em relação ao fundo, e nunca encoberto por aviso ou barra fixa. **+** Nem parcialmente.
2. **Tela trocada por ação da própria pessoa:** o foco vai ao título da nova tela ou da mensagem que a ocupa. Vale também quando a resposta chega durante “Enviando…”.
3. **Evento de outra pessoa ou do servidor não move o foco.** Ele é anunciado e, se houver algo a fazer, surge um botão. Exceção: se o conteúdo focado deixou de existir ou de ser permitido, o foco vai ao título da mensagem que o substituiu.
4. **Sobreposição:** o foco começa no título, circula dentro dela e volta ao acionador ao fechar.
5. **Erro:** em formulário curto, o foco vai ao primeiro campo com problema. Na validação do jogo, vai ao resumo, e cada item leva ao campo.
6. **Ação pendente ou fora da vez:** o controle continua no lugar e focável, informa que está indisponível e diz por quê. Tentar ativá-lo repete o motivo e não envia nada.
7. **Item removido:** o foco vai ao seguinte, ao anterior ou ao título do grupo, nessa ordem.
8. **Reconexão:** volta ao mesmo controle, se ainda existir; caso contrário, ao título da mesa.

**Perda de foco** é ficar sem posição visível, voltar ao início da página ou cair em lugar não previsto aqui. **Perda de contexto** é deixar de saber onde se está, o que foi confirmado ou o que fazer, ou perder trabalho.

## Zonas da mesa

| Zona | Rótulo escrito | Símbolo e contorno | Quem recebe |
| --- | --- | --- | --- |
| Área comum | “Visível para todos na partida” | Olho; linha contínua | Quem tem assento |
| Área pessoal | “Só você” | Cadeado; linha dupla | O próprio assento |
| Turno e ações | “Vez de {nome}” ou “Sua vez” | Seta; sem contorno | Quem tem assento; as ações, conforme a visão |
| Escolha secreta | “Escolha feita” ou “Escolhendo” | Cadeado fechado ou aberto | Situação para todos se a regra do jogo permitir; conteúdo só para quem escolheu |
| Resultado | Valores por extenso | Bandeira; linha contínua | O que a regra revelar |

- Rótulo, símbolo e contorno aparecem juntos. Retirada a cor, ainda se distingue o que é público do que é só da pessoa.
- Zona que o jogo não usa não aparece. No exemplo de dados, tudo é público e não há área pessoal.
- A ordem de leitura é fixa: turno, ações, área pessoal, área comum, resultado e últimas jogadas.
- **Últimas jogadas** guarda em texto os avisos da partida que aquela pessoa já podia receber, para reler o que passou.
- No editor, o cabeçalho mostra por escrito a modalidade e “Quem vê este rascunho: só você”.

## Contraste, zoom e tamanho

| Item | Critério |
| --- | --- |
| Texto comum | 4,5:1 |
| Texto grande (24 px, ou 18,66 px em negrito) | 3:1 |
| Contorno, símbolo, estado e foco | 3:1 em relação ao que os cerca |
| Texto a 200% | Nada cortado, sobreposto ou inacessível |
| Página a 400% em janela de 1280 px (320 px úteis) | Convite, sala, escolha de modalidade, editor de regras e revisão cabem em uma coluna, sem rolagem horizontal |
| Mesa 2D a 400% | Pode rolar nos dois sentidos. **+** A mesma informação e as mesmas ações existem em lista, na ordem de leitura das zonas |
| Espaçamento de texto ampliado | Nada se perde com entrelinha de 1,5 vez a fonte, 2 vezes após parágrafo, 0,12 entre letras e 0,16 entre palavras |
| Alvo do ponteiro | 24 × 24 px, no mínimo, ou espaçamento conforme o critério 2.5.8 |

Dado, carta e placar mostram valor escrito, não só desenho, posição ou cor.

## Movimento

- **+** Com a preferência de movimento reduzido do sistema, o resultado aparece direto, na mesma ordem e com o mesmo texto. Sem rolagem de dado, deslocamento de peça ou tremor.
- Sem a preferência, a animação não atrasa o aviso em texto nem impede a próxima ação.
- Movimento automático com mais de cinco segundos pode ser pausado. **+** Nada pisca mais de três vezes por segundo, seja qual for o tamanho.
- A animação mostra um resultado já confirmado; não o decide ([mesa](mesa.md#partida)).

## Retorno das ações

Cada ação passa por um destes estados, sempre em texto. Som, cor e animação só reforçam.

| Estado | O que a pessoa recebe | Próximo passo |
| --- | --- | --- |
| Pendente | “Enviando…”; novo envio bloqueado | Esperar |
| Confirmada | O que aconteceu e de quem é a vez | Seguir |
| Recusada | Motivo ligado à própria ação; nada mudou | Alternativas permitidas |
| Interrompida | O que se sabe e o que será conferido | Esperar a conferência |

Só o servidor confirma. A interface não mostra como feito o que ainda está pendente. **+** O aviso fica na tela até ser substituído por outro ou dispensado; não some por tempo.

**Sem resposta do servidor, não diga que a ação falhou.** O texto e o trabalho ficam na tela, o envio fica bloqueado e a interface consulta a situação. A consulta termina em aviso, sem mover o foco nem trocar a tela. **Registrada:** o aviso traz a mensagem de resultado da etapa e, se ela levar a outra tela, o botão **Continuar**; com `Tab` e `Enter`, a pessoa segue para o título previsto na etapa. **Não registrada:** `action.not_recorded`: “Não foi registrado. Tente de novo.”, com o botão liberado. Se a consulta também falhar, `action.still_unknown`: “Ainda não foi possível conferir.”, com **Conferir de novo**. Enquanto isso, vale a leitura mais restritiva.

## Leitor de tela e segredo

- Nome, função, estado e valor de cada controle estão disponíveis ao leitor. Avisos são anunciados sem mover o foco: os comuns esperam a fala atual; só perda de conexão e perda de acesso a interrompem.
- Texto acessível segue o mesmo filtro da visão, aplicado no servidor. Carta alheia só é representada se a regra do jogo tornar públicas sua existência e quantidade. Nesse caso, é “Carta virada para baixo”, sem valor, nome, código ou ordem que a identifique.
- **+** O próprio segredo nunca entra em aviso automático, porque pode ser ouvido por quem está perto. É lido quando a pessoa navega até ele, depois do rótulo “Só você”.
- Título da página, endereço, erro e descrição de imagem não contêm segredo nem conteúdo de projeto.
- Recusa a quem não pode saber que algo existe é igual à de algo inexistente.

## Textos

- Mensagem completa em PT-BR, com identificador estável em inglês, como `invite.expired`. Mudar o texto não muda o identificador.
- Valores entram por variável nomeada: “{name} tirou {value}”. Não monte frases com pedaços.
- Plural, número, data e hora seguem o idioma. Exemplo: `{count, plural, one {# problema} other {# problemas}}`.
- **+** Reserve 40% a mais de espaço. Rótulo quebra linha, nunca é cortado.
- Texto visível e acessível dizem o mesmo. O nome acessível contém o rótulo visível.
- Diga o que aconteceu, o que foi preservado e o que fazer. Sem culpa, código interno ou jargão.
- Nome de modalidade é exato: **Preview compartilhado com a equipe** e **Projeto privado**.

## Como verificar

Até existir interface, confira os [roteiros](../../specs/003-jornadas-acessiveis.md#conferência). Na entrega de cada tela:

| Dimensão | Ação | Falha se |
| --- | --- | --- |
| Teclado e foco | Percorrer o roteiro sem mouse | Uma etapa não é concluída, o foco some ou prende |
| Zonas | Ver a tela em tons de cinza | Público e pessoal se confundem |
| Contraste | Medir texto, contorno e foco | Um valor fica abaixo da tabela |
| Zoom | Repetir a 200% e a 400% | Falta ação ou informação |
| Movimento | Ativar movimento reduzido | Muda resultado, ordem ou texto |
| Segredo | Comparar a árvore acessível e os avisos de dois assentos | Aparece dado do outro |
| Textos | Trocar por versão 40% mais longa | Texto cortado ou frase quebrada |

A verificação automática cobre só parte dos critérios. Teclado, ordem de leitura, sentido dos avisos e segredo exigem também conferência manual. Navegador e ferramentas rodam conforme [testes](../testes.md).
