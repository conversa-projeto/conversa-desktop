//! O ensaio da mídia real das chamadas, sem tela (registro `2026-11-28-43`): o mesmo núcleo, a mesma
//! mídia e o mesmo gerenciador do app (o `main.rs` desde o registro `2026-11-28-01`: a
//! `MidiaWebRtc` com o `MotorLiveKit`, o `ClienteWhipWhep` e o `ConversaApi`), sem janela nem
//! clique. **Liga o microfone e a câmera de verdade e faz uma chamada de vídeo tocar do outro
//! lado**: rodar só com o responsável sabendo (CLAUDE.md, "Testes que parecem ação real").
//!
//! ```text
//! $env:CARGO_TARGET_DIR = "$env:USERPROFILE\.aylis\target-ensaio-midia"
//! $env:CONVERSA_LOGIN = "teste.windows.a"; $env:CONVERSA_SENHA = "..."; $env:CONVERSA_PARA = "teste.web"
//! cargo run -p conversa --example ensaio_de_midia
//! ```
//!
//! - `CONVERSA_LOGIN`, `CONVERSA_SENHA`: a conta do desktop (a senha e o token nunca saem
//!   impressos; no registro, o `Sigilo` do app os troca por `***`);
//! - `CONVERSA_PARA`: o login do outro lado (a conversa direta é achada ou criada);
//! - `CONVERSA_SERVIDOR` (padrão `https://localhost`), com a validação do certificado ligada (a CA
//!   do mkcert no repositório do usuário);
//! - `ENSAIO_SEGUNDOS` (padrão 120): quanto tempo fica na chamada; sai antes se ela acabar;
//! - `ENSAIO_CHAMADAS` (padrão 1): quantas chamadas seguidas no mesmo processo, cada uma desligada
//!   de verdade antes da próxima (registro `2026-11-28-61`: a segunda não abria o microfone). Com
//!   mais de uma, o código de saída é só o do microfone (4) e o da câmera (5) de cada uma: o outro
//!   lado não precisa atender;
//! - `ENSAIO_ECOAR=1`: as linhas do registro do app também no terminal;
//! - `ENSAIO_MICROFONE`: o nome do microfone a usar (o das Configurações › Chamadas e dispositivos);
//!   sem ele, o padrão de comunicação do Windows. A linha de 5 s mostra o áudio enviado (o nível, a
//!   energia e os pacotes da publicação) e o "sem som" do aviso (registro `2026-11-28-62`).
//!
//! As preferências e o registro do app ficam numa pasta temporária nova (o caminho sai na primeira
//! linha); a sessão fica só na memória. A cada 5 s, uma linha com a fase, quem está, o microfone e
//! a câmera, a publicação e o que chega dos outros. Nada de conteúdo de mensagem.
//!
//! A saída: 0 se o microfone e a câmera abriram e a publicação conectou; senão, o motivo e um destes
//! códigos: 1 (configuração, núcleo ou servidor), 2 (login recusado), 3 (o outro lado ou a
//! conversa), 4 (o microfone não abriu), 5 (a câmera não abriu), 6 (a publicação falhou ou não
//! conectou). Com mais de um motivo, vale o menor código entre 4, 5 e 6, e todos saem impressos.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use conversa_chamada::{
    AoEtapa, AparelhosDaChamada, AudioDoMicrofone, AvisoChamada, CapturaAusente, EstadoChamada, FalhaDaMidia,
    FaseChamada, Futuro, GerenciadorChamadas, JanelasChamada, MidiaChamada, MidiaLocal, ToastsChamada, Toque,
    ToqueChamada,
};
use conversa_dados::{ConfigDoNucleo, ErroDaDireta, Nucleo};
use conversa_modelo::RelogioDoSistema;
use conversa_modelo::chamada::{StatusParticipante, TipoChamada};
use conversa_rede::{EstadoConexao, ServerConfig};
use conversa_registro::{ArquivosDoRegistro, Registro, Sigilo};
use conversa_sessao::PreferenciasStore;
use conversa_webrtc::nativa::MotorLiveKit;
use conversa_webrtc::{
    AvisosDaConexao, ClienteWhipWhep, Conexao, ConfigDaMidia, EstadoDaConexao, FalhaWebRtc, MidiaWebRtc, Motor,
    PedidoDeConexao, TrilhasDaChamada,
};
use tokio::sync::broadcast;
use tracing_subscriber::layer::SubscriberExt;

