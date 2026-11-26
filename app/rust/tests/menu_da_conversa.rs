//! Teste da 2.12 (`TODO.md`, FC-209, CON-05): o menu da conversa pelo mouse e pelo teclado, sem
//! janela de verdade, com o banco em memória e o servidor falso do `conversa-testes` (nada sai da
//! máquina). O mouse e o teclado são os do Aylis (`pointer_move`, `pointer_down`, `key_down`).
//!
//! - o "Mais opções" aparece só na linha sob o mouse (também com o mouse no botão, e depois de a
//!   lista ser preenchida de novo) e abre o menu da conversa dela;
//! - a linha recebe o foco pelo Tab; o Shift+F10 nela abre o menu, as setas e o Enter escolhem, e
//!   o Esc fecha sem fazer nada; o F10 sozinho não abre.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{Button, FrmConversas, FrmConversasComponents, FrmPrincipal, Icon, Label, Panel};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-menu";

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

/// O que o servidor guarda da conta: as fixadas, na ordem, e as arquivadas.
struct Guardado {
    fixadas: Vec<i64>,
    arquivadas: BTreeSet<i64>,
}

/// O servidor falso: os grupos "Um" a "Quatro" (o "Um" com a última mensagem mais nova), com
/// "Um", "Dois" e "Três" fixadas; o `PATCH` das fixadas e o do arquivar mudam o que ele guarda.
struct Servidor {
    http: ServidorHttpFalso,
}

const NOMES: [&str; 4] = ["Um", "Dois", "Três", "Quatro"];

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let guardado = Arc::new(Mutex::new(Guardado {
            fixadas: vec![1, 2, 3],
            arquivadas: BTreeSet::new(),
        }));
        http.despachar({
            let guardado = Arc::clone(&guardado);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => {
                    Some(RespostaFalsa::json(200, &lista(&guardado.lock().expect("guardado"))))
                }
                ("PATCH", "/api/conversa/fixadas") => {
                    let corpo = r.corpo_texto()?.to_string();
                    let pedido: serde_json::Value = serde_json::from_str(&corpo).ok()?;
                    let nova = pedido["conversas"]
                        .as_array()?
                        .iter()
                        .filter_map(serde_json::Value::as_i64)
                        .collect();
                    guardado.lock().expect("guardado").fixadas = nova;
                    Some(RespostaFalsa::json(200, &corpo))
                }
                ("PATCH", "/api/conversa/arquivada") => {
                    let pedido: serde_json::Value = serde_json::from_str(r.corpo_texto()?).ok()?;
                    let (id, arquivada) = (pedido["conversa"].as_i64()?, pedido["arquivada"].as_bool()?);
                    let mut g = guardado.lock().expect("guardado");
                    if arquivada {
                        g.arquivadas.insert(id);
                        g.fixadas.retain(|&f| f != id);
                    } else {
                        g.arquivadas.remove(&id);
                    }
                    Some(RespostaFalsa::json(
                        200,
                        &format!(r#"{{"id":{id},"arquivada":{arquivada}}}"#),
                    ))
                }
                _ => None,
            }
        });
        Self { http }
    }

    /// Os `PATCH`, na ordem: o caminho sem o `/api/conversa/` e o corpo.
    fn pedidos(&self) -> Vec<String> {
        self.http
            .recebidas()
            .iter()
            .filter(|r| r.metodo == "PATCH")
            .map(|r| {
                format!(
                    "{} {}",
                    r.caminho().trim_start_matches("/api/conversa/"),
                    r.corpo_texto().unwrap_or_default()
                )
            })
            .collect()
    }
}

/// O `GET /conversas` com o que o servidor guarda (a posição da fixada = índice + 1).
fn lista(guardado: &Guardado) -> String {
    let itens: Vec<serde_json::Value> = (1..=4_i64)
        .map(|id| {
            let fixada = guardado.fixadas.iter().position(|&f| f == id).map(|p| p + 1);
            let arquivada = guardado.arquivadas.contains(&id).then_some("2026-11-11T09:00:00.000Z");
            serde_json::json!({
                "id": id, "descricao": NOMES[usize::try_from(id - 1).unwrap_or(0)], "tipo": 2,
                "mensagem_id": 100 - id, "ultima_mensagem_texto": "oi",
                "ultima_mensagem": "2026-11-11T12:00:00.000Z",
                "mensagens_sem_visualizar": 0, "fixada_ordem": fixada, "arquivada_em": arquivada,
            })
        })
        .collect();
    serde_json::Value::Array(itens).to_string()
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor falso salvo
/// e a sessão aberta (a Ana, da *fixture* do login).
fn nucleo_na_conta(rt: &tokio::runtime::Runtime, pasta: &Path, servidor: &Servidor) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
    });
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

