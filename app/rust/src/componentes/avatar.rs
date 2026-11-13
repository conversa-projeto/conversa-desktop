//! O avatar do Conversa (GER-07 e a bolinha do PRE-01): a foto, ou a inicial do nome sobre as
//! cores da paleta (`avatar_fundo` e `avatar_letra`), com a presença no canto.
//!
//! Não é o `Avatar` do Aylis por três diferenças com o web e o Kotlin (K `core/ui`
//! `Avatar.kt`):
//! - o do Aylis põe duas iniciais (primeiro e último nome), cada uma pelo primeiro *caractere*.
//!   Aqui é uma só, pelo primeiro **grafema**: o emoji inteiro (com o tom de pele, a família, a
//!   bandeira) e a letra com o acento combinado;
//! - o do Aylis tira a cor do nome, numa lista de cores dele, que não estão em
//!   `docs/design/cores.md` (§8, regra 1). Aqui a cor é a da paleta, a mesma para todos, como
//!   no FMX e no Kotlin;
//! - a foto que não se lê (arquivo estragado, formato sem decodificador) deixa o avatar do
//!   Aylis vazio. Aqui o desenho volta para a inicial.
//!
//! O grupo com emoji (CON-15) mostra o emoji no lugar da inicial, maior.
//!
//! A classe é do app e entra no `Ui` por [`registrar`](super::registrar). O gerador de código
//! da IDE só conhece as classes do Aylis, então a tela cria o avatar pelo código
//! (`ui.create(CLASSE, Some(pai))`) e não no JSON do form.

use std::cell::Cell;

use aylis::controls::Presence;
use aylis::core::{
    Brush, Canvas, Component, ControlBase, FontWeight, Image, PaintCtx, RectF, TextAlign, leaf_control, properties,
};
use unicode_segmentation::UnicodeSegmentation;

/// O nome da classe no `Ui` (`ui.create(CLASSE, …)`).
pub const CLASSE: &str = "AvatarConversa";

/// A primeira "letra" de verdade do nome: o primeiro grafema, em maiúscula. Funciona com o
/// acento combinado e com o emoji. Nome vazio vira "?" (K `inicialDoNome`).
pub fn inicial_do_nome(nome: &str) -> String {
    nome.trim()
        .graphemes(true)
        .next()
        .map_or_else(|| "?".to_string(), str::to_uppercase)
}

/// O avatar redondo do Conversa. Propriedades: `display_name` (de onde sai a inicial),
/// `emoji` (o do grupo) e `presence`. A foto entra pelo código, com
/// [`set_foto`](Self::set_foto).
pub struct AvatarConversa {
    pub base: ControlBase,
    /// O nome da pessoa ou do grupo. Não é o `name` do componente.
    pub display_name: String,
    /// O emoji do grupo (CON-15): fica no lugar da inicial quando não há foto.
    pub emoji: String,
    /// A bolinha: `online` verde, `away` amarela (ausente); `offline` cinza, só no próprio
    /// avatar (PRE-02); `none` sem bolinha.
    pub presence: Presence,
    foto: Option<Image>,
    /// A última pintura não conseguiu ler a foto e desenhou a inicial.
    foto_falhou: Cell<bool>,
}

impl Default for AvatarConversa {
    fn default() -> Self {
        let mut base = ControlBase::new(40.0, 40.0);
        base.set_hit_test(false);
        Self {
            base,
            display_name: String::new(),
            emoji: String::new(),
            presence: Presence::None,
            foto: None,
            foto_falhou: Cell::new(false),
        }
    }
}

impl AvatarConversa {
    /// Troca a foto (`None`: a inicial). A foto vem baixada pelo app (`Image::encoded`).
    pub fn set_foto(&mut self, foto: Option<Image>) {
        self.foto = foto;
        self.foto_falhou.set(false);
    }

    pub fn tem_foto(&self) -> bool {
        self.foto.is_some()
    }

    /// A foto não pôde ser lida na última pintura (o avatar mostra a inicial no lugar).
    pub fn foto_falhou(&self) -> bool {
        self.foto_falhou.get()
    }

    /// O que aparece sem a foto: o emoji do grupo ou a inicial do nome.
    pub fn texto(&self) -> String {
        match self.emoji.trim() {
            "" => inicial_do_nome(&self.display_name),
            emoji => emoji.to_string(),
        }
    }

    fn cor_da_presenca(&self) -> Option<&'static str> {
        match self.presence {
            Presence::None => None,
            Presence::Online => Some("online"),
            Presence::Away => Some("ausente"),
            // O Conversa não tem "ocupado"; fica o vermelho da paleta, se alguém usar.
            Presence::Busy => Some("erro"),
            Presence::Offline => Some("icone_discreto"),
        }
    }
}

