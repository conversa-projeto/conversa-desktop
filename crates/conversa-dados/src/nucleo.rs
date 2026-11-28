use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use conversa_banco::Banco;
use conversa_modelo::dispositivo::DescricaoDoAparelho;
use conversa_modelo::janela_de_conversa::{LugarDaJanela, chave_da_conversa};
use conversa_modelo::sistema::EventoDoSistema;
use conversa_modelo::{Relogio, RelogioDoSistema};
use conversa_rede::certificado_local::ImpressoesGuardadas;
use conversa_rede::http::{ClienteHttp, ConfigHttp};
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_rede::tls::Tls;
use conversa_rede::{AvisoDeSessao, ConversaApi, RealtimeClient, ServerConfig, Token};
use conversa_registro::Registro;
use conversa_sessao::{ErroPreferencias, NaoPerturbe, PreferenciasStore, SessaoStore};
use time::OffsetDateTime;
use tokio::runtime::Handle;
use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;

use crate::anexos::AnexosRepositorio;
use crate::aparencia::AparenciaRepositorio;
use crate::audio::ConfigDoAudio;
use crate::autenticacao::AutenticacaoRepositorio;
use crate::avisos::AvisosDeMensagem;
use crate::cache_de_anexos::{CacheDeAnexos, ErroDoCache};
use crate::ciclo::CicloDaSessao;
use crate::conexao::{ConexaoTempoReal, ConfigDaConexao};
use crate::contatos::ContatosRepositorio;
use crate::conversas::ConversasRepositorio;
use crate::downloads::DownloadsRepositorio;
use crate::envio::{ConfigDoEnvio, EnvioMensagens};
use crate::fim::{ChamadaDaSessao, ConfigDoVencimento, Encerramento, LugarDaChamada};
use crate::mensagens::MensagensRepositorio;
use crate::pastas::PastasRepositorio;
use crate::perifericos::PerifericosRepositorio;
use crate::permissoes::PermissoesRepositorio;
use crate::qualidade_das_chamadas::QualidadeDasChamadasRepositorio;
use crate::rascunhos::RascunhosRepositorio;
use crate::recarga::{ConfigDaRecarga, RecargaDaLista};
use crate::recursos::{ConfigDosRecursos, RecursosRepositorio};
use crate::resumos::ResumosRepositorio;
use crate::servidor::{ServidorRepositorio, TrocaDeServidor};
use crate::sessao::{MotivoDoFim, SessaoRepositorio};
use crate::sincronizacao::{ConfigSincronizacao, SyncManager};
use crate::sistema::reagir_ao_sistema;
use crate::sugestoes::SugestoesRepositorio;
use crate::toasts::{PecasDosToasts, ToastsDeMensagem};
use crate::transcricoes::TranscricoesRepositorio;
use crate::uso::{ConfigDoUso, SegundosSemEntrada, UsoDoApp};
use crate::zoom::ZoomRepositorio;
use crate::{Estado, ciclo, fim};

/// O que o `main` entrega ao núcleo. Cresce a cada etapa (o servidor e as preferências na 1.13;
/// o tempo real na 1.14; a sessão com o login na 2.2; o banco na Etapa 2).
#[derive(Clone, Default)]
pub struct ConfigDoNucleo {
    /// O registro do app, se ligou (o `Sigilo` dele recebe o token da sessão; a tela "Registro do
    /// app" lê os arquivos dele, Etapa 8).
    pub registro: Option<Registro>,
    /// As preferências do app (o endereço do servidor, 1.13). `None`: só na memória (os testes, ou
    /// a pasta que não abriu: o assistente aparece a cada abertura).
    pub preferencias: Option<Arc<PreferenciasStore>>,
    /// Onde a sessão fica guardada (o token com a DPAPI, 2.2). `None`: só na memória (os testes, ou
    /// o cofre que não abriu: a pessoa entra de novo a cada abertura).
    pub sessao: Option<Arc<SessaoStore>>,
    /// Os prazos e as repetições do cliente HTTP (o padrão é o do Kotlin).
    pub http: ConfigHttp,
    /// Os tempos do tempo real (o *ping* de 20 s, o *backoff*).
    pub tempo_real: ConfigTempoReal,
    /// Quem abre o socket. `None`: o TLS do sistema, só `wss://` (o app); os testes passam o
    /// socket falso do `conversa-testes`.
    pub abrir_socket: Option<Arc<dyn AbrirSocket>>,
    /// O computador no `PATCH /dispositivo` de cada início de sessão (2.3; o app passa o do
    /// `conversa-sistema`). `None`: o ciclo da sessão não manda o aparelho (os testes que não são
    /// dele).
    pub aparelho: Option<DescricaoDoAparelho>,
    /// O banco local da conta, que o fim da sessão apaga (2.4; as telas da Etapa 2 o leem).
    /// `None`: sem banco (os testes que não são dele, ou o banco que não abriu).
    pub banco: Option<Arc<Banco>>,
    /// O cache dos anexos baixados (4.5), que o fim da sessão apaga (4.6). `None`: sem cache, e
    /// nenhum anexo baixa (os testes que não são dele, ou a pasta que não abriu).
    pub cache_de_anexos: Option<Arc<CacheDeAnexos>>,
    /// Onde o "Baixar" salva a cópia do anexo (4.10; o app passa a `Downloads\Conversa` do
    /// `conversa-sistema`). `None`: o "Baixar" avisa que não há a pasta (os testes que não são
    /// dele: nada vai para a `Downloads` de quem roda o teste).
    pub pasta_de_downloads: Option<PathBuf>,
    /// O relógio do vencimento do token (2.4). `None`: o do sistema.
    pub relogio: Option<Arc<dyn Relogio>>,
    /// O aviso antes do `exp` e a conferência da hora (2.4).
    pub vencimento: ConfigDoVencimento,
    /// Os tempos da sincronização (o *debounce* do WS 2).
    pub sincronizacao: ConfigSincronizacao,
    /// A recarga da lista ao focar a janela e de 2 em 2 min (2.7, o contorno da S43).
    pub recarga: ConfigDaRecarga,
    /// O tempo parado da minha presença (30 s, 2.16) e o "longe" da regra D14 (10 min, 2.17).
    pub uso: ConfigDoUso,
    /// A busca pelo REST com o socket fechado pela regra D14 (30 s, 2.17).
    pub conexao: ConfigDaConexao,
    /// Ler as minhas permissões de uso a cada sessão e a cada volta da janela (2.20; o app liga).
    /// Desligado: tudo pode, e nada é pedido (os testes que não são delas).
    pub ler_as_permissoes: bool,
    /// Quando a fila de envio tenta de novo depois de uma falha (3.9).
    pub envio: ConfigDoEnvio,
    /// Ler os recursos do servidor a cada sessão e a cada reconexão (4.12; o app liga). Desligado:
    /// nada é pedido, e os recursos ficam desconhecidos (os testes que não são deles).
    pub recursos: ConfigDosRecursos,
    /// Os áudios: a consulta da transcrição a cada 3 s (4.13) e o medidor da duração e da onda dos
    /// que saem (4.19; o app passa o do `conversa-midia`).
    pub audio: ConfigDoAudio,
}

