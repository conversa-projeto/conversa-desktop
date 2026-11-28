//! O ativador COM do toast (IR-19, resolvida no app; CON-12, DSK-05): o que faz o "Marcar como
//! lida" e a resposta digitada no próprio toast funcionarem **também com o app fechado**.
//!
//! O app desktop sem pacote só recebe os botões em segundo plano (`activationType="background"`) e
//! o texto do `<input>` do toast por um servidor COM do `INotificationActivationCallback`:
//! - **o registro** (no `HKEY_CURRENT_USER`, pelas [`ChavesDoUsuario`]): o
//!   `Software\Classes\CLSID\{CLSID}\LocalServer32` com `"<exe>" -ToastActivated` e o
//!   `CustomActivator` do AppUserModelID (`Software\Classes\AppUserModelId\<id>`) com o CLSID
//!   ([`registrar_se_preciso`]);
//! - **a fábrica** (`CoRegisterClassObject`, numa thread própria do MTA, [`ligar`]): o Windows
//!   chama o `Activate(appUserModelId, invokedArgs, data)` dela com os argumentos do botão e os
//!   valores do `<input>`, que viram o [`ToqueNoToast`];
//! - **com o app fechado**, o COM começa o executável com o [`ARGUMENTO_DO_ATIVADOR`] (e o
//!   `-Embedding` que ele mesmo acrescenta); o app sobe na bandeja, liga a fábrica e trata o toque;
//! - **com o app aberto**, a primeira instância já ligou a fábrica e recebe o toque direto; o
//!   processo que o COM começar mesmo assim passa pela instância única: liga a fábrica, espera o
//!   toque e o repassa à primeira pelos argumentos do [`ToqueNoToast::para_repassar`].
//!
//! Os argumentos dos botões ([`argumentos_da_acao`]) dizem a ação e a conversa, porque com o app
//! fechado não há o form do toast para dizer; o [`ler_toque`] os valida (só ids positivos). O texto
//! digitado é conteúdo de mensagem: **nunca vai ao registro do app**.
//!
//! Sem o Windows, nada liga: o [`ligar`] recusa, e o toast fica como era (os botões pelo `Activated`).

use std::path::Path;

use crate::chaves_do_usuario::{ChavesDoUsuario, ErroDasChaves};
use crate::iniciar_com_o_windows::{caminho_que_serve, mesmo_comando};

/// O CLSID do ativador do Conversa (gerado para ele, fixo: o registro e o atalho o guardam).
pub const CLSID_DO_ATIVADOR: &str = "{396B42E1-AC6F-46FF-9EF5-74B7EDA1473B}";

/// O argumento com que o COM começa o app pelo toast (o do `LocalServer32`).
pub const ARGUMENTO_DO_ATIVADOR: &str = "-ToastActivated";

/// O argumento que o próprio COM acrescenta ao começar um servidor local (fica de fora).
pub const ARGUMENTO_DO_COM: &str = "-Embedding";

/// O toque repassado a outra instância: os argumentos do botão.
pub const ARGUMENTO_DO_TOQUE: &str = "--toque-do-toast=";

/// O toque repassado a outra instância: um valor do `<input>` (`<id>=<valor>`).
pub const ARGUMENTO_DA_ENTRADA: &str = "--entrada-do-toast=";

/// A chave do servidor COM (o executável que o Windows começa).
pub const CHAVE_DO_SERVIDOR: &str = "Software\\Classes\\CLSID\\{396B42E1-AC6F-46FF-9EF5-74B7EDA1473B}\\LocalServer32";

/// O valor do AppUserModelID que aponta para o CLSID do ativador.
pub const NOME_DO_ATIVADOR_NO_AUMID: &str = "CustomActivator";

/// O começo dos argumentos dos botões do toast que vão pelo ativador.
const PREFIXO_DA_ACAO: &str = "toast;acao=";
const PARAMETRO_DA_CONVERSA: &str = ";conversa=";

/// O toque num botão do toast, como o `Activate` o entrega: os argumentos do botão e os valores
/// dos campos (`<input id>` → texto).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToqueNoToast {
    pub argumentos: String,
    pub entradas: Vec<(String, String)>,
}

