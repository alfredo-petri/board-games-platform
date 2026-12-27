# Agentes

Consulte ao distribuir trabalho. Os modelos são **ponto de partida, não regra fixa**: mudam por disponibilidade, custo ou resultado medido, por decisão do proprietário.

## Papéis

A sessão principal só governa: divide, delega, confere e decide. Subagentes especificam, implementam, testam, corrigem e revisam.

| Papel | Modelo |
| --- | --- |
| Governança e controle de qualidade | `openai/gpt-6.2-sol#high` |
| Planejamento, specs e arquitetura | `openai/gpt-6.3-astra#high` |
| Revisão independente | `openai/gpt-6.1-terra#high` |
| Design, UX e implementação crítica | `anthropic/claude-opus-5-6#high` |
| Regras de negócio e funcionalidades | `anthropic/claude-sonnet-5-6#high` |

**Crítico:** motor de regras, informação privada, autorização, isolamento, migrações, concorrência e CI/CD.

## Regras

- Uma tarefa por subagente, com spec, arquivos no escopo, critério de aceite e o que não fazer.
- Um escritor por branch. Quem escreve não aprova.
- A revisora só lê, decide pelo SHA e aponta evidência. Commit novo invalida a aprovação.
- Depois de duas correções sem sucesso, a tarefa volta para a spec.
- **Substituição só com autorização do proprietário**, tanto de modelo quanto de conta. Se a opção autorizada não estiver disponível, pare e avise. Não há troca automática.

## Propostas, ainda sem decisão

- No máximo dois escritores ao mesmo tempo, em branches diferentes.
- Uma revisão por PR comum e duas independentes em área crítica.
- Um modelo de menor custo para tarefas de volume.

## O que medir

Por tarefa: modelo, tentativas, retrabalho, defeitos achados na revisão, tempo e custo. Os dados justificam trocas nesta tabela.
