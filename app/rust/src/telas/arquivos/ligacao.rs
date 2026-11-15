//! A ligação do "Baixar", do "Salvar como" e do "Abrir" (4.10; as regras no [`super`]): a linha do
//! arquivo na bolha, o caminho até o disco (fora da tela) e os avisos. O "Abrir" do PDF vai ao
//! visualizador do app (4.18), e o do `.docx` e do `.xlsx`, ao do Office (4.25); o do HTML (4.21)
//! e o do `.pptx`, à cópia para abrir no programa do sistema.

use std::path::{Path, PathBuf};

use aylis::controls::AppLink;
use aylis::core::{ComponentId, EventArgs, ModalResult, Ui};
use conversa_dados::{ErroDownload, Nucleo};
use conversa_modelo::caminho_de_anexo::{extensao_perigosa, nome_de_arquivo_seguro};
use conversa_sistema::arquivos::{salvar_copia, salvar_copia_em};

use super::{
    ErroAoSalvar, confirmacao_do_perigoso, copia_para_abrir, icone_do_arquivo, mensagem_do_salvo, nome_para_abrir,
    oferece_abrir, texto_de_nao_abriu, texto_do_erro, titulo_do_erro,
};
use crate::componentes::dialogos;
use crate::generated::{Button, FrmArquivoSalvo, Icon, Label, SaveDialog};
use crate::telas;
use crate::telas::chat::ligacao::largura_do_rotulo;
use crate::telas::chat::midia::{ArquivoDaBolha, TipoDoArquivo};
use crate::telas::login::nome_do_servidor;
use crate::telas::visualizador_pdf::ligacao::AoBaixar;
use crate::telas::{visualizador_office, visualizador_pdf};

/// A menor largura da linha do arquivo (o nome curto não deixa os botões apertados).
const LARGURA_MINIMA_DA_LINHA: f32 = 220.0;
/// O que a linha ocupa além do nome: o padding (8 + 6), o ícone (28) e as margens do nome (8 + 4).
const LARGURA_FORA_DO_NOME: f32 = 8.0 + 6.0 + 28.0 + 8.0 + 4.0;
/// O "Baixar" (32 + 4) e o "Salvar como" (32).
const LARGURA_DOS_BOTOES: f32 = 32.0 + 4.0 + 32.0;
/// O "Abrir" (56 + 4).
const LARGURA_DO_ABRIR: f32 = 56.0 + 4.0;

/// As peças da linha do arquivo numa bolha (as da cópia da linha, `chat::ligacao::peca_da_copia`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct PecasDaLinha {
    pub icone: ComponentId,
    pub nome: ComponentId,
    pub abrir: ComponentId,
    pub baixar: ComponentId,
    pub salvar_como: ComponentId,
}

/// Preenche a linha com o `arquivo` e liga os botões (o "Salvar como" pelo `dialogo` do chat).
/// Devolve a largura que a linha pede, até a `largura_maxima`.
pub(crate) fn preencher_a_linha(
    ui: &mut Ui,
    pecas: PecasDaLinha,
    arquivo: &ArquivoDaBolha,
    dialogo: ComponentId,
    largura_maxima: f32,
) -> f32 {
    Icon { id: pecas.icone }.set_icon(ui, icone_do_arquivo(arquivo.tipo));
    let nome = Label { id: pecas.nome };
    nome.set_text(ui, arquivo.nome.as_str());
    nome.set_hint(ui, arquivo.nome.as_str());
    // A minha otimista e o identificador que não casa ficam sem os botões (o `localUrl` do web).
    let com_botoes = arquivo.identificador.is_some();
    let abre = com_botoes && arquivo.tipo.abre();
    Button { id: pecas.abrir }.set_visible(ui, abre);
    Button { id: pecas.baixar }.set_visible(ui, com_botoes);
    Button { id: pecas.salvar_como }.set_visible(ui, com_botoes);
    if let Some(identificador) = &arquivo.identificador {
        // Cada preenchimento troca os handlers: a linha passa a outra mensagem.
        let (id, nome) = (identificador.clone(), arquivo.nome.clone());
        ui.on(pecas.baixar, "on_click", move |ui, _, _| {
            baixar(ui, id.clone(), nome.clone())
        });
        let (id, nome) = (identificador.clone(), arquivo.nome.clone());
        ui.on(pecas.salvar_como, "on_click", move |ui, _, _| {
            salvar_como(ui, dialogo, id.clone(), nome.clone());
        });
        let (id, nome, tipo) = (identificador.clone(), arquivo.nome.clone(), arquivo.tipo);
        let extensao = arquivo.extensao.clone();
        ui.on(pecas.abrir, "on_click", move |ui, _, _| {
            if tipo == TipoDoArquivo::Pdf {
                abrir_o_pdf(ui, id.clone(), nome.clone());
            } else if visualizador_office::abre_no_app(&extensao) {
                abrir_o_documento(ui, id.clone(), nome.clone(), extensao.clone());
            } else {
                abrir(ui, id.clone(), nome_para_abrir(&nome, &extensao), tipo);
            }
        });
    }
    let mut largura = LARGURA_FORA_DO_NOME + largura_do_rotulo(ui, nome);
    if com_botoes {
        largura += LARGURA_DOS_BOTOES;
    }
    if abre {
        largura += LARGURA_DO_ABRIR;
    }
    largura.clamp(LARGURA_MINIMA_DA_LINHA.min(largura_maxima), largura_maxima.max(1.0))
}

