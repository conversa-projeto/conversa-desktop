//! Os componentes dos forms com as propriedades tipadas e a struct de cada form, com os
//! componentes resolvidos ao abrir (`self.edtNome.set_text(ui, ...)`).
//! Gerado pela IDE do Aylis a cada "Gerar código": não edite.

#![allow(non_snake_case, dead_code, unused_imports, clippy::too_many_arguments)]

use aylis::prelude::handles::{self, Handle};
use aylis::prelude::{ComponentId, PropValue, Ui};

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActivityIndicatorStyle {
    #[default]
    Default,
    Audio,
    Bars,
    Dots,
    Grid,
    Hourglass,
    Ios,
    Orbit,
    Puff,
    Tail,
}

impl aylis::prelude::PropEnum for ActivityIndicatorStyle {
    const NAMES: &'static [&'static str] = &[
        "",
        "audio",
        "bars",
        "dots",
        "grid",
        "hourglass",
        "ios",
        "orbit",
        "puff",
        "tail",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Audio,
            Self::Bars,
            Self::Dots,
            Self::Grid,
            Self::Hourglass,
            Self::Ios,
            Self::Orbit,
            Self::Puff,
            Self::Tail,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarStyle {
    #[default]
    Default,
    Online,
    Square,
}

impl aylis::prelude::PropEnum for AvatarStyle {
    const NAMES: &'static [&'static str] = &["", "online", "square"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Online, Self::Square].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeStyle {
    #[default]
    Default,
    Counter,
    Danger,
    Info,
    Live,
    Outline,
    Primary,
    Success,
    Warning,
    Bot,
    Comunicacao,
    NaoConferida,
    NaoLidas,
    Negada,
    Padrao,
    Permitida,
    ResultadosDaPesquisa,
}

impl aylis::prelude::PropEnum for BadgeStyle {
    const NAMES: &'static [&'static str] = &[
        "",
        "counter",
        "danger",
        "info",
        "live",
        "outline",
        "primary",
        "success",
        "warning",
        "bot",
        "comunicacao",
        "nao_conferida",
        "nao_lidas",
        "negada",
        "padrao",
        "permitida",
        "resultados_da_pesquisa",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Counter,
            Self::Danger,
            Self::Info,
            Self::Live,
            Self::Outline,
            Self::Primary,
            Self::Success,
            Self::Warning,
            Self::Bot,
            Self::Comunicacao,
            Self::NaoConferida,
            Self::NaoLidas,
            Self::Negada,
            Self::Padrao,
            Self::Permitida,
            Self::ResultadosDaPesquisa,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BannerStyle {
    #[default]
    Default,
    Danger,
    Success,
    Warning,
}

impl aylis::prelude::PropEnum for BannerStyle {
    const NAMES: &'static [&'static str] = &["", "danger", "success", "warning"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Danger, Self::Success, Self::Warning]
            .get(index)
            .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonStyle {
    #[default]
    Default,
    Accent,
    Danger,
    Elevated,
    Fab,
    FabExtended,
    Flat,
    Ghost,
    Glass,
    GlassProminent,
    Glossy,
    Icon,
    IconFilled,
    IconOutlined,
    IconTonal,
    Info,
    Link,
    Negative,
    Outline,
    Pill,
    Positive,
    Push,
    Reveal,
    Round,
    Rounded,
    Secondary,
    Success,
    Text,
    Tonal,
    Unelevated,
    Warning,
    AbaDoMenu,
    AcaoDaBusca,
    AcaoDaEnquete,
    AcaoDaEnquetePerigo,
    AcaoDoArquivo,
    AcaoDoChat,
    AceitarSugestao,
    AceitarTodas,
    AcoesDaMensagem,
    AtenderChamada,
    BarraDoVisualizador,
    CabecalhoDaChamada,
    CancelarAgendada,
    ChamarDeNovo,
    ContinuarGravacao,
    DescartarGravacao,
    EmojiDoMenu,
    Enviar,
    EnviarDaCamera,
    Faixa,
    FaixaDaChamada,
    FiltroHistorico,
    FiltroPerdidas,
    HaNovas,
    IgnorarSugestao,
    IrAoFinal,
    ItemMenu,
    ItemMenuPerigo,
    ItemReacao,
    ItemReacaoReagiu,
    MaisEmojis,
    MaisOpcoes,
    MenuConfiguracoes,
    ModoDaChamada,
    Obturador,
    ObturadorGravando,
    OcultarMenu,
    Perigo,
    Pilula,
    PilulaDesligada,
    PilulaLigada,
    PorNaPasta,
    Reacao,
    ReacaoReagiu,
    RecusarChamada,
    RelogioDasAgendadas,
    ResponderPostagem,
    SairDaChamada,
    Secao,
    SetaDaChamada,
    SoAssistir,
    SubabaConfiguracoes,
    SugerirPastas,
    TirarDaPasta,
    TocarAudio,
    TocarAudioNaoOuvido,
    Transcrever,
    VelocidadeAudio,
    Visualizador,
    VoltarAoChat,
    ZoomDoVisualizador,
}

impl aylis::prelude::PropEnum for ButtonStyle {
    const NAMES: &'static [&'static str] = &[
        "",
        "accent",
        "danger",
        "elevated",
        "fab",
        "fab_extended",
        "flat",
        "ghost",
        "glass",
        "glass_prominent",
        "glossy",
        "icon",
        "icon_filled",
        "icon_outlined",
        "icon_tonal",
        "info",
        "link",
        "negative",
        "outline",
        "pill",
        "positive",
        "push",
        "reveal",
        "round",
        "rounded",
        "secondary",
        "success",
        "text",
        "tonal",
        "unelevated",
        "warning",
        "aba_do_menu",
        "acao_da_busca",
        "acao_da_enquete",
        "acao_da_enquete_perigo",
        "acao_do_arquivo",
        "acao_do_chat",
        "aceitar_sugestao",
        "aceitar_todas",
        "acoes_da_mensagem",
        "atender_chamada",
        "barra_do_visualizador",
        "cabecalho_da_chamada",
        "cancelar_agendada",
        "chamar_de_novo",
        "continuar_gravacao",
        "descartar_gravacao",
        "emoji_do_menu",
        "enviar",
        "enviar_da_camera",
        "faixa",
        "faixa_da_chamada",
        "filtro_historico",
        "filtro_perdidas",
        "ha_novas",
        "ignorar_sugestao",
        "ir_ao_final",
        "item_menu",
        "item_menu_perigo",
        "item_reacao",
        "item_reacao_reagiu",
        "mais_emojis",
        "mais_opcoes",
        "menu_configuracoes",
        "modo_da_chamada",
        "obturador",
        "obturador_gravando",
        "ocultar_menu",
        "perigo",
        "pilula",
        "pilula_desligada",
        "pilula_ligada",
        "por_na_pasta",
        "reacao",
        "reacao_reagiu",
        "recusar_chamada",
        "relogio_das_agendadas",
        "responder_postagem",
        "sair_da_chamada",
        "secao",
        "seta_da_chamada",
        "so_assistir",
        "subaba_configuracoes",
        "sugerir_pastas",
        "tirar_da_pasta",
        "tocar_audio",
        "tocar_audio_nao_ouvido",
        "transcrever",
        "velocidade_audio",
        "visualizador",
        "voltar_ao_chat",
        "zoom_do_visualizador",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Accent,
            Self::Danger,
            Self::Elevated,
            Self::Fab,
            Self::FabExtended,
            Self::Flat,
            Self::Ghost,
            Self::Glass,
            Self::GlassProminent,
            Self::Glossy,
            Self::Icon,
            Self::IconFilled,
            Self::IconOutlined,
            Self::IconTonal,
            Self::Info,
            Self::Link,
            Self::Negative,
            Self::Outline,
            Self::Pill,
            Self::Positive,
            Self::Push,
            Self::Reveal,
            Self::Round,
            Self::Rounded,
            Self::Secondary,
            Self::Success,
            Self::Text,
            Self::Tonal,
            Self::Unelevated,
            Self::Warning,
            Self::AbaDoMenu,
            Self::AcaoDaBusca,
            Self::AcaoDaEnquete,
            Self::AcaoDaEnquetePerigo,
            Self::AcaoDoArquivo,
            Self::AcaoDoChat,
            Self::AceitarSugestao,
            Self::AceitarTodas,
            Self::AcoesDaMensagem,
            Self::AtenderChamada,
            Self::BarraDoVisualizador,
            Self::CabecalhoDaChamada,
            Self::CancelarAgendada,
            Self::ChamarDeNovo,
            Self::ContinuarGravacao,
            Self::DescartarGravacao,
            Self::EmojiDoMenu,
            Self::Enviar,
            Self::EnviarDaCamera,
            Self::Faixa,
            Self::FaixaDaChamada,
            Self::FiltroHistorico,
            Self::FiltroPerdidas,
            Self::HaNovas,
            Self::IgnorarSugestao,
            Self::IrAoFinal,
            Self::ItemMenu,
            Self::ItemMenuPerigo,
            Self::ItemReacao,
            Self::ItemReacaoReagiu,
            Self::MaisEmojis,
            Self::MaisOpcoes,
            Self::MenuConfiguracoes,
            Self::ModoDaChamada,
            Self::Obturador,
            Self::ObturadorGravando,
            Self::OcultarMenu,
            Self::Perigo,
            Self::Pilula,
            Self::PilulaDesligada,
            Self::PilulaLigada,
            Self::PorNaPasta,
            Self::Reacao,
            Self::ReacaoReagiu,
            Self::RecusarChamada,
            Self::RelogioDasAgendadas,
            Self::ResponderPostagem,
            Self::SairDaChamada,
            Self::Secao,
            Self::SetaDaChamada,
            Self::SoAssistir,
            Self::SubabaConfiguracoes,
            Self::SugerirPastas,
            Self::TirarDaPasta,
            Self::TocarAudio,
            Self::TocarAudioNaoOuvido,
            Self::Transcrever,
            Self::VelocidadeAudio,
            Self::Visualizador,
            Self::VoltarAoChat,
            Self::ZoomDoVisualizador,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CameraViewStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for CameraViewStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckBoxStyle {
    #[default]
    Default,
    Round,
}

impl aylis::prelude::PropEnum for CheckBoxStyle {
    const NAMES: &'static [&'static str] = &["", "round"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Round].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorEditStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for ColorEditStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ComboBoxStyle {
    #[default]
    Default,
    Outlined,
}

impl aylis::prelude::PropEnum for ComboBoxStyle {
    const NAMES: &'static [&'static str] = &["", "outlined"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Outlined].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DateEditStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for DateEditStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DocViewerStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for DocViewerStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EditStyle {
    #[default]
    Default,
    Filled,
    Flat,
    Outlined,
    Search,
    Busca,
    LegendaDaCamera,
    TituloDaPostagem,
}

impl aylis::prelude::PropEnum for EditStyle {
    const NAMES: &'static [&'static str] = &[
        "",
        "filled",
        "flat",
        "outlined",
        "search",
        "busca",
        "legenda_da_camera",
        "titulo_da_postagem",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Filled,
            Self::Flat,
            Self::Outlined,
            Self::Search,
            Self::Busca,
            Self::LegendaDaCamera,
            Self::TituloDaPostagem,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EmojiPickerStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for EmojiPickerStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EmptyStateStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for EmptyStateStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FileDropZoneStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FileDropZoneStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlowLayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FlowLayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormName {
    #[default]
    Default,
    FrmPrincipal,
    FrmExemplo,
    FrmConfirmacao,
    FrmEstado,
    FrmComponentes,
    FrmServidor,
    FrmLogin,
    FrmCadastro,
    FrmConversas,
    FrmPesquisa,
    FrmCriarGrupo,
    FrmDadosDoGrupo,
    FrmPastas,
    FrmChat,
    FrmPastaAberta,
    FrmSelecaoNoChat,
    FrmSoltarArquivos,
    FrmPesquisaNaConversa,
    FrmVisualizadorPdf,
    FrmVisualizadorOffice,
    FrmVisualizador,
    FrmArquivoSalvo,
    FrmGravacao,
    FrmCamera,
    FrmVisualizadorVideo,
    FrmToast,
    FrmChamadaRecebida,
    FrmJanelaConversa,
    FrmChamando,
    FrmEscolherTela,
    FrmAdicionarAChamada,
    FrmChamadas,
    FrmChatDaLigacao,
    FrmAtividades,
    FrmAnexos,
    FrmConfiguracoes,
    FrmRegistroDoApp,
    FrmPerfil,
    FrmPerfilUsuario,
    FrmSistema,
    FrmDispositivos,
    FrmAcessos,
    FrmCores,
    FrmEncaminhar,
    FrmAgendar,
    FrmQuemPrecisaConfirmar,
    FrmInserirCodigo,
    FrmNovaVotacao,
    FrmPrazoVotacao,
    FrmAgendadas,
    FrmFigurinhas,
    FrmResumoConversa,
}

impl aylis::prelude::PropEnum for FormName {
    const NAMES: &'static [&'static str] = &[
        "",
        "frmPrincipal",
        "frmExemplo",
        "frmConfirmacao",
        "frmEstado",
        "frmComponentes",
        "frmServidor",
        "frmLogin",
        "frmCadastro",
        "frmConversas",
        "frmPesquisa",
        "frmCriarGrupo",
        "frmDadosDoGrupo",
        "frmPastas",
        "frmChat",
        "frmPastaAberta",
        "frmSelecaoNoChat",
        "frmSoltarArquivos",
        "frmPesquisaNaConversa",
        "frmVisualizadorPdf",
        "frmVisualizadorOffice",
        "frmVisualizador",
        "frmArquivoSalvo",
        "frmGravacao",
        "frmCamera",
        "frmVisualizadorVideo",
        "frmToast",
        "frmChamadaRecebida",
        "frmJanelaConversa",
        "frmChamando",
        "frmEscolherTela",
        "frmAdicionarAChamada",
        "frmChamadas",
        "frmChatDaLigacao",
        "frmAtividades",
        "frmAnexos",
        "frmConfiguracoes",
        "frmRegistroDoApp",
        "frmPerfil",
        "frmPerfilUsuario",
        "frmSistema",
        "frmDispositivos",
        "frmAcessos",
        "frmCores",
        "frmEncaminhar",
        "frmAgendar",
        "frmQuemPrecisaConfirmar",
        "frmInserirCodigo",
        "frmNovaVotacao",
        "frmPrazoVotacao",
        "frmAgendadas",
        "frmFigurinhas",
        "frmResumoConversa",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::FrmPrincipal,
            Self::FrmExemplo,
            Self::FrmConfirmacao,
            Self::FrmEstado,
            Self::FrmComponentes,
            Self::FrmServidor,
            Self::FrmLogin,
            Self::FrmCadastro,
            Self::FrmConversas,
            Self::FrmPesquisa,
            Self::FrmCriarGrupo,
            Self::FrmDadosDoGrupo,
            Self::FrmPastas,
            Self::FrmChat,
            Self::FrmPastaAberta,
            Self::FrmSelecaoNoChat,
            Self::FrmSoltarArquivos,
            Self::FrmPesquisaNaConversa,
            Self::FrmVisualizadorPdf,
            Self::FrmVisualizadorOffice,
            Self::FrmVisualizador,
            Self::FrmArquivoSalvo,
            Self::FrmGravacao,
            Self::FrmCamera,
            Self::FrmVisualizadorVideo,
            Self::FrmToast,
            Self::FrmChamadaRecebida,
            Self::FrmJanelaConversa,
            Self::FrmChamando,
            Self::FrmEscolherTela,
            Self::FrmAdicionarAChamada,
            Self::FrmChamadas,
            Self::FrmChatDaLigacao,
            Self::FrmAtividades,
            Self::FrmAnexos,
            Self::FrmConfiguracoes,
            Self::FrmRegistroDoApp,
            Self::FrmPerfil,
            Self::FrmPerfilUsuario,
            Self::FrmSistema,
            Self::FrmDispositivos,
            Self::FrmAcessos,
            Self::FrmCores,
            Self::FrmEncaminhar,
            Self::FrmAgendar,
            Self::FrmQuemPrecisaConfirmar,
            Self::FrmInserirCodigo,
            Self::FrmNovaVotacao,
            Self::FrmPrazoVotacao,
            Self::FrmAgendadas,
            Self::FrmFigurinhas,
            Self::FrmResumoConversa,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FormStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridLayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for GridLayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconStyle {
    #[default]
    Default,
    Muted,
    Chamada,
    ChamadaEncerrada,
    ChamadaFalhou,
}

impl aylis::prelude::PropEnum for IconStyle {
    const NAMES: &'static [&'static str] = &["", "muted", "chamada", "chamada_encerrada", "chamada_falhou"];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Muted,
            Self::Chamada,
            Self::ChamadaEncerrada,
            Self::ChamadaFalhou,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for ImageStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelStyle {
    #[default]
    Default,
    Caption,
    Error,
    Heading,
    Kbd,
    Link,
    Mono,
    Muted,
    Title,
    DetalheChamada,
    DetalheChamadaFalhou,
    SeloDaChamada,
}

impl aylis::prelude::PropEnum for LabelStyle {
    const NAMES: &'static [&'static str] = &[
        "",
        "caption",
        "error",
        "heading",
        "kbd",
        "link",
        "mono",
        "muted",
        "title",
        "detalhe_chamada",
        "detalhe_chamada_falhou",
        "selo_da_chamada",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Caption,
            Self::Error,
            Self::Heading,
            Self::Kbd,
            Self::Link,
            Self::Mono,
            Self::Muted,
            Self::Title,
            Self::DetalheChamada,
            Self::DetalheChamadaFalhou,
            Self::SeloDaChamada,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for LayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LottieStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for LottieStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarkdownStyle {
    #[default]
    Default,
    BolhaPropriaMention,
    CodeHeader,
    Mention,
}

impl aylis::prelude::PropEnum for MarkdownStyle {
    const NAMES: &'static [&'static str] = &["", "bolha_propria.mention", "code_header", "mention"];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::BolhaPropriaMention,
            Self::CodeHeader,
            Self::Mention,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MemoStyle {
    #[default]
    Default,
    Flat,
    CampoMensagem,
    CampoMensagemComAgendar,
    CampoMensagemSemAnexar,
    CampoMensagemSemAnexarComAgendar,
    Highlight,
}

impl aylis::prelude::PropEnum for MemoStyle {
    const NAMES: &'static [&'static str] = &[
        "",
        "flat",
        "campo_mensagem",
        "campo_mensagem_com_agendar",
        "campo_mensagem_sem_anexar",
        "campo_mensagem_sem_anexar_com_agendar",
        "highlight",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Flat,
            Self::CampoMensagem,
            Self::CampoMensagemComAgendar,
            Self::CampoMensagemSemAnexar,
            Self::CampoMensagemSemAnexarComAgendar,
            Self::Highlight,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PanelStyle {
    #[default]
    Default,
    Appbar,
    Card,
    Filled,
    Flat,
    Glass,
    Outlined,
    Overlay,
    Reveal,
    Sidebar,
    ArquivoOutro,
    ArquivoPropria,
    AtividadePendente,
    BarraGravacao,
    BarraGravacaoPausada,
    BolhaOcultaOutro,
    BolhaOcultaPropria,
    CamadaSoltar,
    CampoDaSessao,
    CitacaoOutro,
    CitacaoPropria,
    CorPasta,
    DivisorVisualizador,
    ErroDaVotacao,
    EstadoDoVisualizador,
    IconeChamada,
    IconeChamadaEncerrada,
    IconeChamadaFalhou,
    IconeRecebida,
    IconeSoltar,
    ItemLista,
    ItemMenu,
    LinhaPasta,
    LinhaPastaAberta,
    LinhaPastaNoArraste,
    LinhaPastaSobOArraste,
    MarcaEnquete,
    MarcaEnqueteMarcada,
    MarcaEnqueteMultipla,
    MarcaEnqueteMultiplaMarcada,
    MarcaPasta,
    MensagemDaPasta,
    MensagemDaPastaSelecionada,
    MensagemDestacada,
    MensagemDestacadaSumindo,
    MensagemDoChat,
    MensagemSelecionadaNoChat,
    MiniaturaAtual,
    MiniaturaDaGaleria,
    OpcaoEnquete,
    OpcaoEnqueteEncerrada,
    PedidoDeVideo,
    Periferico,
    PerifericoAusente,
    PerifericoEscolhido,
    PilulaDaSelecao,
    PlayDoVideo,
    PontoChamando,
    PontoEmChamada,
    PontoGravando,
    PontoPausado,
    QuadroDaChamada,
    QuadroDoConvidado,
    RetanguloDaSelecao,
    SecaoConfiguracoes,
    SecaoLista,
    SugestaoPasta,
}

impl aylis::prelude::PropEnum for PanelStyle {
    const NAMES: &'static [&'static str] = &[
        "",
        "appbar",
        "card",
        "filled",
        "flat",
        "glass",
        "outlined",
        "overlay",
        "reveal",
        "sidebar",
        "arquivo_outro",
        "arquivo_propria",
        "atividade_pendente",
        "barra_gravacao",
        "barra_gravacao_pausada",
        "bolha_oculta_outro",
        "bolha_oculta_propria",
        "camada_soltar",
        "campo_da_sessao",
        "citacao_outro",
        "citacao_propria",
        "cor_pasta",
        "divisor_visualizador",
        "erro_da_votacao",
        "estado_do_visualizador",
        "icone_chamada",
        "icone_chamada_encerrada",
        "icone_chamada_falhou",
        "icone_recebida",
        "icone_soltar",
        "item_lista",
        "item_menu",
        "linha_pasta",
        "linha_pasta_aberta",
        "linha_pasta_no_arraste",
        "linha_pasta_sob_o_arraste",
        "marca_enquete",
        "marca_enquete_marcada",
        "marca_enquete_multipla",
        "marca_enquete_multipla_marcada",
        "marca_pasta",
        "mensagem_da_pasta",
        "mensagem_da_pasta_selecionada",
        "mensagem_destacada",
        "mensagem_destacada_sumindo",
        "mensagem_do_chat",
        "mensagem_selecionada_no_chat",
        "miniatura_atual",
        "miniatura_da_galeria",
        "opcao_enquete",
        "opcao_enquete_encerrada",
        "pedido_de_video",
        "periferico",
        "periferico_ausente",
        "periferico_escolhido",
        "pilula_da_selecao",
        "play_do_video",
        "ponto_chamando",
        "ponto_em_chamada",
        "ponto_gravando",
        "ponto_pausado",
        "quadro_da_chamada",
        "quadro_do_convidado",
        "retangulo_da_selecao",
        "secao_configuracoes",
        "secao_lista",
        "sugestao_pasta",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Appbar,
            Self::Card,
            Self::Filled,
            Self::Flat,
            Self::Glass,
            Self::Outlined,
            Self::Overlay,
            Self::Reveal,
            Self::Sidebar,
            Self::ArquivoOutro,
            Self::ArquivoPropria,
            Self::AtividadePendente,
            Self::BarraGravacao,
            Self::BarraGravacaoPausada,
            Self::BolhaOcultaOutro,
            Self::BolhaOcultaPropria,
            Self::CamadaSoltar,
            Self::CampoDaSessao,
            Self::CitacaoOutro,
            Self::CitacaoPropria,
            Self::CorPasta,
            Self::DivisorVisualizador,
            Self::ErroDaVotacao,
            Self::EstadoDoVisualizador,
            Self::IconeChamada,
            Self::IconeChamadaEncerrada,
            Self::IconeChamadaFalhou,
            Self::IconeRecebida,
            Self::IconeSoltar,
            Self::ItemLista,
            Self::ItemMenu,
            Self::LinhaPasta,
            Self::LinhaPastaAberta,
            Self::LinhaPastaNoArraste,
            Self::LinhaPastaSobOArraste,
            Self::MarcaEnquete,
            Self::MarcaEnqueteMarcada,
            Self::MarcaEnqueteMultipla,
            Self::MarcaEnqueteMultiplaMarcada,
            Self::MarcaPasta,
            Self::MensagemDaPasta,
            Self::MensagemDaPastaSelecionada,
            Self::MensagemDestacada,
            Self::MensagemDestacadaSumindo,
            Self::MensagemDoChat,
            Self::MensagemSelecionadaNoChat,
            Self::MiniaturaAtual,
            Self::MiniaturaDaGaleria,
            Self::OpcaoEnquete,
            Self::OpcaoEnqueteEncerrada,
            Self::PedidoDeVideo,
            Self::Periferico,
            Self::PerifericoAusente,
            Self::PerifericoEscolhido,
            Self::PilulaDaSelecao,
            Self::PlayDoVideo,
            Self::PontoChamando,
            Self::PontoEmChamada,
            Self::PontoGravando,
            Self::PontoPausado,
            Self::QuadroDaChamada,
            Self::QuadroDoConvidado,
            Self::RetanguloDaSelecao,
            Self::SecaoConfiguracoes,
            Self::SecaoLista,
            Self::SugestaoPasta,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopoverStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for PopoverStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressBarStyle {
    #[default]
    Default,
    Danger,
    Success,
    Thin,
    BarraEnquete,
    EnvioNaBolha,
}

impl aylis::prelude::PropEnum for ProgressBarStyle {
    const NAMES: &'static [&'static str] = &["", "danger", "success", "thin", "barra_enquete", "envio_na_bolha"];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::Danger,
            Self::Success,
            Self::Thin,
            Self::BarraEnquete,
            Self::EnvioNaBolha,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressCircleStyle {
    #[default]
    Default,
    Spinner,
}

impl aylis::prelude::PropEnum for ProgressCircleStyle {
    const NAMES: &'static [&'static str] = &["", "spinner"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Spinner].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RectangleStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for RectangleStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollBoxStyle {
    #[default]
    Default,
    Horizontal,
    Refresh,
}

impl aylis::prelude::PropEnum for ScrollBoxStyle {
    const NAMES: &'static [&'static str] = &["", "horizontal", "refresh"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Horizontal, Self::Refresh].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SegmentedControlStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for SegmentedControlStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwitchStyle {
    #[default]
    Default,
    Success,
    Chave,
}

impl aylis::prelude::PropEnum for SwitchStyle {
    const NAMES: &'static [&'static str] = &["", "success", "chave"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Success, Self::Chave].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabControlStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TabControlStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabItemStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TabItemStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeName {
    #[default]
    Default,
    AylisLight,
    AylisDark,
    Material3Light,
    Material3Dark,
    Material2Light,
    Material2Dark,
    Android7Light,
    Android7Dark,
    IOS26Light,
    IOS26Dark,
    IOS13Light,
    IOS13Dark,
    IOS7Light,
    WinUI3Light,
    WinUI3Dark,
    Windows11Light,
    Windows11Dark,
    Windows10Light,
    Windows10Dark,
    Win32,
    Windows7,
    WindowsPhoneDark,
    WindowsPhoneLight,
    Vuetify3Light,
    Vuetify3Dark,
    Bootstrap5Light,
    Bootstrap5Dark,
    ShadcnUiLight,
    ShadcnUiDark,
    AntDesign5Light,
    AntDesign5Dark,
    ChakraUILight,
    ChakraUIDark,
    Quasar2Light,
    Quasar2Dark,
    ConversaClaro,
    ConversaEscuro,
}

impl aylis::prelude::PropEnum for ThemeName {
    const NAMES: &'static [&'static str] = &[
        "",
        "Aylis Light",
        "Aylis Dark",
        "Material 3 Light",
        "Material 3 Dark",
        "Material 2 Light",
        "Material 2 Dark",
        "Android 7 Light",
        "Android 7 Dark",
        "iOS 26 Light",
        "iOS 26 Dark",
        "iOS 13 Light",
        "iOS 13 Dark",
        "iOS 7 Light",
        "WinUI 3 Light",
        "WinUI 3 Dark",
        "Windows 11 Light",
        "Windows 11 Dark",
        "Windows 10 Light",
        "Windows 10 Dark",
        "Win32",
        "Windows 7",
        "Windows Phone Dark",
        "Windows Phone Light",
        "Vuetify 3 Light",
        "Vuetify 3 Dark",
        "Bootstrap 5 Light",
        "Bootstrap 5 Dark",
        "shadcn/ui Light",
        "shadcn/ui Dark",
        "Ant Design 5 Light",
        "Ant Design 5 Dark",
        "Chakra UI Light",
        "Chakra UI Dark",
        "Quasar 2 Light",
        "Quasar 2 Dark",
        "Conversa Claro",
        "Conversa Escuro",
    ];
    fn from_index(index: usize) -> Option<Self> {
        [
            Self::Default,
            Self::AylisLight,
            Self::AylisDark,
            Self::Material3Light,
            Self::Material3Dark,
            Self::Material2Light,
            Self::Material2Dark,
            Self::Android7Light,
            Self::Android7Dark,
            Self::IOS26Light,
            Self::IOS26Dark,
            Self::IOS13Light,
            Self::IOS13Dark,
            Self::IOS7Light,
            Self::WinUI3Light,
            Self::WinUI3Dark,
            Self::Windows11Light,
            Self::Windows11Dark,
            Self::Windows10Light,
            Self::Windows10Dark,
            Self::Win32,
            Self::Windows7,
            Self::WindowsPhoneDark,
            Self::WindowsPhoneLight,
            Self::Vuetify3Light,
            Self::Vuetify3Dark,
            Self::Bootstrap5Light,
            Self::Bootstrap5Dark,
            Self::ShadcnUiLight,
            Self::ShadcnUiDark,
            Self::AntDesign5Light,
            Self::AntDesign5Dark,
            Self::ChakraUILight,
            Self::ChakraUIDark,
            Self::Quasar2Light,
            Self::Quasar2Dark,
            Self::ConversaClaro,
            Self::ConversaEscuro,
        ]
        .get(index)
        .copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimeEditStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TimeEditStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TrackBarStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TrackBarStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VideoPlayerStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for VideoPlayerStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VirtualListStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for VirtualListStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WaveformStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for WaveformStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ItemBinding {
    pub component: String,
    pub property: String,
    pub field: String,
}

impl ItemBinding {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            component: v
                .get("component")
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .to_string(),
            property: v
                .get("property")
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .to_string(),
            field: v.get("field").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert(
            "component".into(),
            aylis::json::serde_json::Value::from(self.component.clone()),
        );
        m.insert(
            "property".into(),
            aylis::json::serde_json::Value::from(self.property.clone()),
        );
        m.insert("field".into(), aylis::json::serde_json::Value::from(self.field.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text)
            .ok()
            .and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect()))
            .unwrap_or_default()
    }
}

impl Default for ItemBinding {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct JumpTask {
    pub name: String,
    pub arguments: String,
}

impl JumpTask {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            arguments: v
                .get("arguments")
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert(
            "arguments".into(),
            aylis::json::serde_json::Value::from(self.arguments.clone()),
        );
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text)
            .ok()
            .and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect()))
            .unwrap_or_default()
    }
}

impl Default for JumpTask {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct NotificationAction {
    pub id: String,
    pub text: String,
}

impl NotificationAction {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            text: v.get("text").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("id".into(), aylis::json::serde_json::Value::from(self.id.clone()));
        m.insert("text".into(), aylis::json::serde_json::Value::from(self.text.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text)
            .ok()
            .and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect()))
            .unwrap_or_default()
    }
}

impl Default for NotificationAction {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct OutputSpec {
    pub name: String,
    pub volume: f64,
    pub delay_ms: f64,
}

impl OutputSpec {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            volume: v.get("volume").and_then(|x| x.as_f64()).unwrap_or_default(),
            delay_ms: v.get("delay_ms").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("volume".into(), aylis::json::serde_json::Value::from(self.volume));
        m.insert("delay_ms".into(), aylis::json::serde_json::Value::from(self.delay_ms));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text)
            .ok()
            .and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect()))
            .unwrap_or_default()
    }
}