const SERVIDOR_PADRAO: &str = "https://localhost";
const SEGUNDOS_PADRAO: u64 = 120;
const INTERVALO_DAS_LINHAS: Duration = Duration::from_secs(5);
/// O login, o socket e as rotas antes da chamada.
const PRAZO_DA_REDE: Duration = Duration::from_secs(15);
/// O desligar: o servidor avisado e a mídia solta (o `ESPERA_ENCERRAR` do gerenciador, com folga).
const PRAZO_DO_FIM: Duration = Duration::from_secs(10);
/// O rótulo da publicação na `MidiaWebRtc` (o `PedidoDeConexao::rotulo`).
const ROTULO_DA_PUBLICACAO: &str = "publicação";
/// Entre uma chamada e a próxima, com o `ENSAIO_CHAMADAS` acima de 1.
const PAUSA_ENTRE_CHAMADAS: Duration = Duration::from_secs(3);

/// Por que o ensaio parou antes da chamada (o código de saída e o motivo).
struct Parada {
    codigo: u8,
    motivo: String,
}

impl Parada {
    fn nova(codigo: u8, motivo: impl Into<String>) -> Self {
        Self {
            codigo,
            motivo: motivo.into(),
        }
    }
}

fn main() -> ExitCode {
    match ensaiar() {
        Ok(codigo) => ExitCode::from(codigo),
        Err(parada) => {
            println!("ensaio: FALHOU (código {}): {}", parada.codigo, parada.motivo);
            ExitCode::from(parada.codigo)
        }
    }
}

/// A entrada, pelo ambiente. A senha só vai ao login.
struct Entrada {
    servidor: ServerConfig,
    login: String,
    senha: String,
    para: String,
    duracao: Duration,
    /// Quantas chamadas seguidas no mesmo processo (`ENSAIO_CHAMADAS`, padrão 1).
    chamadas: u32,
    ecoar: bool,
    /// O microfone a pôr no ADM, pelo nome (`ENSAIO_MICROFONE`; sem ele, o padrão de comunicação).
    microfone: Option<String>,
}

fn variavel(nome: &str) -> Result<String, Parada> {
    match std::env::var(nome) {
        Ok(valor) if !valor.trim().is_empty() => Ok(valor),
        _ => Err(Parada::nova(1, format!("falta a variável {nome}"))),
    }
}

fn ler_a_entrada() -> Result<Entrada, Parada> {
    let endereco = std::env::var("CONVERSA_SERVIDOR").unwrap_or_else(|_| SERVIDOR_PADRAO.into());
    let servidor = ServerConfig::a_partir_de(&endereco)
        .ok_or_else(|| Parada::nova(1, "o CONVERSA_SERVIDOR não é um endereço http(s)"))?;
    let duracao = match std::env::var("ENSAIO_SEGUNDOS") {
        Ok(texto) => texto
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|s| *s > 0)
            .ok_or_else(|| Parada::nova(1, "o ENSAIO_SEGUNDOS não é um número de segundos"))?,
        Err(_) => SEGUNDOS_PADRAO,
    };
    let chamadas = match std::env::var("ENSAIO_CHAMADAS") {
        Ok(texto) => texto
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| Parada::nova(1, "o ENSAIO_CHAMADAS não é um número de chamadas"))?,
        Err(_) => 1,
    };
    Ok(Entrada {
        servidor,
        login: variavel("CONVERSA_LOGIN")?.trim().to_owned(),
        senha: variavel("CONVERSA_SENHA")?,
        para: variavel("CONVERSA_PARA")?.trim().to_owned(),
        duracao: Duration::from_secs(duracao),
        chamadas,
        ecoar: std::env::var("ENSAIO_ECOAR").is_ok_and(|v| v == "1"),
        microfone: std::env::var("ENSAIO_MICROFONE").ok().filter(|n| !n.trim().is_empty()),
    })
}

fn ensaiar() -> Result<u8, Parada> {
    let entrada = ler_a_entrada()?;
    let pasta = tempfile::Builder::new()
        .prefix("conversa-ensaio-de-midia-")
        .tempdir()
        .map_err(|erro| Parada::nova(1, format!("a pasta temporária não abriu: {erro}")))?
        .keep();
    println!("ensaio: preferências e registro do app em {}", pasta.display());
    let registro = ligar_o_registro(&pasta, entrada.ecoar)?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("tokio")
        .build()
        .map_err(|erro| Parada::nova(1, format!("o runtime do tokio não abriu: {erro}")))?;
    let resultado = rt.block_on(na_chamada(entrada, &pasta, registro.clone()));
    rt.shutdown_timeout(Duration::from_secs(2));
    registro.descarregar();
    resultado
}

