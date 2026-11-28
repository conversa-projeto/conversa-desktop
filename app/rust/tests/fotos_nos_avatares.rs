//! Teste do CON-01, do CON-09 e do CON-15 (W `ChatSidebar.vue` `avatarConversa`, o
//! `ChatHeader.vue` e o `NavBar`): as fotos nos avatares fora dos painéis, sem janela de verdade,
//! com o banco em memória, o servidor, os downloads e o socket falsos do `conversa-testes` (nada sai
//! da máquina).
//!
//! - **a lista:** a direta mostra a foto da pessoa e o grupo, a imagem dele (o `avatar_url` da
//!   conversa, baixado pelo identificador do fim do nome do objeto); o grupo com emoji e sem imagem
//!   mostra o emoji. Cada foto é pedida uma vez só;
//! - **a reciclagem:** a linha reaproveitada pela busca não fica com a foto da conversa de antes, e
//!   a foto volta da memória, sem outro pedido;
//! - **a que não baixa** (o 404 do anexo) deixa a inicial e não é pedida de novo; o `avatar_url`
//!   sem o identificador válido não pede nada;
//! - **o cabeçalho do chat:** a foto da direta, a imagem do grupo e o emoji do grupo sem imagem, e a
//!   troca de conversa troca a foto;
//! - **a barra:** a minha foto (o `avatar_identificador` da sessão) no meu avatar; sem ela, a
//!   inicial.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::componentes::avatar::AvatarConversa;
use conversa::generated::{Edit, FrmConversas, FrmConversasComponents, FrmPrincipal, Label, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::principal::ligacao::minha_foto_na_barra;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-das-fotos-nos-avatares";
/// A direta com o Bruno, da *fixture*.
const DIRETA: i64 = 42;
/// O grupo da *fixture* que aqui vira a "Casa", com o emoji e sem imagem (e sem arquivar).
const CASA: i64 = 43;
/// O grupo "Projeto" da *fixture*.
const GRUPO: i64 = 44;
/// O nome do avatar no modelo da linha da lista (`telas/conversas/ligacao.rs`).
const AVATAR_DA_LINHA: &str = "avtConversa";
/// O nome do avatar do cabeçalho do chat (`telas/chat/ligacao.rs`).
const AVATAR_DO_CABECALHO: &str = "avtChat";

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

const CONTATOS: &str = r#"[
    {"id":7,"nome":"Ana Souza","login":"ana.souza","email":"ana@exemplo.test"},
    {"id":8,"nome":"Bruno Lima","login":"bruno"}
]"#;

/// O servidor falso: a lista da *fixture* (com a "Casa" de emoji, sem arquivar), os contatos, os
/// downloads (o `GET /anexo` e o armazenamento) e o resto da ressincronização vazio.
struct Servidor {
    http: ServidorHttpFalso,
    downloads: DownloadsFalsos,
    conversas: Arc<Mutex<serde_json::Value>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mut lista: serde_json::Value =
            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture das conversas");
        if let Some(casa) = lista
            .as_array_mut()
            .and_then(|l| l.iter_mut().find(|c| c["id"].as_i64() == Some(CASA)))
        {
            casa["descricao"] = "Casa".into();
            casa["arquivada_em"] = serde_json::Value::Null;
            casa["emoji"] = "🏠".into();
        }
        let conversas = Arc::new(Mutex::new(lista));
        let downloads = DownloadsFalsos::novo(&http);
        http.despachar({
            let conversas = Arc::clone(&conversas);
            let downloads = downloads.clone();
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(
                    200,
                    &conversas.lock().expect("a lista").to_string(),
                )),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, CONTATOS)),
                _ => downloads.responder(r).or_else(|| sincronizacao_vazia(r)),
            }
        });
        Self {
            http,
            downloads,
            conversas,
        }
    }

    /// Os pedidos de download (`GET /api/anexo`) do `identificador`.
    fn pedidos_de(&self, identificador: &str) -> usize {
        self.http
            .recebidas_em("GET", "/api/anexo")
            .iter()
            .filter(|r| r.parametro("identificador").as_deref() == Some(identificador))
            .count()
    }

    /// Todos os pedidos de download.
    fn pedidos(&self) -> usize {
        self.http.recebidas_em("GET", "/api/anexo").len()
    }

    /// O `avatar_url` da `conversa` na lista, assinado como o servidor monta (o nome do objeto
    /// termina no identificador, `src/anexos.ts:111`).
    fn por_o_avatar(&self, conversa: i64, nome_do_objeto: &str) {
        let url = format!(
            "{}/conversa/2026-11-14/{nome_do_objeto}?X-Amz-Signature=leitura",
            self.http.url("/storage/conversa")
        );
        let mut lista = self.conversas.lock().expect("a lista");
        if let Some(c) = lista
            .as_array_mut()
            .and_then(|l| l.iter_mut().find(|c| c["id"].as_i64() == Some(conversa)))
        {
            c["avatar_url"] = url.into();
        }
    }
}

