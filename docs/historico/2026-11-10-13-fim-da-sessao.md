# 2026-11-10 · 13 · Etapa 2.4: fim da sessão e "Sair da conta"

- **Fluxo:** Sessão, conversas, contatos e presença (etapa 2)
- **Tipo:** código
- **Itens:** FC-202; TODO 2.4 (e as linhas pendentes da 1.9 e da 1.13); AUT-03, AUT-05, DSK-35, DSK-38, DSK-40; S13, S14; W2
- **Branch:** `iron`
- **Commits:** (preencher depois do commit); as marcas do TODO no commit seguinte

## Contexto
É o quarto item da Etapa 2. A sessão acaba por três caminhos:
- o servidor recusa o token (o 401);
- o token vence: o JWT de 12 h não tem renovação (S13);
- a pessoa sai da conta.

Nos três, o socket fecha antes de tudo, os dados da conta saem do computador e a janela volta ao login. Os outros erros não acabam com a sessão, e o app nunca entra sozinho de novo, porque a senha não fica guardada (D13, S14).

Referências:
- Kotlin (`reescrita`):
  - o `SessaoRepositorio.encerrar` (o `MotivoFimSessao`, `SAIU`/`EXPIROU`, e o 401 pelo `EventosSessao`);
  - a `LimpezaSessao` e o `IniciadorSessao` (`sessao/CicloSessao.kt`);
  - o `MainViewModel` (o fim da sessão leva ao login com o `AvisoLogin.SESSAO_EXPIRADA`);
  - o `AutenticacaoRepositorio.sair`.
- Web:
  - o "Sair" (`ProfileSettingsModal.vue:131-139`, um botão vermelho sem fundo);
  - o `sair()` do `App.vue:753-763`, que não apaga os rascunhos nem os resumos (W2).
- Doc 07 D13; doc 08 §2.2, itens 3 e 6.

## O que foi feito
- **`conversa-dados`:**
  - `sessao.rs`:
    - o `MotivoDoFim` (`Saiu`, `Expirou`);
    - o `SessaoRepositorio::encerrar(motivo)`: o token sai das requisições e do `Sigilo`, quem assina vê o `None` e o cofre é apagado (o `dispositivo_id` fica nas preferências);
    - o `ultimo_fim()`, que a tela de login lê. A sessão nova o limpa.
  - `fim.rs` (novo): o encerramento, um caminho só para os três fins.
    1. Fecha o socket.
    2. Acaba com a sessão.
    3. Apaga o banco local (`apagar_tudo`, com o `VACUUM`): as conversas, as mensagens, os rascunhos e os resumos (W2).
  - Duas tarefas que vivem com o núcleo:
    - **`encerrar_no_401`:** a cada aviso do `AvisoDeSessao`. O socket já fechou na hora do 401, desde a 1.9.
    - **`vigiar_o_vencimento`:** confere a hora a cada 30 s pelo relógio, e não por um *timer* longo, porque o computador suspenso não conta tempo no `tokio`.
      - A 15 min do `exp`, põe o `exp` no `Nucleo::vencimento()`.
      - No `exp`, acaba com a sessão.
      - A sessão guardada que já venceu acaba ao abrir o app.
  - `nucleo.rs`:
    - `ConfigDoNucleo`:
      - `banco`: o `do_sistema` abre o `%LOCALAPPDATA%\Conversa\conversa.db`, que as telas da Etapa 2 vão ler;
      - `relogio`;
      - `vencimento` (`ConfigDoVencimento`: 15 min e 30 s).
    - `Nucleo`:
      - `banco()` e `vencimento()`;
      - `sair_da_conta()`: nada vai ao servidor. Não há rota de saída, e o desktop não tem o `token_fcm` que o Kotlin limpa ao sair;
      - `trocar_servidor(config)`: com a sessão aberta, outro servidor sai da conta antes de salvar. O mesmo servidor, escrito de outro jeito, mantém a sessão.
    - As tarefas do núcleo ficam numa lista, abortadas no `Drop`, com o ciclo da 2.3.
- **App:**
  - **Visual, todo no form e no tema:**
    - o `ntfSessao` (`Notification`, a notificação do Windows, com o AUMID `Conversa.Desktop`) no `forms/principal.json`;
    - no pé das Configurações, o `pnlSairDaConta` com o `btnSairDaConta` ("Sair da conta", ícone `logout`);
    - o estilo `Button.perigo` no `themes/conversa-claro.json`: o texto no `danger` (o `erro` da paleta), sem fundo, com o `danger_soft` no *hover*, como o "Sair" do web.
  - `telas/principal/ligacao.rs`: o `seguir_a_sessao`, uma ponte guardada no `Data` do `frmPrincipal` e ligada no `form_show`.
    - O `None` volta ao login.
    - A sessão que chega por outro caminho mostra a conta.
    - O vencimento perto mostra "Sua sessão vence às hh:mm" no `ntfSessao`, com a hora no fuso local (`hora_local`, `telas/principal/mod.rs`).
  - `forms/principal.rs`: o `btnSairDaConta_click` chama o `Nucleo::sair_da_conta` no runtime do núcleo.
  - Login (`telas/login/mod.rs`, `mensagens.rs`): o `ErroDoLogin::SessaoExpirou`, "Sua sessão expirou. Entre novamente.", quando a sessão de antes expirou. Some ao digitar.
  - Assistente do servidor (`telas/servidor/mod.rs`): salva pelo `Nucleo::trocar_servidor`, o resto da 1.13.
  - Textos novos: "Sair da conta" e "Sua sessão vence às {0}".
  - O exemplo `janela_principal` captura também as Configurações (`principal-config-1280x800.png`).
