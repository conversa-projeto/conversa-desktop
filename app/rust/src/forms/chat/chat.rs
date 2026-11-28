//! Os eventos do form frmChat: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A conversa aberta (3.2, FC-300, CON-09), ao lado da lista, com as mensagens (3.3, FC-301).
//! Quem abre e fecha é o `telas::chat::ligacao` (o clique na linha da lista e a direta da "Nova
//! conversa"); as regras estão em `crate::telas::chat`.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::collections::HashSet;

use conversa_dados::{ListaDeMensagens, ProgressoDosEnvios};
use conversa_modelo::chamada::TipoChamada;

use crate::generated::FrmChat;
use crate::telas::chat::acoes;
use crate::telas::chat::atalhos;
use crate::telas::chat::barra_de_gravacao;
use crate::telas::chat::colar;
use crate::telas::chat::figurinhas;
use crate::telas::chat::ligacao::{self, Tela};
use crate::telas::chat::mencoes;
use crate::telas::chat::postagem;
use crate::telas::chat::rascunho;
use crate::telas::chat::reacoes;
use crate::telas::chat::salto;
use crate::telas::chat::selecao;
use crate::telas::chat::sugestao;
use crate::telas::chat::{AnexoNoCampo, EstadoDasPostagens, LinhaUltimas};