/// Para onde vai a cópia.
#[derive(Debug, Clone)]
enum Destino {
    /// A pasta do "Baixar" (`Downloads\Conversa`).
    Pasta,
    /// O arquivo escolhido no "Salvar como".
    Arquivo(PathBuf),
}

/// O "Baixar": a cópia na pasta do Conversa e o aviso. O tipo perigoso pede confirmação antes.
pub(crate) fn baixar(ui: &mut Ui, identificador: String, nome: String) {
    confirmar_se_perigoso(ui, nome, move |ui, nome| {
        salvar(ui, identificador, nome, Destino::Pasta);
    });
}

/// O "Abrir" do HTML (4.21) e do `.pptx`: o anexo do cache (baixado fora da tela, se ainda não
/// está) na cópia para abrir ([`copia_para_abrir`], em `cache\abertos`, com a marca da internet),
/// aberta no programa do sistema. O `nome` já é o da cópia ([`nome_para_abrir`]: termina na
/// extensão do tipo, que não roda nada), e por isso não há a confirmação do tipo perigoso. Nada vai
/// para a pasta do "Baixar"; o programa recebe só o caminho do arquivo. O PDF abre no visualizador
/// do app ([`abrir_o_pdf`]); o `.docx` e o `.xlsx`, no do Office ([`abrir_o_documento`]).
pub(crate) fn abrir(ui: &mut Ui, identificador: String, nome: String, tipo: TipoDoArquivo) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    let poster = ui.poster();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let resultado = copiar_para_abrir(&nucleo, &identificador, nome).await;
        if let Err(erro) = &resultado {
            tracing::info!(erro = %erro.para_registro(), "o anexo não ficou pronto para abrir");
        }
        let servidor = nome_do_servidor(&nucleo);
        poster.post(move |ui| match resultado {
            Ok(copia) => abrir_a_copia(ui, &copia, tipo),
            Err(erro) => avisar_a_falha(ui, &erro, &servidor),
        });
    });
}

/// O caminho até a cópia para abrir: o arquivo do cache e a cópia com o `nome`.
async fn copiar_para_abrir(nucleo: &Nucleo, identificador: &str, nome: String) -> Result<PathBuf, ErroAoSalvar> {
    let arquivo = nucleo
        .downloads()
        .baixar(identificador)
        .await
        .map_err(ErroAoSalvar::Download)?;
    let cache = nucleo
        .downloads()
        .cache()
        .cloned()
        .ok_or(ErroAoSalvar::Download(ErroDownload::SemCache))?;
    tokio::task::spawn_blocking(move || copia_para_abrir(&cache, &arquivo, &nome))
        .await
        .map_err(|_| ErroAoSalvar::Gravar(std::io::ErrorKind::Interrupted))?
        .map_err(|erro| ErroAoSalvar::Gravar(erro.kind()))
}

