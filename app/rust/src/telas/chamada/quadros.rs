//! Os quadros da janela da chamada (TODO 6.18, 6.19 e 6.28; CHA-12, CHA-14, CHA-16, CHA-25; W
//! `CallWindow.vue`, `VideoUpgradeModal.vue`):
//!
//! - **os modos** (o cabeçalho, só na chamada de vídeo e com a janela larga, como o web): a grade
//!   (todos lado a lado), o destaque (um grande e a faixa dos outros à direita) e a tela única (só
//!   um, com as setas). O clique num quadro da grade ou da faixa o põe em destaque; o clique no
//!   grande volta à grade (o `videoDestaque` do web);
//! - **quem aparece onde** é a regra do núcleo ([`conversa_chamada::quadros`], com os testes dela);
//!   aqui o modelo do quadro (`pnlQuadroDaChamada`, no form) é copiado para cada um (o mesmo jeito
//!   das respostas da postagem no chat: `copias_das_respostas`). Até a mídia ligar o vídeo, o
//!   quadro mostra o avatar com a inicial e o nome; o "(você)" vai no meu;
//! - **os convidados** (só na grade): "Chamando..." e "Não atendeu" com o "Chamar de novo" (`POST
//!   /chamada/chamar-novamente`, um clique por vez em cada um até o servidor responder; a recusa
//!   sai no aviso com o texto dele);
//! - **o pedido de vídeo** (WS 56): "<nome> ativou o vídeo", com o "Apenas assistir" e o
//!   "Transmitir também"; sem resposta em 15 s, o gerenciador fica só assistindo;
//! - **a pílula "Adicionar usuário"** só na ativa ([`super::adicionar`]).
//!
//! Os quadros valem também enquanto chama (ninguém atendeu): eu e quem toca, com o "Chamando...",
//! como o web (2026-11-28). O meio de antes (o ícone, para quem e o tipo) fica escondido. Quando a
//! grade passa a ter mais quadros do que cabem, a janela cresce na altura (só para baixo, sem
//! passar de [`ALTURA_MAIOR_DA_JANELA`], nunca maximizada e nunca de volta: quem a encolheu de
//! propósito não a vê crescer de novo até a grade ganhar outro quadro).

use std::collections::BTreeSet;

use aylis::prelude::*;
use conversa_chamada::quadros::{
    Disposicao, Quadro, SituacaoDoQuadro, colunas_da_grade, conectados_pelos_dados, dispor, vizinho,
};
use conversa_chamada::{EstadoChamada, FaseChamada, MidiaLocal, ModoExibicao};
use conversa_modelo::chamada::TipoChamada;

use super::{chamando, gerenciador};
use crate::componentes::avatar;
use crate::generated::{Button, FrmChamando, FrmChamandoComponents, Label, Layout, Panel, PanelStyle};
use crate::telas::chat::ligacao::{copias_das_respostas, peca_da_copia};

/// O que a janela aberta guarda dos quadros, no `Ui`.
#[derive(Default)]
struct Quadros {
    /// A janela em que o avatar do modelo já foi posto (uma janela nova põe de novo).
    form: Option<ComponentId>,
    /// O avatar do app dentro do modelo do quadro (as cópias levam o dele).
    avatar_do_modelo: Option<ComponentId>,
    /// Os convidados com o "Chamar de novo" esperando o servidor.
    chamando_de_novo: BTreeSet<i64>,
    /// O maior número de quadros que a grade desta janela já teve (a janela só cresce quando ele
    /// sobe).
    maior_grade: usize,
}

/// A janela larga o bastante para os modos (a vista `estreita` do form vai até 399).
const LARGURA_DOS_MODOS: f32 = 400.0;
/// A menor altura de uma linha da grade (abaixo dela, a grade passa da área e corta).
const MENOR_LINHA: f32 = 72.0;
/// O espaço entre os quadros da grade (o `gap` do `grdQuadrosDaChamada`).
const ESPACO_DA_GRADE: f32 = 8.0;
/// A linha da grade sem apertar: o avatar (48), a situação (16), o nome (18) e o padding (14),
/// com folga. Dois quadros um embaixo do outro cabem na janela de 420×350.
const LINHA_CONFORTAVEL: f32 = 104.0;
/// A janela cresce para a grade até esta altura (o resto, o "Expandir").
pub const ALTURA_MAIOR_DA_JANELA: f32 = 640.0;

