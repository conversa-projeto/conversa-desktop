//! A sessão e as preferências em arquivo (TODO 1.12, FC-111): os casos do `SessaoStoreTest.kt` do
//! Kotlin e o aceite (fechar e abrir mantém a sessão; o arquivo não tem o token em texto; gravação
//! interrompida não corrompe as preferências).

use std::fs;

use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_sessao::*;

/// Cifrador de mentira: inverte bits (dá para ver que o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

/// O cifrador que perdeu a chave (outra conta do Windows).
struct ChavePerdida;

impl Cifrador for ChavePerdida {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.to_vec())
    }

    fn decifrar(&self, _: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Err(ErroCifra("chave perdida".into()))
    }
}

const TOKEN: &str = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI3IiwiZXhwIjoxNzkxMjg4MDAwfQ.c2VncmVkby11bmljby1kby10ZXN0ZQ";

fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new(TOKEN),
        usuario_id: 7,
        nome: "Ana Íris".into(),
        email: Some("ana@x.com".into()),
        telefone: None,
        avatar_identificador: Some("avatar-7".into()),
        dispositivo_id: Some(12),
    }
}

fn contem(bytes: &[u8], procurado: &str) -> bool {
    bytes.windows(procurado.len()).any(|w| w == procurado.as_bytes())
}

#[test]
fn grava_cifrado_e_le_de_volta_igual() {
    let pasta = tempfile::tempdir().expect("pasta");
    let store = SessaoStore::novo(pasta.path().join("sessao.dat"), CifradorFalso);
    assert_eq!(store.ler().expect("ler"), None);

    store.salvar(&sessao()).expect("salvar");
    let bytes = fs::read(store.caminho()).expect("arquivo");
    assert!(!contem(&bytes, TOKEN) && !contem(&bytes, "Ana"));
    assert_eq!(store.ler().expect("ler"), Some(sessao()));

    // Vazio = sem sessão.
    fs::write(store.caminho(), b"").expect("esvaziar");
    assert_eq!(store.ler().expect("ler"), None);
}

#[test]
fn arquivo_ilegivel_e_sem_sessao_para_quem_chama() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("sessao.dat");
    SessaoStore::novo(caminho.clone(), CifradorFalso)
        .salvar(&sessao())
        .expect("salvar");

    let erro = SessaoStore::novo(caminho.clone(), ChavePerdida)
        .ler()
        .expect_err("chave perdida");
    assert!(matches!(erro, ErroSessao::Ilegivel), "{erro:?}");
    // Nem o texto do erro nem o `Debug` do store levam o token.
    assert!(!erro.to_string().contains(TOKEN));

    // Decifra, mas não é o JSON da sessão (outro formato, outra versão).
    for conteudo in [
        &b"lixo"[..],
        br#"{"versao":2,"sessao":{"token":"t","usuario_id":1,"nome":"x"}}"#,
    ] {
        fs::write(&caminho, CifradorFalso.cifrar(conteudo).expect("cifrar")).expect("gravar");
        let erro = SessaoStore::novo(caminho.clone(), CifradorFalso)
            .ler()
            .expect_err("ilegível");
        assert!(matches!(erro, ErroSessao::Ilegivel), "{erro:?}");
    }
}

#[test]
fn salva_le_e_limpa() {
    let pasta = tempfile::tempdir().expect("pasta");
    let store = SessaoStore::novo(pasta.path().join("Conversa").join("sessao.dat"), CifradorFalso);
    store.salvar(&sessao()).expect("salvar");
    let outra = Sessao {
        usuario_id: 8,
        nome: "Bruno".into(),
        dispositivo_id: None,
        ..sessao()
    };
    store.salvar(&outra).expect("trocar");
    assert_eq!(store.ler().expect("ler"), Some(outra));
    store.limpar().expect("limpar");
    assert_eq!(store.ler().expect("ler"), None);
    assert!(!store.caminho().exists());
    store.limpar().expect("limpar sem arquivo");
}