/// A cópia para abrir no programa do sistema; a recusa é o aviso com o texto do visualizador do web
/// (também o "Abrir" do visualizador do Office, 4.25).
pub(crate) fn abrir_a_copia(ui: &mut Ui, copia: &Path, tipo: TipoDoArquivo) {
    // O motivo do sistema traz o caminho (o nome do arquivo é conteúdo da mensagem): não vai ao
    // registro.
    if AppLink::open_app(ui, &copia.to_string_lossy()).is_err() {
        tracing::info!("o sistema não abriu a cópia para abrir");
        if let Err(erro) = dialogos::avisar(
            ui,
            aylis::tr("Não foi possível abrir"),
            texto_de_nao_abriu(tipo),
            |_| {},
        ) {
            tracing::warn!(%erro, "o aviso de abrir não abriu");
        }
    }
}

/// O "Abrir" do PDF (4.18, ANX-06; W `abrirAnexo` com o `VisualizadorPdf`): o arquivo do cache
/// (baixado fora da tela, se ainda não está) no visualizador do app, com o "Baixar" desta linha
/// (4.10) na barra dele. Nada vai para a pasta nem para o programa do sistema (o visualizador tem o
/// "Abrir no programa do sistema"). O anexo que não baixa é o "Não foi possível baixar" do
/// "Baixar".
pub(crate) fn abrir_o_pdf(ui: &mut Ui, identificador: String, nome: String) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    let poster = ui.poster();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let resultado = nucleo
            .downloads()
            .baixar(&identificador)
            .await
            .map_err(ErroAoSalvar::Download);
        let servidor = nome_do_servidor(&nucleo);
        poster.post(move |ui| match resultado {
            Ok(arquivo) => mostrar_o_pdf(ui, &nucleo, arquivo, identificador, nome),
            Err(erro) => {
                tracing::info!(erro = %erro.para_registro(), "o PDF não foi baixado para abrir");
                avisar_a_falha(ui, &erro, &servidor);
            }
        });
    });
}

/// O PDF baixado no visualizador, com o "Baixar" da linha.
fn mostrar_o_pdf(ui: &mut Ui, nucleo: &Nucleo, arquivo: PathBuf, identificador: String, nome: String) {
    let ao_baixar: AoBaixar = {
        let nome = nome.clone();
        Box::new(move |ui| baixar(ui, identificador.clone(), nome.clone()))
    };
    if let Err(erro) = visualizador_pdf::ligacao::abrir(ui, nucleo, arquivo, &nome, Some(ao_baixar)) {
        tracing::warn!(%erro, "o visualizador de PDF não abriu");
    }
}

/// O "Abrir" do `.docx` e do `.xlsx` (4.25, ANX-16; W `abrirAnexo` com o `VisualizadorOffice`):
/// o arquivo do cache (baixado fora da tela, se ainda não está) no visualizador do Office do app,
/// lido da cópia para abrir com a extensão do tipo ([`nome_para_abrir`]), com o "Baixar" desta
/// linha (4.10) na barra dele. O anexo que não baixa é o "Não foi possível baixar" do "Baixar".
pub(crate) fn abrir_o_documento(ui: &mut Ui, identificador: String, nome: String, extensao: String) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    let poster = ui.poster();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let resultado = nucleo
            .downloads()
            .baixar(&identificador)
            .await
            .map_err(ErroAoSalvar::Download);
        let servidor = nome_do_servidor(&nucleo);
        poster.post(move |ui| match resultado {
            Ok(arquivo) => mostrar_o_documento(ui, &nucleo, arquivo, identificador, nome, &extensao),
            Err(erro) => {
                tracing::info!(erro = %erro.para_registro(), "o documento não foi baixado para abrir");
                avisar_a_falha(ui, &erro, &servidor);
            }
        });
    });
}

