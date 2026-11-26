//! A janela principal sem janela de verdade (TODO 2.1, FC-228): a barra do form leva a cada
//! seção (pelo clique e pelo teclado), o Chat tem a lista e a conversa lado a lado, e a janela
//! estreita estreita a lista sem apertar a conversa.

use aylis::core::{ComponentId, Key, KeyEvent, PointF, PointerEvent, RectF, Ui};
use conversa::generated::{Button, FrmPrincipal, FrmPrincipalComponents};
use conversa::telas::principal::ligacao::{mostrar_atividades, mostrar_secao, secao_atual};
use conversa::telas::principal::{self as regras, Secao, colunas};

struct Janela {
    app: aylis::Application,
    c: FrmPrincipalComponents,
}

impl Janela {
    fn abrir(largura: f32, altura: f32) -> Janela {
        let mut app = conversa::app().expect("o app abre");
        let c = FrmPrincipal::components(&app.ui).expect("form principal");
        app.ui.show(c.form.id).expect("a janela abre");
        let mut janela = Janela { app, c };
        janela.redimensionar(largura, altura);
        janela
    }

    fn ui(&mut self) -> &mut Ui {
        &mut self.app.ui
    }

    fn redimensionar(&mut self, largura: f32, altura: f32) {
        let form = self.c.form.id;
        if let Some(base) = self.ui().control_mut(form) {
            base.set_size(largura, altura);
        }
        self.ui().layout();
    }

    /// Onde o controle está no form.
    fn lugar(&self, id: ComponentId) -> RectF {
        self.app.ui.absolute_rect(id).expect("o controle tem lugar")
    }

    fn visivel(&self, id: ComponentId) -> bool {
        self.app.ui.control(id).is_some_and(|c| c.visible())
    }

    fn botao(&self, secao: Secao) -> Button {
        let c = &self.c;
        match secao {
            Secao::Configuracoes => c.btnConfiguracoes,
            Secao::Chat => c.btnChat,
            Secao::Atividades => c.btnAtividades,
            Secao::Chamadas => c.btnChamadas,
            Secao::Anexos => c.btnAnexos,
        }
    }

    fn pagina(&self, secao: Secao) -> ComponentId {
        let c = &self.c;
        match secao {
            Secao::Configuracoes => c.tabConfiguracoes.id,
            Secao::Chat => c.tabChat.id,
            Secao::Atividades => c.tabAtividades.id,
            Secao::Chamadas => c.tabChamadas.id,
            Secao::Anexos => c.tabAnexos.id,
        }
    }

    /// A seção está à mostra: a página dela é a única visível, e o botão dela é o único marcado.
    fn confere(&self, secao: Secao) {
        assert_eq!(secao_atual(&self.app.ui), secao);
        for outra in Secao::TODAS {
            assert_eq!(
                self.visivel(self.pagina(outra)),
                outra == secao,
                "a página de {outra:?} com {secao:?} escolhida"
            );
            assert_eq!(
                self.botao(outra).checked(&self.app.ui),
                outra == secao,
                "o botão de {outra:?} com {secao:?} escolhida"
            );
        }
    }

    /// O clique (descer e subir) no meio do botão, como a pessoa faria.
    fn clicar(&mut self, secao: Secao) {
        let r = self.lugar(self.botao(secao).id);
        let evento = PointerEvent {
            position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
            click_count: 1,
            ..Default::default()
        };
        let form = self.c.form.id;
        self.ui().pointer_down(form, evento);
        self.ui().pointer_up(form, evento);
    }

    fn tecla(&mut self, key: Key) {
        let form = self.c.form.id;
        let evento = KeyEvent {
            key,
            ..Default::default()
        };
        self.ui().key_down(form, evento);
        self.ui().key_up(form, evento);
    }
}

#[test]
fn a_janela_abre_no_chat_com_a_barra_a_esquerda() {
    let janela = Janela::abrir(1280.0, 800.0);
    janela.confere(Secao::Chat);
    let barra = janela.lugar(janela.c.pnlBarra.id);
    assert_eq!(
        (barra.x, barra.width, barra.height),
        (0.0, regras::LARGURA_DA_BARRA, 800.0)
    );
    let lista = janela.lugar(janela.c.pnlLista.id);
    let conversa = janela.lugar(janela.c.lytConversa.id);
    assert_eq!(lista.x, regras::LARGURA_DA_BARRA, "a lista encosta na barra");
    assert_eq!(lista.width, regras::LISTA_LARGA);
    assert_eq!(conversa.x, lista.right(), "a conversa encosta na lista");
    assert_eq!(conversa.right(), 1280.0, "e vai até a borda direita");
    // Os botões empilhados, com o avatar em cima.
    let avatar = janela.lugar(janela.c.btnConfiguracoes.id);
    assert_eq!(avatar.y, 0.0);
    let mut y = avatar.bottom();
    for secao in [Secao::Chat, Secao::Atividades, Secao::Chamadas, Secao::Anexos] {
        let r = janela.lugar(janela.botao(secao).id);
        assert_eq!(r.y, y, "{secao:?} encosta no de cima");
        y = r.bottom();
    }
    assert!(
        !janela.visivel(janela.c.bdgAtividades.id),
        "sem pendentes, sem contador"
    );
    // O meu avatar começa offline (o cinza), até a presença do núcleo dizer outra coisa (2.15).
    assert_eq!(
        janela.c.avtPerfil.presence(&janela.app.ui),
        aylis::prelude::Presence::Offline
    );
}