#[test]
fn o_debug_do_store_nao_mostra_a_sessao() {
    let pasta = tempfile::tempdir().expect("pasta");
    let store = SessaoStore::novo(pasta.path().join("sessao.dat"), CifradorFalso);
    store.salvar(&sessao()).expect("salvar");
    let texto = format!("{store:?} {:?}", store.ler().expect("ler"));
    assert!(!texto.contains(TOKEN), "{texto}");
}

/// O aceite com a DPAPI de verdade: fechar e abrir mantém a sessão, e o arquivo não tem o token
/// (nem o nome) em texto.
#[cfg(windows)]
#[test]
fn com_a_dpapi_fechar_e_abrir_mantem_a_sessao() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("Conversa").join("sessao.dat");
    SessaoStore::novo(caminho.clone(), Dpapi::da_sessao())
        .salvar(&sessao())
        .expect("salvar");

    let bytes = fs::read(&caminho).expect("arquivo");
    for procurado in [
        TOKEN,
        "eyJ",
        "c2VncmVkby11bmljby1kby10ZXN0ZQ",
        "Ana",
        "ana@x.com",
        "avatar-7",
    ] {
        assert!(!contem(&bytes, procurado), "o arquivo tem {procurado:?} em texto");
    }

    // Outro store (o app fechado e aberto de novo).
    let reaberto = SessaoStore::novo(caminho.clone(), Dpapi::da_sessao());
    assert_eq!(reaberto.ler().expect("ler"), Some(sessao()));
    assert_eq!(
        expiracao(&reaberto.ler().expect("ler").expect("sessão")),
        Some(time::macros::datetime!(2026-10-06 12:00:00 UTC))
    );

    // Outro programa da mesma conta, sem a entropia do Conversa, não abre.
    let erro = SessaoStore::novo(caminho, Dpapi::com_entropia(b"outro.app"))
        .ler()
        .expect_err("outra entropia");
    assert!(matches!(erro, ErroSessao::Ilegivel), "{erro:?}");
}

#[cfg(windows)]
#[test]
fn os_caminhos_padrao() {
    let local = std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA");
    let roaming = std::env::var_os("APPDATA").expect("APPDATA");
    assert_eq!(
        caminho_padrao_da_sessao(),
        Some(std::path::Path::new(&local).join("Conversa").join("sessao.dat"))
    );
    assert_eq!(
        caminho_padrao_das_preferencias(),
        Some(
            std::path::Path::new(&roaming)
                .join("Conversa")
                .join("preferencias.json")
        )
    );
    assert_eq!(
        SessaoStore::do_sistema().expect("do sistema").caminho(),
        caminho_padrao_da_sessao().expect("caminho")
    );
}

#[test]
fn preferencias_gravam_e_voltam() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("Conversa").join("preferencias.json");
    let store = PreferenciasStore::abrir(caminho.clone()).expect("abrir");
    assert_eq!(store.ler(), Preferencias::default());
    assert!(store.ler().sugestoes_ia, "ligada até a pessoa desligar");
    assert!(
        store.ler().fechar_para_a_bandeja,
        "o X esconde na bandeja até a pessoa desligar"
    );
    assert!(!store.ler().aviso_da_bandeja_visto);
    assert!(!store.ler().menu_oculto, "a barra à mostra até a pessoa ocultar");

    store
        .alterar(|p| {
            p.endereco_servidor = Some("https://conversa.exemplo".into());
            p.ultimo_login = Some("ana".into());
            p.guardar_dispositivo(" Ana ", 12);
            p.tema = Some("escuro".into());
            p.sugestoes_ia = false;
            p.ignorar_sugestoes(7, 42, vec![3, 1]);
            p.fechar_para_a_bandeja = false;
            p.aviso_da_bandeja_visto = true;
            p.menu_oculto = true;
        })
        .expect("alterar");

    let reaberto = PreferenciasStore::abrir(caminho.clone()).expect("reabrir").ler();
    assert_eq!(reaberto, store.ler());
    assert_eq!(reaberto.dispositivo_de("ana"), Some(12));
    assert_eq!(reaberto.dispositivo_de("ANA"), Some(12));
    assert_eq!(reaberto.dispositivo_de("bruno"), None);
    assert_eq!(reaberto.sugestoes_ignoradas_de(7, 42), [3, 1]);
    assert!(reaberto.sugestoes_ignoradas_de(7, 43).is_empty());
    assert!(!reaberto.sugestoes_ia);
    assert!(!reaberto.fechar_para_a_bandeja);
    assert!(reaberto.aviso_da_bandeja_visto);
    assert!(reaberto.menu_oculto);

    // Nada de segredo no arquivo das preferências.
    let texto = fs::read_to_string(&caminho).expect("arquivo");
    assert!(!texto.contains("token") && !texto.contains("senha"), "{texto}");
}

