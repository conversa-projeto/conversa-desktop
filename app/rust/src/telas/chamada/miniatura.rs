//! Os botões na miniatura da barra de tarefas da janela da chamada (TODO 6.17, FC-717, CHA-13; o
//! contorno da IR-80): o microfone, a câmera e sair, como os do Teams, ao passar o mouse no botão
//! da janela da chamada na barra.
//!
//! - **A regra** ([`botoes`]): os três, sempre na mesma ordem e com os números do `on_button` do
//!   `tskChamando` ([`chamando::MINIATURA_MICROFONE`] e os outros). O microfone e a câmera seguem
//!   as pílulas da janela ([`chamando::pilulas`]): o ícone com o estado (o `mic_off-fill` com o
//!   microfone desligado), vermelho desligado (o `chamada_encerrar` da paleta), travado quando a
//!   pílula está travada; na chamada de áudio, a câmera é o "Ativar vídeo" da pílula (6.18, CHA-16:
//!   só na ativa, e escondida sem a permissão `chamada_video`). O sair é o botão vermelho ("Cancelar"
//!   enquanto chama, "Sair da chamada" depois), travado no "Encerrando...". Testada sem o Windows.
//! - **Os ícones** são os do catálogo do app (`assets/icons/material.txt`, pelo `ui.icon`),
//!   desenhados em pixels aqui ([`desenhar`]): o Aylis só lê o ícone do botão de um PNG no disco.
//! - **O Windows** fica atrás do `BarraDaMiniatura` do `conversa-sistema` (o `ITaskbarList3`): o
//!   `main` liga o do sistema com o `hwnd` do form e o gancho da mensagem `TaskbarButtonCreated`
//!   ([`gancho_do_windows`]); os testes, um falso. Sem nada ligado, nada muda.
//! - **O clique** chega pela mensagem da janela (`WM_COMMAND` com o `THBN_CLICKED`), que a
//!   *subclass* do Aylis entrega ao `on_button` do `tskChamando` pelo número do botão: os mesmos
//!   comandos das pílulas ([`chamando::na_miniatura`]).

use std::collections::HashMap;
use std::sync::Arc;

use aylis::core::{Color, ComponentId, Icon, PointF, Poster, Ui};
use conversa_chamada::{EstadoChamada, FaseChamada};
use conversa_modelo::chamada::TipoChamada;
use conversa_sistema::miniatura::{BarraDaMiniatura, BotaoDaMiniatura, IconeRgba};

use super::chamando::{self, CorDaPilula, MINIATURA_CAMERA, MINIATURA_MICROFONE, MINIATURA_SAIR, Pilula};
use crate::telas::principal::barra_de_tarefas::HwndDoForm;

/// O lado do ícone em pixels: o Windows o reduz ao tamanho do botão (16 a 96 DPI, 24 a 150 %).
pub const LADO_DO_ICONE: u32 = 32;
/// A cor do ícone desligado e do sair (a do botão vermelho da janela).
pub const COR_VERMELHA: &str = "chamada_encerrar";
/// A cor do ícone ligado (a dos ícones dos botões redondos da chamada).
pub const COR_NEUTRA: &str = "chamada_icone_botao";

/// Um botão da miniatura pela regra: o número do `on_button`, o ícone do catálogo, o nome da cor na
/// paleta, a dica (e o nome para o Narrador), se aparece e se aperta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotaoDaChamada {
    pub id: i64,
    pub icone: &'static str,
    pub cor: &'static str,
    pub dica: String,
    pub visivel: bool,
    pub ativo: bool,
}

