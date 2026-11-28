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
//! O "Ocultar menu" do pé da barra a esconde (W `NavBar.vue`; TODO 2.30, GER-10): as seções vão
//! até a borda, e a aba "Mostrar menu" (`lytAbaDoMenu`, por cima de tudo e sem pegar os cliques
//! fora dela) fica no pé da borda esquerda, com um ponto se há atividades novas. A escolha fica
//! nas preferências.
//!
//! O teclado do chat (TODO 3.19, ENV-12): a tecla que nenhum controle usou sobe até a janela, e a
//! letra digitada fora de um campo de texto vai para o campo de mensagem (W `MessageInput.vue`). O
//! Esc que ninguém usou fecha o painel do grupo (o X dele é o `cancel_button`).
//!
//! Aqui ficam só o `Data` e os handlers; o resto da tela está em `crate::telas::principal` (as
//! regras) e no `ligacao` dela (o que mexe nos componentes).
//!
//! A bandeja (TODO 0.5, 2.19): o clique e o "Abrir Conversa" trazem a janela, a dica diz quantas
//! não lidas, e o X (e o Alt+F4) esconde a janela nela, com o aviso na primeira vez (DSK-04, a
//! escolha da pessoa nas preferências). Só o "Sair do Conversa" fecha o app. Com arquivo subindo
//! (TODO 4.2), fechar o app pergunta antes: "Sair agora" ou "Manter aberto". O menu é o
//! `pmnBandeja`, com o "Não perturbe" e os prazos dele no meio (TODO 5.10).

#[allow(unused_imports)]
use aylis::prelude::*;
use conversa_modelo::nao_perturbe::PrazoDoNaoPerturbe;

use crate::generated::FrmPrincipal;
use crate::telas::principal::Secao;
use crate::telas::principal::ligacao::{self, MENU_ABRIR, MENU_SAIR};
use crate::telas::principal::nao_perturbe;
use crate::telas::servidor::ligacao::abrir_assistente;
use crate::telas::{self, Ponte};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O assistente do servidor já foi conferido (mostrar de novo, pela bandeja, não reabre).
    assistente_visto: bool,
    /// A sessão e o vencimento do núcleo na janela (2.4): o fim da sessão volta ao login.
    ponte: Option<Ponte>,
    /// O app está fechando de verdade (o "Sair do Conversa", o assistente fechado sem salvar): o
    /// `on_close_query` deixa a janela fechar em vez de escondê-la na bandeja (2.19).
    saindo: bool,
}

/// Fecha o app de verdade: o `on_close_query` deixa passar, e fechar o form principal encerra o
/// aplicativo (`Ui::close`); o `main` derruba o núcleo e o socket depois.
fn sair_do_app(ui: &mut Ui, principal: ComponentId) {
    if let Some(form) = FrmPrincipal::get_mut(ui) {
        form.data.saindo = true;
    }
    ui.close(principal);
}