impl ConfigDoNucleo {
    /// A do app: o `registro`, as preferências do usuário (`%APPDATA%\Conversa\preferencias.json`),
    /// o cofre da sessão (`%LOCALAPPDATA%\Conversa\sessao.dat`, com a DPAPI), o banco local
    /// (`%LOCALAPPDATA%\Conversa\conversa.db`) e o cache dos anexos
    /// (`%LOCALAPPDATA%\Conversa\cache\anexos`, 4.6). Nada fica na pasta do exe. O que não abrir
    /// fica só na memória, e o motivo vai ao registro: sem as preferências, o assistente do
    /// servidor aparece a cada abertura; sem o cofre, a pessoa entra de novo a cada abertura; sem o
    /// banco, nada fica no computador; sem o cache, nenhum anexo baixa.
    pub fn do_sistema(registro: Option<Registro>) -> Self {
        let preferencias = match PreferenciasStore::abrir_padrao() {
            Ok(preferencias) => Some(Arc::new(preferencias)),
            Err(erro) => {
                tracing::error!(%erro, "as preferências não abriram: o app segue sem gravá-las");
                None
            }
        };
        let sessao = match SessaoStore::do_sistema() {
            Ok(store) => Some(Arc::new(store)),
            Err(erro) => {
                tracing::error!(%erro, "o cofre da sessão não abriu: a pessoa entra de novo a cada abertura");
                None
            }
        };
        let banco = match Banco::abrir_padrao() {
            Ok(banco) => Some(Arc::new(banco)),
            Err(erro) => {
                tracing::error!(%erro, "o banco local não abriu: o app segue sem guardar nada no computador");
                None
            }
        };
        let cache_de_anexos = match CacheDeAnexos::abrir_padrao() {
            Ok(cache) => Some(Arc::new(cache)),
            Err(erro) => {
                tracing::error!(%erro, "o cache de anexos não abriu: nenhum anexo baixa");
                None
            }
        };
        Self {
            registro,
            preferencias,
            sessao,
            banco,
            cache_de_anexos,
            ler_as_permissoes: true,
            recursos: ConfigDosRecursos {
                ler: true,
                ..ConfigDosRecursos::default()
            },
            ..Self::default()
        }
    }
}

/// O núcleo não montou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoNucleo {
    /// O TLS do sistema (as raízes, o `ring`) não abriu: sem ele não há rede nenhuma.
    Tls(String),
    /// O cliente HTTP não montou.
    Http(String),
}

impl fmt::Display for ErroDoNucleo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tls(texto) => write!(f, "o TLS do sistema não abriu: {texto}"),
            Self::Http(texto) => write!(f, "o cliente HTTP não montou: {texto}"),
        }
    }
}

impl std::error::Error for ErroDoNucleo {}

