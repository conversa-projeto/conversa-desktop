//! Os "Recentes" dos seletores de emoji do app (TODO 7.28, FC-418, ENV-03, ENV-17; W
//! `composables/useEmojis.ts`): o "Mais emojis" das reações e o emoji do grupo (o "Criar grupo" e
//! os "Dados do grupo") usam os mesmos, como no web.
//!
//! O `EmojiPicker` do Aylis já guarda os usados no `recent` (separados por espaço) e corta no
//! `max_recent` (32 no form, o número do web). O app:
//! - põe no `recent` os recentes da conta ao abrir o seletor ([`preparar`]): os do `sync_estado`
//!   (chave [`CHAVE_DOS_RECENTES`]), lidos fora da tela na primeira vez, ou os populares do web;
//! - a cada escolha ([`usou`]), põe o emoji no começo e grava, fora da tela, conferindo a geração
//!   do banco (a conta que saiu no meio não grava na próxima);
//! - recusa a bandeira (o catálogo do web não tem o grupo; o do Aylis tem, IR-13): a escolha não é
//!   usada nem entra nos recentes.
//!
//! Sem o núcleo ou sem o banco (os testes de tela sem eles), os recentes ficam só na memória.

use std::sync::Arc;

use aylis::prelude::*;
use conversa_banco::Banco;
use conversa_modelo::emojis::{
    CHAVE_DOS_RECENTES, e_bandeira, recentes_do_texto, texto_dos_recentes, usar_emoji_recente,
};

use crate::generated::EmojiPicker;
use crate::telas;

/// O texto do campo de pesquisa do seletor: o "Buscar emoji" que o `EmojiPicker` desenha (pelo
/// `Ui::tr`) vira o "Pesquisar emoji" do web no `locales/pt-BR.json`.
pub fn texto_da_pesquisa() -> String {
    aylis::tr("Buscar emoji")
}

/// Os recentes da conta, na memória do `Ui`: a lista e a geração do banco em que foram lidos
/// (`None`: ainda não lidos, ou de antes do "Sair da conta").
#[derive(Default)]
struct RecentesDosEmojis {
    lista: Vec<String>,
    geracao: Option<u64>,
}

/// O banco da conta e a geração dele agora, se o app tem núcleo e banco.
fn banco_da_conta(ui: &Ui) -> Option<(Arc<Banco>, u64)> {
    let nucleo = telas::nucleo(ui)?;
    let banco = Arc::clone(nucleo.banco()?);
    let geracao = banco.geracao();
    Some((banco, geracao))
}

/// Os recentes à mão agora: os lidos nesta geração do banco, ou os populares do web.
fn recentes_agora(ui: &mut Ui, geracao: Option<u64>) -> Vec<String> {
    let guardados = ui.extension::<RecentesDosEmojis>();
    if guardados.geracao.is_some() && guardados.geracao == geracao && !guardados.lista.is_empty() {
        return guardados.lista.clone();
    }
    recentes_do_texto(None)
}

/// O seletor `seletor` vai abrir: o `recent` dele recebe os recentes da conta. Na primeira vez (ou
/// depois do "Sair da conta"), os do banco são lidos fora da tela e entram quando chegam, se o
/// seletor ainda existe.
pub fn preparar(ui: &mut Ui, seletor: EmojiPicker) {
    let conta = banco_da_conta(ui);
    let geracao = conta.as_ref().map(|(_, g)| *g);
    let recentes = recentes_agora(ui, geracao);
    seletor.set_recent(ui, texto_dos_recentes(&recentes));
    let Some((banco, geracao)) = conta else {
        return;
    };
    if ui.extension::<RecentesDosEmojis>().geracao == Some(geracao) {
        return;
    }
    let (Some(nucleo), poster) = (telas::nucleo(ui), ui.poster()) else {
        return;
    };
    nucleo.rt().spawn_blocking(move || {
        let lido = match banco.na_geracao(geracao, |b| b.ler_estado(CHAVE_DOS_RECENTES)) {
            Ok(Some(lido)) => lido,
            Ok(None) => return,
            Err(erro) => {
                tracing::warn!(%erro, "os emojis recentes não foram lidos");
                None
            }
        };
        let lista = recentes_do_texto(lido.as_deref());
        poster.post(move |ui| {
            let guardados = ui.extension::<RecentesDosEmojis>();
            // Uma escolha feita antes de a leitura voltar já gravou a lista dela: fica.
            if guardados.geracao == Some(geracao) {
                return;
            }
            guardados.geracao = Some(geracao);
            guardados.lista = lista.clone();
            if ui.contains(seletor.id) {
                seletor.set_recent(ui, texto_dos_recentes(&lista));
            }
        });
    });
}

/// O `emoji` foi escolhido no seletor `seletor`. `false`: a bandeira (ou o vazio), que não é usada
/// (IR-13). Senão, ele vai para o começo dos recentes, que voltam ao `recent` do seletor e são
/// gravados no banco da conta, fora da tela.
pub fn usou(ui: &mut Ui, seletor: EmojiPicker, emoji: &str) -> bool {
    if emoji.trim().is_empty() || e_bandeira(emoji) {
        // O `EmojiPicker` já a pôs no `recent` dele: sai de lá.
        let conta = banco_da_conta(ui).map(|(_, g)| g);
        let recentes = recentes_agora(ui, conta);
        if ui.contains(seletor.id) {
            seletor.set_recent(ui, texto_dos_recentes(&recentes));
        }
        return false;
    }
    let conta = banco_da_conta(ui);
    let geracao = conta.as_ref().map(|(_, g)| *g);
    let recentes = usar_emoji_recente(&recentes_agora(ui, geracao), emoji);
    {
        let guardados = ui.extension::<RecentesDosEmojis>();
        guardados.lista = recentes.clone();
        guardados.geracao = geracao;
    }
    let texto = texto_dos_recentes(&recentes);
    if ui.contains(seletor.id) {
        seletor.set_recent(ui, texto.clone());
    }
    if let (Some((banco, geracao)), Some(nucleo)) = (conta, telas::nucleo(ui)) {
        nucleo.rt().spawn_blocking(move || {
            match banco.na_geracao(geracao, |b| b.gravar_estado(CHAVE_DOS_RECENTES, &texto)) {
                Ok(Some(())) => {}
                Ok(None) => tracing::info!("a conta saiu: os emojis recentes não foram gravados"),
                Err(erro) => tracing::warn!(%erro, "os emojis recentes não foram gravados"),
            }
        });
    }
    true
}
