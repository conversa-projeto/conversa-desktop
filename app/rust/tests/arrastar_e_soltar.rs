//! Teste da 4.14 (`TODO.md`, FC-410, GER-04, DSK-17; W `composables/useDragAndDrop.ts`, a camada
//! e o `handleFilesDropped` do `App.vue`): arrastar arquivos do sistema sobre a conversa, no chat
//! sem janela de verdade, com o banco em memória e o servidor, o armazenamento e o socket falsos
//! (nada sai da máquina; os arquivos ficam numa pasta temporária). O arrasto é o que a plataforma
//! do Aylis faz com os eventos do winit: um `files_hover` por arquivo que passa por cima e, ao
//! soltar, um `files_hover(None)` e um `drop_files` por arquivo.
//!
//! - arquivos passando por cima da conversa mostram a camada "Solte para enviar o arquivo" sobre
//!   o chat, sem a frase antiga da prévia; saindo, ela some;
//! - soltos, os três vão para a faixa do campo na ordem em que chegaram, e nada é enviado; o mesmo
//!   arquivo, tirado da faixa e solto de novo, volta;
//! - soltos fora da conversa (a posição velha do mouse, IR-55), também entram, sem a camada;
//! - sem conversa aberta, ou em outra seção, soltar não faz nada.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, PointF, RectF, Ui};
use conversa::generated::{FrmChatComponents, FrmPrincipal, FrmSoltarArquivos, Label};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::soltar;
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::mostrar_secao;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoEnvio, ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{AnexosFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-de-arrastar-e-soltar";
/// A direta com o Bruno (8), da *fixture* `conversas-casos.json`.
const DIRETA: i64 = 42;
/// A Ana, dona da sessão.
const EU: i64 = 7;
/// O texto da camada (o do web, sem a frase antiga da prévia).
const SOLTE: &str = "Solte para enviar o arquivo";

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

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com a mensagem do Bruno, os
/// anexos e o armazenamento ([`AnexosFalsos`]) e o `PUT /mensagem`, que aceita (e que o teste
/// confere que ninguém chamou).
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let anexos = AnexosFalsos::novo(&http);
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"}
    ]"#;
    let mensagens = serde_json::json!([{
        "id": 1,
        "remetente_id": 8,
        "remetente": "Bruno",
        "conversa_id": DIRETA,
        "inserida": "2026-11-14T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9001, "ordem": 1, "tipo": 1, "conteudo": "Oi, Ana!"}],
    }])
    .to_string();
    http.despachar(move |r| {
        if let Some(resposta) = anexos.responder(r) {
            return Some(resposta);
        }
        match (r.metodo.as_str(), r.caminho()) {
            ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
                200,
                &format!(
                    r#"{{"id":500,"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-14T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                ),
            )),
            ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                Some(RespostaFalsa::json(200, &mensagens))
            }
            ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
            ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
            _ => sincronizacao_vazia(r),
        }
    });
    http
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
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
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            envio: ConfigDoEnvio {
                primeira_espera: Duration::from_secs(3600),
                espera_maxima: Duration::from_secs(3600),
            },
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
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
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

/// A janela principal aberta, sem conversa.
fn abrir_a_janela(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    ui.update_layout();
    principal
}

/// O chat da direta aberto, com a mensagem do Bruno à mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 1),
        "a mensagem do Bruno"
    );
    c
}

/// Uma foto (o ícone do app), um PDF e um texto na `pasta`.
fn tres_arquivos(pasta: &Path) -> [PathBuf; 3] {
    let foto = pasta.join("foto da equipe.png");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/images/icone.png"),
        &foto,
    )
    .expect("a foto do teste");
    let pdf = pasta.join("contrato.pdf");
    let mut bytes = b"%PDF-1.7\n".to_vec();
    bytes.resize(3 * 1024 + 512, b'x');
    std::fs::write(&pdf, bytes).expect("o PDF do teste");
    let notas = pasta.join("notas; da reunião.txt");
    std::fs::write(&notas, "a pauta").expect("o texto do teste");
    [foto, pdf, notas]
}

