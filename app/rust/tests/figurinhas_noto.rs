//! Teste da 7.12 (`TODO.md`, FC-417, ENV-04; W `utils/figurinhasNoto.ts`; K `FigurinhasTest`): o
//! pacote "Noto" do web embutido em `app/assets/figurinhas/noto/`, sem janela:
//! - toda figurinha do catálogo (`conversa_modelo::figurinhas`) tem a animação nos assets, e nada
//!   sobra na pasta;
//! - as 55 abrem no leitor do `Lottie` do Aylis (`aylis::vector::Animation`, IR-14), com tamanho e
//!   duração;
//! - a licença (CC BY 4.0) fica ao lado das animações.
//!
//! A conferência de cada uma desenhada (sem texto, imagens, efeitos nem expressões que o `Lottie`
//! não desenha) é a foto `fotos_das_figurinhas` do `figurinhas_no_chat.rs`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use conversa_modelo::figurinhas::{PASTA_DAS_FIGURINHAS, caminho_da_figurinha, figurinhas_do_seletor};

/// A pasta do projeto do app (`app/`), onde o `assets/` fica.
fn projeto() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[test]
fn toda_figurinha_do_catalogo_tem_a_animacao_nos_assets_e_nada_sobra() {
    let faltando: Vec<&str> = figurinhas_do_seletor()
        .filter(|f| {
            caminho_da_figurinha(f.id)
                .map(|caminho| projeto().join(caminho))
                .is_none_or(|arquivo| !arquivo.is_file())
        })
        .map(|f| f.id)
        .collect();
    assert!(faltando.is_empty(), "sem a animação: {faltando:?}");

    let pasta = projeto().join(PASTA_DAS_FIGURINHAS).join("noto");
    let na_pasta: BTreeSet<String> = std::fs::read_dir(&pasta)
        .expect("a pasta das figurinhas")
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let do_catalogo: BTreeSet<String> = figurinhas_do_seletor()
        .map(|f| format!("{}.json", f.id.trim_start_matches("noto/")))
        .collect();
    assert_eq!(na_pasta, do_catalogo);
}

#[test]
fn as_55_abrem_no_lottie_do_aylis() {
    let mut abertas = 0;
    for figurinha in figurinhas_do_seletor() {
        let caminho = caminho_da_figurinha(figurinha.id).expect("do catálogo");
        let dados = std::fs::read(projeto().join(&caminho)).expect("a animação");
        let animacao = aylis::vector::Animation::parse(&dados)
            .unwrap_or_else(|erro| panic!("{} não abriu no Lottie: {erro}", figurinha.id));
        let (largura, altura) = animacao.size();
        assert!(largura > 0.0 && altura > 0.0, "{} sem tamanho", figurinha.id);
        assert!(animacao.duration() > 0.0, "{} sem duração", figurinha.id);
        // Os quadros do catálogo (o meio da animação com "reduzir animações", 7.13) são os do arquivo.
        assert!(
            (animacao.duration() - figurinha.duracao()).abs() < 0.02,
            "{}: {} s no arquivo e {} s no catálogo",
            figurinha.id,
            animacao.duration(),
            figurinha.duracao()
        );
        abertas += 1;
    }
    assert_eq!(abertas, 55);
}

#[test]
fn a_licenca_cc_by_fica_ao_lado_das_animacoes() {
    let licenca = std::fs::read_to_string(projeto().join(PASTA_DAS_FIGURINHAS).join("LICENSE-noto.txt"))
        .expect("o LICENSE-noto.txt");
    assert!(licenca.contains("Animated Noto Emoji"));
    assert!(licenca.contains("CC BY 4.0"));
    assert!(licenca.contains("https://creativecommons.org/licenses/by/4.0/"));
}
