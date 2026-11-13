//! Teste da 2.6 (`TODO.md`, FC-204, CON-01): a lista de conversas na janela, sem janela de
//! verdade e com o servidor falso do `conversa-testes` (nada sai da máquina).
//!
//! - a conta abre a lista no `pnlLista`, com o `GET /conversas`: a ordem, o título, a prévia, o
//!   contador, o alfinete e o ícone do grupo em cada linha;
//! - "Arquivadas (N)" no fim, fechada, abre e fecha pelo clique;
//! - sem conversas, o vazio; o erro da carga com "Tentar de novo", que carrega de novo;
//! - sair da conta tira a lista.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::generated::{Badge, FrmConversas, FrmConversasComponents, FrmEstado, FrmPrincipal, Icon, Label, Panel};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-lista-de-conversas";

/// Cifrador de mentira: inverte bits (o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O núcleo com as preferências e o cofre na `pasta`, o servidor falso salvo e a sessão aberta
/// (o login da *fixture*). O `GET /conversas` responde o que `conversas` devolver a cada pedido
/// (fora da fila).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
    conversas: impl Fn() -> RespostaFalsa + Send + Sync + 'static,
) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor.despachar(move |r| match r.caminho() {
        "/api/cadastro" => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        "/api/conversas" => Some(conversas()),
        _ => None,
    });
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    nucleo
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.layout();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_principal(ui: &mut Ui) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
}

/// A lista embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// O que uma linha mostra, num texto curto: a seção (`[Arquivadas (1)] aberta`) ou a conversa
/// (`Bruno Lima | oi @Ana | 3 | fixada`).
fn linha(ui: &Ui, c: &FrmConversasComponents, indice: usize) -> Option<String> {
    let row = VirtualList::item(ui, c.lstConversas.id, indice)?;
    let achar = |nome: &str| ui.find_in(row, nome);
    let secao = Panel { id: achar("pnlSecao")? };
    if secao.visible(ui) {
        let texto = Label { id: achar("lblSecao")? }.text(ui);
        let aberta = Icon {
            id: achar("icoSecaoAberta")?,
        }
        .visible(ui);
        return Some(format!("[{texto}]{}", if aberta { " aberta" } else { "" }));
    }
    let mut partes = vec![
        Label {
            id: achar("lblTitulo")?,
        }
        .text(ui),
        Label {
            id: achar("lblPrevia")?,
        }
        .text(ui),
    ];
    let contador = Badge {
        id: achar("bdgNaoLidas")?,
    };
    if contador.visible(ui) {
        partes.push(contador.text(ui));
    }
    let (fixada, grupo) = (
        Icon {
            id: achar("icoFixada")?,
        },
        Icon { id: achar("icoGrupo")? },
    );
    if fixada.visible(ui) {
        partes.push("fixada".into());
    }
    if grupo.visible(ui) {
        partes.push("grupo".into());
    }
    Some(partes.join(" | "))
}

/// Todas as linhas à vista.
fn linhas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista(ui) else {
        return Vec::new();
    };
    if !c.lstConversas.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .filter_map(|i| linha(ui, &c, i))
        .collect()
}

/// O painel de estado da lista (o `frmEstado` dentro do `pnlEstadoLista`).
fn painel(ui: &Ui) -> Option<conversa::generated::FrmEstadoComponents> {
    let c = lista(ui)?;
    if !c.pnlEstadoLista.visible(ui) {
        return None;
    }
    ui.children(c.pnlEstadoLista.id)
        .iter()
        .find_map(|&form| FrmEstado::components_of(ui, form))
}

fn linha_da_secao(ui: &Ui, indice: usize) -> ComponentId {
    let c = lista(ui).expect("lista");
    let row = VirtualList::item(ui, c.lstConversas.id, indice).expect("a linha da seção");
    ui.find_in(row, "pnlSecao").expect("o cabeçalho")
}

#[test]
fn a_conta_abre_a_lista_com_as_conversas_do_servidor_em_ordem() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, || {
        RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))
    });
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);

    let esperado = [
        // A fixada primeiro, com o contador e a menção resumida; a direta não tem o ícone do grupo.
        "Bruno Lima | oi @Ana | 3 | fixada",
        "Projeto | 📊 Votação | grupo",
        "[Arquivadas (1)]",
    ];
    assert!(esperar(ui, |ui| linhas(ui) == esperado), "as linhas: {:?}", linhas(ui));
    assert_eq!(servidor.recebidas_em("GET", "/api/conversas").len(), 1);

    // O clique no cabeçalho abre a seção; a arquivada não tem contador nem alfinete.
    let secao = linha_da_secao(ui, 2);
    ui.fire(secao, "on_click", &EventArgs::None);
    let aberta = [
        "Bruno Lima | oi @Ana | 3 | fixada",
        "Projeto | 📊 Votação | grupo",
        "[Arquivadas (1)] aberta",
        "Conversa #43 | Sem mensagens | grupo",
    ];
    assert!(esperar(ui, |ui| linhas(ui) == aberta), "aberta: {:?}", linhas(ui));

    // E fecha de novo.
    let secao = linha_da_secao(ui, 2);
    ui.fire(secao, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| linhas(ui) == esperado), "fechada: {:?}", linhas(ui));
}

