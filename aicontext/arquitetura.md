# Arquitetura

Consulte ao definir limites, contratos ou dados. **Situação: direção aprovada, nada implementado.**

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

Identidade, social, catálogo, competição e comércio surgem quando uma spec precisar deles. Os contratos da primeira entrega jogável terão spec própria, ainda não escrita neste repositório.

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
