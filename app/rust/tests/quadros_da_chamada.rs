//! Os quadros da janela da chamada (TODO 6.18, 6.19 e 6.28; CHA-12, CHA-14, CHA-16, CHA-25; W
//! `CallWindow.vue`, `VideoUpgradeModal.vue`), sem janela: o gerenciador do núcleo com a mídia
//! falsa (nada sai do computador), o toque sobre o `LacoFalso` (nada toca) e o servidor e o socket
//! falsos (nenhuma chamada de verdade).
//!
//! - enquanto toca do outro lado (eu liguei), já a grade, com eu e cada convidado em "Chamando..."
//!   (como o web); a janela de 420×350 cresce quando a grade não cabe;
//! - atendida, a grade com eu ("(você)") e quem entrou, no lugar do meio de quem liga;
//! - quem não atendeu aparece com o "Não atendeu" e o "Chamar de novo", que manda o `POST
//!   /chamada/chamar-novamente` e o põe em "Chamando..." com os dados que o servidor devolve;
//! - o WS 56 abre o pedido de vídeo; o "Apenas assistir" passa a chamada a vídeo e abre a tela única
//!   em quem ligou o vídeo, com as setas;
//! - os modos do cabeçalho (grade, destaque, tela única) e o clique nos quadros;
//! - o "Ativar vídeo" da chamada de áudio anuncia (`POST /chamada/video`) e passa a vídeo;
//! - o "Adicionar usuário" mostra só os contatos fora da chamada e manda um `PUT /chamada/usuario`
//!   por pessoa.
//!
//! A regra de quem aparece onde está nos testes de unidade do `conversa_chamada::quadros`.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa::generated::{FrmChamadaRecebida, FrmChamandoComponents};
use conversa::telas::chamada::{adicionar, chamando, ligacao, quadros, usar_o_gerenciador};
use conversa_banco::Banco;
use conversa_chamada::falsos::{Diario, MidiaFalsa};
use conversa_chamada::{FaseChamada, GerenciadorChamadas, ModoExibicao, ToqueDoComputador};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_midia::LacoFalso;
use conversa_modelo::RelogioDoSistema;
use conversa_modelo::chamada::TipoChamada;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-dos-quadros";
const RECEBIDA_DO_BRUNO: &str = r#"{"tipo":51,"chamada_id":20,"usuario_id":8}"#;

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

/// Um participante dos dados da chamada (`status` 1 tocando, 2 recusou, 3 entrou).
fn usuario(id: i64, nome: &str, status: i64, entrou: bool) -> Value {
    json!({
        "usuario_id": id,
        "usuario_nome": nome,
        "status": status,
        "adicionado_por": 8,
        "adicionado_por_nome": "Bruno Lima",
        "adicionado_em": "2026-10-08T12:00:00.000Z",
        "entrou_em": if entrou { Value::from("2026-10-08T12:00:00.000Z") } else { Value::Null },
        "saiu_em": null,
        "recusou_em": if status == 2 { Value::from("2026-10-08T12:00:30.000Z") } else { Value::Null },
    })
}

/// Os dados da chamada 20 do Bruno (a *fixture* do doc 01 §9) com o `tipo` (1 áudio, 2 vídeo) e
/// os `outros` depois do Bruno e de mim.
fn dados_da_chamada(tipo: i64, outros: &[Value]) -> String {
    let mut dados = fixtures::ler_json("chamada-recebida.json");
    dados["tipo"] = tipo.into();
    if let Some(usuarios) = dados["usuarios"].as_array_mut() {
        usuarios.extend(outros.iter().cloned());
    }
    dados.to_string()
}

/// Os contatos da conta: eu (7), o Bruno (8), a Carla (9), a Duda (10) e um bot (11).
fn contatos() -> String {
    json!([
        {"id": 7, "nome": "Ana Souza", "login": "ana", "email": null, "telefone": null},
        {"id": 8, "nome": "Bruno Lima", "login": "bruno", "email": null, "telefone": null},
        {"id": 10, "nome": "Duda Reis", "login": "duda", "email": null, "telefone": null},
        {"id": 9, "nome": "Carla Dias", "login": "carla", "email": null, "telefone": null},
        {"id": 11, "nome": "Assistente", "login": "assistente", "email": null, "telefone": null, "bot": true},
    ])
    .to_string()
}

