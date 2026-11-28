//! Conversa: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use conversa_dados::{ConfigDoAudio, ConfigDoNucleo, Nucleo};
use conversa_registro::{Registro, resumo_do_erro, resumo_do_erro_dyn};
use conversa_sistema::{Inicio, InstanciaUnica, OutraInstancia};

/// Quanto o fim do app espera as tarefas do núcleo terminarem.
const ESPERA_NO_FIM: Duration = Duration::from_secs(2);

/// Quanto a instância que o COM começou para um toque no toast (com o Conversa já aberto) espera o
/// toque chegar à fábrica antes de sair sem repassar nada (IR-19).
const ESPERA_DO_TOQUE: Duration = Duration::from_secs(10);

/// O som de mensagem do web (`public/notification.mp3`, TODO 5.2), nos recursos do app.
const SOM_DE_MENSAGEM: &[u8] = include_bytes!("../../assets/sons/notification.mp3");

/// O toque da chamada recebida e o "chamando" de quem liga (os do web, TODO 5.2), em laço (6.7).
const TOQUE_DA_CHAMADA: &[u8] = include_bytes!("../../assets/sons/toque.mp3");
const SOM_DE_CHAMANDO: &[u8] = include_bytes!("../../assets/sons/chamando.mp3");
/// O "aguardando a conexão" do web (`public/aguardando.mp3`, do `17c49a4`): depois de atender,
/// até o primeiro áudio chegar ou 10 s (6.23).
const SOM_DE_AGUARDANDO: &[u8] = include_bytes!("../../assets/sons/aguardando.mp3");

/// A ordem do começo (doc 07 D7, TODO 1.5, 1.17 e 1.18): o registro; o AppUserModelID e a
/// instância única (a segunda instância repassa e sai aqui, antes do núcleo: nunca dois sockets);
/// o `tokio`, o núcleo, os eventos do sistema e, por último, o Aylis na thread principal. No fim,
/// o contrário.
fn main() -> ExitCode {
    // O registro antes de tudo: o que der errado daqui em diante fica no arquivo.
    let registro = match Registro::iniciar() {
        Ok(registro) => Some(registro),
        Err(erro) => {
            eprintln!("Conversa: o registro do app não ligou: {erro}");
            None
        }
    };
    let saida = comecar(registro.clone());
    if let Some(registro) = registro {
        registro.descarregar();
    }
    saida
}

fn comecar(registro: Option<Registro>) -> ExitCode {
    // Antes de qualquer janela: o Windows lê o AppUserModelID ao criar o botão na barra de tarefas.
    if let Err(erro) = conversa_sistema::processo::marcar_aumid(conversa::AUMID) {
        tracing::warn!(%erro, "o AppUserModelID não foi marcado");
    }
    let instancia = match InstanciaUnica::tentar(&conversa::nome_da_instancia()) {
        Ok(Inicio::Primeira(instancia)) => Some(instancia),
        Ok(Inicio::JaAberta(outra)) => return repassar(&outra),
        // Sem a instância única o app ainda abre (melhor que não abrir); fica no registro.
        Err(erro) => {
            tracing::warn!(%erro, "a instância única não ligou: o app abre sem ela");
            None
        }
    };
    // O "Sair do Conversa" da Jump List (9.10) com o app fechado (a lista fica no botão fixado):
    // não há o que fechar, e nada abre (nem o núcleo, nem a janela).
    if conversa_sistema::argumentos::ArgumentosDoApp::ler(&argumentos_do_processo()).sair {
        tracing::info!("o \"Sair do Conversa\" da Jump List com o app fechado: nada abre");
        return ExitCode::SUCCESS;
    }
    rodar(registro, instancia.as_ref())
}

/// Já há um Conversa aberto nesta sessão do Windows: os argumentos vão para ele, que vem para a
/// frente, e esta instância sai sem montar o núcleo (nenhum socket, nenhuma janela).
fn repassar(outra: &OutraInstancia) -> ExitCode {
    let argumentos = argumentos_do_processo();
    if conversa_sistema::argumentos::ArgumentosDoApp::ler(&argumentos).ativador {
        return repassar_o_toque(outra);
    }
    match outra.repassar(&argumentos) {
        Ok(()) => {
            tracing::info!(
                argumentos = argumentos.len(),
                "o Conversa já estava aberto nesta sessão: a janela dele vem para a frente"
            );
            ExitCode::SUCCESS
        }
        Err(erro) => {
            tracing::warn!(%erro, "o Conversa já estava aberto nesta sessão e não atendeu: esta instância sai");
            ExitCode::FAILURE
        }
    }
}