/// Quanto a janela precisa crescer na altura para a grade de `total` quadros em `colunas` caber
/// com linhas de [`LINHA_CONFORTAVEL`] na `area` de altura de agora, sem passar de
/// [`ALTURA_MAIOR_DA_JANELA`] (a janela tem `janela` de altura). Sem precisar, 0.
pub fn crescimento_para_a_grade(total: usize, colunas: u32, area: f32, janela: f32) -> f32 {
    let colunas = usize::try_from(colunas.max(1)).unwrap_or(1);
    let linhas = total.max(1).div_ceil(colunas);
    #[allow(clippy::cast_precision_loss, reason = "poucas linhas: o número cabe no f32")]
    let linhas = linhas as f32;
    let precisa = LINHA_CONFORTAVEL * linhas + ESPACO_DA_GRADE * (linhas - 1.0);
    (precisa - area).min(ALTURA_MAIOR_DA_JANELA - janela).max(0.0)
}

/// Eu e o meu nome, pelo núcleo (sem o núcleo, ninguém).
fn eu_e_o_meu_nome(ui: &Ui) -> (Option<i64>, String) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return (None, String::new());
    };
    let eu = *nucleo.usuario().borrow();
    let nome = nucleo
        .contatos()
        .and_then(|c| c.eu())
        .map(|c| c.nome)
        .unwrap_or_default();
    (eu, nome)
}

/// Os quadros aparecem (no lugar do meio de quem liga) em toda a janela aberta, já enquanto toca
/// do outro lado, como o web (CHA-12, decisão do responsável em 2026-11-28): eu e cada convidado
/// com o "Chamando...". Só a recebida (que tem a janela dela) e o fim ficam sem.
pub fn com_quadros(estado: &EstadoChamada) -> bool {
    matches!(
        estado.fase,
        FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa | FaseChamada::Encerrando
    )
}

/// Os botões dos modos aparecem: chamada de vídeo, com os quadros e a janela larga (como o web).
pub fn com_os_modos(estado: &EstadoChamada, largura: f32) -> bool {
    com_quadros(estado) && estado.tipo == TipoChamada::Video && largura >= LARGURA_DOS_MODOS
}

/// O texto do pedido de vídeo: "<nome> ativou o vídeo. Deseja transmitir seu vídeo também?" (o
/// `VideoUpgradeModal` do web, numa linha só).
pub fn texto_do_pedido(nome: &str) -> String {
    let nome = nome.trim();
    let nome = if nome.is_empty() {
        aylis::tr("Alguém")
    } else {
        nome.to_owned()
    };
    aylis::tr_with("{0} ativou o vídeo. Deseja transmitir seu vídeo também?", &[&nome])
}

/// O nome embaixo do quadro: o meu com o "(você)"; sem nome, "Participante".
pub fn nome_do_quadro(quadro: &Quadro) -> String {
    let nome = if quadro.nome.trim().is_empty() {
        aylis::tr("Participante")
    } else {
        quadro.nome.trim().to_owned()
    };
    if quadro.eu {
        aylis::tr_with("{0} (você)", &[&nome])
    } else {
        nome
    }
}

/// A linha de baixo do quadro: "Chamando...", "Não atendeu" ou "Compartilhando a tela".
pub fn situacao_do_quadro(quadro: &Quadro) -> Option<String> {
    match quadro.situacao {
        SituacaoDoQuadro::Chamando => Some(aylis::tr("Chamando...")),
        SituacaoDoQuadro::NaoAtendeu => Some(aylis::tr("Não atendeu")),
        SituacaoDoQuadro::NaChamada if quadro.compartilhando_tela => Some(aylis::tr("Compartilhando a tela")),
        SituacaoDoQuadro::NaChamada => None,
    }
}

