//! Os anexos das conversas (TODO 8.15 e 8.26, FC-809, FC-424, ANX-13; W `components/AnexosPage.vue`
//! e `AnexosLista.vue`; K `feature/chat` `AnexosDaConversaTela.kt` e `AnexosDaConversaViewModel.kt`):
//! uma tela só, o `frmAnexos`, na página da seção Anexos da barra.
//!
//! - **De todas as conversas** (8.26): a seção aberta pela barra pede o `GET /anexos?conversa=0`, e
//!   cada item diz de qual conversa é (a descrição do grupo, ou o nome da direta na lista da conta).
//! - **De uma conversa** (8.15): o "Ver anexos" do painel do grupo abre a mesma seção já escolhida
//!   naquela conversa, com o nome dela em cima e o "×" que volta a todas (o chip do web).
//! - **Filtros** "Todos / Enviados / Recebidos" e "Todos / Imagens / Arquivos / Áudios / Gravações":
//!   cada troca recomeça a lista; as imagens ficam em grade, os outros em lista.
//! - **Páginas** de 60, do mais novo ao mais antigo; a próxima é pedida quando a lista chega perto do
//!   fim (o `on_bind` das últimas linhas), pelo `anexo_id` do último que veio.
//!
//! Quem embute e mostra é o [`ligacao`]; as regras puras ficam no
//! `conversa_modelo::anexos_da_conversa`, e a leitura no `conversa_dados::GaleriaRepositorio`.

pub mod ligacao;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use conversa_dados::{Estado, GaleriaRepositorio, Nucleo};
use conversa_modelo::anexos_da_conversa::{AnexoDaConversa, ConsultaDeAnexos, DirecaoAnexos, FiltroAnexos};
use conversa_modelo::mensagem::TipoConteudo;
use conversa_modelo::permissoes::eh_nome_de_video;
use tokio::sync::watch;

use crate::mensagens;
use crate::telas::chat::midia::TipoDoArquivo;
use crate::telas::login::nome_do_servidor;

/// A altura da linha de um anexo na lista.
pub const ALTURA_DA_LINHA: f32 = 72.0;
/// A folga entre as células da grade (as margens de cada uma, dos dois lados).
pub const FOLGA_DA_GRADE: f32 = 4.0;
/// Quantas linhas antes do fim a lista pede a próxima página.
pub const PERTO_DO_FIM: usize = 8;

/// A leitura da primeira página.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CargaDaGaleria {
    /// A primeira leitura, ou a de um filtro novo.
    #[default]
    Carregando,
    /// O texto para a pessoa e o "Tentar de novo".
    Erro(String),
    Pronta,
}

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDaGaleria {
    pub carga: CargaDaGaleria,
    /// `0`: todas as conversas (8.26); outra: a escolhida (8.15).
    pub conversa: i64,
    pub direcao: DirecaoAnexos,
    pub filtro: FiltroAnexos,
    /// Na ordem do servidor (o mais novo primeiro), página após página.
    pub itens: Vec<AnexoDaConversa>,
    /// O servidor mandou menos que uma página: não há mais o que pedir.
    pub fim: bool,
    /// O `antes` da próxima página.
    pub proximo_antes: i64,
    /// Uma leitura da primeira página em andamento.
    pub lendo: bool,
    /// A próxima página em andamento.
    pub lendo_mais: bool,
    /// A próxima página falhou: a lista fica, e só um filtro novo (ou a volta à seção) pede de novo
    /// (o `p.erro != null` do Kotlin).
    pub falhou_a_proxima: bool,
}

impl EstadoDaGaleria {
    /// A consulta da primeira página (`antes` 0) ou da próxima.
    pub fn consulta(&self, mais: bool) -> ConsultaDeAnexos {
        ConsultaDeAnexos {
            conversa: self.conversa,
            direcao: self.direcao,
            filtro: self.filtro,
            antes: if mais { self.proximo_antes } else { 0 },
        }
    }

    /// A lista pode pedir a próxima página agora.
    pub fn pode_pedir_mais(&self) -> bool {
        self.carga == CargaDaGaleria::Pronta && !self.fim && !self.lendo && !self.lendo_mais && !self.falhou_a_proxima
    }
}

/// O ViewModel da galeria: um por seção aberta (cai com o form, no fim da sessão).
#[derive(Clone)]
pub struct GaleriaViewModel {
    nucleo: Nucleo,
    repositorio: GaleriaRepositorio,
    estado: Arc<Estado<EstadoDaGaleria>>,
    /// A lista de agora: um filtro novo (ou a escolha de outra conversa) muda a geração, e a
    /// resposta de uma leitura mais velha não entra (a resposta velha não mistura as listas).
    geracao: Arc<AtomicU64>,
}

