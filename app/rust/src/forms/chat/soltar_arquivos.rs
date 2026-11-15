//! Os eventos do form frmSoltarArquivos: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A camada "Solte para enviar o arquivo" por cima do chat (4.14), sem eventos: quem a mostra e
//! esconde é o `telas::chat::soltar`, pelos eventos da zona de soltar da janela principal.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmSoltarArquivos;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmSoltarArquivos {}