/// A linha de baixo com o estado: no meu quadro, entrando sem microfone nem câmera, "Somente
/// recepção" (6.26, CHA-21; o `somenteRecepcao` do web; o "Ativar microfone" e o "Ativar câmera"
/// são as pílulas); nos outros, a [`situacao_do_quadro`].
pub fn linha_do_quadro(quadro: &Quadro, estado: &EstadoChamada) -> Option<String> {
    if quadro.eu && estado.fase == FaseChamada::Ativa && estado.midia_local == MidiaLocal::Nenhuma {
        return Some(aylis::tr("Somente recepção"));
    }
    situacao_do_quadro(quadro)
}

/// A altura de cada linha da grade: a área dividida pelas linhas, nunca menos de [`MENOR_LINHA`].
pub fn altura_da_linha(total: usize, colunas: u32, altura: f32) -> f32 {
    let colunas = usize::try_from(colunas.max(1)).unwrap_or(1);
    let linhas = total.max(1).div_ceil(colunas);
    #[allow(clippy::cast_precision_loss, reason = "poucas linhas: o número cabe no f32")]
    let linhas = linhas as f32;
    ((altura - ESPACO_DA_GRADE * (linhas - 1.0)) / linhas).max(MENOR_LINHA)
}

/// O estado do gerenciador mudou (pela ponte): a janela "Adicionar à chamada" fecha quando a
/// chamada deixa de estar ativa.
pub fn ao_mudar(ui: &mut Ui, estado: &EstadoChamada) {
    if estado.fase != FaseChamada::Ativa {
        super::adicionar::fechar(ui);
    }
    if estado.fase == FaseChamada::Inativo {
        ui.extension::<Quadros>().chamando_de_novo.clear();
    }
}

/// Preenche a parte dos quadros da janela `form` (o `chamando::preencher` chama a cada mudança do
/// estado, e o redimensionar também): o meio ou os quadros, o pedido de vídeo, os modos e a pílula
/// de adicionar.
pub fn preencher(ui: &mut Ui, form: ComponentId, estado: &EstadoChamada) {
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    por_o_avatar_no_modelo(ui, &c);
    let largura = ui.bounds(form).map_or(0.0, |b| b.width);
    let quadros = com_quadros(estado);
    // O meio de quem liga (a vista `estreita` esconde o ícone: fica escondido nela).
    c.lytIconeChamando
        .set_visible(ui, !quadros && largura >= LARGURA_DOS_MODOS);
    c.lblParaQuem.set_visible(ui, !quadros);
    c.lblTipoChamando.set_visible(ui, !quadros);
    c.lytQuadrosDaChamada.set_visible(ui, quadros);
    // O pedido de vídeo (WS 56).
    c.pnlPedidoDeVideo.set_visible(ui, estado.pedido_video.is_some());
    if let Some(pedido) = &estado.pedido_video {
        c.lblPedidoDeVideo.set_text(ui, texto_do_pedido(&pedido.nome));
    }
    // A pílula de adicionar, só na ativa (como o web).
    c.btnAdicionarAChamada
        .set_visible(ui, estado.fase == FaseChamada::Ativa);
    let (eu, meu_nome) = eu_e_o_meu_nome(ui);
    let eu = eu.unwrap_or_default();
    let conectados = conectados_pelos_dados(estado, eu);
    let d = dispor(estado, eu, &meu_nome, &conectados);
    // Os modos.
    let modos = com_os_modos(estado, largura);
    for (botao, modo) in [
        (c.btnModoGrade, ModoExibicao::Grade),
        (c.btnModoDestaque, ModoExibicao::Destaque),
        (c.btnModoUnica, ModoExibicao::Unica),
    ] {
        botao.set_visible(ui, modos);
        botao.set_checked(ui, d.modo == modo);
    }
    if !quadros {
        mostrar_os_quadros(
            ui,
            &c,
            &Disposicao {
                modo: ModoExibicao::Grade,
                principal: None,
                quadros: Vec::new(),
                setas: false,
            },
            estado,
        );
        return;
    }
    mostrar_os_quadros(ui, &c, &d, estado);
}

