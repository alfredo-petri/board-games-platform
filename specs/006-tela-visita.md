# ESP-006 — Tela da visita

**Estado:** parte 8A, com a mesma situação da [ESP-006](006-identidade.md). Aplica o guia de [acessibilidade](../aicontext/modulos/acessibilidade.md) e parte de JG01 e JG02 do [roteiro de Jogar](003-roteiro-jogar.md), sem sala nem anfitrião.

**Textos provisórios.** Nenhum é aviso legal, termo ou aceite (L08), e nenhum trata de idade (L01).

## Endereço

`/entrar#<convite>`. O título do documento é sempre “Entrar no piloto”. O convite fica no endereço até a visita existir, para permitir recarregar; depois é retirado do endereço e da entrada atual do histórico, também quando a visita já existia ao abrir. Convite, tentativa e token nunca aparecem na tela, no título, em aviso ou no console. A tentativa fica só na memória da página.

## Pedidos

- Cada pedido tem 6 segundos até o fim da leitura. Ao vencer, é cancelado, e uma resposta tardia é ignorada.
- Conferir status, cabeçalhos e corpo. Resposta fora do contrato vale como **sem resposta**.
- Sem resposta, 500 ou 503 a uma escrita: **Conferir** com um GET, antes de oferecer nova tentativa.
- A repetição da entrada usa o mesmo convite e a mesma tentativa.
- A tela retira os espaços das pontas do apelido antes de conferir e enviar.

## Textos

Identificadores com prefixo `visit.`, salvo os de convite.

| Identificador | Texto |
| --- | --- |
| `title` | Entrar no piloto |
| `checking` | Conferindo a visita deste navegador… |
| `opening` | Conferindo se há uma visita neste navegador… |
| `unavailable` | Não foi possível conferir sua visita. |
| `no_invite` | Para entrar, abra o link do convite que você recebeu. |
| `intro` | Você não precisa de conta. Este é um ensaio: use um apelido inventado, sem dados seus. |
| `nickname` | Seu apelido |
| `name_required` | Escreva um apelido para continuar. |
| `name_invalid` | Use até 30 caracteres, sem símbolos invisíveis. |
| `entering` | Enviando seu pedido… |
| `enter_interrupted` | Não foi possível confirmar sua entrada. Vamos conferir. |
| `enter_missing` | Nesta consulta, este navegador ainda não tinha uma visita. Você pode tentar novamente: o pedido será o mesmo e não criará uma segunda visita. |
| `enter_registered` | Sua entrada foi registrada. |
| `active` | Sua visita |
| `entered` | Você entrou. |
| `already` | Este navegador já tem uma visita. O novo convite não foi usado. Para usá-lo, saia desta visita primeiro. |
| `details_name` | Apelido: {nickname} |
| `details_until` | Válida até {time}. |
| `rename_title` | Corrigir apelido |
| `renaming` | Salvando o apelido… |
| `rename_interrupted` | Não foi possível confirmar a correção. Vamos conferir. |
| `rename_missing` | Nesta consulta, seu apelido ainda era {nickname}. Você pode salvar novamente. |
| `renamed` | Apelido corrigido. |
| `leave_title` | Sair e apagar esta visita? |
| `leave_effect` | Seu apelido será apagado e este navegador perderá o acesso. Para voltar, será preciso outro convite. |
| `leaving` | Apagando sua visita… |
| `leave_interrupted` | Não foi possível confirmar a saída. Vamos conferir. |
| `leave_missing` | Nesta consulta, sua visita ainda existia. Você pode confirmar novamente. |
| `left` | Visita encerrada |
| `left_effect` | Seu apelido e seu acesso foram apagados. Para voltar, peça um novo convite. |
| `over` | Este navegador não tem mais uma visita |
| `over_effect` | O acesso terminou. Para voltar, peça um novo convite a quem convidou você. |
| `unknown` | Ainda não foi possível conferir. |
| `unsupported` | Este navegador não enviou uma informação de segurança necessária. Atualize-o ou use outro. |
| `invite.expired` | Este convite expirou. Peça um novo link a quem convidou você. |
| `invite.invalid` | Este convite não vale mais. Peça um novo link a quem convidou você. |

Botões: `enter` **Entrar**; `retry` **Tentar novamente**; `check` **Conferir de novo**; `continue` **Continuar**; `rename` **Corrigir apelido**; `save` **Salvar**; `leave` **Sair e apagar**; `confirm_leave` **Confirmar saída**; `back` **Voltar**.

O prazo mostra data e hora em pt-BR, no fuso do navegador.

## Estados

T: título. “Atual” preserva a posição da pessoa. Avisos ficam em uma única região anunciada, sem mover o foco. Botão pendente continua focável e indisponível; ativá-lo repete o aviso e não envia. `Enter` no campo equivale ao botão principal.