/// Uma imagem de 64×64 de uma `cor` só, na `pasta`, guardada no armazenamento falso. Devolve o
/// identificador (o SHA-256 dela, que o download confere).
fn uma_imagem(servidor: &Servidor, pasta: &Path, nome: &str, cor: [u8; 3]) -> String {
    let caminho = pasta.join(format!("{nome}.png"));
    image::RgbImage::from_pixel(64, 64, image::Rgb(cor))
        .save(&caminho)
        .expect("a imagem do teste");
    let (identificador, _) = resumir(&caminho).expect("o resumo da imagem");
    servidor
        .downloads
        .guardar(&identificador, std::fs::read(&caminho).expect("os bytes da imagem"));
    identificador
}

/// O núcleo com o banco em memória, o cache dos anexos na `pasta`, o servidor e o socket falsos e
/// a sessão da Ana (7), com a minha foto `minha_foto` (o `avatar_identificador` do login), e a lista
/// já chegada.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
    minha_foto: Option<&str>,
) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            cache_de_anexos: Some(Arc::new(
                CacheDeAnexos::abrir(pasta.join("cache"), COTA_PADRAO).expect("o cache"),
            )),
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
    let mut login: serde_json::Value = serde_json::from_str(&fixtures::ler("login.json")).expect("a fixture do login");
    login["avatar_identificador"] = minha_foto.map_or(serde_json::Value::Null, Into::into);
    servidor.http.responder(RespostaFalsa::json(200, &login.to_string()));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    let inicio = Instant::now();
    while nucleo.conversas().atuais().len() < 3 {
        assert!(inicio.elapsed() < PRAZO, "a lista das conversas");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o servidor, o socket e a pasta ficam vivos até o fim).
struct Cenario {
    rt: tokio::runtime::Runtime,
    servidor: Servidor,
    socket: Arc<SocketFalso>,
    pasta: tempfile::TempDir,
}

/// O servidor no ar e a pasta; as imagens e os `avatar_url` vão antes do login
/// ([`Cenario::entrar`]).
fn cenario() -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    Cenario {
        rt,
        servidor,
        socket: SocketFalso::novo(),
        pasta: tempfile::tempdir().expect("pasta"),
    }
}

impl Cenario {
    fn imagem(&self, nome: &str, cor: [u8; 3]) -> String {
        uma_imagem(&self.servidor, self.pasta.path(), nome, cor)
    }

    /// O login e o app, com a janela principal aberta e a lista à vista.
    fn entrar(&self, minha_foto: Option<&str>) -> (aylis::Application, Nucleo) {
        let nucleo = nucleo_na_conta(&self.rt, self.pasta.path(), &self.servidor, &self.socket, minha_foto);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let principal = ui.find_path("frmPrincipal").expect("form principal");
        ui.show(principal).expect("abre");
        ui.process_posted();
        assert!(
            esperar(ui, |ui| {
                let titulos = titulos(ui);
                ["Bruno Lima", "Projeto", "Casa"]
                    .iter()
                    .all(|t| titulos.iter().any(|v| v == t))
            }),
            "a lista: {:?}",
            titulos(ui)
        );
        (app, nucleo)
    }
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

/// Deixa a tela andar um pouco, sem esperar nada (para conferir que algo **não** aconteceu).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < NADA_ACONTECE {
        ui.process_posted();
        ui.layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A lista embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// O componente da linha `indice` que é a cópia de `modelo` (`VirtualList::part`).
fn na_linha(ui: &Ui, c: &FrmConversasComponents, indice: usize, modelo: ComponentId) -> Option<ComponentId> {
    VirtualList::part(ui, c.lstConversas.id, indice, modelo)
}

/// Os títulos das conversas à vista, na ordem das linhas (as outras linhas, em branco).
fn titulos(ui: &Ui) -> Vec<String> {
    let Some(c) = lista(ui) else {
        return Vec::new();
    };
    VirtualList::visible(ui, c.lstConversas.id)
        .into_iter()
        .map(|i| {
            let conversa = na_linha(ui, &c, i, c.pnlItem.id).is_some_and(|id| Panel { id }.visible(ui));
            match na_linha(ui, &c, i, c.lblTitulo.id) {
                Some(id) if conversa => Label { id }.text(ui),
                _ => String::new(),
            }
        })
        .collect()
}

/// O avatar da linha `indice`: se tem a foto e o texto sem ela (a inicial ou o emoji).
fn avatar_na_linha(ui: &Ui, indice: usize) -> Option<(bool, String)> {
    let c = lista(ui)?;
    let modelo = ui.find_in(c.lytAvatar.id, AVATAR_DA_LINHA)?;
    let id = na_linha(ui, &c, indice, modelo)?;
    let a = ui.get::<AvatarConversa>(id)?;
    Some((a.tem_foto(), a.texto()))
}

/// O avatar da linha da conversa `titulo`, se ela está à vista.
fn avatar_da_conversa(ui: &Ui, titulo: &str) -> Option<(bool, String)> {
    let indice = titulos(ui).iter().position(|t| t == titulo)?;
    avatar_na_linha(ui, indice)
}

fn com_foto(ui: &Ui, titulo: &str) -> bool {
    avatar_da_conversa(ui, titulo).is_some_and(|(foto, _)| foto)
}

/// O termo no "Pesquisar...".
fn pesquisar(ui: &mut Ui, texto: &str) {
    let campo: Edit = lista(ui).expect("lista").edtBusca;
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
}

/// O avatar do cabeçalho do chat aberto: se tem a foto e o texto sem ela.
fn avatar_do_cabecalho(ui: &Ui) -> Option<(bool, String)> {
    let (c, _) = chat::aberto(ui)?;
    let id = ui.find_in(c.lytAvatarChat.id, AVATAR_DO_CABECALHO)?;
    let a = ui.get::<AvatarConversa>(id)?;
    Some((a.tem_foto(), a.texto()))
}

/// Abre o chat da conversa `id` e espera o cabeçalho com o `titulo`.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, id: i64, titulo: &str) {
    chat::abrir(ui, nucleo, id).expect("o chat abre");
    assert!(
        esperar(ui, |ui| chat::aberto(ui)
            .is_some_and(|(c, aberta)| aberta == id && c.lblTitulo.text(ui) == titulo)),
        "o cabeçalho de {titulo}"
    );
}

