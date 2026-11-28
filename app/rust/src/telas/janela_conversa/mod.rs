//! A janela de conversa separada (TODO 9.6, FC-903, CON-10, DSK-16; doc 03 §7.5; W
//! `chat-popup.ts`, `components/ChatPopup.vue` e o `abrirChatPopup` do `App.vue`).
//!
//! - **Como abre:** o "Abrir em nova janela" do menu da conversa (2.12) e o botão do mesmo nome que
//!   aparece com o mouse sobre a linha da lista (W `ChatSidebar.vue`). Uma janela por conversa: a
//!   que já está aberta vem para a frente, como o nome `chat-popup-<id>` do web.
//! - **Onde abre:** na primeira vez, 900×700 no meio da janela principal (W `App.vue`); depois, no
//!   lugar onde estava quando fechou, guardado por conversa nas preferências deste computador (o
//!   `remember_placement` do Aylis guarda um lugar só por form, pelo nome: pedido ao Aylis). O
//!   título é o da conversa.
//! - **O mesmo processo, o mesmo núcleo:** o mesmo socket, o mesmo banco e os mesmos avisos. Nada
//!   chega duas vezes, e o som e o toast saem uma vez só (o web abre outra conexão e toca duas).
//! - **O foco:** a conversa da janela com o foco não dá toast nem som, seja a principal ou uma
//!   separada (2.16, 3.10, 5.3). A presença (o WS 63) leva a conversa da janela ativa; sem
//!   nenhuma ativa, a da última usada que estiver à mostra (doc 03 §7.5, E4). Uma janela separada
//!   à mostra conta como o app à mostra, mesmo com a principal minimizada.
//! - **O cabeçalho:** os botões de ligar funcionam (a chamada é do gerenciador do app, que abre a
//!   janela dela, como da principal). O "Participantes e anexos", as "Pastas de mensagens" e o
//!   avatar do grupo, que abrem painéis da principal, ficam escondidos (W `ChatHeader.vue` com o
//!   `popout`, sem as pastas). Não se copia a falha do web, que mostra os botões sem ninguém para
//!   tratar.
//! - **O que fica só na principal:** a gravação de voz, a pesquisa na conversa, o agendar e as
//!   marcas das pastas guardam no `Ui` um chat só; na janela separada os botões deles somem.
//! - **Soltar arquivos:** a janela inteira é a zona de soltar; os arquivos vão para a faixa do
//!   campo, sem enviar (doc 03 §7.2). Sem a camada "Solte para enviar o arquivo" (ela é uma só, a
//!   da principal).
//!
//! As regras sem Aylis (o tamanho, o centro e o lugar que ainda serve) estão no
//! [`conversa_modelo::janela_de_conversa`].

pub mod ligacao;