#[test]
fn sem_conversas_mostra_o_vazio() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, || RespostaFalsa::json(200, "[]"));
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);

    let vazio = |ui: &Ui| {
        painel(ui).is_some_and(|p| p.estVazio.visible(ui) && p.estVazio.title(ui) == "Nenhuma conversa ainda")
    };
    assert!(esperar(ui, vazio), "o vazio da lista");
    assert!(!lista(ui).expect("lista").lstConversas.visible(ui));
}

#[test]
fn o_erro_da_carga_mostra_tentar_de_novo_e_ele_carrega_de_novo() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let pedidos = Arc::new(AtomicUsize::new(0));
    let contador = Arc::clone(&pedidos);
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, move || {
        // O primeiro falha; os outros trazem a lista.
        if contador.fetch_add(1, Ordering::SeqCst) == 0 {
            RespostaFalsa::json(503, r#"{"error":"fora do ar"}"#)
        } else {
            RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))
        }
    });
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);

    let erro = |ui: &Ui| painel(ui).is_some_and(|p| p.estErro.visible(ui));
    assert!(esperar(ui, erro), "o erro da carga");
    let p = painel(ui).expect("painel");
    // A lista é estreita: o título curto, e a mensagem embaixo, onde quebra linha.
    assert_eq!(p.estErro.title(ui), "Erro ao carregar");
    assert_eq!(p.estErro.text(ui), "O servidor encontrou um erro. Tente de novo.");
    assert_eq!(p.estErro.action(ui), "Tentar de novo");

    ui.fire(p.estErro.id, "on_action", &EventArgs::None);
    assert!(
        esperar(ui, |ui| linhas(ui).len() == 3),
        "a lista depois de tentar: {:?}",
        linhas(ui)
    );
    assert_eq!(pedidos.load(Ordering::SeqCst), 2);
}

#[test]
fn focar_a_janela_traz_a_lista_de_novo_sem_aviso() {
    // 2.7 (FC-205, S43): o que a conta fez em outro aparelho não chega pelo socket; o foco da
    // janela traz a lista de novo, sem o "Carregando", e dois focos seguidos não repetem o pedido.
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let pedidos = Arc::new(AtomicUsize::new(0));
    let contador = Arc::clone(&pedidos);
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, move || {
        if contador.fetch_add(1, Ordering::SeqCst) == 0 {
            RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))
        } else {
            // No outro aparelho, a pessoa saiu das outras e a equipe mudou de nome.
            RespostaFalsa::json(
                200,
                r#"[{"id":42,"descricao":"Equipe nova","tipo":2,"mensagens_sem_visualizar":0}]"#,
            )
        }
    });
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui).len() == 3), "a lista: {:?}", linhas(ui));
    assert_eq!(pedidos.load(Ordering::SeqCst), 1, "mostrar a janela não recarrega");

    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.fire(principal, "on_activate", &EventArgs::None);
    let com_aviso = std::cell::Cell::new(false);
    let nova = |ui: &Ui| {
        com_aviso.set(com_aviso.get() || painel(ui).is_some());
        linhas(ui) == ["Equipe nova | Sem mensagens | grupo"]
    };
    assert!(esperar(ui, nova), "a lista nova: {:?}", linhas(ui));
    assert!(!com_aviso.get(), "a recarga não mostra o painel de estado");
    assert_eq!(pedidos.load(Ordering::SeqCst), 2);

    // Trocar de janela de novo logo em seguida não pede a lista outra vez.
    ui.fire(principal, "on_activate", &EventArgs::None);
    ui.fire(principal, "on_activate", &EventArgs::None);
    let fim = Instant::now() + Duration::from_millis(300);
    while Instant::now() < fim {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(pedidos.load(Ordering::SeqCst), 2);
}

#[test]
fn sair_da_conta_tira_a_lista() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, || {
        RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))
    });
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui).len() == 3));

    rt.block_on(nucleo.sair_da_conta());
    assert!(esperar(ui, |ui| lista(ui).is_none()), "a lista caiu com a sessão");
}
