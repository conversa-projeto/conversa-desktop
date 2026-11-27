//! Ligar a partir do app (TODO 6.6, FC-705, CHA-01; W `App.vue` `solicitarChamada`, K
//! `feature/chamada` `Ligar.kt`): o gerenciador do núcleo com a mídia do app até a 6.4 (a
//! `MidiaAusente`: nada abre o microfone nem a câmera), o toque de verdade sobre o `LacoFalso`
//! (nada toca) e o servidor e o socket falsos (nenhuma chamada de verdade).
//!
//! - "Chamada de voz" do cabeçalho da direta manda o `PUT /chamada/iniciar` com o outro e eu, e a
//!   janela de "chamando" abre sem dona, com "Chamando...", o nome, o tipo e o "Cancelar"; o
//!   `chamando.mp3` toca em laço;
//! - "Chamada de vídeo" vai com o tipo 2, e a câmera nunca abre (a chamada fica sem mídia);
//! - no grupo, os membros vêm do `GET /conversa/usuarios` na hora;
//! - ligar de novo com a chamada aberta avisa "Já existe uma chamada em andamento" num diálogo,
//!   sem outro `PUT`; o servidor que recusa desfaz tudo (a janela fecha, o toque para) e o diálogo
//!   diz o motivo;
//! - a bolha da ligação liga de novo com o tipo dela, e o "Ligar novamente" do histórico, com as
//!   mesmas pessoas, sem abrir a conversa.
//!
//! Cancelar e sair (TODO 6.12, FC-711), o comando único da janela, da bandeja e da miniatura:
//! - o "Cancelar" da janela manda **um** `POST /chamada/cancelar` (mesmo com dois cliques) e para o
//!   `chamando.mp3`; o "×" só minimiza, e a chamada continua;
//! - enquanto a janela está aberta, o alto do menu da bandeja tem o "Cancelar a chamada" (depois,
//!   "Sair da chamada"), que faz o mesmo; no fim, o menu volta ao de sempre;
//! - o botão da miniatura (o `on_button` do `tskChamando`, ainda sem botão à mostra: IR-80) faz o
//!   mesmo;
//! - no "Encerrando...", o botão e o item da bandeja ficam travados;
//! - atendida do outro lado (o 54), "Em chamada" e "Sair da chamada": o botão manda o `sair`, e o
//!   histórico aberto lê de novo depois do fim.
//!
//! Os eventos da chamada ativa (TODO 6.13, FC-712), na chamada atendida pelo Bruno:
//! - o 55 dele numa 1:1 lê os dados e, sem mais ninguém "Entrou", manda **um** `sair` e fecha;
//! - o 52 fecha sem nada ao servidor.
//!
//! Um teste por evento, com o relógio controlado, no `conversa-chamada` (`tests/eventos_da_ativa.rs`).
//!
//! Os 45 s sem atender, o bot e a mídia ausente estão no `conversa-chamada` (`tests/ligar.rs`), com
//! o relógio controlado.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, PropValue, Ui, WindowCommand};
use conversa::componentes::dialogos;
use conversa::generated::{Button, FrmChamando, FrmChatComponents, FrmConfirmacao, FrmPrincipal, Panel, Taskbar};
use conversa::telas::chamada::chamando::{aberta, ao_mudar};
use conversa::telas::chamada::usar_o_gerenciador;
use conversa::telas::chamadas::ligacao as historico;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::{mostrar_secao, secao_atual};
use conversa_banco::Banco;
use conversa_chamada::{EstadoChamada, FaseChamada, GerenciadorChamadas, MidiaAusente, MidiaLocal, ToqueDoComputador};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_midia::{AcaoDoLaco, LacoFalso, SomEmLaco};
use conversa_modelo::RelogioDoSistema;
use conversa_modelo::chamada::{Chamada, ParticipanteChamada, StatusChamada, StatusParticipante, TipoChamada};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
/// O bastante para algo que não devia acontecer aparecer.
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-do-ligar";
/// A direta com o Bruno e o grupo "Projeto" da *fixture*.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
const INICIAR: &str = "/api/chamada/iniciar";
const CANCELAR: &str = "/api/chamada/cancelar";
const SAIR: &str = "/api/chamada/sair";
const HISTORICO: &str = "/api/chamadas";
/// O 54 do Bruno: ele atendeu a chamada 10.
const BRUNO_ENTROU: &str = r#"{"tipo":54,"chamada_id":10,"usuario_id":8}"#;

fn travar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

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

/// Uma mensagem de chamada (o conteúdo tipo 6) do Bruno na direta.
fn bolha_de_chamada(id: i64, tipo: i64) -> serde_json::Value {
    let chamada = serde_json::json!({
        "chamada_id": 30 + id, "tipo": tipo, "status": 4, "duracao": 65,
        "iniciada": "2026-11-01T10:00:05", "finalizada": "2026-11-01T10:01:10",
        "participantes": [
            {"usuario_id": 7, "nome": "Ana", "status": 3, "duracao": 65},
            {"usuario_id": 8, "nome": "Bruno", "status": 3, "duracao": 65}
        ]
    });
    serde_json::json!({
        "id": id,
        "remetente_id": 8,
        "remetente": "Bruno",
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-01T10:0{id}:00.000Z"),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 100 + id, "ordem": 1, "tipo": 6, "conteudo": chamada.to_string()}],
    })
}

