//! Teste da 2.14 (`TODO.md`, FC-212, CON-08; ≈ W `tests/unit/modais.test.ts`, o painel do grupo):
//! o painel "Dados do grupo", sem janela de verdade, com o banco em memória, o servidor falso e o
//! socket falso do `conversa-testes` (nada sai da máquina).
//!
//! - o "Dados do grupo" só aparece no menu do grupo, e abre o painel à direita, com o nome no
//!   campo e os participantes pelo nome, "(você)" no meu; o X fecha;
//! - "Renomear" só vale com o nome mudado; o Enter renomeia, manda o nome sem os espaços, e a lista
//!   mostra o nome novo; o 403 mostra a mensagem do servidor;
//! - "Adicionar pessoas" mostra os contatos de fora, com a busca sem acento; o clique e o Espaço
//!   põem a pessoa, que aparece entre os participantes; sem ninguém de fora, "Todos os contatos já
//!   estão no grupo";
//! - o WS 40 do grupo traz os participantes de novo (o de outra conversa, não), também quando só
//!   muda quem está, com a mesma quantidade;
//! - "Sair do grupo" pede confirmação; o "Cancelar" não manda nada, e o "Sair do grupo" tira o
//!   **meu vínculo** (o id da linha, e não o meu id): o painel fecha, e o grupo sai da lista;
//! - "Remover" (S15) só aparece para quem criou o grupo, nos outros: pede confirmação, tira o
//!   vínculo da pessoa, mostra "Participante removido com sucesso." e os participantes de novo; a
//!   recusa do servidor mostra o motivo dele; um por vez, com "Removendo..." na linha;
//! - o grupo que sai da lista por outro caminho (a saída pelo celular, que chega pelo WS 40) também
//!   fecha o painel;
//! - a primeira carga que falha mostra o erro com o "Tentar de novo";
//! - o fim da sessão fecha o painel;
//! - a imagem do grupo (2.23 com a 4.2): o "Imagem" abre o diálogo do sistema (um serviço falso)
//!   só com as imagens que o Conversa lê; a escolhida sobe como `avatar.jpg`, concluída, e vai no
//!   `PATCH /conversa` (sem o emoji), com "Salvando..." e os botões travados; o avatar mostra a
//!   que subiu, e o emoji depois a tira. A que não se lê mostra o motivo, sem nada ir ao servidor;
//! - a imagem do grupo pelo `avatar_url` (4.7): baixada pelo identificador do fim dele (o
//!   `GET /anexo` e o armazenamento falsos), no cache, e do cache no painel aberto de novo; a que
//!   chega depois do emoji não volta; o `avatar_url` sem o identificador válido não pede nada.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, PointF, PointerButton, PointerEvent, Ui};
use conversa::componentes::avatar::AvatarConversa;
use conversa::componentes::dialogos;
use conversa::generated::ButtonStyle;
use conversa::generated::{
    Button, FrmConfirmacao, FrmConversas, FrmConversasComponents, FrmDadosDoGrupoComponents, FrmEstado,
    FrmEstadoComponents, FrmPrincipal, Label, Panel,
};
use conversa::telas::dados_do_grupo::ligacao;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    AnexosFalsos, ConexaoFalsa, DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures,
    sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-dos-dados-do-grupo";
/// O grupo "Projeto" da *fixture*.
const GRUPO: i64 = 44;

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

/// Os contatos do servidor: a própria conta (7) e três pessoas, uma com acento no nome.
const CONTATOS: &str = r#"[
    {"id":7,"nome":"Ana Souza","login":"ana.souza","email":"ana@exemplo.test"},
    {"id":8,"nome":"Bruno Lima","login":"bruno"},
    {"id":9,"nome":"Conceição Dias","login":"conceicao"},
    {"id":10,"nome":"Carla Ávila","login":"carla","email":"carla@projeto.test"}
]"#;

/// Um membro como o `GET /conversa/usuarios` manda: o `id` é o do vínculo (300 + o usuário).
fn membro(usuario_id: i64, nome: &str) -> serde_json::Value {
    serde_json::json!({"id": 300 + usuario_id, "usuario_id": usuario_id, "nome": nome, "avatar_url": null})
}

/// O servidor falso:
/// - a lista da *fixture*, com o nome do grupo que o `PATCH` muda e sem o grupo depois que eu
///   saio;
/// - os membros do grupo (o Bruno antes de mim: o servidor manda sem ordem), que o `PUT` aumenta;
/// - o `DELETE` do meu vínculo (307), a saída; o de outro, só com o `criador` sendo eu (7), como o
///   servidor depois da S15, que o tira dos membros; senão, o 403 com o motivo do servidor.
///
/// Com `recusar`, o `PATCH` volta 403; com `lento`, ele demora; com `membros_fora`, os membros
/// voltam 500. O `criador` (ninguém, de começo) vai marcado nos membros; com `recusar_remocao`, o
/// `DELETE` de outro volta 403 mesmo comigo criador (a regra mudou no servidor). O `PATCH` muda o nome ou o emoji do grupo na lista (o que vier). O resto da
/// ressincronização do socket volta vazio.
struct Servidor {
    http: ServidorHttpFalso,
    /// Os anexos e o armazenamento (a imagem do grupo, 2.23).
    anexos: AnexosFalsos,
    /// O download da imagem do grupo (4.7).
    downloads: DownloadsFalsos,
    conversas: Arc<Mutex<serde_json::Value>>,
    membros: Arc<Mutex<Vec<serde_json::Value>>>,
    recusar: Arc<AtomicBool>,
    lento: Arc<AtomicBool>,
    membros_fora: Arc<AtomicBool>,
    criador: Arc<Mutex<Option<i64>>>,
    recusar_remocao: Arc<AtomicBool>,
}

