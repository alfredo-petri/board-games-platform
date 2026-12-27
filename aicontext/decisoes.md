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
