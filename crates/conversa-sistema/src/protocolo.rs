//! O protocolo `conversa://` (TODO 5.8, FC-617, CON-12, DSK-28; o contorno da IR-17 do doc 09):
//!
//! - **o link:** `conversa://conversa/<id>` e `conversa://conversa/<id>?mensagem=<id>` abrem a
//!   conversa (o salto à mensagem é o FC-505, Etapa 7). O link vem de fora (uma página, um e-mail,
//!   outro programa): [`ler_link`] só aceita o formato exato, com **ids numéricos** positivos, e
//!   recusa todo o resto (o id vazio, negativo, com letras, enorme, o `..`, o `%2F`, o parâmetro a
//!   mais, o texto depois do id). O texto do link nunca vai ao registro do app;
//! - **o registro no Windows:** a chave `HKEY_CURRENT_USER\Software\Classes\conversa` (o
//!   `URL Protocol`, o ícone e o `shell\open\command` com `"<exe>" "%1"`), gravada pelo app quando
//!   falta ou aponta para um executável que não existe mais ([`registrar_se_preciso`]). O
//!   instalador da Etapa 9 grava a mesma chave. Tudo pelas [`ChavesDoUsuario`]: nos testes, um
//!   falso (nenhum teste escreve no registro do Windows nem abre o `conversa://`).

use std::fmt;
use std::path::Path;

use crate::chaves_do_usuario::{ChavesDoUsuario, ErroDasChaves};
use crate::iniciar_com_o_windows::{caminho_que_serve, mesmo_comando};

/// O esquema do link (sem o `:`).
pub const ESQUEMA: &str = "conversa";

/// A chave do protocolo (relativa ao `HKEY_CURRENT_USER`).
pub const CHAVE_DO_PROTOCOLO: &str = "Software\\Classes\\conversa";
/// O ícone que o Windows mostra para o link.
pub const CHAVE_DO_ICONE: &str = "Software\\Classes\\conversa\\DefaultIcon";
/// O comando que abre o link.
pub const CHAVE_DO_COMANDO: &str = "Software\\Classes\\conversa\\shell\\open\\command";
/// O valor que diz ao Windows que a chave é de um protocolo (vazio).
pub const NOME_DO_PROTOCOLO: &str = "URL Protocol";
/// O "(Padrão)" da chave do protocolo.
pub const DESCRICAO_DO_PROTOCOLO: &str = "URL:Conversa";

/// O começo de todo link do Conversa (sem diferenciar maiúsculas, como os esquemas).
const PREFIXO: &str = "conversa:";
/// O único "lugar" do link, depois do `//`.
const LUGAR_DA_CONVERSA: &str = "conversa";
/// O único parâmetro aceito.
const PARAMETRO_DA_MENSAGEM: &str = "mensagem=";

/// O que um link bom pede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkDoConversa {
    /// A conversa que abre.
    pub conversa_id: i64,
    /// A mensagem dela (o salto é o FC-505, da Etapa 7: até lá, só a conversa abre).
    pub mensagem_id: Option<i64>,
}

/// O que um argumento é, para o protocolo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeituraDoLink {
    /// Não começa com `conversa:` (outro argumento, ou o link de outro esquema).
    NaoE,
    /// Começa com `conversa:`, mas não está no formato: nada abre.
    Recusado,
    /// O link bom.
    Link(LinkDoConversa),
}

/// Lê um argumento como link do `conversa://` (o Windows passa o link inteiro, como o `%1`).
pub fn ler_link(texto: &str) -> LeituraDoLink {
    let Some(resto) = tirar_o_esquema(texto) else {
        return LeituraDoLink::NaoE;
    };
    match ler_o_resto(resto) {
        Some(link) => LeituraDoLink::Link(link),
        None => LeituraDoLink::Recusado,
    }
}

/// O link que abre a conversa (`conversa://conversa/<id>`), o mesmo que o [`ler_link`] aceita: o
/// endereço do toast de mensagem (a ativação por protocolo, CON-12; o contorno da IR-19). `None`
/// para o id que o servidor nunca manda (≤ 0).
pub fn link_da_conversa(conversa_id: i64) -> Option<String> {
    (conversa_id > 0).then(|| format!("{ESQUEMA}://{LUGAR_DA_CONVERSA}/{conversa_id}"))
}