/// O servidor falso: a ressincronização vazia (com os contatos), os dados da chamada 20 (o teste
/// troca), o `chamar-novamente` (devolve os dados de `depois_de_chamar`) e as ações da chamada.
struct Servidor {
    http: ServidorHttpFalso,
    dados: Arc<Mutex<String>>,
    depois_de_chamar: Arc<Mutex<String>>,
}

fn servidor(rt: &tokio::runtime::Runtime) -> Servidor {
    let http = rt.block_on(ServidorHttpFalso::subir());
    let dados = Arc::new(Mutex::new(dados_da_chamada(1, &[])));
    let depois_de_chamar = Arc::new(Mutex::new(dados_da_chamada(1, &[])));
    http.despachar({
        let (dados, depois_de_chamar) = (Arc::clone(&dados), Arc::clone(&depois_de_chamar));
        move |r: &RequisicaoRecebida| match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/chamada/dados") | ("PUT", "/api/chamada/iniciar") => {
                Some(RespostaFalsa::json(200, &travar(&dados)))
            }
            ("GET", "/api/chamadas/pendentes") => Some(RespostaFalsa::json(200, "[]")),
            ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, &contatos())),
            ("POST", "/api/chamada/chamar-novamente") => {
                let depois = travar(&depois_de_chamar).clone();
                *travar(&dados) = depois.clone();
                Some(RespostaFalsa::json(200, &depois))
            }
            ("POST" | "PUT", caminho) if caminho.starts_with("/api/chamada/") => {
                Some(RespostaFalsa::json(200, &fixtures::ler("chamada-acao.json")))
            }
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            ("GET", "/api/chamadas") => Some(RespostaFalsa::json(200, "[]")),
            _ => sincronizacao_vazia(r),
        }
    });
    Servidor {
        http,
        dados,
        depois_de_chamar,
    }
}

/// O núcleo com o banco em memória e a sessão da Ana (7), com o socket conectado.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    http: &ServidorHttpFalso,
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
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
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
        conexao
    });
    (nucleo, conexao)
}