/// O COM começou esta instância para um toque no toast (o `-ToastActivated`, IR-19), mas o Conversa
/// já estava aberto sem a fábrica ligada (a corrida do começo, ou a fábrica que não ligou): esta
/// liga a fábrica, espera o toque e o repassa à primeira pela instância única, sem núcleo nem
/// janela. Sem toque em [`ESPERA_DO_TOQUE`], sai sem repassar nada. O texto digitado não vai ao
/// registro do app.
fn repassar_o_toque(outra: &OutraInstancia) -> ExitCode {
    let (enviar, receber) = std::sync::mpsc::channel();
    let ativador = conversa_sistema::ativador::ligar(Box::new(move |toque| {
        let _ = enviar.send(toque);
    }));
    let _ativador = match ativador {
        Ok(ativador) => ativador,
        Err(erro) => {
            tracing::warn!(%erro, "o toque no toast com o Conversa já aberto: a fábrica não ligou");
            return ExitCode::FAILURE;
        }
    };
    let Ok(toque) = receber.recv_timeout(ESPERA_DO_TOQUE) else {
        tracing::info!("o COM começou o Conversa para um toque no toast, e nenhum chegou: esta instância sai");
        return ExitCode::SUCCESS;
    };
    match outra.repassar(&toque.para_repassar()) {
        Ok(()) => {
            tracing::info!("o toque no toast foi repassado ao Conversa já aberto");
            ExitCode::SUCCESS
        }
        Err(erro) => {
            tracing::warn!(%erro, "o Conversa já estava aberto e não recebeu o toque no toast");
            ExitCode::FAILURE
        }
    }
}

/// O ativador COM do toast no registro do usuário (IR-19, resolvida no app): o `LocalServer32`
/// deste executável (o de outro que existe, o do instalador, fica) e o `CustomActivator` do
/// AppUserModelID. Poucos valores, antes da janela. A instância de teste (o `CONVERSA_INSTANCIA`)
/// não mexe e fica sem o ativador (a fábrica é a do app de verdade). No registro do app, só a
/// situação (o caminho tem o nome do usuário).
fn registrar_o_ativador() -> bool {
    if conversa::nome_da_instancia() != conversa::NOME_DA_INSTANCIA {
        tracing::info!("instância de teste: o ativador do toast fica desligado");
        return false;
    }
    let Some(chaves) = conversa_sistema::chaves_do_usuario::do_sistema() else {
        return false;
    };
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(erro) => {
            tracing::warn!(erro = %resumo_do_erro(&erro), "sem o caminho do executável: o ativador do toast fica desligado");
            return false;
        }
    };
    let existe = |caminho: &std::path::Path| caminho.exists();
    match conversa_sistema::ativador::registrar_se_preciso(chaves.as_ref(), &exe, conversa::AUMID, &existe) {
        Ok(situacao) => {
            tracing::info!(?situacao, "o ativador do toast foi conferido no Windows");
            true
        }
        Err(erro) => {
            tracing::warn!(%erro, "o ativador do toast não foi registrado no Windows");
            false
        }
    }
}

/// Liga a fábrica do ativador (IR-19): o toque no toast volta à tela pelo `Poster`.
fn ligar_o_ativador(ui: &aylis::prelude::Ui) -> Option<conversa_sistema::ativador::AtivadorLigado> {
    let poster = ui.poster();
    let ligado = conversa_sistema::ativador::ligar(Box::new(move |toque| {
        poster.post(move |ui| conversa::telas::toasts::ativacao::ao_tocar(ui, toque));
    }));
    match ligado {
        Ok(ativador) => {
            tracing::info!("o ativador do toast está ligado");
            Some(ativador)
        }
        Err(erro) => {
            tracing::warn!(%erro, "o ativador do toast não ligou: os botões do toast ficam pelo app aberto");
            None
        }
    }
}