- **"Gerar código" pela IDE** (MCP `iron-sessao`), com o projeto fechado antes e depois.
  - A junção `app/.iron/sdk` trocou para a IDE instalada, como já se sabia, e foi refeita para a `iron-conversa`, com o `cargo fmt` depois.
  - O form e o tema foram editados com o projeto fechado, e a IDE não os reescreveu.

## Como foi verificado
- `crates/conversa-dados/tests/fim_da_sessao.rs`, 6 testes:
  - o 401 fecha o socket antes de o erro voltar, acaba com a sessão (`Expirou`), apaga o cofre e o banco, mantém o dispositivo e não entra de novo (um `POST /login` só, o socket não reabre);
  - o 500, o 502 em HTML e a conexão que cai mantêm a sessão;
  - o "Sair da conta" deixa tudo pronto quando volta: o socket fechado, a sessão `Saiu`, o banco e o cofre apagados, o dispositivo e o último login nas preferências, nada no servidor além do login, e o token fora das requisições. Reabrir não tem sessão;
  - o vencimento, com o relógio controlado: nada a 20 min do `exp`, o aviso a 14 min, o fim no `exp`;
  - a sessão guardada que já venceu acaba ao abrir;
  - trocar para outro servidor sai da conta, e o mesmo (`/api`) não.
- `app/rust/tests/fim_da_sessao.rs`, 3 testes sem janela:
  - o "Sair da conta" das Configurações volta ao login, sem aviso e com o último login no campo;
  - o 401 volta ao login com o aviso, que some ao digitar; nenhum login novo;
  - perto do `exp`, o `ntfSessao` com "Sua sessão vence às hh:mm", e a pessoa continua na conta.
- `app/rust/src/telas/principal/mod.rs`: 1 teste da hora local (dois dígitos, o fuso).
- Provocações, cada uma desfeita com a data atualizada:
  - sem fechar o socket no encerramento, o teste do "Sair da conta" falha;
  - sem o ouvinte do 401, o teste do 401 falha;
  - sem o fim no `exp`, os dois testes do vencimento falham;
  - sem a ponte da sessão na janela, os 3 de tela falham.
- A captura `principal-config-1280x800.png` conferida: o "Sair da conta" vermelho com o ícone no pé das Configurações.
- `ferramentas\verificar.ps1` inteiro.
- A notificação de verdade do Windows não foi aberta (nos testes sem janela, o Iron mostra o aviso dentro do app). Uma notificação na tela parece ação real e fica para quando o responsável estiver junto.

## Decisões
- **O fim pelo 401 e pelo vencimento também apaga os dados da conta**, como no Kotlin (a `LimpezaSessao` ouve qualquer fim). Num computador compartilhado, quem entra depois pode ser outra pessoa, e o token vence uma vez por dia (S13). O custo é a lista vir de novo do servidor no login seguinte.
- **A hora é conferida a cada 30 s** em vez de um *timer* até o `exp`. O tempo do `tokio` é monotônico e pode não andar com o computador suspenso, e a conferência pela hora do sistema acerta ao voltar.
- **Os "outros erros tentam de novo":** a sessão fica (testado), e as repetições das requisições são as do cliente HTTP (`ConfigHttp::repetir_apos`). A carga do início da sessão com repetição a cada 5 s (o `IniciadorSessao` do Kotlin) entra com a lista de conversas (2.6), no ciclo da sessão.
- **O "Sair da conta" fica no pé das Configurações**, como no web, onde o "Sair" está nas configurações do perfil. A tela das Configurações é da Etapa 8, e o botão continua lá.
- **Sem confirmação ao sair**, como o web.
- **O banco abre no `ConfigDoNucleo::do_sistema`** já nesta etapa, para o "Sair da conta" apagar de verdade. As telas que o leem vêm na 2.6.

## Pendências / próximos passos
- 👤 Com o servidor de desenvolvimento:
  - o token invalidado no servidor (o app avisa, volta ao login e o socket já está fechado);
  - o celular volta a receber push (⚠️, precisa do celular do responsável).
- 👤 Ver a notificação do vencimento de verdade, no Windows.
- O que o "Sair da conta" ainda não apaga, por não existir, entra na etapa de cada um: a chamada (6), os toasts e o contador (5), o cache de anexos (4).