/// O avatar do app no modelo do quadro, uma vez por janela, antes das cópias (a cópia leva o
/// avatar junto: a classe é do app, e o form não a conhece).
fn por_o_avatar_no_modelo(ui: &mut Ui, c: &FrmChamandoComponents) {
    if ui.extension_ref::<Quadros>().and_then(|q| q.form) == Some(c.form.id) {
        return;
    }
    let avatar = match ui.create(avatar::CLASSE, Some(c.lytAvatarDoQuadro.id)) {
        Ok(id) => id,
        Err(erro) => {
            tracing::warn!(%erro, "o avatar do quadro da chamada não foi criado");
            return;
        }
    };
    if let Some(base) = ui.control_mut(avatar) {
        base.set_align(Align::Client);
        base.set_hit_test(false);
    }
    let quadros = ui.extension::<Quadros>();
    quadros.form = Some(c.form.id);
    quadros.avatar_do_modelo = Some(avatar);
    quadros.maior_grade = 0;
}

/// Copia o modelo para cada quadro, no lugar do modo de agora, e preenche cada cópia.
fn mostrar_os_quadros(ui: &mut Ui, c: &FrmChamandoComponents, d: &Disposicao, estado: &EstadoChamada) {
    let modelo = c.pnlQuadroDaChamada.id;
    let grade = d.modo == ModoExibicao::Grade;
    c.grdQuadrosDaChamada.set_visible(ui, grade);
    c.lytDestaqueDaChamada.set_visible(ui, !grade);
    // A grade.
    let na_grade: &[Quadro] = if grade { d.quadros.as_slice() } else { &[] };
    let copias = copias_das_respostas(ui, c.grdQuadrosDaChamada.id, modelo, na_grade.len());
    if grade {
        let (largura, mut altura) = ui
            .bounds(c.lytQuadrosDaChamada.id)
            .map_or((0.0, 0.0), |area| (area.width, area.height));
        let colunas = colunas_da_grade(na_grade.len(), largura);
        altura += crescer_para_a_grade(ui, c, na_grade.len(), colunas, altura);
        c.grdQuadrosDaChamada.set_columns(ui, i64::from(colunas));
        c.grdQuadrosDaChamada
            .set_row_height(ui, f64::from(altura_da_linha(na_grade.len(), colunas, altura)));
    }
    for (quadro, &copia) in na_grade.iter().zip(&copias) {
        preencher_o_quadro(ui, c, copia, quadro, Lugar::Grade, estado);
    }
    // O grande (destaque e tela única).
    let principal: Vec<&Quadro> = d.principal.iter().collect();
    let copias = copias_das_respostas(ui, c.lytQuadroPrincipal.id, modelo, principal.len());
    for (quadro, &copia) in principal.iter().zip(&copias) {
        preencher_o_quadro(ui, c, copia, quadro, Lugar::Principal, estado);
    }
    // A faixa do destaque.
    let destaque = d.modo == ModoExibicao::Destaque;
    c.grdFaixaDaChamada.set_visible(ui, destaque);
    let na_faixa: &[Quadro] = if destaque { d.quadros.as_slice() } else { &[] };
    let copias = copias_das_respostas(ui, c.grdFaixaDaChamada.id, modelo, na_faixa.len());
    for (quadro, &copia) in na_faixa.iter().zip(&copias) {
        preencher_o_quadro(ui, c, copia, quadro, Lugar::Faixa, estado);
    }
    // As setas da tela única.
    c.btnAnteriorNaChamada.set_visible(ui, d.setas);
    c.btnProximoNaChamada.set_visible(ui, d.setas);
    ui.invalidate();
}

/// A grade ganhou quadros que não cabem: a janela cresce na altura (só quando o número de quadros
/// sobe, e nunca maximizada). Devolve quanto cresceu.
fn crescer_para_a_grade(ui: &mut Ui, c: &FrmChamandoComponents, total: usize, colunas: u32, area: f32) -> f32 {
    // A área ainda sem medida (a janela não foi arrumada): fica para a próxima vez.
    if area <= 0.0 || total <= ui.extension::<Quadros>().maior_grade {
        return 0.0;
    }
    ui.extension::<Quadros>().maior_grade = total;
    if ui.is_maximized(c.form.id) {
        return 0.0;
    }
    #[allow(clippy::cast_possible_truncation, reason = "a altura da janela cabe no f32")]
    let janela = c.form.height(ui) as f32;
    let mais = crescimento_para_a_grade(total, colunas, area, janela);
    if mais > 0.0 {
        tracing::info!(
            quadros = total,
            de = janela,
            para = janela + mais,
            "a janela da chamada cresce para a grade"
        );
        c.form.set_height(ui, f64::from(janela + mais));
    }
    mais
}

