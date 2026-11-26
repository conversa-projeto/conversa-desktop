//! Os diálogos do Conversa (GER-03; K `core/ui` `Dialogos.kt`; W
//! `components/DialogoConfirmacao.vue`): a confirmação, com a variante perigo, e o aviso só com
//! "OK".
//!
//! O form é o `frmConfirmacao` do projeto, e não a caixa de mensagem do Aylis (`confirm`,
//! `MessageDialog`), que no `db6f961`:
//! - não fecha com o Esc (só pelo X da janela);
//! - na variante perigo, põe o foco no botão vermelho, e o Enter confirmaria a exclusão;
//! - não deixa trocar o texto do "Cancelar" ("Voltar" / "Cancelar envio" na agendada);
//! - põe um ícone que o web e o Kotlin não têm.
//!
//! (registrado como IR-31 no doc 09).
//!
//! O comportamento é o do web:
//! - título, mensagem, "Cancelar" e "OK", com os dois textos trocáveis;
//! - na variante perigo, o botão de confirmar fica vermelho e o foco começa no "Cancelar", para
//!   um Enter sem pensar não excluir; nos outros casos, o foco começa no de confirmar;
//! - o Esc e o X cancelam, e o Enter aciona o botão com foco;
//! - um diálogo novo responde "não" ao que estava aberto.

use aylis::core::{ComponentId, ModalResult, TextStyle, Ui};

use crate::generated::{ButtonStyle, FrmConfirmacao};

/// A largura da janela (o `max-w-sm` do web, com a margem).
pub const LARGURA: f64 = 420.0;
/// A maior altura do texto da mensagem; o que passar fica cortado (mensagens de confirmação
/// são curtas).
const ALTURA_MAXIMA_DA_MENSAGEM: f64 = 360.0;
/// A altura do resto do form: o padding (20 + 20), o título (28), a margem da mensagem (8), a
/// dos botões (16) e os botões (32). As medidas são as de `forms/componentes/confirmacao.json`.
const ALTURA_FORA_DA_MENSAGEM: f64 = 20.0 + 28.0 + 8.0 + 16.0 + 32.0 + 20.0;
/// O padding dos dois lados (`forms/componentes/confirmacao.json`).
const PADDING_HORIZONTAL: f64 = 40.0;

/// O que a confirmação mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmacao {
    pub titulo: String,
    pub mensagem: String,
    /// O botão de confirmar ("OK" se não trocar).
    pub confirmar: String,
    /// O botão de cancelar ("Cancelar" se não trocar).
    pub cancelar: String,
    /// Ação destrutiva: o botão de confirmar vermelho e o foco no cancelar.
    pub perigo: bool,
}

impl Confirmacao {
    pub fn new(titulo: impl Into<String>, mensagem: impl Into<String>) -> Self {
        Self {
            titulo: titulo.into(),
            mensagem: mensagem.into(),
            confirmar: aylis::tr("OK"),
            cancelar: aylis::tr("Cancelar"),
            perigo: false,
        }
    }

    /// O texto do botão de confirmar ("Ocultar", "Excluir"...).
    pub fn confirmar_com(mut self, texto: impl Into<String>) -> Self {
        self.confirmar = texto.into();
        self
    }

    /// O texto do botão de cancelar ("Voltar"...).
    pub fn cancelar_com(mut self, texto: impl Into<String>) -> Self {
        self.cancelar = texto.into();
        self
    }

    /// A variante perigo.
    pub fn perigosa(mut self) -> Self {
        self.perigo = true;
        self
    }
}

/// O diálogo aberto agora, se houver (um por `Ui`).
#[derive(Default)]
struct DialogoAberto(Option<ComponentId>);

/// O form do diálogo aberto, se houver.
pub fn aberto(ui: &Ui) -> Option<ComponentId> {
    ui.extension_ref::<DialogoAberto>()
        .and_then(|d| d.0)
        .filter(|&form| ui.is_open(form))
}

/// Abre a confirmação. `responder` recebe `true` no confirmar e `false` no cancelar (botão, Esc,
/// X ou outro diálogo que abriu por cima). Devolve o form aberto.
pub fn confirmar(
    ui: &mut Ui,
    confirmacao: Confirmacao,
    responder: impl FnOnce(&mut Ui, bool) + 'static,
) -> Result<ComponentId, aylis::Error> {
    abrir(ui, confirmacao, false, Box::new(responder))
}

/// Abre um aviso só com o "OK" (o modo aviso do web; K `DialogoAviso`). `ao_fechar` roda quando
/// ele fecha, pelo botão, pelo Esc ou pelo X.
pub fn avisar(
    ui: &mut Ui,
    titulo: impl Into<String>,
    mensagem: impl Into<String>,
    ao_fechar: impl FnOnce(&mut Ui) + 'static,
) -> Result<ComponentId, aylis::Error> {
    let aviso = Confirmacao::new(titulo, mensagem);
    abrir(ui, aviso, true, Box::new(move |ui, _| ao_fechar(ui)))
}

type Resposta = Box<dyn FnOnce(&mut Ui, bool)>;

fn abrir(ui: &mut Ui, dialogo: Confirmacao, so_aviso: bool, responder: Resposta) -> Result<ComponentId, aylis::Error> {
    // Um diálogo novo responde "não" ao anterior (GER-03).
    if let Some(anterior) = aberto(ui) {
        ui.set_modal_result(anterior, ModalResult::Cancel);
    }
    let form = ui.create_form_instance("frmConfirmacao")?;
    let Some(c) = FrmConfirmacao::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("O diálogo de confirmação não abriu.").into());
    };
    c.lblTitulo.set_text(ui, dialogo.titulo.as_str());
    c.lblMensagem.set_text(ui, dialogo.mensagem.as_str());
    c.btnConfirmar.set_text(ui, dialogo.confirmar.as_str());
    c.btnConfirmar.set_style(
        ui,
        if dialogo.perigo {
            ButtonStyle::Danger
        } else {
            ButtonStyle::Accent
        },
    );
    c.btnCancelar.set_text(ui, dialogo.cancelar.as_str());
    c.btnCancelar.set_visible(ui, !so_aviso);
    let estilo = TextStyle {
        font: ui.font_of(c.lblMensagem.id),
        wrap: true,
        ..Default::default()
    };
    let largura = (LARGURA - PADDING_HORIZONTAL) as f32;
    let mensagem = f64::from(
        ui.measure_text_wrapped(&dialogo.mensagem, &estilo, largura)
            .height
            .ceil(),
    ) + 2.0;
    c.form
        .set_height(ui, ALTURA_FORA_DA_MENSAGEM + mensagem.min(ALTURA_MAXIMA_DA_MENSAGEM));
    c.form.set_width(ui, LARGURA);
    ui.show_modal(form, move |ui, resultado| {
        let ext = ui.extension::<DialogoAberto>();
        if ext.0 == Some(form) {
            ext.0 = None;
        }
        ui.free(form);
        responder(ui, resultado == ModalResult::Ok);
    })?;
    ui.extension::<DialogoAberto>().0 = Some(form);
    let foco = if dialogo.perigo && !so_aviso {
        c.btnCancelar.id
    } else {
        c.btnConfirmar.id
    };
    ui.set_focus(foco);
    Ok(form)
}
