# Instruções para agentes

## Antes de começar

1. Consulte o [índice de contexto](aicontext/INDEX.md) em toda tarefa. Leia os guias gerais e os do assunto.
2. Verifique branch, alterações locais, contratos, implementação e testes. Preserve o trabalho em andamento.
3. Esclareça ambiguidades de arquitetura, contrato ou domínio antes de implementar.

## Durante a execução

- Fique no escopo e siga os padrões vigentes. Não altere contratos em silêncio.
- A máquina é compartilhada. Rode só o arquivo de teste em edição, com caminho explícito, e use `scripts/limited.sh` em todo comando pesado. Suíte completa, tipos, builds e verificação dos documentos são da CI.
- Não leia, exija nem aponte para `private/` em código, documento ou workflow. Mudar o vínculo do submódulo exige autorização.
- Publicar, integrar, promover ou configurar proteção também exige autorização do proprietário.
- Registre decisões e regras confirmadas no guia do assunto, na mesma entrega. Procure o guia existente antes de criar outro; ao criar ou mover, atualize o índice.

## Antes de concluir

1. Compare o resultado com o contexto e corrija divergências confirmadas.
2. Teste o caminho principal e uma borda. Correção de defeito inclui regressão.
3. Confira o diff e os links alterados. Informe o que mudou, o que foi validado localmente, o que ficou para a CI e as pendências.
