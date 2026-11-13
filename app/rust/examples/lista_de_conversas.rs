//! A lista de conversas numa janela de verdade (TODO 2.6, FC-204, CON-01): as capturas que os
//! testes sem janela (`tests/lista_de_conversas.rs`) não tiram, desenhadas pelo renderizador da
//! plataforma, com os casos do doc 03 CON-01.
//!
//! ```text
//! cargo run -p conversa --example lista_de_conversas -- --capturas target/capturas
//! ```
//!
//! - `--capturas <pasta>`: grava e fecha:
//!   - `lista-1280x800.png` (as seções fechadas) e `lista-720x480.png` (a janela mínima);
//!   - `lista-secoes-1280x800.png` ("Chamadas (1)" e "Arquivadas (1)" abertas);
//!   - `lista-vazia-1280x800.png` e `lista-erro-1280x800.png`.
//!
//!   Sem ele, a janela fica aberta com a lista.
//!
//! O servidor é o falso do `conversa-testes`, em `127.0.0.1`, e o núcleo fica só na memória:
//! nada sai da máquina, e nada é gravado. As datas são as de hoje, de ontem e de antes, para os
//! três rótulos da hora. A presença, o digitando e o gravando vêm de sinais de mentira (quem os
//! manda chega na 2.7 e na 2.15).

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::generated::{FrmConversas, FrmPrincipal};
use conversa::telas::conversas::ligacao::definir_sinais;
use conversa::telas::conversas::{Presenca, SinaisDaLista};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};
use time::format_description::well_known::Rfc3339;
use time::{Duration as Intervalo, OffsetDateTime};

/// Quanto esperar a janela abrir (e a plataforma pôr o desenho fora da tela) antes das capturas.
const ESPERA_PARA_ABRIR: Duration = Duration::from_millis(1200);
/// Quanto esperar o estado novo chegar à tela.
const ESPERA_DO_ESTADO: Duration = Duration::from_millis(500);

/// O que o `GET /conversas` responde agora.
const LISTA: u8 = 0;
const VAZIA: u8 = 1;
const ERRO: u8 = 2;

fn main() -> Result<(), Box<dyn Error>> {
    let capturas = ler_opcoes()?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let resposta = Arc::new(AtomicU8::new(LISTA));
    let corpo = conversas_de_exemplo()?;
    {
        let resposta = Arc::clone(&resposta);
        servidor.despachar(move |r| match r.caminho() {
            "/api/cadastro" => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            "/api/conversas" => Some(match resposta.load(Ordering::SeqCst) {
                VAZIA => RespostaFalsa::json(200, "[]"),
                ERRO => RespostaFalsa::json(503, r#"{"error":"fora do ar"}"#),
                _ => RespostaFalsa::json(200, &corpo),
            }),
            _ => None,
        });
    }
    let nucleo = Nucleo::montar(rt.handle().clone(), ConfigDoNucleo::default())?;
    let config = ServerConfig::a_partir_de(&servidor.url("/")).ok_or("o endereço do servidor falso")?;
    nucleo.servidor().salvar(config)?;
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", "senha-de-exemplo"))?;

    let app = conversa::app_com(nucleo.clone())?;
    let form = FrmPrincipal::components(&app.ui)
        .ok_or("sem a janela principal")?
        .form
        .id;
    let pasta = capturas.clone();
    let poster = app.ui.poster();
    std::thread::Builder::new().name("capturas".into()).spawn(move || {
        std::thread::sleep(ESPERA_PARA_ABRIR);
        poster.post_to(form, |ui| definir_sinais(ui, sinais_de_exemplo()));
        let Some(pasta) = pasta else {
            return;
        };
        std::thread::sleep(ESPERA_DO_ESTADO);
        let captura = |nome: &'static str, largura: f32, altura: f32| {
            let pasta = pasta.clone();
            poster.post_to(form, move |ui| capturar(ui, form, &pasta, nome, largura, altura));
        };
        captura("lista", 1280.0, 800.0);
        captura("lista", 720.0, 480.0);
        // As duas seções abertas: a de cima primeiro (abrir a de "Chamadas" empurra a outra).
        for secao in ["Chamadas", "Arquivadas"] {
            poster.post_to(form, move |ui| abrir_secao(ui, secao));
            std::thread::sleep(ESPERA_DO_ESTADO);
        }
        captura("lista-secoes", 1280.0, 800.0);

        resposta.store(VAZIA, Ordering::SeqCst);
        poster.post_to(form, recarregar_a_lista);
        std::thread::sleep(ESPERA_DO_ESTADO);
        captura("lista-vazia", 1280.0, 800.0);
        resposta.store(ERRO, Ordering::SeqCst);
        poster.post_to(form, recarregar_a_lista);
        std::thread::sleep(ESPERA_DO_ESTADO);
        captura("lista-erro", 1280.0, 800.0);
        poster.post_to(form, move |ui| {
            ui.close(form);
        });
    })?;
    std::fs::create_dir_all(capturas.as_deref().unwrap_or(Path::new(".")))?;
    app.run()?;
    Ok(())
}