/// O ícone da pílula na miniatura. As pílulas usam os ícones de traço do web (Heroicons), e o
/// [`desenhar`] daqui só pinta o preenchimento: na miniatura vão os preenchidos equivalentes.
fn icone_preenchido(icone: &'static str) -> &'static str {
    match icone {
        "heroicons:microfone" => "material:mic-fill",
        "heroicons:microfone-desligado" => "material:mic_off-fill",
        "heroicons:video" => "material:videocam-fill",
        "heroicons:video-desligado" => "material:videocam_off-fill",
        outro => outro,
    }
}

fn de_pilula(id: i64, pilula: &Pilula) -> BotaoDaChamada {
    BotaoDaChamada {
        id,
        icone: icone_preenchido(pilula.icone),
        cor: match pilula.cor {
            CorDaPilula::Vermelha => COR_VERMELHA,
            CorDaPilula::Neutra | CorDaPilula::Azul => COR_NEUTRA,
        },
        dica: pilula.nome.clone(),
        visivel: pilula.visivel,
        ativo: pilula.ativa,
    }
}

/// Os três botões da miniatura pelo estado da chamada (a regra, sem o Windows): o microfone, a
/// câmera e sair, nesta ordem. O Windows não aceita botões novos depois dos primeiros: a câmera da
/// chamada de áudio vai escondida, e não fora da lista.
pub fn botoes(estado: &EstadoChamada, eu: Option<i64>) -> Vec<BotaoDaChamada> {
    let p = chamando::pilulas(estado, eu);
    let pode_sair = matches!(
        estado.fase,
        FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa
    );
    vec![
        de_pilula(MINIATURA_MICROFONE, &p.microfone),
        de_pilula(MINIATURA_CAMERA, &p.camera),
        BotaoDaChamada {
            id: MINIATURA_SAIR,
            icone: "material:call_end-fill",
            cor: COR_VERMELHA,
            dica: chamando::texto_do_botao(estado.fase),
            visivel: true,
            ativo: pode_sair,
        },
    ]
}

/// O ícone do catálogo em pixels RGBA, `lado` × `lado`, na `cor`: o preenchimento (a regra não
/// zero, a do `fill_path`) com 4 × 4 amostras por pixel para a borda suave. O desenho só usa o
/// caminho do ícone: sem janela e sem o renderizador.
pub fn desenhar(icone: &Icon, cor: Color, lado: u32) -> IconeRgba {
    const AMOSTRAS: u32 = 4;
    let escala = lado as f32 / icone.size.max(1.0);
    let figuras: Vec<Vec<PointF>> = icone
        .fill
        .flatten(8)
        .into_iter()
        .map(|(pontos, _)| pontos)
        .filter(|pontos| pontos.len() >= 3)
        .map(|pontos| {
            pontos
                .into_iter()
                .map(|p| PointF::new(p.x * escala, p.y * escala))
                .collect()
        })
        .collect();
    let mut pixels = vec![0u8; (lado as usize) * (lado as usize) * 4];
    for y in 0..lado {
        for x in 0..lado {
            let mut dentro = 0u32;
            for sy in 0..AMOSTRAS {
                for sx in 0..AMOSTRAS {
                    let p = PointF::new(
                        x as f32 + (sx as f32 + 0.5) / AMOSTRAS as f32,
                        y as f32 + (sy as f32 + 0.5) / AMOSTRAS as f32,
                    );
                    if voltas(&figuras, p) != 0 {
                        dentro += 1;
                    }
                }
            }
            if dentro > 0 {
                let i = ((y as usize) * (lado as usize) + x as usize) * 4;
                let alfa = u32::from(cor.a) * dentro / (AMOSTRAS * AMOSTRAS);
                pixels[i..i + 4].copy_from_slice(&[cor.r, cor.g, cor.b, u8::try_from(alfa).unwrap_or(u8::MAX)]);
            }
        }
    }
    IconeRgba {
        largura: lado,
        altura: lado,
        pixels,
    }
}

/// As voltas das figuras em torno de `p` (o mesmo cálculo do `Path::contains` do Aylis, com as
/// figuras já achatadas uma vez só).
fn voltas(figuras: &[Vec<PointF>], p: PointF) -> i32 {
    let mut voltas = 0;
    for pontos in figuras {
        let n = pontos.len();
        for i in 0..n {
            let (a, b) = (pontos[i], pontos[(i + 1) % n]);
            let lado = (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y);
            if a.y <= p.y {
                if b.y > p.y && lado > 0.0 {
                    voltas += 1;
                }
            } else if b.y <= p.y && lado < 0.0 {
                voltas -= 1;
            }
        }
    }
    voltas
}

/// Como ouvir a mensagem `TaskbarButtonCreated` da janela do form (no app, pelo gancho de mensagens
/// do Aylis, [`gancho_do_windows`]): `ouvir` liga e devolve o número do gancho; `soltar` desliga.
#[derive(Clone, Copy)]
pub struct GanchoDoBotaoCriado {
    pub ouvir: fn(ComponentId, Poster) -> u64,
    pub soltar: fn(ComponentId, u64),
}

/// A miniatura ligada (pelo `main` ou pelo teste) e o que já foi posto, no `Ui`.
#[derive(Default)]
struct MiniaturaDoApp {
    ligada: Option<(Arc<dyn BarraDaMiniatura>, HwndDoForm, Option<GanchoDoBotaoCriado>)>,
    /// O gancho da janela aberta: o form e o número.
    gancho: Option<(ComponentId, u64)>,
    /// Os botões que o Windows aceitou por último, e em que janela: o mesmo de novo não vai.
    postos: Option<(isize, Vec<BotaoDaMiniatura>)>,
    /// Os ícones já desenhados, pelo nome e pela cor.
    icones: HashMap<(&'static str, [u8; 4]), Arc<IconeRgba>>,
}

/// Liga os botões da miniatura: quem os põe, como achar o `hwnd` da janela e como ouvir o botão da
/// janela nascer na barra (`None` nos testes, que chamam o [`botao_criado`]).
pub fn usar_a_miniatura(
    ui: &mut Ui,
    barra: Arc<dyn BarraDaMiniatura>,
    hwnd: HwndDoForm,
    gancho: Option<GanchoDoBotaoCriado>,
) {
    ui.extension::<MiniaturaDoApp>().ligada = Some((barra, hwnd, gancho));
}

/// O ícone de um botão, desenhado uma vez por nome e cor.
fn icone(ui: &mut Ui, nome: &'static str, cor: Color) -> Option<Arc<IconeRgba>> {
    let chave = (nome, [cor.r, cor.g, cor.b, cor.a]);
    if let Some(pronto) = ui.extension_ref::<MiniaturaDoApp>().and_then(|m| m.icones.get(&chave)) {
        return Some(Arc::clone(pronto));
    }
    let Some(desenho) = ui.icon(nome).cloned() else {
        tracing::warn!(icone = nome, "o ícone do botão da miniatura não está no app");
        return None;
    };
    let pronto = Arc::new(desenhar(&desenho, cor, LADO_DO_ICONE));
    ui.extension::<MiniaturaDoApp>()
        .icones
        .insert(chave, Arc::clone(&pronto));
    Some(pronto)
}

/// Os botões como o Windows os recebe (com os ícones desenhados nas cores do tema de agora).
fn nativos(ui: &mut Ui, estado: &EstadoChamada) -> Vec<BotaoDaMiniatura> {
    let eu = crate::telas::nucleo(ui).and_then(|nucleo| *nucleo.usuario().borrow());
    let mut botoes = botoes(estado, eu);
    // O "Ativar vídeo" só para quem pode ligar o vídeo, como a pílula da janela.
    if estado.tipo == TipoChamada::Audio
        && !chamando::pode_ligar_o_video(ui)
        && let Some(camera) = botoes.iter_mut().find(|b| b.id == MINIATURA_CAMERA)
    {
        camera.visivel = false;
    }
    botoes
        .into_iter()
        .map(|b| {
            let cor = ui.theme().color(b.cor);
            BotaoDaMiniatura {
                id: u32::try_from(b.id).unwrap_or_default(),
                icone: icone(ui, b.icone, cor),
                dica: b.dica,
                visivel: b.visivel,
                ativo: b.ativo,
            }
        })
        .collect()
}

/// A janela da chamada (`form`) com o estado de agora: põe ou atualiza os botões da miniatura. O
/// gancho do botão criado entra antes de a janela existir (o `preencher` roda antes do `show`), para
/// não perder a mensagem. Sem a janela na barra ainda, o Windows recusa, e os botões vão quando ela
/// nascer ([`botao_criado`]).
pub fn aplicar(ui: &mut Ui, form: ComponentId, estado: &EstadoChamada) {
    let Some((barra, hwnd, gancho)) = ui.extension_ref::<MiniaturaDoApp>().and_then(|m| m.ligada.clone()) else {
        return;
    };
    if let Some(gancho) = gancho
        && ui
            .extension_ref::<MiniaturaDoApp>()
            .is_none_or(|m| m.gancho.is_none_or(|(de, _)| de != form))
    {
        let numero = (gancho.ouvir)(form, ui.poster());
        ui.extension::<MiniaturaDoApp>().gancho = Some((form, numero));
    }
    let Some(janela) = hwnd(form) else {
        return;
    };
    let botoes = nativos(ui, estado);
    let ja_postos = ui
        .extension_ref::<MiniaturaDoApp>()
        .and_then(|m| m.postos.as_ref())
        .is_some_and(|(de, postos)| *de == janela && *postos == botoes);
    if ja_postos {
        return;
    }
    if barra.definir(janela, &botoes) {
        ui.extension::<MiniaturaDoApp>().postos = Some((janela, botoes));
    }
}

/// O botão da janela da chamada nasceu na barra (o `TaskbarButtonCreated`: a janela apareceu, ou o
/// Explorer reiniciou): os botões vão de novo, com o estado de agora.
pub fn botao_criado(ui: &mut Ui, form: ComponentId) {
    // O Aylis refaz os selos de todas as janelas quando um botão nasce: o da principal, com a
    // descrição (DSK-15), vai de novo por cima.
    crate::telas::principal::barra_de_tarefas::refazer_o_selo(ui);
    let Some((barra, hwnd, _)) = ui.extension_ref::<MiniaturaDoApp>().and_then(|m| m.ligada.clone()) else {
        return;
    };
    if chamando::aberta(ui) != Some(form) {
        return;
    }
    if let Some(janela) = hwnd(form) {
        barra.botao_recriado(janela);
    }
    ui.extension::<MiniaturaDoApp>().postos = None;
    if let Some(gerenciador) = super::gerenciador(ui) {
        aplicar(ui, form, &gerenciador.atual());
    }
}

/// A janela da chamada vai fechar: o gancho sai, e a barra solta os ícones dela.
pub fn esquecer(ui: &mut Ui, form: ComponentId) {
    let Some((barra, hwnd, gancho)) = ui.extension_ref::<MiniaturaDoApp>().and_then(|m| m.ligada.clone()) else {
        return;
    };
    let guardado = ui.extension::<MiniaturaDoApp>();
    let numero = guardado.gancho.take_if(|(de, _)| *de == form).map(|(_, numero)| numero);
    guardado.postos = None;
    if let (Some(gancho), Some(numero)) = (gancho, numero) {
        (gancho.soltar)(form, numero);
    }
    if let Some(janela) = hwnd(form) {
        barra.esquecer(janela);
    }
}

/// O gancho do Windows: a mensagem `TaskbarButtonCreated` da janela do form, pelo `on_message` do
/// Aylis, chama o [`botao_criado`] na tela (o gancho não recebe o `Ui`).
#[cfg(windows)]
pub fn gancho_do_windows() -> GanchoDoBotaoCriado {
    fn ouvir(form: ComponentId, poster: Poster) -> u64 {
        aylis::platform::win::on_message(form, move |m| {
            if conversa_sistema::miniatura::e_o_botao_criado(m.message) {
                poster.post(move |ui| botao_criado(ui, form));
            }
            aylis::platform::win::MessageReply::Default
        })
    }
    fn soltar(form: ComponentId, numero: u64) {
        aylis::platform::win::remove_message_hook(form, numero);
    }
    GanchoDoBotaoCriado { ouvir, soltar }
}

#[cfg(test)]
mod testes {
    use conversa_chamada::MidiaLocal;

    use super::*;

    fn estado(fase: FaseChamada, tipo: TipoChamada, midia: MidiaLocal) -> EstadoChamada {
        EstadoChamada {
            fase,
            tipo,
            chamada_id: Some(20),
            midia_local: midia,
            microfone_ligado: true,
            camera_ligada: true,
            ..EstadoChamada::default()
        }
    }

    fn resumo(botoes: &[BotaoDaChamada]) -> Vec<(i64, &'static str, &'static str, bool, bool)> {
        botoes
            .iter()
            .map(|b| (b.id, b.icone, b.cor, b.visivel, b.ativo))
            .collect()
    }

    #[test]
    fn na_de_audio_a_camera_e_o_ativar_video_so_na_ativa() {
        // A pílula da câmera na de áudio é o "Ativar vídeo" (6.18, CHA-16), e a miniatura a segue.
        let b = botoes(
            &estado(FaseChamada::Ativa, TipoChamada::Audio, MidiaLocal::Audio),
            Some(7),
        );
        assert_eq!(
            resumo(&b),
            [
                (MINIATURA_MICROFONE, "material:mic-fill", COR_NEUTRA, true, true),
                (MINIATURA_CAMERA, "material:videocam-fill", COR_NEUTRA, true, true),
                (MINIATURA_SAIR, "material:call_end-fill", COR_VERMELHA, true, true),
            ]
        );
        assert_eq!(b[0].dica, "Microfone ligado");
        assert_eq!(b[1].dica, "Ativar vídeo");
        assert_eq!(b[2].dica, chamando::texto_do_botao(FaseChamada::Ativa));
        // Enquanto chama, a câmera da de áudio fica escondida (o vídeo só liga na ativa).
        let chamando_ = botoes(
            &estado(FaseChamada::Chamando, TipoChamada::Audio, MidiaLocal::Audio),
            Some(7),
        );
        assert!(!chamando_[1].visivel, "{chamando_:?}");
    }

    #[test]
    fn o_mudo_troca_o_icone_e_a_cor_do_microfone() {
        let mut e = estado(FaseChamada::Ativa, TipoChamada::Audio, MidiaLocal::Audio);
        e.microfone_ligado = false;
        let b = botoes(&e, Some(7));
        assert_eq!(b[0].icone, "material:mic_off-fill");
        assert_eq!(b[0].cor, COR_VERMELHA);
        assert_eq!(b[0].dica, "Microfone desligado");
        assert!(b[0].ativo, "desligado, continua apertando para ligar");
    }

    #[test]
    fn na_de_video_a_camera_aparece_e_segue_a_camera() {
        let mut e = estado(FaseChamada::Ativa, TipoChamada::Video, MidiaLocal::AudioVideo);
        let b = botoes(&e, Some(7));
        assert_eq!(
            (b[1].icone, b[1].cor, b[1].visivel, b[1].ativo),
            ("material:videocam-fill", COR_NEUTRA, true, true)
        );
        e.camera_ligada = false;
        let b = botoes(&e, Some(7));
        assert_eq!((b[1].icone, b[1].cor), ("material:videocam_off-fill", COR_VERMELHA));
        assert_eq!(b[1].dica, "Câmera desligada");
    }

    #[test]
    fn chamando_o_sair_cancela_e_encerrando_tudo_trava() {
        let chamando_ = botoes(
            &estado(FaseChamada::Chamando, TipoChamada::Audio, MidiaLocal::Audio),
            Some(7),
        );
        assert_eq!(chamando_[2].dica, chamando::texto_do_botao(FaseChamada::Chamando));
        assert!(chamando_[2].ativo);

        let encerrando = botoes(
            &estado(FaseChamada::Encerrando, TipoChamada::Audio, MidiaLocal::Audio),
            Some(7),
        );
        assert!(encerrando.iter().all(|b| !b.ativo), "{encerrando:?}");
        assert!(encerrando[2].visivel);
    }

    #[test]
    fn sempre_os_tres_na_mesma_ordem() {
        for fase in [
            FaseChamada::Chamando,
            FaseChamada::Conectando,
            FaseChamada::Ativa,
            FaseChamada::Encerrando,
        ] {
            for (tipo, midia) in [
                (TipoChamada::Audio, MidiaLocal::Audio),
                (TipoChamada::Video, MidiaLocal::AudioVideo),
                (TipoChamada::Video, MidiaLocal::Nenhuma),
            ] {
                let ids: Vec<i64> = botoes(&estado(fase, tipo, midia), Some(7))
                    .iter()
                    .map(|b| b.id)
                    .collect();
                assert_eq!(ids, [MINIATURA_MICROFONE, MINIATURA_CAMERA, MINIATURA_SAIR]);
            }
        }
    }

    #[test]
    fn o_desenho_preenche_o_meio_e_deixa_os_cantos_transparentes() {
        // Um quadrado de 0,25 a 0,75 numa grade de 100.
        let icone = Icon::from_svg("", "M25 25h50v50H25Z", 100.0).expect("o caminho");
        let cor = Color::rgba(0xD4, 0x42, 0x42, 0xFF);
        let desenho = desenhar(&icone, cor, 16);
        assert_eq!(
            (desenho.largura, desenho.altura, desenho.pixels.len()),
            (16, 16, 16 * 16 * 4)
        );
        let pixel = |x: usize, y: usize| desenho.pixels[(y * 16 + x) * 4..(y * 16 + x) * 4 + 4].to_vec();
        assert_eq!(pixel(8, 8), [0xD4, 0x42, 0x42, 0xFF], "o meio, cheio na cor");
        assert_eq!(pixel(0, 0), [0, 0, 0, 0], "o canto, transparente");
        assert_eq!(pixel(15, 15), [0, 0, 0, 0]);
        // A borda em 4 = 25 % de 16: o pixel 4 inteiro dentro, o 3 inteiro fora.
        assert_eq!(pixel(4, 8)[3], 0xFF);
        assert_eq!(pixel(3, 8)[3], 0);
    }

    #[test]
    fn a_borda_no_meio_do_pixel_sai_meio_transparente() {
        // De 3 a 5 numa grade de 8 com 4 pixels (de 1,5 a 2,5): a borda cai no meio do pixel 1 e do 2.
        let icone = Icon::from_svg("", "M3 0h2v8H3Z", 8.0).expect("o caminho");
        let desenho = desenhar(&icone, Color::rgba(0, 0, 0, 0xFF), 4);
        let alfa = |x: usize| desenho.pixels[(4 + x) * 4 + 3];
        assert_eq!([alfa(0), alfa(1), alfa(2), alfa(3)], [0, 0x7F, 0x7F, 0]);
    }
}