impl ToqueNoToast {
    /// O valor do campo `id`.
    pub fn entrada(&self, id: &str) -> Option<&str> {
        self.entradas
            .iter()
            .find(|(chave, _)| chave == id)
            .map(|(_, valor)| valor.as_str())
    }

    /// Os argumentos que levam o toque a outra instância (pela instância única, que repassa uma
    /// lista de textos, sem passar pelo *shell*).
    pub fn para_repassar(&self) -> Vec<String> {
        let mut argumentos = vec![format!("{ARGUMENTO_DO_TOQUE}{}", self.argumentos)];
        argumentos.extend(
            self.entradas
                .iter()
                .filter(|(id, _)| id_de_campo_valido(id))
                .map(|(id, valor)| format!("{ARGUMENTO_DA_ENTRADA}{id}={valor}")),
        );
        argumentos
    }

    /// O argumento de um toque repassado, se é um (o resto da lista fica com quem chama).
    pub(crate) fn ler_argumento(&mut self, argumento: &str) -> bool {
        if let Some(argumentos) = argumento.strip_prefix(ARGUMENTO_DO_TOQUE) {
            argumentos.clone_into(&mut self.argumentos);
            return true;
        }
        if let Some(entrada) = argumento.strip_prefix(ARGUMENTO_DA_ENTRADA) {
            if let Some((id, valor)) = entrada.split_once('=')
                && id_de_campo_valido(id)
            {
                self.entradas.push((id.to_owned(), valor.to_owned()));
            }
            return true;
        }
        false
    }
}

/// O identificador de um campo: letras, dígitos, `_` e `-` (o `=` separa o valor no repasse).
fn id_de_campo_valido(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// As ações que vão pelo ativador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoDoToast {
    /// "Marcar como lida": sem abrir a janela.
    MarcarComoLida,
    /// "Responder": o texto do campo vai pela fila de envio; sem texto, a conversa abre.
    Responder,
}

impl AcaoDoToast {
    fn nome(self) -> &'static str {
        match self {
            Self::MarcarComoLida => "lida",
            Self::Responder => "responder",
        }
    }
}

/// O que um toque pede, já validado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoDoToque {
    pub acao: AcaoDoToast,
    pub conversa_id: i64,
    /// O texto do campo, sem os espaços das pontas; `None`: vazio ou sem campo.
    pub texto: Option<String>,
}

/// Os argumentos do botão da `acao` no toast da conversa (`toast;acao=lida;conversa=42`); `None`
/// para o id ≤ 0.
pub fn argumentos_da_acao(acao: AcaoDoToast, conversa_id: i64) -> Option<String> {
    (conversa_id > 0).then(|| format!("{PREFIXO_DA_ACAO}{}{PARAMETRO_DA_CONVERSA}{conversa_id}", acao.nome()))
}

/// O pedido do toque, com o texto do campo `campo` (só no "Responder"); `None` se os argumentos
/// não são de um botão do ativador ou estão fora do formato.
pub fn ler_toque(toque: &ToqueNoToast, campo: &str) -> Option<PedidoDoToque> {
    let resto = toque.argumentos.strip_prefix(PREFIXO_DA_ACAO)?;
    let (nome, id) = resto.split_once(PARAMETRO_DA_CONVERSA)?;
    let acao = [AcaoDoToast::MarcarComoLida, AcaoDoToast::Responder]
        .into_iter()
        .find(|acao| acao.nome() == nome)?;
    if !id.bytes().all(|b| b.is_ascii_digit()) || id.starts_with('0') {
        return None;
    }
    let conversa_id = id.parse::<i64>().ok()?;
    let texto = match acao {
        AcaoDoToast::Responder => toque
            .entrada(campo)
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned),
        AcaoDoToast::MarcarComoLida => None,
    };
    Some(PedidoDoToque {
        acao,
        conversa_id,
        texto,
    })
}

/// A chave do AppUserModelID no registro do usuário.
pub fn chave_do_aumid(app_id: &str) -> String {
    format!("Software\\Classes\\AppUserModelId\\{app_id}")
}