/// O registro do app (com o `Sigilo`: o token sai como `***`) na pasta temporária.
fn ligar_o_registro(pasta: &std::path::Path, ecoar: bool) -> Result<Registro, Parada> {
    let registro = Registro::novo(ArquivosDoRegistro::do_sistema(pasta.join("registro")), Sigilo::new())
        .map_err(|erro| Parada::nova(1, format!("o registro do app não ligou: {erro}")))?;
    let assinante = tracing_subscriber::registry().with(registro.camada(ecoar));
    tracing::subscriber::set_global_default(assinante)
        .map_err(|_| Parada::nova(1, "já havia um assinante do tracing no processo"))?;
    registro.capturar_panicos();
    Ok(registro)
}

async fn na_chamada(entrada: Entrada, pasta: &std::path::Path, registro: Registro) -> Result<u8, Parada> {
    let preferencias = PreferenciasStore::abrir(pasta.join("preferencias.json"))
        .map_err(|erro| Parada::nova(1, format!("as preferências não abriram: {erro}")))?;
    let config = ConfigDoNucleo {
        registro: Some(registro),
        preferencias: Some(Arc::new(preferencias)),
        ..ConfigDoNucleo::default()
    };
    let nucleo = Nucleo::montar(tokio::runtime::Handle::current(), config)
        .map_err(|erro| Parada::nova(1, format!("o núcleo não montou: {erro}")))?;
    nucleo
        .servidor()
        .salvar(entrada.servidor.clone())
        .map_err(|erro| Parada::nova(1, format!("o servidor não foi salvo: {erro}")))?;

    // 1. O login (a senha não sai daqui).
    let entrou = tokio::time::timeout(
        PRAZO_DA_REDE,
        nucleo.autenticacao().entrar(&entrada.login, &entrada.senha),
    )
    .await;
    let sessao = entrou
        .map_err(|_| Parada::nova(1, "o login não respondeu a tempo"))?
        .map_err(|erro| Parada::nova(2, format!("o login foi recusado: {}", erro.para_registro())))?;
    let eu = sessao.usuario_id;
    println!("ensaio: entrou como {} (usuário {eu})", entrada.login);
    esperar_o_socket(&nucleo).await;

    // 2. O outro lado e a conversa direta.
    let contatos = tokio::time::timeout(PRAZO_DA_REDE, nucleo.api().contatos())
        .await
        .map_err(|_| Parada::nova(1, "os contatos não responderam a tempo"))?
        .map_err(|erro| Parada::nova(3, format!("os contatos não vieram: {}", erro.para_registro())))?;
    let Some(outro) = contatos
        .iter()
        .find(|c| c.login.trim().eq_ignore_ascii_case(&entrada.para))
        .map(|c| c.id)
    else {
        return Err(Parada::nova(3, format!("nenhum contato com o login {}", entrada.para)));
    };
    if outro == eu {
        return Err(Parada::nova(3, "o CONVERSA_PARA é a própria conta"));
    }
    nucleo
        .conversas()
        .atualizar()
        .await
        .map_err(|erro| Parada::nova(3, format!("as conversas não vieram: {}", erro.para_registro())))?;
    let conversa = nucleo
        .conversas()
        .obter_ou_criar_direta(outro)
        .await
        .map_err(|erro| Parada::nova(3, texto_da_direta(&erro)))?;
    println!("ensaio: o outro lado é o usuário {outro}; conversa direta {conversa}");

    // 3. A mídia do app, com as espias, e o gerenciador.
    let placar = Arc::new(Mutex::new(Placar::default()));
    let midia = MidiaWebRtc::new(
        Arc::new(MotorDoEnsaio {
            motor: {
                let microfone = entrada.microfone.clone();
                MotorLiveKit::new().com_microfone_escolhido(Arc::new(move || microfone.clone()))
            },
            placar: Arc::clone(&placar),
        }),
        Arc::new(ClienteWhipWhep::new(nucleo.http().clone(), {
            let servidor = nucleo.servidor().clone();
            move || servidor.atual().map(|config| config.webrtc().clone())
        })),
        Arc::new(nucleo.api().clone()),
        nucleo.rt().clone(),
        ConfigDaMidia::default(),
    );
    let qualidade = conversa_chamada::seguir_a_qualidade(&midia, nucleo.qualidade_das_chamadas(), nucleo.rt());
    let trilhas = midia.trilhas();
    let espia = Arc::new(MidiaDoEnsaio {
        midia,
        placar: Arc::clone(&placar),
    });
    let gerenciador = GerenciadorChamadas::do_nucleo(
        &nucleo,
        AparelhosDaChamada {
            midia: Arc::clone(&espia) as Arc<dyn MidiaChamada>,
            toque: Arc::new(ToqueDoEnsaio(Arc::clone(&placar))),
            toasts: Arc::new(SemToast),
            janelas: Arc::new(SemJanela),
            captura: Arc::new(CapturaAusente),
        },
        Arc::new(RelogioDoSistema),
    )
    .map_err(|erro| Parada::nova(1, format!("o gerenciador de chamadas não abriu: {erro}")))?;
    let mut avisos = gerenciador.avisos();
    println!(
        "ensaio: nota: a MidiaWebRtc ainda não conta o áudio recebido nem avisa o primeiro áudio; \
         a assinatura conectada é o sinal de que a mídia do outro chega"
    );
    let mut estado = gerenciador.estado();
    let mut socket = nucleo.tempo_real().assinar_estado();
    let mut codigos = Vec::new();
    for vez in 1..=entrada.chamadas {
        if vez > 1 {
            // Entre as chamadas: o placar zera (cada uma conta o seu microfone) e o app respira.
            *trava(&placar) = Placar::default();
            tokio::time::sleep(PAUSA_ENTRE_CHAMADAS).await;
        }
        println!(
            "ensaio: chamada {vez} de {}: ligando (vídeo) para o usuário {outro}; até {} s",
            entrada.chamadas,
            entrada.duracao.as_secs()
        );
        gerenciador.ligar(TipoChamada::Video, vec![outro], Some(conversa));

        // 4. Na chamada até o prazo (ou até ela acabar), uma linha a cada 5 s.
        let comeco = Instant::now();
        estado.mark_unchanged();
        let mut esteve_na_chamada = false;
        let mut proxima = tokio::time::Instant::now() + INTERVALO_DAS_LINHAS;
        let fim = tokio::time::Instant::now() + entrada.duracao;
        loop {
            tokio::select! {
                _ = tokio::time::sleep_until(proxima) => {
                    imprimir_a_linha(comeco, &estado.borrow(), *socket.borrow_and_update(), &trilhas.borrow(), &espia, &placar);
                    proxima += INTERVALO_DAS_LINHAS;
                }
                _ = tokio::time::sleep_until(fim) => break,
                aviso = avisos.recv() => match aviso {
                    Ok(aviso) => println!("ensaio: aviso do gerenciador: {}", texto_do_aviso(&aviso)),
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                },
                mudou = estado.changed() => {
                    if mudou.is_err() {
                        break;
                    }
                    let fase = estado.borrow_and_update().fase;
                    if fase != FaseChamada::Inativo {
                        esteve_na_chamada = true;
                    } else if esteve_na_chamada {
                        println!("ensaio: a chamada acabou antes do prazo");
                        break;
                    }
                }
            }
        }
        imprimir_a_linha(
            comeco,
            &estado.borrow(),
            *socket.borrow(),
            &trilhas.borrow(),
            &espia,
            &placar,
        );

        // 5. O fim: o desligar do app (cancela, ou sai) e a espera da fase voltar a inativo.
        if gerenciador.atual().fase != FaseChamada::Inativo {
            println!("ensaio: desligando");
            gerenciador.desligar();
            let voltou = tokio::time::timeout(PRAZO_DO_FIM, estado.wait_for(|e| e.fase == FaseChamada::Inativo)).await;
            if !matches!(voltou, Ok(Ok(_))) {
                println!("ensaio: a chamada não voltou a inativo em {} s", PRAZO_DO_FIM.as_secs());
            }
        }
        let p = trava(&placar);
        println!(
            "ensaio: chamada {vez} de {}: microfone {}, câmera {}",
            entrada.chamadas,
            aberto(p.microfone),
            aberto(p.camera)
        );
        codigos.push(if entrada.chamadas == 1 {
            veredito(&p)
        } else {
            veredito_do_aparelho(vez, &p)
        });
    }
    gerenciador.encerrar().await;
    qualidade.abort();
    drop(gerenciador);
    nucleo.sair_da_conta().await;
    let codigo = codigos.iter().copied().filter(|c| *c != 0).min().unwrap_or(0);
    if entrada.chamadas > 1 {
        if codigo == 0 {
            println!(
                "ensaio: OK: o microfone e a câmera abriram nas {} chamadas",
                entrada.chamadas
            );
        } else {
            println!(
                "ensaio: FALHOU (código {codigo}) em alguma das {} chamadas",
                entrada.chamadas
            );
        }
    }
    Ok(codigo)
}