/// Onde o quadro está (o clique faz uma coisa em cada lugar).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lugar {
    Grade,
    Principal,
    Faixa,
}

/// Preenche a `copia` do modelo com o `quadro`: o estilo, o avatar, o nome, a situação e o
/// "Chamar de novo"; e liga o clique (a cópia não leva as closures do modelo, e o novo substitui o
/// anterior).
fn preencher_o_quadro(
    ui: &mut Ui,
    c: &FrmChamandoComponents,
    copia: ComponentId,
    quadro: &Quadro,
    lugar: Lugar,
    estado: &EstadoChamada,
) {
    let modelo = c.pnlQuadroDaChamada.id;
    let peca = |ui: &Ui, id: ComponentId| peca_da_copia(ui, modelo, id, copia);
    let (Some(nome), Some(situacao), Some(chamar)) = (
        peca(&*ui, c.lblNomeDoQuadro.id),
        peca(&*ui, c.lblSituacaoDoQuadro.id),
        peca(&*ui, c.btnChamarDeNovo.id),
    ) else {
        tracing::warn!("o quadro da chamada não tem as peças do modelo");
        return;
    };
    let (nome, situacao, chamar) = (Label { id: nome }, Label { id: situacao }, Button { id: chamar });
    let painel = Panel { id: copia };
    // Na grade e na faixa, quem arruma é a `GridLayout` (sem `align`); o grande ocupa o lugar.
    if let Some(base) = ui.control_mut(copia) {
        base.set_align(if lugar == Lugar::Principal {
            Align::Client
        } else {
            Align::None
        });
    }
    let convidado = quadro.situacao != SituacaoDoQuadro::NaChamada;
    painel.set_style(
        ui,
        if convidado {
            PanelStyle::QuadroDoConvidado
        } else {
            PanelStyle::QuadroDaChamada
        },
    );
    let texto = nome_do_quadro(quadro);
    nome.set_text(ui, texto.clone());
    let linha = linha_do_quadro(quadro, estado);
    situacao.set_visible(ui, linha.is_some());
    painel.set_accessible_name(
        ui,
        match &linha {
            Some(linha) => format!("{texto}, {linha}"),
            None => texto.clone(),
        },
    );
    if let Some(linha) = linha {
        situacao.set_text(ui, linha);
    }
    let avatar_do_modelo = ui.extension_ref::<Quadros>().and_then(|q| q.avatar_do_modelo);
    let avatar_da_copia = avatar_do_modelo.and_then(|a| peca(&*ui, a));
    if let Some(a) = avatar_da_copia.and_then(|a| ui.get_mut::<avatar::AvatarConversa>(a)) {
        a.display_name = quadro.nome.clone();
        a.emoji.clear();
    }
    // O "Chamar de novo": só de quem não atendeu, um clique por vez até o servidor responder.
    let nao_atendeu = quadro.situacao == SituacaoDoQuadro::NaoAtendeu;
    chamar.set_visible(ui, nao_atendeu);
    let esperando = ui
        .extension_ref::<Quadros>()
        .is_some_and(|q| q.chamando_de_novo.contains(&quadro.usuario_id));
    let em_curso = matches!(
        estado.fase,
        FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa
    );
    chamar.set_enabled(ui, nao_atendeu && !esperando && em_curso);
    let usuario = quadro.usuario_id;
    ui.on(chamar.id, "on_click", move |ui, _, _| {
        ui.poster().post(move |ui| chamar_de_novo(ui, usuario));
    });
    // O clique no quadro: na grade e na faixa, em destaque; no grande, de volta à grade.
    let acao = clique_do_quadro(quadro, lugar);
    painel.set_can_focus(ui, acao.is_some());
    painel.set_tab_stop(ui, acao.is_some());
    ui.on(copia, "on_click", move |ui, _, _| {
        if let Some((modo, destaque)) = acao {
            ui.poster().post(move |ui| exibir_em(ui, modo, destaque));
        }
    });
    ui.on(copia, "on_key_down", move |ui, _, args| {
        if let (Some((modo, destaque)), EventArgs::Key(tecla)) = (acao, args)
            && matches!(tecla.key, Key::Enter | Key::Space)
            && !tecla.repeat
        {
            ui.poster().post(move |ui| exibir_em(ui, modo, destaque));
            ui.reply("handled", true);
        }
    });
}

