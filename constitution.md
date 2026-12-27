# Constituição

Princípios que valem para toda entrega. Prevalecem sobre os demais documentos. Só mudam por decisão explícita do proprietário, com motivo e impacto em [decisões](aicontext/decisoes.md).

1. **Da ideia à mesa.** A distância entre imaginar um jogo e jogá-lo com amigos deve ser a menor possível. A experiência de quem joga e a de quem cria têm o mesmo peso e são critério de aceite.
2. **Especificação antes do código.** Nenhuma implementação começa sem spec revisada. Ambiguidade de domínio, contrato ou arquitetura se resolve antes, não durante.
3. **Domínio no centro.** Regras pertencem ao domínio, com linguagem e invariantes próprios. Interface, banco, IA, Steam e engine gráfica ficam fora dele.
4. **Contratos nas fronteiras de troca.** Tecnologia substituível entra por contrato e adaptador, com a mesma suíte de testes para todos os adaptadores. Não criar abstração sem fronteira real.
5. **Teste que falha primeiro.** Mudança de comportamento começa por um teste que falha pelo motivo esperado. Correção de defeito inclui regressão.
6. **O servidor decide a partida.** Cliente, bot e modelo de IA propõem ações; só o motor de regras as aceita. Informação privada nunca sai do servidor para quem não pode vê-la, inclusive em replay, log e ferramenta de agente.
7. **IA onde agrega.** Cada uso tem benefício observável, custo medido e alternativa sem IA. Partida, replay e editor manual funcionam com o provedor de IA fora do ar.
8. **Recursos são compartilhados.** O trabalho pesado roda no GitHub. Na máquina local, só o que está em desenvolvimento, dentro de limites. Todo serviço implantado declara teto de CPU e memória.
9. **Segurança e privacidade por padrão.** Menor privilégio, entradas validadas no servidor, nenhum segredo ou dado pessoal versionado. Código de terceiros só executa isolado.
10. **Documentação viva.** O guia muda na mesma entrega que muda o comportamento e descreve o estado atual, distinguindo implementado, aprovado e pendente.