/// O socket do tempo real (os 52–55 chegam por ele): espera conectar, e segue mesmo sem (o
/// monitor do gerenciador também consulta os dados pela API).
async fn esperar_o_socket(nucleo: &Nucleo) {
    let mut estado = nucleo.tempo_real().assinar_estado();
    let conectou = tokio::time::timeout(PRAZO_DA_REDE, estado.wait_for(|e| *e == EstadoConexao::Conectado)).await;
    if matches!(conectou, Ok(Ok(_))) {
        println!("ensaio: socket conectado");
    } else {
        println!(
            "ensaio: o socket não conectou em {} s; segue assim",
            PRAZO_DA_REDE.as_secs()
        );
    }
}

fn texto_da_direta(erro: &ErroDaDireta) -> String {
    match erro {
        ErroDaDireta::SemSessao => "a conversa direta: sem sessão".into(),
        ErroDaDireta::Api(erro) => format!("a conversa direta não foi criada: {}", erro.para_registro()),
        ErroDaDireta::Incompleta { conversa_id, erro } => format!(
            "a conversa direta {conversa_id} ficou sem os membros: {}",
            erro.para_registro()
        ),
    }
}

fn texto_do_aviso(aviso: &AvisoChamada) -> String {
    match aviso {
        AvisoChamada::JaEmChamada => "já existe uma chamada em andamento".into(),
        AvisoChamada::MicrofoneIndisponivel => "o microfone não abriu: a chamada não sai".into(),
        AvisoChamada::Falhou(Some(texto)) => format!("o servidor recusou: {texto}"),
        AvisoChamada::Falhou(None) => "o servidor recusou (sem texto)".into(),
        AvisoChamada::TelaIndisponivel => "a tela não pôde ser capturada".into(),
    }
}