/// O que vem depois do `conversa:`, se o texto começa com ele.
fn tirar_o_esquema(texto: &str) -> Option<&str> {
    let cabeca = texto.get(..PREFIXO.len())?;
    if !cabeca.eq_ignore_ascii_case(PREFIXO) {
        return None;
    }
    texto.get(PREFIXO.len()..)
}

/// `//conversa/<id>` com o `?mensagem=<id>` opcional, e nada mais.
fn ler_o_resto(resto: &str) -> Option<LinkDoConversa> {
    let caminho = resto.strip_prefix("//")?;
    let (caminho, consulta) = match caminho.split_once('?') {
        Some((caminho, consulta)) => (caminho, Some(consulta)),
        None => (caminho, None),
    };
    let (lugar, id) = caminho.split_once('/')?;
    if !lugar.eq_ignore_ascii_case(LUGAR_DA_CONVERSA) {
        return None;
    }
    let conversa_id = ler_id(id)?;
    let mensagem_id = match consulta {
        None => None,
        Some(consulta) => Some(ler_id(consulta.strip_prefix(PARAMETRO_DA_MENSAGEM)?)?),
    };
    Some(LinkDoConversa {
        conversa_id,
        mensagem_id,
    })
}

/// Um id do servidor: só dígitos ASCII (o `parse` aceitaria o `+`), sem zero na frente (o `0`
/// também fica de fora: o id é positivo) e dentro do `i64` (o vazio e o enorme, o `parse` recusa).
fn ler_id(texto: &str) -> Option<i64> {
    if !texto.bytes().all(|b| b.is_ascii_digit()) || texto.starts_with('0') {
        return None;
    }
    texto.parse::<i64>().ok()
}

/// Por que o protocolo não foi registrado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoProtocolo {
    /// O caminho do executável não serve: vazio, relativo ou com aspas.
    CaminhoInvalido,
    /// O registro recusou.
    Registro(ErroDasChaves),
}

impl fmt::Display for ErroDoProtocolo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CaminhoInvalido => f.write_str("o caminho do executável não serve para o conversa://"),
            Self::Registro(erro) => erro.fmt(f),
        }
    }
}

impl std::error::Error for ErroDoProtocolo {}

impl From<ErroDasChaves> for ErroDoProtocolo {
    fn from(erro: ErroDasChaves) -> Self {
        Self::Registro(erro)
    }
}

/// Como está o `conversa://` no Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoDoProtocolo {
    /// Sem o comando (ou sem o `URL Protocol`): o Windows não sabe abrir o link.
    Ausente,
    /// Abre este executável.
    DesteExecutavel,
    /// Abre outro executável, que existe (outra instalação, a do instalador): fica como está.
    DeOutroExecutavel,
    /// Abre um executável que não existe mais (a pasta que mudou, a instalação apagada).
    Quebrado,
}

/// O comando que abre o link: `"<exe>" "%1"` (o `%1` entre aspas: o link chega inteiro, como um
/// argumento só). `None` se o caminho não serve.
pub fn comando_de_abrir(exe: &Path) -> Option<String> {
    let caminho = caminho_que_serve(exe)?;
    Some(format!("\"{caminho}\" \"%1\""))
}

/// Grava a chave do protocolo para o `exe` (o comando por último: sem ele, nada abre).
pub fn registrar(chaves: &dyn ChavesDoUsuario, exe: &Path) -> Result<(), ErroDoProtocolo> {
    let caminho = caminho_que_serve(exe).ok_or(ErroDoProtocolo::CaminhoInvalido)?;
    let comando = comando_de_abrir(exe).ok_or(ErroDoProtocolo::CaminhoInvalido)?;
    chaves.gravar(CHAVE_DO_PROTOCOLO, "", DESCRICAO_DO_PROTOCOLO)?;
    chaves.gravar(CHAVE_DO_PROTOCOLO, NOME_DO_PROTOCOLO, "")?;
    chaves.gravar(CHAVE_DO_ICONE, "", &format!("\"{caminho}\",0"))?;
    chaves.gravar(CHAVE_DO_COMANDO, "", &comando)?;
    Ok(())
}