#[test]
fn a_lista_mostra_a_foto_da_direta_a_imagem_do_grupo_e_o_emoji_sem_imagem() {
    let cena = cenario();
    let bruno = cena.imagem("bruno", [200, 40, 40]);
    let projeto = cena.imagem("projeto", [40, 40, 200]);
    cena.servidor.por_o_avatar(DIRETA, &bruno);
    cena.servidor.por_o_avatar(GRUPO, &projeto);
    let (mut app, _nucleo) = cena.entrar(None);
    let ui = &mut app.ui;

    // CON-01: a foto da pessoa na direta; CON-15: a imagem do grupo.
    assert!(
        esperar(ui, |ui| com_foto(ui, "Bruno Lima") && com_foto(ui, "Projeto")),
        "as fotos na lista: {:?} {:?}",
        avatar_da_conversa(ui, "Bruno Lima"),
        avatar_da_conversa(ui, "Projeto")
    );
    // CON-15: o grupo com emoji e sem imagem mostra o emoji.
    assert_eq!(avatar_da_conversa(ui, "Casa"), Some((false, "🏠".to_string())));

    // Uma vez só cada uma, mesmo com as linhas preenchidas de novo.
    deixar_andar(ui);
    assert_eq!(cena.servidor.pedidos_de(&bruno), 1);
    assert_eq!(cena.servidor.pedidos_de(&projeto), 1);
    assert_eq!(cena.servidor.downloads.entregues(&bruno), 1);
    assert!(
        cena.pasta.path().join("cache").join(&bruno).is_file(),
        "a foto no cache dos anexos"
    );
}

#[test]
fn a_linha_reaproveitada_nao_fica_com_a_foto_de_outra_conversa() {
    let cena = cenario();
    let bruno = cena.imagem("bruno", [200, 40, 40]);
    cena.servidor.por_o_avatar(DIRETA, &bruno);
    let (mut app, _nucleo) = cena.entrar(None);
    let ui = &mut app.ui;
    assert!(esperar(ui, |ui| com_foto(ui, "Bruno Lima")), "a foto da direta");
    // A direta é a fixada: a primeira linha.
    assert_eq!(titulos(ui).first().map(String::as_str), Some("Bruno Lima"));

    // A busca põe a "Casa" na primeira linha (a cópia da lista reaproveitada): sem a foto do
    // Bruno, com o emoji.
    pesquisar(ui, "Casa");
    assert!(esperar(ui, |ui| titulos(ui) == ["Casa"]), "a busca: {:?}", titulos(ui));
    assert_eq!(avatar_na_linha(ui, 0), Some((false, "🏠".to_string())));

    // O "Projeto", sem imagem e sem emoji: a inicial.
    pesquisar(ui, "Projeto");
    assert!(
        esperar(ui, |ui| titulos(ui) == ["Projeto"]),
        "a busca: {:?}",
        titulos(ui)
    );
    assert_eq!(avatar_na_linha(ui, 0), Some((false, "P".to_string())));

    // De volta, a foto vem da memória, sem outro pedido.
    pesquisar(ui, "");
    assert!(esperar(ui, |ui| com_foto(ui, "Bruno Lima")), "a foto de volta");
    deixar_andar(ui);
    assert_eq!(cena.servidor.pedidos_de(&bruno), 1, "sem outro pedido");
}