/// O que o clique num quadro faz (o `@click` dos quadros do web): na grade e na faixa, põe quem
/// está nele em destaque; no grande, volta à grade. O convidado não tem clique.
fn clique_do_quadro(quadro: &Quadro, lugar: Lugar) -> Option<(ModoExibicao, Option<i64>)> {
    if quadro.situacao != SituacaoDoQuadro::NaChamada {
        return None;
    }
    Some(match lugar {
        Lugar::Grade | Lugar::Faixa => (ModoExibicao::Destaque, Some(quadro.usuario_id)),
        Lugar::Principal => (ModoExibicao::Grade, None),
    })
}

fn exibir_em(ui: &mut Ui, modo: ModoExibicao, destaque: Option<i64>) {
    if let Some(g) = gerenciador(ui) {
        g.exibir(modo, destaque);
    }
}

/// Um botão dos modos do cabeçalho.
pub fn exibir(ui: &mut Ui, modo: ModoExibicao) {
    exibir_em(ui, modo, None);
}

/// As setas da tela única: o anterior (`-1`) ou o próximo (`1`), dando a volta.
pub fn passar(ui: &mut Ui, passo: i32) {
    let Some(g) = gerenciador(ui) else {
        return;
    };
    let estado = g.atual();
    let eu = eu_e_o_meu_nome(ui).0.unwrap_or_default();
    let conectados = conectados_pelos_dados(&estado, eu);
    if let Some(proximo) = vizinho(&estado, eu, &conectados, passo) {
        g.exibir(ModoExibicao::Unica, Some(proximo));
    }
}

/// A resposta ao pedido de vídeo: "Transmitir também" ou "Apenas assistir".
pub fn responder_video(ui: &mut Ui, transmitir: bool) {
    if let Some(g) = gerenciador(ui) {
        g.responder_video(transmitir);
    }
}

/// O "Chamar de novo" de um convidado (`POST /chamada/chamar-novamente`): o botão trava até o
/// servidor responder; a recusa sai no aviso, com o texto do servidor (o `erroMsg` do web).
pub fn chamar_de_novo(ui: &mut Ui, usuario: i64) {
    let (Some(g), Some(nucleo)) = (gerenciador(ui), crate::telas::nucleo(ui)) else {
        return;
    };
    if !ui.extension::<Quadros>().chamando_de_novo.insert(usuario) {
        return;
    }
    atualizar_a_janela(ui);
    let poster = ui.poster();
    tracing::info!(usuario, "chamando de novo");
    nucleo.rt().spawn(async move {
        let resultado = g.chamar_novamente(usuario).await;
        poster.post(move |ui| {
            ui.extension::<Quadros>().chamando_de_novo.remove(&usuario);
            atualizar_a_janela(ui);
            if let Err(erro) = resultado {
                let texto = erro
                    .texto_do_servidor()
                    .map_or_else(|| aylis::tr("Erro ao chamar de novo"), str::to_owned);
                if let Err(erro) = crate::componentes::dialogos::avisar(ui, aylis::tr("Chamada"), texto, |_| {}) {
                    tracing::warn!(%erro, "o aviso do chamar de novo não abriu");
                }
            }
        });
    });
}

/// Preenche de novo a janela aberta com o estado de agora (o redimensionar e o fim do "Chamar de
/// novo").
pub fn atualizar_a_janela(ui: &mut Ui) {
    let (Some(form), Some(g)) = (chamando::aberta(ui), gerenciador(ui)) else {
        return;
    };
    preencher(ui, form, &g.atual());
}

