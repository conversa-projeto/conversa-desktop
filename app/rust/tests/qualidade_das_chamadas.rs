//! Testes da 8.14 (`TODO.md`, FC-807, CFG-06, CHA-20; W `ConfiguracaoChamadas.vue`; K
//! `QualidadeChamadas.kt`): Chamadas e dispositivos › Qualidade, sem janela de verdade, com o
//! servidor e o socket falsos. **Nenhum teste abre o microfone nem faz chamada.**
//!
//! - a aba tem a tela dela (sem o "Em desenvolvimento"), com o padrão do web no computador: as três
//!   chaves ligadas, "Normal", 720p, 24, "Automático" e "Nitidez", com as descrições de cada um;
//! - cada chave e cada seletor troca a escolha na hora (a descrição acompanha), e ela vai às
//!   preferências (no texto do Kotlin) e volta na próxima abertura do app;
//! - o "Restaurar padrão" volta tudo, e a aba mostra;
//! - a escolha guardada aparece na aba de quem abre as Configurações depois.
//!
//! A mídia da chamada seguindo a escolha durante a chamada é o teste do `conversa-chamada`
//! (`midia_webrtc.rs`) e o do `conversa-webrtc` (`midia.rs`): o app ainda abre com a
//! `MidiaAusente` (registro `2026-11-26-31`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, Key, KeyEvent, Ui};
use conversa::generated::{FrmConfiguracoesComponents, SegmentedControl, Switch};
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::config_chamada::{BandaVideo, ConfigChamada, PrioridadeTela, QualidadeAudio, ResolucaoVideo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-qualidade";
const EU: i64 = 7;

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

async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        _ => sincronizacao_vazia(r),
    });
    http
}

fn preferencias(pasta: &Path) -> Arc<PreferenciasStore> {
    Arc::new(PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"))
}

/// O núcleo com o banco em memória, o servidor e o socket falsos, as preferências em `pasta` e a
/// sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(preferencias(pasta)),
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
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
    });
    nucleo
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O texto guardado nas preferências chega a `texto` (a gravação é numa tarefa à parte).
fn esperar_no_arquivo(pasta: &Path, texto: &str) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        if preferencias(pasta).ler().config_chamada.as_deref() == Some(texto) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

fn abrir_as_configuracoes(ui: &mut Ui) -> (ComponentId, FrmConfiguracoesComponents) {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 860.0);
    }
    ui.process_posted();
    ui.update_layout();
    ui.key_down(
        janela,
        KeyEvent {
            key: Key::Char(','),
            modifiers: aylis::core::Modifiers {
                ctrl: true,
                ..aylis::core::Modifiers::default()
            },
            ..KeyEvent::default()
        },
    );
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_some()),
        "as Configurações abrem"
    );
    (janela, configuracoes::aberto(ui).expect("as Configurações"))
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique");
    ui.process_posted();
    ui.update_layout();
}

/// Chamadas e dispositivos › Qualidade (a primeira sub-aba do menu).
fn abrir_a_aba(ui: &mut Ui, c: &FrmConfiguracoesComponents) {
    clicar(ui, c.btnGrupoChamadas.id);
    clicar(ui, c.btnAbaQualidade.id);
    assert!(
        c.btnAbaQualidade.checked(ui) && c.lytAbaQualidade.visible(ui),
        "a aba Qualidade à mostra"
    );
    assert!(!c.estAbaEmDesenvolvimento.visible(ui), "a aba tem a tela dela");
}