/// Dá tempo a um `PATCH` que não devia sair (para o teste ver que não saiu).
fn dar_tempo(ui: &mut Ui) {
    let ate = Instant::now() + Duration::from_millis(300);
    while Instant::now() < ate {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Abre a janela principal e devolve o form dela (onde o mouse e as teclas chegam).
fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

/// A lista embutida no `pnlLista`.
fn lista_na_tela(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// Um componente da linha `indice`, pelo nome.
fn na_linha(ui: &Ui, indice: usize, nome: &str) -> Option<ComponentId> {
    let c = lista_na_tela(ui)?;
    let row = VirtualList::item(ui, c.lstConversas.id, indice)?;
    ui.find_in(row, nome)
}

/// As linhas à vista, na ordem: a seção (`[Arquivadas (1)]`) ou o título da conversa, com `*` na
/// fixada.
fn linhas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista_na_tela(ui) else {
        return Vec::new();
    };
    if !c.lstConversas.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .filter_map(|i| {
            if (Panel {
                id: na_linha(ui, i, "pnlSecao")?,
            })
            .visible(ui)
            {
                let texto = Label {
                    id: na_linha(ui, i, "lblSecao")?,
                }
                .text(ui);
                return Some(format!("[{texto}]"));
            }
            if !(Panel {
                id: na_linha(ui, i, "pnlItem")?,
            })
            .visible(ui)
            {
                return None;
            }
            let titulo = Label {
                id: na_linha(ui, i, "lblTitulo")?,
            }
            .text(ui);
            let fixada = Icon {
                id: na_linha(ui, i, "icoFixada")?,
            }
            .visible(ui);
            Some(if fixada { format!("{titulo}*") } else { titulo })
        })
        .collect()
}

/// O "Mais opções" de cada uma das 4 primeiras linhas: `b` à mostra, `-` escondido.
fn botoes(ui: &Ui) -> String {
    (0..4)
        .map(|i| {
            let botao = na_linha(ui, i, "btnMaisOpcoes").map(|id| Button { id });
            if botao.is_some_and(|b| b.visible(ui)) { 'b' } else { '-' }
        })
        .collect()
}

/// O meio de um componente, no form principal.
fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = ui.absolute_rect(id).expect("o componente tem lugar");
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn mouse(posicao: PointF, botao: PointerButton) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        ..PointerEvent::default()
    }
}

/// O mouse passa para `posicao`, sem botão apertado (sem `pointer_down` antes, não é arraste).
fn passar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    ui.pointer_move(form, mouse(posicao, PointerButton::Primary));
    ui.process_posted();
    // O botão que apareceu ganha lugar no layout (antes, o retângulo dele é o de antes).
    ui.layout();
}

fn clicar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    ui.pointer_down(form, mouse(posicao, PointerButton::Primary));
    ui.pointer_up(form, mouse(posicao, PointerButton::Primary));
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    tecla_com(ui, form, key, Modifiers::default());
}

fn tecla_com(ui: &mut Ui, form: ComponentId, key: Key, modifiers: Modifiers) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers,
            ..KeyEvent::default()
        },
    );
}

fn shift() -> Modifiers {
    Modifiers {
        shift: true,
        ..Modifiers::default()
    }
}

/// O menu está aberto (a camada dele no form da janela).
fn menu_aberto(ui: &Ui, form: ComponentId) -> bool {
    ui.children(form)
        .iter()
        .any(|&c| ui.class_name(c) == Some("MenuOverlay"))
}

/// Os itens à mostra no menu, na ordem do form.
fn itens_do_menu(ui: &Ui, c: &FrmConversasComponents) -> Vec<&'static str> {
    [
        (c.mniFixar, "Fixar"),
        (c.mniDesafixar, "Desafixar"),
        (c.mniArquivar, "Arquivar"),
        (c.mniDesarquivar, "Desarquivar"),
    ]
    .into_iter()
    .filter(|(item, _)| item.visible(ui))
    .map(|(_, texto)| texto)
    .collect()
}

/// Escolhe, pelo teclado, o item `texto` do menu aberto (os escondidos não contam).
fn escolher(ui: &mut Ui, form: ComponentId, c: &FrmConversasComponents, texto: &str) {
    let itens = itens_do_menu(ui, c);
    let posicao = itens
        .iter()
        .position(|&t| t == texto)
        .unwrap_or_else(|| panic!("o menu não tem {texto}: {itens:?}"));
    for _ in 0..=posicao {
        tecla(ui, form, Key::Down);
    }
    tecla(ui, form, Key::Enter);
}

/// A linha (de 0 a 3) com o foco.
fn linha_com_o_foco(ui: &Ui, form: ComponentId) -> Option<usize> {
    let foco = ui.focused(form)?;
    (0..4).find(|&i| na_linha(ui, i, "pnlItem") == Some(foco))
}

/// Tab até a linha `indice` receber o foco (o Tab passa antes pelo que vem antes da lista).
fn tab_ate_a_linha(ui: &mut Ui, form: ComponentId, indice: usize) {
    for _ in 0..24 {
        if linha_com_o_foco(ui, form) == Some(indice) {
            return;
        }
        tecla(ui, form, Key::Tab);
    }
    panic!(
        "o Tab não chegou à linha {indice}: o foco está em {:?}",
        ui.focused(form)
    );
}

