//! Teste da 2.11 (`TODO.md`, FC-208, CON-04): arquivar e desarquivar pelo menu da linha, sem
//! janela de verdade, com o banco em memória e o servidor falso do `conversa-testes` (nada sai da
//! máquina). O menu abre pelo clique direito e escolhe pelo teclado (os itens escondidos ficam de
//! fora), como no teste da 2.10.
//!
//! - na conversa da lista, "Fixar" ou "Desafixar" e "Arquivar"; na arquivada, só "Desarquivar"
//!   (como o web);
//! - arquivar leva a conversa para "Arquivadas (N)", fechada, desfixada, e as fixadas de baixo
//!   sobem; desarquivar a traz de volta sem fixar;
//! - o erro do servidor volta a lista dele.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{FrmConversas, FrmConversasComponents, FrmPrincipal, Icon, Label, Panel};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-arquivar";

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
/// "Um", "Dois" e "Três" fixadas e nenhuma arquivada; o `PATCH /conversa/arquivada` que arquiva
/// (e desfixa, como o servidor) ou desarquiva e, quando o teste manda, a recusa (o 500, atrasado
/// para o teste ver a lista nova antes da resposta).
struct Servidor {
    http: ServidorHttpFalso,
    recusar: Arc<AtomicBool>,
}

const NOMES: [&str; 4] = ["Um", "Dois", "Três", "Quatro"];

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let guardado = Arc::new(Mutex::new(Guardado {
            fixadas: vec![1, 2, 3],
            arquivadas: BTreeSet::new(),
        }));
        let recusar = Arc::new(AtomicBool::new(false));
        http.despachar({
            let guardado = Arc::clone(&guardado);
            let recusar = Arc::clone(&recusar);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => {
                    Some(RespostaFalsa::json(200, &lista(&guardado.lock().expect("guardado"))))
                }
                ("PATCH", "/api/conversa/arquivada") if recusar.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#).com_atraso(Duration::from_millis(300)))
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
        Self { http, recusar }
    }

    /// Os corpos dos `PATCH /conversa/arquivada`, na ordem.
    fn pedidos(&self) -> Vec<String> {
        self.http
            .recebidas_em("PATCH", "/api/conversa/arquivada")
            .iter()
            .filter_map(|r| r.corpo_texto().map(str::to_string))
            .collect()
    }

    fn leituras_da_lista(&self) -> usize {
        self.http.recebidas_em("GET", "/api/conversas").len()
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

/// As linhas à vista, na ordem: a seção (`[Arquivadas (1)]`, com ` aberta`) ou o título da
/// conversa, com `*` na fixada.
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
                let aberta = Icon {
                    id: na_linha(ui, i, "icoSecaoAberta")?,
                }
                .visible(ui);
                return Some(format!("[{texto}]{}", if aberta { " aberta" } else { "" }));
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

fn mouse(posicao: PointF, botao: PointerButton) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        ..PointerEvent::default()
    }
}

/// O clique direito na linha `indice` (abre o menu da conversa).
fn clique_direito(ui: &mut Ui, form: ComponentId, indice: usize) {
    let item = na_linha(ui, indice, "pnlItem").expect("a linha está à vista");
    let r = ui.absolute_rect(item).expect("a linha tem lugar");
    let p = PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0);
    ui.pointer_down(form, mouse(p, PointerButton::Secondary));
    ui.pointer_up(form, mouse(p, PointerButton::Secondary));
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
}

/// Os itens à mostra no menu aberto, na ordem do form.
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

fn abrir_a_secao(ui: &mut Ui, indice: usize) {
    let secao = na_linha(ui, indice, "pnlSecao").expect("o cabeçalho");
    ui.fire(secao, "on_click", &EventArgs::None);
}

/// Espera os `quantos` `PATCH` chegarem ao servidor (a lista muda antes, na hora).
fn esperar_os_pedidos(ui: &mut Ui, servidor: &Servidor, quantos: usize) {
    assert!(
        esperar(ui, |_| servidor.pedidos().len() >= quantos),
        "os PATCH: {:?}",
        servidor.pedidos()
    );
}

const NO_COMECO: [&str; 4] = ["Um*", "Dois*", "Três*", "Quatro"];

#[test]
fn arquivar_leva_para_as_arquivadas_desfixada_e_desarquivar_traz_de_volta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let form = abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui) == NO_COMECO), "a lista: {:?}", linhas(ui));
    let c = lista_na_tela(ui).expect("lista");

    // Na que não é fixada, "Fixar" e "Arquivar"; na fixada, "Desafixar" e "Arquivar".
    clique_direito(ui, form, 3);
    assert_eq!(itens_do_menu(ui, &c), ["Fixar", "Arquivar"]);
    tecla(ui, form, Key::Escape);
    clique_direito(ui, form, 1);
    assert_eq!(itens_do_menu(ui, &c), ["Desafixar", "Arquivar"]);

    // Arquivar o "Dois": ele sai das fixadas para "Arquivadas (1)", fechada, e o "Três" sobe.
    escolher(ui, form, &c, "Arquivar");
    let arquivado = ["Um*", "Três*", "Quatro", "[Arquivadas (1)]"];
    assert!(esperar(ui, |ui| linhas(ui) == arquivado), "arquivou: {:?}", linhas(ui));
    abrir_a_secao(ui, 3);
    let aberta = ["Um*", "Três*", "Quatro", "[Arquivadas (1)] aberta", "Dois"];
    assert!(esperar(ui, |ui| linhas(ui) == aberta), "aberta: {:?}", linhas(ui));

    // Na arquivada, só "Desarquivar": ela volta para a lista, sem fixar de novo.
    clique_direito(ui, form, 4);
    assert_eq!(itens_do_menu(ui, &c), ["Desarquivar"]);
    escolher(ui, form, &c, "Desarquivar");
    let de_volta = ["Um*", "Três*", "Dois", "Quatro"];
    assert!(
        esperar(ui, |ui| linhas(ui) == de_volta),
        "desarquivou: {:?}",
        linhas(ui)
    );

    esperar_os_pedidos(ui, &servidor, 2);
    assert_eq!(
        servidor.pedidos(),
        [
            r#"{"conversa":2,"arquivada":true}"#,
            r#"{"conversa":2,"arquivada":false}"#
        ]
    );
}

#[test]
fn o_erro_do_servidor_volta_a_lista_dele() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let form = abrir_principal(ui);
    assert!(esperar(ui, |ui| linhas(ui) == NO_COMECO), "a lista: {:?}", linhas(ui));
    let c = lista_na_tela(ui).expect("lista");
    servidor.recusar.store(true, Ordering::SeqCst);
    let leituras = servidor.leituras_da_lista();

    clique_direito(ui, form, 0);
    escolher(ui, form, &c, "Arquivar");
    // Na hora, arquivada; com a recusa, a lista do servidor de volta (pelo `GET /conversas`).
    let arquivado = ["Dois*", "Três*", "Quatro", "[Arquivadas (1)]"];
    assert!(esperar(ui, |ui| linhas(ui) == arquivado), "otimista: {:?}", linhas(ui));
    assert!(esperar(ui, |ui| linhas(ui) == NO_COMECO), "voltou: {:?}", linhas(ui));
    assert_eq!(servidor.pedidos(), [r#"{"conversa":1,"arquivada":true}"#]);
    assert!(servidor.leituras_da_lista() > leituras, "a recarga depois do erro");
}
