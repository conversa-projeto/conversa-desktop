//! Teste da 8.11 e da 8.12 (`TODO.md`, FC-808, FC-813, CFG-07, CFG-08; ≈ K `AcessosViewModelTest.kt`;
//! W `components/ConfiguracaoSistema.vue` e `components/ConfiguracaoAcessos.vue`): as abas
//! Administração › Sistema e Pessoas › Usuários das Configurações, sem janela de verdade, com o
//! banco em memória, o socket falso e um servidor falso (nenhuma conta de verdade muda).
//!
//! - Sistema: lê os parâmetros (o "Carregando..." até a resposta), põe nos campos e deixa o
//!   "Salvar" desligado; mudar uma caixa liga o "Salvar", que manda só ela e mostra
//!   "Configurações salvas.";
//! - Pessoas › Usuários: a lista com as pessoas e o selo do bot; o clique na pessoa a abre com os
//!   grupos (Administração, Enviar, Outras) e fecha de novo; marcar a caixa de outra pessoa manda
//!   o `PUT /permissao/usuario` e relê as minhas; a própria marcada fica travada;
//! - sem as permissões de administração, as duas abas nem aparecem (o 8.2 já confere; aqui, o
//!   form que não entra);
//! - Sistema › Inteligência artificial (8.17, FC-812): o mesmo form com a parte da IA; o token
//!   salvo só como "(configurado)", o campo em branco; "Testar conexão" vai com o que está na tela
//!   e o token digitado; salvar manda o token e o campo volta em branco.
//!
//! Salvar e conceder com a conta administradora de teste, no servidor de desenvolvimento, fica com
//! o responsável (👤).

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Key, KeyEvent, Ui};
use conversa::generated::{CheckBox, FrmConfiguracoesComponents, Label};
use conversa::telas::configuracoes::acessos::ligacao as acessos;
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::configuracoes::sistema::ligacao as sistema;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-sistema";
const EU: i64 = 7;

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

/// O servidor falso: as minhas permissões dadas, os parâmetros da *fixture* (o `PATCH` grava por
/// cima) e as permissões do sistema da *fixture* de uso, com a Ana (7, eu) e o bot (40).
async fn servidor(minhas: &[&'static str]) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let codigos = serde_json::to_string(minhas).expect("json");
    let parametros: serde_json::Value =
        serde_json::from_str(&fixtures::ler("parametros-atuais.json")).expect("a fixture dos parâmetros");
    let parametros = Mutex::new(parametros);
    let permissoes = fixtures::ler("permissoes-uso.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &codigos)),
        ("GET", "/api/parametros") => Some(
            RespostaFalsa::json(200, &parametros.lock().expect("os parâmetros").to_string())
                .com_atraso(Duration::from_millis(200)),
        ),
        ("PATCH", "/api/parametros") => {
            let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
            let mut linha = parametros.lock().expect("os parâmetros");
            for (chave, valor) in corpo.as_object()? {
                linha[chave.as_str()] = valor.clone();
            }
            Some(RespostaFalsa::json(200, &linha.to_string()))
        }
        ("POST", "/api/parametros/ia/testar") => Some(RespostaFalsa::json(
            200,
            r#"{"ok":true,"resposta":"Olá!","erro":"","milissegundos":1234}"#,
        )),
        ("GET", "/api/permissoes") => Some(RespostaFalsa::json(200, &permissoes)),
        ("PUT", "/api/permissao/usuario") => Some(RespostaFalsa::json(200, r.corpo_texto().unwrap_or("{}"))),
        ("GET", "/api/recursos") => Some(RespostaFalsa::json(200, "{}")),
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        _ => sincronizacao_vazia(r),
    });
    http
}

fn nucleo_na_conta(rt: &tokio::runtime::Runtime, pasta: &Path, servidor: &ServidorHttpFalso) -> Nucleo {
    let socket = SocketFalso::novo();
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
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            ler_as_permissoes: true,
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
        let mut permissoes = nucleo.permissoes().de_uso().assinar();
        permissoes
            .wait_for(|p| p.carregou())
            .await
            .expect("as permissões da sessão");
    });
    nucleo
}

fn o_app(rt: &tokio::runtime::Runtime, servidor: &ServidorHttpFalso, pasta: &Path) -> (Nucleo, aylis::Application) {
    let nucleo = nucleo_na_conta(rt, pasta, servidor);
    let app = conversa::app_com(nucleo.clone()).expect("o app abre");
    (nucleo, app)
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

fn abrir_a_janela(ui: &mut Ui) -> ComponentId {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 760.0);
    }
    ui.process_posted();
    ui.update_layout();
    janela
}