/// O "Sair do Conversa" de fora de um handler deste form (a Jump List, 9.10, pela instância única):
/// o mesmo da bandeja, com a pergunta antes se há arquivo subindo (4.2).
pub(crate) fn pedir_a_saida(ui: &mut Ui) {
    let Some(principal) = FrmPrincipal::get(ui).map(|f| f.form.id) else {
        return;
    };
    if telas::nucleo(ui).is_some_and(|n| telas::principal::enviando_arquivos(&n)) {
        ligacao::confirmar_a_saida(ui, principal, move |ui| sair_do_app(ui, principal));
        return;
    }
    sair_do_app(ui, principal);
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    /// Clique no ícone da bandeja: traz a janela para a frente.
    pub fn trayIcone_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::trazer_para_frente(ui, self.form.id);
    }

    /// Menu da bandeja: "Abrir Conversa" traz a janela; "Sair do Conversa" fecha o app (≠ o X, que
    /// esconde na bandeja).
    pub fn trayIcone_menu(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Text(item) = args else { return };
        match item.as_str() {
            MENU_ABRIR => ligacao::trazer_para_frente(ui, self.form.id),
            MENU_SAIR => {
                // Com arquivo subindo, a pergunta antes (4.2); o "Sair agora" roda fora deste
                // handler, e o `sair_do_app` alcança a instância.
                if telas::nucleo(ui).is_some_and(|n| telas::principal::enviando_arquivos(&n)) {
                    let principal = self.form.id;
                    ligacao::confirmar_a_saida(ui, principal, move |ui| sair_do_app(ui, principal));
                    return;
                }
                tracing::info!("o \"Sair do Conversa\" da bandeja fecha o app");
                // Dentro de um handler deste form, o `get_mut` do `sair_do_app` não alcança a
                // instância: a marca vai aqui. O `on_close_query` roda logo depois deste handler.
                self.data.saindo = true;
                ui.close(self.form.id);
            }
            _ => {}
        }
    }

    /// "Não perturbe" › "Por 30 minutos" no menu da bandeja (5.10).
    pub fn mniNaoPerturbe30_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        nao_perturbe::ligar(ui, PrazoDoNaoPerturbe::MeiaHora);
    }

    /// "Não perturbe" › "Por 1 hora".
    pub fn mniNaoPerturbe1h_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        nao_perturbe::ligar(ui, PrazoDoNaoPerturbe::UmaHora);
    }

    /// "Não perturbe" › "Por 2 horas".
    pub fn mniNaoPerturbe2h_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        nao_perturbe::ligar(ui, PrazoDoNaoPerturbe::DuasHoras);
    }

    /// "Não perturbe" › "Até as 8h" (a próxima manhã, na hora local).
    pub fn mniNaoPerturbe8h_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        nao_perturbe::ligar(ui, PrazoDoNaoPerturbe::AteAsOito);
    }

    /// "Não perturbe" › "Desligar" (só à mostra com o modo ligado).
    pub fn mniNaoPerturbeDesligar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        nao_perturbe::desligar(ui);
    }

    /// O clique direito no ícone da bandeja, antes de o menu abrir (o `on_context` do Aylis; era o
    /// contorno da IR-64, um tique de 30 s): o "Não perturbe" do menu mostra o de agora, e o
    /// prazo que acabou sai das preferências.
    pub fn trayIcone_context(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        nao_perturbe::conferir(ui);
    }

    /// O tique do zoom (1 s; 8.21, o contorno da IR-116): o zoom que o Aylis mudou pelas teclas ou
    /// pela roda vai às preferências.
    pub fn tmrZoom_timer(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        telas::principal::zoom::conferir(ui);
    }

    /// O X da janela (e o Alt+F4, que chega como o X): com o "fechar para a bandeja" ligado (o
    /// padrão, DSK-04), a janela some na bandeja e o app segue aberto, com o socket dentro da regra
    /// D14; na primeira vez, o aviso de onde ele ficou. Desligado, ou saindo de verdade, fecha.
    pub fn form_close_query(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if self.data.saindo {
            return;
        }
        let Some(nucleo) = telas::nucleo(ui) else {
            return; // os testes de tela sem o núcleo: fecha
        };
        if !nucleo.fechar_para_a_bandeja() {
            // Com arquivo subindo, a pergunta antes de fechar (4.2, FC-400).
            if telas::principal::enviando_arquivos(&nucleo) {
                ui.cancel_close();
                let principal = self.form.id;
                ligacao::confirmar_a_saida(ui, principal, move |ui| sair_do_app(ui, principal));
                return;
            }
            tracing::info!("o X fecha o app (o fechar para a bandeja está desligado)");
            return;
        }
        ui.cancel_close();
        ligacao::esconder_na_bandeja(ui, self.form.id, &nucleo);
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
        // O "Não perturbe" das preferências (o da última abertura) no menu da bandeja (5.10); o
        // prazo que acabou com o app fechado sai do arquivo.
        nao_perturbe::conferir(ui);
        if nucleo.servidor().atual().is_some() {
            return;
        }
        let principal = self.form.id;
        let aberto = abrir_assistente(ui, move |ui, salvo| {
            if salvo {
                ligacao::mostrar_entrada(ui);
            } else {
                tracing::info!("o assistente do servidor fechou sem salvar: o app fecha");
                sair_do_app(ui, principal);
            }
        });
        if let Err(erro) = aberto {
            tracing::error!(%erro, "o assistente do servidor não abriu");
        }
    }

    /// A janela ganhou o foco (2.7, o contorno da S43 no doc 08: o servidor não avisa o que a
    /// própria conta fez em outro aparelho). A lista de conversas vem de novo, sem aviso, se a
    /// última recarga não foi agora há pouco; o núcleo decide, longe da thread da tela.
    ///
    /// A janela com o foco também é a condição para marcar as mensagens como vistas (3.10): o chat
    /// aberto vê de novo o que está à mostra.
    pub fn form_activate(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        telas::definir_janela_ativa(ui, self.form.id, true);
        // Com janelas de conversa separadas (9.6), a conversa aberta volta a ser a desta janela.
        telas::janela_conversa::ligacao::principal_ativou(ui, self.form.id);
        if let Some(nucleo) = telas::nucleo(ui) {
            nucleo.janela_focada();
            // A conversa aberta com a janela focada não avisa nem toca (2.11, 5.2).
            telas::principal::ligacao::avisar_o_foco(ui, &nucleo);
        }
        telas::olhar_de_novo(ui);
        // A volta das Configurações do Windows (8.9): as permissões são lidas de novo, fora da tela.
        telas::permissoes::conferir(ui);
    }

    /// A janela perdeu o foco (outro app, minimizada, escondida na bandeja): nada mais é marcado
    /// como visto até ela voltar (3.10, doc 03 §7.11), e a próxima mensagem de outra pessoa leva a
    /// linha "Últimas" do chat aberto para cima dela (3.15).
    pub fn form_deactivate(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        telas::definir_janela_ativa(ui, self.form.id, false);
        if let Some(nucleo) = telas::nucleo(ui) {
            telas::principal::ligacao::avisar_o_foco(ui, &nucleo);
        }
        telas::chat::ligacao::perdeu_o_foco(ui);
    }

    /// A janela minimizou (2.16): para os outros, a minha presença vai inativa e sem a conversa
    /// aberta, e a lista deixa de vir de 2 em 2 min (2.7). Como sem o foco, a linha "Últimas" vai
    /// para a próxima mensagem de outra pessoa (3.15).
    pub fn form_minimize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(nucleo) = telas::nucleo(ui) {
            // Uma janela de conversa separada à mostra (9.6) segura o app à mostra.
            nucleo.definir_janela_visivel(telas::janela_conversa::ligacao::alguma_separada_a_mostra(ui, None));
        }
        telas::janela_escondida::definir(ui, false);
        telas::chat::ligacao::perdeu_o_foco(ui);
    }

    /// A janela voltou de minimizada (2.16): a presença volta ativa, com a conversa aberta.
    pub fn form_restore(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(nucleo) = telas::nucleo(ui) {
            nucleo.definir_janela_visivel(true);
        }
        telas::janela_escondida::definir(ui, true);
        telas::olhar_de_novo(ui);
    }

    /// Uma tecla que nenhum controle usou (3.19, ENV-12): a letra digitada fora de um campo de
    /// texto vai para o campo de mensagem do chat aberto, no fim (W `aoTeclarForaDoCampo`).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Key(tecla) = args {
            // Ctrl+, abre as Configurações (8.2; DSK-12, doc 03 §7.1).
            let m = tecla.modifiers;
            if tecla.key == Key::Char(',') && m.ctrl && !m.alt && !m.shift && !m.meta {
                if !tecla.repeat {
                    ligacao::mostrar_secao(ui, Secao::Configuracoes);
                }
                ui.reply("handled", true);
                return;
            }
            telas::chat::ligacao::levar_a_tecla_ao_campo(ui, self.form.id, tecla);
        }
    }

    /// As teclas de todas as janelas, antes do controle com foco (o `appAtalhos`, um
    /// `ApplicationEvents`): os atalhos de teclado (8.10, DSK-12) são engolidos e feitos pelo
    /// `poster` (o IR-46); o resto segue o caminho de sempre.
    pub fn appAtalhos_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Key(tecla) = args
            && telas::principal::atalhos::tratar(ui, tecla)
        {
            ui.reply("handled", true);
        }
    }

    /// Clique num botão da barra (os cinco usam este handler): mostra a seção dele. O botão já
    /// marcado continua marcado (o `mostrar_secao` marca de novo).
    pub fn btnSecao_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        if let Some(secao) = ligacao::secao_do_botao(ui, sender) {
            ligacao::mostrar_secao(ui, secao);
        }
    }

    /// "Ocultar menu", no pé da barra (2.30, GER-10): a barra some, e a aba no pé da borda
    /// esquerda a traz de volta.
    pub fn btnOcultarMenu_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::ocultar_menu(ui, true);
    }

    /// "Mostrar menu", a aba no pé da borda esquerda (2.30): a barra volta.
    pub fn btnMostrarMenu_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::ocultar_menu(ui, false);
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

    /// Arquivos soltos sobre a conversa (4.14, GER-04): vão para a faixa do campo do chat aberto,
    /// na ordem, sem enviar.
    pub fn zonConversa_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Text(juntos) = args {
            telas::chat::soltar::soltar(ui, sender, juntos);
        }
    }

    /// Arquivos do sistema passando por cima da conversa (4.14): a camada "Solte para enviar o
    /// arquivo".
    pub fn zonConversa_file_enter(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        telas::chat::soltar::mostrar_a_camada(ui, true);
    }

    /// Saíram, foram soltos ou o arrasto acabou (4.14): a camada some.
    pub fn zonConversa_file_leave(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        telas::chat::soltar::mostrar_a_camada(ui, false);
    }

    /// "Tentar agora", na faixa "sem conexão em tempo real" (2.18, FC-214): o socket abre já, sem
    /// esperar o *backoff*. A faixa sai quando ele conectar (a ponte da sessão).
    pub fn btnTentarAgora_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(nucleo) = telas::nucleo(ui) {
            nucleo.conexao().tentar_agora();
        }
    }

    /// A faixa "Voltar para a chamada" (6.17): a janela da chamada vem para a frente.
    pub fn btnVoltarParaAChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(telas::chamada::faixa::voltar);
    }
}