/// O núcleo do app (doc 07 §3.8): o runtime do `tokio` e o que roda nele (repositórios, o socket,
/// as chamadas, cada um ligado na etapa dele). Um só, montado no `main` antes do Aylis; as telas o
/// recebem pelo `Ui` e cada ViewModel guarda um clone (os clones são o mesmo núcleo).
#[derive(Clone)]
pub struct Nucleo {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    config: ConfigDoNucleo,
    servidor: ServidorRepositorio,
    /// As impressões dos certificados fixados, por host (registro `2026-11-28-60`).
    certificados: Arc<dyn ImpressoesGuardadas>,
    /// O token da sessão, que o cliente HTTP lê a cada requisição. Quem põe é a
    /// [`SessaoRepositorio`].
    token: Arc<Estado<Option<Token>>>,
    aviso_de_sessao: AvisoDeSessao,
    sessao: SessaoRepositorio,
    autenticacao: AutenticacaoRepositorio,
    http: ClienteHttp,
    api: ConversaApi,
    tempo_real: RealtimeClient,
    /// A lista de conversas (2.6).
    conversas: ConversasRepositorio,
    /// As mensagens de cada conversa (3.3), quando há banco: ele é a fonte do chat.
    mensagens: Option<MensagensRepositorio>,
    /// O rascunho do campo de cada conversa (7.18), quando há banco.
    rascunhos: Option<RascunhosRepositorio>,
    /// O último resumo de cada conversa pela IA (7.21), quando há banco.
    resumos: Option<ResumosRepositorio>,
    /// O envio das mensagens (3.9), quando há banco: a fila fica nele.
    envio: Option<EnvioMensagens>,
    /// O envio dos anexos (4.2): o da fila e o da imagem do grupo.
    anexos: AnexosRepositorio,
    /// O usuário da sessão (o ciclo da sessão põe, 2.7).
    usuario: Arc<Estado<Option<i64>>>,
    /// A sincronização com o servidor (2.7), quando há banco: ela escreve nele, e a lista segue.
    sincronizacao: Option<SyncManager>,
    /// A regra dos avisos de mensagem (2.11): sem a sincronização, nenhum aviso.
    avisos: AvisosDeMensagem,
    /// Os toasts de mensagem (5.3 a 5.5 e 5.9), quando há banco: o conteúdo vem dele.
    toasts: Option<ToastsDeMensagem>,
    /// A recarga da lista sem aviso (2.7, S43).
    recarga: RecargaDaLista,
    /// A janela, a sessão do Windows, a conversa aberta e o tempo parado: a minha presença (2.16).
    uso: UsoDoApp,
    /// Quando o socket fica ligado: a sessão e a regra D14 (2.17).
    conexao: ConexaoTempoReal,
    /// As minhas permissões de uso (2.20).
    permissoes: PermissoesRepositorio,
    /// O que o servidor tem ligado (4.12).
    recursos: RecursosRepositorio,
    /// A sugestão de texto da IA ao digitar (7.30).
    sugestoes: SugestoesRepositorio,
    /// A transcrição dos áudios (4.13), quando há banco: o resultado vai às mensagens dele.
    transcricoes: Option<TranscricoesRepositorio>,
    /// O fim da sessão: o socket, a sessão e os dados da conta (2.4).
    encerramento: Encerramento,
    /// As URLs assinadas e o cache dos anexos (4.5).
    downloads: DownloadsRepositorio,
    /// O `exp` do token quando falta pouco para ele (o aviso da 2.4).
    vencimento: Arc<Estado<Option<OffsetDateTime>>>,
    /// O aviso da bandeja já saiu nesta abertura (2.19): a marca nas preferências é gravada fora da
    /// thread da tela, e o segundo X antes de ela chegar ao disco não avisa de novo.
    aviso_da_bandeja: AtomicBool,
    /// A barra de navegação oculta (2.30): a escolha vale na hora, e a gravação nas preferências,
    /// fora da thread da tela, leva o valor de agora (o último clique ganha).
    menu_oculto: Arc<AtomicBool>,
    /// A mídia só ao clicar (4.22), como a barra oculta: vale na hora e grava o valor de agora.
    midia_so_ao_clicar: Arc<AtomicBool>,
    /// A velocidade dos áudios (9.8), como a mídia só ao clicar: vale na hora e grava o valor de
    /// agora (os bits do `f64`).
    velocidade_do_audio: Arc<std::sync::atomic::AtomicU64>,
    /// O "Não perturbe" do app e o do Windows (5.10): o som e o toast perguntam a ele.
    nao_perturbe: NaoPerturbe,
    /// O tema escolhido (8.13): vale na hora e grava o valor de agora, como a barra oculta.
    aparencia: AparenciaRepositorio,
    /// O zoom da interface guardado (8.21): o app o lê ao abrir e guarda o novo.
    zoom: ZoomRepositorio,
    /// O microfone, a saída e a câmera escolhidos (8.20): quem abre lê daqui.
    perifericos: PerifericosRepositorio,
    /// A qualidade das chamadas escolhida (8.14): a mídia da chamada a segue.
    qualidade_das_chamadas: QualidadeDasChamadasRepositorio,
    /// A tarefa que reage aos eventos do sistema (1.18), se alguém os ligou.
    sistema: Mutex<Option<JoinHandle<()>>>,
    /// As tarefas que vivem com o núcleo: o fim pelo 401 e pelo vencimento (2.4), o ciclo da
    /// sessão (2.3, 2.7), a decisão do socket (2.7, 2.17) e a recarga periódica da lista (2.7).
    tarefas: Vec<JoinHandle<()>>,
}

impl Drop for Interno {
    fn drop(&mut self) {
        if let Some(tarefa) = self.sistema.get_mut().unwrap_or_else(PoisonError::into_inner).take() {
            tarefa.abort();
        }
        for tarefa in &self.tarefas {
            tarefa.abort();
        }
    }
}