fn texto(caminho: &Path) -> String {
    caminho.display().to_string()
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

fn meio(r: RectF) -> PointF {
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// Os arquivos `caminhos` passando por cima da janela, no ponto `ponto`, como a plataforma faz:
/// um evento por arquivo, cada um com a lista dos que já chegaram.
fn passar_por_cima(ui: &mut Ui, janela: ComponentId, ponto: PointF, caminhos: &[&Path]) {
    for n in 1..=caminhos.len() {
        let ate_aqui = caminhos[..n].iter().map(|c| texto(c)).collect();
        ui.files_hover(janela, ponto, Some(ate_aqui));
    }
}

/// Os `caminhos` soltos no `ponto`, como a plataforma faz: para cada um, o fim da passagem e o
/// arquivo solto. Devolve quantos algum controle aceitou.
fn soltar_os(ui: &mut Ui, janela: ComponentId, ponto: PointF, caminhos: &[&Path]) -> usize {
    caminhos
        .iter()
        .filter(|caminho| {
            ui.files_hover(janela, ponto, None);
            ui.drop_files(janela, ponto, vec![texto(caminho)])
        })
        .count()
}

fn nomes_na_faixa(ui: &Ui, c: &FrmChatComponents) -> Vec<String> {
    if !c.lytAnexosDoCampo.visible(ui) {
        return Vec::new();
    }
    let lista = c.lstAnexosDoCampo.id;
    let quantos = usize::try_from(c.lstAnexosDoCampo.item_count(ui)).unwrap_or(0);
    (0..quantos)
        .filter_map(|i| {
            let id = VirtualList::part(ui, lista, i, c.lblNomeAnexo.id)?;
            Some(Label { id }.text(ui))
        })
        .collect()
}

/// A camada de soltar, criada com a primeira conversa aberta.
fn camada(ui: &Ui, principal: &conversa::generated::FrmPrincipalComponents) -> Option<ComponentId> {
    ui.children(principal.zonConversa.id)
        .iter()
        .copied()
        .find(|&form| FrmSoltarArquivos::components_of(ui, form).is_some())
}

/// Os textos das etiquetas dentro de `id`, na ordem da árvore.
fn textos(ui: &Ui, id: ComponentId) -> Vec<String> {
    let mut saida = Vec::new();
    for &filho in ui.children(id) {
        if ui.class_name(filho) == Some("Label") {
            saida.push(Label { id: filho }.text(ui));
        }
        saida.extend(textos(ui, filho));
    }
    saida
}

/// Dá tempo a uma tarefa do runtime que não devia fazer nada: nada mudou depois dela.
fn um_tempo(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(300) {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(10));
    }
    ui.update_layout();
}

#[test]
fn soltar_tres_arquivos_sobre_a_conversa_mostra_a_camada_e_os_poe_na_faixa_na_ordem_sem_enviar() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let c = abrir_o_chat(ui, &nucleo);
    let p = FrmPrincipal::components(ui).expect("a janela principal");
    let [foto, pdf, notas] = tres_arquivos(pasta.path());
    let tres: [&Path; 3] = [&foto, &pdf, &notas];

    // O chat dentro da zona, por baixo da camada escondida; a zona no lugar do chat.
    assert!(p.zonConversa.visible(ui) && !p.estConversa.visible(ui));
    assert_eq!(ui.parent(c.form.id), Some(p.zonConversa.id), "o chat dentro da zona");
    let camada_id = camada(ui, &p).expect("a camada na zona");
    assert_eq!(
        ui.children(p.zonConversa.id).last(),
        Some(&camada_id),
        "a camada por cima do chat"
    );
    assert!(!soltar::camada_a_mostra(ui));
    assert_eq!(lugar(ui, c.form.id), lugar(ui, p.zonConversa.id), "o chat ocupa a zona");

    // Passando por cima das mensagens: a camada cobre o chat, com o cartão no meio e o texto do
    // web, sem a frase da prévia.
    let ponto = meio(lugar(ui, c.lstMensagens.id));
    passar_por_cima(ui, janela, ponto, &tres);
    ui.update_layout();
    assert!(soltar::camada_a_mostra(ui), "a camada aparece");
    let s = FrmSoltarArquivos::components_of(ui, camada_id).expect("os componentes da camada");
    assert_eq!(lugar(ui, camada_id), lugar(ui, c.form.id), "a camada cobre o chat");
    assert_eq!(s.lblSoltar.text(ui), SOLTE);
    assert_eq!(s.icoSoltar.icon(ui), "heroicons:nuvem-enviar");
    let (cartao, chat) = (lugar(ui, s.pnlCartaoSoltar.id), lugar(ui, c.form.id));
    assert!(
        (meio(cartao).x - meio(chat).x).abs() < 1.0 && (meio(cartao).y - meio(chat).y).abs() < 1.0,
        "o cartão no meio: {cartao:?} em {chat:?}"
    );
    assert_eq!(textos(ui, camada_id), [SOLTE], "só o texto da camada");

    // Saíram sem soltar: a camada some, e nada entra.
    ui.files_hover(janela, ponto, None);
    assert!(!soltar::camada_a_mostra(ui), "a camada some");
    um_tempo(ui);
    assert!(nomes_na_faixa(ui, &c).is_empty());

    // Soltos: a camada some no primeiro, e os três vão para a faixa na ordem, com o `;` do nome.
    passar_por_cima(ui, janela, ponto, &tres);
    assert!(soltar::camada_a_mostra(ui));
    assert_eq!(soltar_os(ui, janela, ponto, &tres), 3, "a zona aceita os três");
    assert!(!soltar::camada_a_mostra(ui), "a camada some ao soltar");
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c)
            == ["foto da equipe.png", "contrato.pdf", "notas; da reunião.txt"]),
        "os três na faixa, na ordem: {:?}",
        nomes_na_faixa(ui, &c)
    );
    // Nada foi enviado, nem subiu: o campo continua vazio, com o enviar à mostra.
    um_tempo(ui);
    assert!(servidor.recebidas_em("PUT", "/api/mensagem").is_empty(), "nada enviado");
    assert!(servidor.recebidas_em("PUT", "/api/anexo").is_empty(), "nada subiu");
    assert!(c.memMensagem.text(ui).is_empty());
    assert!(c.btnEnviar.visible(ui));

    // O PDF tirado da faixa e solto de novo volta, no fim (a zona esvazia a cada vez).
    let remover = VirtualList::part(ui, c.lstAnexosDoCampo.id, 1, c.btnRemoverAnexo.id).expect("o remover do PDF");
    assert!(ui.click(remover));
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c)
            == ["foto da equipe.png", "notas; da reunião.txt"]),
        "o PDF saiu: {:?}",
        nomes_na_faixa(ui, &c)
    );
    assert_eq!(soltar_os(ui, janela, ponto, &[&pdf]), 1);
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c)
            == ["foto da equipe.png", "notas; da reunião.txt", "contrato.pdf"]),
        "o PDF voltou no fim: {:?}",
        nomes_na_faixa(ui, &c)
    );
    assert!(servidor.recebidas_em("PUT", "/api/mensagem").is_empty(), "nada enviado");
}

