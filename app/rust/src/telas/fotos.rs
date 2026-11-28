//! As fotos dos avatares fora dos painéis (CON-01, CON-09, CON-15; W `ChatSidebar.vue`
//! `avatarConversa`, o `ChatHeader.vue` e o `NavBar`): a da pessoa na direta e a imagem do grupo
//! na lista de conversas e no cabeçalho do chat, e a minha na barra.
//!
//! - **De onde vem:** o `avatar_url` da conversa (na direta, o do outro; no grupo, a imagem dele,
//!   doc 01 §11.2) e o `avatar_identificador` da minha sessão. O identificador sai do fim do nome
//!   do objeto ([`identificador_da_imagem`](super::dados_do_grupo::identificador_da_imagem)) e é
//!   validado antes de virar caminho de arquivo; sem um válido, a inicial (ou o emoji do grupo).
//! - **Como chega:** pelos downloads e o cache da 4.5, preparada fora da tela com o lado do
//!   avatar ([`miniaturas::carregar`]); a volta é pelo `Poster`. Fica na memória pelo
//!   identificador, as [`FOTOS_GUARDADAS`] mais recentes, para a linha reaproveitada ao rolar não
//!   pedir de novo. A URL assinada muda a cada carga da lista (vale 600 s), o identificador não.
//! - **Quando chega:** [`foto_chegou`] avisa as telas que a mostram (as linhas à vista da lista, o
//!   cabeçalho e a barra), que a pedem de novo e a acham pronta.
//! - **A que não baixa ou não abre** fica marcada como falha até sair da memória: a tela mostra a
//!   inicial e não pede de novo a cada preenchimento.

use std::collections::{HashMap, VecDeque};

use aylis::core::Image;
use aylis::prelude::*;
use conversa_dados::LADO_DO_AVATAR;
use conversa_modelo::caminho_de_anexo::e_identificador_valido;

use crate::telas::chat::midia::OrigemDoAnexo;
use crate::telas::chat::miniaturas;

/// Quantas fotos de avatar ficam na memória.
pub const FOTOS_GUARDADAS: usize = 128;

#[derive(Debug, Clone)]
enum FotoDoAvatar {
    Carregando,
    Pronta(Image),
    Falhou,
}

/// As fotos na memória, pelo identificador, com a ordem de uso.
#[derive(Default)]
struct Fotos {
    itens: HashMap<String, FotoDoAvatar>,
    uso: VecDeque<String>,
}

impl Fotos {
    fn guardar(&mut self, identificador: String, foto: FotoDoAvatar) {
        self.uso.retain(|i| *i != identificador);
        self.uso.push_back(identificador.clone());
        self.itens.insert(identificador, foto);
        while self.uso.len() > FOTOS_GUARDADAS {
            if let Some(velha) = self.uso.pop_front() {
                self.itens.remove(&velha);
            }
        }
    }
}

/// A foto do avatar `identificador`, se já está pronta na memória. Sem ela, o pedido sai agora
/// (uma vez só por identificador) e a resposta volta pelo [`foto_chegou`]; até lá, `None` (a
/// inicial). O identificador inválido não pede nada.
pub fn foto(ui: &mut Ui, identificador: &str) -> Option<Image> {
    if !e_identificador_valido(identificador) {
        return None;
    }
    if let Some(guardada) = ui.extension::<Fotos>().itens.get(identificador) {
        return match guardada {
            FotoDoAvatar::Pronta(imagem) => Some(imagem.clone()),
            FotoDoAvatar::Carregando | FotoDoAvatar::Falhou => None,
        };
    }
    let identificador = identificador.to_owned();
    ui.extension::<Fotos>()
        .guardar(identificador.clone(), FotoDoAvatar::Carregando);
    let origem = OrigemDoAnexo::Servidor(identificador.clone());
    miniaturas::carregar(ui, origem, LADO_DO_AVATAR, move |ui, pronta| {
        let foto = match pronta {
            Some(pronta) => FotoDoAvatar::Pronta(Image::encoded(pronta.bytes)),
            None => FotoDoAvatar::Falhou,
        };
        ui.extension::<Fotos>().guardar(identificador.clone(), foto);
        // Depois do que está em andamento (sem o núcleo, a resposta vem na hora, de dentro do
        // preenchimento de uma linha).
        ui.poster().post(move |ui| foto_chegou(ui, &identificador));
    });
    None
}

/// A foto do avatar `identificador` chegou (ou falhou): as telas que a mostram a põem.
fn foto_chegou(ui: &mut Ui, identificador: &str) {
    crate::telas::conversas::ligacao::foto_chegou(ui, identificador);
    crate::telas::chat::ligacao::foto_chegou(ui, identificador);
    crate::telas::principal::ligacao::foto_chegou(ui, identificador);
}