/// Como está o protocolo para o `exe`. `existe` diz se um executável está no disco (o app usa o
/// `Path::exists`; os testes, um falso).
pub fn situacao(
    chaves: &dyn ChavesDoUsuario,
    exe: &Path,
    existe: &dyn Fn(&Path) -> bool,
) -> Result<SituacaoDoProtocolo, ErroDasChaves> {
    let Some(gravado) = chaves.ler(CHAVE_DO_COMANDO, "")? else {
        return Ok(SituacaoDoProtocolo::Ausente);
    };
    if chaves.ler(CHAVE_DO_PROTOCOLO, NOME_DO_PROTOCOLO)?.is_none() {
        return Ok(SituacaoDoProtocolo::Ausente);
    }
    if comando_de_abrir(exe).is_some_and(|esperado| mesmo_comando(&gravado, &esperado)) {
        return Ok(SituacaoDoProtocolo::DesteExecutavel);
    }
    Ok(match executavel_do_comando(&gravado) {
        Some(outro) if existe(Path::new(outro)) => SituacaoDoProtocolo::DeOutroExecutavel,
        _ => SituacaoDoProtocolo::Quebrado,
    })
}

/// O que o app faz ao abrir: grava a chave quando ela falta ou está quebrada; a deste executável e
/// a de outro que existe ficam. Devolve a situação de antes.
pub fn registrar_se_preciso(
    chaves: &dyn ChavesDoUsuario,
    exe: &Path,
    existe: &dyn Fn(&Path) -> bool,
) -> Result<SituacaoDoProtocolo, ErroDoProtocolo> {
    let antes = situacao(chaves, exe, existe)?;
    if matches!(antes, SituacaoDoProtocolo::Ausente | SituacaoDoProtocolo::Quebrado) {
        registrar(chaves, exe)?;
    }
    Ok(antes)
}