#[test]
fn o_clique_em_cada_secao_mostra_a_pagina_dela() {
    let mut janela = Janela::abrir(1280.0, 800.0);
    for secao in [
        Secao::Atividades,
        Secao::Chamadas,
        Secao::Anexos,
        Secao::Configuracoes,
        Secao::Chat,
    ] {
        janela.clicar(secao);
        janela.confere(secao);
    }
    // O clique no botão já marcado não o desmarca.
    janela.clicar(Secao::Chat);
    janela.confere(Secao::Chat);
}

#[test]
fn o_teclado_escolhe_a_secao() {
    let mut janela = Janela::abrir(1280.0, 800.0);
    let atividades = janela.c.btnAtividades.id;
    assert!(janela.ui().set_focus(atividades), "o botão recebe o foco");
    janela.tecla(Key::Enter);
    janela.confere(Secao::Atividades);
    // O Tab vai ao próximo botão (o contador não fica no caminho), e o Espaço escolhe.
    janela.tecla(Key::Tab);
    let form = janela.c.form.id;
    assert_eq!(janela.ui().focused(form), Some(janela.c.btnChamadas.id));
    janela.tecla(Key::Space);
    janela.confere(Secao::Chamadas);
}

#[test]
fn o_contador_das_atividades_aparece_no_botao() {
    let mut janela = Janela::abrir(1280.0, 800.0);
    let contador = janela.c.bdgAtividades;
    mostrar_atividades(janela.ui(), 3);
    janela.ui().layout();
    assert!(janela.visivel(contador.id));
    assert_eq!(contador.text(&janela.app.ui), "3");
    // Preso ao canto de cima do botão das Atividades.
    let botao = janela.lugar(janela.c.btnAtividades.id);
    let selo = janela.lugar(contador.id);
    let meio = PointF::new(selo.x + selo.width / 2.0, selo.y + selo.height / 2.0);
    assert!(botao.contains(meio), "o contador {selo:?} fica no botão {botao:?}");
    mostrar_atividades(janela.ui(), 150);
    assert_eq!(contador.text(&janela.app.ui), "99+");
    mostrar_atividades(janela.ui(), 0);
    assert!(!janela.visivel(contador.id));
}

#[test]
fn a_troca_pelo_codigo_marca_o_botao() {
    let mut janela = Janela::abrir(1280.0, 800.0);
    mostrar_secao(janela.ui(), Secao::Anexos);
    janela.confere(Secao::Anexos);
    mostrar_secao(janela.ui(), Secao::Chat);
    janela.confere(Secao::Chat);
}

#[test]
fn a_janela_estreita_estreita_a_lista_como_as_regras_dizem() {
    let mut janela = Janela::abrir(1280.0, 800.0);
    let (lista, conversa) = (janela.c.pnlLista.id, janela.c.lytConversa.id);
    for largura in [1280.0, 1100.0, 900.0, 899.0, 800.0, regras::LARGURA_MINIMA] {
        janela.redimensionar(largura, 800.0);
        assert_eq!(
            janela.lugar(lista).width,
            colunas(largura).lista,
            "a lista na janela de {largura} (a vista `estreita` do form bate com as regras)"
        );
        let c = janela.lugar(conversa);
        assert!(
            c.width >= regras::CONVERSA_MINIMA,
            "a conversa tem {} na janela de {largura}",
            c.width
        );
        assert_eq!(c.right(), largura);
    }
    // De volta à larga, a lista volta ao tamanho do web.
    janela.redimensionar(1280.0, 800.0);
    assert_eq!(janela.lugar(lista).width, regras::LISTA_LARGA);
}

#[test]
fn a_janela_nao_fica_menor_que_o_minimo() {
    let janela = Janela::abrir(500.0, 300.0);
    let form = janela.lugar(janela.c.form.id);
    assert_eq!(
        (form.width, form.height),
        (regras::LARGURA_MINIMA, regras::ALTURA_MINIMA),
        "o mínimo do form (o da janela, na plataforma)"
    );
    assert!(janela.lugar(janela.c.lytConversa.id).width >= regras::CONVERSA_MINIMA);
    assert_eq!(janela.lugar(janela.c.pnlBarra.id).width, regras::LARGURA_DA_BARRA);
}