// --- O placar: o que as espias viram ---

#[derive(Default)]
struct Placar {
    /// O `abrir_microfone` do motor: `None` antes de tentar.
    microfone: Option<bool>,
    /// O `abrir_camera` do motor.
    camera: Option<bool>,
    /// O que a mídia disse ao gerenciador no `abrir_local`.
    midia_local: Option<MidiaLocal>,
    /// Quantos `publicar` deram certo, e a última falha.
    publicacoes_ok: u32,
    falha_da_publicacao: Option<String>,
    /// Cada conexão pelo rótulo (`publicação`, `assinatura de 7`): o último estado.
    conexoes: BTreeMap<String, EstadoDaConexao>,
    /// A publicação chegou a `Conectada`.
    publicacao_conectou: bool,
    /// Quantas trilhas de vídeo chegaram, pelo rótulo da assinatura.
    videos: BTreeMap<String, u32>,
    /// A última falha da sincronização das assinaturas.
    falha_das_assinaturas: Option<String>,
    toque: Option<Toque>,
    /// O último áudio enviado que o gerenciador leu (registro `2026-11-28-62`).
    audio: Option<AudioDoMicrofone>,
    /// As leituras do áudio enviado, as sem som (a energia parada e o nível no mínimo) e a maior
    /// sequência delas: o aviso aparece com 5 seguidas, na ativa.
    leituras: u32,
    leituras_sem_som: u32,
    sequencia_sem_som: u32,
    maior_sequencia_sem_som: u32,
}

fn trava<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Com mais de uma chamada (o outro lado não precisa atender): só o microfone (4) e a câmera (5)
/// de cada uma; a publicação fica só nas linhas.
fn veredito_do_aparelho(vez: u32, placar: &Placar) -> u8 {
    match (placar.microfone, placar.camera) {
        (Some(true), Some(true)) => 0,
        (Some(true), _) => {
            println!("ensaio: chamada {vez}: a câmera não abriu");
            5
        }
        _ => {
            println!("ensaio: chamada {vez}: o microfone não abriu");
            4
        }
    }
}