/// O documento baixado no visualizador do Office, com o "Baixar" da linha.
fn mostrar_o_documento(
    ui: &mut Ui,
    nucleo: &Nucleo,
    arquivo: PathBuf,
    identificador: String,
    nome: String,
    extensao: &str,
) {
    let ao_baixar: AoBaixar = {
        let nome = nome.clone();
        Box::new(move |ui| baixar(ui, identificador.clone(), nome.clone()))
    };
    let copia = nome_para_abrir(&nome, extensao);
    if let Err(erro) = visualizador_office::ligacao::abrir(ui, nucleo, arquivo, &nome, copia, Some(ao_baixar)) {
        tracing::warn!(%erro, "o visualizador do Office não abriu");
    }
}

/// O "Salvar como…": o diálogo do sistema (`dialogo`, o `SaveDialog` do chat) com o nome
/// sanitizado, na pasta do Conversa; a escolha recebe a cópia e o aviso.
pub(crate) fn salvar_como(ui: &mut Ui, dialogo: ComponentId, identificador: String, nome: String) {
    confirmar_se_perigoso(ui, nome, move |ui, nome| {
        let caixa = SaveDialog { id: dialogo };
        caixa.set_file_name(ui, nome_de_arquivo_seguro(&nome));
        let pasta = telas::nucleo(ui)
            .and_then(|n| n.pasta_de_downloads().map(|p| p.display().to_string()))
            .unwrap_or_default();
        caixa.set_initial_dir(ui, pasta);
        ui.on(dialogo, "on_select", move |ui, _, args| {
            let EventArgs::Text(caminho) = args else {
                return;
            };
            if caminho.is_empty() {
                return;
            }
            let destino = Destino::Arquivo(PathBuf::from(caminho));
            salvar(ui, identificador.clone(), nome.clone(), destino);
        });
        aylis::controls::SaveDialog::execute(ui, dialogo);
    });
}

/// Com o nome de um tipo perigoso, a confirmação antes de `seguir`; com os outros, segue direto.
fn confirmar_se_perigoso(ui: &mut Ui, nome: String, seguir: impl FnOnce(&mut Ui, String) + 'static) {
    let seguro = nome_de_arquivo_seguro(&nome);
    if !extensao_perigosa(&seguro) {
        seguir(ui, nome);
        return;
    }
    let confirmacao = confirmacao_do_perigoso(&seguro);
    if let Err(erro) = dialogos::confirmar(ui, confirmacao, move |ui, sim| {
        if sim {
            seguir(ui, nome);
        }
    }) {
        tracing::warn!(%erro, "a confirmação do arquivo perigoso não abriu");
    }
}

/// Baixa (pelo cache) e copia para o `destino`, fora da tela; a volta mostra o aviso.
fn salvar(ui: &mut Ui, identificador: String, nome: String, destino: Destino) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    let poster = ui.poster();
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let resultado = salvar_no_disco(&nucleo, &identificador, nome, destino).await;
        if let Err(erro) = &resultado {
            tracing::info!(erro = %erro.para_registro(), "o anexo não foi salvo");
        }
        let servidor = nome_do_servidor(&nucleo);
        poster.post(move |ui| terminou(ui, resultado, &servidor));
    });
}

/// O caminho até o disco: a pasta (sem ela, nada é baixado), o arquivo do cache e a cópia.
async fn salvar_no_disco(
    nucleo: &Nucleo,
    identificador: &str,
    nome: String,
    destino: Destino,
) -> Result<PathBuf, ErroAoSalvar> {
    let pasta = match &destino {
        Destino::Pasta => Some(
            nucleo
                .pasta_de_downloads()
                .map(Path::to_path_buf)
                .ok_or(ErroAoSalvar::SemPasta)?,
        ),
        Destino::Arquivo(_) => None,
    };
    let cache = nucleo
        .downloads()
        .baixar(identificador)
        .await
        .map_err(ErroAoSalvar::Download)?;
    tokio::task::spawn_blocking(move || match (destino, pasta) {
        (Destino::Arquivo(arquivo), _) => salvar_copia_em(&cache, &arquivo).map(|()| arquivo),
        (Destino::Pasta, Some(pasta)) => salvar_copia(&cache, &pasta, &nome),
        (Destino::Pasta, None) => Err(std::io::ErrorKind::NotFound.into()),
    })
    .await
    .map_err(|_| ErroAoSalvar::Gravar(std::io::ErrorKind::Interrupted))?
    .map_err(|erro| ErroAoSalvar::Gravar(erro.kind()))
}