/// O comando que o COM executa: `"<exe>" -ToastActivated`. `None` se o caminho não serve.
pub fn comando_do_ativador(exe: &Path) -> Option<String> {
    let caminho = caminho_que_serve(exe)?;
    Some(format!("\"{caminho}\" {ARGUMENTO_DO_ATIVADOR}"))
}

/// Como estava o ativador no registro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoDoAtivador {
    /// Faltava (o servidor ou o `CustomActivator`) e foi gravado.
    Gravado,
    /// Já era deste executável.
    DesteExecutavel,
    /// O servidor é de outro executável, que existe (o do instalador): fica; o `CustomActivator`
    /// é conferido.
    DeOutroExecutavel,
}

/// Grava o ativador para o `exe` e o `app_id` quando falta ou aponta para um executável que não
/// existe mais (`existe`: o `Path::exists` no app, um falso nos testes). Devolve a situação.
pub fn registrar_se_preciso(
    chaves: &dyn ChavesDoUsuario,
    exe: &Path,
    app_id: &str,
    existe: &dyn Fn(&Path) -> bool,
) -> Result<SituacaoDoAtivador, ErroDoAtivador> {
    let comando = comando_do_ativador(exe).ok_or(ErroDoAtivador::CaminhoInvalido)?;
    let mut situacao = match chaves.ler(CHAVE_DO_SERVIDOR, "")? {
        Some(gravado) if mesmo_comando(&gravado, &comando) => SituacaoDoAtivador::DesteExecutavel,
        Some(gravado) if executavel_do_comando(&gravado).is_some_and(|outro| existe(Path::new(outro))) => {
            SituacaoDoAtivador::DeOutroExecutavel
        }
        _ => {
            chaves.gravar(CHAVE_DO_SERVIDOR, "", &comando)?;
            SituacaoDoAtivador::Gravado
        }
    };
    let aumid = chave_do_aumid(app_id);
    let ativador = chaves.ler(&aumid, NOME_DO_ATIVADOR_NO_AUMID)?;
    if !ativador.is_some_and(|clsid| clsid.eq_ignore_ascii_case(CLSID_DO_ATIVADOR)) {
        chaves.gravar(&aumid, NOME_DO_ATIVADOR_NO_AUMID, CLSID_DO_ATIVADOR)?;
        if situacao == SituacaoDoAtivador::DesteExecutavel {
            situacao = SituacaoDoAtivador::Gravado;
        }
    }
    Ok(situacao)
}

/// O executável de um comando gravado: o que está entre as primeiras aspas, ou até o espaço.
fn executavel_do_comando(comando: &str) -> Option<&str> {
    let comando = comando.trim_start();
    let exe = match comando.strip_prefix('"') {
        Some(resto) => resto.split_once('"')?.0,
        None => comando.split_whitespace().next()?,
    };
    (!exe.is_empty()).then_some(exe)
}

/// Por que o ativador não ligou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoAtivador {
    /// O caminho do executável não serve (vazio, relativo ou com aspas).
    CaminhoInvalido,
    /// O registro recusou.
    Registro(ErroDasChaves),
    /// O COM recusou a fábrica (ou não há COM: fora do Windows).
    Com(String),
}

impl std::fmt::Display for ErroDoAtivador {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CaminhoInvalido => f.write_str("o caminho do executável não serve para o ativador do toast"),
            Self::Registro(erro) => erro.fmt(f),
            Self::Com(erro) => write!(f, "o ativador do toast não ligou: {erro}"),
        }
    }
}

impl std::error::Error for ErroDoAtivador {}

impl From<ErroDasChaves> for ErroDoAtivador {
    fn from(erro: ErroDasChaves) -> Self {
        Self::Registro(erro)
    }
}

/// Quem recebe o toque (de uma thread do COM).
pub type AoTocarNoToast = Box<dyn Fn(ToqueNoToast) + Send + Sync + 'static>;

/// A fábrica ligada: enquanto ela vive, o Windows entrega os toques a este processo; ao soltar, a
/// fábrica sai do COM e a thread dela acaba.
pub struct AtivadorLigado {
    #[cfg(windows)]
    parar: Option<std::sync::mpsc::Sender<()>>,
    #[cfg(windows)]
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for AtivadorLigado {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            drop(self.parar.take());
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }
}