impl Nucleo {
    /// Monta o núcleo sobre o runtime `rt` (o `tokio` *multi-thread* do `main`, doc 07 D7): o
    /// servidor salvo, o TLS do sistema, **um** cliente HTTP, que lê o servidor e o token a cada
    /// requisição, e **um** socket do tempo real, que reconecta quando o servidor muda e fecha
    /// antes de tudo quando a sessão expira. A sessão guardada volta aqui, com o token dela nas
    /// requisições (2.2). O ciclo da sessão põe o usuário de cada sessão e, com o
    /// [`ConfigDoNucleo::aparelho`], manda o computador a cada sessão nova (2.3). A
    /// [`ConexaoTempoReal`] liga o socket com o token de cada sessão, desliga no fim (2.7) e segue
    /// a regra D14 (2.17). Com o banco, a sincronização mantém o banco em dia pelo socket (2.7), e
    /// a lista segue o banco. O 401 e o `exp` do token acabam com a sessão (2.4, `crate::fim`).
    pub fn montar(rt: Handle, config: ConfigDoNucleo) -> Result<Nucleo, ErroDoNucleo> {
        let servidor = ServidorRepositorio::carregar(config.preferencias.clone());
        // O TLS do sistema com a fixação dos certificados (a rede local e o "Confiar"; registro
        // 2026-11-28-60): um só, para a API, o WebSocket, os anexos, o WHIP/WHEP e o teste.
        let certificados = crate::certificados::impressoes(config.preferencias.as_ref());
        let tls = Tls::com_certificado_local(Arc::clone(&certificados))
            .map_err(|erro| ErroDoNucleo::Tls(erro.to_string()))?;
        let token: Arc<Estado<Option<Token>>> = Arc::new(Estado::new(None));
        let aviso_de_sessao = AvisoDeSessao::new();
        let http = ClienteHttp::novo(
            &tls,
            config.http.clone(),
            servidor.endereco_da_api(),
            {
                let token = Arc::clone(&token);
                move || token.atual()
            },
            aviso_de_sessao.clone(),
        )
        .map_err(|erro| ErroDoNucleo::Http(erro.to_string()))?;
        let api = ConversaApi::new(http.clone());
        let sessao = SessaoRepositorio::carregar(
            config.sessao.clone(),
            Arc::clone(&token),
            config.registro.as_ref().map(|r| r.sigilo().clone()),
        );
        let autenticacao = AutenticacaoRepositorio::new(api.clone(), sessao.clone(), config.preferencias.clone());
        let abrir_socket = config
            .abrir_socket
            .clone()
            .unwrap_or_else(|| Arc::new(tls) as Arc<dyn AbrirSocket>);
        let tempo_real = RealtimeClient::novo(
            rt.clone(),
            abrir_socket,
            servidor.assinar(),
            aviso_de_sessao.clone(),
            config.tempo_real.clone(),
        );
        let usuario: Arc<Estado<Option<i64>>> = Arc::new(Estado::new(None));
        let relogio = config
            .relogio
            .clone()
            .unwrap_or_else(|| Arc::new(RelogioDoSistema) as Arc<dyn Relogio>);
        // O "Não perturbe" (5.10), com o relógio do núcleo (o controlado, nos testes).
        let nao_perturbe = NaoPerturbe::novo(config.preferencias.clone(), Arc::clone(&relogio));
        let aparencia = AparenciaRepositorio::new(config.preferencias.clone(), rt.clone());
        let zoom = ZoomRepositorio::new(config.preferencias.clone(), rt.clone());
        let perifericos = PerifericosRepositorio::new(config.preferencias.clone(), rt.clone());
        let qualidade_das_chamadas = QualidadeDasChamadasRepositorio::new(config.preferencias.clone(), rt.clone());
        let conversas = ConversasRepositorio::new(
            &rt,
            api.clone(),
            config.banco.clone(),
            Arc::clone(&usuario),
            Arc::clone(&relogio),
        );
        let mensagens = config
            .banco
            .clone()
            .map(|banco| MensagensRepositorio::new(rt.clone(), api.clone(), banco));
        // O rascunho do campo de cada conversa (7.18), no banco, por conta.
        let rascunhos = config
            .banco
            .clone()
            .map(|banco| RascunhosRepositorio::new(rt.clone(), banco, sessao.clone(), Arc::clone(&relogio)));
        // O resumo da conversa pela IA (7.21): o último de cada conversa no banco, por conta.
        let resumos = config
            .banco
            .clone()
            .map(|banco| ResumosRepositorio::new(api.clone(), banco, sessao.clone(), Arc::clone(&relogio)));
        let downloads = DownloadsRepositorio::new(api.clone(), config.cache_de_anexos.clone(), Arc::clone(&relogio));
        // O envio entrega aos downloads a URL de leitura do que já estava pronto no servidor e mede
        // a duração e a onda dos áudios que saem (4.19).
        let anexos = AnexosRepositorio::new(api.clone(), downloads.clone(), config.audio.medidor.clone());
        let envio = config.banco.clone().map(|banco| {
            EnvioMensagens::new(
                api.clone(),
                anexos.clone(),
                banco,
                sessao.clone(),
                conversas.clone(),
                Arc::clone(&relogio),
                config.envio.clone(),
            )
        });
        let sincronizacao = config.banco.clone().map(|banco| {
            SyncManager::novo(
                rt.clone(),
                api.clone(),
                tempo_real.clone(),
                banco,
                Arc::clone(&usuario),
                config.sincronizacao.clone(),
            )
        });
        // Assinados antes de a sincronização começar: nenhum lote passa sem a regra dos avisos.
        let avisos = AvisosDeMensagem::new();
        let tarefas_dos_avisos = sincronizacao.as_ref().map_or_else(Vec::new, |sincronizacao| {
            avisos.iniciar(&rt, sincronizacao.novas_de_outros().assinar(), conversas.clone())
        });
        let uso = UsoDoApp::new(rt.clone(), config.uso);
        // Os toasts seguem os avisos (assinados aqui, antes de a sincronização começar) e as
        // respostas de postagem.
        let (toasts, tarefas_dos_toasts) = match (&config.banco, &sincronizacao, &mensagens, &envio) {
            (Some(banco), Some(sincronizacao), Some(mensagens), Some(envio)) => {
                let toasts = ToastsDeMensagem::new(PecasDosToasts {
                    banco: Arc::clone(banco),
                    usuario: Arc::clone(&usuario),
                    sessao: sessao.clone(),
                    conversas: conversas.clone(),
                    contatos: sincronizacao.contatos().clone(),
                    downloads: downloads.clone(),
                    avisos: avisos.clone(),
                    mensagens: mensagens.clone(),
                    envio: envio.clone(),
                    uso: uso.clone(),
                    relogio: Arc::clone(&relogio),
                });
                let tarefas = toasts.iniciar(&rt, avisos.assinar(), sincronizacao.respostas_de_postagem().assinar());
                (Some(toasts), tarefas)
            }
            _ => (None, Vec::new()),
        };
        if let Some(sincronizacao) = &sincronizacao {
            sincronizacao.iniciar();
            sincronizacao.enviar_a_minha_presenca(&uso);
        }
        let recarga = RecargaDaLista::new(rt.clone(), conversas.clone(), sessao.clone(), config.recarga);
        let encerramento = Encerramento {
            sessao: sessao.clone(),
            tempo_real: tempo_real.clone(),
            banco: config.banco.clone(),
            downloads: downloads.clone(),
            conversas: conversas.clone(),
            sincronizacao: sincronizacao.clone(),
            envio: envio.clone(),
            toasts: toasts.clone(),
            chamada: LugarDaChamada::default(),
        };
        let vencimento = Arc::new(Estado::new(None));
        let mut tarefas = vec![
            fim::encerrar_no_401(&rt, aviso_de_sessao.assinar(), encerramento.clone()),
            fim::vigiar_o_vencimento(
                &rt,
                sessao.assinar(),
                encerramento.clone(),
                Arc::clone(&vencimento),
                relogio,
                config.vencimento,
            ),
        ];
        tarefas.push(ciclo::iniciar(
            &rt,
            sessao.assinar(),
            CicloDaSessao {
                autenticacao: autenticacao.clone(),
                aparelho: config.aparelho.clone(),
                usuario: Arc::clone(&usuario),
            },
        ));
        let conexao = ConexaoTempoReal::new(sessao.clone(), tempo_real.clone());
        tarefas.extend(conexao.iniciar(&rt, &usuario, &uso, sincronizacao.clone(), config.conexao));
        let permissoes = PermissoesRepositorio::new(api.clone());
        if config.ler_as_permissoes {
            tarefas.push(permissoes.iniciar(&rt, usuario.assinar()));
        }
        let recursos = RecursosRepositorio::new(api.clone(), config.recursos);
        tarefas.extend(recursos.iniciar(&rt, usuario.assinar(), tempo_real.assinar_estado()));
        // A sugestão de texto da IA (7.30): a IA do servidor e a escolha da pessoa.
        let sugestoes =
            SugestoesRepositorio::new(rt.clone(), api.clone(), recursos.clone(), config.preferencias.clone());
        let transcricoes = config.banco.clone().map(|banco| {
            TranscricoesRepositorio::new(rt.clone(), api.clone(), banco, recursos.clone(), config.audio.clone())
        });
        if let Some(transcricoes) = &transcricoes {
            tarefas.push(transcricoes.iniciar(&rt, usuario.assinar()));
        }
        tarefas.push(recarga.iniciar());
        tarefas.extend(tarefas_dos_avisos);
        tarefas.extend(tarefas_dos_toasts);
        if let Some(envio) = &envio {
            tarefas.push(envio.iniciar(&rt, usuario.assinar(), tempo_real.assinar_estado()));
        }
        // A ordem do começo fica no registro (e o teste `instancia_unica` do app confere que a
        // segunda instância sai antes daqui).
        tracing::info!(
            com_servidor = servidor.atual().is_some(),
            com_sessao = sessao.atual().is_some(),
            "núcleo montado"
        );
        let (menu_oculto, midia_so_ao_clicar) = config
            .preferencias
            .as_ref()
            .map(|p| p.ler())
            .map_or((false, false), |p| (p.menu_oculto, p.midia_so_ao_clicar));
        let velocidade_do_audio = conversa_modelo::audio::velocidade_valida(
            config.preferencias.as_ref().and_then(|p| p.ler().velocidade_do_audio),
        );
        Ok(Nucleo {
            interno: Arc::new(Interno {
                rt,
                config,
                servidor,
                certificados,
                token,
                aviso_de_sessao,
                sessao,
                autenticacao,
                http,
                api,
                tempo_real,
                conversas,
                mensagens,
                rascunhos,
                resumos,
                envio,
                anexos,
                usuario,
                sincronizacao,
                avisos,
                toasts,
                recarga,
                uso,
                conexao,
                permissoes,
                recursos,
                sugestoes,
                transcricoes,
                encerramento,
                downloads,
                vencimento,
                aviso_da_bandeja: AtomicBool::new(false),
                menu_oculto: Arc::new(AtomicBool::new(menu_oculto)),
                midia_so_ao_clicar: Arc::new(AtomicBool::new(midia_so_ao_clicar)),
                velocidade_do_audio: Arc::new(std::sync::atomic::AtomicU64::new(velocidade_do_audio.to_bits())),
                nao_perturbe,
                aparencia,
                zoom,
                perifericos,
                qualidade_das_chamadas,
                sistema: Mutex::new(None),
                tarefas,
            }),
        })
    }