/// A pessoa escolhe a opção da direita (ou da esquerda) no seletor, pelo teclado.
fn escolher(ui: &mut Ui, janela: ComponentId, seletor: SegmentedControl, tecla: Key) {
    assert!(ui.set_focus(seletor.id), "o foco no seletor");
    ui.key_down(
        janela,
        KeyEvent {
            key: tecla,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

fn tocar(ui: &mut Ui, chave: Switch) {
    assert!(chave.visible(ui) && chave.enabled(ui), "a chave à mostra e solta");
    clicar(ui, chave.id);
}

/// O que a aba mostra: as três chaves e as posições dos cinco seletores.
fn na_aba(ui: &Ui, c: &FrmConfiguracoesComponents) -> ([bool; 3], [i64; 5]) {
    (
        [
            c.swtReducaoRuido.checked(ui),
            c.swtCancelamentoEco.checked(ui),
            c.swtGanhoAutomatico.checked(ui),
        ],
        [
            c.segQualidadeAudio.item_index(ui),
            c.segResolucao.item_index(ui),
            c.segQuadros.item_index(ui),
            c.segBanda.item_index(ui),
            c.segPrioridadeTela.item_index(ui),
        ],
    )
}

#[test]
fn a_aba_mostra_o_padrao_e_cada_escolha_vale_na_hora_e_fica_guardada() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (janela, c) = abrir_as_configuracoes(ui);
    abrir_a_aba(ui, &c);

    // O padrão do web no computador, com as descrições.
    assert_eq!(na_aba(ui, &c), ([true, true, true], [0, 1, 1, 0, 0]));
    assert_eq!(
        c.lblDescricaoQualidadeAudio.text(ui),
        "Voz clara usando pouca banda (32 kbps)."
    );
    assert_eq!(c.lblDescricaoBanda.text(ui), "O Conversa ajusta conforme a conexão.");
    assert_eq!(
        c.lblDescricaoPrioridadeTela.text(ui),
        "Texto e código legíveis; até 15 quadros por segundo."
    );
    assert_eq!(nucleo.qualidade_das_chamadas().atual(), ConfigChamada::PADRAO);

    // "Alta": 64 kbps, na hora.
    escolher(ui, janela, c.segQualidadeAudio, Key::Right);
    assert_eq!(c.segQualidadeAudio.item_index(ui), 1);
    assert_eq!(
        nucleo.qualidade_das_chamadas().atual().qualidade_audio,
        QualidadeAudio::Alta
    );
    assert_eq!(c.lblDescricaoQualidadeAudio.text(ui), "Voz com mais detalhe (64 kbps).");
    // "Música": o estéreo na próxima chamada.
    escolher(ui, janela, c.segQualidadeAudio, Key::Right);
    assert_eq!(
        nucleo.qualidade_das_chamadas().atual().qualidade_audio.bitrate(),
        128_000
    );
    assert!(
        c.lblDescricaoQualidadeAudio.text(ui).contains("próxima chamada"),
        "{}",
        c.lblDescricaoQualidadeAudio.text(ui)
    );

    // O resto: o eco desligado, 1080p, 30 quadros, "Econômico" e "Fluidez".
    tocar(ui, c.swtCancelamentoEco);
    escolher(ui, janela, c.segResolucao, Key::Right);
    escolher(ui, janela, c.segQuadros, Key::Right);
    escolher(ui, janela, c.segBanda, Key::Right);
    escolher(ui, janela, c.segPrioridadeTela, Key::Right);
    let escolhida = ConfigChamada {
        cancelamento_eco: false,
        qualidade_audio: QualidadeAudio::Musica,
        resolucao: ResolucaoVideo::P1080,
        quadros: 30,
        banda: BandaVideo::Economica,
        prioridade_tela: PrioridadeTela::Fluidez,
        ..ConfigChamada::PADRAO
    };
    assert_eq!(nucleo.qualidade_das_chamadas().atual(), escolhida);
    assert_eq!(na_aba(ui, &c), ([true, false, true], [2, 2, 2, 1, 1]));
    assert_eq!(
        c.lblDescricaoBanda.text(ui),
        "Até 0,5 Mbps: para conexões fracas ou dados móveis."
    );
    assert_eq!(
        c.lblDescricaoPrioridadeTela.text(ui),
        "Vídeos e animações suaves; até 30 quadros por segundo, com menos nitidez."
    );
    assert!(
        esperar_no_arquivo(pasta.path(), &escolhida.para_texto()),
        "a escolha nas preferências, no texto do Kotlin"
    );

    // Outra aba e a volta: a aba mostra a guardada.
    clicar(ui, c.btnAbaDispositivos.id);
    clicar(ui, c.btnAbaQualidade.id);
    assert_eq!(na_aba(ui, &c), ([true, false, true], [2, 2, 2, 1, 1]));
    assert_eq!(
        nucleo.qualidade_das_chamadas().atual(),
        escolhida,
        "pintar não muda a escolha"
    );

    // "Restaurar padrão".
    clicar(ui, c.btnRestaurarQualidade.id);
    assert_eq!(nucleo.qualidade_das_chamadas().atual(), ConfigChamada::PADRAO);
    assert_eq!(na_aba(ui, &c), ([true, true, true], [0, 1, 1, 0, 0]));
    assert_eq!(
        c.lblDescricaoQualidadeAudio.text(ui),
        "Voz clara usando pouca banda (32 kbps)."
    );
    assert!(esperar_no_arquivo(pasta.path(), &ConfigChamada::PADRAO.para_texto()));
}

#[test]
fn a_escolha_guardada_aparece_na_aba_da_proxima_abertura() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let guardada = ConfigChamada {
        reducao_ruido: false,
        qualidade_audio: QualidadeAudio::Alta,
        resolucao: ResolucaoVideo::P360,
        quadros: 15,
        banda: BandaVideo::Alta,
        ..ConfigChamada::PADRAO
    };
    preferencias(pasta.path())
        .alterar(|p| p.config_chamada = Some(guardada.para_texto()))
        .expect("as preferências");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_as_configuracoes(ui);
    abrir_a_aba(ui, &c);

    assert_eq!(na_aba(ui, &c), ([false, true, true], [1, 0, 0, 2, 0]));
    assert_eq!(
        c.lblDescricaoBanda.text(ui),
        "Até 3 Mbps: imagem mais nítida em conexões boas."
    );
    assert_eq!(
        nucleo.qualidade_das_chamadas().atual(),
        guardada,
        "abrir a aba não muda nada"
    );
}

// --- As fotos ---

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

fn gravar(h: &mut aylis::headless::Headless, nome: &str) {
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(pasta_das_fotos().join(nome), png).expect("a foto gravada");
}

/// A aba Qualidade no padrão e com outra escolha. Não roda com os outros: `cargo test -p conversa
/// --test qualidade_das_chamadas fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_qualidade() {
    std::fs::create_dir_all(pasta_das_fotos()).expect("a pasta das fotos");
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let (_, c) = abrir_as_configuracoes(&mut h.ui);
    abrir_a_aba(&mut h.ui, &c);
    gravar(&mut h, "qualidade-padrao.png");

    nucleo.qualidade_das_chamadas().definir(ConfigChamada {
        cancelamento_eco: false,
        qualidade_audio: QualidadeAudio::Musica,
        banda: BandaVideo::Economica,
        ..ConfigChamada::PADRAO
    });
    clicar(&mut h.ui, c.btnAbaDispositivos.id);
    clicar(&mut h.ui, c.btnAbaQualidade.id);
    gravar(&mut h, "qualidade-musica.png");
}
