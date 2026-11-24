//! As cores do app na aba Aparência › Tema (TODO 8.22, FC-821, CFG-10; W
//! `components/ConfiguracaoCores.vue`): o quadro embaixo do "Tema" (8.13), com os temas prontos do
//! web ("Padrão", "Teams", "WhatsApp", "Messenger", o `conversa_modelo::temas_prontos`) e a amostra
//! dos balões nas cores de agora. A escolha vale para todas as janelas do Conversa neste
//! computador (`Preferencias::tema_pronto`).
//!
//! O frame é o `forms/configuracoes/cores.json` (o `frmCores`), embutido pelo [`ligacao`]; quem põe
//! as cores nas janelas é o `super::tema::ligacao` (a paleta do projeto com as do tema por cima).

pub mod ligacao;
