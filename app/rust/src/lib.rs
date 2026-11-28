//! Conversa: o aplicativo. Criado pela IDE do Aylis (o código é seu; o que a IDE refaz fica
//! em `generated/`).

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[path = "../generated/mod.rs"]
pub mod generated;

/// A ligação das telas com o núcleo: o estado da tela, a ponte e os ViewModels (TODO 1.5).
pub mod telas;

/// Os componentes base: avatar, diálogos, faixa de aviso e estados (TODO 1.6).
pub mod componentes;

/// Os textos que a tela mostra para os erros do núcleo (TODO 1.7: o certificado recusado).
pub mod mensagens;

use std::sync::Arc;

use conversa_dados::Nucleo;
use conversa_sistema::EventosDoSistema;

/// O AppUserModelID do Conversa (TODO 1.17): o nome com que o Windows agrupa as janelas na barra de
/// tarefas e mostra os toasts. A Etapa 5 põe o mesmo no `app_id` das notificações, e a Etapa 9 no
/// atalho do instalador.
pub const AUMID: &str = "Conversa.Desktop";

/// O nome da instância única: o *mutex* `Local\Conversa.Desktop`, um por sessão do Windows
/// (`conversa_sistema::instancia`).
pub const NOME_DA_INSTANCIA: &str = "Conversa.Desktop";

/// O nome da instância deste processo: o [`NOME_DA_INSTANCIA`]. Só no build de desenvolvimento a
/// variável `CONVERSA_INSTANCIA` troca o nome: o teste `instancia_unica` abre o executável como a
/// segunda instância de uma primeira só dele, sem esbarrar num Conversa aberto. No publicado, nunca.
pub fn nome_da_instancia() -> String {
    if cfg!(debug_assertions) {
        let do_teste = std::env::var("CONVERSA_INSTANCIA").ok();
        if let Some(nome) = do_teste.filter(|n| !n.trim().is_empty()) {
            return nome;
        }
    }
    NOME_DA_INSTANCIA.to_string()
}

/// Liga os eventos do sistema (TODO 1.18) e os entrega ao `nucleo`: a thread do
/// `conversa-sistema` avisa, e o núcleo reabre o socket na hora ao retomar, ao desbloquear e quando
/// a rede volta. O bloqueio da sessão e os segundos sem entrada (o `GetLastInputInfo`) vão à minha
/// presença (2.16); o "não incomodar", a apresentação e a tela cheia, ao "Não perturbe" (5.10). O
/// que volta fica guardado enquanto o app roda (largar desliga a thread). Sem
/// os eventos o app segue: a reconexão fica com o *backoff* e o *ping*, e a presença nunca fica
/// parada.
pub fn ouvir_o_sistema(nucleo: &Nucleo) -> Option<Arc<dyn EventosDoSistema>> {
    match conversa_sistema::eventos::ligar() {
        Ok(sistema) => {
            nucleo.ouvir_o_sistema(sistema.assinar());
            // Fraca: o núcleo não segura a thread dos eventos depois que o `main` a solta.
            let fonte = Arc::downgrade(&sistema);
            nucleo.medir_a_entrada(Arc::new(move || {
                fonte.upgrade().and_then(|sistema| sistema.segundos_sem_entrada())
            }));
            // O "não incomodar", a apresentação e a tela cheia do Windows calam o app (5.10).
            let fonte = Arc::downgrade(&sistema);
            nucleo.nao_perturbe().ouvir_o_windows(Arc::new(move || {
                fonte
                    .upgrade()
                    .map_or(conversa_modelo::sistema::Atencao::Livre, |sistema| sistema.atencao())
            }));
            Some(sistema)
        }
        Err(erro) => {
            tracing::warn!(%erro, "os eventos do sistema não ligaram: a reconexão fica com o backoff");
            None
        }
    }
}

/// Cria o aplicativo: tema, idioma, assets e os forms marcados como "criar no início",
/// com os handlers de todos os forms registrados. Sem o núcleo: para os testes de tela que não
/// precisam dele (o `main` usa o [`app_com`]).
///
/// No desenvolvimento os arquivos vêm da pasta do projeto; no aplicativo publicado,
/// de dentro do executável.
pub fn app() -> Result<aylis::Application, aylis::Error> {
    montar(None)
}

/// O aplicativo com o núcleo (doc 07 §3.8): as telas o pegam do `Ui` com [`telas::nucleo`].
pub fn app_com(nucleo: Nucleo) -> Result<aylis::Application, aylis::Error> {
    montar(Some(nucleo))
}

/// O microfone (4.9) e a câmera (4.24) do computador, só no app de verdade (o `main`). Sem isto, o
/// app não tem nenhum (os testes põem os falsos): um teste nunca abre o microfone nem a câmera por
/// engano.
pub fn usar_os_aparelhos_do_sistema(ui: &mut aylis::prelude::Ui) {
    // O microfone escolhido nas Configurações (8.20), com o núcleo; sem ele, o padrão.
    let gravacao = match telas::nucleo(ui) {
        Some(nucleo) => telas::chat::gravacao::ConfigDaGravacao::escolhido(nucleo.perifericos().clone()),
        None => telas::chat::gravacao::ConfigDaGravacao::do_sistema(),
    };
    // O som dos vídeos da câmera (ANX-20) pelo mesmo microfone.
    let microfone = gravacao.microfone.clone();
    telas::chat::gravacao::usar_na_gravacao(ui, gravacao);
    telas::camera::usar_na_camera(ui, telas::camera::ConfigDaCamera::do_sistema(microfone));
    // A lista dos periféricos (8.20) e as permissões do Windows (8.9).
    telas::configuracoes::dispositivos::usar_a_lista(
        ui,
        std::sync::Arc::new(telas::configuracoes::dispositivos::PerifericosDoSistema),
    );
    telas::permissoes::usar_o_leitor(ui, conversa_sistema::permissoes::do_sistema(AUMID));
}

fn montar(nucleo: Option<Nucleo>) -> Result<aylis::Application, aylis::Error> {
    let mut app = aylis::Application::bundled(aylis::include_project!())?;
    // Antes do registro dos forms: o principal já existe, e a instância dele nasce no `register`.
    app.ui.extension::<telas::NucleoDoApp>().0 = nucleo;
    // As classes do app (o `AvatarConversa`). Os forms do JSON não as usam (a tela cria pelo
    // código: `componentes::avatar`), então vir depois dos forms do início não atrapalha.
    componentes::registrar(&mut app.ui);
    // O tema guardado (8.13) antes do primeiro form: a janela já nasce nele.
    telas::configuracoes::tema::ligacao::preparar(&mut app.ui);
    // O zoom guardado (8.21) e as teclas dele, também antes do primeiro form.
    telas::principal::zoom::preparar(&mut app.ui);
    generated::register(&mut app.ui);
    Ok(app)
}

/// Android: a NativeActivity carrega a biblioteca e chama esta função.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: aylis::platform::android::AndroidApp) {
    aylis::run_android(android, app);
}

/// Navegador: a página chama esta função depois de carregar o WebAssembly.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn aylis_start() {
    aylis::run_web(app);
}
