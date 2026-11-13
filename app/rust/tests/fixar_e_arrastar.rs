//! Teste da 2.10 (`TODO.md`, FC-207, CON-03): fixar, desafixar e arrastar as fixadas na lista,
//! sem janela de verdade, com o banco em memória e o servidor falso do `conversa-testes` (nada
//! sai da máquina). O mouse é o do Aylis (`pointer_down`, `pointer_move`, `pointer_up`).
//!
//! - o clique direito abre o menu com "Fixar" ou "Desafixar", conforme a conversa; a escolha
//!   muda a lista e manda a lista inteira das fixadas;
//! - arrastar uma fixada mostra a linha de posição na metade de cima (antes) ou de baixo
//!   (depois) da outra; soltar muda a ordem; sem mudança, nada vai ao servidor;
//! - a que não é fixada não arrasta, nem a fixada com termo no "Pesquisar..."; Esc cancela;
//! - o erro do servidor volta a ordem dele.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{Edit, FrmConversas, FrmConversasComponents, FrmPrincipal, Icon, Label, Layout, Panel};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-das-fixadas";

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

/// O servidor falso: os grupos "Um" a "Quatro" (o "Um" com a última mensagem mais nova), as
/// fixadas na ordem que ele guarda (Um, Dois e Três no começo), o `PATCH /conversa/fixadas` que
/// troca essa ordem e, quando o teste manda, a recusa (o 500, com o corpo atrasado para o teste
/// ver a ordem nova antes da resposta).
struct Servidor {
    http: ServidorHttpFalso,
    recusar: Arc<AtomicBool>,
}

const NOMES: [&str; 4] = ["Um", "Dois", "Três", "Quatro"];

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let ordem = Arc::new(Mutex::new(vec![1_i64, 2, 3]));
        let recusar = Arc::new(AtomicBool::new(false));
        http.despachar({
            let ordem = Arc::clone(&ordem);
            let recusar = Arc::clone(&recusar);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista(&ordem.lock().expect("ordem")))),
                ("PATCH", "/api/conversa/fixadas") if recusar.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#).com_atraso(Duration::from_millis(300)))
                }
                ("PATCH", "/api/conversa/fixadas") => {
                    let corpo = r.corpo_texto().unwrap_or_default().to_string();
                    let pedido: serde_json::Value = serde_json::from_str(&corpo).ok()?;
                    let nova = pedido["conversas"]
                        .as_array()?
                        .iter()
                        .filter_map(serde_json::Value::as_i64)
                        .collect();
                    *ordem.lock().expect("ordem") = nova;
                    Some(RespostaFalsa::json(200, &corpo))
                }
                _ => None,
            }
        });
        Self { http, recusar }
    }

    /// Os corpos dos `PATCH /conversa/fixadas`, na ordem.
    fn ordens_enviadas(&self) -> Vec<String> {
        self.http
            .recebidas_em("PATCH", "/api/conversa/fixadas")
            .iter()
            .filter_map(|r| r.corpo_texto().map(str::to_string))
            .collect()
    }

    fn leituras_da_lista(&self) -> usize {
        self.http.recebidas_em("GET", "/api/conversas").len()
    }
}