impl GaleriaViewModel {
    pub fn new(nucleo: Nucleo) -> Self {
        let repositorio = GaleriaRepositorio::new(nucleo.api().clone());
        Self {
            nucleo,
            repositorio,
            estado: Arc::new(Estado::new(EstadoDaGaleria::default())),
            geracao: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDaGaleria> {
        self.estado.assinar()
    }

    /// O estado de agora (os testes e a ligação).
    pub fn atual(&self) -> EstadoDaGaleria {
        self.estado.atual()
    }

    /// Lê a primeira página de novo (a seção apareceu, o "Tentar de novo"). A lista de antes fica
    /// até a nova chegar; com uma leitura da primeira página em andamento, não pede outra.
    pub fn carregar(&self) {
        if self.estado.atual().lendo {
            return;
        }
        self.estado.alterar(|e| {
            if matches!(e.carga, CargaDaGaleria::Erro(_)) {
                e.carga = CargaDaGaleria::Carregando;
            }
        });
        self.recomecar_e_ler();
    }

    /// Escolhe a conversa (`0`: todas). A mesma de agora não faz nada; outra recomeça a lista.
    pub fn escolher_conversa(&self, conversa: i64) {
        let conversa = conversa.max(0);
        if self.estado.atual().conversa == conversa {
            return;
        }
        self.limpar(move |e| e.conversa = conversa);
    }

    /// "Todos", "Enviados" ou "Recebidos". A mesma de agora não faz nada.
    pub fn mudar_direcao(&self, direcao: DirecaoAnexos) {
        if self.estado.atual().direcao == direcao {
            return;
        }
        self.limpar(move |e| e.direcao = direcao);
    }

    /// "Todos", "Imagens", "Arquivos", "Áudios" ou "Gravações". O mesmo de agora não faz nada.
    pub fn mudar_filtro(&self, filtro: FiltroAnexos) {
        if self.estado.atual().filtro == filtro {
            return;
        }
        self.limpar(move |e| e.filtro = filtro);
    }

    /// Perto do fim da lista: a próxima página, se houver e se nada estiver carregando.
    pub fn carregar_mais(&self) {
        let atual = self.estado.atual();
        if !atual.pode_pedir_mais() {
            return;
        }
        self.estado.alterar(|e| e.lendo_mais = true);
        let consulta = atual.consulta(true);
        let geracao = self.geracao.load(Ordering::Acquire);
        let (repositorio, estado, mais_nova) = (
            self.repositorio.clone(),
            Arc::clone(&self.estado),
            Arc::clone(&self.geracao),
        );
        self.nucleo.rt().spawn(async move {
            let resposta = repositorio.ler(consulta).await;
            if mais_nova.load(Ordering::Acquire) != geracao {
                return;
            }
            match resposta {
                Ok(pagina) => {
                    tracing::info!(quantos = pagina.itens.len(), "mais anexos chegaram");
                    estado.alterar(move |e| {
                        e.itens.extend(pagina.itens);
                        e.fim = pagina.fim;
                        if pagina.proximo_antes > 0 {
                            e.proximo_antes = pagina.proximo_antes;
                        }
                        e.lendo_mais = false;
                    });
                }
                Err(erro) => {
                    tracing::warn!(%erro, "a próxima página dos anexos não veio");
                    estado.alterar(|e| {
                        e.lendo_mais = false;
                        e.falhou_a_proxima = true;
                    });
                }
            }
        });
    }

    /// Muda o filtro (por `mudar`), tira a lista de antes e lê a primeira página do novo.
    fn limpar(&self, mudar: impl FnOnce(&mut EstadoDaGaleria)) {
        self.estado.alterar(|e| {
            mudar(e);
            e.carga = CargaDaGaleria::Carregando;
            e.itens.clear();
            e.fim = false;
            e.proximo_antes = 0;
        });
        self.recomecar_e_ler();
    }

    /// Uma geração nova e a leitura da primeira página dela.
    fn recomecar_e_ler(&self) {
        let geracao = self.geracao.fetch_add(1, Ordering::AcqRel) + 1;
        self.estado.alterar(|e| {
            e.lendo = true;
            e.lendo_mais = false;
            e.falhou_a_proxima = false;
        });
        let consulta = self.estado.atual().consulta(false);
        let (repositorio, estado, mais_nova) = (
            self.repositorio.clone(),
            Arc::clone(&self.estado),
            Arc::clone(&self.geracao),
        );
        let servidor = nome_do_servidor(&self.nucleo);
        self.nucleo.rt().spawn(async move {
            let resposta = repositorio.ler(consulta).await;
            if mais_nova.load(Ordering::Acquire) != geracao {
                return;
            }
            match resposta {
                Ok(pagina) => {
                    tracing::info!(quantos = pagina.itens.len(), "os anexos chegaram");
                    estado.alterar(move |e| {
                        e.itens = pagina.itens;
                        e.fim = pagina.fim;
                        e.proximo_antes = pagina.proximo_antes;
                        e.carga = CargaDaGaleria::Pronta;
                        e.lendo = false;
                    });
                }
                Err(erro) => {
                    tracing::warn!(%erro, "os anexos não vieram");
                    let texto = mensagens::erro_api(&erro, &servidor);
                    estado.alterar(move |e| {
                        e.carga = CargaDaGaleria::Erro(texto);
                        e.lendo = false;
                    });
                }
            }
        });
    }
}

/// O tipo do arquivo de um anexo tipo 3 (o "Abrir" e o ícone, como a linha do arquivo no chat).
pub fn tipo_do_arquivo(anexo: &AnexoDaConversa) -> TipoDoArquivo {
    let extensao = anexo.extensao_do_arquivo();
    match extensao.as_str() {
        "pdf" => TipoDoArquivo::Pdf,
        "html" | "htm" => TipoDoArquivo::Html,
        "docx" | "xlsx" | "pptx" => TipoDoArquivo::Office,
        _ if eh_nome_de_video(&format!("x.{extensao}")) => TipoDoArquivo::Video,
        _ => TipoDoArquivo::Outro,
    }
}

/// O que o clique no item faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AoAbrir {
    /// A imagem no visualizador, com as imagens da lista à volta (W `abrirImagem`).
    Imagem,
    /// O PDF, o HTML e os do Office, como o "Abrir" da linha do arquivo no chat (4.18, 4.21, 4.25).
    Arquivo(TipoDoArquivo),
    /// O vídeo e o áudio tocam na bolha deles: a conversa abre na mensagem (o "Abrir mensagem").
    NaMensagem,
    /// O resto, o "Baixar" (o web abre a URL, e o navegador baixa).
    Baixar,
}

/// O que o clique no `anexo` faz.
pub fn ao_abrir(anexo: &AnexoDaConversa) -> AoAbrir {
    match anexo.tipo {
        TipoConteudo::Imagem => AoAbrir::Imagem,
        TipoConteudo::Arquivo => match tipo_do_arquivo(anexo) {
            tipo @ (TipoDoArquivo::Pdf | TipoDoArquivo::Html | TipoDoArquivo::Office) => AoAbrir::Arquivo(tipo),
            TipoDoArquivo::Video => AoAbrir::NaMensagem,
            TipoDoArquivo::Outro => AoAbrir::Baixar,
        },
        TipoConteudo::Audio | TipoConteudo::GravacaoAudio => AoAbrir::NaMensagem,
        _ => AoAbrir::Baixar,
    }
}

/// O ícone do item na lista (a imagem mostra a miniatura por cima dele quando chega).
pub fn icone_do_anexo(anexo: &AnexoDaConversa) -> &'static str {
    match anexo.tipo {
        TipoConteudo::Imagem => "material:image",
        TipoConteudo::Audio | TipoConteudo::GravacaoAudio => "material:audio_file",
        _ => crate::telas::arquivos::icone_do_arquivo(tipo_do_arquivo(anexo)),
    }
}

