//! A seleção por retângulo (TODO 7.27, ENV-29; W `composables/useSelecaoMensagens.ts`): arrastar o
//! mouse no vazio ao lado das bolhas desenha um retângulo, e entram as mensagens cujas linhas ele
//! cruza, pela altura (a linha ocupa a largura toda, como no web). Com o Ctrl, soma à seleção que
//! já havia; o clique no vazio sem arrastar (e sem o Ctrl) limpa.
//!
//! Serve às duas listas: a do chat ([`super`]) e a da pasta aberta (`telas::pasta_aberta`). Quem
//! usa guarda o [`Retangulo`] do apertar ao soltar, passa os pontos do mouse (nas coordenadas do
//! form) e mostra a caixa num `Panel` do form (o `pnlRetanguloSelecao` do chat e o
//! `pnlRetanguloPasta` da pasta, com o estilo `retangulo_da_selecao` do tema).
//!
//! As linhas são achadas pela posição na lista (`VirtualList::item_span`, nas coordenadas do
//! conteúdo), e não pelas cópias à vista: a lista é virtual, e a linha que saiu da vista no meio do
//! arraste continua na faixa, como no web. O web rola sozinho perto da borda enquanto arrasta;
//! aqui, a roda rola a lista no meio do arraste (fica de fora: registro `2026-11-27-30`).

use aylis::controls::VirtualList;
use aylis::prelude::*;

use crate::generated::Panel;

/// Quanto o mouse anda, com o botão apertado, até o retângulo aparecer (W `DISTANCIA_MINIMA`).
pub const DISTANCIA_MINIMA: f32 = 4.0;
/// A faixa da direita da lista em que o apertar é da barra de rolagem (a `BAR` do Aylis, 10, e um
/// pouco de folga): ali o retângulo não começa (W, o clique na barra de rolagem).
const BARRA_DE_ROLAGEM: f32 = 12.0;

/// A linha de uma mensagem na lista, nas coordenadas do conteúdo (W `FaixaMensagem`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaixaMensagem {
    pub id: i64,
    pub topo: f32,
    pub base: f32,
}

/// As mensagens cujas linhas cruzam a faixa vertical `[de, ate]`, em qualquer ordem (W
/// `idsNaFaixa`).
pub fn ids_na_faixa(linhas: &[FaixaMensagem], de: f32, ate: f32) -> Vec<i64> {
    let (topo, base) = (de.min(ate), de.max(ate));
    linhas
        .iter()
        .filter(|linha| linha.base >= topo && linha.topo <= base)
        .map(|linha| linha.id)
        .collect()
}

/// As de `base` e, depois, as `novas` que ainda não estão nela (W `new Set([...base, ...ids])`).
pub fn juntar(base: &[i64], novas: Vec<i64>) -> Vec<i64> {
    let mut todas = base.to_vec();
    for id in novas {
        if !todas.contains(&id) {
            todas.push(id);
        }
    }
    todas
}

/// O ponto `local` do evento de `peca` nas coordenadas do form (os eventos do ponteiro chegam nas
/// coordenadas do controle).
pub fn ponto_no_form(ui: &Ui, peca: ComponentId, local: PointF) -> Option<PointF> {
    let r = ui.absolute_rect(peca)?;
    Some(PointF::new(r.x + local.x, r.y + local.y))
}

/// Um retângulo do apertar ao soltar.
#[derive(Debug, Clone, PartialEq)]
pub struct Retangulo {
    lista: ComponentId,
    /// Onde apertou: o x no form e o y no conteúdo da lista (a rolagem no meio não o tira do
    /// lugar).
    inicio_x: f32,
    inicio_y: f32,
    /// O mouse agora, no form.
    ponteiro: PointF,
    /// A seleção de antes (com o Ctrl); sem o Ctrl, vazia.
    base: Vec<i64>,
    /// Apertou com o Ctrl.
    somar: bool,
    /// Já passou da distância mínima.
    arrastou: bool,
}

impl Retangulo {
    /// Apertou em `ponto` (no form) sobre a lista `lista`: `None` fora dela ou na barra de
    /// rolagem. `base` é a seleção que fica (a de antes com o Ctrl, `somar`).
    pub fn comecar(ui: &Ui, lista: ComponentId, ponto: PointF, base: Vec<i64>, somar: bool) -> Option<Self> {
        let area = ui.absolute_rect(lista)?;
        if !area.contains(ponto) || ponto.x >= area.right() - BARRA_DE_ROLAGEM {
            return None;
        }
        Some(Self {
            lista,
            inicio_x: ponto.x,
            inicio_y: ponto.y - area.y + VirtualList::scroll_offset(ui, lista),
            ponteiro: ponto,
            base: if somar { base } else { Vec::new() },
            somar,
            arrastou: false,
        })
    }

    pub fn arrastou(&self) -> bool {
        self.arrastou
    }

    /// O soltar sem arrastar e sem o Ctrl: o clique no vazio, que limpa a seleção (W `aoSoltar`).
    pub fn limpa_ao_soltar(&self) -> bool {
        !self.arrastou && !self.somar
    }