/// O motivo do servidor para o `DELETE` do vínculo de outro sem ter criado o grupo (S15).
const SO_QUEM_CRIOU: &str = "Só quem criou o grupo remove outros participantes.";

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let fixture: serde_json::Value =
            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture das conversas");
        let conversas = Arc::new(Mutex::new(fixture));
        let membros = Arc::new(Mutex::new(vec![membro(8, "Bruno Lima"), membro(7, "Ana Souza")]));
        let recusar = Arc::new(AtomicBool::new(false));
        let lento = Arc::new(AtomicBool::new(false));
        let membros_fora = Arc::new(AtomicBool::new(false));
        let criador = Arc::new(Mutex::new(None::<i64>));
        let recusar_remocao = Arc::new(AtomicBool::new(false));
        let anexos = AnexosFalsos::novo(&http);
        let downloads = DownloadsFalsos::novo(&http);
        let armazenamento = http.url("/storage/conversa");
        http.despachar({
            let conversas = Arc::clone(&conversas);
            let membros = Arc::clone(&membros);
            let recusar = Arc::clone(&recusar);
            let lento = Arc::clone(&lento);
            let membros_fora = Arc::clone(&membros_fora);
            let criador = Arc::clone(&criador);
            let recusar_remocao = Arc::clone(&recusar_remocao);
            let anexos = anexos.clone();
            let downloads = downloads.clone();
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(
                    200,
                    &conversas.lock().expect("a lista").to_string(),
                )),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, CONTATOS)),
                ("GET", "/api/conversa/usuarios") if membros_fora.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#))
                }
                ("GET", "/api/conversa/usuarios") => {
                    let quem_criou = *criador.lock().expect("o criador");
                    let lista: Vec<serde_json::Value> = membros
                        .lock()
                        .expect("os membros")
                        .iter()
                        .cloned()
                        .map(|mut m| {
                            m["criador"] = (m["usuario_id"].as_i64() == quem_criou).into();
                            m
                        })
                        .collect();
                    Some(RespostaFalsa::json(200, &serde_json::Value::Array(lista).to_string()))
                }
                ("PATCH", "/api/conversa") if recusar.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(403, r#"{"error":"Acesso negado!"}"#))
                }
                ("PATCH", "/api/conversa") => {
                    let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                    let mut lista = conversas.lock().expect("a lista");
                    let mut descricao = serde_json::Value::Null;
                    if let Some(grupo) = lista
                        .as_array_mut()?
                        .iter_mut()
                        .find(|c| c["id"].as_i64() == Some(GRUPO))
                    {
                        for campo in ["descricao", "emoji"] {
                            if let Some(valor) = corpo.get(campo) {
                                grupo[campo] = valor.clone();
                            }
                        }
                        // A imagem (2.23): o `avatar_url` assinado do anexo, como o servidor monta
                        // (o nome do objeto termina no identificador).
                        if let Some(anexo) = corpo.get("avatar_anexo_id") {
                            grupo["avatar_url"] = match anexo.as_i64().and_then(|id| anexos.identificador_do_id(id)) {
                                Some(identificador) => format!(
                                    "{armazenamento}/conversa/2026-11-14/{identificador}?X-Amz-Signature=leitura"
                                )
                                .into(),
                                None => serde_json::Value::Null,
                            };
                        }
                        descricao = grupo["descricao"].clone();
                    }
                    let resposta = RespostaFalsa::json(
                        200,
                        &serde_json::json!({"id": GRUPO, "descricao": descricao, "tipo": 2, "criado_por": 7})
                            .to_string(),
                    );
                    Some(if lento.load(Ordering::SeqCst) {
                        resposta.com_atraso(Duration::from_millis(600))
                    } else {
                        resposta
                    })
                }
                ("PUT", "/api/conversa/usuario") => {
                    let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                    let usuario = corpo["usuario_id"].as_i64()?;
                    let nome = match usuario {
                        9 => "Conceição Dias",
                        10 => "Carla Ávila",
                        _ => "?",
                    };
                    membros.lock().expect("os membros").push(membro(usuario, nome));
                    Some(RespostaFalsa::json(
                        200,
                        &format!(
                            r#"{{"id":{},"conversa_id":{GRUPO},"usuario_id":{usuario}}}"#,
                            300 + usuario
                        ),
                    ))
                }
                ("DELETE", "/api/conversa/usuario") if r.parametro("id").as_deref() == Some("307") => {
                    if let Some(lista) = conversas.lock().expect("a lista").as_array_mut() {
                        lista.retain(|c| c["id"].as_i64() != Some(GRUPO));
                    }
                    Some(RespostaFalsa::json(
                        200,
                        &format!(r#"{{"id":307,"conversa_id":{GRUPO},"usuario_id":7}}"#),
                    ))
                }
                ("DELETE", "/api/conversa/usuario")
                    if *criador.lock().expect("o criador") == Some(7) && !recusar_remocao.load(Ordering::SeqCst) =>
                {
                    let vinculo: i64 = r.parametro("id")?.parse().ok()?;
                    let mut lista = membros.lock().expect("os membros");
                    let usuario = lista.iter().find(|m| m["id"].as_i64() == Some(vinculo))?["usuario_id"].as_i64()?;
                    lista.retain(|m| m["id"].as_i64() != Some(vinculo));
                    let resposta = RespostaFalsa::json(
                        200,
                        &format!(r#"{{"id":{vinculo},"conversa_id":{GRUPO},"usuario_id":{usuario}}}"#),
                    );
                    Some(if lento.load(Ordering::SeqCst) {
                        resposta.com_atraso(Duration::from_millis(1500))
                    } else {
                        resposta
                    })
                }
                ("DELETE", "/api/conversa/usuario") => Some(RespostaFalsa::json(
                    403,
                    &serde_json::json!({ "error": SO_QUEM_CRIOU }).to_string(),
                )),
                _ => downloads
                    .responder(r)
                    .or_else(|| anexos.responder(r))
                    .or_else(|| sincronizacao_vazia(r)),
            }
        });
        Self {
            http,
            anexos,
            downloads,
            conversas,
            membros,
            recusar,
            lento,
            membros_fora,
            criador,
            recusar_remocao,
        }
    }

    /// Os pedidos que mudam algo no grupo, na ordem (sem o login): `PATCH /api/conversa {..}`,
    /// `DELETE ...?id=307`.
    fn mudancas(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .filter(|r| r.metodo != "GET" && r.caminho() != "/api/login")
            .map(|r| {
                let alvo = match r.consulta_crua() {
                    Some(consulta) => format!("{}?{consulta}", r.caminho()),
                    None => r.caminho().to_owned(),
                };
                match r.corpo_texto() {
                    Some(corpo) if !corpo.is_empty() => format!("{} {alvo} {corpo}", r.metodo),
                    _ => format!("{} {alvo}", r.metodo),
                }
            })
            .collect()
    }

    fn leituras_dos_membros(&self) -> usize {
        self.http.recebidas_em("GET", "/api/conversa/usuarios").len()
    }

    /// Os pedidos de download (`GET /api/anexo`) do `identificador`.
    fn pedidos_de(&self, identificador: &str) -> usize {
        self.http
            .recebidas_em("GET", "/api/anexo")
            .iter()
            .filter(|r| r.parametro("identificador").as_deref() == Some(identificador))
            .count()
    }
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor e o socket
/// falsos, a sessão aberta (a Ana, da *fixture* do login) e os contatos já no banco.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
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
    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    let contatos = nucleo.contatos().expect("com o banco, os contatos").clone();
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
        assert!(contatos.atualizar().await, "o GET /usuario/contatos");
    });
    nucleo
}

/// A conexão do socket da sessão, depois do login dela.
fn conexao(rt: &tokio::runtime::Runtime, socket: &SocketFalso) -> ConexaoFalsa {
    rt.block_on(async {
        let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
            .await
            .expect("o socket abre");
        let login = conexao.texto().await;
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        conexao
    })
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

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

/// A lista embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// Um componente da linha `indice` da lista, pelo nome.
fn na_linha(ui: &Ui, indice: usize, nome: &str) -> Option<ComponentId> {
    let c = lista(ui)?;
    let row = VirtualList::item(ui, c.lstConversas.id, indice)?;
    ui.find_in(row, nome)
}

/// Os títulos das conversas e os cabeçalhos das seções à vista na lista.
fn conversas(ui: &Ui) -> Vec<String> {
    let Some(c) = lista(ui) else {
        return Vec::new();
    };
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
            Some(
                Label {
                    id: na_linha(ui, i, "lblTitulo")?,
                }
                .text(ui),
            )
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
fn itens_do_menu(ui: &Ui) -> Vec<&'static str> {
    let c = lista(ui).expect("a lista");
    [
        (c.mniFixar, "Fixar"),
        (c.mniDesafixar, "Desafixar"),
        (c.mniArquivar, "Arquivar"),
        (c.mniDesarquivar, "Desarquivar"),
        (c.mniDadosDoGrupo, "Dados do grupo"),
    ]
    .into_iter()
    .filter(|(item, _)| item.visible(ui))
    .map(|(_, texto)| texto)
    .collect()
}

/// Escolhe, pelo teclado, o item `texto` do menu aberto (os escondidos não contam).
fn escolher(ui: &mut Ui, form: ComponentId, texto: &str) {
    let itens = itens_do_menu(ui);
    let posicao = itens
        .iter()
        .position(|&t| t == texto)
        .unwrap_or_else(|| panic!("o menu não tem {texto}: {itens:?}"));
    for _ in 0..=posicao {
        tecla(ui, form, Key::Down);
    }
    tecla(ui, form, Key::Enter);
}

/// O painel aberto, se houver.
fn painel(ui: &Ui) -> Option<FrmDadosDoGrupoComponents> {
    ligacao::aberto(ui).map(|(c, _)| c)
}

/// O "Dados do grupo" do menu do "Projeto" (a linha 1), e o painel que abriu.
fn abrir_o_painel(ui: &mut Ui, principal: ComponentId) -> FrmDadosDoGrupoComponents {
    clique_direito(ui, principal, 1);
    escolher(ui, principal, "Dados do grupo");
    assert!(esperar(ui, |ui| painel(ui).is_some()), "o painel abre");
    painel(ui).expect("o painel")
}

/// Os participantes à vista, na ordem.
fn participantes(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> Vec<String> {
    if !p.lstMembros.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, p.lstMembros.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, p.lstMembros.id, i)?;
            Some(
                Label {
                    id: ui.find_in(row, "lblParticipante")?,
                }
                .text(ui),
            )
        })
        .collect()
}

