//! Teste da 5.8 (`TODO.md`, FC-617; FC-958, Q.2): o link do `conversa://` fica fora do registro do
//! app. Vem de fora (uma página, outro programa) e pode trazer qualquer texto: nem o link recusado,
//! nem o de outro esquema, nem os ids do link bom aparecem em linha nenhuma, no começo (o `main`) e
//! repassados por outra instância. A exceção é o pedido do "Ir para a mensagem" (7.8): a linha do
//! cliente HTTP mostra os números da *query* de propósito, e o id da mensagem vai nela. Sem janela de verdade, com o banco em memória e o servidor e o
//! socket falsos (nada sai da máquina), e o registro de **todas** as threads capturado sem a redação
//! do `conversa-registro` ([`RegistroCapturado::instalar_em_todas_as_threads`]).
//!
//! O assinante global é um só por processo: este binário tem um teste só, que começa pela captura
//! (o `CLAUDE.md`, "Uma linha some do `RegistroCapturado`").

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::Ui;
use conversa::generated::FrmPrincipal;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::principal::inicio::usar_os_argumentos;
use conversa::telas::principal::ligacao::abrir_de_novo;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::argumentos::ArgumentosDoApp;
use conversa_testes::{
    RegistroCapturado, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-registro-do-protocolo";

/// Os links que vêm de fora, cada um com um pedaço que não pode aparecer no registro.
const RUINS: &[&str] = &[
    "conversa://conversa/12?mensagem=345&token=sentinela-do-parametro",
    "conversa://conversa/sentinela-no-id",
    "conversa://conversa/12 sentinela-depois-do-id",
    "conversa://conversa/../sentinela-do-ponto-ponto",
    "conversa://conversa/%2Fsentinela-da-barra",
    "conversa://sentinela-do-lugar/12",
    "https://sentinela-de-outro-esquema.exemplo/conversa/12",
];
/// Os ids dos links bons (o da conversa fora da lista e as mensagens): também ficam de fora.
const BONS: &[&str] = &[
    "conversa://conversa/987654321?mensagem=123456789",
    "conversa://conversa/42?mensagem=555666777",
];
const DE_FORA: &[&str] = &[
    "sentinela",
    "987654321",
    "123456789",
    "555666777",
    "%2F",
    "conversa://conversa/",
];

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
    let conversas = fixtures::ler("conversas-casos.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
        _ => sincronizacao_vazia(r),
    });
    http
}

fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    http: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
) -> Nucleo {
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
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_secs(60),
                ..ConfigTempoReal::default()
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
    nucleo
}

fn argumentos(lista: &[&str]) -> Vec<String> {
    lista.iter().map(|a| (*a).to_string()).collect()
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

#[test]
fn o_link_de_fora_nao_vai_ao_registro() {
    let captura = RegistroCapturado::instalar_em_todas_as_threads().expect("a captura é a primeira do binário");
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;

    // No começo: os ruins todos juntos (e o bom da conversa fora da lista, que fica guardado).
    let mut do_comeco = RUINS.to_vec();
    do_comeco.push("--minimizado");
    usar_os_argumentos(ui, &ArgumentosDoApp::ler(&argumentos(&do_comeco)));
    usar_os_argumentos(ui, &ArgumentosDoApp::ler(&argumentos(&BONS[..1])));
    let form = FrmPrincipal::components(ui).expect("principal").form.id;
    ui.show(form).expect("abre");
    let carregada = nucleo.conversas().assinar_carregada();
    assert!(esperar(ui, |_| *carregada.borrow()), "a lista carregou");

    // Repassados por outra instância: cada ruim, e os bons (a direta 42 abre).
    for ruim in RUINS {
        abrir_de_novo(ui, argumentos(&[ruim]));
    }
    for bom in BONS {
        abrir_de_novo(ui, argumentos(&[bom]));
    }
    assert!(
        esperar(ui, |ui| chat::aberto(ui).is_some_and(|(_, id)| id == 42)),
        "o link bom abriu a direta"
    );
    // O "Ir para a mensagem" do link bom (7.8) pede ao servidor a mensagem que não está no banco.
    assert!(
        esperar(ui, |_| http
            .recebidas_em("GET", "/api/mensagens")
            .iter()
            .any(|r| r.parametro("mensagemreferencia").as_deref() == Some(SALTO))),
        "o salto pediu a mensagem do link"
    );
    // A tela anda um pouco, para o que ela registra depois de abrir chegar à captura.
    let ate = Instant::now() + Duration::from_millis(300);
    while Instant::now() < ate {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(5));
    }

    let linhas = captura.linhas();
    assert!(
        linhas
            .iter()
            .any(|l| l.contains("o link do conversa:// não está no formato")),
        "a captura viu a recusa (só a contagem)"
    );
    assert!(
        linhas.iter().any(|l| l.contains("fora da lista da conta")),
        "a captura viu o link da conversa fora da lista"
    );
    for linha in &linhas {
        for de_fora in DE_FORA {
            assert!(
                !linha.contains(de_fora) || pedido_do_salto(linha, de_fora),
                "o {de_fora:?} do link foi ao registro: {linha}"
            );
        }
    }
}

/// O id da mensagem do link bom da direta 42: o "Ir para a mensagem" (7.8) a pede ao servidor.
const SALTO: &str = "555666777";

/// A linha do pedido do "Ir para a mensagem" (7.8): a do cliente HTTP mostra os números da *query*
/// de propósito (o `resumo_da_url`, como em qualquer outro pedido), e o id já passou pela validação
/// do link (um número maior que zero). O link em si, e o id em qualquer outra linha, seguem fora.
fn pedido_do_salto(linha: &str, de_fora: &str) -> bool {
    de_fora == SALTO
        && linha.contains("conversa_rede::http::registro")
        && linha.contains(&format!("/api/mensagens?conversa=42&mensagemreferencia={SALTO}&"))
        && !linha.contains("conversa://")
}
