# Relatórios de apoio da auditoria de 2026-11

Varreduras feitas em 2026-11-08 no repositório do Iron (`C:\Users\danie\Desktop\GIT\iron`, commit `db6f961`, o mesmo da worktree `iron-conversa`). Os caminhos são relativos à raiz do repositório do Iron. "Não encontrado" quer dizer que foi procurado (grep em `crates/` e `docs/`) e não achado.

| Arquivo | O que tem |
|---|---|
| `I1-iron-modelo-de-app-e-sistema.md` | Projeto, threads, janelas, integração com o sistema, empacotamento, testes e como um agente opera o app, maturidade |
| `I2-iron-controles-para-chat.md` | Lista de mensagens, texto, campo de digitação, imagens, outros controles, tema, animações, lacunas |
| `I3-iron-midia-rede-webview.md` | `iron-media`, `iron-webview`, rede, armazenamento, notificações, documentos, licenças, avaliação do WebRTC |
| `I4-build-e-webrtc-externo.md` | Build real nesta máquina e o que se sabe da libwebrtc da LiveKit para Rust |

O doc `04-auditoria-iron.md` resume estes relatórios e aponta a origem de cada achado (`I1 §4` etc.).
