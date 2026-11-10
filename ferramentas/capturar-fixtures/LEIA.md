# capturar-fixtures

Captura as respostas do servidor de desenvolvimento como *fixtures* JSON (TODO 1.10, FC-108). Cada
resposta passa pelo `higienizar` do `conversa-testes` (token, senha, credencial, assinatura e
credencial das URLs do MinIO trocados pelos valores de mentira; o `X-Amz-Security-Token` sai) e pelo
`segredos_em`: a que ainda tiver segredo não é gravada.

## Uso

Na raiz do *workspace*, com o servidor de desenvolvimento no ar (`docs/desenvolvimento/servidor-de-dev.md`):

```powershell
$env:CONVERSA_TOKEN = "<token de uma sessão já aberta>"
cargo run -p capturar-fixtures
```

Ou com login (as senhas das contas de teste **nunca** vão para o repositório nem para o registro):

```powershell
$env:CONVERSA_LOGIN = "<login da conta de teste>"
$env:CONVERSA_SENHA = "<senha>"
$env:CONVERSA_DISPOSITIVO_ID = "<id do dispositivo desta conta>"
cargo run -p capturar-fixtures
```

| Variável | O quê |
|---|---|
| `CONVERSA_SERVIDOR` | o endereço (padrão `https://localhost`) |
| `CONVERSA_TOKEN` | o token de uma sessão já aberta: não faz login |
| `CONVERSA_LOGIN`, `CONVERSA_SENHA` | o login, quando não há token |
| `CONVERSA_DISPOSITIVO_ID` | o dispositivo da conta: sem ele, o login **cria um dispositivo novo** (a ferramenta mostra o id criado, para a próxima vez) |
| `CONVERSA_CONVERSA` | o id de uma conversa: captura também `mensagens`, `membros`, `conversa-presentes` e `pastas` |

O primeiro argumento é a pasta de saída (padrão `target/fixtures-capturadas/`, fora do que é
versionado).

## Cuidados

- **Login no dev:** o limite de login do nginx vale para a rede inteira no desenvolvimento (todos
  chegam pelo IP do gateway do Docker; doc 01 §2.1). Prefira o `CONVERSA_TOKEN`.
- **`CONVERSA_CONVERSA`:** o `GET /mensagens` marca as mensagens como **recebidas** para a conta (os
  outros membros veem os dois tiques e recebem o WS 3).
- Só faz GET; não muda mais nada no servidor.
- Confira cada arquivo antes de copiar para `testes/fixtures/`: nomes de pessoas e textos de
  mensagens das contas de teste ficam como vieram. Toda *fixture* nova entra na tabela do
  `crates/conversa-rede/tests/desserializacao.rs` (o teste `toda_fixture_tem_um_dto` reprova a que
  ficar de fora), e o `nenhuma_fixture_tem_segredo` do `conversa-testes` confere a pasta inteira.
