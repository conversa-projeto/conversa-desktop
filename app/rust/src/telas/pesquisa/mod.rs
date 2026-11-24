//! A pesquisa em todos os chats (TODO 8.5, FC-801, PES-02; W `components/PesquisaAvancada.vue`, o
//! `buscarEmTodosChats` do `stores/chat.ts` e o `abrirMensagemPesquisa` do `ChatSidebar.vue`; K
//! `feature/pesquisa` `PesquisaViewModel.kt` e `PesquisaTela.kt`): por cima da lista de conversas,
//! aberta pelo botão "Pesquisar em todos os chats" ao lado do "Pesquisar..." (que vira o termo
//! inicial, como o `termoInicial` do web). Quem abre e fecha é o [`ligacao`].
//!
//! - **pesquisar:** o Enter no campo (o `@keyup.enter` do web) manda o `GET /pesquisar` com a
//!   `conversa` 0 ([`conversa_dados::MensagensRepositorio::pesquisar`]); uma pesquisa nova passa
//!   na frente da anterior (a resposta velha não entra). O termo em branco não pesquisa;
//! - **os resultados:** agrupados por conversa, na ordem em que cada uma aparece primeiro, com o
//!   título e a contagem; cada um com quem mandou, o dia e a hora e o trecho com a palavra
//!   destacada (as regras em [`conversa_modelo::pesquisa`]). "Pesquisando...", "Nenhum resultado
//!   encontrado." e a falha (com "Tentar de novo") no painel de estado;
//! - **ir para a mensagem:** o clique (ou o Enter) num resultado fecha a pesquisa e abre a conversa
//!   dele na mensagem, destacada ("Ver na conversa" da 7.8, `telas::chat::salto`), também a de
//!   outra conversa; a que não está na lista da conta (o chat de uma ligação de que saí) não abre;
//! - **o texto é texto:** o trecho vai no `Label` sem marcação (`markup` desligado) e com o
//!   destaque do próprio Aylis: um `<img onerror>` na mensagem aparece como foi escrito (o W1 do
//!   web, que põe o HTML no `v-html`);
//! - **cancelar:** o × (ou o Esc no campo) fecha, limpa o "Pesquisar..." da lista (como o web) e
//!   devolve o foco a ele.

pub mod ligacao;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use conversa_dados::{Estado, Nucleo};
use conversa_modelo::conversa::Conversa;
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::pesquisa::{
    CONTEXTO_DO_TRECHO, ResumoDaPesquisa, agrupar_por_conversa, data_hora_curta, resumo_da_mensagem, termo_da_pesquisa,
    termo_do_destaque, trecho_com_termo,
};
use time::{OffsetDateTime, UtcOffset};
use tokio::sync::watch;

use crate::mensagens;
use crate::telas::login::nome_do_servidor;

/// A altura da linha do título de uma conversa (W `py-1.5` com o `text-xs`).
pub const ALTURA_DO_GRUPO: f64 = 28.0;
/// A altura da linha de um resultado (quem e quando em cima, o trecho embaixo).
pub const ALTURA_DO_RESULTADO: f64 = 52.0;

/// O estado da pesquisa (K `PesquisaUiState`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EstadoDaPesquisa {
    /// O termo da última pesquisa (o destaque nos trechos).
    pub termo: String,
    /// Uma pesquisa no ar ("Pesquisando...").
    pub buscando: bool,
    /// `None` enquanto não pesquisou; vazio, "Nenhum resultado encontrado.". Na ordem do servidor
    /// (a mais antiga primeiro).
    pub resultados: Option<Arc<Vec<Mensagem>>>,
    /// A falha da última pesquisa, no texto para a pessoa.
    pub erro: Option<String>,
}

/// Um resultado, já pronto para a linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoDaPesquisa {
    pub conversa_id: i64,
    pub mensagem_id: i64,
    pub remetente: String,
    /// `dd/mm/aa hh:mm`.
    pub quando: String,
    /// O texto da mensagem numa linha, a partir de perto da palavra achada (sempre texto).
    pub trecho: String,
    /// O que o rótulo do trecho destaca (IR-110: um termo só).
    pub destaque: String,
}

/// Uma linha da lista de resultados: o título de uma conversa ou um resultado dela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinhaDaPesquisa {
    Grupo { titulo: String, quantas: usize },
    Resultado(ResultadoDaPesquisa),
}

/// "Imagem", "Áudio" ou "Arquivo" (W `resumoMensagem`), ou o texto.
pub fn texto_do_resumo(resumo: ResumoDaPesquisa) -> String {
    match resumo {
        ResumoDaPesquisa::Texto(texto) => texto,
        ResumoDaPesquisa::Imagem => aylis::tr("Imagem"),
        ResumoDaPesquisa::Audio => aylis::tr("Áudio"),
        ResumoDaPesquisa::Arquivo => aylis::tr("Arquivo"),
    }
}