/// O nome do item na tela: o que veio, ou "Sem nome" (o do web).
pub fn texto_do_nome(anexo: &AnexoDaConversa) -> String {
    let nome = anexo.nome.trim();
    if nome.is_empty() {
        aylis::tr("Sem nome")
    } else {
        nome.to_owned()
    }
}

/// O nome do arquivo para o "Baixar" e o "Abrir" (o sanitizado é feito por quem grava): o que veio,
/// ou "Arquivo" com a extensão.
pub fn nome_para_baixar(anexo: &AnexoDaConversa) -> String {
    let nome = anexo.nome.trim();
    if !nome.is_empty() {
        return nome.to_owned();
    }
    let extensao = anexo.extensao_do_arquivo();
    if extensao.is_empty() {
        aylis::tr("Arquivo")
    } else {
        format!("{}.{extensao}", aylis::tr("Arquivo"))
    }
}

/// O texto da lista vazia (o do web).
pub fn texto_do_vazio() -> String {
    aylis::tr("Nenhum anexo encontrado")
}

/// O nome da conversa escolhida no chip: o título dela na lista, ou "Conversa #N" (o
/// `tituloConversa` do web).
pub fn titulo_da_conversa(conversa: i64, titulo_na_lista: Option<&str>) -> String {
    titulo_na_lista
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map_or_else(|| aylis::tr_with("Conversa #{0}", &[&conversa]), str::to_owned)
}