/// O app de cada teste. A ordem dos campos é a do fim: o app (e o gerenciador dele) sai antes do
/// núcleo e do runtime.
struct Cena {
    app: aylis::Application,
    gerenciador: GerenciadorChamadas,
    diario: Diario,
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
        let servidor = servidor(&rt);
        let pasta = tempfile::tempdir().expect("pasta");
        let socket = SocketFalso::novo();
        let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor.http, &socket);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let laco = LacoFalso::default();
        let toque = ToqueDoComputador::novo(Arc::new(laco), None, Some(nucleo.nao_perturbe().clone()));
        let diario = Diario::default();
        let gerenciador = usar_o_gerenciador(
            ui,
            Arc::new(toque),
            Arc::new(MidiaFalsa::new(diario.clone())),
            Arc::new(RelogioDoSistema),
        )
        .expect("o gerenciador liga");
        let principal = ui.find_path("frmPrincipal").expect("form principal");
        ui.show(principal).expect("abre");
        ui.process_posted();
        Self {
            app,
            gerenciador,
            diario,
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

    /// Troca os dados que o servidor devolve no `GET /chamada/dados`.
    fn dados(&self, tipo: i64, outros: &[Value]) {
        *travar(&self.servidor.dados) = dados_da_chamada(tipo, outros);
    }

    /// Eu ligo (de áudio) para o Bruno e os `outros` (tocando): o `iniciar` devolve a chamada 10
    /// da *fixture* (eu entrei, o Bruno tocando) com os `outros`. A janela aberta, chamando.
    fn ligada(&mut self, outros: &[Value]) -> FrmChamandoComponents {
        let mut dados = fixtures::ler_json("chamada-iniciada.json");
        if let Some(usuarios) = dados["usuarios"].as_array_mut() {
            usuarios.extend(outros.iter().cloned());
        }
        *travar(&self.servidor.dados) = dados.to_string();
        let mut para = vec![8];
        para.extend(outros.iter().filter_map(|o| o["usuario_id"].as_i64()));
        self.gerenciador.ligar(TipoChamada::Audio, para, None);
        let gerenciador = self.gerenciador.clone();
        esperar(self.ui(), "a janela chamando", move |ui| {
            gerenciador.atual().fase == FaseChamada::Chamando
                && gerenciador.atual().dados.is_some()
                && chamando::componentes(ui).is_some_and(|c| c.lblEstadoChamando.text(ui) == "Chamando...")
        });
        chamando::componentes(self.ui()).expect("a janela da chamada")
    }

    /// O Bruno liga (com os dados de agora), e eu atendo pelo botão da recebida: a janela da
    /// chamada aberta, na ativa.
    fn atendida(&mut self) -> FrmChamandoComponents {
        self.conexao.enviar(RECEBIDA_DO_BRUNO);
        esperar(self.ui(), "a janela da recebida", |ui| ligacao::aberta(ui).is_some());
        let form = ligacao::aberta(self.ui()).map(|(form, _)| form).expect("a janela");
        let atender = FrmChamadaRecebida::components_of(self.ui(), form)
            .expect("a recebida")
            .btnAtender
            .id;
        assert!(self.ui().click(atender));
        let gerenciador = self.gerenciador.clone();
        esperar(self.ui(), "a chamada ativa com a janela", move |ui| {
            gerenciador.atual().fase == FaseChamada::Ativa
                && chamando::componentes(ui).is_some_and(|c| c.lblEstadoChamando.text(ui) == "Em chamada")
        });
        chamando::componentes(self.ui()).expect("a janela da chamada")
    }

    /// Espera chegarem ao servidor `quantos` pedidos `metodo` no `caminho`.
    fn esperar_as_chegadas(&mut self, metodo: &str, caminho: &str, quantos: usize) -> Vec<RequisicaoRecebida> {
        let inicio = Instant::now();
        loop {
            let chegadas = self.servidor.http.recebidas_em(metodo, caminho);
            if chegadas.len() >= quantos {
                return chegadas;
            }
            self.app.ui.process_posted();
            assert!(
                inicio.elapsed() < PRAZO,
                "não chegaram {quantos} {metodo} {caminho} em 10 s"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// As linhas do diário da mídia falsa que começam com `comeco`.
    fn midia_com(&self, comeco: &str) -> Vec<String> {
        self.diario
            .linhas()
            .into_iter()
            .filter_map(|l| l.strip_prefix("midia: ").map(str::to_owned))
            .filter(|l| l.starts_with(comeco))
            .collect()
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

/// Os nomes dos quadros à mostra: (a grade, o grande, a faixa).
fn nomes(ui: &Ui) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (grade, principal, faixa) = quadros::copias_a_mostra(ui);
    let de = |copias: Vec<ComponentId>| -> Vec<String> {
        copias
            .into_iter()
            .filter_map(|copia| quadros::nome_na_copia(ui, copia))
            .collect()
    };
    (de(grade), de(principal), de(faixa))
}

fn so_a_grade(nomes: &[&str]) -> (Vec<String>, Vec<String>, Vec<String>) {
    (nomes.iter().map(|n| (*n).to_owned()).collect(), Vec::new(), Vec::new())
}

#[test]
fn atendida_mostra_a_grade_com_eu_e_quem_entrou_no_lugar_do_meio() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let ui = cena.ui();

    esperar(ui, "os quadros", |ui| !quadros::copias_a_mostra(ui).0.is_empty());
    assert!(c.lytQuadrosDaChamada.visible(ui));
    assert!(!c.lblParaQuem.visible(ui), "o meio de quem liga sai");
    assert_eq!(nomes(ui), so_a_grade(&["Ana Souza (você)", "Bruno Lima"]));
    // Na de áudio, sem os modos (como o web); a pílula de adicionar na ativa.
    assert!(!c.btnModoGrade.visible(ui));
    assert!(c.btnAdicionarAChamada.visible(ui));
    // A janela de 420: as duas pessoas uma embaixo da outra (o `grid-cols-1` do web abaixo de 768).
    assert_eq!(c.grdQuadrosDaChamada.columns(ui), 1);
}

#[test]
fn enquanto_toca_a_grade_ja_mostra_eu_e_o_convidado_chamando() {
    let mut cena = Cena::montar();
    let c = cena.ligada(&[]);

    esperar(cena.ui(), "a grade chamando", |ui| nomes(ui).0.len() == 2);
    let ui = cena.ui();
    assert!(
        c.lytQuadrosDaChamada.visible(ui),
        "a grade já enquanto toca (como o web)"
    );
    assert!(
        !c.lblParaQuem.visible(ui) && !c.lytIconeChamando.visible(ui),
        "sem o meio antigo"
    );
    assert_eq!(nomes(ui), so_a_grade(&["Ana Souza (você)", "Bruno Lima"]));
    let grade = quadros::copias_a_mostra(ui).0;
    assert_eq!(
        quadros::situacao_na_copia(ui, grade[0]),
        None,
        "eu, sem a linha de baixo"
    );
    assert_eq!(quadros::situacao_na_copia(ui, grade[1]).as_deref(), Some("Chamando..."));
    let chamar = quadros::chamar_de_novo_na_copia(ui, grade[1]).expect("o botão");
    assert!(!chamar.visible(ui), "tocando, sem o Chamar de novo");
    // Os dois cabem um embaixo do outro: a janela fica nos 420×350.
    assert_eq!(c.grdQuadrosDaChamada.columns(ui), 1);
    assert!(
        (c.form.height(ui) - 350.0).abs() < 0.5,
        "a janela não cresce: {}",
        c.form.height(ui)
    );
}

#[test]
fn enquanto_toca_para_muitos_a_janela_cresce_para_a_grade() {
    let mut cena = Cena::montar();
    let outros = [
        usuario(9, "Carla Dias", 1, false),
        usuario(10, "Duda Reis", 1, false),
        usuario(12, "Eva Melo", 1, false),
        usuario(13, "Fábio Lins", 1, false),
    ];
    let c = cena.ligada(&outros);

    esperar(cena.ui(), "os seis na grade", |ui| nomes(ui).0.len() == 6);
    let ui = cena.ui();
    let grade = quadros::copias_a_mostra(ui).0;
    assert!(
        grade[1..]
            .iter()
            .all(|&q| quadros::situacao_na_copia(ui, q).as_deref() == Some("Chamando...")),
        "todos tocando"
    );
    // Seis em duas colunas são três linhas: a janela cresce (sem passar do limite).
    assert_eq!(c.grdQuadrosDaChamada.columns(ui), 2);
    let altura = c.form.height(ui);
    assert!(
        altura > 350.0 && altura <= f64::from(quadros::ALTURA_MAIOR_DA_JANELA),
        "a janela cresceu: {altura}"
    );
}

#[test]
fn quem_nao_atendeu_aparece_com_o_chamar_de_novo_e_volta_a_tocar() {
    let mut cena = Cena::montar();
    let carla_recusou = usuario(9, "Carla Dias", 2, false);
    cena.dados(1, std::slice::from_ref(&carla_recusou));
    *travar(&cena.servidor.depois_de_chamar) = dados_da_chamada(1, &[usuario(9, "Carla Dias", 1, false)]);
    let _c = cena.atendida();

    esperar(cena.ui(), "a Carla na grade", |ui| nomes(ui).0.len() == 3);
    assert_eq!(nomes(cena.ui()).0, ["Ana Souza (você)", "Bruno Lima", "Carla Dias"]);
    let carla = quadros::copias_a_mostra(cena.ui()).0[2];
    let chamar = quadros::chamar_de_novo_na_copia(cena.ui(), carla).expect("o botão");
    assert!(chamar.visible(cena.ui()) && chamar.enabled(cena.ui()));

    assert!(cena.ui().click(chamar.id));
    let pedidos = cena.esperar_as_chegadas("POST", "/api/chamada/chamar-novamente", 1);
    let corpo: Value = serde_json::from_slice(&pedidos[0].corpo).expect("o corpo em JSON");
    assert_eq!(corpo, json!({"chamada_id": 20, "usuario_id": 9}));

    // Os dados que o servidor devolveu: a Carla tocando de novo, sem o botão.
    esperar(cena.ui(), "a Carla chamando", move |ui| {
        quadros::chamar_de_novo_na_copia(ui, carla).is_some_and(|b| !b.visible(ui))
    });
    assert_eq!(nomes(cena.ui()).0.len(), 3, "continua na grade, tocando");
}

#[test]
fn o_57_participantes_rele_os_dados_e_o_convidado_novo_entra_na_grade() {
    let mut cena = Cena::montar();
    let _c = cena.atendida();
    esperar(cena.ui(), "a grade", |ui| nomes(ui).0.len() == 2);

    // Alguém chamou a Duda de novo: os outros recebem o 57 e releem os dados.
    cena.dados(1, &[usuario(10, "Duda Reis", 1, false)]);
    cena.conexao
        .enviar(r#"{"tipo":57,"chamada_id":20,"usuario_id":8,"dados":{"acao":"participantes"}}"#);

    esperar(cena.ui(), "a Duda chamando", |ui| nomes(ui).0.len() == 3);
    assert_eq!(nomes(cena.ui()).0[2], "Duda Reis");
}

#[test]
fn o_pedido_de_video_pergunta_e_apenas_assistir_abre_em_tela_unica_em_quem_ligou() {
    let mut cena = Cena::montar();
    let c = cena.atendida();

    cena.conexao.enviar(r#"{"tipo":56,"chamada_id":20,"usuario_id":8}"#);
    esperar(cena.ui(), "o pedido de vídeo", move |ui| {
        c.pnlPedidoDeVideo.visible(ui)
    });
    assert_eq!(
        c.lblPedidoDeVideo.text(cena.ui()),
        "Bruno Lima ativou o vídeo. Deseja transmitir seu vídeo também?"
    );

    assert!(cena.ui().click(c.btnApenasAssistir.id));
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "a tela única no Bruno", move |ui| {
        gerenciador.atual().exibicao.modo == ModoExibicao::Unica && !c.pnlPedidoDeVideo.visible(ui)
    });
    esperar(cena.ui(), "o Bruno sozinho no quadro", |ui| {
        nomes(ui).1 == ["Bruno Lima"]
    });
    let ui = cena.ui();
    assert!(nomes(ui).0.is_empty() && nomes(ui).2.is_empty());
    assert!(c.btnAnteriorNaChamada.visible(ui) && c.btnProximoNaChamada.visible(ui));
    // Passou a vídeo: os modos aparecem, com a tela única marcada.
    assert_eq!(cena.gerenciador.atual().tipo, TipoChamada::Video);
    assert!(c.btnModoUnica.visible(cena.ui()) && c.btnModoUnica.checked(cena.ui()));
    assert!(
        cena.midia_com("ativar_video false").len() == 1,
        "a câmera fica desligada"
    );
    assert!(
        cena.servidor.http.recebidas_em("POST", "/api/chamada/video").is_empty(),
        "quem só respondeu não anuncia de novo"
    );
}

#[test]
fn os_modos_do_cabecalho_e_o_clique_nos_quadros() {
    let mut cena = Cena::montar();
    cena.dados(2, &[]);
    let c = cena.atendida();
    esperar(cena.ui(), "a grade", |ui| nomes(ui).0.len() == 2);
    assert!(c.btnModoGrade.visible(cena.ui()) && c.btnModoGrade.checked(cena.ui()));

    // Destaque: o primeiro outro grande e eu na faixa.
    assert!(cena.ui().click(c.btnModoDestaque.id));
    esperar(cena.ui(), "o destaque", |ui| nomes(ui).1 == ["Bruno Lima"]);
    assert_eq!(nomes(cena.ui()).2, ["Ana Souza (você)"]);
    // O clique no meu quadro da faixa me põe em destaque.
    let meu = quadros::copias_a_mostra(cena.ui()).2[0];
    assert!(cena.ui().click(meu));
    esperar(cena.ui(), "eu em destaque", |ui| nomes(ui).1 == ["Ana Souza (você)"]);

    // Tela única e as setas, dando a volta.
    assert!(cena.ui().click(c.btnModoUnica.id));
    esperar(cena.ui(), "a tela única", move |ui| c.btnProximoNaChamada.visible(ui));
    assert!(nomes(cena.ui()).2.is_empty());
    assert!(cena.ui().click(c.btnProximoNaChamada.id));
    esperar(cena.ui(), "o próximo", |ui| nomes(ui).1 == ["Bruno Lima"]);
    assert!(cena.ui().click(c.btnProximoNaChamada.id));
    esperar(cena.ui(), "de volta a mim", |ui| nomes(ui).1 == ["Ana Souza (você)"]);

    // O clique no grande volta à grade.
    let grande = quadros::copias_a_mostra(cena.ui()).1[0];
    assert!(cena.ui().click(grande));
    esperar(cena.ui(), "a grade de novo", |ui| nomes(ui).0.len() == 2);
    assert!(c.btnModoGrade.checked(cena.ui()));
}

#[test]
fn o_ativar_video_da_chamada_de_audio_anuncia_e_passa_a_video() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let ui = cena.ui();
    assert!(c.btnCamera.visible(ui) && c.btnCamera.enabled(ui));
    assert_eq!(c.btnCamera.accessible_name(ui), "Ativar vídeo");

    assert!(cena.ui().click(c.btnCamera.id));
    cena.esperar_as_chegadas("POST", "/api/chamada/video", 1);
    let gerenciador = cena.gerenciador.clone();
    esperar(cena.ui(), "a chamada de vídeo", move |ui| {
        gerenciador.atual().tipo == TipoChamada::Video && c.lblSeloDoTipo.text(ui) == "Vídeo"
    });
    assert_eq!(
        cena.gerenciador.atual().dados.map(|d| d.tipo),
        Some(TipoChamada::Video),
        "os dados também (o servidor grava o tipo 2)"
    );
    assert_eq!(cena.midia_com("ativar_video true").len(), 1);
    esperar(cena.ui(), "os modos", move |ui| c.btnModoGrade.visible(ui));
}

#[test]
fn adicionar_mostra_so_os_contatos_fora_da_chamada_e_manda_um_put_por_pessoa() {
    let mut cena = Cena::montar();
    // Os contatos chegam com a sincronização.
    let nucleo = cena.nucleo.clone();
    esperar(cena.ui(), "os contatos", move |_| {
        nucleo.contatos().is_some_and(|c| c.outros().len() >= 4)
    });
    let c = cena.atendida();

    assert!(cena.ui().click(c.btnAdicionarAChamada.id));
    esperar(cena.ui(), "a janela de adicionar", |ui| adicionar::aberta(ui).is_some());
    let j = adicionar::aberta(cena.ui()).expect("a janela");
    let lista = j.lstAdicionar.id;
    esperar(cena.ui(), "as linhas", move |ui| {
        j.lstAdicionar.item_count(ui) == 2 && VirtualList::item(ui, lista, 1).is_some()
    });
    let ui = cena.ui();
    let nome_da_linha = |ui: &Ui, i: usize| {
        let linha = VirtualList::item(ui, lista, i).expect("a linha");
        conversa::generated::Label {
            id: ui.find_in(linha, "lblNomeAdicionar").expect("o nome"),
        }
        .text(ui)
    };
    // Sem mim, sem o Bruno (na chamada) e sem o bot; pelo nome.
    assert_eq!(
        [nome_da_linha(ui, 0), nome_da_linha(ui, 1)],
        ["Carla Dias", "Duda Reis"]
    );
    assert!(!j.btnConfirmarAdicionar.enabled(ui), "ninguém marcado no começo");

    let linha = VirtualList::item(ui, lista, 1).expect("a linha da Duda");
    let painel = ui.find_in(linha, "pnlContatoAdicionar").expect("o painel");
    assert!(ui.click(painel));
    esperar(ui, "o Adicionar habilitado", move |ui| {
        j.btnConfirmarAdicionar.enabled(ui)
    });
    assert!(ui.click(j.btnConfirmarAdicionar.id));
    esperar(ui, "a janela fecha", |ui| adicionar::aberta(ui).is_none());

    let pedidos = cena.esperar_as_chegadas("PUT", "/api/chamada/usuario", 1);
    let corpo: Value = serde_json::from_slice(&pedidos[0].corpo).expect("o corpo em JSON");
    assert_eq!(corpo, json!({"chamada_id": 20, "usuario_id": 10}));
}