    /// O runtime do núcleo: rede, disco e tudo o que espera rodam aqui, nunca na thread da tela.
    pub fn rt(&self) -> &Handle {
        &self.interno.rt
    }

    pub fn registro(&self) -> Option<&Registro> {
        self.interno.config.registro.as_ref()
    }

    /// O servidor configurado: o de agora, a troca e o salvar (1.13).
    pub fn servidor(&self) -> &ServidorRepositorio {
        &self.interno.servidor
    }

    /// As impressões dos certificados fixados (a rede local e o "Confiar"), por host: a tela do
    /// servidor mostra, confia e esquece por aqui.
    pub fn certificados(&self) -> &Arc<dyn ImpressoesGuardadas> {
        &self.interno.certificados
    }

    /// O cliente HTTP do app (o "Testar conexão", os anexos, o WHIP/WHEP).
    pub fn http(&self) -> &ClienteHttp {
        &self.interno.http
    }

    /// As rotas da API.
    pub fn api(&self) -> &ConversaApi {
        &self.interno.api
    }

    /// O tempo real: o socket único do app (1.14).
    pub fn tempo_real(&self) -> &RealtimeClient {
        &self.interno.tempo_real
    }

    /// Os avisos de mensagem nova e os que fecham (2.11; o toast e o som são da Etapa 5).
    pub fn avisos(&self) -> &AvisosDeMensagem {
        &self.interno.avisos
    }

    /// Os toasts de mensagem (5.3 a 5.5 e 5.9), quando há banco.
    pub fn toasts(&self) -> Option<&ToastsDeMensagem> {
        self.interno.toasts.as_ref()
    }

    /// A lista de conversas da conta (2.6): segue o banco local; o `atualizar` faz o `GET
    /// /conversas`.
    pub fn conversas(&self) -> &ConversasRepositorio {
        &self.interno.conversas
    }

    /// As mensagens de cada conversa (3.3), quando há banco (ele é a fonte do chat): as cargas do
    /// `GET /mensagens` e a lista da conversa aberta.
    pub fn mensagens(&self) -> Option<&MensagensRepositorio> {
        self.interno.mensagens.as_ref()
    }

    /// O rascunho do campo de cada conversa (7.18), quando há banco: o texto com as menções, os
    /// arquivos da faixa e a mensagem que o campo responde, por conta e conversa.
    pub fn rascunhos(&self) -> Option<&RascunhosRepositorio> {
        self.interno.rascunhos.as_ref()
    }

    /// O resumo da conversa pela IA (7.21), quando há banco: o pedido, as consultas e o último de
    /// cada conversa, por conta.
    pub fn resumos(&self) -> Option<&ResumosRepositorio> {
        self.interno.resumos.as_ref()
    }

    /// O envio das mensagens (3.9), quando há banco: a otimista e a fila ficam nele, e a tarefa da
    /// fila vive com o núcleo.
    pub fn envio(&self) -> Option<&EnvioMensagens> {
        self.interno.envio.as_ref()
    }

    /// O envio dos anexos (4.2; doc 01 §8.2): o da fila de mensagens e o da imagem do grupo.
    pub fn anexos(&self) -> &AnexosRepositorio {
        &self.interno.anexos
    }

    /// A sincronização com o servidor (2.7), quando há banco: os eventos do socket, a
    /// ressincronização a cada conexão, a presença, os contatos e as atividades.
    pub fn sincronizacao(&self) -> Option<&SyncManager> {
        self.interno.sincronizacao.as_ref()
    }

    /// Os contatos sem o próprio usuário (2.8), com o banco (eles ficam nele, pela sincronização).
    pub fn contatos(&self) -> Option<&ContatosRepositorio> {
        self.interno.sincronizacao.as_ref().map(SyncManager::contatos)
    }

    /// As pastas de mensagens das conversas diretas (3.21), com a sincronização (o WS 67 relê).
    pub fn pastas(&self) -> Option<&PastasRepositorio> {
        self.interno.sincronizacao.as_ref().map(SyncManager::pastas)
    }