#[test]
fn solto_fora_da_conversa_entra_sem_a_camada_e_sem_conversa_nada() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let p = FrmPrincipal::components(ui).expect("a janela principal");
    let [foto, pdf, _] = tres_arquivos(pasta.path());

    // Sem conversa aberta: a zona escondida, nada aparece e ninguém aceita o arquivo.
    assert!(!p.zonConversa.visible(ui) && p.estConversa.visible(ui));
    let vazio = meio(lugar(ui, p.estConversa.id));
    passar_por_cima(ui, janela, vazio, &[&foto]);
    assert!(!soltar::camada_a_mostra(ui));
    assert_eq!(soltar_os(ui, janela, vazio, &[&foto]), 0, "sem conversa, nada");

    // Com a conversa aberta, o mouse parado na lista das conversas (a última posição que a
    // janela viu, IR-55): a camada não aparece, mas o arquivo solto entra.
    let c = abrir_o_chat(ui, &nucleo);
    let na_lista = meio(lugar(ui, p.pnlLista.id));
    passar_por_cima(ui, janela, na_lista, &[&foto]);
    assert!(!soltar::camada_a_mostra(ui), "fora da conversa, sem a camada");
    assert_eq!(soltar_os(ui, janela, na_lista, &[&foto]), 1);
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c) == ["foto da equipe.png"]),
        "a foto na faixa: {:?}",
        nomes_na_faixa(ui, &c)
    );

    // Em outra seção, a conversa fica escondida, e soltar não faz nada.
    mostrar_secao(ui, Secao::Atividades);
    ui.update_layout();
    let ponto = meio(lugar(ui, p.tabSecoes.id));
    assert_eq!(soltar_os(ui, janela, ponto, &[&pdf]), 0, "em outra seção, nada");
    mostrar_secao(ui, Secao::Chat);
    um_tempo(ui);
    assert_eq!(nomes_na_faixa(ui, &c), ["foto da equipe.png"]);

    // A conversa fechada (o fim da sessão, a conversa que saiu da lista): a zona some de novo.
    chat::fechar(ui);
    ui.update_layout();
    assert!(!p.zonConversa.visible(ui) && p.estConversa.visible(ui));
    passar_por_cima(ui, janela, vazio, &[&pdf]);
    assert!(!soltar::camada_a_mostra(ui));
    assert_eq!(soltar_os(ui, janela, vazio, &[&pdf]), 0, "fechada, nada");
    um_tempo(ui);
    assert!(servidor.recebidas_em("PUT", "/api/mensagem").is_empty(), "nada enviado");
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto da camada de soltar sobre o chat, desenhada pelo renderizador da janela, fora da tela,
/// com os servidores falsos (para a comparação visual com o web, 👤). Não roda com os outros
/// testes: `cargo test -p conversa --test arrastar_e_soltar foto -- --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn foto_da_camada_de_soltar() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let janela = abrir_a_janela(&mut h.ui);
    let c = abrir_o_chat(&mut h.ui, &nucleo);
    let [foto, pdf, notas] = tres_arquivos(pasta.path());
    let ponto = meio(lugar(&h.ui, c.lstMensagens.id));
    passar_por_cima(&mut h.ui, janela, ponto, &[&foto, &pdf, &notas]);
    assert!(soltar::camada_a_mostra(&h.ui));
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("soltar-arquivos.png"), png).expect("a foto gravada");
}