/// O executável de um comando gravado: o que está entre as primeiras aspas, ou, sem elas, até o
/// primeiro espaço.
fn executavel_do_comando(comando: &str) -> Option<&str> {
    let comando = comando.trim_start();
    let exe = match comando.strip_prefix('"') {
        Some(resto) => resto.split_once('"')?.0,
        None => comando.split_whitespace().next()?,
    };
    (!exe.is_empty()).then_some(exe)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn link(conversa_id: i64, mensagem_id: Option<i64>) -> LeituraDoLink {
        LeituraDoLink::Link(LinkDoConversa {
            conversa_id,
            mensagem_id,
        })
    }

    #[test]
    fn o_link_bom_da_a_conversa_e_a_mensagem() {
        assert_eq!(ler_link("conversa://conversa/12?mensagem=345"), link(12, Some(345)));
        assert_eq!(ler_link("conversa://conversa/12"), link(12, None));
        // O esquema e o lugar não diferenciam maiúsculas (os esquemas e os nomes de lugar).
        assert_eq!(ler_link("CONVERSA://Conversa/7"), link(7, None));
        assert_eq!(
            ler_link("conversa://conversa/9223372036854775807?mensagem=9223372036854775807"),
            link(i64::MAX, Some(i64::MAX))
        );
    }

    #[test]
    fn o_link_da_conversa_e_o_que_o_ler_link_aceita() {
        assert_eq!(link_da_conversa(42).as_deref(), Some("conversa://conversa/42"));
        for id in [1, 42, i64::MAX] {
            let texto = link_da_conversa(id).expect("o id positivo tem link");
            assert_eq!(ler_link(&texto), link(id, None), "{texto}");
        }
        assert_eq!(link_da_conversa(0), None);
        assert_eq!(link_da_conversa(-5), None);
    }

    /// As entradas ruins do pedido do lote (id vazio, negativo, com letras, enorme, `..`, `%2F`,
    /// outro esquema, parâmetro a mais, texto depois do id) e as vizinhas.
    #[test]
    fn as_entradas_ruins_sao_recusadas() {
        let enorme = format!("conversa://conversa/{}", "9".repeat(5000));
        let ruins = [
            // o id vazio
            "conversa://conversa/",
            "conversa://conversa",
            "conversa://conversa/?mensagem=1",
            "conversa:",
            "conversa://",
            // negativo, zero, com sinal, com zero na frente
            "conversa://conversa/-12",
            "conversa://conversa/0",
            "conversa://conversa/+12",
            "conversa://conversa/012",
            // com letras, espaços e dígitos que não são ASCII
            "conversa://conversa/12a",
            "conversa://conversa/abc",
            "conversa://conversa/0x1F",
            "conversa://conversa/1e3",
            "conversa://conversa/1 2",
            "conversa://conversa/\u{FF11}\u{FF12}",
            "conversa://conversa/\u{0661}\u{0662}",
            // enorme (fora do `i64`) e longo demais
            "conversa://conversa/99999999999999999999",
            "conversa://conversa/9223372036854775808",
            enorme.as_str(),
            // o `..`, as barras e o `%2F`
            "conversa://conversa/..",
            "conversa://conversa/../12",
            "conversa://conversa/12/..",
            "conversa://conversa/%2F12",
            "conversa://conversa/12%2F",
            "conversa://conversa%2F12",
            "conversa://conversa//12",
            "conversa://conversa/12/",
            "conversa://conversa\\12",
            // o lugar errado e o link sem o `//`
            "conversa://outra/12",
            "conversa://conversas/12",
            "conversa:///12",
            "conversa:conversa/12",
            "conversa:/conversa/12",
            // o parâmetro a mais, o outro parâmetro, o vazio e o ruim
            "conversa://conversa/12?mensagem=345&outro=1",
            "conversa://conversa/12?outro=1",
            "conversa://conversa/12?outro=1&mensagem=345",
            "conversa://conversa/12?",
            "conversa://conversa/12?mensagem=",
            "conversa://conversa/12?mensagem=-5",
            "conversa://conversa/12?mensagem=0",
            "conversa://conversa/12?mensagem=5a",
            "conversa://conversa/12?mensagem=345?mensagem=1",
            "conversa://conversa/12?MENSAGEM=345",
            "conversa://conversa/12?mensagem%3D345",
            // o texto depois do id
            "conversa://conversa/12 depois",
            "conversa://conversa/12#topo",
            "conversa://conversa/12;x",
            "conversa://conversa/12\0",
            "conversa://conversa/12\n",
            "conversa://conversa/12?mensagem=345 depois",
            "conversa://conversa/12?mensagem=345#topo",
        ];
        for ruim in ruins {
            let curto: String = ruim.chars().take(60).collect();
            assert_eq!(ler_link(ruim), LeituraDoLink::Recusado, "{curto:?}");
        }
    }

    #[test]
    fn outro_esquema_nao_e_link_do_conversa() {
        for outro in [
            "http://conversa/12",
            "https://conversa.exemplo/conversa/12",
            "file:///C:/conversa/12",
            "conversas://conversa/12",
            "javascript:alert(1)",
            " conversa://conversa/12",
            "--minimizado",
            "",
            "c",
            "\u{00E7}onversa://conversa/12",
        ] {
            assert_eq!(ler_link(outro), LeituraDoLink::NaoE, "{outro:?}");
        }
    }

    #[test]
    fn o_executavel_do_comando_gravado() {
        assert_eq!(
            executavel_do_comando("\"C:\\Program Files\\Conversa\\conversa.exe\" \"%1\""),
            Some("C:\\Program Files\\Conversa\\conversa.exe")
        );
        assert_eq!(
            executavel_do_comando("C:\\Conversa\\c.exe %1"),
            Some("C:\\Conversa\\c.exe")
        );
        assert_eq!(executavel_do_comando("\"\" \"%1\""), None);
        assert_eq!(executavel_do_comando("\"C:\\sem-fim"), None);
        assert_eq!(executavel_do_comando("   "), None);
    }
}

// Os caminhos dos testes são do Windows (`C:\…` só é absoluto lá).
#[cfg(all(test, windows))]
mod testes_do_registro {
    use std::path::PathBuf;
    use std::sync::PoisonError;

    use super::*;
    use crate::chaves_do_usuario::falso::ChavesNaMemoria;

    const EXE: &str = "C:\\Program Files\\Conversa\\conversa.exe";
    const OUTRO: &str = "D:\\Antigo\\Conversa\\conversa.exe";

    fn exe() -> PathBuf {
        PathBuf::from(EXE)
    }

    fn existe_so_o(caminho: &'static str) -> impl Fn(&Path) -> bool {
        move |p: &Path| p == Path::new(caminho)
    }

