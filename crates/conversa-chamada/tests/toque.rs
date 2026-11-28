//! O toque da chamada no computador (TODO 6.7, FC-706), com o `LacoFalso` da `conversa-midia`
//! (nada toca) e o "Não perturbe" (5.10) com o relógio controlado:
//! - a recebida toca o `toque.mp3` em laço, e o "chamando", o `chamando.mp3`; o parar cala;
//! - na saída escolhida nas preferências (a dos sons, 5.2); o mudo dos sons não cala a chamada;
//! - no "Não perturbe", toca por padrão; com a escolha de só piscar, não sai som (e o que tocava
//!   para); o "chamando" toca sempre.

use std::sync::Arc;

use conversa_chamada::{Toque, ToqueChamada, ToqueDoComputador};
use conversa_midia::{AcaoDoLaco, LacoFalso, SomEmLaco};
use conversa_modelo::nao_perturbe::{ChamadaNoSilencio, PrazoDoNaoPerturbe};
use conversa_sessao::{NaoPerturbe, PreferenciasStore};
use conversa_testes::RelogioControlado;
use time::macros::{datetime, offset};

fn modo() -> NaoPerturbe {
    NaoPerturbe::novo(None, Arc::new(RelogioControlado::em(datetime!(2026-11-15 14:00 UTC))))
}

#[test]
fn a_recebida_e_o_chamando_tocam_em_laco_e_o_parar_cala() {
    let laco = LacoFalso::default();
    let toque = ToqueDoComputador::novo(Arc::new(laco.clone()), None, Some(modo()));

    toque.tocar(Toque::Recebida);
    assert_eq!(laco.tocando(), Some(SomEmLaco::Toque));
    toque.parar();
    toque.tocar(Toque::Chamando);
    toque.parar();

    assert_eq!(
        laco.acoes(),
        [
            AcaoDoLaco::Tocou(SomEmLaco::Toque, None),
            AcaoDoLaco::Parou,
            AcaoDoLaco::Tocou(SomEmLaco::Chamando, None),
            AcaoDoLaco::Parou,
        ]
    );
    assert_eq!(laco.tocando(), None);
}

#[test]
fn toca_na_saida_dos_sons_e_o_mudo_das_mensagens_nao_cala_a_chamada() {
    let pasta = tempfile::tempdir().expect("pasta");
    let preferencias = Arc::new(PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("abre"));
    preferencias
        .alterar(|p| {
            p.saida_dos_sons = Some("Fone de ouvido".into());
            p.sons_mudos = true;
        })
        .expect("grava");
    let laco = LacoFalso::default();
    let toque = ToqueDoComputador::novo(Arc::new(laco.clone()), Some(preferencias), None);

    toque.tocar(Toque::Recebida);

    assert_eq!(
        laco.acoes(),
        [AcaoDoLaco::Tocou(SomEmLaco::Toque, Some("Fone de ouvido".into()))]
    );
}

#[test]
fn no_nao_perturbe_toca_por_padrao_e_com_so_piscar_nao_sai_som() {
    let laco = LacoFalso::default();
    let nao_perturbe = modo();
    let toque = ToqueDoComputador::novo(Arc::new(laco.clone()), None, Some(nao_perturbe.clone()));
    nao_perturbe.ligar(PrazoDoNaoPerturbe::UmaHora, offset!(-3));

    // A chamada no silêncio toca por padrão (5.10: perder uma chamada é pior que ouvir).
    toque.tocar(Toque::Recebida);
    assert_eq!(laco.tocando(), Some(SomEmLaco::Toque));

    // Com o "só piscar", a recebida não toca, e a que tocava para.
    nao_perturbe.definir_chamada_no_silencio(ChamadaNoSilencio::SoPiscar);
    toque.tocar(Toque::Recebida);
    assert_eq!(laco.tocando(), None);
    // O "chamando" é a resposta ao meu clique: toca sempre.
    toque.tocar(Toque::Chamando);
    assert_eq!(laco.tocando(), Some(SomEmLaco::Chamando));

    // Fora do silêncio, o "só piscar" não vale.
    nao_perturbe.desligar();
    toque.tocar(Toque::Recebida);
    assert_eq!(laco.tocando(), Some(SomEmLaco::Toque));
}

/// O som de espera da conexão (TODO 6.23, CHA-27) é o `aguardando.mp3`, na saída dos sons, e toca
/// também no "Não perturbe" com o "só piscar" (como o "chamando", é a resposta à chamada que eu
/// mesmo atendi).
#[test]
fn o_aguardando_toca_o_som_de_espera_mesmo_no_so_piscar() {
    let laco = LacoFalso::default();
    let nao_perturbe = modo();
    let toque = ToqueDoComputador::novo(Arc::new(laco.clone()), None, Some(nao_perturbe.clone()));
    nao_perturbe.ligar(PrazoDoNaoPerturbe::UmaHora, offset!(-3));
    nao_perturbe.definir_chamada_no_silencio(ChamadaNoSilencio::SoPiscar);

    toque.tocar(Toque::Aguardando);
    assert_eq!(laco.tocando(), Some(SomEmLaco::Aguardando));
    toque.parar();

    assert_eq!(
        laco.acoes(),
        [AcaoDoLaco::Tocou(SomEmLaco::Aguardando, None), AcaoDoLaco::Parou]
    );
}