impl Default for OutputSpec {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct SyntaxToken {
    pub name: String,
    pub words: Vec<String>,
    pub prefix: String,
    pub color: Option<aylis::prelude::Color>,
}

impl SyntaxToken {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            words: v
                .get("words")
                .and_then(|x| x.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                .unwrap_or_default(),
            prefix: v.get("prefix").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            color: v
                .get("color")
                .and_then(|x| x.as_str())
                .and_then(aylis::prelude::Color::from_hex),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("words".into(), aylis::json::serde_json::Value::from(self.words.clone()));
        m.insert(
            "prefix".into(),
            aylis::json::serde_json::Value::from(self.prefix.clone()),
        );
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text)
            .ok()
            .and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect()))
            .unwrap_or_default()
    }
}

impl Default for SyntaxToken {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ThumbButton {
    pub icon: String,
    pub hint: String,
}

impl ThumbButton {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            icon: v.get("icon").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            hint: v.get("hint").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("icon".into(), aylis::json::serde_json::Value::from(self.icon.clone()));
        m.insert("hint".into(), aylis::json::serde_json::Value::from(self.hint.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text)
            .ok()
            .and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect()))
            .unwrap_or_default()
    }
}

impl Default for ThumbButton {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TrayMenuItem {
    pub text: String,
    pub separator: bool,
    pub checked: bool,
    pub disabled: bool,
}

impl TrayMenuItem {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            text: v.get("text").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            separator: v.get("separator").and_then(|x| x.as_bool()).unwrap_or_default(),
            checked: v.get("checked").and_then(|x| x.as_bool()).unwrap_or_default(),
            disabled: v.get("disabled").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("text".into(), aylis::json::serde_json::Value::from(self.text.clone()));
        m.insert("separator".into(), aylis::json::serde_json::Value::from(self.separator));
        m.insert("checked".into(), aylis::json::serde_json::Value::from(self.checked));
        m.insert("disabled".into(), aylis::json::serde_json::Value::from(self.disabled));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text)
            .ok()
            .and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect()))
            .unwrap_or_default()
    }
}