#[cfg(test)]
mod testes {
    use conversa_modelo::caminho_de_anexo::IdentificadorDeAnexo;

    use super::*;

    const ID: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn anexo(tipo: TipoConteudo, nome: &str) -> AnexoDaConversa {
        AnexoDaConversa {
            anexo_id: 1,
            identificador: IdentificadorDeAnexo::validar(ID).expect("válido"),
            nome: nome.into(),
            extensao: String::new(),
            tamanho: 10,
            criado_em: None,
            tipo,
            mensagem_id: 10,
            conversa_id: 3,
            conversa_descricao: None,
            autor_id: 8,
            autor_nome: "Ana".into(),
        }
    }

    #[test]
    fn o_clique_abre_cada_tipo_do_jeito_do_chat() {
        assert_eq!(ao_abrir(&anexo(TipoConteudo::Imagem, "foto.jpg")), AoAbrir::Imagem);
        assert_eq!(
            ao_abrir(&anexo(TipoConteudo::Arquivo, "nota.pdf")),
            AoAbrir::Arquivo(TipoDoArquivo::Pdf)
        );
        assert_eq!(
            ao_abrir(&anexo(TipoConteudo::Arquivo, "planilha.XLSX")),
            AoAbrir::Arquivo(TipoDoArquivo::Office)
        );
        assert_eq!(
            ao_abrir(&anexo(TipoConteudo::Arquivo, "pagina.htm")),
            AoAbrir::Arquivo(TipoDoArquivo::Html)
        );
        assert_eq!(
            ao_abrir(&anexo(TipoConteudo::Arquivo, "festa.mp4")),
            AoAbrir::NaMensagem
        );
        assert_eq!(ao_abrir(&anexo(TipoConteudo::GravacaoAudio, "")), AoAbrir::NaMensagem);
        assert_eq!(ao_abrir(&anexo(TipoConteudo::Arquivo, "dados.zip")), AoAbrir::Baixar);
    }

    #[test]
    fn os_textos_do_item() {
        assert_eq!(texto_do_nome(&anexo(TipoConteudo::Arquivo, "  ")), "Sem nome");
        assert_eq!(texto_do_nome(&anexo(TipoConteudo::Arquivo, "a.pdf")), "a.pdf");
        let mut sem_nome = anexo(TipoConteudo::Arquivo, "");
        assert_eq!(nome_para_baixar(&sem_nome), "Arquivo");
        sem_nome.extensao = "pdf".into();
        assert_eq!(nome_para_baixar(&sem_nome), "Arquivo.pdf");
        assert_eq!(icone_do_anexo(&anexo(TipoConteudo::Imagem, "")), "material:image");
        assert_eq!(icone_do_anexo(&anexo(TipoConteudo::Audio, "")), "material:audio_file");
        assert_eq!(
            icone_do_anexo(&anexo(TipoConteudo::Arquivo, "a.pdf")),
            "material:picture_as_pdf"
        );
        assert_eq!(texto_do_vazio(), "Nenhum anexo encontrado");
        assert_eq!(titulo_da_conversa(44, Some(" Projeto ")), "Projeto");
        assert_eq!(titulo_da_conversa(44, None), "Conversa #44");
    }

    #[test]
    fn so_pede_mais_com_a_lista_pronta_e_nada_em_andamento() {
        let pronta = EstadoDaGaleria {
            carga: CargaDaGaleria::Pronta,
            proximo_antes: 141,
            ..EstadoDaGaleria::default()
        };
        assert!(pronta.pode_pedir_mais());
        assert_eq!(pronta.consulta(true).antes, 141);
        assert_eq!(pronta.consulta(false).antes, 0);
        for outro in [
            EstadoDaGaleria {
                fim: true,
                ..pronta.clone()
            },
            EstadoDaGaleria {
                lendo_mais: true,
                ..pronta.clone()
            },
            EstadoDaGaleria {
                lendo: true,
                ..pronta.clone()
            },
            EstadoDaGaleria {
                falhou_a_proxima: true,
                ..pronta.clone()
            },
            EstadoDaGaleria {
                carga: CargaDaGaleria::Carregando,
                ..pronta.clone()
            },
        ] {
            assert!(!outro.pode_pedir_mais(), "{outro:?}");
        }
    }
}
