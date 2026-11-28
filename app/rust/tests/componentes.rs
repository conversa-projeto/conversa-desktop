//! Teste da 1.6 (`TODO.md`): a vitrine dos componentes base (`frmComponentes`) sem janela.
//!
//! - os avatares: a inicial pelo grafema, o emoji, a foto e a volta para a inicial quando a foto
//!   não se lê, a bolinha de presença, tudo nas cores da paleta (pintados num canvas que grava);
//! - os diálogos: o foco no "Cancelar" na variante perigo, o Esc, o Enter, os textos trocados, o
//!   aviso só com "OK" e o diálogo novo que responde "não" ao anterior;
//! - a faixa de erro e o × dela;
//! - os estados Carregando, Vazio, Erro (com o "Tentar de novo") e o conteúdo.
//!
//! Os cliques no × da faixa e no "Tentar de novo" vão pela posição que a pintura grava, como um
//! clique de verdade.

use std::cell::Cell;
use std::rc::Rc;

use aylis::core::pages::{Op, RecordingCanvas};
use aylis::core::{Color, ComponentId, Image, Key, KeyEvent, Modifiers, PointF, PointerEvent, RectF, TextMode, Ui};
use conversa::componentes::avatar::AvatarConversa;
use conversa::componentes::dialogos::{self, Confirmacao};
use conversa::componentes::estado::{PainelDeEstado, TextosDoEstado};
use conversa::generated::BannerStyle;
use conversa::generated::ButtonStyle;
use conversa::generated::componentes_componentes::AVATARES;
use conversa::generated::{FrmComponentes, FrmComponentesComponents, FrmConfirmacao, FrmConfirmacaoComponents};
use conversa::telas::EstadoDaTela;

struct Vitrine {
    app: aylis::Application,
    form: ComponentId,
    c: FrmComponentesComponents,
}

impl Vitrine {
    fn ui(&mut self) -> &mut Ui {
        &mut self.app.ui
    }

    fn resposta(&self) -> String {
        self.c.lblResposta.text(&self.app.ui)
    }

    fn avatares(&self) -> Vec<ComponentId> {
        FrmComponentes::get(&self.app.ui)
            .expect("a vitrine está aberta")
            .data
            .avatares
            .clone()
    }

    fn painel(&self) -> PainelDeEstado {
        FrmComponentes::get(&self.app.ui)
            .expect("a vitrine está aberta")
            .data
            .painel
            .expect("o painel foi embutido")
    }
}

fn abrir() -> Vitrine {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    // O projeto desenha o texto no modo `core` (cada letra vira um caminho: `text` do
    // `.aylisproj`). Aqui fica o `native`, para o canvas que grava guardar o texto e o teste ler
    // qual foi; o desenho de verdade, a captura do exemplo `vitrine` mostra.
    ui.set_text_mode(TextMode::Native);
    let form = FrmComponentes::create(ui).expect("a vitrine existe");
    ui.show(form).expect("abre");
    ui.process_posted();
    let c = FrmComponentes::components_of(ui, form).expect("os componentes da vitrine");
    Vitrine { app, form, c }
}

fn pintar(ui: &mut Ui, id: ComponentId) -> Vec<Op> {
    let mut canvas = RecordingCanvas::new(None);
    ui.paint(id, &mut canvas);
    canvas.ops
}

fn cor(hex: &str) -> Color {
    Color::from_hex(hex).expect("cor válida")
}