/// Os argumentos deste processo, sem o nome do executável (vêm de fora: validados por quem usa).
fn argumentos_do_processo() -> Vec<String> {
    std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect()
}

/// Grava o `conversa://` no `HKEY_CURRENT_USER\Software\Classes` (5.8; o contorno da IR-17) quando
/// falta ou aponta para um executável que não existe mais; o de outro executável que existe (o
/// instalador, Etapa 9) fica. Num `spawn_blocking` (o registro do Windows é disco). A instância de
/// teste (o `CONVERSA_INSTANCIA` do build de desenvolvimento) não mexe. No registro do app, só a
/// situação (o caminho tem o nome do usuário).
fn registrar_o_protocolo(rt: &tokio::runtime::Runtime) {
    if conversa::nome_da_instancia() != conversa::NOME_DA_INSTANCIA {
        tracing::info!("instância de teste: o conversa:// fica como está");
        return;
    }
    let Some(chaves) = conversa_sistema::chaves_do_usuario::do_sistema() else {
        return;
    };
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(erro) => {
            tracing::warn!(erro = %resumo_do_erro(&erro), "sem o caminho do executável: o conversa:// fica como está");
            return;
        }
    };
    rt.spawn_blocking(move || {
        let existe = |caminho: &std::path::Path| caminho.exists();
        match conversa_sistema::protocolo::registrar_se_preciso(chaves.as_ref(), &exe, &existe) {
            Ok(antes) => tracing::info!(?antes, "o conversa:// foi conferido no Windows"),
            Err(erro) => tracing::warn!(%erro, "o conversa:// não foi registrado no Windows"),
        }
    });
}

/// A aba Inicialização das Configurações (5.7, 8.2) liga e desliga o `Run` do Windows pelas chaves
/// do `HKEY_CURRENT_USER` e o executável de agora. A instância de teste (o `CONVERSA_INSTANCIA`)
/// não recebe as chaves, como no `conversa://`: a chave fica desligada, e o valor do app de
/// verdade fica como está. No registro do app, só a situação (o caminho tem o nome do usuário).
fn usar_as_chaves_do_iniciar(ui: &mut aylis::prelude::Ui) {
    if conversa::nome_da_instancia() != conversa::NOME_DA_INSTANCIA {
        tracing::info!("instância de teste: o iniciar com o Windows fica como está");
        return;
    }
    let Some(chaves) = conversa_sistema::chaves_do_usuario::do_sistema() else {
        return;
    };
    match std::env::current_exe() {
        Ok(exe) => conversa::telas::configuracoes::ligacao::usar_as_chaves(ui, chaves, exe),
        Err(erro) => {
            tracing::warn!(erro = %resumo_do_erro(&erro), "sem o caminho do executável: o iniciar com o Windows fica desligado");
        }
    }
}