/// As linhas da lista: o título de cada conversa (com quantos resultados ela tem) seguido dos
/// resultados dela, na ordem dos grupos.
pub fn linhas_da_pesquisa(
    resultados: &[Mensagem],
    conversas: &[Conversa],
    termo: &str,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset + Copy,
) -> Vec<LinhaDaPesquisa> {
    let mut linhas = Vec::new();
    for grupo in agrupar_por_conversa(resultados, conversas) {
        linhas.push(LinhaDaPesquisa::Grupo {
            titulo: grupo.titulo,
            quantas: grupo.mensagens.len(),
        });
        for mensagem in &grupo.mensagens {
            let texto = texto_do_resumo(resumo_da_mensagem(mensagem));
            let trecho = trecho_com_termo(&texto, termo, CONTEXTO_DO_TRECHO);
            linhas.push(LinhaDaPesquisa::Resultado(ResultadoDaPesquisa {
                conversa_id: grupo.conversa_id,
                mensagem_id: mensagem.id,
                remetente: mensagem.remetente.clone(),
                quando: data_hora_curta(mensagem.inserida, fuso),
                destaque: termo_do_destaque(&trecho, termo),
                trecho,
            }));
        }
    }
    linhas
}

/// O `sizes` da lista: a altura de cada linha, na ordem (`28;52;52`).
pub fn tamanhos_das_linhas(linhas: &[LinhaDaPesquisa]) -> String {
    linhas
        .iter()
        .map(|linha| match linha {
            LinhaDaPesquisa::Grupo { .. } => ALTURA_DO_GRUPO.to_string(),
            LinhaDaPesquisa::Resultado(_) => ALTURA_DO_RESULTADO.to_string(),
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// A pesquisa em todos os chats (K `PesquisaViewModel`).
pub struct PesquisaViewModel {
    nucleo: Nucleo,
    estado: Arc<Estado<EstadoDaPesquisa>>,
    /// Muda a cada pesquisa: a resposta de uma mais velha não entra.
    vez: Arc<AtomicU64>,
}

impl PesquisaViewModel {
    pub fn new(nucleo: Nucleo) -> Self {
        Self {
            nucleo,
            estado: Arc::new(Estado::new(EstadoDaPesquisa::default())),
            vez: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDaPesquisa> {
        self.estado.assinar()
    }

    /// Pesquisa o `termo` (aparado) em todas as conversas da conta. Em branco, nada. Uma pesquisa
    /// nova passa na frente da que estiver no ar.
    pub fn pesquisar(&self, termo: &str) {
        let Some(termo) = termo_da_pesquisa(termo) else {
            return;
        };
        let esta = self.vez.fetch_add(1, Ordering::SeqCst) + 1;
        self.estado.alterar(|e| {
            e.termo = termo.clone();
            e.buscando = true;
            e.erro = None;
        });
        let (nucleo, estado, vez) = (self.nucleo.clone(), Arc::clone(&self.estado), Arc::clone(&self.vez));
        self.nucleo.rt().spawn(async move {
            let resposta = match nucleo.mensagens() {
                Some(repositorio) => repositorio.pesquisar(&termo, 0).await,
                None => Ok(Vec::new()),
            };
            if vez.load(Ordering::SeqCst) != esta {
                return;
            }
            let erro = resposta
                .as_ref()
                .err()
                .map(|erro| mensagens::erro_api(erro, &nome_do_servidor(&nucleo)));
            estado.alterar(|e| {
                e.buscando = false;
                e.erro = erro;
                e.resultados = Some(Arc::new(resposta.unwrap_or_default()));
            });
        });
    }

    /// O "Tentar de novo" da falha: o mesmo termo outra vez.
    pub fn tentar_de_novo(&self) {
        let termo = self.estado.atual().termo;
        self.pesquisar(&termo);
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;
    use conversa_modelo::mensagem::{Conteudo, StatusTranscricao, TipoConteudo};

    fn mensagem(id: i64, conversa_id: i64, texto: &str) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id,
            inserida: datetime!(2026-11-20 15:30 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos: vec![Conteudo {
                id: Some(1),
                ordem: 1,
                tipo: TipoConteudo::Texto,
                conteudo: texto.into(),
                nome: String::new(),
                extensao: String::new(),
                transcricao_status: StatusTranscricao::default(),
                transcricao: String::new(),
                chat_chamada_id: None,
                duracao: None,
                intensidade: None,
            }],
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    #[test]
    fn as_linhas_trazem_o_titulo_com_a_contagem_e_os_resultados_do_grupo() {
        let resultados = [
            mensagem(10, 77, "reunião no chat da ligação"),
            mensagem(11, 42, "<img src=x onerror=alert(1)> reunião"),
            mensagem(12, 77, "outra reunião"),
        ];
        let linhas = linhas_da_pesquisa(&resultados, &[], "reunião", |_| offset!(-3));
        assert_eq!(linhas.len(), 5);
        assert_eq!(
            linhas[0],
            LinhaDaPesquisa::Grupo {
                titulo: "Conversa #77".into(),
                quantas: 2
            }
        );
        let LinhaDaPesquisa::Resultado(primeiro) = &linhas[1] else {
            panic!("o resultado: {:?}", linhas[1]);
        };
        assert_eq!(primeiro.quando, "20/11/26 12:30");
        assert_eq!(primeiro.destaque, "reuniao");
        let LinhaDaPesquisa::Resultado(com_html) = &linhas[4] else {
            panic!("o resultado: {:?}", linhas[4]);
        };
        assert_eq!(com_html.trecho, "…onerror=alert(1)> reunião", "como foi escrito");
        assert_eq!(tamanhos_das_linhas(&linhas), "28;52;52;28;52");
    }
}
