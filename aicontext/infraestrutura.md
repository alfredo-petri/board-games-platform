# Infraestrutura

Consulte ao implantar ou dimensionar. **Situação: proposta, nada implantado.** O que existe hoje é um ensaio técnico no GitHub, que gera e confere um pacote temporário da fundação sem acessar servidor; veja a [ESP-000](../specs/000-fundacao.md). Nomes de host, contas e medições do servidor ficam fora do repositório.

## Orçamento do servidor

O produto roda, no início, em um servidor compartilhado. Tetos propostos, a revisar com medição:

| Serviço | CPU | Memória |
| --- | --- | --- |
| API e partidas | 1 | 512 MB |
| PostgreSQL | 1 | 768 MB |
| Cliente web estático | 0,25 | 64 MB |
| **Total permanente** | **2,25** | **cerca de 1,3 GB** |

- Contêiner sem teto de CPU, memória e processos não é implantado.
- Só um ambiente permanente. Prévia sobe sob demanda e expira.
- Logs com rotação e tamanho máximo. Imagens antigas são removidas, mantendo a versão atual e a anterior.
- Chamadas de IA têm limite por usuário e por dia.

## Entrega futura

Contrato proposto para quando houver produto. Imagens, registro e deploy não estão implementados.

1. O GitHub testa, constrói a imagem na `main` e publica no GHCR com digest.
2. O servidor baixa a imagem por digest. **Nunca compila.**
3. Verificação de saúde; em falha, volta ao digest anterior.
4. Instaladores de desktop são gerados nos executores do GitHub.

O deploy exige aprovação do proprietário até haver histórico de reversão testada. O disparo usa credencial restrita a essa ação e indisponível para PR de fork.

## Antes de implantar a API

Limites da [sessão de exemplo](modulos/sessao-exemplo.md#limites) a resolver antes de qualquer ambiente. O processo lê variáveis `PG*` e `.pgpass`, além de `DATABASE_URL`: `PGHOSTADDR`, por exemplo, pode trocar o banco de destino. Não as defina no ambiente da API.

## Isolamento de código de terceiros

A direção proposta é Docker com gVisor, sujeita a prova. Ela exige instalar um runtime no servidor compartilhado, com acordo de quem o usa. Até lá só há regras declarativas próprias, sem código externo em execução.