| Estado | Aparece | Foco inicial → final | Próximo passo |
| --- | --- | --- | --- |
| Abrir | `title`, `opening` | T → T | GET. 200: Visita; 401 com convite bem formado: Formulário; 401 sem convite: Sem convite; 401 com fragmento malformado: Convite inválido; demais: Indisponível |
| Indisponível | `title`, `unavailable`, `check` | Atual → botão | Abrir, no mesmo T, com `checking` e o botão pendente |
| Sem convite | `title`, `no_invite` | T → T | Abrir o link recebido; fim |
| Formulário | `title`, `intro`, campo, `enter` | T → campo → botão | Entrar |
| Erro no apelido | Formulário com `name_required` ou `name_invalid` junto ao campo | Campo | Corrigir; nada foi enviado |
| Entrar | Formulário com `entering`, botão pendente | Atual → atual | POST. 201 ou 200: Visita com `entered`; 400: Erro no apelido; 403: Sem suporte; 404: Convite inválido; 410: Convite vencido; 409: Conferir a visita existente; demais: Conferir |
| Conferir a entrada | `enter_interrupted`, botão pendente | Atual → atual | GET. 200: Entrada registrada; 401: Entrada ausente; demais: Incerto |
| Conferir a visita existente | `checking`, botão pendente | Atual → atual | GET. 200: Visita com `already`; 401: Entrada ausente; demais: Incerto |
| Entrada registrada | `enter_registered`, `continue` no lugar do botão | Atual → botão | Visita |
| Entrada ausente | `enter_missing`, `retry` no lugar do botão | Atual → botão | Entrar, com a mesma tentativa |
| Visita | T `active`, aviso se houver, apelido, prazo, `rename`, `leave` | Novo T | Corrigir; Sair |
| Corrigir | T `rename_title`, campo preenchido, `save`, `back` | Novo T → campo | PATCH. 200: Visita com `renamed`; 400: Erro no apelido; 401: Encerrada; 403: Sem suporte; demais: Conferir |
| Conferir a correção | `rename_interrupted`, `save` pendente | Atual → atual | GET. 200 com o apelido enviado: `renamed` e `continue`; 200 com outro: `rename_missing` e `save`; 401: Encerrada; demais: Incerto |
| Sair | T `leave_title`, `leave_effect`, `confirm_leave`, `back` | Novo T → botão | DELETE. 200: Saiu; 401: Encerrada; 403: Sem suporte; demais: Conferir |
| Conferir a saída | `leave_interrupted`, `confirm_leave` pendente | Atual → atual | GET. 401: Encerrada; 200: `leave_missing` e `confirm_leave`; demais: Incerto |
| Incerto | `unknown`, `check` no lugar do botão principal | Atual → botão | Conferir, da mesma ação, com `checking` e o botão pendente |
| Saiu | T `left`, `left_effect` | Novo T | Fim |
| Encerrada | T `over`, `over_effect` | Novo T | Fim |
| Convite vencido ou inválido | T `invite.expired` ou `invite.invalid` | Novo T | Pedir outro link; fim |
| Sem suporte | T `unsupported` | Novo T | Trocar de navegador; fim |

- Ao abrir, a resposta do servidor não move o foco: Formulário, Sem convite e Indisponível mantêm o mesmo título. Visita encontrada ao abrir troca o título e leva o foco a ele, porque o título anterior deixou de existir; o mesmo vale para convite malformado.
- **Encerrada** troca a tela mesmo sem ação direta, pela exceção do guia: o conteúdo deixou de ser permitido. O texto não diz por quê, nem afirma que os dados foram apagados: após uma saída sem resposta, a conferência só mostra que não há acesso.
- **Entrada ausente** fala daquela consulta. O pedido original ainda pode terminar; a repetição devolve a mesma visita.
- **Voltar** não aparece enquanto um envio está pendente ou incerto: a pessoa não abandona sem saber o resultado. Nos demais casos leva a Visita, com foco no novo T.
- O apelido digitado permanece no campo em todos os erros e conferências. Durante um envio pendente ou incerto, o campo fica só para leitura, focável. Em Entrada ausente também: a repetição usa o apelido do primeiro pedido, que pode ser corrigido na Visita.
- Abas não trocam eventos. Se outra aba saiu, a próxima ação leva a Encerrada.

## Semântica

- `main` com um `h1` focável, região `status` única, `form` com `label` visível, `maxlength` ausente para não cortar sem avisar.
- Erro no apelido: `aria-invalid` e `aria-describedby` no campo, texto junto dele, sem depender de cor, e nenhum texto na região `status`.
- Botões em ordem de leitura: principal e depois `back`. Alvo de ao menos 24 px; a página cabe em 320 px.
- Saída tem tela própria de confirmação, não sobreposição.
- O apelido aparece entre marcas de isolamento de direção (U+2068 e U+2069), para não alterar o texto ao redor.

## Como verificar

Percorrer a tabela só com o teclado, em DOM simulado no PR. Após o merge, em navegador: foco visível, axe, 320 px, endereço sem convite e cookie fora do alcance da página. Leitor de tela, zoom, contraste e espaçamento: conferência manual do [guia](../aicontext/modulos/acessibilidade.md#como-verificar).