#[test]
fn a_foto_que_nao_baixa_deixa_a_inicial_e_o_identificador_invalido_nao_pede_nada() {
    let cena = cenario();
    // Um identificador válido que o armazenamento não tem (o 404 do anexo).
    let sumida = "0".repeat(64);
    cena.servidor.por_o_avatar(DIRETA, &sumida);
    // O nome do objeto que não é identificador não vira caminho nem pedido.
    cena.servidor.por_o_avatar(GRUPO, "..%2F..%2Fsegredo");
    let (mut app, _nucleo) = cena.entrar(None);
    let ui = &mut app.ui;

    assert!(
        esperar(ui, |_| cena.servidor.pedidos_de(&sumida) == 1),
        "o pedido da foto"
    );
    deixar_andar(ui);
    assert_eq!(avatar_da_conversa(ui, "Bruno Lima"), Some((false, "B".to_string())));
    assert_eq!(avatar_da_conversa(ui, "Projeto"), Some((false, "P".to_string())));
    assert_eq!(
        cena.servidor.pedidos_de(&sumida),
        1,
        "a que falhou não é pedida de novo"
    );
    assert_eq!(cena.servidor.pedidos(), 1, "o identificador inválido não pede nada");
}

#[test]
fn o_cabecalho_do_chat_mostra_a_foto_da_direta_a_imagem_e_o_emoji_do_grupo() {
    let cena = cenario();
    let bruno = cena.imagem("bruno", [200, 40, 40]);
    let projeto = cena.imagem("projeto", [40, 40, 200]);
    cena.servidor.por_o_avatar(DIRETA, &bruno);
    cena.servidor.por_o_avatar(GRUPO, &projeto);
    let (mut app, nucleo) = cena.entrar(None);
    let ui = &mut app.ui;

    // CON-09: a foto da pessoa na direta.
    abrir_o_chat(ui, &nucleo, DIRETA, "Bruno Lima");
    assert!(
        esperar(ui, |ui| avatar_do_cabecalho(ui).is_some_and(|(foto, _)| foto)),
        "a foto no cabeçalho da direta: {:?}",
        avatar_do_cabecalho(ui)
    );

    // CON-15: a imagem do grupo.
    abrir_o_chat(ui, &nucleo, GRUPO, "Projeto");
    assert!(
        esperar(ui, |ui| avatar_do_cabecalho(ui).is_some_and(|(foto, _)| foto)),
        "a imagem no cabeçalho do grupo: {:?}",
        avatar_do_cabecalho(ui)
    );

    // CON-15: o emoji do grupo sem imagem, sem a foto da conversa de antes.
    abrir_o_chat(ui, &nucleo, CASA, "Casa");
    deixar_andar(ui);
    assert_eq!(avatar_do_cabecalho(ui), Some((false, "🏠".to_string())));

    // De volta à direta, a foto da memória.
    abrir_o_chat(ui, &nucleo, DIRETA, "Bruno Lima");
    assert!(
        esperar(ui, |ui| avatar_do_cabecalho(ui).is_some_and(|(foto, _)| foto)),
        "a foto de volta no cabeçalho"
    );
    deixar_andar(ui);
    assert_eq!(
        cena.servidor.pedidos_de(&bruno),
        1,
        "a lista e o cabeçalho, um pedido só"
    );
    assert_eq!(cena.servidor.pedidos_de(&projeto), 1);
}

#[test]
fn a_minha_foto_vai_para_o_avatar_da_barra() {
    let cena = cenario();
    let minha = cena.imagem("ana", [40, 160, 40]);
    let (mut app, _nucleo) = cena.entrar(Some(&minha));
    let ui = &mut app.ui;
    assert!(esperar(ui, minha_foto_na_barra), "a minha foto na barra");
    assert_eq!(cena.servidor.pedidos_de(&minha), 1);
}

#[test]
fn sem_a_minha_foto_a_barra_fica_com_a_inicial() {
    let cena = cenario();
    let (mut app, _nucleo) = cena.entrar(None);
    let ui = &mut app.ui;
    deixar_andar(ui);
    assert!(!minha_foto_na_barra(ui), "sem foto, a inicial");
    assert_eq!(cena.servidor.pedidos(), 0, "nada a baixar");
}