    /// O usuário da sessão (`None` sem sessão).
    pub fn usuario(&self) -> watch::Receiver<Option<i64>> {
        self.interno.usuario.assinar()
    }

    /// A janela ganhou o foco: a lista vem de novo, sem aviso (2.7, o contorno da S43), se a última
    /// recarga não foi agora há pouco.
    pub fn janela_focada(&self) {
        self.interno.recarga.janela_focada();
    }

    /// A janela está à mostra (`false`: minimizada, ou escondida na bandeja, 2.19). Só à mostra a
    /// lista vem de novo a cada 2 min (2.7, S43), e a minha presença vai ativa e com a conversa
    /// aberta (2.16). A que volta a aparecer lê de novo as minhas permissões (2.20).
    pub fn definir_janela_visivel(&self, visivel: bool) {
        let voltou = visivel && !self.interno.uso.situacao().atual().janela_a_mostra;
        self.interno.recarga.definir_janela_visivel(visivel);
        self.interno.uso.definir_janela_a_mostra(visivel);
        if voltou {
            self.interno.permissoes.janela_voltou();
        }
    }

    /// A conversa aberta na tela (`None`: nenhuma), que vai na minha presença enquanto a janela
    /// está à mostra (2.16; quem diz é a tela da conversa, Etapa 3).
    pub fn definir_conversa_aberta(&self, conversa: Option<i64>) {
        self.interno.uso.definir_conversa_aberta(conversa);
    }

    /// O uso do app: a janela, a sessão do Windows, a conversa aberta e o tempo parado (2.16).
    pub fn uso(&self) -> &UsoDoApp {
        &self.interno.uso
    }

    /// Quando o socket fica ligado: a sessão e a regra D14 (2.17), e a faixa "sem conexão em tempo
    /// real" com o "Tentar agora" (2.18).
    pub fn conexao(&self) -> &ConexaoTempoReal {
        &self.interno.conexao
    }

    /// As minhas permissões de uso (2.20, GER-09): o que cada tela mostra ou esconde. Tudo pode
    /// enquanto não chegaram; o servidor confere cada uma de qualquer jeito (403).
    pub fn permissoes(&self) -> &PermissoesRepositorio {
        &self.interno.permissoes
    }

    /// O que o servidor tem ligado (4.12, GER-08): a IA e o transcritor. Desconhecido enquanto não
    /// chegou; as telas escondem o que o servidor não tem.
    pub fn recursos(&self) -> &RecursosRepositorio {
        &self.interno.recursos
    }

    /// A sugestão de texto da IA ao digitar (7.30, ENV-25): ligada com a IA do servidor e a
    /// escolha da pessoa, guardada neste computador.
    pub fn sugestoes(&self) -> &SugestoesRepositorio {
        &self.interno.sugestoes
    }

    /// A transcrição dos áudios (4.13), quando há banco.
    pub fn transcricoes(&self) -> Option<&TranscricoesRepositorio> {
        self.interno.transcricoes.as_ref()
    }

    /// O X (e o Alt+F4) da janela principal esconde na bandeja em vez de fechar o app (DSK-04,
    /// 2.19): a escolha da pessoa, ligada até ela desligar (Configurações, Etapa 8). Sem as
    /// preferências, ligada.
    pub fn fechar_para_a_bandeja(&self) -> bool {
        self.interno
            .config
            .preferencias
            .as_ref()
            .is_none_or(|p| p.ler().fechar_para_a_bandeja)
    }

    /// A primeira vez que o X esconde a janela (2.19): `true` uma vez só, para o aviso de que o
    /// Conversa continua na bandeja. A marca vai às preferências fora da thread da tela; sem elas,
    /// o aviso sai uma vez por abertura.
    pub fn primeira_vez_na_bandeja(&self) -> bool {
        let interno = &self.interno;
        let visto = interno
            .config
            .preferencias
            .as_ref()
            .is_some_and(|p| p.ler().aviso_da_bandeja_visto);
        if visto || interno.aviso_da_bandeja.swap(true, Ordering::SeqCst) {
            return false;
        }
        if let Some(preferencias) = interno.config.preferencias.clone() {
            interno.rt.spawn_blocking(move || {
                if let Err(erro) = preferencias.alterar(|p| p.aviso_da_bandeja_visto = true) {
                    tracing::warn!(%erro, "o aviso da bandeja não foi guardado: ele volta na próxima abertura");
                }
            });
        }
        true
    }

    /// A barra de navegação da esquerda está oculta (GER-10, 2.30): a escolha da pessoa, guardada
    /// nas preferências (sem elas, à mostra a cada abertura).
    pub fn menu_oculto(&self) -> bool {
        self.interno.menu_oculto.load(Ordering::SeqCst)
    }

    /// O "Não perturbe" (5.10, FC-614, DSK-07): o modo do app com prazo e o estado do Windows
    /// juntos. O [`NaoPerturbe::calado_agora`] diz se o toast e o som de mensagem saem; o ligar e o
    /// desligar valem na hora, e o `gravar` vai ao disco fora da thread da tela.
    pub fn nao_perturbe(&self) -> &NaoPerturbe {
        &self.interno.nao_perturbe
    }

    /// O tema escolhido na aba Aparência › Tema (8.13, FC-805): o claro, o escuro ou o do
    /// Windows, guardado neste computador para todas as contas. Quem aplica nas janelas é o app.
    pub fn aparencia(&self) -> &AparenciaRepositorio {
        &self.interno.aparencia
    }

    /// O zoom da interface (8.21, FC-820, DSK-27), em porcento, guardado neste computador para
    /// todas as contas. Quem muda o zoom das janelas é o Aylis; o app guarda aqui o valor novo.
    pub fn zoom(&self) -> &ZoomRepositorio {
        &self.interno.zoom
    }

    /// O microfone, a saída de áudio e a câmera escolhidos (8.20, FC-818), guardados neste
    /// computador para todas as contas: a gravação, a foto, os sons e a chamada abrem por aqui.
    pub fn perifericos(&self) -> &PerifericosRepositorio {
        &self.interno.perifericos
    }

    /// A qualidade das chamadas (8.14, FC-807): o que este computador envia, guardado para todas
    /// as contas; vale na hora, também na chamada em andamento (o `conversa-chamada` a segue).
    pub fn qualidade_das_chamadas(&self) -> &QualidadeDasChamadasRepositorio {
        &self.interno.qualidade_das_chamadas
    }