/// A foto cobrindo o círculo (corta as sobras, como o `ContentScale.Crop` do Kotlin). Falso se
/// a imagem não se lê.
fn desenhar_foto(canvas: &mut dyn Canvas, foto: &Image, area: RectF, raio: f32) -> bool {
    let Some(tamanho) = canvas.image_size(foto) else {
        return false;
    };
    if tamanho.width <= 0.0 || tamanho.height <= 0.0 {
        return false;
    }
    let lado = tamanho.width.min(tamanho.height);
    let origem = RectF::new((tamanho.width - lado) / 2.0, (tamanho.height - lado) / 2.0, lado, lado);
    canvas.save();
    canvas.clip_round_rect(area, raio);
    canvas.draw_image(foto, origem, area, 1.0);
    canvas.restore();
    true
}

impl Component for AvatarConversa {
    leaf_control!("AvatarConversa");

    properties! {
        display_name: String => "Appearance",
        emoji: String => "Appearance",
        presence: Presence => "Appearance",
    }

    fn paint(&self, canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>) {
        let lado = ctx.rect.width.min(ctx.rect.height);
        let area = RectF::new(
            (ctx.rect.width - lado) / 2.0,
            (ctx.rect.height - lado) / 2.0,
            lado,
            lado,
        );
        let raio = lado / 2.0;
        let com_foto = self
            .foto
            .as_ref()
            .is_some_and(|foto| desenhar_foto(canvas, foto, area, raio));
        self.foto_falhou.set(self.foto.is_some() && !com_foto);
        if !com_foto {
            // As cores próprias do controle (`fill`, `text_color`) valem por cima das da paleta.
            let fundo = ctx.colors.fill.unwrap_or_else(|| ctx.theme.color("avatar_fundo"));
            canvas.fill_ellipse(area, &Brush::Solid(fundo));
            let mut letra = ctx.text_style();
            letra.color = ctx.colors.text.unwrap_or_else(|| ctx.theme.color("avatar_letra"));
            letra.h_align = TextAlign::Center;
            letra.v_align = TextAlign::Center;
            // As proporções do Kotlin: a letra a 42 % do lado, o emoji a 50 %.
            let emoji = !self.emoji.trim().is_empty();
            letra.font.size = (lado * if emoji { 0.5 } else { 0.42 }).max(8.0);
            letra.font.weight = FontWeight::SemiBold;
            canvas.draw_text(&self.texto(), area, &letra);
        }
        if let Some(token) = self.cor_da_presenca() {
            // A bolinha no canto, com um anel da cor da superfície para destacar da foto.
            let diametro = (lado * 0.3).max(10.0);
            let bolinha = RectF::new(area.right() - diametro, area.bottom() - diametro, diametro, diametro);
            canvas.fill_ellipse(bolinha, &Brush::Solid(ctx.theme.color("surface")));
            canvas.fill_ellipse(bolinha.inflate(-2.0), &Brush::Solid(ctx.theme.color(token)));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_inicial_e_o_primeiro_grafema_em_maiuscula() {
        assert_eq!(inicial_do_nome("Ana Souza"), "A");
        assert_eq!(inicial_do_nome("  élcio"), "É");
        // O "e" com o acento combinado (dois caracteres) continua um grafema só.
        assert_eq!(inicial_do_nome("e\u{301}lcio"), "E\u{301}");
        assert_eq!(inicial_do_nome("bruno"), "B");
    }

    #[test]
    fn o_emoji_entra_inteiro() {
        assert_eq!(inicial_do_nome("😀 Festa"), "😀");
        assert_eq!(inicial_do_nome("👍🏽 Time"), "👍🏽", "com o tom de pele");
        assert_eq!(inicial_do_nome("👨‍👩‍👧 Família"), "👨‍👩‍👧", "a família, com os ZWJ");
        assert_eq!(inicial_do_nome("🇧🇷 Brasil"), "🇧🇷", "a bandeira, dois indicadores");
        assert_eq!(inicial_do_nome("❤️ Amor"), "❤️", "com o seletor de emoji");
    }

    #[test]
    fn nome_vazio_vira_interrogacao() {
        assert_eq!(inicial_do_nome(""), "?");
        assert_eq!(inicial_do_nome("   "), "?");
    }

    #[test]
    fn o_emoji_do_grupo_fica_no_lugar_da_inicial() {
        let mut avatar = AvatarConversa {
            display_name: "Família".into(),
            ..Default::default()
        };
        assert_eq!(avatar.texto(), "F");
        avatar.emoji = "🏠".into();
        assert_eq!(avatar.texto(), "🏠");
        avatar.emoji = "  ".into();
        assert_eq!(avatar.texto(), "F", "emoji em branco não conta");
    }
}