const NO_COMECO: [&str; 4] = ["Um*", "Dois*", "Três*", "Quatro"];

#[test]
fn o_mais_opcoes_aparece_so_na_linha_sob_o_mouse_e_abre_o_menu_dela() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let form = abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui) == NO_COMECO), "a lista: {:?}", linhas(ui));
    let c = lista_na_tela(ui).expect("lista");
    assert_eq!(botoes(ui), "----");

    // Na linha e no botão dela, o botão fica; em outra linha, ele vai junto.
    passar(ui, form, meio(ui, na_linha(ui, 0, "pnlItem").expect("linha")));
    assert_eq!(botoes(ui), "b---");
    let botao_do_um = na_linha(ui, 0, "btnMaisOpcoes").expect("botão");
    passar(ui, form, meio(ui, botao_do_um));
    assert_eq!(ui.hovered(form), Some(botao_do_um), "o mouse está no botão");
    assert_eq!(botoes(ui), "b---", "com o mouse no botão");
    passar(ui, form, meio(ui, na_linha(ui, 2, "pnlItem").expect("linha")));
    assert_eq!(botoes(ui), "--b-");
    // A lista preenchida de novo (a cada evento) mantém o botão na linha sob o mouse.
    VirtualList::refresh(ui, c.lstConversas.id);
    ui.layout();
    assert_eq!(botoes(ui), "--b-", "depois de preencher de novo");
    // Fora da lista, nenhum.
    passar(ui, form, meio(ui, c.edtBusca.id));
    assert_eq!(botoes(ui), "----");

    // O botão do "Dois" abre o menu dele; "Desafixar" vale para ele.
    passar(ui, form, meio(ui, na_linha(ui, 1, "pnlItem").expect("linha")));
    let botao_do_dois = na_linha(ui, 1, "btnMaisOpcoes").expect("botão");
    let botao = meio(ui, botao_do_dois);
    passar(ui, form, botao);
    assert_eq!(ui.hovered(form), Some(botao_do_dois));
    clicar(ui, form, botao);
    assert!(menu_aberto(ui, form), "o botão abre o menu");
    assert_eq!(itens_do_menu(ui, &c), ["Desafixar", "Arquivar"]);
    escolher(ui, form, &c, "Desafixar");
    assert!(!menu_aberto(ui, form));
    let sem_o_dois = ["Um*", "Três*", "Dois", "Quatro"];
    assert!(
        esperar(ui, |ui| linhas(ui) == sem_o_dois),
        "desafixou: {:?}",
        linhas(ui)
    );
    assert!(esperar(ui, |_| servidor.pedidos().len() == 1));
    assert_eq!(servidor.pedidos(), [r#"fixadas {"conversas":[1,3]}"#]);
}

#[test]
fn shift_f10_na_linha_com_o_foco_abre_o_menu_e_esc_fecha() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let form = abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui) == NO_COMECO), "a lista: {:?}", linhas(ui));
    let c = lista_na_tela(ui).expect("lista");

    // O Tab chega às linhas, uma depois da outra (o "Mais opções" fica fora do Tab).
    tab_ate_a_linha(ui, form, 0);
    tecla(ui, form, Key::Tab);
    assert_eq!(linha_com_o_foco(ui, form), Some(1));

    // O F10 sozinho não abre; o Shift+F10 abre o menu da linha com o foco, e o Esc fecha.
    tecla(ui, form, Key::F(10));
    assert!(!menu_aberto(ui, form), "o F10 sozinho não abre");
    tecla_com(ui, form, Key::F(10), shift());
    assert!(menu_aberto(ui, form), "o Shift+F10 abre");
    assert_eq!(itens_do_menu(ui, &c), ["Desafixar", "Arquivar"]);
    tecla(ui, form, Key::Down);
    tecla(ui, form, Key::Escape);
    assert!(!menu_aberto(ui, form), "o Esc fecha");
    dar_tempo(ui);
    assert!(
        servidor.pedidos().is_empty(),
        "o Esc não faz nada: {:?}",
        servidor.pedidos()
    );

    // De novo, pelas setas e o Enter: "Arquivar" leva o "Dois" para as arquivadas.
    tab_ate_a_linha(ui, form, 1);
    tecla_com(ui, form, Key::F(10), shift());
    escolher(ui, form, &c, "Arquivar");
    assert!(!menu_aberto(ui, form));
    let arquivado = ["Um*", "Três*", "Quatro", "[Arquivadas (1)]"];
    assert!(esperar(ui, |ui| linhas(ui) == arquivado), "arquivou: {:?}", linhas(ui));
    assert!(esperar(ui, |_| servidor.pedidos().len() == 1));
    assert_eq!(servidor.pedidos(), [r#"arquivada {"conversa":2,"arquivada":true}"#]);
}