#[test]
fn o_dispositivo_de_cada_conta_fica_no_sair_da_conta() {
    let pasta = tempfile::tempdir().expect("pasta");
    let preferencias = PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("abrir");
    let sessao_store = SessaoStore::novo(pasta.path().join("sessao.dat"), CifradorFalso);
    preferencias.alterar(|p| p.guardar_dispositivo("ana", 12)).expect("ana");
    preferencias
        .alterar(|p| p.guardar_dispositivo("bruno", 15))
        .expect("bruno");
    sessao_store.salvar(&sessao()).expect("entrar");

    sessao_store.limpar().expect("sair");
    let p = PreferenciasStore::abrir(pasta.path().join("preferencias.json"))
        .expect("reabrir")
        .ler();
    assert_eq!(
        (p.dispositivo_de("ana"), p.dispositivo_de("bruno")),
        (Some(12), Some(15))
    );
}

#[test]
fn chaves_desconhecidas_ficam_e_arquivo_ilegivel_volta_ao_padrao() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    // Um arquivo de uma versão mais nova, com uma chave que esta não conhece e sem `sugestoes_ia`.
    fs::write(&caminho, r#"{"tema":"claro","janela":{"largura":900}}"#).expect("gravar");
    let store = PreferenciasStore::abrir(caminho.clone()).expect("abrir");
    assert_eq!(store.ler().tema.as_deref(), Some("claro"));
    assert!(store.ler().sugestoes_ia);
    assert!(store.ler().fechar_para_a_bandeja, "sem a chave, o padrão");
    assert!(!store.ler().menu_oculto, "sem a chave, a barra à mostra");
    store.alterar(|p| p.tema = Some("escuro".into())).expect("alterar");
    let json: serde_json::Value = serde_json::from_str(&fs::read_to_string(&caminho).expect("ler")).expect("json");
    assert_eq!(json["janela"]["largura"], 900);
    assert_eq!(json["tema"], "escuro");

    fs::write(&caminho, "{ isto não é json").expect("estragar");
    assert_eq!(
        PreferenciasStore::abrir(caminho).expect("abrir").ler(),
        Preferencias::default()
    );
}

#[test]
fn gravacao_que_falha_nao_muda_nada() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let store = PreferenciasStore::abrir(caminho.clone()).expect("abrir");
    store.alterar(|p| p.tema = Some("escuro".into())).expect("alterar");
    let antes = fs::read(&caminho).expect("arquivo");

    // O temporário vira uma pasta: a gravação falha antes de tocar no arquivo de verdade.
    fs::create_dir(pasta.path().join("preferencias.json.tmp")).expect("pasta no lugar do temporário");
    let erro = store.alterar(|p| p.tema = Some("claro".into())).expect_err("não grava");
    assert!(matches!(erro, ErroPreferencias::Arquivo(_)), "{erro:?}");
    assert_eq!(store.ler().tema.as_deref(), Some("escuro"), "a memória também não muda");
    assert_eq!(fs::read(&caminho).expect("arquivo"), antes);
}