/// Os quadros copiados agora, no lugar de cada modo (para os testes): a grade, o grande e a
/// faixa, só os que estão à mostra.
pub fn copias_a_mostra(ui: &Ui) -> (Vec<ComponentId>, Vec<ComponentId>, Vec<ComponentId>) {
    let Some(c) = chamando::componentes(ui) else {
        return Default::default();
    };
    let modelo = c.pnlQuadroDaChamada.id;
    let a_mostra = |lugar: ComponentId| -> Vec<ComponentId> {
        ui.children(lugar)
            .iter()
            .copied()
            .filter(|&id| id != modelo && Layout { id }.visible(ui))
            .collect()
    };
    (
        a_mostra(c.grdQuadrosDaChamada.id),
        a_mostra(c.lytQuadroPrincipal.id),
        a_mostra(c.grdFaixaDaChamada.id),
    )
}

/// O nome mostrado na `copia` de um quadro (para os testes).
pub fn nome_na_copia(ui: &Ui, copia: ComponentId) -> Option<String> {
    let c = chamando::componentes(ui)?;
    let id = peca_da_copia(ui, c.pnlQuadroDaChamada.id, c.lblNomeDoQuadro.id, copia)?;
    Some(Label { id }.text(ui))
}

/// A linha de baixo mostrada na `copia` de um quadro ("Chamando...", "Não atendeu"...), quando à
/// mostra (para os testes).
pub fn situacao_na_copia(ui: &Ui, copia: ComponentId) -> Option<String> {
    let c = chamando::componentes(ui)?;
    let id = peca_da_copia(ui, c.pnlQuadroDaChamada.id, c.lblSituacaoDoQuadro.id, copia)?;
    let situacao = Label { id };
    situacao.visible(ui).then(|| situacao.text(ui))
}

