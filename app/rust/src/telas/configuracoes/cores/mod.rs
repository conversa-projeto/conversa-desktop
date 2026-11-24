//! As cores do app na aba Aparência › Tema (TODO 8.22, FC-821, CFG-10; W
//! `components/ConfiguracaoCores.vue`): o quadro embaixo do "Tema" (8.13), com os temas prontos do
//! web ("Padrão", "Teams", "WhatsApp", "Messenger", o `conversa_modelo::temas_prontos`) e a amostra
//! dos balões nas cores de agora; embaixo, as cores editadas à mão (TODO 9.12, FC-904, CFG-05; W
//! `composables/useCoresPersonalizadas.ts`), por grupo e no tema de agora (o claro ou o escuro), com
//! o "Restaurar grupo" e o "Restaurar todas" (o `conversa_modelo::cores_personalizadas`). Tudo vale
//! para todas as janelas do Conversa neste computador (`Preferencias::tema_pronto` e
//! `Preferencias::cores_personalizadas`); escolher um tema pronto apaga as editadas, como no web.
//!
//! O frame é o `forms/configuracoes/cores.json` (o `frmCores`), embutido pelo [`ligacao`]; quem põe
//! as cores nas janelas é o `super::tema::ligacao` (a paleta do projeto com as do tema por cima).

pub mod ligacao;