/// A volta à tela: o aviso de salvo ou o aviso de falha.
fn terminou(ui: &mut Ui, resultado: Result<PathBuf, ErroAoSalvar>, servidor: &str) {
    match resultado {
        Ok(caminho) => avisar_que_salvou(ui, caminho),
        Err(erro) => avisar_a_falha(ui, &erro, servidor),
    }
}

/// O "Não foi possível baixar", com o motivo para a pessoa.
fn avisar_a_falha(ui: &mut Ui, erro: &ErroAoSalvar, servidor: &str) {
    let texto = texto_do_erro(erro, servidor);
    if let Err(erro) = dialogos::avisar(ui, titulo_do_erro(), texto, |_| {}) {
        tracing::warn!(%erro, "o aviso da falha do download não abriu");
    }
}

/// O aviso "Arquivo salvo" aberto agora, se houver.
#[derive(Default)]
struct AvisoAberto(Option<ComponentId>);

/// O form do aviso "Arquivo salvo" aberto, se houver.
pub fn aviso_aberto(ui: &Ui) -> Option<ComponentId> {
    ui.extension_ref::<AvisoAberto>()
        .and_then(|a| a.0)
        .filter(|&form| ui.is_open(form))
}

/// O aviso "Arquivo salvo" (modal, como o diálogo de confirmação): o "Abrir" abre o arquivo no
/// programa do sistema (não no tipo perigoso), o "Abrir pasta" abre a pasta, o "Fechar" e o Esc
/// fecham. Um aviso novo fecha o anterior.
fn avisar_que_salvou(ui: &mut Ui, caminho: PathBuf) {
    if let Some(anterior) = aviso_aberto(ui) {
        ui.set_modal_result(anterior, ModalResult::Cancel);
    }
    let form = match ui.create_form_instance("frmArquivoSalvo") {
        Ok(form) => form,
        Err(erro) => {
            tracing::warn!(%erro, "o aviso de arquivo salvo não abriu");
            return;
        }
    };
    let Some(c) = FrmArquivoSalvo::components_of(ui, form) else {
        ui.free(form);
        return;
    };
    c.lblMensagem.set_text(ui, mensagem_do_salvo(&caminho));
    let abre = oferece_abrir(&caminho);
    c.btnAbrir.set_visible(ui, abre);
    let resultado = ui.show_modal(form, move |ui, resultado| {
        let aviso = ui.extension::<AvisoAberto>();
        if aviso.0 == Some(form) {
            aviso.0 = None;
        }
        ui.free(form);
        match resultado {
            ModalResult::Ok if oferece_abrir(&caminho) => abrir_no_sistema(ui, &caminho),
            ModalResult::Yes => {
                if let Some(pasta) = caminho.parent() {
                    abrir_no_sistema(ui, pasta);
                }
            }
            _ => {}
        }
    });
    if let Err(erro) = resultado {
        tracing::warn!(%erro, "o aviso de arquivo salvo não abriu");
        return;
    }
    ui.extension::<AvisoAberto>().0 = Some(form);
    ui.set_focus(if abre { c.btnAbrir.id } else { c.btnAbrirPasta.id });
}

/// Abre o arquivo (ou a pasta) no programa do sistema; a recusa vira aviso.
fn abrir_no_sistema(ui: &mut Ui, caminho: &Path) {
    // O motivo do sistema traz o caminho (o nome do arquivo é conteúdo da mensagem): não vai ao
    // registro.
    if AppLink::open_app(ui, &caminho.to_string_lossy()).is_err() {
        tracing::info!("o sistema não abriu o arquivo salvo");
        let titulo = aylis::tr("Não foi possível abrir");
        let texto = aylis::tr("O arquivo foi salvo, mas o computador não o abriu. Abra pela pasta Downloads.");
        if let Err(erro) = dialogos::avisar(ui, titulo, texto, |_| {}) {
            tracing::warn!(%erro, "o aviso de abrir não abriu");
        }
    }
}