    /// O mouse andou até `ponto` (no form). Devolve se o retângulo está valendo (passou da
    /// distância mínima, agora ou antes).
    pub fn mover(&mut self, ui: &Ui, ponto: PointF) -> bool {
        self.ponteiro = ponto;
        if self.arrastou {
            return true;
        }
        let Some(area) = ui.absolute_rect(self.lista) else {
            return false;
        };
        let y_do_inicio = self.inicio_y - VirtualList::scroll_offset(ui, self.lista) + area.y;
        if (ponto.x - self.inicio_x).hypot(ponto.y - y_do_inicio) < DISTANCIA_MINIMA {
            return false;
        }
        self.arrastou = true;
        true
    }

    /// A seleção com o retângulo de agora: a de antes (com o Ctrl) e as que ele cruza. `ids[i]` é
    /// o id da mensagem da linha `i`; as de id local (≤ 0) não entram.
    pub fn selecionadas(&self, ui: &Ui, ids: &[i64]) -> Vec<i64> {
        let Some(area) = ui.absolute_rect(self.lista) else {
            return self.base.clone();
        };
        let rolagem = VirtualList::scroll_offset(ui, self.lista);
        let y_agora = self.ponteiro.y.clamp(area.y, area.bottom()) - area.y + rolagem;
        let linhas: Vec<FaixaMensagem> = ids
            .iter()
            .enumerate()
            .filter(|(_, id)| **id > 0)
            .filter_map(|(indice, &id)| {
                let (inicio, tamanho) = VirtualList::item_span(ui, self.lista, indice)?;
                Some(FaixaMensagem {
                    id,
                    topo: inicio,
                    base: inicio + tamanho,
                })
            })
            .collect();
        juntar(&self.base, ids_na_faixa(&linhas, self.inicio_y, y_agora))
    }

    /// A caixa à mostra, no form, recortada à lista (W `retangulo`). `None` antes de arrastar.
    pub fn caixa(&self, ui: &Ui) -> Option<RectF> {
        if !self.arrastou {
            return None;
        }
        let area = ui.absolute_rect(self.lista)?;
        let y_do_inicio = self.inicio_y - VirtualList::scroll_offset(ui, self.lista) + area.y;
        let topo = y_do_inicio.min(self.ponteiro.y).max(area.y);
        let fim = y_do_inicio.max(self.ponteiro.y).min(area.bottom());
        let esquerda = self.inicio_x.min(self.ponteiro.x).max(area.x);
        let direita = self.inicio_x.max(self.ponteiro.x).min(area.right());
        Some(RectF::new(
            esquerda,
            topo,
            (direita - esquerda).max(0.0),
            (fim - topo).max(0.0),
        ))
    }
}

/// Mostra a caixa `caixa` (no form) no `painel`, posto sem alinhamento dentro do pai dele; `None`
/// esconde.
pub fn mostrar(ui: &mut Ui, painel: Panel, caixa: Option<RectF>) {
    let Some(caixa) = caixa else {
        if painel.visible(ui) {
            painel.set_visible(ui, false);
            ui.invalidate();
        }
        return;
    };
    let origem = ui
        .parent(painel.id)
        .and_then(|pai| ui.absolute_rect(pai))
        .map_or(PointF::new(0.0, 0.0), |r| PointF::new(r.x, r.y));
    painel.set_left(ui, f64::from(caixa.x - origem.x));
    painel.set_top(ui, f64::from(caixa.y - origem.y));
    painel.set_width(ui, f64::from(caixa.width));
    painel.set_height(ui, f64::from(caixa.height));
    if !painel.visible(ui) {
        painel.set_visible(ui, true);
    }
    ui.invalidate();
}

#[cfg(test)]
mod testes {
    use super::*;

    fn faixa(id: i64, topo: f32, base: f32) -> FaixaMensagem {
        FaixaMensagem { id, topo, base }
    }

    #[test]
    fn a_faixa_pega_as_linhas_que_cruza_em_qualquer_ordem() {
        // Os casos do web (`tests/unit/pastas.test.ts`, "seleção pela faixa arrastada").
        let linhas = [faixa(1, 0.0, 40.0), faixa(2, 44.0, 80.0), faixa(3, 84.0, 120.0)];
        assert_eq!(ids_na_faixa(&linhas, 50.0, 90.0), [2, 3]);
        assert_eq!(ids_na_faixa(&linhas, 90.0, 50.0), [2, 3], "de baixo para cima");
        assert!(ids_na_faixa(&linhas, 41.0, 43.0).is_empty(), "no vão entre duas");
        assert_eq!(ids_na_faixa(&linhas, 0.0, 200.0), [1, 2, 3]);
        // A borda conta.
        assert_eq!(ids_na_faixa(&linhas, 80.0, 84.0), [2, 3]);
    }

    #[test]
    fn juntar_mantem_a_base_e_nao_repete() {
        assert_eq!(juntar(&[5, 3], vec![3, 4, 5, 6]), [5, 3, 4, 6]);
        assert_eq!(juntar(&[], vec![2, 1]), [2, 1]);
    }
}