    /// Oculta (`true`) ou mostra a barra de navegação (2.30). Vale na hora; a gravação vai às
    /// preferências fora da thread da tela e leva o valor de quando grava, para dois cliques
    /// seguidos não deixarem no arquivo o primeiro.
    pub fn definir_menu_oculto(&self, oculto: bool) {
        let interno = &self.interno;
        if interno.menu_oculto.swap(oculto, Ordering::SeqCst) == oculto {
            return;
        }
        let Some(preferencias) = interno.config.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&interno.menu_oculto);
        interno.rt.spawn_blocking(move || {
            if let Err(erro) = preferencias.alterar(|p| p.menu_oculto = atual.load(Ordering::SeqCst)) {
                tracing::warn!(%erro, "a barra de navegação oculta não foi guardada: ela volta à mostra na próxima abertura");
            }
        });
    }

    /// As imagens e os vídeos recebidos só baixam ao clicar (MSG-18, 4.22): a escolha da pessoa,
    /// guardada nas preferências (sem elas, desligada a cada abertura). Detectar a rede tarifada,
    /// como o `EconomiaDados.kt`, é opcional e não foi feito.
    pub fn midia_so_ao_clicar(&self) -> bool {
        self.interno.midia_so_ao_clicar.load(Ordering::SeqCst)
    }

    /// Liga (`true`) ou desliga a mídia só ao clicar (4.22; a tela é a das Configurações, Etapa 8).
    /// Vale na hora; a gravação vai às preferências fora da thread da tela, com o valor de quando
    /// grava (o último clique ganha), como a [`definir_menu_oculto`](Self::definir_menu_oculto).
    pub fn definir_midia_so_ao_clicar(&self, ligada: bool) {
        let interno = &self.interno;
        if interno.midia_so_ao_clicar.swap(ligada, Ordering::SeqCst) == ligada {
            return;
        }
        let Some(preferencias) = interno.config.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&interno.midia_so_ao_clicar);
        interno.rt.spawn_blocking(move || {
            if let Err(erro) = preferencias.alterar(|p| p.midia_so_ao_clicar = atual.load(Ordering::SeqCst)) {
                tracing::warn!(%erro, "a mídia só ao clicar não foi guardada: ela volta à de antes na próxima abertura");
            }
        });
    }

    /// A velocidade dos áudios das mensagens (ANX-18, 9.8; W `conversa.velocidadeAudio`): 1, 1,5, 2
    /// ou 3, a mesma para todos os áudios, guardada nas preferências deste computador (sem elas, 1x
    /// a cada abertura).
    pub fn velocidade_do_audio(&self) -> f64 {
        f64::from_bits(self.interno.velocidade_do_audio.load(Ordering::SeqCst))
    }

    /// Troca a velocidade dos áudios (o botão do player, 9.8); a que não é do botão vira 1x. Vale na
    /// hora; a gravação vai às preferências fora da thread da tela, com o valor de quando grava (o
    /// último clique ganha), como a [`definir_midia_so_ao_clicar`](Self::definir_midia_so_ao_clicar).
    pub fn definir_velocidade_do_audio(&self, velocidade: f64) {
        let interno = &self.interno;
        let velocidade = conversa_modelo::audio::velocidade_valida(Some(velocidade));
        if interno.velocidade_do_audio.swap(velocidade.to_bits(), Ordering::SeqCst) == velocidade.to_bits() {
            return;
        }
        let Some(preferencias) = interno.config.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&interno.velocidade_do_audio);
        interno.rt.spawn_blocking(move || {
            let velocidade = f64::from_bits(atual.load(Ordering::SeqCst));
            if let Err(erro) = preferencias.alterar(|p| p.velocidade_do_audio = Some(velocidade)) {
                tracing::warn!(%erro, velocidade, "a velocidade dos áudios não foi guardada: ela volta à de antes na próxima abertura");
            }
        });
    }

    /// Onde a janela separada da conversa `conversa_id` estava quando fechou (9.6, CON-10, DSK-16),
    /// guardado nas preferências deste computador; sem elas (os testes) ou na primeira vez, `None`.
    pub fn lugar_da_janela_de_conversa(&self, conversa_id: i64) -> Option<LugarDaJanela> {
        let preferencias = self.interno.config.preferencias.as_ref()?;
        preferencias
            .ler()
            .janelas_de_conversa
            .get(&chave_da_conversa(conversa_id))
            .copied()
    }

    /// Guarda onde a janela separada da conversa `conversa_id` estava (o fechar dela, 9.6). A
    /// gravação vai às preferências fora da thread da tela; a falha fica no registro, e a próxima
    /// abre como a primeira.
    pub fn guardar_lugar_da_janela_de_conversa(&self, conversa_id: i64, lugar: LugarDaJanela) {
        let Some(preferencias) = self.interno.config.preferencias.clone() else {
            return;
        };
        self.interno.rt.spawn_blocking(move || {
            let gravou = preferencias.alterar(|p| {
                p.janelas_de_conversa
                    .insert(chave_da_conversa(conversa_id), lugar);
            });
            if let Err(erro) = gravou {
                tracing::warn!(%erro, conversa_id, "o lugar da janela da conversa não foi guardado: ela abre no meio da principal");
            }
        });
    }

    /// Há chamada (`true`): o socket fica aberto mesmo com a pessoa longe, a sessão bloqueada ou o
    /// computador suspenso (a regra D14 não vale; quem liga e desliga é o `GerenciadorChamadas`, 6.2).
    pub fn definir_chamada_ativa(&self, ativa: bool) {
        self.interno.conexao.definir_chamada_ativa(ativa);
    }

    /// Liga a chamada ao fim da sessão (6.2): o 401, o vencimento e o "Sair da conta" a encerram
    /// logo depois de o socket fechar (`crate::fim`). O núcleo guarda só a referência fraca; chamar
    /// de novo troca.
    pub fn ligar_a_chamada(&self, chamada: Weak<dyn ChamadaDaSessao>) {
        self.interno.encerramento.chamada.ligar(chamada);
    }

    /// Lê há quanto tempo ninguém mexe no computador por `fonte` (o app passa o
    /// `GetLastInputInfo` do `conversa-sistema`): 30 s sem entrada, a minha presença vai ausente
    /// (2.16), e 10 min, a regra D14 fecha o socket (2.17). Sem a fonte, nunca parado nem longe.
    /// Chamar de novo troca a fonte.
    pub fn medir_a_entrada(&self, fonte: SegundosSemEntrada) {
        self.interno.uso.medir_a_entrada(fonte);
    }

    /// O aviso de sessão expirada (o 401 de uma requisição que levou o token, o tipo 0 do socket).
    pub fn aviso_de_sessao(&self) -> &AvisoDeSessao {
        &self.interno.aviso_de_sessao
    }

    /// A sessão de quem entrou (2.2): a de agora, a troca e o salvar.
    pub fn sessao(&self) -> &SessaoRepositorio {
        &self.interno.sessao
    }

    /// O login (2.2).
    pub fn autenticacao(&self) -> &AutenticacaoRepositorio {
        &self.interno.autenticacao
    }

    /// O banco local da conta, se abriu.
    pub fn banco(&self) -> Option<&Arc<Banco>> {
        self.interno.config.banco.as_ref()
    }

    /// Os emojis recentes da conta (7.28), na geração de agora do banco; sem banco, `None`.
    pub fn emojis_recentes(&self) -> Option<crate::EmojisRecentes> {
        self.banco().map(crate::EmojisRecentes::da_conta)
    }

    /// Os downloads dos anexos (4.5): as URLs assinadas e o cache (`baixar` devolve o arquivo).
    pub fn downloads(&self) -> &DownloadsRepositorio {
        &self.interno.downloads
    }

    /// Onde o "Baixar" salva (4.10; [`ConfigDoNucleo::pasta_de_downloads`]).
    pub fn pasta_de_downloads(&self) -> Option<&Path> {
        self.interno.config.pasta_de_downloads.as_deref()
    }

    /// "Limpar cache" (4.6, DSK-31; o botão das Configurações entra com o FC-804): apaga os anexos
    /// baixados e esquece as URLs assinadas. A sessão e o banco ficam.
    pub async fn limpar_cache(&self) -> Result<(), ErroDoCache> {
        tracing::info!("limpar o cache de anexos (pedido da pessoa)");
        self.interno.downloads.limpar().await
    }

    /// O `exp` do token quando faltam 15 min ou menos para ele (`None` no resto do tempo e sem
    /// sessão): a tela avisa "Sua sessão vence às hh:mm" (2.4, DSK-38).
    pub fn vencimento(&self) -> watch::Receiver<Option<OffsetDateTime>> {
        self.interno.vencimento.assinar()
    }

    /// "Sair da conta" (2.4, AUT-05; ≠ "Sair do Conversa"): o socket fecha, a sessão acaba e os
    /// dados da conta somem do computador (`crate::fim`); o `dispositivo_id` fica. Não há rota de
    /// saída no servidor, e o desktop não tem o `token_fcm` que o Kotlin limpa ao sair: nada vai
    /// ao servidor.
    pub async fn sair_da_conta(&self) {
        tracing::info!("sair da conta (pedido da pessoa)");
        self.interno.encerramento.encerrar(MotivoDoFim::Saiu).await;
    }

    /// Salva o servidor (1.13) e, se for outro com a sessão aberta, sai da conta antes (2.4): o
    /// token de um servidor não vale no outro, e os dados da conta são de lá. O mesmo servidor
    /// (escrito de outro jeito) mantém a sessão.
    pub async fn trocar_servidor(&self, config: ServerConfig) -> Result<TrocaDeServidor, ErroPreferencias> {
        let outro = self.servidor().atual().is_some_and(|anterior| anterior != config);
        if outro && self.sessao().atual().is_some() {
            tracing::info!("outro servidor com a sessão aberta: sai da conta antes");
            self.interno.encerramento.encerrar(MotivoDoFim::Saiu).await;
        }
        let repositorio = self.servidor().clone();
        // As preferências são um arquivo: fora das threads do tokio.
        tokio::task::spawn_blocking(move || repositorio.salvar(config))
            .await
            .unwrap_or_else(|erro| Err(ErroPreferencias::Arquivo(std::io::Error::other(erro))))
    }

    /// Reage aos eventos do sistema (1.18, `crate::sistema`): o socket reabre na hora ao retomar, ao
    /// desbloquear e quando a rede volta, e cada evento vai ao registro. Com o banco, o desbloqueio
    /// com o socket aberto ressincroniza (2.7). O bloqueio da sessão vai ao uso do app: bloqueada,
    /// a minha presença vai inativa e sem conversa (2.16). Com sessão e sem chamada, a regra D14
    /// fecha o socket ao suspender e ao bloquear, e reabre ao retomar e ao desbloquear (2.17).
    /// Chamar de novo troca a fonte.
    pub fn ouvir_o_sistema(&self, eventos: broadcast::Receiver<EventoDoSistema>) {
        self.interno.uso.ouvir_o_bloqueio(eventos.resubscribe());
        let tarefa = reagir_ao_sistema(
            &self.interno.rt,
            eventos,
            self.interno.tempo_real.clone(),
            self.interno.sincronizacao.clone(),
            Some(self.interno.conexao.clone()),
        );
        let antiga = self
            .interno
            .sistema
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(tarefa);
        if let Some(antiga) = antiga {
            antiga.abort();
        }
    }

    /// Troca o token que vai nas requisições, sem mexer na sessão (os testes do núcleo; o app usa a
    /// [`SessaoRepositorio`]).
    pub fn definir_token(&self, token: Option<Token>) {
        self.interno.token.definir(token);
    }
}

impl fmt::Debug for Nucleo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Nucleo")
            .field("registro", &self.registro().is_some())
            .field("servidor", &self.servidor().atual())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_clones_sao_o_mesmo_nucleo_e_rodam_no_runtime_dado() {
        let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        let nucleo = Nucleo::montar(rt.handle().clone(), ConfigDoNucleo::default()).expect("núcleo");
        let clone = nucleo.clone();
        assert!(Arc::ptr_eq(&nucleo.interno, &clone.interno));
        assert!(clone.registro().is_none());
        assert!(clone.servidor().atual().is_none());
        let tarefa = clone.rt().spawn(async { 2 + 2 });
        assert_eq!(rt.block_on(tarefa).expect("a tarefa termina"), 4);
    }
}