/// O histórico: uma chamada de vídeo do grupo, com o Bruno e a Conceição.
fn historico_do_grupo() -> String {
    serde_json::json!([{
        "id": 61, "tipo": 2, "status": 4,
        "criado_em": "2026-11-20T14:00:00.000Z", "criado_por": 7, "conversa_id": GRUPO,
        "iniciada": "2026-11-20T14:00:05.000Z", "finalizada": "2026-11-20T14:03:05.000Z", "duracao": 180,
        "participantes": [
            {"usuario_id": 7, "nome": "Ana Souza", "status": 4, "duracao": 180, "avatar_url": null},
            {"usuario_id": 8, "nome": "Bruno Lima", "status": 4, "duracao": 180, "avatar_url": null},
            {"usuario_id": 9, "nome": "Conceição Dias", "status": 4, "duracao": 180, "avatar_url": null}
        ]
    }])
    .to_string()
}

/// O servidor falso: a lista da *fixture*, os contatos, os membros do grupo, as mensagens da
/// direta (duas bolhas de chamada), o histórico e as rotas da chamada. O `iniciar` devolve a 10 da
/// *fixture*, ou a `recusa` (o status e o JSON) que o teste puser; os `dados` da chamada são os
/// da *fixture* até o teste trocar, e as ações (`cancelar`, `sair`...) demoram o `atraso`.
struct Servidor {
    http: ServidorHttpFalso,
    recusa: Arc<Mutex<Option<(u16, String)>>>,
    dados: Arc<Mutex<String>>,
    atraso: Arc<Mutex<Option<Duration>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let recusa = Arc::new(Mutex::new(None::<(u16, String)>));
        let dados = Arc::new(Mutex::new(fixtures::ler("chamada-iniciada.json")));
        let atraso = Arc::new(Mutex::new(None::<Duration>));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"},
            {"id":9,"nome":"Conceição Dias","login":"conceicao"}
        ]"#;
        let membros = serde_json::json!([
            {"id": 308, "usuario_id": 8, "nome": "Bruno Lima", "avatar_url": null},
            {"id": 307, "usuario_id": 7, "nome": "Ana Souza", "avatar_url": null},
            {"id": 309, "usuario_id": 9, "nome": "Conceição Dias", "avatar_url": null}
        ])
        .to_string();
        let mensagens = serde_json::json!([bolha_de_chamada(1, 2), bolha_de_chamada(2, 1)]).to_string();
        http.despachar({
            let recusa = Arc::clone(&recusa);
            let dados = Arc::clone(&dados);
            let atraso = Arc::clone(&atraso);
            move |r: &RequisicaoRecebida| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                ("GET", "/api/conversa/usuarios") => Some(RespostaFalsa::json(200, &membros)),
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    Some(RespostaFalsa::json(200, &mensagens))
                }
                ("PUT", INICIAR) => Some(match travar(&recusa).clone() {
                    Some((status, corpo)) => RespostaFalsa::json(status, &corpo),
                    None => RespostaFalsa::json(200, &fixtures::ler("chamada-iniciada.json")),
                }),
                ("GET", "/api/chamada/dados") => Some(RespostaFalsa::json(200, &travar(&dados))),
                ("POST", caminho) if caminho.starts_with("/api/chamada/") => {
                    let resposta = RespostaFalsa::json(200, &fixtures::ler("chamada-acao.json"));
                    Some(match *travar(&atraso) {
                        Some(demora) => resposta.com_atraso(demora),
                        None => resposta,
                    })
                }
                ("GET", HISTORICO) => Some(RespostaFalsa::json(200, &historico_do_grupo())),
                _ => sincronizacao_vazia(r),
            }
        });
        Self {
            http,
            recusa,
            dados,
            atraso,
        }
    }

    /// Os corpos dos `PUT /chamada/iniciar` que chegaram.
    fn inicios(&self) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("PUT", INICIAR)
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().expect("texto")).expect("JSON"))
            .collect()
    }
}

/// O núcleo com o banco em memória e a sessão da Ana (7), com os contatos já no banco e o socket
/// conectado (a conexão falsa manda os eventos da chamada).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
) -> (Nucleo, ConexaoFalsa) {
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
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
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
    let contatos = nucleo.contatos().expect("com o banco, os contatos").clone();
    let conexao = rt.block_on(async {
        let mut conexao = socket.proxima().await;
        let _login_do_socket = conexao.texto().await;
        let mut estado = nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("o socket conectou")
            .expect("o cliente existe");
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
        assert!(contatos.atualizar().await, "o GET /usuario/contatos");
        nucleo.conversas().atualizar().await.expect("o GET /conversas");
        let inicio = Instant::now();
        while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
            assert!(inicio.elapsed() < PRAZO, "a lista das conversas não chegou");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        conexao
    });
    (nucleo, conexao)
}