/// O código de saída e os motivos, no fim.
fn veredito(placar: &Placar) -> u8 {
    let mut motivos = Vec::new();
    let mut codigo = 0;
    if placar.microfone != Some(true) {
        motivos.push("o microfone não abriu".to_owned());
        codigo = 4;
    }
    if placar.camera != Some(true) {
        motivos.push("a câmera não abriu".to_owned());
        if codigo == 0 {
            codigo = 5;
        }
    }
    let publicou = placar.publicacoes_ok > 0 && placar.publicacao_conectou;
    if !publicou {
        let motivo = match (&placar.falha_da_publicacao, placar.publicacoes_ok) {
            (Some(falha), _) => format!("a publicação falhou: {falha}"),
            (None, 0) => "a publicação não foi tentada".to_owned(),
            (None, _) => "a publicação foi aceita, mas a conexão nunca chegou a conectada".to_owned(),
        };
        motivos.push(motivo);
        if codigo == 0 {
            codigo = 6;
        }
    }
    if codigo == 0 {
        println!("ensaio: OK: o microfone e a câmera abriram, e a publicação conectou");
    } else {
        println!("ensaio: FALHOU (código {codigo}): {}", motivos.join("; "));
    }
    codigo
}

fn imprimir_a_linha(
    comeco: Instant,
    estado: &EstadoChamada,
    socket: EstadoConexao,
    trilhas: &TrilhasDaChamada,
    midia: &MidiaDoEnsaio,
    placar: &Mutex<Placar>,
) {
    let p = trava(placar);
    let mut linha = format!("[{:>4}s] fase: {}", comeco.elapsed().as_secs(), estado.fase.nome());
    if let Some(id) = estado.chamada_id {
        linha.push_str(&format!(" (chamada {id})"));
    }
    let quem = match &estado.dados {
        Some(dados) => dados
            .participantes
            .iter()
            .map(|p| format!("{} {}", p.usuario_id, nome_do_status(p.status)))
            .collect::<Vec<_>>()
            .join(", "),
        None => "—".into(),
    };
    linha.push_str(&format!(" | quem: {quem}"));
    linha.push_str(&format!(
        " | microfone: {}{} | câmera: {}{}",
        aberto(p.microfone),
        if estado.microfone_ligado { "" } else { " (mudo)" },
        aberto(p.camera),
        if estado.camera_ligada { "" } else { " (desligada)" },
    ));
    let publicacao = match (p.conexoes.get(ROTULO_DA_PUBLICACAO), &p.falha_da_publicacao) {
        (Some(estado), _) => nome_da_conexao(*estado).to_owned(),
        (None, Some(_)) => "falhou".to_owned(),
        (None, None) => "não começou".to_owned(),
    };
    linha.push_str(&format!(" | publicação: {publicacao}"));
    // O áudio enviado e o aviso do microfone sem som (registro `2026-11-28-62`): só os números.
    match p.audio {
        Some(a) => linha.push_str(&format!(
            " | áudio enviado: nível {:.4}, energia {:.6}, pacotes {}; sem som em {} de {} leituras (no máximo {} seguidas)",
            a.nivel, a.energia_total, a.pacotes, p.leituras_sem_som, p.leituras, p.maior_sequencia_sem_som
        )),
        None => linha.push_str(" | áudio enviado: —"),
    }
    if estado.microfone_sem_som {
        linha.push_str(" (SEM SOM: o aviso à mostra)");
    }
    if estado.microfone_falhou {
        linha.push_str(" | o microfone não abriu (aviso)");
    }
    let recebidos = if trilhas.remotos.is_empty() {
        "nada assinado".to_owned()
    } else {
        trilhas
            .remotos
            .iter()
            .map(|(usuario, t)| {
                let videos = p.videos.get(&format!("assinatura de {usuario}")).copied().unwrap_or(0);
                format!(
                    "{usuario} {}, vídeo {}{}",
                    if t.falhou {
                        "falhou"
                    } else if t.conectado {
                        "conectado"
                    } else {
                        "conectando"
                    },
                    if t.com_video { "chegando" } else { "não" },
                    if videos > 0 {
                        format!(" ({videos} trilha(s))")
                    } else {
                        String::new()
                    },
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    linha.push_str(&format!(" | recebe: {recebidos}"));
    if midia.audio_remoto_chegou() {
        linha.push_str(" | 1º áudio: chegou");
    }
    if let Some(falha) = &p.falha_das_assinaturas {
        linha.push_str(&format!(" | assinatura: {falha}"));
    }
    let toque = match p.toque {
        Some(Toque::Chamando) => "chamando",
        Some(Toque::Recebida) => "recebida",
        Some(Toque::Aguardando) => "aguardando",
        None => "nenhum",
    };
    linha.push_str(&format!(" | toque: {toque} | socket: {}", nome_do_socket(socket)));
    println!("{linha}");
}

fn aberto(aberto: Option<bool>) -> &'static str {
    match aberto {
        Some(true) => "aberto",
        Some(false) => "não abriu",
        None => "não tentado",
    }
}

fn nome_do_status(status: StatusParticipante) -> &'static str {
    match status {
        StatusParticipante::Pendente => "pendente",
        StatusParticipante::Recusou => "recusou",
        StatusParticipante::Entrou => "entrou",
        StatusParticipante::Saiu => "saiu",
        StatusParticipante::Desconectou => "desconectou",
        StatusParticipante::Desconhecido => "desconhecido",
    }
}

fn nome_da_conexao(estado: EstadoDaConexao) -> &'static str {
    match estado {
        EstadoDaConexao::Nova => "nova",
        EstadoDaConexao::Conectando => "conectando",
        EstadoDaConexao::Conectada => "conectada",
        EstadoDaConexao::Desconectada => "desconectada",
        EstadoDaConexao::Falhou => "falhou",
        EstadoDaConexao::Fechada => "fechada",
    }
}

fn nome_do_socket(estado: EstadoConexao) -> &'static str {
    match estado {
        EstadoConexao::Desconectado => "desconectado",
        EstadoConexao::Conectando => "conectando",
        EstadoConexao::Conectado => "conectado",
        EstadoConexao::Aguardando => "aguardando",
    }
}

