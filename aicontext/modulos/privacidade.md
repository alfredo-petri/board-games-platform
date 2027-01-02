# Privacidade

Consulte ao coletar, mostrar, registrar, reter ou apagar qualquer dado ligado a uma pessoa. **Situação: mapa proposto, só para dados sintéticos.** Bases legais, prazos, responsável, canal e textos dependem do proprietário e de parecer jurídico. **Nada aqui autoriza tratar dados reais.**

## Regras

1. Dado novo entra primeiro neste mapa, com finalidade, mínimo necessário, prazo e forma de apagar.
2. São decisões separadas, cada uma com registro próprio: **autorização editorial**, **tratamento de dados pessoais** e **participação em pesquisa** ([criação](criacao.md#escolha-da-modalidade)). Retirar a autorização editorial não apaga dados. Apagar dados não depende dela.
3. Log só tem categoria de falha ou recusa. Nenhum nível registra apelido, segredo, resumo, identificador, conteúdo ou endereço de rede.
4. Indicador é contagem por versão, sem identificador nem recorte que aponte uma pessoa.
5. Segredo fica no navegador; no banco, só o resumo. Resumo de segredo aleatório ligado a uma visita ainda é tratado como dado pessoal.

## Mapa da visita (8A)

Base e prazo são **propostas**.

| Dado | Finalidade | Base proposta (LGPD) | Prazo proposto (P09) | Como sai |
| --- | --- | --- | --- | --- |
| Apelido | Reconhecer a pessoa na tela | Execução de contrato ou procedimento pedido pelo titular (art. 7º, V) | Até sair ou vencer: 12 horas | Sair e apagar; expurgo |
| Bytes sorteados e resumos do token e da tentativa | Provar a visita e repetir um pedido sem duplicar | A mesma | O mesmo | O mesmo |
| Prazo e marca de revogação da visita | Encerrar o acesso | A mesma | O mesmo | O mesmo |
| Convite: identificador, resumo, prazo, usado, revogado | Limitar quem entra | Legítimo interesse (art. 7º, IX), com avaliação a fazer | 7 dias, ou até o uso | Expurgo |
| Categoria de falha ou recusa | Segurança e diagnóstico | Legítimo interesse, com avaliação a fazer | 30 dias | Descarte do log |

Não são coletados nome, e-mail, telefone, idade, data de nascimento, endereço de rede, aparelho, horário de entrada nem histórico de uso. O apelido é texto livre: a pessoa pode escrever um dado seu, e por isso ele é tratado como pessoal.

**Terceiros e transferências.** Nenhum na 8A: não há e-mail, análise de uso, provedor de identidade nem recurso externo na página. A CI do GitHub recebe só dados sintéticos. Hospedagem, intermediário HTTPS e cópias ainda não existem; quem os introduzir (#12) inclui aqui operador, país e log de acesso, que costuma guardar endereço de rede.

## Direitos do titular

| Direito | Na visita (8A) | Falta |
| --- | --- | --- |
| Consulta | A tela mostra apelido e prazo. Resumos e bytes sorteados não são mostrados; este guia os descreve | Cópia completa para conta: 8C |
| Correção | **Corrigir apelido** | — |
| Exclusão | **Sair e apagar**, sem pedir motivo. Revogada ou vencida: expurgo manual | Expurgo periódico: #12 |
| Retirada | Não há consentimento nem autorização editorial na visita | 8C e #11 |
| Atendimento sem acesso | Não há | Canal: P09 |

Uma visita vencida ou revogada não consegue pedir exclusão pela tela. Até existir o canal, só o expurgo atende esse caso. É mais um motivo para não receber dado real.

## Antes de dados reais

| Pendência | O que falta | Recomendação |
| --- | --- | --- |
| L01 | Como tratar a idade. A Lei 15.211/2025, art. 9º, § 1º, veda a autodeclaração em serviços impróprios, inadequados ou proibidos para menores; o enquadramento do piloto precisa de parecer jurídico | Decidir depois do parecer |
| L08 | Aviso de privacidade e textos de aceite | Rascunho revisado por jurídico |
| P09 | Prazos, controlador, canal de atendimento, acessos e cópias | Prazos do mapa e e-mail dedicado |
| Avaliação | Teste de legítimo interesse e, se cabível, relatório de impacto | Junto com P09 |
| Operação | HTTPS, banco com TLS, limite de tentativas, expurgo periódico e cópias que respeitem exclusões | #12 |

A retenção do estudo e da auditoria está em [avaliação](avaliacao.md#retenção-e-exclusão).

## Como verificar

Compare as colunas do banco e os campos do [contrato](../../contracts/identity.openapi.yaml) com o mapa: campo fora dele reprova. Percorra entrada, recusa e falha com marcadores e procure-os nos logs. Apague uma visita e confirme que nenhuma linha dela resta. Cenários: [I04, I20 e I21](../../specs/006-cenarios-identidade.md).