/// O app de cada teste. A ordem dos campos é a do fim: o app (e o gerenciador dele) sai antes do
/// núcleo e do runtime.
struct Cena {
    app: aylis::Application,
    gerenciador: GerenciadorChamadas,
    laco: LacoFalso,
    conexao: ConexaoFalsa,
    nucleo: Nucleo,
    servidor: Servidor,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    _rt: tokio::runtime::Runtime,
}

impl Cena {
    fn montar() -> Self {
        let rt = runtime();
        let servidor = rt.block_on(Servidor::subir());
        let pasta = tempfile::tempdir().expect("pasta");
        let socket = SocketFalso::novo();
        let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let laco = LacoFalso::default();
        let toque = ToqueDoComputador::novo(Arc::new(laco.clone()), None, Some(nucleo.nao_perturbe().clone()));
        let gerenciador = usar_o_gerenciador(ui, Arc::new(toque), Arc::new(MidiaAusente), Arc::new(RelogioDoSistema))
            .expect("o gerenciador liga");
        let principal = ui.find_path("frmPrincipal").expect("form principal");
        ui.show(principal).expect("abre");
        ui.process_posted();
        Self {
            app,
            gerenciador,
            laco,
            conexao,
            nucleo,
            servidor,
            _socket: socket,
            _pasta: pasta,
            _rt: rt,
        }
    }

    fn ui(&mut self) -> &mut Ui {
        &mut self.app.ui
    }

    /// O chat da conversa `id` aberto, com os botões de ligar à mostra.
    fn abrir_o_chat(&mut self, id: i64) -> FrmChatComponents {
        let nucleo = self.nucleo.clone();
        chat::abrir(self.ui(), &nucleo, id).expect("o chat abre");
        let c = chat::aberto(self.ui()).map(|(c, _)| c).expect("o chat aberto");
        esperar(self.ui(), "os botões de ligar", |ui| {
            c.btnChamadaVoz.visible(ui) && c.btnChamadaVideo.visible(ui)
        });
        c
    }