// --- As espias: o motor e a mídia do app, só anotando no placar ---

/// O `MotorLiveKit` do app: anota se o microfone e a câmera abriram e o estado de cada conexão.
struct MotorDoEnsaio {
    motor: MotorLiveKit,
    placar: Arc<Mutex<Placar>>,
}

impl Motor for MotorDoEnsaio {
    fn abrir_microfone(&self, config: &ConfigDaMidia) -> bool {
        let abriu = self.motor.abrir_microfone(config);
        trava(&self.placar).microfone = Some(abriu);
        abriu
    }

    fn abrir_camera(&self, config: &ConfigDaMidia) -> bool {
        let abriu = self.motor.abrir_camera(config);
        trava(&self.placar).camera = Some(abriu);
        abriu
    }

    fn microfone(&self, ligado: bool) {
        self.motor.microfone(ligado);
    }

    fn camera(&self, ligada: bool) {
        self.motor.camera(ligada);
    }

    fn conexao(&self, pedido: PedidoDeConexao) -> Result<Arc<dyn Conexao>, FalhaWebRtc> {
        let rotulo = pedido.rotulo.clone();
        let AvisosDaConexao { ao_mudar, ao_video } = pedido.avisos.clone();
        let placar_do_estado = Arc::clone(&self.placar);
        let rotulo_do_estado = rotulo.clone();
        let placar_do_video = Arc::clone(&self.placar);
        let rotulo_do_video = rotulo.clone();
        let pedido = PedidoDeConexao {
            avisos: AvisosDaConexao {
                ao_mudar: Arc::new(move |estado| {
                    {
                        let mut p = trava(&placar_do_estado);
                        if rotulo_do_estado == ROTULO_DA_PUBLICACAO && estado == EstadoDaConexao::Conectada {
                            p.publicacao_conectou = true;
                        }
                        p.conexoes.insert(rotulo_do_estado.clone(), estado);
                    }
                    ao_mudar(estado);
                }),
                ao_video: Arc::new(move || {
                    *trava(&placar_do_video)
                        .videos
                        .entry(rotulo_do_video.clone())
                        .or_default() += 1;
                    ao_video();
                }),
            },
            ..pedido
        };
        let conexao = self.motor.conexao(pedido);
        if conexao.is_ok() {
            trava(&self.placar).conexoes.insert(rotulo, EstadoDaConexao::Nova);
        }
        conexao
    }

    fn fechar_local(&self) {
        self.motor.fechar_local();
    }
}

/// A `MidiaWebRtc` do app atrás da `MidiaChamada` (a mesma ponte do `conversa-chamada`): anota o
/// `abrir_local`, o `publicar` e o `sincronizar`, e passa tudo adiante sem mudar nada.
struct MidiaDoEnsaio {
    midia: MidiaWebRtc,
    placar: Arc<Mutex<Placar>>,
}

