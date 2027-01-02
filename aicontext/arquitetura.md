# Arquitetura

Consulte ao definir limites, contratos ou dados. **Situação: direção aprovada.** Só a [sessão de exemplo](modulos/sessao-exemplo.md) está implementada, como ensaio das camadas e dos contratos. De Criação existe só a validação do [`GameSpec`](modulos/gamespec.md), ainda sem uso; nenhum outro contexto abaixo existe.

## Forma geral

Monólito modular em Rust (Axum, Tokio), PostgreSQL com JSONB para o estado próprio de cada jogo, WebSockets para partidas e cliente em React, TypeScript e Vite. Electron empacota o mesmo cliente para desktop. A Steam entra depois do MVP, por adaptadores.

```text
cliente (web ou Electron) ──HTTP/WebSocket──► API Rust ──► PostgreSQL
  interface da plataforma                      casos de uso
  mesa 2D/3D (adaptador)                       domínio e motor de regras
                                               └─► worker isolado (só código de terceiros)
```

## Contextos

| Contexto | Responsabilidade |
| --- | --- |
| Criação | Rascunho, `GameSpec`, versões e alterações reversíveis |
| Mesa | Objetos, zonas, visibilidade e tema |
| Partida | Jogadas, turnos, resultado e visão por assento |
| Sala | Convites, assentos, presença, chat e mídia |
| Histórico | Eventos, replay e destaques |
| Identidade | Sessão de convidado, conta, papéis e revogação |
| Publicação | Pacote congelado, análise, decisão por versão e destino, audiência e catálogo |

Identidade e Publicação são propostos pela [ESP-001](../specs/001-piloto.md), que define o piloto. Social, competição e comércio surgem quando uma spec precisar deles.

## Fronteiras do piloto

Proposta da ESP-001. Descreve o que atravessa cada limite; schemas, APIs e formatos ficam para a spec de cada entrega. Quem pode pedir está em [permissões](modulos/permissoes.md).

| Fronteira | Entra | Sai | Quem decide | Em caso de falha | Nunca atravessa |
| --- | --- | --- | --- | --- | --- |
| Identidade → todos | Prova de sessão ou conta | Pessoa e papéis vigentes | Identidade | Acesso negado | Credencial |
| Criação → Partida | Versão validada e permissão de jogar | Versão fixada na partida | Criação valida; Publicação ou aceite do Preview libera | Partida não inicia | Rascunho |
| Criação → Publicação | Pacote congelado e destino pedido | Análise, decisão e motivo | Pessoa revisora | Bloqueio até nova análise | Outros projetos do autor |
| Sala → Partida | Pessoas admitidas e seus assentos | Presença e resultado | Sala | Assento preservado conforme P02 | Conversa e mídia |
| Partida → assento | Ação proposta | Visão filtrada ou recusa | Motor de regras | Estado inalterado | Segredo alheio e sorteio futuro |
| Partida → Simulação | Estado público e parâmetro liberado | Diferenças privadas | Motor, em cópia | Cópia descartada | Segredos e sorteio reais |
| Partida → Histórico | Eventos confirmados e versão | Replay filtrado por assento | Histórico | Replay indisponível, sem visão parcial | Conversa. Segredos ficam no histórico protegido e só saem para o assento que os via |
| Criação ou Partida → IA do titular | Campos confirmados pela pessoa | Proposta ou explicação | Titular envia; validador ou regra confere | Trabalho manual continua | Chave, conversa, segredo alheio e envio automático |
| Criação → equipe editorial | Conceitos e mecânicas de Preview com aceite vigente, na forma definida por P15 | Registro da seleção e aviso ao autor | Autor, pelo aceite | Sem seleção | Projeto privado e materiais do autor |

## Regras

- As dependências apontam para o domínio. SQL, modelo de IA, física gráfica e Steam não participam do cálculo da vitória.
- `GameSpec` é a descrição declarativa e versionada do jogo. Editor visual, SDK e agente alteram o mesmo rascunho.
- A partida fixa a versão do jogo e registra eventos ordenados, inclusive resultados aleatórios. O replay sai deles.
- O servidor filtra a visão de cada assento antes de serializar.

## Adiado até haver necessidade medida

| Peça | Enquanto isso | Gatilho para adotar |
| --- | --- | --- |
| Valkey | Memória do processo e PostgreSQL | Mais de uma instância da API |
| NATS | Eventos internos e fila no PostgreSQL | Serviço separado que precise consumir eventos |
| LiveKit próprio | Chat de texto; depois avaliar o serviço gerenciado | Spec de voz, com banda e CPU medidas |
| Worker isolado | Só `GameSpec` declarativo | Primeira extensão em código de terceiros |