/// Liga a fábrica do ativador (o `CoRegisterClassObject`, numa thread própria do MTA): os toques
/// chegam ao `ao_tocar`, numa thread do COM.
pub fn ligar(ao_tocar: AoTocarNoToast) -> Result<AtivadorLigado, ErroDoAtivador> {
    #[cfg(windows)]
    {
        imp::ligar(ao_tocar)
    }
    #[cfg(not(windows))]
    {
        drop(ao_tocar);
        Err(ErroDoAtivador::Com("só no Windows".into()))
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::sync::{Arc, mpsc};

    use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_POINTER};
    use windows::Win32::System::Com::{
        CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED, CoInitializeEx, CoRegisterClassObject, CoRevokeClassObject,
        CoUninitialize, IClassFactory, IClassFactory_Impl, REGCLS_MULTIPLEUSE,
    };
    use windows::Win32::UI::Notifications::{
        INotificationActivationCallback, INotificationActivationCallback_Impl, NOTIFICATION_USER_INPUT_DATA,
    };
    use windows::core::{BOOL, GUID, IUnknown, Interface, PCWSTR, Ref};

    use super::{AoTocarNoToast, AtivadorLigado, CLSID_DO_ATIVADOR, ErroDoAtivador, ToqueNoToast};

    type Destino = Arc<AoTocarNoToast>;

    /// O `INotificationActivationCallback`: o toque vira o [`ToqueNoToast`].
    #[windows_core::implement(INotificationActivationCallback)]
    struct Ativador {
        destino: Destino,
    }

    impl INotificationActivationCallback_Impl for Ativador_Impl {
        fn Activate(
            &self,
            _app_id: &PCWSTR,
            argumentos: &PCWSTR,
            dados: *const NOTIFICATION_USER_INPUT_DATA,
            quantos: u32,
        ) -> windows::core::Result<()> {
            // SAFETY: o Windows passa os textos e a lista válidos durante a chamada (`quantos`
            // itens em `dados`); o nulo é conferido antes.
            let toque = unsafe {
                let argumentos = if argumentos.is_null() {
                    String::new()
                } else {
                    argumentos.to_string().unwrap_or_default()
                };
                let entradas = if dados.is_null() || quantos == 0 {
                    Vec::new()
                } else {
                    std::slice::from_raw_parts(dados, quantos as usize)
                        .iter()
                        .filter(|d| !d.Key.is_null() && !d.Value.is_null())
                        .filter_map(|d| Some((d.Key.to_string().ok()?, d.Value.to_string().ok()?)))
                        .collect()
                };
                ToqueNoToast { argumentos, entradas }
            };
            tracing::info!(campos = toque.entradas.len(), "o ativador recebeu um toque no toast");
            (self.destino)(toque);
            Ok(())
        }
    }

    /// A fábrica que o COM pede ao ativar.
    #[windows_core::implement(IClassFactory)]
    struct Fabrica {
        destino: Destino,
    }

    impl IClassFactory_Impl for Fabrica_Impl {
        fn CreateInstance(
            &self,
            externo: Ref<IUnknown>,
            iid: *const GUID,
            saida: *mut *mut c_void,
        ) -> windows::core::Result<()> {
            if iid.is_null() || saida.is_null() {
                return Err(E_POINTER.into());
            }
            // SAFETY: `saida` foi conferido acima.
            unsafe { *saida = std::ptr::null_mut() };
            if !externo.is_null() {
                return Err(CLASS_E_NOAGGREGATION.into());
            }
            let ativador: INotificationActivationCallback = Ativador {
                destino: Arc::clone(&self.destino),
            }
            .into();
            // SAFETY: `iid` e `saida` válidos (conferidos); o `query` faz o `AddRef` do que volta.
            unsafe { ativador.query(iid, saida).ok() }
        }

        fn LockServer(&self, _travar: BOOL) -> windows::core::Result<()> {
            Ok(())
        }
    }

    fn clsid() -> Result<GUID, ErroDoAtivador> {
        GUID::try_from(CLSID_DO_ATIVADOR.trim_matches(|c| c == '{' || c == '}'))
            .map_err(|e| ErroDoAtivador::Com(format!("o CLSID não serve: {e:?}")))
    }

    pub(super) fn ligar(ao_tocar: AoTocarNoToast) -> Result<AtivadorLigado, ErroDoAtivador> {
        let clsid = clsid()?;
        let destino: Destino = Arc::new(ao_tocar);
        let (ligou, resultado) = mpsc::channel::<Result<(), String>>();
        let (parar, esperar) = mpsc::channel::<()>();
        let thread = std::thread::Builder::new()
            .name("ativador-do-toast".into())
            .spawn(move || {
                // SAFETY: COM nesta thread, do começo ao fim dela; a fábrica sai antes do
                // `CoUninitialize`.
                unsafe {
                    if let Err(erro) = CoInitializeEx(None, COINIT_MULTITHREADED).ok() {
                        let _ = ligou.send(Err(erro.message()));
                        return;
                    }
                    let fabrica: IClassFactory = Fabrica { destino }.into();
                    match CoRegisterClassObject(&clsid, &fabrica, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE) {
                        Ok(cookie) => {
                            let _ = ligou.send(Ok(()));
                            // Até o `AtivadorLigado` sair (o canal fecha).
                            let _ = esperar.recv();
                            let _ = CoRevokeClassObject(cookie);
                        }
                        Err(erro) => {
                            let _ = ligou.send(Err(erro.message()));
                        }
                    }
                    drop(fabrica);
                    CoUninitialize();
                }
            })
            .map_err(|e| ErroDoAtivador::Com(e.to_string()))?;
        match resultado.recv() {
            Ok(Ok(())) => Ok(AtivadorLigado {
                parar: Some(parar),
                thread: Some(thread),
            }),
            Ok(Err(erro)) => {
                let _ = thread.join();
                Err(ErroDoAtivador::Com(erro))
            }
            Err(_) => {
                let _ = thread.join();
                Err(ErroDoAtivador::Com("a thread do ativador parou".into()))
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use std::path::PathBuf;

    use super::*;
    use crate::chaves_do_usuario::falso::ChavesNaMemoria;

    fn toque(argumentos: &str, entradas: &[(&str, &str)]) -> ToqueNoToast {
        ToqueNoToast {
            argumentos: argumentos.into(),
            entradas: entradas.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
        }
    }

    #[test]
    fn os_argumentos_dos_botoes_vao_e_voltam() {
        let lida = argumentos_da_acao(AcaoDoToast::MarcarComoLida, 42).expect("id positivo");
        assert_eq!(lida, "toast;acao=lida;conversa=42");
        assert_eq!(
            ler_toque(&toque(&lida, &[("resposta", "ignorado")]), "resposta"),
            Some(PedidoDoToque {
                acao: AcaoDoToast::MarcarComoLida,
                conversa_id: 42,
                texto: None,
            })
        );
        let responder = argumentos_da_acao(AcaoDoToast::Responder, i64::MAX).expect("id positivo");
        assert_eq!(
            ler_toque(&toque(&responder, &[("resposta", "  até já \n")]), "resposta"),
            Some(PedidoDoToque {
                acao: AcaoDoToast::Responder,
                conversa_id: i64::MAX,
                texto: Some("até já".into()),
            })
        );
        // Sem texto (o campo vazio, só espaços, ou outro campo): o "Responder" sem texto.
        for entradas in [&[][..], &[("resposta", "   ")][..], &[("outro", "oi")][..]] {
            let lido = ler_toque(&toque(&responder, entradas), "resposta").expect("o responder");
            assert_eq!(lido.texto, None, "{entradas:?}");
        }
        assert_eq!(argumentos_da_acao(AcaoDoToast::Responder, 0), None);
        assert_eq!(argumentos_da_acao(AcaoDoToast::MarcarComoLida, -1), None);
    }

    #[test]
    fn os_argumentos_ruins_nao_sao_um_toque() {
        for ruim in [
            "",
            "lida",
            "responder",
            "clique",
            "conversa://conversa/42",
            "toast;acao=lida",
            "toast;acao=apagar;conversa=42",
            "toast;acao=lida;conversa=",
            "toast;acao=lida;conversa=0",
            "toast;acao=lida;conversa=042",
            "toast;acao=lida;conversa=-4",
            "toast;acao=lida;conversa=+4",
            "toast;acao=lida;conversa=4x",
            "toast;acao=lida;conversa=99999999999999999999",
            "TOAST;acao=lida;conversa=4",
        ] {
            assert_eq!(ler_toque(&toque(ruim, &[]), "resposta"), None, "{ruim:?}");
        }
    }

    #[test]
    fn o_toque_repassado_volta_igual_e_o_campo_ruim_fica_de_fora() {
        let original = toque(
            "toast;acao=responder;conversa=42",
            &[("resposta", "a=b --minimizado \"x\""), ("ruim=id", "fora")],
        );
        let argumentos = original.para_repassar();
        assert_eq!(
            argumentos,
            [
                "--toque-do-toast=toast;acao=responder;conversa=42",
                "--entrada-do-toast=resposta=a=b --minimizado \"x\"",
            ]
        );
        let mut lido = ToqueNoToast::default();
        for argumento in &argumentos {
            assert!(lido.ler_argumento(argumento), "{argumento}");
        }
        assert_eq!(
            lido,
            toque(
                "toast;acao=responder;conversa=42",
                &[("resposta", "a=b --minimizado \"x\"")]
            )
        );
        assert!(!lido.ler_argumento("--minimizado"));
        assert!(
            lido.ler_argumento("--entrada-do-toast=sem-valor"),
            "é do toque, mesmo ruim"
        );
        assert_eq!(lido.entradas.len(), 1, "o ruim não entra");
    }

    #[cfg(windows)]
    fn exe() -> PathBuf {
        PathBuf::from(r"C:\Programas\Conversa\conversa.exe")
    }

    // Os caminhos são do Windows (o `C:\…` só é absoluto lá).
    #[cfg(windows)]
    #[test]
    fn o_registro_grava_o_servidor_e_o_custom_activator_uma_vez() {
        let chaves = ChavesNaMemoria::default();
        let existe = |_: &Path| true;
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), "Conversa.Desktop", &existe),
            Ok(SituacaoDoAtivador::Gravado)
        );
        assert_eq!(
            chaves.ler(CHAVE_DO_SERVIDOR, ""),
            Ok(Some(r#""C:\Programas\Conversa\conversa.exe" -ToastActivated"#.into()))
        );
        assert_eq!(
            chaves.ler(r"Software\Classes\AppUserModelId\Conversa.Desktop", "CustomActivator"),
            Ok(Some(CLSID_DO_ATIVADOR.into()))
        );
        let antes = chaves.todos();
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), "Conversa.Desktop", &existe),
            Ok(SituacaoDoAtivador::DesteExecutavel)
        );
        assert_eq!(chaves.todos(), antes, "nada muda");
    }

    #[cfg(windows)]
    #[test]
    fn o_de_outro_executavel_fica_e_o_quebrado_e_trocado() {
        let chaves = ChavesNaMemoria::default();
        let outro = r#""D:\Outro\conversa.exe" -ToastActivated"#;
        chaves.gravar(CHAVE_DO_SERVIDOR, "", outro).expect("grava");
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), "Conversa.Desktop", &|_| true),
            Ok(SituacaoDoAtivador::DeOutroExecutavel)
        );
        assert_eq!(chaves.ler(CHAVE_DO_SERVIDOR, ""), Ok(Some(outro.into())));
        assert_eq!(
            registrar_se_preciso(&chaves, &exe(), "Conversa.Desktop", &|_| false),
            Ok(SituacaoDoAtivador::Gravado)
        );
        assert_eq!(
            chaves.ler(CHAVE_DO_SERVIDOR, ""),
            Ok(Some(r#""C:\Programas\Conversa\conversa.exe" -ToastActivated"#.into()))
        );
        assert_eq!(
            registrar_se_preciso(&chaves, Path::new("conversa.exe"), "Conversa.Desktop", &|_| true),
            Err(ErroDoAtivador::CaminhoInvalido)
        );
    }
}