    /// Espera o `n`-ésimo `PUT /chamada/iniciar` e devolve o corpo dele.
    fn esperar_o_inicio(&mut self, n: usize) -> serde_json::Value {
        let inicio = Instant::now();
        while self.servidor.inicios().len() < n {
            self.app.ui.process_posted();
            assert!(
                inicio.elapsed() < PRAZO,
                "o PUT /chamada/iniciar {n} não chegou em 10 s"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        self.servidor.inicios().swap_remove(n - 1)
    }

    /// A janela de "chamando" aberta, com a chamada criada e os dados dela já na janela (o nome
    /// de quem é chamado vem com os dados, depois do `PUT`).
    fn chamando(&mut self) -> ComponentId {
        let gerenciador = self.gerenciador.clone();
        esperar(self.ui(), "a janela de chamando com a chamada", move |ui| {
            gerenciador.atual().chamada_id == Some(10)
                && aberta(ui).is_some_and(|form| !componentes(ui, form).lblParaQuem.text(ui).is_empty())
        });
        aberta(self.ui()).expect("a janela")
    }
}

fn esperar(ui: &mut Ui, descricao: &str, pronto: impl Fn(&Ui) -> bool) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.process_events();
        ui.update_layout();
        if pronto(ui) {
            return;
        }
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: {descricao}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As voltas da tela por [`QUIETO`].
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.process_events();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn componentes(ui: &Ui, form: ComponentId) -> conversa::generated::FrmChamandoComponents {
    FrmChamando::components_of(ui, form).expect("os componentes da janela")
}

/// A mensagem do diálogo aberto.
fn mensagem_do_dialogo(ui: &Ui) -> Option<String> {
    let form = dialogos::aberto(ui)?;
    Some(FrmConfirmacao::components_of(ui, form)?.lblMensagem.text(ui))
}

#[test]
fn chamada_de_voz_na_direta_manda_o_iniciar_com_o_outro_e_eu_e_abre_a_janela_de_chamando() {
    let mut cena = Cena::montar();
    let c = cena.abrir_o_chat(DIRETA);
    assert!(c.btnChamadaVoz.enabled(cena.ui()), "o botão liga");

    assert!(cena.ui().click(c.btnChamadaVoz.id));
    let corpo = cena.esperar_o_inicio(1);
    assert_eq!(
        corpo,
        serde_json::json!({"tipo": 1, "usuarios": [{"id": 8}, {"id": 7}], "conversa_id": DIRETA})
    );
    let form = cena.chamando();
    let ui = cena.ui();
    let j = componentes(ui, form);
    assert!(ui.is_open(form));
    assert_eq!(ui.form_owner(form), None, "independente da principal");
    assert_eq!(j.lblEstadoChamando.text(ui), "Chamando...");
    assert_eq!(j.lblParaQuem.text(ui), "Bruno Lima", "o outro, sem mim");
    assert_eq!(j.lblTipoChamando.text(ui), "Somente Áudio");
    assert_eq!(j.icoTipoChamando.icon(ui), "material:call-fill");
    assert_eq!(j.btnDesligar.accessible_name(ui), "Cancelar", "o nome para o Narrador");
    assert_eq!(j.btnDesligar.hint(ui), "Cancelar (Ctrl+Shift+H)");
    assert!(j.btnDesligar.enabled(ui));
    // O `chamando.mp3` em laço (o falso: nada toca).
    assert_eq!(cena.laco.tocando(), Some(SomEmLaco::Chamando));
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Chamando);
}

#[test]
fn chamada_de_video_vai_com_o_tipo_2_e_a_camera_nunca_abre() {
    let mut cena = Cena::montar();
    let c = cena.abrir_o_chat(DIRETA);

    assert!(cena.ui().click(c.btnChamadaVideo.id));
    let corpo = cena.esperar_o_inicio(1);
    assert_eq!(corpo["tipo"], 2);
    let form = cena.chamando();
    let estado = cena.gerenciador.atual();
    assert_eq!(estado.tipo, TipoChamada::Video);
    assert_eq!(estado.midia_local, MidiaLocal::Nenhuma, "sem a mídia até a 6.4");
    assert!(!estado.camera_ligada && !estado.microfone_ligado);
    let ui = cena.ui();
    let j = componentes(ui, form);
    assert_eq!(j.lblTipoChamando.text(ui), "Vídeo + Áudio");
    assert_eq!(j.icoTipoChamando.icon(ui), "material:videocam-fill");
}

#[test]
fn no_grupo_os_membros_vem_do_servidor_na_hora_de_ligar() {
    let mut cena = Cena::montar();
    let c = cena.abrir_o_chat(GRUPO);
    let antes = cena.servidor.http.recebidas_em("GET", "/api/conversa/usuarios").len();

    assert!(cena.ui().click(c.btnChamadaVoz.id));
    let corpo = cena.esperar_o_inicio(1);
    // Todos os membros (eu entre eles), na ordem do repositório (pelo nome).
    assert_eq!(
        corpo,
        serde_json::json!({"tipo": 1, "usuarios": [{"id": 7}, {"id": 8}, {"id": 9}], "conversa_id": GRUPO})
    );
    assert!(
        cena.servidor.http.recebidas_em("GET", "/api/conversa/usuarios").len() > antes,
        "os membros foram buscados para ligar"
    );
    let form = cena.chamando();
    let ui = cena.ui();
    // Os nomes da chamada que o servidor devolveu (a *fixture*: só o Bruno, além de mim).
    assert_eq!(componentes(ui, form).lblParaQuem.text(ui), "Bruno Lima");
}

#[test]
fn ligar_com_a_chamada_aberta_avisa_que_ja_existe_uma_sem_outro_iniciar() {
    let mut cena = Cena::montar();
    let c = cena.abrir_o_chat(DIRETA);
    assert!(cena.ui().click(c.btnChamadaVoz.id));
    cena.esperar_o_inicio(1);
    let form = cena.chamando();

    assert!(cena.ui().click(c.btnChamadaVideo.id));
    esperar(cena.ui(), "o aviso", |ui| mensagem_do_dialogo(ui).is_some());
    assert_eq!(
        mensagem_do_dialogo(cena.ui()).as_deref(),
        Some("Já existe uma chamada em andamento")
    );
    sossegar(cena.ui());
    assert_eq!(cena.servidor.inicios().len(), 1, "nenhum outro PUT");
    assert_eq!(aberta(cena.ui()), Some(form), "a chamada de antes continua");
}

#[test]
fn o_servidor_que_recusa_desfaz_a_chamada_e_o_dialogo_diz_o_motivo() {
    let mut cena = Cena::montar();
    let texto = "Você não tem permissão para: fazer chamadas de áudio.";
    *travar(&cena.servidor.recusa) = Some((403, format!(r#"{{"error":"{texto}"}}"#)));
    let c = cena.abrir_o_chat(DIRETA);

    assert!(cena.ui().click(c.btnChamadaVoz.id));
    cena.esperar_o_inicio(1);
    esperar(cena.ui(), "o aviso", |ui| mensagem_do_dialogo(ui).is_some());
    assert_eq!(
        mensagem_do_dialogo(cena.ui()),
        Some(format!("Não foi possível completar a chamada: {texto}"))
    );
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "de volta ao inativo, sem janela", move |ui| {
        gerenciador.atual().fase == FaseChamada::Inativo && aberta(ui).is_none()
    });
    let laco = cena.laco.clone();
    esperar(cena.ui(), "o toque parou", move |_| laco.tocando().is_none());
}

/// A bolha de chamada (do Bruno) à mostra na linha `i`.
fn bolha_da_chamada(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<Panel> {
    let id = VirtualList::part(ui, c.lstMensagens.id, i, c.pnlChamadaOutro.id)?;
    let painel = Panel { id };
    painel.visible(ui).then_some(painel)
}

#[test]
fn a_bolha_da_ligacao_liga_de_novo_com_o_tipo_dela() {
    let mut cena = Cena::montar();
    let c = cena.abrir_o_chat(DIRETA);
    esperar(cena.ui(), "as duas bolhas de chamada", |ui| {
        bolha_da_chamada(ui, &c, 0).is_some() && bolha_da_chamada(ui, &c, 1).is_some()
    });
    let video = bolha_da_chamada(cena.ui(), &c, 0).expect("a de vídeo");
    assert_eq!(video.cursor(cena.ui()), aylis::prelude::CursorShape::Pointer);
    assert_eq!(video.hint(cena.ui()), "Ligar de novo");

    // A primeira bolha é a de vídeo.
    cena.ui().fire(video.id, "on_click", &EventArgs::None);
    let corpo = cena.esperar_o_inicio(1);
    assert_eq!(
        corpo,
        serde_json::json!({"tipo": 2, "usuarios": [{"id": 8}, {"id": 7}], "conversa_id": DIRETA})
    );
    cena.chamando();
}

#[test]
fn ligar_novamente_do_historico_vai_com_as_mesmas_pessoas_e_o_tipo_sem_abrir_a_conversa() {
    let mut cena = Cena::montar();
    mostrar_secao(cena.ui(), Secao::Chamadas);
    let linha_da_chamada = |ui: &Ui| {
        let h = historico::aberto(ui)?;
        let linha = VirtualList::item(ui, h.lstHistorico.id, 1)?;
        let ligar = Button {
            id: ui.find_in(linha, "btnLigarNovamente")?,
        };
        ligar.visible(ui).then_some(ligar)
    };
    esperar(cena.ui(), "a linha da chamada", |ui| linha_da_chamada(ui).is_some());
    let ligar = linha_da_chamada(cena.ui()).expect("o ligar");
    assert!(ligar.enabled(cena.ui()));

    assert!(cena.ui().click(ligar.id));
    let corpo = cena.esperar_o_inicio(1);
    assert_eq!(
        corpo,
        serde_json::json!({"tipo": 2, "usuarios": [{"id": 7}, {"id": 8}, {"id": 9}], "conversa_id": GRUPO})
    );
    cena.chamando();
    assert_eq!(secao_atual(cena.ui()), Secao::Chamadas, "a conversa não abriu");
}

// --- Cancelar e sair (TODO 6.12, FC-711): o comando único da janela, da bandeja e da miniatura ---

impl Cena {
    /// Os corpos dos `POST` em `caminho` que chegaram.
    fn corpos(&self, caminho: &str) -> Vec<serde_json::Value> {
        self.servidor
            .http
            .recebidas_em("POST", caminho)
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().expect("texto")).expect("JSON"))
            .collect()
    }

    /// Liga de voz para o Bruno pelo cabeçalho da direta e espera a janela de "chamando".
    fn ligando_para_o_bruno(&mut self) -> ComponentId {
        let c = self.abrir_o_chat(DIRETA);
        assert!(self.ui().click(c.btnChamadaVoz.id));
        self.esperar_o_inicio(1);
        self.chamando()
    }

    /// O Bruno atende: os dados passam a dizer que ele entrou, e o 54 chega pelo socket.
    fn o_bruno_atende(&mut self) {
        *travar(&self.servidor.dados) = dados_com_o_bruno_dentro();
        self.conexao.enviar(BRUNO_ENTROU);
        let gerenciador = self.gerenciador.clone();
        esperar(self.ui(), "a chamada ativa", move |_| {
            gerenciador.atual().fase == FaseChamada::Ativa
        });
    }

    /// A janela fechou (o form solto), o gerenciador voltou ao `Inativo` e o toque parou.
    fn tudo_acabou(&mut self, form: ComponentId) {
        let gerenciador = self.gerenciador.clone();
        esperar(self.ui(), "a janela fechou e a chamada acabou", move |ui| {
            aberta(ui).is_none() && gerenciador.atual().fase == FaseChamada::Inativo
        });
        assert!(!self.app.ui.contains(form), "o form foi solto");
        let laco = self.laco.clone();
        esperar(self.ui(), "o toque parou", move |_| laco.tocando().is_none());
    }

    /// As leituras do histórico que chegaram ao servidor.
    fn leituras_do_historico(&self) -> usize {
        self.servidor.http.recebidas_em("GET", HISTORICO).len()
    }

    /// Espera o histórico ter sido lido `quantas` vezes.
    fn esperar_as_leituras(&mut self, quantas: usize) {
        let inicio = Instant::now();
        while self.leituras_do_historico() < quantas {
            let ui = self.ui();
            ui.process_posted();
            ui.process_events();
            ui.update_layout();
            assert!(
                inicio.elapsed() < PRAZO,
                "não chegaram {quantas} leituras do histórico em 10 s"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Os dados da chamada 10 com o Bruno dentro (o status 3, "Entrou").
fn dados_com_o_bruno_dentro() -> String {
    let mut dados = fixtures::ler_json("chamada-iniciada.json");
    dados["usuarios"][1]["status"] = 3.into();
    dados["usuarios"][1]["entrou_em"] = "2026-10-08T12:00:05.000Z".into();
    dados.to_string()
}

/// Os nomes dos itens do menu da bandeja, na ordem.
fn itens_da_bandeja(ui: &Ui) -> Vec<String> {
    let p = FrmPrincipal::components(ui).expect("principal");
    ui.children(p.pmnBandeja.id)
        .iter()
        .map(|&item| ui.name(item).unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn cancelar_pela_janela_manda_um_cancelar_e_para_o_chamando() {
    let mut cena = Cena::montar();
    let form = cena.ligando_para_o_bruno();
    assert_eq!(cena.laco.tocando(), Some(SomEmLaco::Chamando));
    let botao = componentes(cena.ui(), form).btnDesligar.id;

    // Dois cliques, o segundo antes de a tela andar: um pedido só.
    assert!(cena.ui().click(botao));
    assert!(cena.ui().click(botao));
    cena.tudo_acabou(form);
    sossegar(cena.ui());
    assert_eq!(cena.corpos(CANCELAR), [serde_json::json!({"id": 10})], "um cancelar só");
    assert!(cena.corpos(SAIR).is_empty());
    assert_eq!(
        cena.laco.acoes().last(),
        Some(&AcaoDoLaco::Parou),
        "o chamando.mp3 parou"
    );
}

#[test]
fn enquanto_chama_a_bandeja_tem_o_cancelar_a_chamada_no_alto_e_ele_cancela() {
    let mut cena = Cena::montar();
    let antes = itens_da_bandeja(cena.ui());
    let form = cena.ligando_para_o_bruno();
    let j = componentes(cena.ui(), form);
    let ui = cena.ui();
    let itens = itens_da_bandeja(ui);
    assert_eq!(
        itens[..2],
        ["mniDesligarNaBandeja".to_string(), "mniSeparadorDaChamada".into()],
        "o item e a divisória no alto do menu"
    );
    assert_eq!(itens[2..], antes[..], "o resto do menu como estava");
    assert_eq!(j.mniDesligarNaBandeja.text(ui), "Cancelar a chamada");
    assert!(j.mniDesligarNaBandeja.enabled(ui));

    // O item, como o menu da bandeja o escolhe (o `click` do item).
    assert!(cena.ui().click(j.mniDesligarNaBandeja.id));
    cena.tudo_acabou(form);
    assert_eq!(cena.corpos(CANCELAR), [serde_json::json!({"id": 10})]);
    assert_eq!(
        itens_da_bandeja(cena.ui()),
        antes,
        "o menu da bandeja volta ao de sempre"
    );
    assert!(
        !cena.ui().contains(j.mniDesligarNaBandeja.id),
        "o item saiu com a janela"
    );
}

#[test]
fn o_botao_da_miniatura_cancela_pelo_mesmo_comando() {
    let mut cena = Cena::montar();
    let form = cena.ligando_para_o_bruno();
    let tsk: Taskbar = componentes(cena.ui(), form).tskChamando;
    // Sem o ícone do botão na miniatura, eles ainda não aparecem (IR-80); o evento é o mesmo. Os
    // botões são o microfone, a câmera e sair (6.17): os dois primeiros não desligam.
    assert!(tsk.buttons(cena.ui()).is_empty());
    for indice in [0, 1] {
        cena.ui()
            .fire(tsk.id, "on_button", &EventArgs::Value(PropValue::Int(indice)));
    }
    sossegar(cena.ui());
    assert!(cena.corpos(CANCELAR).is_empty(), "só o terceiro botão desliga");

    cena.ui()
        .fire(tsk.id, "on_button", &EventArgs::Value(PropValue::Int(2)));
    cena.tudo_acabou(form);
    assert_eq!(cena.corpos(CANCELAR), [serde_json::json!({"id": 10})]);
}

#[test]
fn o_x_minimiza_a_janela_e_a_chamada_continua() {
    let mut cena = Cena::montar();
    let form = cena.ligando_para_o_bruno();
    let _ = cena.ui().take_window_commands();

    // O "×" (o Windows fecha a janela): ela vai para a barra de tarefas, e nada vai ao servidor.
    let _ = cena.ui().close(form);
    sossegar(cena.ui());
    let ui = cena.ui();
    assert!(ui.contains(form) && ui.is_open(form), "a janela continua");
    assert_eq!(aberta(ui), Some(form));
    assert!(
        ui.take_window_commands().contains(&(form, WindowCommand::Minimize)),
        "foi para a barra de tarefas"
    );
    assert_eq!(cena.gerenciador.atual().fase, FaseChamada::Chamando);
    assert!(cena.corpos(CANCELAR).is_empty());
    assert_eq!(cena.laco.tocando(), Some(SomEmLaco::Chamando));
}

#[test]
fn no_encerrando_o_botao_e_o_item_da_bandeja_ficam_travados_ate_o_fim() {
    let mut cena = Cena::montar();
    *travar(&cena.servidor.atraso) = Some(Duration::from_millis(800));
    let form = cena.ligando_para_o_bruno();
    let j = componentes(cena.ui(), form);
    assert!(cena.ui().click(j.btnDesligar.id));
    esperar(cena.ui(), "o encerrando na janela", |ui| {
        j.lblEstadoChamando.text(ui) == "Encerrando..."
    });
    let ui = cena.ui();
    assert!(!j.btnDesligar.enabled(ui), "o botão travado");
    assert!(!j.mniDesligarNaBandeja.enabled(ui), "o item da bandeja travado");
    assert_eq!(cena.laco.tocando(), None, "o chamando.mp3 já parou");
    cena.tudo_acabou(form);
    assert_eq!(cena.corpos(CANCELAR).len(), 1);
}

#[test]
fn na_ativa_o_botao_sai_da_chamada_e_o_historico_aberto_le_de_novo() {
    use conversa::telas::chamadas::ESPERA_DEPOIS_DA_CHAMADA;

    let mut cena = Cena::montar();
    let form = cena.ligando_para_o_bruno();
    mostrar_secao(cena.ui(), Secao::Chamadas);
    cena.esperar_as_leituras(1);
    sossegar(cena.ui());
    let antes = cena.leituras_do_historico();

    cena.o_bruno_atende();
    let j = componentes(cena.ui(), form);
    esperar(cena.ui(), "a janela da chamada atendida", |ui| {
        j.lblEstadoChamando.text(ui) == "Em chamada"
    });
    let ui = cena.ui();
    assert_eq!(j.btnDesligar.accessible_name(ui), "Sair da chamada");
    assert_eq!(j.mniDesligarNaBandeja.text(ui), "Sair da chamada");
    let laco = cena.laco.clone();
    esperar(cena.ui(), "atendida, o chamando.mp3 parou", move |_| {
        laco.tocando().is_none()
    });

    assert!(cena.ui().click(j.btnDesligar.id));
    cena.tudo_acabou(form);
    assert_eq!(cena.corpos(SAIR), [serde_json::json!({"id": 10})]);
    assert!(cena.corpos(CANCELAR).is_empty());

    // Depois da espera (a junção da rodada 6), o histórico lê de novo, uma vez.
    cena.esperar_as_leituras(antes + 1);
    let fim = Instant::now();
    while fim.elapsed() < ESPERA_DEPOIS_DA_CHAMADA + QUIETO {
        sossegar(cena.ui());
    }
    assert_eq!(cena.leituras_do_historico(), antes + 1, "uma leitura só pelo fim");
}

// --- Os eventos da chamada ativa (TODO 6.13, FC-712) ---

/// O 55 do Bruno: ele saiu da chamada 10.
const BRUNO_SAIU: &str = r#"{"tipo":55,"chamada_id":10,"usuario_id":8}"#;
/// O 52: a chamada 10 acabou.
const ACABOU: &str = r#"{"tipo":52,"chamada_id":10,"usuario_id":8}"#;

/// Os dados da chamada 10 com o Bruno fora (o status 4, "Saiu").
fn dados_com_o_bruno_fora() -> String {
    let mut dados = fixtures::ler_json("chamada-iniciada.json");
    dados["usuarios"][1]["status"] = 4.into();
    dados["usuarios"][1]["entrou_em"] = "2026-10-08T12:00:05.000Z".into();
    dados["usuarios"][1]["saiu_em"] = "2026-10-08T12:01:05.000Z".into();
    dados.to_string()
}

/// O outro sai numa 1:1 (o 55; o servidor não manda o 52, S11): o desktop lê os dados, vê que
/// ninguém mais "Entrou", manda **um** `sair` e fecha a janela.
#[test]
fn na_1_1_o_outro_sair_le_os_dados_e_encerra_aqui() {
    let mut cena = Cena::montar();
    let form = cena.ligando_para_o_bruno();
    cena.o_bruno_atende();
    let leituras = cena.servidor.http.recebidas_em("GET", "/api/chamada/dados").len();

    *travar(&cena.servidor.dados) = dados_com_o_bruno_fora();
    cena.conexao.enviar(BRUNO_SAIU);
    cena.tudo_acabou(form);
    sossegar(cena.ui());
    assert!(
        cena.servidor.http.recebidas_em("GET", "/api/chamada/dados").len() > leituras,
        "o GET /chamada/dados do 55"
    );
    assert_eq!(cena.corpos(SAIR), [serde_json::json!({"id": 10})], "um sair só");
    assert!(cena.corpos(CANCELAR).is_empty());
}

/// O 52 na ativa fecha a janela sem avisar o servidor.
#[test]
fn na_ativa_o_52_fecha_a_janela_sem_rest() {
    let mut cena = Cena::montar();
    let form = cena.ligando_para_o_bruno();
    cena.o_bruno_atende();

    cena.conexao.enviar(ACABOU);
    cena.tudo_acabou(form);
    sossegar(cena.ui());
    assert!(cena.corpos(SAIR).is_empty(), "{:?}", cena.corpos(SAIR));
    assert!(cena.corpos(CANCELAR).is_empty());
}

// --- As fotos ---

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A chamada de quem liga para a foto: o Bruno (e, no grupo, mais gente), sem o servidor.
fn chamando_para_a_foto(tipo: TipoChamada, fase: FaseChamada, outros: &[&str]) -> EstadoChamada {
    let participante = |usuario_id: i64, nome: &str| ParticipanteChamada {
        usuario_id,
        nome: nome.into(),
        status: StatusParticipante::Pendente,
        entrou_em: None,
        saiu_em: None,
        recusou_em: None,
    };
    let mut participantes = vec![participante(7, "Ana Souza")];
    participantes.extend(outros.iter().zip(8..).map(|(nome, id)| participante(id, nome)));
    EstadoChamada {
        fase,
        chamada_id: Some(10),
        dados: Some(Chamada {
            id: 10,
            tipo,
            status: StatusChamada::Pendente,
            criado_em: None,
            criado_por: Some(7),
            iniciada: None,
            finalizada: None,
            conversa_chat_id: None,
            participantes,
        }),
        tipo,
        remetente_id: Some(7),
        ..EstadoChamada::default()
    }
}

fn assentar(h: &mut aylis::headless::Headless) {
    for _ in 0..10 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela de `estado`, desenhada fora da tela (o PNG).
fn foto_da_janela(h: &mut aylis::headless::Headless, estado: &EstadoChamada) -> Vec<u8> {
    // A da foto anterior fecha (o estado sem chamada), e a nova abre.
    ao_mudar(&mut h.ui, &EstadoChamada::default());
    ao_mudar(&mut h.ui, estado);
    let form = aberta(&h.ui).expect("a janela da foto");
    h.set_form(form);
    assentar(h);
    let _ = h.render_png();
    h.render_png_scaled(1.5).expect("o renderizador fora da tela")
}

/// As fotos: o cabeçalho da direta com os dois botões, a janela de "chamando" de voz e de vídeo
/// (e a do grupo, e a da chamada atendida) e o aviso da chamada em andamento. Não rodam com os
/// outros: `cargo test -p conversa --test iniciar_chamada fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_ligar() {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let cena = Cena::montar();
    let Cena {
        app,
        nucleo,
        gerenciador,
        ..
    } = cena;
    let mut h = app.headless();
    let principal = h.ui.find_path("frmPrincipal").expect("form principal");
    chat::abrir(&mut h.ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
    esperar(&mut h.ui, "os botões", |ui| {
        c.btnChamadaVoz.visible(ui) && c.btnChamadaVideo.visible(ui)
    });
    h.set_form(principal);
    assentar(&mut h);
    let _ = h.render_png();
    let cabecalho = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("ligar-cabecalho.png"), cabecalho).expect("a foto");

    for (nome, estado) in [
        (
            "chamando-voz",
            chamando_para_a_foto(TipoChamada::Audio, FaseChamada::Chamando, &["Bruno Lima"]),
        ),
        (
            "chamando-video",
            chamando_para_a_foto(TipoChamada::Video, FaseChamada::Chamando, &["Bruno Lima"]),
        ),
        (
            "chamando-grupo",
            chamando_para_a_foto(
                TipoChamada::Audio,
                FaseChamada::Chamando,
                &["Bruno Lima", "Conceição Dias", "Maria Aparecida dos Santos Albuquerque"],
            ),
        ),
        (
            "chamando-em-chamada",
            chamando_para_a_foto(TipoChamada::Audio, FaseChamada::Ativa, &["Bruno Lima"]),
        ),
    ] {
        let png = foto_da_janela(&mut h, &estado);
        std::fs::write(fotos.join(format!("{nome}.png")), png).expect("a foto");
    }
    ao_mudar(&mut h.ui, &EstadoChamada::default());

    // O aviso da chamada em andamento, sobre a principal.
    gerenciador.ligar(TipoChamada::Audio, vec![8], Some(DIRETA));
    esperar(&mut h.ui, "chamando", |ui| aberta(ui).is_some());
    gerenciador.ligar(TipoChamada::Audio, vec![8], Some(DIRETA));
    esperar(&mut h.ui, "o aviso", |ui| mensagem_do_dialogo(ui).is_some());
    let dialogo = dialogos::aberto(&h.ui).expect("o diálogo");
    h.set_form(dialogo);
    assentar(&mut h);
    let _ = h.render_png();
    let aviso = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("ligar-ja-existe.png"), aviso).expect("a foto");
}