/// O Ctrl+, abre as Configurações; depois, o menu `botao` (Sistema ou Pessoas).
fn abrir_o_menu(
    ui: &mut Ui,
    janela: ComponentId,
    botao: fn(&FrmConfiguracoesComponents) -> ComponentId,
) -> FrmConfiguracoesComponents {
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
    let c = configuracoes::aberto(ui).expect("as Configurações");
    assert!(ui.click(botao(&c)), "o menu");
    ui.process_posted();
    ui.update_layout();
    c
}

#[test]
fn o_sistema_le_os_parametros_e_salva_so_o_que_mudou() {
    let rt = runtime();
    let servidor = rt.block_on(servidor(&["parametros", "permissoes"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_o_menu(ui, janela, |c| c.btnGrupoSistema.id);
    assert!(c.lytAbaSistema.visible(ui), "a aba Sistema à mostra");
    assert!(!c.estAbaEmDesenvolvimento.visible(ui), "sem o \"Em desenvolvimento\"");
    let s = sistema::embutido(ui, c.pnlSistemaEmbutido.id).expect("o Sistema embutido");
    assert!(s.lblCarregandoSistema.visible(ui), "Carregando...");
    assert!(esperar(ui, |ui| s.scrSistema.visible(ui)), "os parâmetros chegam");
    assert!(!s.lblCarregandoSistema.visible(ui));

    // Os campos com o que o servidor tem; a chave nunca volta, só "(não configurada)".
    assert_eq!(s.edtTranscritorUrl.text(ui), "http://transcritor:8000");
    assert_eq!(s.edtTranscritorIdioma.text(ui), "pt");
    assert_eq!(s.edtGravacaoDias.text(ui), "0");
    assert!(!s.chkCadastroAberto.checked(ui));
    assert_eq!(s.lblSituacaoChaveFcm.text(ui), "(não configurada)");
    assert_eq!(s.memChaveFcm.text(ui), "");
    assert!(s.lblBucketSistema.text(ui).contains("chat"));
    assert!(!s.btnSalvarSistema.enabled(ui), "sem mudança, o Salvar desligado");

    // "Permitir que as pessoas se cadastrem": o Salvar liga e manda só ela.
    assert!(ui.click(s.chkCadastroAberto.id));
    ui.process_posted();
    ui.update_layout();
    assert!(
        esperar(ui, |ui| s.btnSalvarSistema.enabled(ui)),
        "a mudança liga o Salvar"
    );
    assert!(ui.click(s.btnSalvarSistema.id));
    assert!(esperar(ui, |_| servidor.recebidas_em("PATCH", "/api/parametros").len() == 1));
    let corpo = servidor.recebidas_em("PATCH", "/api/parametros")[0]
        .corpo_texto()
        .unwrap_or_default()
        .to_owned();
    assert_eq!(corpo, r#"{"cadastro_aberto":true}"#);
    assert!(
        esperar(ui, |ui| s.pnlAvisoSistema.visible(ui)
            && s.lblAvisoSistema.text(ui) == "Configurações salvas."),
        "Configurações salvas."
    );
    assert!(s.chkCadastroAberto.checked(ui), "o que o servidor gravou");
    assert!(!s.btnSalvarSistema.enabled(ui), "salvo, o Salvar desliga de novo");

    // A outra aba e a volta: o form sai e volta lendo de novo.
    assert!(ui.click(c.btnGrupoConta.id));
    ui.process_posted();
    assert!(
        sistema::embutido(ui, c.pnlSistemaEmbutido.id).is_none(),
        "o Sistema sai com a aba"
    );
    assert!(ui.click(c.btnGrupoSistema.id));
    assert!(esperar(ui, |_| servidor.recebidas_em("GET", "/api/parametros").len() == 2));
}

#[test]
fn a_inteligencia_artificial_testa_e_salva_o_token_sem_mostrar() {
    let rt = runtime();
    let servidor = rt.block_on(servidor(&["parametros", "permissoes"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_o_menu(ui, janela, |c| c.btnGrupoSistema.id);
    assert!(c.btnAbaIa.visible(ui), "a sub-aba Inteligência artificial");
    assert!(ui.click(c.btnAbaIa.id));
    ui.process_posted();
    ui.update_layout();
    assert!(c.lytAbaSistema.visible(ui), "o mesmo lugar do Sistema");
    let s = sistema::embutido(ui, c.pnlSistemaEmbutido.id).expect("a IA embutida");
    assert!(esperar(ui, |ui| s.scrSistema.visible(ui)), "os parâmetros chegam");
    assert!(
        s.lytParteIa.visible(ui) && !s.lytParteGeral.visible(ui),
        "só a parte da IA"
    );

    // O token salvo nunca volta: só "(configurado)", o campo em branco.
    assert_eq!(s.edtIaUrl.text(ui), "http://ia.local:1234/v1");
    assert_eq!(s.edtIaModelo.text(ui), "modelo-de-teste");
    assert_eq!(s.lblSituacaoTokenIa.text(ui), "(configurado)");
    assert_eq!(s.edtTokenIa.text(ui), "");
    assert!(s.btnRemoverTokenIa.visible(ui));
    assert!(
        !s.lytTokenEmbeddings.visible(ui),
        "sem endereço próprio, sem o token dos embeddings"
    );
    assert!(s.btnTestarIa.enabled(ui) && s.btnTestarEmbeddings.enabled(ui));

    // "Testar conexão" com o token digitado (antes de salvar).
    s.edtTokenIa.set_text(ui, "token-novo-da-ia");
    assert!(
        esperar(ui, |ui| s.btnSalvarSistema.enabled(ui)),
        "o token digitado liga o Salvar"
    );
    assert!(ui.click(s.btnTestarIa.id));
    assert!(esperar(ui, |_| servidor
        .recebidas_em("POST", "/api/parametros/ia/testar")
        .len()
        == 1));
    let corpo = servidor.recebidas_em("POST", "/api/parametros/ia/testar")[0]
        .corpo_texto()
        .unwrap_or_default()
        .to_owned();
    assert!(corpo.contains(r#""modelo":"modelo-de-teste""#) && corpo.contains(r#""token":"token-novo-da-ia""#));
    assert!(
        esperar(ui, |ui| s.lblResultadoIa.visible(ui)
            && s.lblResultadoIa.text(ui) == "Funcionando (1,2 s): \"Olá!\""),
        "o resultado do teste"
    );

    // Salvar: só o token vai, e o campo volta em branco.
    assert!(ui.click(s.btnSalvarSistema.id));
    assert!(esperar(ui, |_| servidor.recebidas_em("PATCH", "/api/parametros").len() == 1));
    assert_eq!(
        servidor.recebidas_em("PATCH", "/api/parametros")[0].corpo_texto(),
        Some(r#"{"ia_token":"token-novo-da-ia"}"#)
    );
    assert!(esperar(ui, |ui| s.lblAvisoSistema.text(ui) == "Configurações salvas."));
    assert_eq!(s.edtTokenIa.text(ui), "", "o token digitado sai da tela");

    // Voltar à aba Sistema refaz o form com a parte geral.
    assert!(ui.click(c.btnAbaSistema.id));
    ui.process_posted();
    let g = sistema::embutido(ui, c.pnlSistemaEmbutido.id).expect("o Sistema embutido");
    assert!(g.lytParteGeral.visible(ui) && !g.lytParteIa.visible(ui));
}

/// O id do componente `nome` na linha `indice` da lista (a cópia do modelo).
fn na_linha(ui: &Ui, lista: ComponentId, indice: usize, nome: &str) -> Option<ComponentId> {
    let linha = VirtualList::item(ui, lista, indice)?;
    ui.find_in(linha, nome)
}

#[test]
fn pessoas_abre_a_pessoa_concede_e_a_propria_fica_travada() {
    let rt = runtime();
    let servidor = rt.block_on(servidor(&["parametros", "permissoes"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_o_menu(ui, janela, |c| c.btnGrupoPessoas.id);
    assert!(c.lytAbaUsuarios.visible(ui), "a aba Usuários à mostra");
    let a = acessos::embutido(ui, c.pnlAcessosEmbutido.id).expect("a lista embutida");
    assert!(esperar(ui, |ui| a.lstAcessos.visible(ui)), "as pessoas chegam");
    let lista = a.lstAcessos.id;
    assert_eq!(a.lstAcessos.item_count(ui), 2_i64, "a Ana e o bot, fechados");
    assert!(!a.pnlModoAberto.visible(ui));

    // A linha da Ana: "(você)", o selo Administração; a do bot, com o selo Bot.
    let texto = |ui: &Ui, i: usize, nome: &str| {
        na_linha(ui, lista, i, nome).map_or_else(String::new, |id| Label { id }.text(ui))
    };
    assert!(esperar(ui, |ui| texto(ui, 0, "lblNomeAcessos").contains("Ana Souza (você)")));
    assert_eq!(texto(ui, 0, "lblTotalAcessos"), "3 de 3");
    let visivel =
        |ui: &Ui, i: usize, nome: &str| na_linha(ui, lista, i, nome).is_some_and(|id| Label { id }.visible(ui));
    assert!(visivel(ui, 0, "bdgAdministracao"));
    assert!(!visivel(ui, 0, "bdgBotAcessos"));
    assert!(visivel(ui, 1, "bdgBotAcessos"), "o selo Bot");
    assert_eq!(texto(ui, 1, "lblDesdeAcessos"), "", "sem a data, nada");

    // O clique no bot o abre: Administração (Pessoas), Enviar (Localização) e Outras.
    let pessoa_do_bot = na_linha(ui, lista, 1, "pnlPessoaAcessos").expect("a linha do bot");
    assert!(ui.click(pessoa_do_bot));
    assert!(
        esperar(ui, |ui| a.lstAcessos.item_count(ui) == 8),
        "o painel do bot entra"
    );
    assert_eq!(texto(ui, 2, "lblGrupoAcessos").to_uppercase(), "ADMINISTRAÇÃO");
    let caixa = na_linha(ui, lista, 3, "chkPermissaoEsquerda").expect("a caixa Pessoas");
    assert_eq!(CheckBox { id: caixa }.text(ui), "Pessoas");
    assert!(
        !visivel(ui, 3, "chkPermissaoDireita"),
        "o grupo de uma só, sem a da direita"
    );

    // Marcar Pessoas para o bot: o PUT e as minhas relidas.
    let antes = servidor.recebidas_em("GET", "/api/usuario/permissoes").len();
    assert!(ui.click(caixa));
    assert!(esperar(ui, |_| servidor
        .recebidas_em("PUT", "/api/permissao/usuario")
        .len()
        == 1));
    assert_eq!(
        servidor.recebidas_em("PUT", "/api/permissao/usuario")[0].corpo_texto(),
        Some(r#"{"usuario_id":40,"codigo":"permissoes"}"#)
    );
    assert!(esperar(ui, |_| servidor
        .recebidas_em("GET", "/api/usuario/permissoes")
        .len()
        > antes));
    assert!(
        esperar(ui, |ui| texto(ui, 1, "lblTotalAcessos") == "2 de 3"),
        "o bot com duas"
    );

    // A minha linha aberta: as minhas marcadas travadas.
    let minha = na_linha(ui, lista, 0, "pnlPessoaAcessos").expect("a minha linha");
    assert!(ui.click(minha));
    assert!(esperar(ui, |ui| {
        na_linha(ui, lista, 1, "lblGrupoAcessos").is_some_and(|id| Label { id }.visible(ui))
    }));
    let minha_caixa = na_linha(ui, lista, 2, "chkPermissaoEsquerda").expect("a minha caixa Pessoas");
    assert!(!CheckBox { id: minha_caixa }.enabled(ui), "a própria marcada travada");
    // O clique pelo código passa por cima do `enabled`: nada vai.
    assert!(ui.click(minha_caixa));
    ui.process_posted();
    std::thread::sleep(Duration::from_millis(300));
    ui.process_posted();
    assert!(servidor.recebidas_em("DELETE", "/api/permissao/usuario").is_empty());
}

#[test]
fn sem_as_permissoes_de_administracao_nada_entra() {
    let rt = runtime();
    let servidor = rt.block_on(servidor(&["nome"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, mut app) = o_app(&rt, &servidor, pasta.path());
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_o_menu(ui, janela, |c| c.btnGrupoConta.id);
    assert!(!c.btnGrupoSistema.visible(ui) && !c.btnGrupoPessoas.visible(ui));
    assert!(sistema::embutido(ui, c.pnlSistemaEmbutido.id).is_none());
    assert!(acessos::embutido(ui, c.pnlAcessosEmbutido.id).is_none());
    assert!(servidor.recebidas_em("GET", "/api/parametros").is_empty());
    assert!(servidor.recebidas_em("GET", "/api/permissoes").is_empty());
}

// --- As fotos ---

fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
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

/// O Sistema e Pessoas › Usuários (com o bot aberto). Não roda com os outros:
/// `cargo test -p conversa --test sistema_e_acessos fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_sistema_e_dos_acessos() {
    std::fs::create_dir_all(pasta_das_fotos()).expect("a pasta das fotos");
    let rt = runtime();
    let servidor = rt.block_on(servidor(&["parametros", "permissoes"]));
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, app) = o_app(&rt, &servidor, pasta.path());
    let mut h = app.headless();
    let janela = h.ui.find_path("frmPrincipal").expect("form principal");
    let c = abrir_o_menu(&mut h.ui, janela, |c| c.btnGrupoSistema.id);
    let s = sistema::embutido(&h.ui, c.pnlSistemaEmbutido.id).expect("o Sistema");
    assert!(esperar(&mut h.ui, |ui| s.scrSistema.visible(ui)));
    gravar(&mut h, "sistema.png");

    assert!(h.ui.click(c.btnGrupoPessoas.id));
    let a = acessos::embutido(&h.ui, c.pnlAcessosEmbutido.id).expect("a lista");
    assert!(esperar(&mut h.ui, |ui| a.lstAcessos.visible(ui)));
    gravar(&mut h, "acessos.png");
    let lista = a.lstAcessos.id;
    let bot = na_linha(&h.ui, lista, 1, "pnlPessoaAcessos").expect("a linha do bot");
    assert!(h.ui.click(bot));
    assert!(esperar(&mut h.ui, |ui| a.lstAcessos.item_count(ui) == 8));
    gravar(&mut h, "acessos-aberta.png");
}