/// O "Chamar de novo" da `copia` de um quadro (para os testes).
pub fn chamar_de_novo_na_copia(ui: &Ui, copia: ComponentId) -> Option<Button> {
    let c = chamando::componentes(ui)?;
    let id = peca_da_copia(ui, c.pnlQuadroDaChamada.id, c.btnChamarDeNovo.id, copia)?;
    Some(Button { id })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn quadro(nome: &str, eu: bool, situacao: SituacaoDoQuadro) -> Quadro {
        Quadro {
            usuario_id: 8,
            nome: nome.into(),
            eu,
            situacao,
            compartilhando_tela: false,
        }
    }

    #[test]
    fn os_textos_do_quadro_como_o_web() {
        assert_eq!(
            nome_do_quadro(&quadro("Daniel", true, SituacaoDoQuadro::NaChamada)),
            "Daniel (você)"
        );
        assert_eq!(
            nome_do_quadro(&quadro(" ", false, SituacaoDoQuadro::NaChamada)),
            "Participante"
        );
        assert_eq!(
            situacao_do_quadro(&quadro("Bruno", false, SituacaoDoQuadro::Chamando)).as_deref(),
            Some("Chamando...")
        );
        assert_eq!(
            situacao_do_quadro(&quadro("Bruno", false, SituacaoDoQuadro::NaoAtendeu)).as_deref(),
            Some("Não atendeu")
        );
        assert_eq!(
            situacao_do_quadro(&quadro("Bruno", false, SituacaoDoQuadro::NaChamada)),
            None
        );
        let mut tela = quadro("Bruno", false, SituacaoDoQuadro::NaChamada);
        tela.compartilhando_tela = true;
        assert_eq!(situacao_do_quadro(&tela).as_deref(), Some("Compartilhando a tela"));
    }

    #[test]
    fn entrando_sem_microfone_nem_camera_o_meu_quadro_diz_somente_recepcao() {
        let mut estado = EstadoChamada {
            fase: FaseChamada::Ativa,
            midia_local: MidiaLocal::Nenhuma,
            ..EstadoChamada::default()
        };
        let eu = quadro("Daniel", true, SituacaoDoQuadro::NaChamada);
        let outro = quadro("Bruno", false, SituacaoDoQuadro::NaChamada);
        assert_eq!(linha_do_quadro(&eu, &estado).as_deref(), Some("Somente recepção"));
        assert_eq!(linha_do_quadro(&outro, &estado), None);
        estado.midia_local = MidiaLocal::Audio;
        assert_eq!(linha_do_quadro(&eu, &estado), None, "com o microfone, nada");
    }

    #[test]
    fn o_pedido_de_video_diz_quem_ligou() {
        assert_eq!(
            texto_do_pedido("Bruno Lima"),
            "Bruno Lima ativou o vídeo. Deseja transmitir seu vídeo também?"
        );
        assert_eq!(
            texto_do_pedido(""),
            "Alguém ativou o vídeo. Deseja transmitir seu vídeo também?"
        );
    }

    #[test]
    fn o_clique_poe_em_destaque_e_o_grande_volta_a_grade() {
        let bruno = quadro("Bruno", false, SituacaoDoQuadro::NaChamada);
        assert_eq!(
            clique_do_quadro(&bruno, Lugar::Grade),
            Some((ModoExibicao::Destaque, Some(8)))
        );
        assert_eq!(
            clique_do_quadro(&bruno, Lugar::Faixa),
            Some((ModoExibicao::Destaque, Some(8)))
        );
        assert_eq!(
            clique_do_quadro(&bruno, Lugar::Principal),
            Some((ModoExibicao::Grade, None))
        );
        let convidado = quadro("Carla", false, SituacaoDoQuadro::Chamando);
        assert_eq!(clique_do_quadro(&convidado, Lugar::Grade), None);
    }

    #[test]
    fn os_quadros_ja_enquanto_toca_e_os_modos_so_no_video_largo() {
        let mut estado = EstadoChamada {
            fase: FaseChamada::Chamando,
            tipo: TipoChamada::Video,
            ..EstadoChamada::default()
        };
        assert!(com_quadros(&estado), "enquanto toca, a grade (como o web)");
        estado.fase = FaseChamada::Recebendo;
        assert!(!com_quadros(&estado), "a recebida tem a janela dela");
        estado.fase = FaseChamada::Ativa;
        assert!(com_quadros(&estado));
        assert!(com_os_modos(&estado, 420.0));
        assert!(!com_os_modos(&estado, 380.0), "na janela estreita, sem os modos");
        estado.tipo = TipoChamada::Audio;
        assert!(!com_os_modos(&estado, 900.0), "na de áudio, só a grade (como o web)");
        // Cancelando enquanto chama ou saindo da ativa, os quadros ficam até fechar.
        estado.fase = FaseChamada::Encerrando;
        assert!(com_quadros(&estado));
        estado.fase = FaseChamada::Inativo;
        assert!(!com_quadros(&estado));
    }

    #[test]
    fn a_janela_cresce_so_quando_a_grade_nao_cabe_e_ate_o_limite() {
        // A janela de 420×350: a área dos quadros tem 222. Dois um embaixo do outro cabem.
        assert!(crescimento_para_a_grade(2, 1, 222.0, 350.0).abs() < f32::EPSILON);
        assert!(crescimento_para_a_grade(4, 2, 222.0, 350.0).abs() < f32::EPSILON);
        // Seis em duas colunas: três linhas de 104 com os dois espaços (328): cresce 106.
        assert!((crescimento_para_a_grade(6, 2, 222.0, 350.0) - 106.0).abs() < f32::EPSILON);
        // Nunca além do limite, e nunca encolhe.
        assert!((crescimento_para_a_grade(8, 1, 222.0, 350.0) - (ALTURA_MAIOR_DA_JANELA - 350.0)).abs() < f32::EPSILON);
        assert!(crescimento_para_a_grade(1, 1, 500.0, 628.0).abs() < f32::EPSILON);
    }

    #[test]
    fn as_linhas_da_grade_dividem_a_altura_sem_ficar_pequenas_demais() {
        assert!((altura_da_linha(1, 1, 200.0) - 200.0).abs() < f32::EPSILON);
        assert!((altura_da_linha(2, 1, 208.0) - 100.0).abs() < f32::EPSILON);
        assert!((altura_da_linha(4, 2, 208.0) - 100.0).abs() < f32::EPSILON);
        assert!((altura_da_linha(9, 2, 200.0) - MENOR_LINHA).abs() < f32::EPSILON);
    }
}