/// Os contatos do "Adicionar pessoas" à vista, com " (adicionando)" no que está entrando.
fn candidatos(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> Vec<String> {
    if !p.pnlAdicionar.visible(ui) || !p.lstCandidatos.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, p.lstCandidatos.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, p.lstCandidatos.id, i)?;
            let nome = Label {
                id: ui.find_in(row, "lblCandidato")?,
            }
            .text(ui);
            let entrando = Label {
                id: ui.find_in(row, "lblAdicionando")?,
            }
            .visible(ui);
            Some(if entrando {
                format!("{nome} (adicionando)")
            } else {
                nome
            })
        })
        .collect()
}

/// O painel da linha do contato `nome` (que recebe o clique e as teclas).
fn linha_do_candidato(ui: &Ui, p: &FrmDadosDoGrupoComponents, nome: &str) -> ComponentId {
    VirtualList::visible(ui, p.lstCandidatos.id)
        .into_iter()
        .find_map(|i| {
            let row = VirtualList::item(ui, p.lstCandidatos.id, i)?;
            let lbl = Label {
                id: ui.find_in(row, "lblCandidato")?,
            };
            (lbl.text(ui) == nome).then(|| ui.find_in(row, "pnlCandidato"))?
        })
        .unwrap_or_else(|| panic!("a linha de {nome}: {:?}", candidatos(ui, p)))
}

/// Como a pessoa digitando: o texto muda e o `on_change` dispara.
fn digitar(ui: &mut Ui, campo: conversa::generated::Edit, texto: &str) {
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
}