    fn recusar(chaves: &ChavesNaMemoria, sim: bool) {
        *chaves.recusar.lock().unwrap_or_else(PoisonError::into_inner) = sim;
    }

    #[test]
    fn o_registro_tem_o_protocolo_o_icone_e_o_comando_com_o_link_entre_aspas() {
        let chaves = ChavesNaMemoria::default();
        registrar(&chaves, &exe()).expect("registrou");
        let raiz = CHAVE_DO_PROTOCOLO.to_lowercase();
        assert_eq!(
            chaves.todos(),
            vec![
                (raiz.clone(), String::new(), "URL:Conversa".to_string()),
                (raiz.clone(), "url protocol".to_string(), String::new()),
                (format!("{raiz}\\defaulticon"), String::new(), format!("\"{EXE}\",0")),
                (
                    format!("{raiz}\\shell\\open\\command"),
                    String::new(),
                    format!("\"{EXE}\" \"%1\"")
                ),
            ],
            "só a chave do conversa, no Classes do usuário"
        );
        assert_eq!(
            situacao(&chaves, &exe(), &existe_so_o(EXE)),
            Ok(SituacaoDoProtocolo::DesteExecutavel)
        );
    }

    #[test]
    fn so_registra_quando_falta_ou_esta_quebrado() {
        // Ausente: grava.
        let chaves = ChavesNaMemoria::default();
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), &existe_so_o(EXE)),
            Ok(SituacaoDoProtocolo::Ausente)
        );
        assert_eq!(chaves.todos().len(), 4);

        // Deste executável: não grava de novo (com o registro recusando, nada falha).
        recusar(&chaves, true);
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), &existe_so_o(EXE)),
            Ok(SituacaoDoProtocolo::DesteExecutavel)
        );
        recusar(&chaves, false);

        // De outro executável que existe: fica o dele.
        let chaves = ChavesNaMemoria::default();
        registrar(&chaves, Path::new(OUTRO)).expect("o outro");
        let antes = chaves.todos();
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), &existe_so_o(OUTRO)),
            Ok(SituacaoDoProtocolo::DeOutroExecutavel)
        );
        assert_eq!(chaves.todos(), antes, "a chave do outro ficou");

        // De outro que não existe mais: este assume.
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), &existe_so_o(EXE)),
            Ok(SituacaoDoProtocolo::Quebrado)
        );
        assert_eq!(
            situacao(&chaves, &exe(), &existe_so_o(EXE)),
            Ok(SituacaoDoProtocolo::DesteExecutavel)
        );

        // Sem o `URL Protocol`, o Windows não abre: conta como ausente e grava.
        chaves
            .apagar_valor(CHAVE_DO_PROTOCOLO, NOME_DO_PROTOCOLO)
            .expect("apagou");
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), &existe_so_o(EXE)),
            Ok(SituacaoDoProtocolo::Ausente)
        );
        assert_eq!(chaves.todos().len(), 4);

        // O mesmo caminho em minúsculas é este executável.
        let minusculas = PathBuf::from(EXE.to_lowercase());
        assert_eq!(
            situacao(&chaves, &minusculas, &|_: &Path| false),
            Ok(SituacaoDoProtocolo::DesteExecutavel)
        );
    }

    #[test]
    fn o_caminho_que_nao_serve_nao_vai_ao_registro() {
        for ruim in ["", "conversa.exe", "C:\\Conversa\\con\"versa.exe"] {
            let chaves = ChavesNaMemoria::default();
            assert_eq!(
                registrar(&chaves, Path::new(ruim)),
                Err(ErroDoProtocolo::CaminhoInvalido),
                "{ruim:?}"
            );
            assert_eq!(
                registrar_se_preciso(&chaves, Path::new(ruim), &|_: &Path| true),
                Err(ErroDoProtocolo::CaminhoInvalido),
                "{ruim:?}"
            );
            assert!(chaves.todos().is_empty(), "{ruim:?}");
        }
    }

    #[test]
    fn a_recusa_do_registro_volta_como_erro() {
        let chaves = ChavesNaMemoria::default();
        recusar(&chaves, true);
        assert!(matches!(
            registrar_se_preciso(&chaves, &exe(), &existe_so_o(EXE)),
            Err(ErroDoProtocolo::Registro(_))
        ));
        assert!(chaves.todos().is_empty());
    }
}