/// A primeira instância: a janela de mensagens dela (`instancia`) é atendida pelo laço do Aylis,
/// nesta mesma thread, e o pedido de outra instância volta à tela pelo `Poster`.
fn rodar(registro: Option<Registro>, instancia: Option<&InstanciaUnica>) -> ExitCode {
    // O tokio nas threads dele: rede, disco e o que espera nunca rodam na thread da tela.
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("tokio")
        .build()
    {
        Ok(rt) => rt,
        Err(erro) => {
            tracing::error!(erro = %resumo_do_erro(&erro), "o runtime do tokio não abriu");
            return ExitCode::FAILURE;
        }
    };
    // O núcleo: as preferências (o servidor salvo), o TLS do sistema, o cliente HTTP, a sessão e
    // o computador que vai no `PATCH /dispositivo` de cada sessão nova (2.3), a pasta do "Baixar"
    // (`Downloads\Conversa`, 4.10) e o medidor da duração e da onda dos áudios que saem (4.19).
    let config = ConfigDoNucleo {
        aparelho: Some(conversa_sistema::computador::descricao()),
        pasta_de_downloads: conversa_sistema::arquivos::pasta_do_conversa(),
        audio: ConfigDoAudio {
            medidor: Some(Arc::new(conversa_midia::MedidorDoSistema)),
            ..ConfigDoAudio::default()
        },
        ..ConfigDoNucleo::do_sistema(registro)
    };
    let preferencias = config.preferencias.clone();
    let preferencias_da_chamada = preferencias.clone();
    let nucleo = match Nucleo::montar(rt.handle().clone(), config) {
        Ok(nucleo) => nucleo,
        Err(erro) => {
            tracing::error!(%erro, "o núcleo não montou");
            rt.shutdown_timeout(ESPERA_NO_FIM);
            return ExitCode::FAILURE;
        }
    };
    // Numa thread própria (nada na da tela): suspender, bloquear e a rede chegam ao núcleo.
    let sistema = conversa::ouvir_o_sistema(&nucleo);
    // O `conversa://` no Windows (5.8; o contorno da IR-17), fora da thread da tela.
    registrar_o_protocolo(&rt);
    // O ativador COM do toast no Windows (IR-19): o registro, antes da janela.
    let ativador_registrado = registrar_o_ativador();
    // Os sons (5.2): um por lote de mensagens que avisa, no alto-falante (a saída escolhida, ou a
    // padrão), com o mudo das preferências e calados no "Não perturbe" (5.10: o do app e o do
    // Windows, que o `ouvir_o_sistema` ligou).
    let sons = conversa_midia::Sons::com_o_nao_perturbe(
        Arc::new(conversa_midia::SaidaDoSistema::new(SOM_DE_MENSAGEM)),
        preferencias,
        nucleo.nao_perturbe().clone(),
    );
    let nao_perturbe = nucleo.nao_perturbe().clone();
    let tarefa_dos_sons = sons.iniciar(nucleo.rt(), nucleo.avisos().assinar());
    // O som Opus do WebM da câmera do web pela `FonteOpus` (4.11; o vídeo, pelo Media Foundation).
    // Só aqui: os testes do app usam o decodificador falso.
    conversa_midia::registrar_o_som_do_webm();
    // A mídia de verdade das chamadas (6.4): a libwebrtc da LiveKit, ligada com o `+crt-static` no
    // executável (decisão do responsável em 2026-11-28), com o WHIP/WHEP do MediaMTX em
    // `<servidor>/webrtc/` e o ICE pela API; a qualidade escolhida segue na hora (8.14).
    let midia = conversa_webrtc::MidiaWebRtc::new(
        // A câmera da chamada (6.18) é a escolhida nas Configurações (DSK-30), lida a cada abertura.
        // O microfone também (registro `2026-11-28-62`): posto no ADM a cada abertura.
        Arc::new(
            conversa_webrtc::nativa::MotorLiveKit::new()
                .com_camera_escolhida({
                    let perifericos = nucleo.perifericos().clone();
                    Arc::new(move || perifericos.escolhidos().camera)
                })
                .com_microfone_escolhido({
                    let perifericos = nucleo.perifericos().clone();
                    Arc::new(move || perifericos.escolhidos().microfone)
                }),
        ),
        Arc::new(conversa_webrtc::ClienteWhipWhep::new(nucleo.http().clone(), {
            let servidor = nucleo.servidor().clone();
            move || servidor.atual().map(|config| config.webrtc().clone())
        })),
        Arc::new(nucleo.api().clone()),
        nucleo.rt().clone(),
        conversa_webrtc::ConfigDaMidia::default(),
    );
    let _qualidade = conversa_chamada::seguir_a_qualidade(&midia, nucleo.qualidade_das_chamadas(), nucleo.rt());
    let resultado = conversa::app_com(nucleo).and_then(|mut app| {
        // O microfone (4.9) e a câmera (4.24) do sistema: só o app de verdade os tem.
        conversa::usar_os_aparelhos_do_sistema(&mut app.ui);
        // Os arquivos e a imagem do colar no campo (4.15; o contorno da IR-04).
        if let Some(area) = conversa_sistema::area_de_transferencia::do_sistema() {
            conversa::telas::chat::colar::usar_a_area(&mut app.ui, area);
        }
        // O piscar do botão na barra de tarefas (5.6; o contorno da IR-20), pelo `hwnd` do form.
        #[cfg(windows)]
        conversa::telas::principal::barra_de_tarefas::usar_o_piscar(
            &mut app.ui,
            conversa_sistema::piscar::do_sistema(),
            aylis::platform::win::hwnd,
        );
        // O selo do contador com a descrição que o Narrador lê (DSK-15; o contorno da IR-61): o
        // `SetOverlayIcon` pelo `hwnd` do form, por cima do do Aylis.
        #[cfg(windows)]
        conversa::telas::principal::barra_de_tarefas::usar_o_selo(
            &mut app.ui,
            conversa_sistema::selo::do_sistema(),
            aylis::platform::win::hwnd,
            Some(conversa::telas::principal::barra_de_tarefas::gancho_do_windows()),
        );
        // Os botões da miniatura da janela da chamada (6.17, CHA-13; o contorno da IR-80): o
        // `ITaskbarList3` pelo `hwnd` do form, com o gancho do `TaskbarButtonCreated`.
        #[cfg(windows)]
        conversa::telas::chamada::miniatura::usar_a_miniatura(
            &mut app.ui,
            conversa_sistema::miniatura::do_sistema(),
            aylis::platform::win::hwnd,
            Some(conversa::telas::chamada::miniatura::gancho_do_windows()),
        );
        // O toast do Windows com o som do app (5.3), no lugar do do Aylis, com o ativador COM (IR-19:
        // os botões em segundo plano e a resposta digitada, também com o app fechado). A fábrica
        // vive até o fim do `run`.
        let ativador = if ativador_registrado {
            ligar_o_ativador(&app.ui)
        } else {
            None
        };
        conversa::telas::toasts::servico::usar_os_toasts_do_sistema(&mut app.ui, ativador.is_some());
        // As chamadas (6.7): o gerenciador do núcleo, com o toque em laço na saída dos sons (calado
        // no "não perturbe" com a escolha de só piscar) e, até a 6.4, sem a mídia (a ADR 0004 ainda é
        // uma proposta): o "Atender" entra, sem som. Depois dos toasts e do piscar, que a janela usa.
        let toque = conversa_chamada::ToqueDoComputador::novo(
            Arc::new(
                conversa_midia::LacoDoSistema::new(TOQUE_DA_CHAMADA, SOM_DE_CHAMANDO).com_aguardando(SOM_DE_AGUARDANDO),
            ),
            preferencias_da_chamada,
            Some(nao_perturbe),
        );
        conversa::telas::chamada::usar_o_gerenciador(
            &mut app.ui,
            Arc::new(toque),
            Arc::new(midia),
            Arc::new(conversa_modelo::RelogioDoSistema),
        );
        // As chaves do Windows da aba Inicialização das Configurações (5.7, 8.2).
        usar_as_chaves_do_iniciar(&mut app.ui);
        // O tema dos apps do Windows para o "Seguir o Windows" (8.13; o contorno da IR-15).
        conversa::telas::configuracoes::tema::ligacao::usar_o_tema_do_windows(
            &mut app.ui,
            conversa_sistema::tema_do_windows::do_sistema(),
        );
        // Os argumentos do começo: o `--minimizado` do iniciar com o Windows (5.7) abre só na
        // bandeja, sem janela; o link do `conversa://` (5.8) abre a conversa quando a lista chega.
        let argumentos = conversa_sistema::argumentos::ArgumentosDoApp::ler(&argumentos_do_processo());
        conversa::telas::principal::inicio::usar_os_argumentos(&mut app.ui, &argumentos);
        if let Some(instancia) = instancia {
            let poster = app.ui.poster();
            instancia.ao_receber(move |argumentos| {
                poster.post(move |ui| conversa::telas::principal::ligacao::abrir_de_novo(ui, argumentos));
            });
        }
        app.run()
    });
    // A thread dos eventos sai antes do runtime: a tarefa do núcleo vê o canal fechar.
    drop(sistema);
    tarefa_dos_sons.abort();
    rt.shutdown_timeout(ESPERA_NO_FIM);
    match resultado {
        Ok(()) => {
            tracing::info!("o app fechou");
            ExitCode::SUCCESS
        }
        Err(erro) => {
            tracing::error!(erro = %resumo_do_erro_dyn(erro.as_ref()), "o app parou com erro");
            ExitCode::FAILURE
        }
    }
}
