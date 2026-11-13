//! Os eventos do form frmPrincipal: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela principal (TODO 2.1, FC-228), toda desenhada no form (`forms/principal.json`), no
//! desenho de computador do web (W `App.vue`, `NavBar.vue`): a barra `pnlBarra` (o avatar, que
//! abre as Configurações, e os botões Chat, Atividades com o contador, Chamadas e Anexos, no
//! estilo `secao` do tema do projeto) e as páginas do `tabSecoes` (sem as abas). No Chat, a lista
//! e a conversa lado a lado; a janela estreita é a vista `estreita` do form. As outras seções
//! mostram o "Em desenvolvimento" do web até a etapa delas.
//!
//! Sem sessão, a barra e as seções dão lugar ao login (`pnlEntrada`, com o `frmLogin` embutido;
//! TODO 2.2), e entrar volta a elas. O fim da sessão (o 401, o vencimento do token e o "Sair da
//! conta" do pé das Configurações; 2.4) volta ao login, e o vencimento perto avisa pelo
//! `ntfSessao` (a notificação do Windows).
//!
//! Com o socket fora do ar há 5 s (fora da regra D14), a faixa `pnlSemTempoReal` no alto (W
//! `App.vue`; TODO 2.18), com o "Tentar agora".
//!
//! Aqui ficam só o `Data` e os handlers; o resto da tela está em `crate::telas::principal` (as
//! regras) e no `ligacao` dela (o que mexe nos componentes).
//!
//! A bandeja (TODO 0.5): o que ela faz de verdade (fechar para a bandeja, contador) é a 2.19.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmPrincipal;
use crate::telas::principal::ligacao::{self, MENU_ABRIR, MENU_SAIR};
use crate::telas::servidor::ligacao::abrir_assistente;
use crate::telas::{self, Ponte};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O assistente do servidor já foi conferido (mostrar de novo, pela bandeja, não reabre).
    assistente_visto: bool,
    /// A sessão e o vencimento do núcleo na janela (2.4): o fim da sessão volta ao login.
    ponte: Option<Ponte>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    /// Clique no ícone da bandeja: traz a janela para a frente.
    pub fn trayIcone_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::trazer_para_frente(ui, self.form.id);
    }

    /// Menu da bandeja: "Abrir Conversa" traz a janela; "Sair do Conversa" fecha o app.
    pub fn trayIcone_menu(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Text(item) = args else { return };
        match item.as_str() {
            MENU_ABRIR => ligacao::trazer_para_frente(ui, self.form.id),
            // Fechar o form principal encerra o aplicativo (`Ui::close`).
            MENU_SAIR => {
                ui.close(self.form.id);
            }
            _ => {}
        }
    }

    /// Ao mostrar a janela pela primeira vez: sem servidor salvo, o assistente do servidor
    /// (TODO 1.13); depois dele (ou já com o servidor), o login sem sessão guardada ou a conta
    /// com ela (2.2). Fechar o assistente sem salvar fecha o app, como voltar da primeira tela no
    /// Kotlin: sem o servidor, nada funciona.
    pub fn form_show(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if self.data.assistente_visto {
            return;
        }
        self.data.assistente_visto = true;
        let Some(nucleo) = telas::nucleo(ui) else {
            return; // os testes de tela sem o núcleo
        };
        // Sem servidor, o login fica atrás do assistente (sem servidor, não há sessão).
        ligacao::mostrar_entrada(ui);
        self.data.ponte = Some(ligacao::seguir_a_sessao(ui, self.form.id, &nucleo));
        if nucleo.servidor().atual().is_some() {
            return;
        }
        let principal = self.form.id;
        let aberto = abrir_assistente(ui, move |ui, salvo| {
            if salvo {
                ligacao::mostrar_entrada(ui);
            } else {
                tracing::info!("o assistente do servidor fechou sem salvar: o app fecha");
                ui.close(principal);
            }
        });
        if let Err(erro) = aberto {
            tracing::error!(%erro, "o assistente do servidor não abriu");
        }
    }

    /// A janela ganhou o foco (2.7, o contorno da S43 no doc 08: o servidor não avisa o que a
    /// própria conta fez em outro aparelho). A lista de conversas vem de novo, sem aviso, se a
    /// última recarga não foi agora há pouco; o núcleo decide, longe da thread da tela.
    pub fn form_activate(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(nucleo) = telas::nucleo(ui) {
            nucleo.janela_focada();
        }
    }

    /// A janela minimizou (2.16): para os outros, a minha presença vai inativa e sem a conversa
    /// aberta, e a lista deixa de vir de 2 em 2 min (2.7).
    pub fn form_minimize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(nucleo) = telas::nucleo(ui) {
            nucleo.definir_janela_visivel(false);
        }
    }

    /// A janela voltou de minimizada (2.16): a presença volta ativa, com a conversa aberta.
    pub fn form_restore(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(nucleo) = telas::nucleo(ui) {
            nucleo.definir_janela_visivel(true);
        }
    }

    /// Clique num botão da barra (os cinco usam este handler): mostra a seção dele. O botão já
    /// marcado continua marcado (o `mostrar_secao` marca de novo).
    pub fn btnSecao_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        if let Some(secao) = ligacao::secao_do_botao(ui, sender) {
            ligacao::mostrar_secao(ui, secao);
        }
    }

    /// "Sair da conta", no pé das Configurações (2.4, AUT-05; ≠ o "Sair do Conversa" da
    /// bandeja). O núcleo fecha o socket, acaba com a sessão e apaga os dados da conta, longe da
    /// thread da tela; a janela vai ao login quando a sessão acaba (a ponte da sessão).
    pub fn btnSairDaConta_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(nucleo) = telas::nucleo(ui) else {
            return;
        };
        let rt = nucleo.rt().clone();
        rt.spawn(async move { nucleo.sair_da_conta().await });
    }

    /// "Tentar agora", na faixa "sem conexão em tempo real" (2.18, FC-214): o socket abre já, sem
    /// esperar o *backoff*. A faixa sai quando ele conectar (a ponte da sessão).
    pub fn btnTentarAgora_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(nucleo) = telas::nucleo(ui) {
            nucleo.conexao().tentar_agora();
        }
    }
}