/// O `GET /conversas` com a ordem das fixadas `ordem` (posição = índice + 1).
fn lista(ordem: &[i64]) -> String {
    let itens: Vec<serde_json::Value> = (1..=4_i64)
        .map(|id| {
            let fixada = ordem.iter().position(|&f| f == id).map(|p| p + 1);
            serde_json::json!({
                "id": id, "descricao": NOMES[usize::try_from(id - 1).unwrap_or(0)], "tipo": 2,
                "mensagem_id": 100 - id, "ultima_mensagem_texto": "oi",
                "ultima_mensagem": "2026-11-11T12:00:00.000Z",
                "mensagens_sem_visualizar": 0, "fixada_ordem": fixada,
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

/// A cópia do modelo na linha `indice` e um componente dela pelo nome.
fn na_linha(ui: &Ui, indice: usize, nome: &str) -> Option<ComponentId> {
    let c = lista_na_tela(ui)?;
    let row = VirtualList::item(ui, c.lstConversas.id, indice)?;
    ui.find_in(row, nome)
}

/// As conversas à vista, na ordem: o título, com `*` na fixada.
fn conversas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista_na_tela(ui) else {
        return Vec::new();
    };
    if !c.lstConversas.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .filter_map(|i| {
            let item = na_linha(ui, i, "pnlItem")?;
            if !(Panel { id: item }).visible(ui) {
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

/// O que o arraste mostra em cada linha: `-` sem nada, `r` a que recebe, `^` e `v` a linha de
/// posição em cima ou embaixo, `o` a fixada arrastada (apagada).
fn marcas(ui: &Ui) -> String {
    (0..4)
        .map(|i| {
            let painel = |nome: &str| na_linha(ui, i, nome).map(|id| Panel { id });
            let recebe = na_linha(ui, i, "lytSoltar").is_some_and(|id| (Layout { id }).visible(ui));
            let antes = painel("pnlLinhaAntes").is_some_and(|p| p.visible(ui));
            let depois = painel("pnlLinhaDepois").is_some_and(|p| p.visible(ui));
            let apagada = painel("pnlItem").is_some_and(|p| p.opacity(ui) < 1.0);
            match (apagada, recebe, antes, depois) {
                (true, ..) => 'o',
                (_, true, true, _) => '^',
                (_, true, _, true) => 'v',
                (_, true, ..) => 'r',
                _ => '-',
            }
        })
        .collect()
}

/// Um ponto da linha `indice`, no form principal: no meio da largura e a `fracao` da altura
/// (0,25 é a metade de cima; 0,75, a de baixo).
fn ponto(ui: &Ui, indice: usize, fracao: f32) -> PointF {
    let item = na_linha(ui, indice, "pnlItem").expect("a linha está à vista");
    let r = ui.absolute_rect(item).expect("a linha tem lugar");
    PointF::new(r.x + r.width / 2.0, r.y + r.height * fracao)
}

fn mouse(posicao: PointF, botao: PointerButton) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        ..PointerEvent::default()
    }
}

/// Pressiona na linha `de` e anda um pouco (o arraste começa depois de alguns pontos).
fn pegar(ui: &mut Ui, form: ComponentId, de: usize) {
    let inicio = ponto(ui, de, 0.5);
    ui.pointer_down(form, mouse(inicio, PointerButton::Primary));
    let andou = PointF::new(inicio.x + 4.0, inicio.y + 12.0);
    ui.pointer_move(form, mouse(andou, PointerButton::Primary));
}

fn mover(ui: &mut Ui, form: ComponentId, para: usize, fracao: f32) {
    let alvo = ponto(ui, para, fracao);
    ui.pointer_move(form, mouse(alvo, PointerButton::Primary));
}

fn soltar(ui: &mut Ui, form: ComponentId, em: usize, fracao: f32) {
    let alvo = ponto(ui, em, fracao);
    ui.pointer_up(form, mouse(alvo, PointerButton::Primary));
}

/// O clique direito na linha `indice` (abre o menu da conversa).
fn clique_direito(ui: &mut Ui, form: ComponentId, indice: usize) {
    let p = ponto(ui, indice, 0.5);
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

fn pesquisar(ui: &mut Ui, texto: &str) {
    let campo: Edit = lista_na_tela(ui).expect("lista").edtBusca;
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
}

/// Espera os `quantos` `PATCH` chegarem ao servidor (a lista muda antes, na hora).
fn esperar_as_ordens(ui: &mut Ui, servidor: &Servidor, quantos: usize) {
    assert!(
        esperar(ui, |_| servidor.ordens_enviadas().len() >= quantos),
        "os PATCH: {:?}",
        servidor.ordens_enviadas()
    );
}

/// Dá tempo a um `PATCH` que não devia sair (para o teste ver que não saiu).
fn dar_tempo(ui: &mut Ui) {
    let ate = Instant::now() + Duration::from_millis(300);
    while Instant::now() < ate {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(5));
    }
}

const NO_COMECO: [&str; 4] = ["Um*", "Dois*", "Três*", "Quatro"];

#[test]
fn o_menu_fixa_no_fim_e_desafixa() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let form = abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == NO_COMECO),
        "a lista: {:?}",
        conversas(ui)
    );
    let c = lista_na_tela(ui).expect("lista");

    // Na que não é fixada, só o "Fixar"; ela entra no fim das fixadas.
    clique_direito(ui, form, 3);
    assert!(c.mniFixar.visible(ui) && !c.mniDesafixar.visible(ui));
    tecla(ui, form, Key::Down);
    tecla(ui, form, Key::Enter);
    let todas = ["Um*", "Dois*", "Três*", "Quatro*"];
    assert!(esperar(ui, |ui| conversas(ui) == todas), "fixou: {:?}", conversas(ui));

    // Na fixada, só o "Desafixar"; as de baixo sobem, e ela volta para o lugar das outras.
    clique_direito(ui, form, 0);
    assert!(c.mniDesafixar.visible(ui) && !c.mniFixar.visible(ui));
    tecla(ui, form, Key::Down);
    tecla(ui, form, Key::Enter);
    let sem_o_um = ["Dois*", "Três*", "Quatro*", "Um"];
    assert!(
        esperar(ui, |ui| conversas(ui) == sem_o_um),
        "desafixou: {:?}",
        conversas(ui)
    );

    // A lista inteira, na ordem, a cada vez.
    esperar_as_ordens(ui, &servidor, 2);
    assert_eq!(
        servidor.ordens_enviadas(),
        [r#"{"conversas":[1,2,3,4]}"#, r#"{"conversas":[2,3,4]}"#]
    );
}

#[test]
fn arrastar_a_fixada_para_antes_ou_depois_de_outra() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let form = abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == NO_COMECO),
        "a lista: {:?}",
        conversas(ui)
    );
    assert_eq!(marcas(ui), "----");

    // O "Três" pego: ele fica apagado, e as outras fixadas recebem (a que não é, não).
    pegar(ui, form, 2);
    assert_eq!(marcas(ui), "rro-");
    // A linha de posição segue a metade do "Um" sob o mouse.
    mover(ui, form, 0, 0.25);
    assert_eq!(marcas(ui), "^ro-");
    mover(ui, form, 0, 0.75);
    assert_eq!(marcas(ui), "vro-");
    mover(ui, form, 1, 0.25);
    assert_eq!(marcas(ui), "r^o-");
    // Solto na metade de cima do "Um": vai para o começo, e as marcas somem.
    mover(ui, form, 0, 0.25);
    soltar(ui, form, 0, 0.25);
    assert_eq!(marcas(ui), "----");
    let tres_primeiro = ["Três*", "Um*", "Dois*", "Quatro"];
    assert!(
        esperar(ui, |ui| conversas(ui) == tres_primeiro),
        "antes do Um: {:?}",
        conversas(ui)
    );

    // O "Três" (agora em cima) na metade de baixo do "Dois": vai para depois dele.
    pegar(ui, form, 0);
    mover(ui, form, 2, 0.75);
    soltar(ui, form, 2, 0.75);
    assert!(
        esperar(ui, |ui| conversas(ui) == NO_COMECO),
        "depois do Dois: {:?}",
        conversas(ui)
    );

    // Logo antes da de baixo é o mesmo lugar: nada vai ao servidor.
    esperar_as_ordens(ui, &servidor, 2);
    pegar(ui, form, 0);
    mover(ui, form, 1, 0.25);
    soltar(ui, form, 1, 0.25);
    // Esc no meio cancela.
    pegar(ui, form, 2);
    mover(ui, form, 0, 0.25);
    tecla(ui, form, Key::Escape);
    soltar(ui, form, 0, 0.25);
    assert_eq!(marcas(ui), "----");
    dar_tempo(ui);
    assert_eq!(conversas(ui), NO_COMECO);
    assert_eq!(
        servidor.ordens_enviadas(),
        [r#"{"conversas":[3,1,2]}"#, r#"{"conversas":[1,2,3]}"#]
    );

    // A que não é fixada não arrasta.
    pegar(ui, form, 3);
    assert!(ui.drag_view(form).is_none(), "o \"Quatro\" não arrasta");
    soltar(ui, form, 0, 0.25);

    // Com termo no "Pesquisar...", nenhuma arrasta (doc 03 §7.2).
    pesquisar(ui, "r");
    let com_r = ["Três*", "Quatro"];
    assert!(
        esperar(ui, |ui| conversas(ui) == com_r),
        "com termo: {:?}",
        conversas(ui)
    );
    pegar(ui, form, 0);
    assert!(ui.drag_view(form).is_none(), "com termo, a fixada não arrasta");
    soltar(ui, form, 1, 0.25);
    dar_tempo(ui);
    assert_eq!(servidor.ordens_enviadas().len(), 2);
}

#[test]
fn o_erro_do_servidor_volta_a_ordem() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let form = abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == NO_COMECO),
        "a lista: {:?}",
        conversas(ui)
    );
    servidor.recusar.store(true, Ordering::SeqCst);
    let leituras = servidor.leituras_da_lista();

    pegar(ui, form, 2);
    mover(ui, form, 0, 0.25);
    soltar(ui, form, 0, 0.25);
    // Na hora, a ordem nova; com a recusa, a do servidor de volta (pelo `GET /conversas`).
    let tres_primeiro = ["Três*", "Um*", "Dois*", "Quatro"];
    assert!(
        esperar(ui, |ui| conversas(ui) == tres_primeiro),
        "otimista: {:?}",
        conversas(ui)
    );
    assert!(
        esperar(ui, |ui| conversas(ui) == NO_COMECO),
        "voltou: {:?}",
        conversas(ui)
    );
    assert_eq!(servidor.ordens_enviadas(), [r#"{"conversas":[3,1,2]}"#]);
    // A recarga depois do erro (a do foco da janela pode vir junto).
    assert!(servidor.leituras_da_lista() > leituras, "a recarga depois do erro");
}