/// O estado do form: cada chat aberto tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `abrir`. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// As mensagens à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) mensagens: ListaDeMensagens,
    /// A conta da sessão (as minhas ficam à direita).
    pub(crate) eu: i64,
    /// A conversa é um grupo: o nome de quem mandou vai acima das bolhas dos outros (3.8).
    pub(crate) grupo: bool,
    /// A largura das linhas da lista quando as bolhas foram preenchidas (a largura da bolha é
    /// calculada nela).
    pub(crate) largura_das_linhas: f32,
    /// As ocultas com o conteúdo à mostra (3.6), pelo id: o clique revela, outro oculta. Valem
    /// enquanto o chat está aberto, como no web.
    pub(crate) reveladas: HashSet<i64>,
    /// Os blocos de código abertos e os que mostram o código no lugar da prévia (IR-86, MSG-15 e
    /// MSG-26), pelo id da mensagem. Valem enquanto o chat está aberto, como no web.
    pub(crate) blocos: std::collections::HashMap<i64, crate::telas::chat::VisualDosBlocos>,
    /// A linha "Últimas" (3.15): antes de qual mensagem ela fica. Vale enquanto o chat está
    /// aberto.
    pub(crate) ultimas: LinhaUltimas,
    /// A abertura já pôs a lista no lugar (3.15): a primeira não lida no alto, ou o fim. Antes,
    /// nada é marcado como visto: a linha "Últimas" é decidida com as não lidas da abertura.
    pub(crate) posicionou: bool,
    /// Chegou mensagem de outra pessoa com a lista longe do fim (3.15): o "Há novas mensagens"
    /// fica até a lista voltar para perto do fim (ou o clique nele).
    pub(crate) ha_novas: bool,
    /// O que os cartões das postagens mostram além da mensagem (3.18): o "Ver todas" aberto, as
    /// respostas dele, as minhas na fila e a postagem que o campo responde.
    pub(crate) postagens: EstadoDasPostagens,
    /// A fração enviada das minhas com anexos, pelo id local (4.2): a barra embaixo da bolha.
    pub(crate) progresso: ProgressoDosEnvios,
    /// Os arquivos da faixa acima do campo, na ordem (4.3): o `on_bind` dela lê daqui.
    pub(crate) anexos: Vec<AnexoNoCampo>,
    /// Ir para a mensagem (7.8): a que espera a lista para ir ao meio dela e a destacada.
    pub(crate) salto: salto::Salto,
    /// As menções do campo (7.11): as escolhidas que estão no texto e a última lista do "@".
    pub(crate) mencoes: mencoes::MencoesDoCampo,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmChat {
    /// O avatar: no grupo, o "Dados do grupo" (2.14); na direta, o perfil da pessoa (8.8).
    pub fn pnlAvatar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let Some(tela) = &self.data.tela else {
            return Ok(());
        };
        if !tela.vm.grupo() {
            return crate::telas::perfil_usuario::ligacao::abrir_da_direta(ui, tela.vm.conversa_id())
                .map_err(|erro| erro.to_string());
        }
        // Na janela separada (9.6), o painel do grupo (que é da principal) não abre.
        if ligacao::separado(ui, self.form.id) {
            return Ok(());
        }
        ligacao::abrir_o_grupo(ui, &tela.vm).map_err(|erro| erro.to_string())
    }

    /// O clique num *link* da bolha de outra pessoa (3.16): só `http`/`https` abrem, no
    /// navegador.
    pub fn mdTextoOutro_link(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        ligacao::abrir_o_link(ui, args);
    }

    /// O clique num *link* da bolha da própria mensagem (3.16): o mesmo da de outra pessoa.
    pub fn mdTextoPropria_link(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        ligacao::abrir_o_link(ui, args);
    }

    /// O clique num *link* do conteúdo de uma postagem (3.18): o mesmo das bolhas.
    pub fn mdTextoPostagem_link(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        ligacao::abrir_o_link(ui, args);
    }

    /// O clique num *link* de uma resposta de postagem (3.18): o mesmo das bolhas. As cópias da
    /// linha de resposta levam o handler pelo nome.
    pub fn mdTextoResposta_link(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        ligacao::abrir_o_link(ui, args);
    }

    /// O clique numa faixa de um bloco de código da bolha (IR-86, MSG-15 e MSG-26): o "Expandir
    /// código", o "Recolher código", o "Visualizar" e o "Código". O form guarda, e a linha é
    /// medida de novo.
    pub fn mdTexto_code_toggle(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Text(aviso) = args {
            let mensagens = &self.data.mensagens;
            ligacao::bloco_alternado(
                ui,
                self.form.id,
                sender,
                aviso,
                |indice| mensagens.get(indice).map(|m| m.id),
                &mut self.data.blocos,
            );
        }
    }

    /// O × da faixa "Respondendo à postagem de …" (3.18): a próxima mensagem volta ao fluxo.
    pub fn btnNaoResponderPostagem_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.nao_responder_postagem();
        }
    }

    /// O × "Não postar" da faixa da postagem nova (7.20): a próxima mensagem volta a ser comum, e o
    /// foco volta ao campo.
    pub fn btnNaoPostar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.nao_postar();
        }
        ui.set_focus(self.memMensagem.id);
    }

    /// O "Título (opcional)" da postagem nova mudou (7.20): o ViewModel o guarda (a gravação e a
    /// foto da câmera também postam).
    pub fn edtTituloPostagem_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.titulo_da_postagem(&self.edtTituloPostagem.text(ui));
        }
    }

    /// O × "Cancelar resposta" da faixa da citação (7.4): a próxima mensagem vai sem ela, e o
    /// foco volta ao campo.
    pub fn btnCancelarResposta_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.nao_responder();
        }
        ui.set_focus(self.memMensagem.id);
    }

    /// "Participantes e anexos" (só no grupo): o mesmo painel do avatar.
    pub fn btnParticipantes_click(
        &mut self,
        ui: &mut Ui,
        _sender: ComponentId,
        _args: &EventArgs,
    ) -> Result<(), String> {
        let Some(tela) = &self.data.tela else {
            return Ok(());
        };
        ligacao::abrir_o_grupo(ui, &tela.vm).map_err(|erro| erro.to_string())
    }

    /// A linha do título mudou de largura (a janela, o painel do grupo): o título vai até onde
    /// cabe, com a pílula "Bot" logo depois.
    pub fn lytLinhaTitulo_resize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmChat::components_of(ui, self.form.id) {
            ligacao::ajustar_o_titulo(ui, &c);
        }
    }

    /// A lista pôs a mensagem `i` à vista (ou a reaproveitou para ela, ou mede a bolha dela).
    pub fn lstMensagens_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let Some(c) = FrmChat::components_of(ui, self.form.id) else {
            return;
        };
        let conta = (self.data.eu, self.data.grupo);
        let estado = ligacao::EstadoDasLinhas {
            reveladas: &self.data.reveladas,
            ultimas: self.data.ultimas.antes_de(),
            postagens: &self.data.postagens,
        };
        ligacao::preencher_a_linha(ui, &c, indice, &self.data.mensagens, conta, estado);
        // O aberto e o "Código" dos blocos de código da bolha (IR-86), também na cópia que mede.
        let mensagem_id = self.data.mensagens.get(indice).map(|m| m.id);
        ligacao::preencher_os_blocos(ui, &c, indice, mensagem_id, &self.data.blocos);
        // O destaque do "Ir para a mensagem" e o cursor dos níveis da citação (7.8).
        salto::preencher(ui, &c, indice, self);
        // O fundo das selecionadas para pôr na pasta (7.27), por cima do destaque.
        selecao::preencher(ui, &c, indice, self);
        // A barra do envio, embaixo da minha com anexos (4.2).
        let fracao = self
            .data
            .mensagens
            .get(indice)
            .and_then(|m| self.data.progresso.get(&m.id))
            .copied();
        ligacao::preencher_o_envio(ui, &c, indice, fracao);
        // A postagem com o "Ver todas" aberto (3.18): as respostas dela, se o resumo mudou desde
        // a última busca (o ViewModel não pede a mesma de novo).
        if let (Some(tela), Some(m)) = (&self.data.tela, self.data.mensagens.get(indice))
            && self.data.postagens.abertas.contains(&m.id)
        {
            tela.vm.buscar_as_respostas(m);
        }
        // A linha entrou à vista (abrindo, rolando pela roda, pela barra ou pelo teclado): o que
        // aparece pode ser visto (3.10), e os botões de rolagem acompanham (3.15).
        ligacao::agendar_a_olhada(ui, self.form.id);
    }

    /// A roda sobre a lista (3.10): depois de rolar, o que ficou à mostra pode ser visto, e os
    /// botões de rolagem acompanham (3.15). A `VirtualList` não avisa a rolagem (IR-38).
    pub fn lstMensagens_wheel(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::agendar_a_olhada(ui, self.form.id);
        // A rolagem fecha o menu da mensagem (7.2; W `onScrollContainer`).
        if let Some(c) = FrmChat::components_of(ui, self.form.id) {
            if acoes::algum_aberto(ui, &c) {
                acoes::fechar_sem_acao(ui, &c);
            }
            // A dica de quem reagiu (7.3) e o cartão da menção (7.11) saem: o que estava sob o
            // mouse foi junto com a rolagem.
            reacoes::esconder_a_dica(ui, &c);
            mencoes::esconder_o_cartao(ui, &c);
            // E o detalhe do status (7.23).
            crate::telas::chat::detalhe_do_status::fechar(ui, &c);
        }
    }

    /// A lista chegou perto do topo: as mensagens anteriores.
    pub fn lstMensagens_load_previous(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.carregar_anteriores();
        }
    }

    /// A lista mudou de tamanho (a janela, o painel do grupo, o primeiro layout). Com outra
    /// largura, as linhas são preenchidas de novo: a largura da bolha vem do `on_bind`, e a lista
    /// só mede de novo, sem chamá-lo. O primeiro item à vista fica no mesmo pixel.
    ///
    /// O `refresh` vai para depois deste handler: com ele rodando, o form está ocupado, e os
    /// `on_bind` das linhas esperariam a medida delas passar. A lista mediria o conteúdo antigo
    /// na largura nova e guardaria essa medida, e as linhas ficavam mais altas (ou mais baixas)
    /// que as bolhas.
    pub fn lstMensagens_resize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(c) = FrmChat::components_of(ui, self.form.id) else {
            return;
        };
        let lista = c.lstMensagens.id;
        // Mais alta (o campo encolheu, a janela cresceu), a lista mostra mais (3.10) e fica mais
        // perto do fim (3.15).
        ligacao::agendar_a_olhada(ui, self.form.id);
        let largura = aylis::controls::VirtualList::item_extent(ui, lista);
        if (largura - self.data.largura_das_linhas).abs() < 0.5 {
            return;
        }
        self.data.largura_das_linhas = largura;
        ui.poster().post(move |ui| {
            if ui.contains(lista) {
                aylis::controls::VirtualList::refresh(ui, lista);
            }
        });
    }

    /// O "Tentar de novo" da pílula: as anteriores que não vieram.
    pub fn btnAnteriores_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.carregar_anteriores();
        }
    }

    /// "Ir para o final" (3.15, MSG-05): a lista vai ao fim.
    pub fn btnIrAoFinal_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::ir_ao_fim(ui, self.form.id);
    }

    /// "Há novas mensagens" (3.15, MSG-05): a lista vai ao fim, e o aviso sai.
    pub fn btnNovasMensagens_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.data.ha_novas = false;
        ligacao::ir_ao_fim(ui, self.form.id);
    }

    /// O texto do campo mudou: o botão de enviar aparece ou some (3.9), os outros sabem que
    /// estou digitando (3.17; o campo que esvazia não avisa), a menção apagada sai (7.11), e o
    /// rascunho acompanha (7.18). Antes de tudo, o atalho fechado por um espaço vira emoji (7.29).
    pub fn memMensagem_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmChat::components_of(ui, self.form.id) {
            atalhos::trocar_no_campo(ui, &c);
            ligacao::campo_mudou(ui, &c, !self.data.anexos.is_empty());
            let texto = c.memMensagem.text(ui);
            mencoes::campo_mudou(ui, self, &texto);
            rascunho::acompanhar(ui, self);
            // A sugestão da IA (7.30): a de antes sai, e a espera recomeça.
            sugestao::campo_mudou(ui, self.form.id);
            if let Some(tela) = &self.data.tela {
                tela.vm.ao_digitar(&texto);
            }
        }
    }

    /// O Enter (ou o Ctrl+Enter) no campo: a mensagem vai (3.9). O Shift+Enter quebra a linha.
    pub fn memMensagem_submit(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Text(texto) = args {
            ligacao::enviar(ui, self.form.id, texto.clone());
        }
    }

    /// O botão de enviar, dentro do campo, à direita.
    pub fn btnEnviar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmChat::components_of(ui, self.form.id) {
            let texto = c.memMensagem.text(ui);
            ligacao::enviar(ui, self.form.id, texto);
        }
    }

    /// "Agendar mensagem" (7.24, FC-514, ENV-13): a janela com a data e a hora (amanhã às 08:00).
    pub fn btnAgendar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let Some(c) = FrmChat::components_of(ui, self.form.id) else {
            return Ok(());
        };
        crate::telas::chat::agendadas::abrir_o_agendar(ui, &c).map_err(|erro| erro.to_string())
    }

    /// O relógio com o número (7.24, ENV-14): a janela "Mensagens agendadas", com o "Cancelar".
    pub fn btnAgendadas_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let Some(c) = FrmChat::components_of(ui, self.form.id) else {
            return Ok(());
        };
        crate::telas::chat::agendadas::abrir_as_agendadas(ui, &c).map_err(|erro| erro.to_string())
    }

    /// "Pastas de mensagens" (só na direta; 3.21): abre ou fecha o painel das pastas à direita.
    pub fn btnPastas_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let Some(tela) = &self.data.tela else {
            return Ok(());
        };
        ligacao::alternar_as_pastas(ui, &tela.vm).map_err(|erro| erro.to_string())
    }

    /// "Resumir conversa" (só com a IA do servidor; 7.21): abre a janela do resumo, com o último
    /// desta conversa.
    pub fn btnResumirConversa_click(
        &mut self,
        ui: &mut Ui,
        _sender: ComponentId,
        _args: &EventArgs,
    ) -> Result<(), String> {
        // A conversa deste chat (o da principal ou o de uma janela separada, 9.6).
        let (Some(nucleo), Some(conversa_id)) = (
            crate::telas::nucleo(ui),
            self.data.tela.as_ref().map(|tela| tela.vm.conversa_id()),
        ) else {
            return Ok(());
        };
        crate::telas::chat::resumo::abrir(ui, &nucleo, conversa_id)
            .map(drop)
            .map_err(|erro| erro.to_string())
    }

    /// O clique na faixa da sugestão da IA (7.30) a aceita, como o Tab.
    pub fn pnlSugestaoIa_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster().post(move |ui| {
            sugestao::aceitar(ui, form);
        });
    }

    /// "Pesquisar na conversa" (8.6, PES-01): abre ou fecha a barra da pesquisa embaixo do
    /// cabeçalho. Depois do clique: o botão marca pelo estado da barra, não pelo próprio clique.
    pub fn btnPesquisar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let chat = self.form.id;
        ui.poster()
            .post(move |ui| crate::telas::chat::pesquisa::alternar(ui, chat));
    }

    /// Os arquivos escolhidos no diálogo (4.3, FC-401): entram na faixa acima do campo, na ordem.
    /// O Aylis junta os caminhos com `;` (IR-50): o ViewModel os separa, fora da tela.
    pub fn dlgAnexos_select(&mut self, _ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let (EventArgs::Text(juntos), Some(tela)) = (args, &self.data.tela) {
            tela.vm.anexar_do_dialogo(juntos.clone());
        }
    }

    /// A faixa pôs o arquivo `i` à vista (4.3): a miniatura (ou o ícone), o nome, o tamanho e o
    /// "Remover".
    pub fn lstAnexosDoCampo_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let (Ok(indice), Some(c)) = (usize::try_from(*indice), FrmChat::components_of(ui, self.form.id)) else {
            return;
        };
        if let Some(anexo) = self.data.anexos.get(indice) {
            ligacao::preencher_o_anexo(ui, &c, indice, anexo);
        }
    }

    /// "Anexar" (4.3, FC-401, ANX-01; o "+" da 4.24 e da 7.20): o menu com "Arquivo", "Câmera" e
    /// "Postagem" (os que valem) ou, só com o "Arquivo", direto o diálogo do sistema, com vários
    /// arquivos de uma vez.
    pub fn btnAnexar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(estado) = self.data.tela.as_ref().map(|tela| tela.vm.estado().borrow().clone()) else {
            return;
        };
        if let Some(c) = FrmChat::components_of(ui, self.form.id) {
            ligacao::abrir_o_mais(ui, &c, &estado);
        }
    }

    /// "+" › "Arquivo" (4.3): o diálogo do sistema.
    pub fn mniArquivo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        aylis::controls::OpenDialog::execute(ui, self.dlgAnexos.id);
    }

    /// O Ctrl+V e o Shift+Insert no campo (4.15, FC-412): os arquivos, o texto e a imagem da área
    /// de transferência, na ordem do web (`telas::chat::colar`). Sem a área do sistema, o Ctrl+V
    /// fica com o campo, e o Shift+Insert vira o Ctrl+V dele.
    ///
    /// O Esc com a faixa da citação (7.4; K `onKeyEvent` do campo): a resposta é cancelada. Sem a
    /// faixa, ou com a lista do "@" aberta (7.11: o Esc fecha a lista), o Esc fica com o campo.
    pub fn memMensagem_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        // O Esc com mensagens selecionadas (7.27; W `aoTeclarSelecao`): a seleção sai primeiro.
        if tecla.key == Key::Escape
            && tecla.modifiers == Modifiers::default()
            && !mencoes::lista_aberta(ui, self.memMensagem.id)
            && selecao::limpar(ui, self.form.id)
        {
            ui.reply("handled", true);
            return;
        }
        // O Tab com a sugestão da IA à mostra a aceita (7.30, como o web no computador); sem
        // ela, o Tab fica com o campo.
        if tecla.key == Key::Tab && tecla.modifiers == Modifiers::default() && sugestao::tab(ui, self.form.id) {
            ui.reply("handled", true);
            return;
        }
        if tecla.key == Key::Escape
            && tecla.modifiers == Modifiers::default()
            && self.pnlRespondendoMensagem.visible(ui)
            && !mencoes::lista_aberta(ui, self.memMensagem.id)
        {
            ui.reply("handled", true);
            if let Some(tela) = &self.data.tela {
                tela.vm.nao_responder();
            }
            return;
        }
        if !colar::e_o_colar(tecla) {
            return;
        }
        if colar::colar(ui, self.form.id) {
            ui.reply("handled", true);
        } else if tecla.key == Key::Insert {
            ui.reply("handled", true);
            let form = self.form.id;
            ui.poster().post(move |ui| colar::teclar_no_campo(ui, form, 'v'));
        }
    }

    /// O menu do campo (o clique direito): o que vale agora fica habilitado.
    pub fn pmnCampo_popup(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let (selecionado, com_texto) = ui
            .get::<aylis::controls::Memo>(self.memMensagem.id)
            .map_or((false, false), |m| (m.sel_length() > 0, !m.text.is_empty()));
        self.mniRecortar.set_enabled(ui, selecionado);
        self.mniCopiar.set_enabled(ui, selecionado);
        let tem_o_que_colar = colar::tem_o_que_colar(ui);
        self.mniColar.set_enabled(ui, tem_o_que_colar);
        self.mniSelecionarTudo.set_enabled(ui, com_texto);
    }

    /// "Recortar" do menu do campo: o Ctrl+X, depois do clique ([`teclar_depois`]).
    pub fn mniRecortar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        teclar_depois(ui, self.form.id, 'x');
    }

    /// "Copiar": o Ctrl+C.
    pub fn mniCopiar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        teclar_depois(ui, self.form.id, 'c');
    }

    /// "Colar": o Ctrl+V (o mesmo colar do teclado).
    pub fn mniColar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        teclar_depois(ui, self.form.id, 'v');
    }

    /// "Selecionar tudo": o Ctrl+A.
    pub fn mniSelecionarTudo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        teclar_depois(ui, self.form.id, 'a');
    }

    /// "+" › "Figurinha" (7.13, FC-509): o seletor, com as 55 do Noto; a escolhida vai na hora.
    pub fn mniFigurinha_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if !figurinhas::pode_mandar(ui) {
            return;
        }
        let (chat, foco) = (self.form.id, Some(self.memMensagem.id));
        let poster = ui.poster();
        // Depois do clique: o menu fecha, e a janela modal abre fora do handler do form.
        poster.post(move |ui| {
            if ui.contains(chat)
                && let Err(erro) = figurinhas::abrir(ui, chat, foco)
            {
                tracing::warn!(%erro, "o seletor de figurinhas não abriu");
            }
        });
    }

    /// "+" › "Câmera" (4.24, FC-426): a câmera abre e liga (a ação explícita).
    pub fn mniCamera_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            ligacao::abrir_a_camera(ui, &tela.vm);
        }
    }

    /// "+" › "Postagem" (7.20, FC-522, ENV-26; só no grupo): a próxima mensagem vira uma postagem,
    /// com a faixa e o título acima do campo, e o foco vai ao campo.
    pub fn mniPostagem_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            postagem::postar(ui, &tela.vm, self.memMensagem.id);
        }
    }

    /// "+" › "Confirmar leitura" (7.19, FC-521, ENV-24; com a permissão `confirmacao`): a próxima
    /// mensagem pede a confirmação; no grupo, o "Quem precisa confirmar" abre antes.
    pub fn mniConfirmarLeitura_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            crate::telas::chat::confirmacao::pelo_mais(ui, &tela.vm, self.form.id, self.memMensagem.id);
        }
    }

    /// O × "Não pedir confirmação" da faixa da confirmação (7.19): a próxima mensagem vai sem o
    /// pedido, e o foco volta ao campo.
    pub fn btnNaoConfirmar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.nao_pedir_confirmacao();
        }
        ui.set_focus(self.memMensagem.id);
    }

    /// O "Escolher" da faixa da confirmação (7.19; só no grupo): o "Quem precisa confirmar" com a
    /// escolha de agora.
    pub fn btnEscolherConfirmacao_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            crate::telas::chat::confirmacao::escolher_para_a_proxima(ui, &tela.vm, self.form.id, self.memMensagem.id);
        }
    }

    /// "Gravar áudio" pelo teclado (4.9): a gravação começa já travada, com a barra. O clique do
    /// mouse não faz nada aqui (o apertar e o soltar cuidam).
    pub fn btnGravar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        barra_de_gravacao::clicou(ui, self.form.id);
    }

    /// Apertou o "Gravar áudio" (4.9): a gravação começa.
    pub fn btnGravar_pointer_down(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        barra_de_gravacao::apertou(ui, self.form.id, sender, args);
    }

    /// O ponteiro andou com o "Gravar áudio" apertado (4.9): fora dele, a barra trava.
    pub fn btnGravar_pointer_move(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        barra_de_gravacao::moveu(ui, self.form.id, args);
    }

    /// Soltou o "Gravar áudio" (4.9): a regra dos 300 ms (segurou, envia; o clique curto trava).
    pub fn btnGravar_pointer_up(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        barra_de_gravacao::soltou(ui, self.form.id);
    }

    /// O que o `EventInterceptor` viu nas peças da lista de mensagens (7.2): o botão do mouse que
    /// apertou, andou e soltou (o retângulo da seleção, 7.27; o direito abre o menu da mensagem) e
    /// o mouse que entrou ou saiu de uma peça (o botão de ações vai para a linha sob ele). Só
    /// olha: o evento segue para o handler dele. Ele vê o app inteiro (o de escopo `form` não vê
    /// as linhas da lista: IR-72), e o resto fica de fora.
    pub fn itcMensagens_intercept(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Intercept(visto) = args else {
            return;
        };
        let Some(peca) = visto.sender else {
            return;
        };
        // O detalhe do status no ✓ (7.23): também o mouse no painel, e fora da lista com ele aberto.
        crate::telas::chat::detalhe_do_status::viu(ui, self, peca, visto.event.as_str(), &visto.args);
        if !acoes::na_lista(ui, self.form.id, peca) {
            return;
        }
        match (visto.event.as_str(), &visto.args) {
            // O retângulo da seleção (7.27): começa no vazio ao lado das bolhas e cresce com o
            // mouse preso na peça apertada.
            ("on_pointer_down", EventArgs::Pointer(evento)) => {
                selecao::apertou_o_botao(ui, self, peca, evento);
            }
            ("on_pointer_move", EventArgs::Pointer(evento)) => {
                selecao::moveu_o_mouse(ui, self, peca, evento);
            }
            ("on_pointer_up", EventArgs::Pointer(evento)) => {
                acoes::soltou_o_botao(ui, self, peca, evento);
                // O Ctrl + clique soma ou tira a mensagem da seleção (7.27).
                selecao::soltou_o_botao(ui, self, peca, evento);
            }
            ("on_pointer_enter" | "on_pointer_leave", _) => {
                if visto.event == "on_pointer_enter" {
                    // O texto selecionado na linha, antes de o clique no botão de ações tirar o
                    // foco dele (7.10).
                    acoes::entrou_no_botao(ui, self.form.id, peca);
                }
                acoes::agendar_o_botao(ui, self.form.id);
                reacoes::agendar_a_dica(ui, self.form.id);
            }
            _ => {}
        }
    }

    /// O botão de ações (a seta) de uma linha (7.2): abre o menu da mensagem dela, ou fecha.
    pub fn btnAcoesMensagem_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        acoes::clicou_no_botao(ui, self, sender);
    }

    /// Uma linha da dica de quem reagiu (7.3): a foto, o nome e a hora.
    pub fn lstQuemReagiu_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let (Ok(indice), Some(c)) = (usize::try_from(*indice), FrmChat::components_of(ui, self.form.id)) else {
            return;
        };
        reacoes::preencher_quem_reagiu(ui, &c, indice);
    }

    /// "Chamada de voz" (6.6, FC-705): liga nesta conversa. Depois do clique: o ligar abre a
    /// janela de "chamando".
    pub fn btnChamadaVoz_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.ligar(ui, TipoChamada::Audio);
    }

    /// "Chamada de vídeo" (6.6): o tipo vídeo (até a 6.4, sem a mídia, a câmera nunca abre).
    pub fn btnChamadaVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.ligar(ui, TipoChamada::Video);
    }

    /// "Compartilhar tela" (6.31, CHA-02; W `ChatHeader.vue`): a escolha da tela abre antes, e
    /// a chamada de vídeo começa já com ela.
    pub fn btnChamadaTela_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(tela) = &self.data.tela else {
            return;
        };
        let conversa_id = tela.vm.conversa_id();
        ui.poster()
            .post(move |ui| crate::telas::chamada::ligar_com_tela_na_conversa(ui, conversa_id));
    }

    fn ligar(&mut self, ui: &mut Ui, tipo: TipoChamada) {
        let Some(tela) = &self.data.tela else {
            return;
        };
        let conversa_id = tela.vm.conversa_id();
        ui.poster()
            .post(move |ui| crate::telas::chamada::ligar_na_conversa(ui, conversa_id, tipo));
    }

    /// O clique num nível da citação (7.8): vai até a citada dele (nesta conversa ou na dela).
    pub fn pnlCitacao_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        salto::clicou_na_citacao(ui, self, sender);
    }

    /// O "@" no campo (7.11): o trecho do "@" até o cursor; a lista mostra os contatos que
    /// combinam.
    pub fn memMensagem_suggest(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Text(pedido) = args {
            mencoes::pediu(ui, self, pedido);
        }
    }

    /// O contato escolhido na lista do "@" (7.11), pelo índice: a menção fica no campo.
    pub fn memMensagem_suggestion_pick(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Value(PropValue::Int(indice)) = args {
            mencoes::escolheu(ui, self, *indice);
        }
    }

    /// O clique numa menção da bolha (7.11): a direta com a pessoa.
    pub fn mdTexto_span_click(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Text(endereco) = args {
            mencoes::clicou(ui, self.form.id, endereco);
        }
    }

    /// O mouse sobre o texto de uma bolha (7.11): sobre a menção de um contato, o cartão dele.
    pub fn mdTexto_pointer_move(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Pointer(evento) = args {
            mencoes::mouse_no_texto(ui, self.form.id, sender, evento.position);
        }
    }

    /// O mouse saiu do texto de uma bolha (7.11): o cartão sai.
    pub fn mdTexto_pointer_leave(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        mencoes::esconder_o_cartao_de(ui, self.form.id);
    }

    /// "+" › "Votação" (7.16, FC-517, ENV-22; só no grupo, com a permissão): a janela "Nova
    /// votação", depois do handler (o menu que fecha e o form livre).
    pub fn mniVotacao_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        let Some(tela) = &self.data.tela else {
            return;
        };
        let pode = tela.vm.estado().borrow().pode_criar_votacao;
        let conversa_id = tela.vm.conversa_id();
        let form = self.form.id;
        ui.poster().post(move |ui| {
            let Some(c) = crate::generated::FrmChat::components_of(ui, form) else {
                return;
            };
            if let Err(erro) = crate::telas::chat::nova_votacao::abrir(ui, &c, pode, conversa_id) {
                tracing::warn!("a janela da votação não abriu: {erro}");
            }
        });
    }

    pub fn mniCodigo_click(&mut self, ui: &mut Ui, sender: crate::generated::MenuItem) {
        let _ = (ui, sender);
    }
}

/// O atalho do item do menu do campo, depois do clique: o campo recebe a tecla com o form livre (a
/// tecla passa pelo `memMensagem_key_down` deste form).
fn teclar_depois(ui: &mut Ui, form: ComponentId, letra: char) {
    ui.poster().post(move |ui| colar::teclar_no_campo(ui, form, letra));
}