/// A mensagem no fim do painel: `ok: ...`, `erro: ...` ou vazia.
fn mensagem(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> String {
    if p.pnlSucesso.visible(ui) {
        format!("ok: {}", p.lblSucesso.text(ui))
    } else if p.pnlErro.visible(ui) {
        format!("erro: {}", p.lblErro.text(ui))
    } else {
        String::new()
    }
}

/// O emoji do avatar do grupo, no alto do painel ("" sem emoji).
fn emoji_no_painel(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> String {
    ui.find_in(p.lytAvatarDoGrupo.id, "avtGrupo")
        .and_then(|id| ui.get::<AvatarConversa>(id))
        .map(|a| a.emoji.clone())
        .unwrap_or_else(|| "?".into())
}

/// O emoji do avatar da linha `indice` da lista ("" sem emoji).
fn emoji_na_linha(ui: &Ui, indice: usize) -> String {
    na_linha(ui, indice, "avtConversa")
        .and_then(|id| ui.get::<AvatarConversa>(id))
        .map(|a| a.emoji.clone())
        .unwrap_or_else(|| "?".into())
}

/// O painel de estado dos participantes, quando à mostra.
fn estado_dos_membros(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> Option<FrmEstadoComponents> {
    if !p.pnlEstadoMembros.visible(ui) {
        return None;
    }
    ui.children(p.pnlEstadoMembros.id)
        .iter()
        .find_map(|&form| FrmEstado::components_of(ui, form))
}

const SEM_TERMO: [&str; 3] = ["Bruno Lima", "Projeto", "[Arquivadas (1)]"];
const NO_COMECO: [&str; 2] = ["Ana Souza (você)", "Bruno Lima"];

#[test]
fn abre_pelo_menu_do_grupo_renomeia_e_o_x_fecha() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(
        esperar(ui, |ui| conversas(ui) == SEM_TERMO),
        "a lista: {:?}",
        conversas(ui)
    );

    // A direta não tem o "Dados do grupo".
    clique_direito(ui, principal, 0);
    assert_eq!(itens_do_menu(ui), ["Desafixar", "Arquivar"]);
    tecla(ui, principal, Key::Escape);

    // O grupo tem, e o painel abre com o nome no campo, o foco nele e o "Renomear" travado.
    let p = abrir_o_painel(ui, principal);
    assert_eq!(p.lblTitulo.text(ui), "Dados do grupo");
    assert_eq!(p.btnFechar.hint(ui), "Fechar");
    assert_eq!(p.edtNome.text(ui), "Projeto");
    assert_eq!(p.edtNome.placeholder(ui), "Nome do grupo");
    assert_eq!(ui.focused(principal), Some(p.edtNome.id));
    assert!(!p.btnRenomear.enabled(ui));
    // Os participantes pelo nome (o servidor manda o Bruno antes), com "(você)" no meu.
    assert!(
        esperar(ui, |ui| participantes(ui, &p) == NO_COMECO),
        "os participantes: {:?}",
        participantes(ui, &p)
    );
    assert_eq!(p.lblParticipantes.text(ui), "2 participantes");
    assert_eq!(ligacao::texto_de_participantes(1), "1 participante", "no singular");
    assert_eq!(p.btnAdicionar.text(ui), "Adicionar pessoas");
    assert!(p.btnSairDoGrupo.enabled(ui));
    assert_eq!(p.btnSairDoGrupo.text(ui), "Sair do grupo");

    // Só os espaços mudaram: nada a renomear. Outro nome: o Enter renomeia, sem os espaços.
    digitar(ui, p.edtNome, "  Projeto ");
    assert!(esperar(ui, |ui| !p.btnRenomear.enabled(ui)));
    digitar(ui, p.edtNome, "  Time  ");
    assert!(esperar(ui, |ui| p.btnRenomear.enabled(ui)), "o nome mudou");
    tecla(ui, principal, Key::Enter);
    assert!(
        esperar(ui, |ui| mensagem(ui, &p) == "ok: Grupo renomeado com sucesso."),
        "a mensagem: {}",
        mensagem(ui, &p)
    );
    assert_eq!(
        servidor.mudancas(),
        [format!(r#"PATCH /api/conversa {{"id":{GRUPO},"descricao":"Time"}}"#)]
    );
    assert_eq!(p.edtNome.text(ui), "Time", "o campo fica com o nome guardado");
    assert!(!p.btnRenomear.enabled(ui));
    let com_o_nome_novo = ["Bruno Lima", "Time", "[Arquivadas (1)]"];
    assert!(
        esperar(ui, |ui| conversas(ui) == com_o_nome_novo),
        "a lista: {:?}",
        conversas(ui)
    );

    // O 403: a mensagem do servidor no painel, e o nome fica no campo.
    servidor.recusar.store(true, Ordering::SeqCst);
    digitar(ui, p.edtNome, "Equipe");
    assert!(esperar(ui, |ui| p.btnRenomear.enabled(ui)));
    assert!(ui.click(p.btnRenomear.id));
    assert!(
        esperar(ui, |ui| mensagem(ui, &p) == "erro: Acesso negado!"),
        "a mensagem: {}",
        mensagem(ui, &p)
    );
    assert_eq!(p.edtNome.text(ui), "Equipe");
    assert!(p.btnRenomear.enabled(ui), "dá para tentar de novo");

    // O menu do mesmo grupo de novo: o mesmo painel, com o que estava no campo.
    let de_novo = abrir_o_painel(ui, principal);
    assert_eq!(de_novo.form.id, p.form.id, "o mesmo painel");
    assert_eq!(p.edtNome.text(ui), "Equipe");
    assert_eq!(ui.focused(principal), Some(p.edtNome.id));

    // O X fecha.
    assert!(ui.click(p.btnFechar.id));
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o painel fecha");
    assert!(!ui.contains(p.form.id));
}

#[test]
fn o_emoji_vai_na_hora_aparece_no_painel_e_na_lista_e_o_remover_tira() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| participantes(ui, &p) == NO_COMECO));

    // Sem imagem nem emoji: a inicial, o "Emoji" e nada de "Remover"; o seletor fechado.
    assert_eq!(p.btnEmoji.text(ui), "Emoji");
    assert_eq!(emoji_no_painel(ui, &p), "");
    assert!(!p.btnRemoverAvatar.visible(ui));
    assert!(!p.lblSalvandoAvatar.visible(ui));
    assert!(!p.pkrEmoji.visible(ui));

    // O "Emoji" abre o seletor, com o foco nele (as letras vão para a busca); o emoji em branco
    // não conta; de novo o "Emoji", fecha. Nada foi ao servidor.
    assert!(ui.click(p.btnEmoji.id));
    assert!(esperar(ui, |ui| p.pkrEmoji.visible(ui)), "o seletor abre");
    assert_eq!(ui.focused(principal), Some(p.pkrEmoji.id));
    ui.fire(p.pkrEmoji.id, "on_select", &EventArgs::Text("  ".into()));
    assert!(ui.click(p.btnEmoji.id));
    assert!(esperar(ui, |ui| !p.pkrEmoji.visible(ui)), "o seletor fecha");
    assert!(servidor.mudancas().is_empty());

    // Escolher manda na hora (um tira o outro: a imagem vai null), com "Salvando..." e os botões
    // travados até a resposta; o seletor fecha, e o emoji aparece no painel e na lista.
    servidor.lento.store(true, Ordering::SeqCst);
    assert!(ui.click(p.btnEmoji.id));
    assert!(esperar(ui, |ui| p.pkrEmoji.visible(ui)));
    ui.fire(p.pkrEmoji.id, "on_select", &EventArgs::Text("🏠".into()));
    assert!(esperar(ui, |ui| p.lblSalvandoAvatar.visible(ui)), "o salvando aparece");
    assert_eq!(p.lblSalvandoAvatar.text(ui), "Salvando...");
    assert!(!p.btnEmoji.enabled(ui));
    assert!(!p.pkrEmoji.visible(ui), "o seletor fechou");
    assert!(
        esperar(ui, |ui| emoji_no_painel(ui, &p) == "🏠"),
        "o emoji no painel: {}",
        emoji_no_painel(ui, &p)
    );
    assert!(esperar(ui, |ui| !p.lblSalvandoAvatar.visible(ui)));
    assert!(p.btnEmoji.enabled(ui));
    assert_eq!(
        ui.focused(principal),
        Some(p.btnEmoji.id),
        "destravado, o foco volta ao Emoji"
    );
    assert!(p.btnRemoverAvatar.visible(ui), "com o emoji, o Remover");
    assert_eq!(p.btnRemoverAvatar.text(ui), "Remover");
    assert!(esperar(ui, |ui| emoji_na_linha(ui, 1) == "🏠"), "o emoji na lista");
    assert_eq!(
        servidor.mudancas(),
        [format!(
            r#"PATCH /api/conversa {{"id":{GRUPO},"avatar_anexo_id":null,"emoji":"🏠"}}"#
        )]
    );
    assert_eq!(mensagem(ui, &p), "", "o web não mostra mensagem");
    servidor.lento.store(false, Ordering::SeqCst);

    // "Remover" tira os dois: volta a inicial, aqui e na lista, e o "Remover" some.
    assert!(ui.click(p.btnRemoverAvatar.id));
    assert!(
        esperar(ui, |ui| emoji_no_painel(ui, &p).is_empty()
            && !p.btnRemoverAvatar.visible(ui)),
        "o emoji sai"
    );
    assert!(esperar(ui, |ui| emoji_na_linha(ui, 1).is_empty()));
    assert_eq!(
        servidor.mudancas().get(1).map(String::as_str),
        Some(format!(r#"PATCH /api/conversa {{"id":{GRUPO},"avatar_anexo_id":null,"emoji":null}}"#).as_str())
    );

    // O 403: a mensagem do servidor, e o avatar fica como estava.
    servidor.recusar.store(true, Ordering::SeqCst);
    assert!(ui.click(p.btnEmoji.id));
    assert!(esperar(ui, |ui| p.pkrEmoji.visible(ui)));
    ui.fire(p.pkrEmoji.id, "on_select", &EventArgs::Text("🚀".into()));
    assert!(
        esperar(ui, |ui| mensagem(ui, &p) == "erro: Acesso negado!"),
        "a mensagem: {}",
        mensagem(ui, &p)
    );
    assert!(!p.lblSalvandoAvatar.visible(ui));
    assert!(p.btnEmoji.enabled(ui), "dá para tentar de novo");
    assert_eq!(emoji_no_painel(ui, &p), "");

    // De novo, já com a permissão: a mensagem antiga sai no pedido (ainda no "Salvando..."), e o
    // emoji vai.
    servidor.recusar.store(false, Ordering::SeqCst);
    servidor.lento.store(true, Ordering::SeqCst);
    assert!(ui.click(p.btnEmoji.id));
    assert!(esperar(ui, |ui| p.pkrEmoji.visible(ui)));
    ui.fire(p.pkrEmoji.id, "on_select", &EventArgs::Text("🚀".into()));
    assert!(esperar(ui, |ui| p.lblSalvandoAvatar.visible(ui)));
    assert_eq!(mensagem(ui, &p), "", "a mensagem antiga sai já no pedido");
    assert!(esperar(ui, |ui| emoji_no_painel(ui, &p) == "🚀"));
}

#[test]
fn adicionar_pessoas_poe_quem_esta_de_fora_e_o_ws_40_traz_quem_entrou_por_outro_lado() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| participantes(ui, &p) == NO_COMECO));

    // Os contatos de fora, com a busca e o foco nela.
    assert!(!p.pnlAdicionar.visible(ui));
    assert!(ui.click(p.btnAdicionar.id));
    ui.process_posted();
    assert!(p.pnlAdicionar.visible(ui));
    assert_eq!(ui.focused(principal), Some(p.edtBuscaContato.id));
    assert_eq!(p.edtBuscaContato.placeholder(ui), "Buscar contato...");
    let de_fora = ["Carla Ávila", "Conceição Dias"];
    assert!(
        esperar(ui, |ui| candidatos(ui, &p) == de_fora),
        "os de fora: {:?}",
        candidatos(ui, &p)
    );
    digitar(ui, p.edtBuscaContato, "CONCEICAO");
    assert!(esperar(ui, |ui| candidatos(ui, &p) == ["Conceição Dias"]));
    digitar(ui, p.edtBuscaContato, "zz");
    assert!(esperar(ui, |ui| p.lblSemCandidatos.visible(ui)));
    assert_eq!(p.lblSemCandidatos.text(ui), "Nenhum contato encontrado");
    digitar(ui, p.edtBuscaContato, "");
    assert!(esperar(ui, |ui| candidatos(ui, &p) == de_fora));

    // O clique põe a Carla (o segundo, com ela entrando, não manda outro): ela aparece entre os
    // participantes, a busca fica vazia, e a lista continua aberta.
    digitar(ui, p.edtBuscaContato, "carla");
    assert!(esperar(ui, |ui| candidatos(ui, &p) == ["Carla Ávila"]));
    let carla = linha_do_candidato(ui, &p, "Carla Ávila");
    ui.fire(carla, "on_click", &EventArgs::None);
    ui.fire(carla, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |ui| mensagem(ui, &p) == "ok: Participante adicionado com sucesso."),
        "a mensagem: {}",
        mensagem(ui, &p)
    );
    let com_a_carla = ["Ana Souza (você)", "Bruno Lima", "Carla Ávila"];
    assert!(
        esperar(ui, |ui| participantes(ui, &p) == com_a_carla),
        "os participantes: {:?}",
        participantes(ui, &p)
    );
    assert_eq!(p.lblParticipantes.text(ui), "3 participantes");
    assert!(esperar(ui, |ui| candidatos(ui, &p) == ["Conceição Dias"]));
    assert_eq!(p.edtBuscaContato.text(ui), "", "a busca fica vazia");
    assert!(p.pnlAdicionar.visible(ui));

    // O Espaço na linha da Conceição a põe também; sem ninguém de fora, o aviso.
    let conceicao = linha_do_candidato(ui, &p, "Conceição Dias");
    ui.set_focus(conceicao);
    tecla(ui, principal, Key::Space);
    assert!(
        esperar(ui, |ui| p.lblSemCandidatos.visible(ui)),
        "os de fora: {:?}",
        candidatos(ui, &p)
    );
    assert_eq!(p.lblSemCandidatos.text(ui), "Todos os contatos já estão no grupo");
    assert_eq!(
        servidor.mudancas(),
        [
            format!(r#"PUT /api/conversa/usuario {{"conversa_id":{GRUPO},"usuario_id":10}}"#),
            format!(r#"PUT /api/conversa/usuario {{"conversa_id":{GRUPO},"usuario_id":9}}"#),
        ]
    );
    assert!(esperar(ui, |ui| participantes(ui, &p).len() == 4));

    // Alguém pôs o Davi pelo outro lado: o WS 40 de outra conversa não traz nada; o do grupo traz.
    servidor
        .membros
        .lock()
        .expect("os membros")
        .push(membro(11, "Davi Rocha"));
    let leituras = servidor.leituras_dos_membros();
    conexao.enviar(r#"{"tipo":40,"conversa_id":42,"usuario_id":8}"#);
    deixar_andar(ui);
    assert_eq!(servidor.leituras_dos_membros(), leituras, "o 40 de outra conversa");
    conexao.enviar(&format!(r#"{{"tipo":40,"conversa_id":{GRUPO},"usuario_id":8}}"#));
    let todos = [
        "Ana Souza (você)",
        "Bruno Lima",
        "Carla Ávila",
        "Conceição Dias",
        "Davi Rocha",
    ];
    assert!(
        esperar(ui, |ui| participantes(ui, &p) == todos),
        "os participantes: {:?}",
        participantes(ui, &p)
    );
    assert_eq!(servidor.leituras_dos_membros(), leituras + 1);
    assert_eq!(p.lblParticipantes.text(ui), "5 participantes");

    // O Davi saiu e a Eva entrou pelo outro lado: a mesma quantidade, e a linha mostra a Eva.
    {
        let mut membros = servidor.membros.lock().expect("os membros");
        membros.retain(|m| m["usuario_id"] != 11);
        membros.push(membro(12, "Eva Prado"));
    }
    conexao.enviar(&format!(r#"{{"tipo":40,"conversa_id":{GRUPO},"usuario_id":8}}"#));
    let todos = [
        "Ana Souza (você)",
        "Bruno Lima",
        "Carla Ávila",
        "Conceição Dias",
        "Eva Prado",
    ];
    assert!(
        esperar(ui, |ui| participantes(ui, &p) == todos),
        "a troca com a mesma quantidade: {:?}",
        participantes(ui, &p)
    );
    assert_eq!(servidor.leituras_dos_membros(), leituras + 2);

    // A recarga que falha deixa a lista de antes, sem o erro.
    servidor.membros_fora.store(true, Ordering::SeqCst);
    conexao.enviar(&format!(r#"{{"tipo":40,"conversa_id":{GRUPO},"usuario_id":8}}"#));
    assert!(esperar(ui, |_| servidor.leituras_dos_membros() == leituras + 3));
    deixar_andar(ui);
    assert_eq!(participantes(ui, &p), todos);
    assert!(p.lstMembros.visible(ui));
}

#[test]
fn sair_do_grupo_pede_confirmacao_tira_o_meu_vinculo_e_o_painel_fecha() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| participantes(ui, &p) == NO_COMECO));

    // A confirmação, com o texto do Kotlin; o "Cancelar" não manda nada.
    assert!(ui.click(p.btnSairDoGrupo.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "a confirmação abre");
    let dialogo = dialogos::aberto(ui).expect("a confirmação");
    let d = FrmConfirmacao::components_of(ui, dialogo).expect("os componentes da confirmação");
    assert_eq!(d.lblTitulo.text(ui), "Sair do grupo");
    assert_eq!(
        d.lblMensagem.text(ui),
        "Você deixa de receber as mensagens deste grupo e só volta se alguém adicionar você de novo."
    );
    assert_eq!(d.btnConfirmar.text(ui), "Sair do grupo");
    assert_eq!(d.btnConfirmar.style(ui), ButtonStyle::Danger, "o botão vermelho");
    assert!(ui.click(d.btnCancelar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    deixar_andar(ui);
    assert!(servidor.mudancas().is_empty(), "{:?}", servidor.mudancas());
    assert!(painel(ui).is_some());

    // De novo, e o "Sair do grupo": o meu vínculo (307), e não o meu id (7).
    assert!(ui.click(p.btnSairDoGrupo.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()));
    let dialogo = dialogos::aberto(ui).expect("a confirmação");
    let d = FrmConfirmacao::components_of(ui, dialogo).expect("os componentes da confirmação");
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o painel fecha");
    assert_eq!(servidor.mudancas(), ["DELETE /api/conversa/usuario?id=307"]);
    let sem_o_grupo = ["Bruno Lima", "[Arquivadas (1)]"];
    assert!(
        esperar(ui, |ui| conversas(ui) == sem_o_grupo),
        "a lista: {:?}",
        conversas(ui)
    );
}

/// Os "Remover" à mostra nas linhas dos participantes: `nome (texto)`, com `travado` no que não
/// aceita o clique.
fn removiveis(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> Vec<String> {
    VirtualList::visible(ui, p.lstMembros.id)
        .into_iter()
        .filter_map(|i| {
            let row = VirtualList::item(ui, p.lstMembros.id, i)?;
            let botao = Button {
                id: ui.find_in(row, "btnRemoverParticipante")?,
            };
            if !botao.visible(ui) {
                return None;
            }
            let nome = Label {
                id: ui.find_in(row, "lblParticipante")?,
            }
            .text(ui);
            let travado = if botao.enabled(ui) { "" } else { ", travado" };
            Some(format!("{nome} ({}{travado})", botao.text(ui)))
        })
        .collect()
}

/// O "Remover" da linha do participante `nome`.
fn remover_de(ui: &Ui, p: &FrmDadosDoGrupoComponents, nome: &str) -> ComponentId {
    VirtualList::visible(ui, p.lstMembros.id)
        .into_iter()
        .find_map(|i| {
            let row = VirtualList::item(ui, p.lstMembros.id, i)?;
            let lbl = Label {
                id: ui.find_in(row, "lblParticipante")?,
            };
            (lbl.text(ui) == nome).then(|| ui.find_in(row, "btnRemoverParticipante"))?
        })
        .unwrap_or_else(|| panic!("o Remover de {nome}: {:?}", participantes(ui, p)))
}

#[test]
fn quem_criou_o_grupo_remove_outro_participante_com_confirmacao() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));

    // O Bruno criou o grupo: nenhum "Remover".
    *servidor.criador.lock().expect("o criador") = Some(8);
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| participantes(ui, &p) == NO_COMECO));
    deixar_andar(ui);
    assert!(removiveis(ui, &p).is_empty(), "{:?}", removiveis(ui, &p));

    // Eu criei (o WS 40 traz os participantes de novo): o "Remover" no Bruno, nunca no meu.
    *servidor.criador.lock().expect("o criador") = Some(7);
    conexao.enviar(&format!(r#"{{"tipo":40,"conversa_id":{GRUPO},"usuario_id":8}}"#));
    assert!(
        esperar(ui, |ui| removiveis(ui, &p) == ["Bruno Lima (Remover)"]),
        "{:?}",
        removiveis(ui, &p)
    );

    // A confirmação; o "Cancelar" não manda nada.
    ui.fire(remover_de(ui, &p, "Bruno Lima"), "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "a confirmação abre");
    let dialogo = dialogos::aberto(ui).expect("a confirmação");
    let d = FrmConfirmacao::components_of(ui, dialogo).expect("os componentes da confirmação");
    assert_eq!(d.lblTitulo.text(ui), "Remover participante");
    assert_eq!(
        d.lblMensagem.text(ui),
        "Bruno Lima deixa de receber as mensagens deste grupo e só volta se alguém adicionar de novo."
    );
    assert_eq!(d.btnConfirmar.text(ui), "Remover");
    assert_eq!(d.btnConfirmar.style(ui), ButtonStyle::Danger, "o botão vermelho");
    assert!(ui.click(d.btnCancelar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    deixar_andar(ui);
    assert!(servidor.mudancas().is_empty(), "{:?}", servidor.mudancas());

    // A regra mudou no servidor: a recusa mostra o motivo dele, e o Bruno fica.
    servidor.recusar_remocao.store(true, Ordering::SeqCst);
    ui.fire(remover_de(ui, &p, "Bruno Lima"), "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()));
    let dialogo = dialogos::aberto(ui).expect("a confirmação");
    let d = FrmConfirmacao::components_of(ui, dialogo).expect("os componentes da confirmação");
    assert!(ui.click(d.btnConfirmar.id));
    let recusa = format!("erro: {SO_QUEM_CRIOU}");
    assert!(
        esperar(ui, |ui| mensagem(ui, &p) == recusa),
        "a mensagem: {}",
        mensagem(ui, &p)
    );
    assert_eq!(participantes(ui, &p), NO_COMECO);
    assert_eq!(removiveis(ui, &p), ["Bruno Lima (Remover)"], "destrava");

    // Aceita: o vínculo do Bruno (308), e não o id dele (8); ele sai da lista, o painel fica.
    servidor.recusar_remocao.store(false, Ordering::SeqCst);
    ui.fire(remover_de(ui, &p, "Bruno Lima"), "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()));
    let dialogo = dialogos::aberto(ui).expect("a confirmação");
    let d = FrmConfirmacao::components_of(ui, dialogo).expect("os componentes da confirmação");
    assert!(ui.click(d.btnConfirmar.id));
    assert!(
        esperar(ui, |ui| mensagem(ui, &p) == "ok: Participante removido com sucesso."),
        "a mensagem: {}",
        mensagem(ui, &p)
    );
    assert!(
        esperar(ui, |ui| participantes(ui, &p) == ["Ana Souza (você)"]),
        "os participantes: {:?}",
        participantes(ui, &p)
    );
    assert_eq!(p.lblParticipantes.text(ui), "1 participante");
    assert_eq!(
        servidor.mudancas(),
        [
            "DELETE /api/conversa/usuario?id=308",
            "DELETE /api/conversa/usuario?id=308"
        ]
    );
    assert!(painel(ui).is_some(), "o painel continua");
    assert!(
        conversas(ui).contains(&"Projeto".to_owned()),
        "o grupo continua na minha lista"
    );
}

/// O "Removendo..." na linha que sai e os outros "Remover" travados, um por vez (o `DELETE`
/// demora, com o `lento`).
#[test]
fn remover_e_um_por_vez_com_removendo_na_linha() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor
        .membros
        .lock()
        .expect("os membros")
        .push(membro(10, "Carla Ávila"));
    *servidor.criador.lock().expect("o criador") = Some(7);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);
    let os_tres = ["Ana Souza (você)", "Bruno Lima", "Carla Ávila"];
    assert!(esperar(ui, |ui| participantes(ui, &p) == os_tres));
    assert_eq!(removiveis(ui, &p), ["Bruno Lima (Remover)", "Carla Ávila (Remover)"]);

    // O DELETE demora: enquanto vai, o Bruno "Removendo..." e a Carla travada; o "Remover" da
    // Carla confirmado no meio não manda outro pedido.
    servidor.lento.store(true, Ordering::SeqCst);
    for nome in ["Bruno Lima", "Carla Ávila"] {
        ui.fire(remover_de(ui, &p, nome), "on_click", &EventArgs::None);
        assert!(
            esperar(ui, |ui| dialogos::aberto(ui).is_some()),
            "a confirmação de {nome}"
        );
        let dialogo = dialogos::aberto(ui).expect("a confirmação");
        let d = FrmConfirmacao::components_of(ui, dialogo).expect("os componentes da confirmação");
        assert!(ui.click(d.btnConfirmar.id));
        assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
        assert!(
            esperar(ui, |ui| removiveis(ui, &p)
                == ["Bruno Lima (Removendo..., travado)", "Carla Ávila (Remover, travado)"]),
            "{:?}",
            removiveis(ui, &p)
        );
    }
    assert!(
        esperar(ui, |ui| participantes(ui, &p) == ["Ana Souza (você)", "Carla Ávila"]),
        "{:?}",
        participantes(ui, &p)
    );
    assert_eq!(removiveis(ui, &p), ["Carla Ávila (Remover)"]);
    assert_eq!(servidor.mudancas(), ["DELETE /api/conversa/usuario?id=308"]);
}

#[test]
fn o_grupo_que_sai_da_lista_por_outro_caminho_fecha_o_painel() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| participantes(ui, &p) == NO_COMECO));

    // Saí pelo celular: o servidor já não tem o grupo, e o WS 40 recarrega a lista.
    if let Some(lista) = servidor.conversas.lock().expect("a lista").as_array_mut() {
        lista.retain(|c| c["id"].as_i64() != Some(GRUPO));
    }
    conexao.enviar(&format!(r#"{{"tipo":40,"conversa_id":{GRUPO},"usuario_id":7}}"#));
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o painel fecha");
    assert!(!ui.contains(p.form.id));
    assert!(esperar(ui, |ui| conversas(ui) == ["Bruno Lima", "[Arquivadas (1)]"]));
    assert!(
        servidor.mudancas().is_empty(),
        "nada sai daqui: {:?}",
        servidor.mudancas()
    );
}

#[test]
fn a_primeira_carga_que_falha_tem_o_tentar_de_novo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.membros_fora.store(true, Ordering::SeqCst);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);

    let erro = |ui: &Ui| estado_dos_membros(ui, &p).is_some_and(|e| e.estErro.visible(ui));
    assert!(esperar(ui, erro), "o erro aparece");
    let e = estado_dos_membros(ui, &p).expect("o painel de estado");
    assert_eq!(e.estErro.title(ui), "O servidor encontrou um erro. Tente de novo.");
    assert_eq!(e.estErro.action(ui), "Tentar de novo");
    assert!(!p.lstMembros.visible(ui));
    assert!(!p.btnSairDoGrupo.enabled(ui), "sem o meu vínculo, não há o que tirar");

    servidor.membros_fora.store(false, Ordering::SeqCst);
    ui.fire(e.estErro.id, "on_action", &EventArgs::None);
    assert!(
        esperar(ui, |ui| participantes(ui, &p) == NO_COMECO),
        "os participantes: {:?}",
        participantes(ui, &p)
    );
    assert!(p.btnSairDoGrupo.enabled(ui));

    // O fim da sessão leva o painel junto com a lista.
    let c = FrmPrincipal::components(ui).expect("principal");
    ui.fire(c.btnConfiguracoes.id, "on_click", &EventArgs::None);
    ui.process_posted();
    ui.fire(c.btnSairDaConta.id, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o painel fecha com a sessão");
    assert!(!ui.contains(p.form.id));
}

/// O diálogo de arquivo do sistema, de mentira: devolve as escolhas na ordem (vazio: cancelou) e
/// guarda o que foi pedido.
#[derive(Clone, Default)]
struct DialogoFalso {
    escolhas: Arc<Mutex<VecDeque<Vec<String>>>>,
    pedidos: Arc<Mutex<Vec<FileDialogOptions>>>,
}

impl DialogoFalso {
    fn instalar(ui: &mut Ui) -> Self {
        let dialogo = Self::default();
        ui.services_mut().file_dialogs = Some(Box::new(dialogo.clone()));
        dialogo
    }

    fn escolher(&self, caminhos: &[&Path]) {
        let escolha = caminhos.iter().map(|c| c.display().to_string()).collect();
        self.escolhas.lock().expect("as escolhas").push_back(escolha);
    }

    fn pedidos(&self) -> Vec<FileDialogOptions> {
        self.pedidos.lock().expect("os pedidos").clone()
    }
}

impl FileDialogService for DialogoFalso {
    fn show(&mut self, options: FileDialogOptions, done: Box<dyn FnOnce(Vec<String>) + Send>) {
        self.pedidos.lock().expect("os pedidos").push(options);
        let escolha = self
            .escolhas
            .lock()
            .expect("as escolhas")
            .pop_front()
            .unwrap_or_default();
        done(escolha);
    }
}

/// O ícone do app (PNG de 256×256), copiado para a `pasta` como a foto da pessoa.
fn uma_imagem(pasta: &Path) -> PathBuf {
    let icone = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/images/icone.png");
    let caminho = pasta.join("foto do grupo.png");
    std::fs::copy(icone, &caminho).expect("a imagem do teste");
    caminho
}

/// O avatar do alto do painel tem a foto.
fn foto_no_painel(ui: &Ui, p: &FrmDadosDoGrupoComponents) -> bool {
    ui.find_in(p.lytAvatarDoGrupo.id, "avtGrupo")
        .and_then(|id| ui.get::<AvatarConversa>(id))
        .is_some_and(AvatarConversa::tem_foto)
}

#[test]
fn a_imagem_escolhida_sobe_em_jpeg_vai_ao_grupo_e_aparece_no_avatar() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| participantes(ui, &p) == NO_COMECO));
    assert_eq!(p.btnImagem.text(ui), "Imagem");
    assert!(!foto_no_painel(ui, &p));

    // Cancelar o diálogo não faz nada. O diálogo pede um arquivo só, das imagens que o Conversa
    // lê (sem o WebP, que o `image` daqui não decodifica).
    assert!(ui.click(p.btnImagem.id));
    deixar_andar(ui);
    let pedidos = dialogo.pedidos();
    assert_eq!(pedidos.len(), 1);
    assert_eq!(pedidos[0].title, "Imagem do grupo");
    assert!(!pedidos[0].multiple && !pedidos[0].save);
    assert_eq!(
        pedidos[0].filters,
        [(
            "Imagens".to_owned(),
            ["png", "jpg", "jpeg", "gif", "bmp"].map(String::from).to_vec()
        )]
    );
    assert!(servidor.mudancas().is_empty(), "cancelou: nada vai");
    assert!(!p.lblSalvandoAvatar.visible(ui));

    // A imagem: "Salvando..." com os botões travados, e ela sobe como `avatar.jpg` (tipo 2),
    // concluída, antes do `PATCH` com o id dela (sem o emoji).
    servidor.lento.store(true, Ordering::SeqCst);
    dialogo.escolher(&[&uma_imagem(pasta.path())]);
    assert!(ui.click(p.btnImagem.id));
    assert!(esperar(ui, |ui| p.lblSalvandoAvatar.visible(ui)), "o salvando aparece");
    assert!(
        !p.btnImagem.enabled(ui) && !p.btnEmoji.enabled(ui),
        "os botões travados"
    );
    assert!(esperar(ui, |ui| !p.lblSalvandoAvatar.visible(ui)), "salvou");
    assert!(p.btnImagem.enabled(ui) && p.btnEmoji.enabled(ui));
    let identificadores = servidor.anexos.identificadores();
    assert_eq!(identificadores.len(), 1, "uma imagem subiu");
    let pedido = servidor.anexos.pedido(&identificadores[0]).expect("o PUT /anexo");
    assert_eq!(
        (&pedido["nome"], &pedido["extensao"], &pedido["tipo"]),
        (&"avatar.jpg".into(), &"jpg".into(), &2.into())
    );
    assert_eq!(servidor.anexos.status(&identificadores[0]), Some(1), "concluída (S19)");
    let id = servidor.anexos.id(&identificadores[0]).expect("o id do anexo");
    let patch = format!(r#"PATCH /api/conversa {{"id":{GRUPO},"avatar_anexo_id":{id},"emoji":null}}"#);
    let mudancas = servidor.mudancas();
    assert_eq!(mudancas.last(), Some(&patch), "o PATCH por último: {mudancas:#?}");
    // O avatar mostra a que subiu, e o "Remover" aparece (o grupo tem imagem).
    assert!(esperar(ui, |ui| foto_no_painel(ui, &p)), "a foto no avatar");
    assert!(esperar(ui, |ui| p.btnRemoverAvatar.visible(ui)));
    assert_eq!(mensagem(ui, &p), "");
    servidor.lento.store(false, Ordering::SeqCst);

    // O emoji tira a imagem: a foto sai, e o emoji aparece.
    assert!(ui.click(p.btnEmoji.id));
    assert!(esperar(ui, |ui| p.pkrEmoji.visible(ui)));
    ui.fire(p.pkrEmoji.id, "on_select", &EventArgs::Text("🏠".into()));
    assert!(
        esperar(ui, |ui| !foto_no_painel(ui, &p) && emoji_no_painel(ui, &p) == "🏠"),
        "a foto saiu"
    );

    // O que não é imagem: o motivo, e nada vai ao servidor.
    let antes = servidor.mudancas().len();
    let falsa = pasta.path().join("nao e imagem.png");
    std::fs::write(&falsa, "isto não é uma imagem").expect("o arquivo");
    dialogo.escolher(&[&falsa]);
    assert!(ui.click(p.btnImagem.id));
    assert!(
        esperar(ui, |ui| mensagem(ui, &p)
            == "erro: A imagem não pôde ser lida. Escolha uma imagem PNG, JPEG, GIF ou BMP."),
        "a mensagem: {}",
        mensagem(ui, &p)
    );
    assert_eq!(servidor.mudancas().len(), antes, "nada foi ao servidor");
    assert_eq!(emoji_no_painel(ui, &p), "🏠", "o avatar fica como estava");
    assert!(p.btnImagem.enabled(ui));
}

/// A foto do painel com a imagem do grupo (o "Imagem" e o "Emoji" numa linha, o "Remover"
/// embaixo), desenhada pelo renderizador da janela, fora da tela, com os servidores falsos (para a
/// comparação visual, 👤). Não roda com os outros testes: `cargo test -p conversa --test
/// dados_do_grupo foto -- --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn foto_da_imagem_do_grupo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let dialogo = DialogoFalso::instalar(&mut h.ui);
    let principal = abrir_principal(&mut h.ui);
    assert!(esperar(&mut h.ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(&mut h.ui, principal);
    assert!(esperar(&mut h.ui, |ui| participantes(ui, &p) == NO_COMECO));
    dialogo.escolher(&[&uma_imagem(pasta.path())]);
    assert!(h.ui.click(p.btnImagem.id));
    assert!(esperar(&mut h.ui, |ui| foto_no_painel(ui, &p) && p.btnRemoverAvatar.visible(ui)));
    let fotos = std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"));
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("grupo-imagem.png"), png).expect("a foto gravada");
}

/// A imagem do grupo posta por outro membro (pelo web): o PNG do ícone do app no armazenamento
/// falso, e o `avatar_url` assinado do grupo na lista, como o servidor monta (o nome do objeto
/// termina no identificador). Devolve o identificador.
fn imagem_de_outro_membro(servidor: &Servidor, pasta: &Path) -> String {
    let caminho = uma_imagem(pasta);
    let (identificador, _) = resumir(&caminho).expect("o resumo da imagem");
    servidor
        .downloads
        .guardar(&identificador, std::fs::read(&caminho).expect("a imagem do teste"));
    por_o_avatar_url(
        servidor,
        &format!(
            "{}/conversa/2026-11-14/{identificador}?X-Amz-Signature=leitura",
            servidor.http.url("/storage/conversa")
        ),
    );
    identificador
}

/// Troca o `avatar_url` do grupo na lista do servidor falso.
fn por_o_avatar_url(servidor: &Servidor, url: &str) {
    let mut lista = servidor.conversas.lock().expect("a lista");
    if let Some(grupo) = lista
        .as_array_mut()
        .and_then(|l| l.iter_mut().find(|c| c["id"].as_i64() == Some(GRUPO)))
    {
        grupo["avatar_url"] = url.into();
    }
}

#[test]
fn a_imagem_do_grupo_vem_pelos_downloads_e_fica_no_cache() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let identificador = imagem_de_outro_membro(&servidor, pasta.path());
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));

    // O painel baixa a imagem pelo identificador do `avatar_url` (um `GET /anexo` e o objeto), e
    // ela fica no cache.
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| foto_no_painel(ui, &p)), "a imagem do grupo no avatar");
    assert!(p.btnRemoverAvatar.visible(ui), "o grupo tem imagem");
    assert_eq!(servidor.pedidos_de(&identificador), 1);
    assert_eq!(servidor.downloads.entregues(&identificador), 1);
    assert!(
        pasta.path().join("cache").join(&identificador).is_file(),
        "a imagem no cache dos anexos"
    );

    // O painel aberto de novo mostra a do cache, sem pedir nada.
    assert!(ui.click(p.btnFechar.id));
    assert!(esperar(ui, |ui| painel(ui).is_none()), "o painel fechou");
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| foto_no_painel(ui, &p)), "a do cache");
    deixar_andar(ui);
    assert_eq!(servidor.pedidos_de(&identificador), 1, "sem outro pedido");
    assert_eq!(servidor.downloads.entregues(&identificador), 1);

    // O emoji tira a imagem.
    assert!(ui.click(p.btnEmoji.id));
    assert!(esperar(ui, |ui| p.pkrEmoji.visible(ui)));
    ui.fire(p.pkrEmoji.id, "on_select", &EventArgs::Text("🏠".into()));
    assert!(
        esperar(ui, |ui| !foto_no_painel(ui, &p) && emoji_no_painel(ui, &p) == "🏠"),
        "o emoji no lugar da imagem"
    );
}