/// Os casos do doc 03 CON-01, com as datas de agora.
fn conversas_de_exemplo() -> Result<String, Box<dyn Error>> {
    let agora = OffsetDateTime::now_utc();
    let quando = |atras: Intervalo| (agora - atras).format(&Rfc3339);
    let (hoje, pouco_antes, ontem, antes) = (
        quando(Intervalo::minutes(20))?,
        quando(Intervalo::minutes(95))?,
        quando(Intervalo::hours(26))?,
        quando(Intervalo::days(9))?,
    );
    let conversas = serde_json::json!([
        conversa(
            1,
            2,
            "Projeto Alpha",
            None,
            501,
            Some(&hoje),
            "Ana: ```kotlin\nval x = 1\n```",
            3,
            Some(1),
            None,
            false,
            None
        ),
        conversa(
            2,
            1,
            "Bruno Lima",
            Some(8),
            480,
            Some(&ontem),
            "oi @[Ana](7), tudo certo para amanhã?",
            0,
            Some(2),
            None,
            false,
            None
        ),
        conversa(
            3,
            1,
            "Carla Mendes",
            Some(9),
            499,
            Some(&pouco_antes),
            "imagem",
            1,
            None,
            None,
            false,
            None
        ),
        conversa(
            4,
            2,
            "Família",
            None,
            498,
            Some(&pouco_antes),
            "enquete",
            12,
            None,
            None,
            false,
            Some("🎉")
        ),
        conversa(
            5,
            1,
            "Daniel Rocha",
            Some(10),
            470,
            Some(&ontem),
            "",
            0,
            None,
            None,
            false,
            None
        ),
        conversa(
            6,
            2,
            "Conversa com um nome muito comprido para caber inteiro na lista",
            None,
            460,
            Some(&antes),
            "figurinha",
            0,
            None,
            None,
            false,
            None
        ),
        conversa(7, 2, "Novo grupo", None, 0, None, "", 0, None, None, false, None),
        conversa(
            8,
            2,
            "Ana, Bruno",
            None,
            490,
            Some(&ontem),
            "Mensagem oculta",
            0,
            None,
            None,
            true,
            None
        ),
        conversa(
            9,
            2,
            "Antiga",
            None,
            300,
            Some(&antes),
            "até mais",
            4,
            None,
            Some(&antes),
            false,
            None
        ),
    ]);
    Ok(conversas.to_string())
}

#[allow(clippy::too_many_arguments)]
fn conversa(
    id: i64,
    tipo: i64,
    descricao: &str,
    destinatario: Option<i64>,
    mensagem: i64,
    quando: Option<&str>,
    texto: &str,
    nao_lidas: i64,
    fixada: Option<i64>,
    arquivada: Option<&str>,
    chamada: bool,
    emoji: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "descricao": descricao,
        "tipo": tipo,
        "inserida": "2026-10-01T10:00:00.000Z",
        "nome": if tipo == 1 { Some(descricao) } else { None },
        "destinatario_id": destinatario,
        "mensagem_id": mensagem,
        "ultima_mensagem": quando,
        "ultima_mensagem_texto": texto,
        "mensagens_sem_visualizar": nao_lidas,
        "fixada_ordem": fixada,
        "arquivada_em": arquivada,
        "avatar_url": null,
        "chamada": chamada,
        "emoji": emoji,
    })
}

/// Bruno ativo, Carla ausente e digitando, Daniel gravando áudio.
fn sinais_de_exemplo() -> SinaisDaLista {
    let mut sinais = SinaisDaLista::default();
    sinais.presenca.insert(8, Presenca::Ativo);
    sinais.presenca.insert(9, Presenca::Ausente);
    sinais.digitando.insert(3);
    sinais.gravando.insert(5);
    sinais
}

/// Clica no cabeçalho da seção que começa com `secao`.
fn abrir_secao(ui: &mut Ui, secao: &str) {
    let Some(c) = FrmConversas::components(ui) else {
        eprintln!("sem a lista");
        return;
    };
    for i in VirtualList::visible(ui, c.lstConversas.id) {
        let Some(linha) = VirtualList::item(ui, c.lstConversas.id, i) else {
            continue;
        };
        let (Some(cabecalho), Some(rotulo)) = (ui.find_in(linha, "pnlSecao"), ui.find_in(linha, "lblSecao")) else {
            continue;
        };
        let visivel = ui.control(cabecalho).is_some_and(|b| b.visible());
        let texto = conversa::generated::Label { id: rotulo }.text(ui);
        if visivel && texto.starts_with(secao) {
            ui.fire(cabecalho, "on_click", &EventArgs::None);
            return;
        }
    }
    eprintln!("sem a seção {secao}");
}

/// Sai e entra de novo na lista (o "Tentar de novo" só aparece no erro): fecha a conta na tela e
/// abre outra vez, como a sessão nova faria.
fn recarregar_a_lista(ui: &mut Ui) {
    let Some(c) = FrmConversas::components(ui) else {
        return;
    };
    let pai = ui.parent(c.form.id);
    ui.free(c.form.id);
    let (Some(pai), Some(nucleo)) = (pai, conversa::telas::nucleo(ui)) else {
        return;
    };
    if let Err(erro) = conversa::telas::conversas::ligacao::embutir(ui, pai, &nucleo) {
        eprintln!("a lista não abriu de novo: {erro}");
    }
}

/// Grava a janela de `largura` x `altura`.
fn capturar(ui: &mut Ui, form: ComponentId, pasta: &Path, nome: &str, largura: f32, altura: f32) {
    let arquivo = format!("{nome}-{largura}x{altura}.png");
    match ui.render_png(form, largura, altura, 1.0) {
        Some(png) => match std::fs::write(pasta.join(&arquivo), png) {
            Ok(()) => println!("{}", pasta.join(&arquivo).display()),
            Err(erro) => eprintln!("{arquivo}: {erro}"),
        },
        None => eprintln!("{arquivo}: sem o desenho fora da tela nesta plataforma"),
    }
}

fn ler_opcoes() -> Result<Option<PathBuf>, Box<dyn Error>> {
    let mut capturas = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--capturas" => capturas = Some(args.next().ok_or("--capturas pede a pasta")?.into()),
            outro => return Err(format!("opção desconhecida: {outro}").into()),
        }
    }
    Ok(capturas)
}