impl MidiaChamada for MidiaDoEnsaio {
    fn abrir_local(&self, video: bool) -> Futuro<'_, MidiaLocal> {
        Box::pin(async move {
            let local = <MidiaWebRtc as MidiaChamada>::abrir_local(&self.midia, video).await;
            trava(&self.placar).midia_local = Some(local);
            local
        })
    }

    fn publicar(&self, chamada_id: i64, eu: i64) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move {
            let publicou = <MidiaWebRtc as MidiaChamada>::publicar(&self.midia, chamada_id, eu).await;
            let mut p = trava(&self.placar);
            match &publicou {
                Ok(()) => p.publicacoes_ok += 1,
                Err(falha) => p.falha_da_publicacao = Some(falha.to_string()),
            }
            publicou
        })
    }

    fn sincronizar(
        &self,
        chamada_id: i64,
        participantes: BTreeSet<i64>,
        com_video: bool,
    ) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        Box::pin(async move {
            let feito =
                <MidiaWebRtc as MidiaChamada>::sincronizar(&self.midia, chamada_id, participantes, com_video).await;
            trava(&self.placar).falha_das_assinaturas = feito.as_ref().err().map(ToString::to_string);
            feito
        })
    }

    fn reassinar(&self, usuario_id: i64) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        <MidiaWebRtc as MidiaChamada>::reassinar(&self.midia, usuario_id)
    }

    fn desconectar(&self, usuario_id: i64) {
        <MidiaWebRtc as MidiaChamada>::desconectar(&self.midia, usuario_id);
    }

    fn ativar_video(&self, transmitir: bool, ao_etapa: AoEtapa) -> Futuro<'_, Result<bool, FalhaDaMidia>> {
        <MidiaWebRtc as MidiaChamada>::ativar_video(&self.midia, transmitir, ao_etapa)
    }

    fn microfone(&self, ligado: bool) {
        <MidiaWebRtc as MidiaChamada>::microfone(&self.midia, ligado);
    }

    fn camera(&self, ligada: bool) {
        <MidiaWebRtc as MidiaChamada>::camera(&self.midia, ligada);
    }

    fn som(&self, ligado: bool) {
        <MidiaWebRtc as MidiaChamada>::som(&self.midia, ligado);
    }

    fn audio_enviado(&self) -> Futuro<'_, Option<AudioDoMicrofone>> {
        Box::pin(async move {
            let audio = <MidiaWebRtc as MidiaChamada>::audio_enviado(&self.midia).await;
            if audio.is_some() {
                let mut p = trava(&self.placar);
                // As leituras (uma por segundo) em que a energia não cresceu e o nível ficou no
                // mínimo: o que a regra do aviso conta como "sem som".
                if let (Some(antes), Some(agora)) = (p.audio, audio) {
                    p.leituras += 1;
                    let sem_som = agora.energia_total <= antes.energia_total
                        && agora.nivel <= conversa_chamada::microfone::NIVEL_MINIMO;
                    if sem_som {
                        p.leituras_sem_som += 1;
                        p.sequencia_sem_som += 1;
                        p.maior_sequencia_sem_som = p.maior_sequencia_sem_som.max(p.sequencia_sem_som);
                    } else {
                        p.sequencia_sem_som = 0;
                    }
                }
                p.audio = audio;
            }
            audio
        })
    }

    fn tela(&self, ligada: bool) -> Futuro<'_, Result<(), FalhaDaMidia>> {
        <MidiaWebRtc as MidiaChamada>::tela(&self.midia, ligada)
    }

    fn apagar_os_recursos(&self) {
        <MidiaWebRtc as MidiaChamada>::apagar_os_recursos(&self.midia);
    }

    fn encerrar(&self) {
        <MidiaWebRtc as MidiaChamada>::encerrar(&self.midia);
    }

    fn ausente(&self) -> bool {
        <MidiaWebRtc as MidiaChamada>::ausente(&self.midia)
    }

    fn pre_conexao(&self) -> bool {
        <MidiaWebRtc as MidiaChamada>::pre_conexao(&self.midia)
    }

    fn audio_remoto_chegou(&self) -> bool {
        <MidiaWebRtc as MidiaChamada>::audio_remoto_chegou(&self.midia)
    }

    fn primeiro_audio_remoto(&self) -> Futuro<'_, ()> {
        <MidiaWebRtc as MidiaChamada>::primeiro_audio_remoto(&self.midia)
    }
}

/// O toque sem som (a tela está bloqueada, e o ensaio não toca nada aqui): só anota qual tocaria.
struct ToqueDoEnsaio(Arc<Mutex<Placar>>);

impl ToqueChamada for ToqueDoEnsaio {
    fn tocar(&self, toque: Toque) {
        trava(&self.0).toque = Some(toque);
    }

    fn parar(&self) {
        trava(&self.0).toque = None;
    }
}

struct SemToast;

impl ToastsChamada for SemToast {
    fn fechar(&self) {}
}

struct SemJanela;

impl JanelasChamada for SemJanela {
    fn fechar(&self) {}
}