/// A junção da rodada 3 (a foto do grupo da 4.7 com a mídia só ao clicar da 4.22): o web só segura
/// a imagem e o vídeo das bolhas (o `deveBloquear` é do `MessageContent.vue`; o `PainelGrupo.vue`
/// põe o `avatar_url` direto na `<img>`), e o desktop segue o web: com a opção ligada, o painel
/// baixa e mostra a imagem do grupo, sem clique e sem o "Clique para abrir".
#[test]
fn a_imagem_do_grupo_nao_espera_o_clique_da_midia_so_ao_clicar() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let identificador = imagem_de_outro_membro(&servidor, pasta.path());
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    nucleo.definir_midia_so_ao_clicar(true);
    assert!(nucleo.midia_so_ao_clicar());
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));

    let p = abrir_o_painel(ui, principal);
    assert!(
        esperar(ui, |ui| foto_no_painel(ui, &p)),
        "a imagem do grupo no avatar, sem clique"
    );
    assert_eq!(servidor.pedidos_de(&identificador), 1);
    assert_eq!(servidor.downloads.entregues(&identificador), 1);
    assert!(
        pasta.path().join("cache").join(&identificador).is_file(),
        "a imagem no cache dos anexos"
    );
}

#[test]
fn a_imagem_que_chega_depois_do_emoji_nao_volta_ao_avatar() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let identificador = imagem_de_outro_membro(&servidor, pasta.path());
    servidor.downloads.segurar(Some(Duration::from_millis(800)));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);
    assert!(
        esperar(ui, |_| servidor.pedidos_de(&identificador) == 1),
        "a imagem pedida"
    );
    assert!(!foto_no_painel(ui, &p), "ainda baixando: a inicial");

    // O emoji antes de a imagem chegar: ela chega e não vai para o avatar.
    assert!(ui.click(p.btnEmoji.id));
    assert!(esperar(ui, |ui| p.pkrEmoji.visible(ui)));
    ui.fire(p.pkrEmoji.id, "on_select", &EventArgs::Text("🏠".into()));
    assert!(esperar(ui, |ui| emoji_no_painel(ui, &p) == "🏠"));
    assert!(
        esperar(ui, |_| pasta.path().join("cache").join(&identificador).is_file()),
        "a imagem chegou"
    );
    deixar_andar(ui);
    assert!(!foto_no_painel(ui, &p), "a que chegou depois não fica");
}