impl Default for TrayMenuItem {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}
include!("components/classes/ActivityIndicator.rs");
include!("components/classes/ApplicationEvents.rs");
include!("components/classes/Avatar.rs");
include!("components/classes/Badge.rs");
include!("components/classes/Banner.rs");
include!("components/classes/Button.rs");
include!("components/classes/CameraView.rs");
include!("components/classes/CheckBox.rs");
include!("components/classes/ColorEdit.rs");
include!("components/classes/ComboBox.rs");
include!("components/classes/DateEdit.rs");
include!("components/classes/DocViewer.rs");
include!("components/classes/Edit.rs");
include!("components/classes/EmojiPicker.rs");
include!("components/classes/EmptyState.rs");
include!("components/classes/EventInterceptor.rs");
include!("components/classes/FileDropZone.rs");
include!("components/classes/FloatAnimation.rs");
include!("components/classes/FlowLayout.rs");
include!("components/classes/Form.rs");
include!("components/classes/GridLayout.rs");
include!("components/classes/Icon.rs");
include!("components/classes/Image.rs");
include!("components/classes/Label.rs");
include!("components/classes/Layout.rs");
include!("components/classes/Lottie.rs");
include!("components/classes/Markdown.rs");
include!("components/classes/Memo.rs");
include!("components/classes/MenuItem.rs");
include!("components/classes/Notification.rs");
include!("components/classes/OpenDialog.rs");
include!("components/classes/Panel.rs");
include!("components/classes/Popover.rs");
include!("components/classes/PopupMenu.rs");
include!("components/classes/ProgressBar.rs");
include!("components/classes/ProgressCircle.rs");
include!("components/classes/Rectangle.rs");
include!("components/classes/SaveDialog.rs");
include!("components/classes/ScrollBox.rs");
include!("components/classes/SegmentedControl.rs");
include!("components/classes/Switch.rs");
include!("components/classes/TabControl.rs");
include!("components/classes/TabItem.rs");
include!("components/classes/Taskbar.rs");
include!("components/classes/TimeEdit.rs");
include!("components/classes/Timer.rs");
include!("components/classes/TrackBar.rs");
include!("components/classes/TrayIcon.rs");
include!("components/classes/VideoPlayer.rs");
include!("components/classes/VirtualList.rs");
include!("components/classes/Waveform.rs");
include!("components/forms/principal.rs");
include!("components/forms/exemplo_exemplo.rs");
include!("components/forms/componentes_confirmacao.rs");
include!("components/forms/componentes_estado.rs");
include!("components/forms/componentes_componentes.rs");
include!("components/forms/servidor_servidor.rs");
include!("components/forms/login_login.rs");
include!("components/forms/cadastro_cadastro.rs");
include!("components/forms/conversas_conversas.rs");
include!("components/forms/pesquisa_pesquisa.rs");
include!("components/forms/criar_grupo_criar_grupo.rs");
include!("components/forms/dados_do_grupo_dados_do_grupo.rs");
include!("components/forms/pastas_pastas.rs");
include!("components/forms/chat_chat.rs");
include!("components/forms/pasta_aberta_pasta_aberta.rs");
include!("components/forms/chat_selecao.rs");
include!("components/forms/chat_soltar_arquivos.rs");
include!("components/forms/chat_pesquisa_na_conversa.rs");
include!("components/forms/visualizador_pdf_visualizador_pdf.rs");
include!("components/forms/visualizador_office_visualizador_office.rs");
include!("components/forms/visualizador_visualizador.rs");
include!("components/forms/arquivos_arquivo_salvo.rs");
include!("components/forms/chat_gravacao.rs");
include!("components/forms/camera_camera.rs");
include!("components/forms/visualizador_video_visualizador_video.rs");
include!("components/forms/toasts_toast.rs");
include!("components/forms/chamada_recebida.rs");
include!("components/forms/janela_conversa_janela_conversa.rs");
include!("components/forms/chamada_chamando.rs");
include!("components/forms/chamada_escolher_tela.rs");
include!("components/forms/chamada_adicionar.rs");
include!("components/forms/chamadas_chamadas.rs");
include!("components/forms/chat_da_ligacao_chat_da_ligacao.rs");
include!("components/forms/atividades_atividades.rs");
include!("components/forms/anexos_anexos.rs");
include!("components/forms/configuracoes_configuracoes.rs");
include!("components/forms/configuracoes_registro.rs");
include!("components/forms/configuracoes_perfil.rs");
include!("components/forms/perfil_usuario_perfil_usuario.rs");
include!("components/forms/configuracoes_sistema.rs");
include!("components/forms/configuracoes_dispositivos.rs");
include!("components/forms/configuracoes_acessos.rs");
include!("components/forms/configuracoes_cores.rs");
include!("components/forms/chat_encaminhar.rs");
include!("components/forms/chat_agendar.rs");
include!("components/forms/chat_quem_precisa_confirmar.rs");
include!("components/forms/chat_inserir_codigo.rs");
include!("components/forms/chat_nova_votacao.rs");
include!("components/forms/chat_prazo_votacao.rs");
include!("components/forms/chat_agendadas.rs");
include!("components/forms/chat_figurinhas.rs");
include!("components/forms/chat_resumo_conversa.rs");
