//! Teste da 1.4 (`TODO.md`): um *panic* provocado fica no registro, com a mensagem, o lugar e a
//! pilha. Num arquivo de teste só dele: o gancho de *panic* vale para o processo inteiro.

use std::sync::Arc;

use conversa_registro::{ArquivosDoRegistro, Limites, Registro, Sigilo};
use conversa_testes::RelogioControlado;
use time::UtcOffset;
use time::macros::datetime;

#[inline(never)]
fn funcao_que_entra_em_panico(token: &str) {
    panic!("pânico provocado de propósito (o token {token} não pode aparecer)");
}

#[test]
fn um_panic_provocado_fica_registrado_com_a_pilha() {
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let arquivos = ArquivosDoRegistro::new(
        pasta.path().to_path_buf(),
        Arc::new(RelogioControlado::em(datetime!(2026-11-09 15:00:00 UTC))),
        |_| UtcOffset::UTC,
        Limites::default(),
    );
    let registro = Registro::novo(arquivos, Sigilo::new()).expect("registro");
    registro.sigilo().guardar("token", Some("token-que-nao-pode-vazar"));
    registro.capturar_panicos();

    let resultado = std::thread::Builder::new()
        .name("tela".into())
        .spawn(|| funcao_que_entra_em_panico("token-que-nao-pode-vazar"))
        .expect("thread")
        .join();
    assert!(resultado.is_err(), "a thread deveria ter entrado em pânico");
    registro.descarregar();

    let tudo = registro.arquivos().ultimas_linhas(10_000).join("\n");
    assert!(tudo.contains("A/falha [tela] Erro não tratado (panic) em "), "{tudo}");
    assert!(
        tudo.contains("tests") && tudo.contains("panico.rs:"),
        "o lugar do panic: {tudo}"
    );
    assert!(tudo.contains("pânico provocado de propósito"), "{tudo}");
    assert!(tudo.contains("Pilha:"), "{tudo}");
    assert!(
        tudo.contains("funcao_que_entra_em_panico"),
        "a pilha deveria ter a função que entrou em pânico: {tudo}"
    );
    assert!(
        !tudo.contains("token-que-nao-pode-vazar"),
        "o Sigilo vale também para o panic: {tudo}"
    );
}