#[test]
fn o_avatar_url_sem_identificador_valido_nao_pede_nada() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let identificador = imagem_de_outro_membro(&servidor, pasta.path());
    // O fim do nome que não é um SHA-256 em hexadecimal minúsculo (S45): nem o pedido nem o
    // caminho no cache.
    let maiusculo = identificador.to_uppercase();
    por_o_avatar_url(
        &servidor,
        &format!(
            "{}/conversa/2026-11-14/{maiusculo}?X-Amz-Signature=leitura",
            servidor.http.url("/storage/conversa")
        ),
    );
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| conversas(ui) == SEM_TERMO));
    let p = abrir_o_painel(ui, principal);
    assert!(esperar(ui, |ui| participantes(ui, &p) == NO_COMECO));
    deixar_andar(ui);
    assert!(!foto_no_painel(ui, &p), "a inicial");
    assert!(p.btnRemoverAvatar.visible(ui), "o grupo tem imagem: o \"Remover\" fica");
    assert!(
        servidor.http.recebidas_em("GET", "/api/anexo").is_empty(),
        "nada foi pedido"
    );
    assert_eq!(servidor.downloads.entregues(&identificador), 0);
    for nome in [&identificador, &maiusculo] {
        assert!(!pasta.path().join("cache").join(nome).exists(), "nada no cache: {nome}");
    }
}