/// O diálogo aberto e os componentes dele.
fn dialogo(ui: &Ui) -> (ComponentId, FrmConfirmacaoComponents) {
    let form = dialogos::aberto(ui).expect("há um diálogo aberto");
    (
        form,
        FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo"),
    )
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers: Modifiers::default(),
            repeat: false,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

/// Um clique do mouse no ponto `p` do form.
fn clicar_em(ui: &mut Ui, form: ComponentId, p: PointF) {
    let evento = PointerEvent {
        position: p,
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.process_posted();
}

fn centro(r: RectF) -> PointF {
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// O retângulo que cobre os contornos de um desenho.
fn caixa(contornos: &[(Vec<PointF>, bool)]) -> Option<RectF> {
    let pontos: Vec<PointF> = contornos.iter().flat_map(|(pts, _)| pts.iter().copied()).collect();
    let (x0, y0) = pontos
        .iter()
        .fold((f32::MAX, f32::MAX), |(x, y), p| (x.min(p.x), y.min(p.y)));
    let (x1, y1) = pontos
        .iter()
        .fold((f32::MIN, f32::MIN), |(x, y), p| (x.max(p.x), y.max(p.y)));
    (!pontos.is_empty()).then(|| RectF::new(x0, y0, x1 - x0, y1 - y0))
}

fn elipses(ops: &[Op]) -> Vec<(RectF, Color)> {
    ops.iter()
        .filter_map(|op| match op {
            Op::FillEllipse { rect, color } => Some((*rect, *color)),
            _ => None,
        })
        .collect()
}

fn textos(ops: &[Op]) -> Vec<(String, Color)> {
    ops.iter()
        .filter_map(|op| match op {
            Op::Text { text, style, .. } => Some((text.clone(), style.color)),
            _ => None,
        })
        .collect()
}

#[test]
fn os_avatares_mostram_a_inicial_o_emoji_e_a_presenca() {
    let mut v = abrir();
    let avatares = v.avatares();
    assert_eq!(avatares.len(), AVATARES.len(), "um avatar para cada linha da vitrine");

    let esperados = ["A", "É", "👍🏽", "👨‍👩‍👧", "B", "C", "?"];
    for (id, esperado) in avatares.iter().zip(esperados) {
        let avatar = v.ui().get::<AvatarConversa>(*id).expect("é um AvatarConversa");
        assert_eq!(
            avatar.texto(),
            esperado,
            "o texto do avatar de {:?}",
            avatar.display_name
        );
    }

    let tema = v.ui().theme().clone();
    let (fundo, letra) = (tema.color("avatar_fundo"), tema.color("avatar_letra"));
    assert_eq!(
        (fundo, letra),
        (cor("#DADDDF"), cor("#4A4F52")),
        "as cores do avatar são as da paleta"
    );

    // Ana: o círculo, a letra e a bolinha verde (com o anel da superfície).
    let ops = pintar(v.ui(), avatares[0]);
    let circulos = elipses(&ops);
    assert_eq!(circulos[0].1, fundo, "o círculo é o avatar_fundo");
    assert!(
        (circulos[0].0.width - 48.0).abs() < 0.5,
        "o círculo ocupa o lado do avatar: {:?}",
        circulos[0].0
    );
    assert_eq!(
        textos(&ops),
        vec![("A".to_string(), letra)],
        "a inicial na cor avatar_letra"
    );
    assert_eq!(circulos.len(), 3, "o círculo, o anel e a bolinha");
    assert_eq!(circulos[1].1, tema.color("surface"), "o anel da bolinha é a superfície");
    assert_eq!(circulos[2].1, tema.color("online"), "online é verde");
    assert!(
        circulos[2].0.right() <= circulos[0].0.right() + 0.5 && circulos[2].0.bottom() <= circulos[0].0.bottom() + 0.5
    );

    // élcio: ausente (o amarelo provisório, cores.md §9 pergunta 18).
    let circulos = elipses(&pintar(v.ui(), avatares[1]));
    assert_eq!(
        circulos.last().map(|c| c.1),
        Some(cor("#F59E0B")),
        "ausente é o amarelo"
    );

    // O grupo sem presença: só o círculo.
    assert_eq!(
        elipses(&pintar(v.ui(), avatares[2])).len(),
        1,
        "sem presença, sem bolinha"
    );

    // Sem nome e desconectado: "?" e a bolinha cinza.
    let ops = pintar(v.ui(), avatares[6]);
    assert_eq!(textos(&ops)[0].0, "?");
    assert_eq!(
        elipses(&ops).last().map(|c| c.1),
        Some(tema.color("icone_discreto")),
        "desconectado é cinza"
    );

    // Carla: a foto não se lê, e o avatar volta para a inicial.
    let ops = pintar(v.ui(), avatares[5]);
    let carla = v.ui().get::<AvatarConversa>(avatares[5]).expect("avatar");
    assert!(carla.tem_foto() && carla.foto_falhou(), "a foto estragada falha");
    assert_eq!(textos(&ops)[0].0, "C", "e a inicial fica no lugar");
    assert!(
        !ops.iter().any(|op| matches!(op, Op::Image { .. })),
        "sem imagem pela metade"
    );

    // Bruno com uma foto que se lê (4×2, mais larga que alta): cobre o círculo, sem a letra.
    // (O canvas que grava não decodifica PNG; a foto do ícone a captura mostra.)
    let foto = Image::rgba(4, 2, vec![200; 4 * 2 * 4]);
    v.ui()
        .get_mut::<AvatarConversa>(avatares[4])
        .expect("avatar")
        .set_foto(Some(foto));
    let ops = pintar(v.ui(), avatares[4]);
    let destino = ops.iter().find_map(|op| match op {
        Op::Image { dest, .. } => Some(*dest),
        _ => None,
    });
    let destino = destino.expect("a foto foi desenhada");
    assert!(
        (destino.width - destino.height).abs() < 0.5 && (destino.width - 48.0).abs() < 0.5,
        "a foto cobre o círculo: {destino:?}"
    );
    assert!(textos(&ops).is_empty(), "com foto, sem a inicial");
    assert!(!v.ui().get::<AvatarConversa>(avatares[4]).expect("avatar").foto_falhou());
}

#[test]
fn a_confirmacao_perigosa_comeca_no_cancelar_e_o_esc_cancela() {
    let mut v = abrir();
    let botao = v.c.btnPerigo.id;
    assert!(v.ui().click(botao));
    let (dlg, d) = dialogo(v.ui());
    let ui = v.ui();
    assert_eq!(d.lblTitulo.text(ui), "Ocultar mensagem");
    assert_eq!(d.lblMensagem.text(ui), "Ela continua na conversa, marcada como oculta.");
    assert_eq!(d.btnConfirmar.text(ui), "Ocultar");
    assert_eq!(d.btnCancelar.text(ui), "Cancelar");
    assert_eq!(
        d.btnConfirmar.style(ui),
        ButtonStyle::Danger,
        "o botão de confirmar fica vermelho"
    );
    assert!(d.btnCancelar.visible(ui));
    assert_eq!(ui.focused(dlg), Some(d.btnCancelar.id), "o foco começa no Cancelar");
    // O cartão branco do web (`bg-surface-base`).
    let superficie = ui.theme().color("superficie");
    let fundo = pintar(ui, dlg).into_iter().find_map(|op| match op {
        Op::FillRect { color, .. } => Some(color),
        _ => None,
    });
    assert_eq!(fundo, Some(superficie), "o diálogo é branco");

    tecla(ui, dlg, Key::Escape);
    assert!(!ui.contains(dlg), "o Esc fecha e libera o diálogo");
    assert_eq!(dialogos::aberto(ui), None);
    assert_eq!(v.resposta(), "Cancelou.");
}

#[test]
fn o_enter_aciona_o_botao_com_foco() {
    let mut v = abrir();

    // Na perigosa, o Enter sem pensar cancela.
    let botao = v.c.btnPerigo.id;
    assert!(v.ui().click(botao));
    let (dlg, _) = dialogo(v.ui());
    tecla(v.ui(), dlg, Key::Enter);
    assert!(!v.ui().contains(dlg));
    assert_eq!(v.resposta(), "Cancelou.");

    // Na comum, com os dois textos trocados, o foco e o Enter são do confirmar.
    let botao = v.c.btnConfirmar.id;
    assert!(v.ui().click(botao));
    let (dlg, d) = dialogo(v.ui());
    let ui = v.ui();
    assert_eq!(d.lblTitulo.text(ui), "Cancelar mensagem agendada");
    assert_eq!(d.btnConfirmar.text(ui), "Cancelar envio");
    assert_eq!(d.btnCancelar.text(ui), "Voltar");
    assert_eq!(d.btnConfirmar.style(ui), ButtonStyle::Accent);
    assert_eq!(ui.focused(dlg), Some(d.btnConfirmar.id), "o foco começa no confirmar");
    tecla(ui, dlg, Key::Enter);
    assert!(!ui.contains(dlg));
    assert_eq!(v.resposta(), "Confirmou.");
}

#[test]
fn um_dialogo_novo_responde_nao_ao_anterior() {
    let mut v = abrir();
    let botao = v.c.btnConfirmar.id;
    assert!(v.ui().click(botao));
    let (primeiro, _) = dialogo(v.ui());

    // Outro diálogo abre por cima (um evento da rede, por exemplo): o primeiro ouve "não".
    let resposta = Rc::new(Cell::new(None));
    let guardar = resposta.clone();
    let segundo = dialogos::confirmar(v.ui(), Confirmacao::new("Outro", "Texto"), move |_, sim| {
        guardar.set(Some(sim))
    })
    .expect("o segundo abre");
    v.ui().process_posted();
    assert!(!v.ui().contains(primeiro), "o primeiro fechou");
    assert_eq!(v.resposta(), "Cancelou.", "e respondeu não");
    assert_eq!(dialogos::aberto(v.ui()), Some(segundo));

    let (_, d) = dialogo(v.ui());
    assert!(v.ui().click(d.btnConfirmar.id));
    v.ui().process_posted();
    assert_eq!(resposta.get(), Some(true), "o segundo confirma");
    assert!(!v.ui().contains(segundo));
}

#[test]
fn o_aviso_so_tem_o_ok() {
    let mut v = abrir();
    let botao = v.c.btnAviso.id;
    assert!(v.ui().click(botao));
    let (dlg, d) = dialogo(v.ui());
    let ui = v.ui();
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível ocultar");
    assert_eq!(d.btnConfirmar.text(ui), "OK");
    assert!(!d.btnCancelar.visible(ui), "sem o Cancelar");
    assert_eq!(ui.focused(dlg), Some(d.btnConfirmar.id));
    assert!(ui.click(d.btnConfirmar.id));
    ui.process_posted();
    assert!(!ui.contains(dlg));
    assert_eq!(v.resposta(), "Fechou o aviso.");

    // O Esc também fecha o aviso.
    let botao = v.c.btnAviso.id;
    assert!(v.ui().click(botao));
    let (dlg, _) = dialogo(v.ui());
    v.c.lblResposta.set_text(v.ui(), "");
    tecla(v.ui(), dlg, Key::Escape);
    assert!(!v.ui().contains(dlg));
    assert_eq!(v.resposta(), "Fechou o aviso.");
}

#[test]
fn a_faixa_de_erro_aparece_e_o_x_esconde() {
    let mut v = abrir();
    let faixa = v.c.bnrAviso;
    assert!(!faixa.visible(&v.app.ui), "a faixa começa escondida");

    let botao = v.c.btnFaixa.id;
    assert!(v.ui().click(botao));
    let ui = v.ui();
    assert!(faixa.visible(ui));
    assert_eq!(faixa.title(ui), "Não foi possível baixar");
    assert_eq!(faixa.style(ui), BannerStyle::Danger);
    assert_eq!(
        ui.theme().color("danger_soft"),
        cor("#E11D48").with_opacity(0.10),
        "o fundo é o erro a 10 %"
    );

    // Uma mensagem nova toma o lugar da anterior.
    conversa::componentes::faixa::mostrar_erro(ui, faixa, "Outra coisa");
    assert_eq!(faixa.title(ui), "Outra coisa");

    // O × é o ícone mais à direita na faixa, na cor discreta do tema.
    let form = v.form;
    let ops = pintar(v.ui(), form);
    let area = v.ui().absolute_rect(faixa.id).expect("a faixa tem lugar");
    let discreta = v.ui().theme().color("text_muted");
    let x = ops
        .iter()
        .filter_map(|op| match op {
            Op::FillPath { contours, color } | Op::StrokePath { contours, color, .. } if *color == discreta => {
                caixa(contours)
            }
            _ => None,
        })
        .filter(|r| area.contains(centro(*r)))
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .expect("o × foi desenhado");
    assert!(x.x > area.x + area.width / 2.0, "o × fica à direita: {x:?} em {area:?}");
    clicar_em(v.ui(), form, centro(x));
    assert!(!faixa.visible(&v.app.ui), "o × esconde a faixa");
    assert_eq!(v.resposta(), "Fechou a faixa.", "e avisa a tela");
}

#[test]
fn os_estados_trocam_e_o_tentar_de_novo_volta_ao_carregando() {
    let mut v = abrir();
    let painel = v.painel();
    let e = painel.componentes();
    let ui = v.ui();
    // Começa no Carregando.
    assert!(painel.visivel(ui));
    assert!(e.lytCarregando.visible(ui) && !e.estVazio.visible(ui) && !e.estErro.visible(ui));

    let botao = v.c.btnVazio.id;
    assert!(v.ui().click(botao));
    let ui = v.ui();
    assert!(!e.lytCarregando.visible(ui) && e.estVazio.visible(ui) && !e.estErro.visible(ui));
    assert_eq!(e.estVazio.title(ui), "Nenhuma chamada");
    assert_eq!(e.estVazio.icon(ui), "phone");

    let botao = v.c.btnErro.id;
    assert!(v.ui().click(botao));
    let ui = v.ui();
    assert!(!e.lytCarregando.visible(ui) && !e.estVazio.visible(ui) && e.estErro.visible(ui));
    assert_eq!(e.estErro.title(ui), "Sem conexão com o servidor.");
    assert_eq!(e.estErro.action(ui), "Tentar de novo");

    // O clique no "Tentar de novo", onde ele foi desenhado, volta para o Carregando.
    let form = v.form;
    let ops = pintar(v.ui(), form);
    let acao = ops
        .iter()
        .find_map(|op| match op {
            Op::Text { text, rect, .. } if text == "Tentar de novo" => Some(*rect),
            _ => None,
        })
        .expect("o botão de tentar de novo foi desenhado");
    clicar_em(v.ui(), form, centro(acao));
    let ui = v.ui();
    assert!(
        e.lytCarregando.visible(ui) && !e.estErro.visible(ui),
        "voltou para o Carregando"
    );
    assert_eq!(e.lblCarregando.text(ui), "Carregando mensagens");

    let (botao, conteudo) = (v.c.btnConteudo.id, v.c.lblConteudo);
    assert!(v.ui().click(botao));
    let ui = v.ui();
    assert!(!painel.visivel(ui), "com conteúdo, o painel some");
    assert!(conteudo.visible(ui));

    // O estado da ponte: só o conteúdo devolve `true`.
    let textos = TextosDoEstado::default();
    assert!(!painel.mostrar(ui, &EstadoDaTela::<()>::Vazio, &textos, None));
    assert_eq!(e.estVazio.title(ui), "Nada por aqui");
    assert!(!painel.mostrar(ui, &EstadoDaTela::<()>::Erro("Falhou".into()), &textos, None));
    assert_eq!(e.estErro.action(ui), "", "sem quem tente de novo, sem o botão");
    assert!(!painel.mostrar(ui, &EstadoDaTela::<()>::Carregando, &textos, None));
    assert_eq!(e.lblCarregando.text(ui), "Carregando...");
    assert!(painel.mostrar(
        ui,
        &EstadoDaTela::Conteudo {
            dados: (),
            atualizando: false
        },
        &textos,
        None
    ));
    assert!(!painel.visivel(ui));
}

#[test]
fn fechar_libera_a_vitrine() {
    let mut v = abrir();
    let form = v.form;
    let primeiro_avatar = v.avatares()[0];
    assert!(v.ui().close(form));
    v.ui().process_posted();
    assert!(!v.ui().contains(form), "fechar libera a vitrine");
    assert!(!v.ui().contains(primeiro_avatar), "e os avatares criados pelo código");
}
