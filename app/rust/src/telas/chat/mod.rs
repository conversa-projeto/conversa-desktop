//! A conversa aberta (TODO 3.2, FC-300, CON-09; ≈ K `feature/chat` `ChatTela.kt` e
//! `ChatViewModel.kt`; W `components/ChatHeader.vue`): o form ao lado da lista, com o cabeçalho e
//! as mensagens (3.3). O campo de mensagem chega na 3.9.
//!
//! O cabeçalho (como o web):
//! - **o avatar** com a inicial (ou o emoji do grupo) e, na direta, a bolinha do outro (2.15). O
//!   clique no do grupo abre o "Dados do grupo" (2.14). Na direta, o web abre o perfil da pessoa,
//!   que chega com ele (Etapa 8);
//! - **o título** (`descricao`, `nome` ou "Conversa #id") e, na direta com um bot, a pílula "Bot"
//!   com "Responde com a IA" (2.27);
//! - **o subtítulo**, nesta ordem: quem digita ou grava áudio (gravar vence, como no web; os WS 4
//!   e 5 da presença, 3.17, com o nome do contato ou do participante: [`atividade_na_conversa`]);
//!   no grupo, os nomes dos participantes (o `GET /conversa/usuarios`, de novo a cada WS 40 do
//!   grupo); na direta, a presença do outro (2.21: "nesta conversa", "ativo agora", "ausente" ou
//!   "visto por último ...");
//! - **os botões**: "Chamada de voz" e "Chamada de vídeo", cada um com a sua permissão (2.20) e
//!   nunca na direta com bot (2.27), ligados na Etapa 6; "Participantes e anexos" no grupo (o mesmo
//!   painel do avatar); "Pesquisar na conversa" (FC-505), ligado na Etapa 7.
//!
//! Abrir a conversa a marca como a aberta no núcleo (a minha presença manda o `conversa_id` no WS
//! 63 enquanto a janela está à mostra) e pede quem está com ela aberta (`GET /conversa/presentes`);
//! fechar desmarca.
//!
//! Digitar no campo avisa os outros (3.17, ENV-15; `ChatViewModel::ao_digitar`): o
//! `POST /conversa/digitando` no máximo a cada 2,5 s, com o último adiado, não perdido (o
//! `AvisoDeDigitando` do núcleo); a mensagem que vai fecha a janela.
//!
//! Anexar (4.3, FC-401, ANX-01; ≈ K `FilaAnexos` e `adicionarAnexos`; W `inserirArquivos`): o
//! "Anexar" à esquerda do campo abre o diálogo do sistema com vários arquivos de uma vez, e eles
//! entram numa faixa acima do campo, na ordem escolhida, com a miniatura (ou o ícone), o nome, o
//! tamanho e o "Remover". Ficam de fora o tipo sem a permissão, o que passa de 1 GB e o repetido
//! ([`escolher_os_anexos`]). Enviar manda o texto e os arquivos na mesma mensagem, o texto
//! primeiro (o campo simplificado, até a decisão do FC-416).
//!
//! As mensagens (3.3, FC-301, MSG-01; ≈ K `ChatViewModel.carregarAnteriores`; W
//! `components/MessageList.vue`): a lista do banco ([`MensagensDoChat::lista`], na ordem do chat)
//! aparece já ao abrir, e a carga das recentes acrescenta o que faltar. Perto do topo, as
//! anteriores, uma carga de cada vez, até o começo da conversa. A lista vazia mostra "Carregando
//! mensagens" (ou o erro da carga, com "Tentar de novo"); com mensagens, o erro vai para a faixa do
//! chat ([`EventoDoChat::Erro`]).
//!
//! A bolha (3.5, FC-303; ≈ K `feature/chat` `Bolhas.kt`; W `components/MessageContent.vue`): o
//! texto num `Markdown` da IR-03, selecionável, com a quebra da mensagem, as menções como trecho
//! próprio e os *links* (3.16, MSG-11), que abrem no navegador só com `http`/`https`; o texto
//! vai escapado ([`markdown_da_bolha`]) e aparece como foi escrito, nunca como HTML nem
//! formatação (W1). Os conteúdos sem a bolha própria mostram um marcador em itálico. A
//! classificação do web (`conversa_modelo::chat::classificar_mensagem`) escolhe a bolha de cada
//! tipo à medida que elas chegam (a postagem na 3.18, os emojis na 3.20...).
//!
//! A mensagem oculta (3.6, FC-304, MSG-16; ≈ K `BolhaOculta`; W `components/BolhaExcluida.vue`): a
//! bolha tracejada com o ícone e "Mensagem oculta" em itálico. O clique, o Enter e o Espaço com o
//! foco nela revelam o conteúdo original ([`partes_do_conteudo`]), ainda marcado como oculto, e
//! ocultam de novo. Quem oculta em outro lugar troca a bolha daqui pelo WS 3.
//!
//! A bolha de chamada (3.7, FC-305, MSG-13; ≈ K `BolhaChamada`; W `components/BolhaChamada.vue`):
//! o ícone do tipo num círculo da cor da situação, "Chamada de áudio" (ou de vídeo, ou em grupo) e,
//! fora do grupo, o remetente com a duração ou o status; no grupo, uma linha por participante
//! ([`bolha_de_chamada`]). O "Ligar de novo" é da Etapa 6, e o chat da ligação, da 6.29.
//!
//! A linha "Últimas" e a rolagem (3.15, FC-310, MSG-03, MSG-05; W `MessageList.vue` e
//! `useScrollManager.ts`; doc 03 §7.11): ao abrir com não lidas, a linha vai antes da primeira
//! e ela fica no alto da lista; sem não lidas, a lista fica no fim. A mensagem nova de outra pessoa
//! cria a linha, menos com a pessoa olhando perto do fim ([`LinhaUltimas`]). A lista vai até a nova
//! só perto do fim e sem tirar a linha da tela ([`ao_chegar`]); longe, aparece "Há novas
//! mensagens"; mais longe, "Ir para o final".
//!
//! O que mexe nos componentes do form está no [`ligacao`].

pub mod acoes;
// Agendar mensagem e as agendadas que ainda não saíram (7.24): o relógio ao lado do microfone.
pub mod agendadas;
pub mod atalhos;
pub mod audio;
pub mod citacao;
// A janela "Inserir código", a peça de código no campo e o botão "Emoji" do campo (7.29, 7.31).
pub mod codigo_no_campo;
pub mod colar;
pub mod confirmacao;
pub mod copiar;
// O detalhe do status no ✓ da minha mensagem (7.23).
pub mod detalhe_do_status;
pub mod encaminhar;
pub mod enquete;
pub mod figurinhas;
pub mod ligacao;
pub mod marcas;
pub mod mencoes;
pub mod midia;
pub mod miniaturas;
pub mod nova_votacao;
// O campo de mensagem rico: as peças no meio do texto (ENV-21, ENV-28).
pub mod pecas;
// A postagem nova do grupo (7.20): o "+" › "Postagem", a faixa com o título e o envio.
pub mod postagem;

// Responder no privado (7.22): a direta com a mensagem do grupo pendente como encaminhada.
pub mod privado;
// O "Quem precisa confirmar" (7.19, 7.26): a janela do grupo antes do pedido de confirmação.
pub mod quem_precisa_confirmar;
// O rascunho de cada conversa (7.18): volta ao abrir, grava a cada mudança, sai no envio.
pub mod rascunho;
pub mod reacoes;
// O resumo da conversa pela IA (7.21): a janela, as consultas e o botão do cabeçalho.
pub mod resumo;
// Ir para a mensagem (7.8): o clique na citação, o "Ver na conversa" e o `?mensagem=`.
pub mod salto;
// A pesquisa na conversa (8.6): a barra embaixo do cabeçalho e os resultados, que vão pelo salto.
pub mod pesquisa;
// Selecionar mensagens e pôr na pasta (7.27): o "Selecionar", o Ctrl + clique e a barra.
pub mod selecao;
pub mod soltar;
// A sugestão de texto da IA no campo (7.30): a espera, o pedido, a faixa e o Tab.
pub mod sugestao;
pub mod transcricao;
// A gravação de voz (4.9): as regras e o controle, e a barra no form.
pub mod barra_de_gravacao;
pub mod gravacao;
pub mod video;
// A virada do dia com o chat aberto (3.8): o `tmrVirada` refaz os rótulos "Hoje"/"Ontem".
pub mod virada;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use conversa_dados::{
    AnexoLocal, AvisoDeDigitando, EmDia, EnvioMensagens, ErroDaDireta, ErroEnvio, Estado, Eventos, ListaDeMensagens,
    MensagensRepositorio, Nucleo, Observacao, Pagina, ParteDoEnvio, PorConversa, PostagemAMostra, ProgressoDosEnvios,
    RecusaEnvio, RespostasLocais, miniatura_do_anexo,
};
use conversa_modelo::caminho_de_anexo::TAMANHO_MAXIMO_DO_ANEXO;
use conversa_modelo::chamada::TipoChamada;
pub use conversa_modelo::chat::StatusEntrega;
use conversa_modelo::chat::{
    ArranjoDaLinha, TipoExibicao, arranjar_a_linha, classificar_mensagem, formatar_duracao, hora_no_fuso,
    status_entrega,
};
use conversa_modelo::confirmacao::{PedidoDeConfirmacao, lista_de_confirmacao, pode_pedir_confirmacao};
use conversa_modelo::conversa::{Contato, Conversa, MembroConversa, TipoConversa, ids_dos_bots};
use conversa_modelo::encaminhar::{DestinoEncaminhar, conferir_o_encaminhar, conteudos_para_encaminhar};
use conversa_modelo::lista::normalizar_busca;
use conversa_modelo::mensagem::{ChamadaNaMensagem, Mensagem, TipoConteudo};
use conversa_modelo::parece_codigo::cerca_de_codigo;
use conversa_modelo::permissoes::{PermissoesDeUso, anexos_barrados, codigo, codigo_do_anexo};
use conversa_modelo::presenca::{PresencaContato, SubtituloPresenca, subtitulo_presenca};
use conversa_modelo::reacoes::{emoji_aceito, pode_reagir};
use conversa_modelo::texto::{
    SegmentoCodigo, TrechoDeTexto, destino_do_link, resumir_texto, separar_blocos_de_codigo, separar_texto,
};
use conversa_rede::ErroApi;
use conversa_rede::dto::ler_chamada_da_mensagem;
use conversa_rede::tempo_real::EventoSocket;
use time::{OffsetDateTime, UtcOffset};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, mpsc, watch};

use crate::mensagens;
use crate::telas::conversas::Presenca;
use crate::telas::login::nome_do_servidor;
use crate::telas::mudanca_de;

/// Quem digita e quem grava áudio na conversa agora (sem mim), pelo nome ([`atividade_na_conversa`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AtividadeNaConversa {
    pub digitando: Vec<String>,
    pub gravando: Vec<String>,
}

/// O nome de cada um que pode digitar na conversa: o do contato e, de quem não é contato, o do
/// participante (o web só tem o do contato; sem ele, "Usuário #id"). O nome em branco não conta:
/// o contato sem nome não apaga o do participante.
pub fn nomes_de_quem_digita(membros: &[MembroConversa], contatos: &[Contato]) -> HashMap<i64, String> {
    let mut nomes = HashMap::new();
    let com_nome = |nome: &String| !nome.trim().is_empty();
    for membro in membros.iter().filter(|m| com_nome(&m.nome)) {
        nomes.insert(membro.usuario_id, membro.nome.clone());
    }
    for contato in contatos.iter().filter(|c| com_nome(&c.nome)) {
        nomes.insert(contato.id, contato.nome.clone());
    }
    nomes
}

/// Quem digita e quem grava, dos WS 4 e 5 da conversa, pelo nome (W `digitandoNaConversaAtiva`,
/// K `atividadeDaConversa`): o dos `nomes` ([`nomes_de_quem_digita`]) ou "Usuário #id",
/// sem mim. Em ordem de nome (sem diferenciar acentos nem maiúsculas, como os participantes), para
/// ninguém trocar de lugar a cada aviso: o web e o Kotlin seguem a ordem de chegada.
pub fn atividade_na_conversa(
    eu: i64,
    digitando: Option<&HashSet<i64>>,
    gravando: Option<&HashSet<i64>>,
    nomes: &HashMap<i64, String>,
) -> AtividadeNaConversa {
    let pelo_nome = |quem: Option<&HashSet<i64>>| -> Vec<String> {
        let mut lista: Vec<(String, i64)> = quem
            .into_iter()
            .flatten()
            .filter(|id| **id != eu)
            .map(|id| {
                let nome = nomes
                    .get(id)
                    .filter(|nome| !nome.trim().is_empty())
                    .cloned()
                    .unwrap_or_else(|| aylis::tr_with("Usuário #{0}", &[&id.to_string()]));
                (nome, *id)
            })
            .collect();
        lista.sort_by_cached_key(|(nome, id)| (normalizar_busca(nome), *id));
        lista.into_iter().map(|(nome, _)| nome).collect()
    };
    AtividadeNaConversa {
        digitando: pelo_nome(digitando),
        gravando: pelo_nome(gravando),
    }
}

/// A segunda linha do cabeçalho.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SubtituloDoChat {
    #[default]
    Nenhum,
    /// Alguém digita ou grava: os nomes (o grupo os mostra) e se é a gravação (em vermelho).
    Atividade { nomes: Vec<String>, gravando: bool },
    /// O grupo: os nomes dos participantes, na ordem do núcleo (pelo nome, como o Kotlin).
    Membros(Vec<String>),
    /// A direta: a presença do outro (nunca o [`SubtituloPresenca::Nenhum`]: aí é o
    /// [`SubtituloDoChat::Nenhum`]).
    Presenca(SubtituloPresenca),
}

/// O que o cabeçalho mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CabecalhoDoChat {
    pub titulo: String,
    /// O emoji do grupo, no lugar da inicial (CON-15).
    pub emoji: Option<String>,
    /// A foto do avatar (CON-09, CON-15): o identificador validado do `avatar_url` da conversa (na
    /// direta, o do outro; no grupo, a imagem dele). Vence o emoji e a inicial.
    pub foto: Option<String>,
    pub grupo: bool,
    /// A bolinha do outro da direta (2.15); no grupo, nenhuma.
    pub presenca: Presenca,
    /// A direta com um bot: a pílula "Bot", e nada de ligar (2.27).
    pub com_bot: bool,
    pub subtitulo: SubtituloDoChat,
    pub chamada_de_voz: bool,
    pub chamada_de_video: bool,
    /// O "Compartilhar tela" (CHA-02, 6.31): a de vídeo começando já com a tela, com a permissão
    /// `compartilhar_tela` (W `ChatHeader.vue`). O app ainda o esconde sem a captura.
    pub compartilhar_tela: bool,
}

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDoChat {
    /// `None` antes de a lista das conversas ter a conversa (e depois de ela sair).
    pub cabecalho: Option<CabecalhoDoChat>,
    /// A postagem que a próxima mensagem do campo responde (3.18): a faixa acima do campo.
    pub respondendo: Option<RespostaAPostagem>,
    /// A próxima mensagem do campo vira uma postagem do grupo (7.20): a faixa "Postagem: as
    /// respostas ficam embaixo dela", com o título. Nunca junto com o `respondendo`.
    pub postando: bool,
    /// A próxima mensagem do campo pede a confirmação de leitura (7.19, ENV-24): a faixa "A mensagem
    /// vai pedir confirmação de leitura", com o × e, no grupo, o "Escolher". Junto de qualquer outra.
    pub confirmando: Option<confirmacao::FaixaDaConfirmacao>,
    /// A mensagem que a próxima do campo responde (7.4): a faixa com a citação acima do campo. Uma
    /// faixa ou a outra, nunca as duas.
    pub citando: Option<RespostaAMensagem>,
    /// A mensagem do grupo que vai encaminhada na próxima do campo (7.22, "Responder no privado"):
    /// a mesma faixa, com "Encaminhando de <remetente>". Exclui as duas de cima.
    pub encaminhando: Option<RespostaAMensagem>,
    /// Os arquivos escolhidos para a próxima mensagem, na ordem (4.3): a faixa acima do campo.
    pub anexos: Vec<AnexoNoCampo>,
    /// Algum tipo de anexo pode ir (GER-09): o "Arquivo" do "+" aparece (o "+" fica sempre).
    pub pode_anexar: bool,
    /// O áudio pode ir (a permissão `audio`, 4.9; W `auth.pode(CodigoPermissao.Audio)`): o "Gravar
    /// áudio" do campo aparece (com o campo vazio).
    pub pode_gravar: bool,
    /// A foto pode ir (a permissão `imagem`, 4.24): o "Câmera" do "+" aparece, com alguma câmera
    /// ligada, e o clique tira a foto.
    pub pode_fotografar: bool,
    /// O vídeo pode ir (a permissão `video`, ANX-20): o "Câmera" do "+" aparece também só com ela,
    /// e segurar o botão grava o vídeo.
    pub pode_gravar_video: bool,
    /// A postagem pode ir (7.20): o grupo e a permissão `postagem` (W `AnexoPopup.vue`, o
    /// `comVotacao` e o `auth.pode(CodigoPermissao.Postagem)`): o "Postagem" do "+" aparece.
    pub pode_postar: bool,
    /// A votação pode ser criada (7.16): o grupo e a permissão `votacao` (W `AnexoPopup.vue`, o
    /// `comVotacao` e o `auth.pode(CodigoPermissao.Votacao)`): o "Votação" do "+" aparece.
    pub pode_criar_votacao: bool,
    /// A mensagem pode ser agendada (a permissão `agendar`, 7.24; W
    /// `auth.pode(CodigoPermissao.Agendar)`): o "Agendar mensagem" aparece com algo no campo, fora
    /// da resposta de postagem (o servidor a recusa agendada).
    pub pode_agendar: bool,
    /// As permissões das ações do menu da mensagem (7.2; W `auth.pode`).
    pub acoes: acoes::PermissoesDasAcoes,
}

/// Um arquivo escolhido para a próxima mensagem (4.3, FC-401, ANX-01; K `FilaAnexos`): a faixa
/// acima do campo mostra a miniatura (ou o ícone do tipo), o nome, o tamanho e o "Remover".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnexoNoCampo {
    pub anexo: AnexoLocal,
    /// A miniatura da imagem, em JPEG ([`conversa_dados::miniatura_do_anexo`]): `None` enquanto
    /// ela não sai, no que não é imagem e na imagem que não abre.
    pub miniatura: Option<Arc<[u8]>>,
}

/// O que ficou de fora de uma escolha de arquivos (4.3): os tipos sem a permissão, pelos códigos
/// na ordem do web (W `inserirArquivos`, "Você não tem permissão para enviar …"), e o primeiro que
/// passa de 1 GB (K `ArquivoGrande`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecusaDosAnexos {
    pub barrados: Vec<&'static str>,
    pub grande: Option<String>,
}

impl RecusaDosAnexos {
    pub fn vazia(&self) -> bool {
        self.barrados.is_empty() && self.grande.is_none()
    }
}

/// Os `escolhidos` (já descritos, na ordem) que entram na faixa depois dos que `ja_estao` nela (K
/// `adicionarAnexos`, o `semOsBarrados` e o `distinctBy { uri }`; W `inserirArquivos`): fica de
/// fora o tipo que a pessoa não pode enviar, o que passa de [`TAMANHO_MAXIMO_DO_ANEXO`] e o
/// arquivo que já está na faixa (ou que veio duas vezes), pelo caminho.
pub fn escolher_os_anexos(
    escolhidos: Vec<AnexoLocal>,
    permissoes: &PermissoesDeUso,
    ja_estao: &[AnexoNoCampo],
) -> (Vec<AnexoLocal>, RecusaDosAnexos) {
    let tipos: Vec<(TipoConteudo, &str, Option<&str>)> = escolhidos
        .iter()
        .map(|a| (a.tipo, a.nome.as_str(), Some(a.mime)))
        .collect();
    let barrados = anexos_barrados(permissoes, &tipos);
    let permitidos = escolhidos
        .into_iter()
        .filter(|a| permissoes.pode(codigo_do_anexo(a.tipo, &a.nome, Some(a.mime))));
    let mut recusa = RecusaDosAnexos { barrados, grande: None };
    let mut caminhos: HashSet<PathBuf> = ja_estao.iter().map(|a| a.anexo.caminho.clone()).collect();
    let mut novos = Vec::new();
    for anexo in permitidos {
        if anexo.tamanho > TAMANHO_MAXIMO_DO_ANEXO {
            recusa.grande.get_or_insert_with(|| anexo.nome.clone());
        } else if caminhos.insert(anexo.caminho.clone()) {
            novos.push(anexo);
        }
    }
    (novos, recusa)
}

/// Os caminhos que o `OpenDialog` do Aylis juntou com `;` (4.3), separados. O `;` também vale
/// no nome de arquivo e de pasta, e o Aylis não diz onde um caminho termina (IR-50): o diálogo
/// do sistema devolve caminhos absolutos, e um caminho novo só começa no pedaço que é absoluto
/// (`C:\…` ou `\\servidor\…` no Windows, `/…` nos outros). O nome não tem `:` no Windows nem `/`
/// nos outros, então esse pedaço nunca é o resto de um nome; o pedaço que não é absoluto continua
/// o caminho de antes, com o `;` de volta.
pub fn caminhos_do_dialogo(juntos: &str) -> Vec<PathBuf> {
    let mut caminhos: Vec<String> = Vec::new();
    for pedaco in juntos.split(';') {
        match caminhos.last_mut() {
            Some(atual) if !Path::new(pedaco).is_absolute() => {
                atual.push(';');
                atual.push_str(pedaco);
            }
            _ => caminhos.push(pedaco.to_owned()),
        }
    }
    caminhos
        .into_iter()
        .filter(|c| !c.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// A postagem que a próxima mensagem responde (3.18, MSG-22; W `postagemRespondendo`, K
/// `respondendo`): a faixa "Respondendo à postagem de <remetente>" acima do campo, com o título
/// (ou o resumo do conteúdo) embaixo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaAPostagem {
    pub postagem_id: i64,
    /// Quem postou, como o servidor manda (o primeiro nome).
    pub remetente: String,
    pub resumo: ResumoDaPostagem,
}

/// A segunda linha da faixa (W `postagem?.titulo || resumoMensagem(...)`): o título; sem ele, o
/// primeiro texto, resumido; sem texto, o tipo do primeiro anexo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResumoDaPostagem {
    Titulo(String),
    Texto(String),
    Imagem,
    Audio,
    Arquivo,
}

impl RespostaAPostagem {
    /// A faixa da `postagem`; `None` se ela não é uma postagem do servidor (a minha ainda
    /// saindo não tem id para receber resposta; K `habilitado = mensagem.id > 0`).
    pub fn da(postagem: &Mensagem) -> Option<Self> {
        let resumo = postagem.postagem.as_ref().filter(|_| postagem.id > 0)?;
        let titulo = resumo.titulo.as_deref().map(str::trim).filter(|t| !t.is_empty());
        let resumo = match titulo {
            Some(titulo) => ResumoDaPostagem::Titulo(titulo.to_owned()),
            None => resumo_da_mensagem(postagem),
        };
        Some(Self {
            postagem_id: postagem.id,
            remetente: postagem.remetente.clone(),
            resumo,
        })
    }
}

/// O resumo de uma mensagem numa faixa acima do campo (W `resumoMensagem`): o primeiro texto,
/// resumido; sem texto, o tipo do primeiro anexo (a gravação também é "Áudio", como no Kotlin).
fn resumo_da_mensagem(mensagem: &Mensagem) -> ResumoDaPostagem {
    let texto = mensagem
        .conteudos
        .iter()
        .find(|c| c.tipo == TipoConteudo::Texto && !c.conteudo.is_empty());
    let tem = |tipos: &[TipoConteudo]| mensagem.conteudos.iter().any(|c| tipos.contains(&c.tipo));
    match texto {
        Some(texto) => ResumoDaPostagem::Texto(resumir_texto(&texto.conteudo)),
        None if tem(&[TipoConteudo::Imagem]) => ResumoDaPostagem::Imagem,
        None if tem(&[TipoConteudo::Audio, TipoConteudo::GravacaoAudio]) => ResumoDaPostagem::Audio,
        None => ResumoDaPostagem::Arquivo,
    }
}

/// A mensagem que a próxima do campo responde (7.4, FC-502, ENV-06; W `mensagemRespondendo`, K
/// `respondendo`): a faixa acima do campo, com quem a mandou e o resumo dela (W `resumoMensagem`),
/// e o × "Cancelar resposta".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaAMensagem {
    pub mensagem_id: i64,
    /// Quem a mandou, como o servidor manda (o primeiro nome).
    pub remetente: String,
    pub resumo: ResumoDaPostagem,
}

impl RespostaAMensagem {
    /// A faixa da `mensagem`; `None` sem o id do servidor (a minha ainda saindo não vira citação:
    /// W `respostaMsg.id > 0`).
    pub fn da(mensagem: &Mensagem) -> Option<Self> {
        (mensagem.id > 0).then(|| Self {
            mensagem_id: mensagem.id,
            remetente: mensagem.remetente.clone(),
            resumo: resumo_da_mensagem(mensagem),
        })
    }
}

/// O que o cartão da postagem mostra embaixo (3.18; W `BolhaPostagem.vue`, K
/// `RespostasDaPostagem`), da postagem `postagem`:
/// - as respostas à mostra: as que vieram do "Ver todas" (`todas`, com ele aberto) ou as 2 últimas
///   do resumo, e depois as minhas ainda na fila (`locais`, as desta postagem);
/// - o "Ver todas as N" (ou o "Mostrar menos", aberto) só quando há mais respostas que as do
///   resumo;
/// - o selo das novas, com as não lidas.
#[derive(Debug, Clone, PartialEq)]
pub struct RespostasDoCartao<'a> {
    /// Quantas respostas a postagem tem, sem as ocultas (o "N respostas").
    pub total: i32,
    /// As não lidas (o selo "N novas"); zero, sem o selo.
    pub novas: i32,
    /// `Some(aberto)`: o botão "Ver todas" (`false`) ou "Mostrar menos" (`true`).
    pub ver_todas: Option<bool>,
    pub visiveis: Vec<&'a Mensagem>,
}

pub fn respostas_do_cartao<'a>(
    postagem: &'a Mensagem,
    aberta: bool,
    todas: Option<&'a [Mensagem]>,
    locais: &'a [Mensagem],
) -> Option<RespostasDoCartao<'a>> {
    let resumo = postagem.postagem.as_ref()?;
    let mais = resumo.respostas > i32::try_from(resumo.ultimas.len()).unwrap_or(i32::MAX);
    let lidas: &[Mensagem] = match todas {
        Some(todas) if aberta => todas,
        _ => &resumo.ultimas,
    };
    let minhas = locais.iter().filter(|r| r.postagem_id == Some(postagem.id));
    Some(RespostasDoCartao {
        total: resumo.respostas.max(0),
        novas: resumo.nao_lidas.max(0),
        ver_todas: mais.then_some(aberta),
        visiveis: lidas.iter().chain(minhas).collect(),
    })
}

/// Todas as respostas das postagens com o "Ver todas" aberto (3.18), pela postagem: as do
/// `GET /postagem/respostas`, da mais antiga à mais nova.
pub type TodasAsRespostas = Arc<HashMap<i64, Arc<Vec<Mensagem>>>>;

/// O que os cartões das postagens mostram além da mensagem (3.18), no `Data` do form: o "Ver
/// todas" aberto, as respostas que vieram dele, as minhas na fila e a postagem que o campo
/// responde.
#[derive(Debug, Clone, Default)]
pub struct EstadoDasPostagens {
    /// As postagens com o "Ver todas" aberto, pelo id. Valem enquanto o chat está aberto (o
    /// `verTodas` do web vale enquanto a bolha existe).
    pub abertas: HashSet<i64>,
    pub todas: TodasAsRespostas,
    pub locais: RespostasLocais,
    /// A postagem que o campo responde: o "Responder" dela fica marcado.
    pub respondendo: Option<i64>,
}

impl EstadoDasPostagens {
    /// As respostas que chegaram no lugar das de antes. Devolve as postagens cujo cartão muda,
    /// para só as linhas delas serem preenchidas de novo: com outra fila, as que tinham ou têm
    /// resposta nela; com outro "Ver todas", as que ganharam, trocaram ou perderam a lista.
    pub fn trocar_as_respostas(&mut self, locais: RespostasLocais, todas: TodasAsRespostas) -> HashSet<i64> {
        let mut mudaram = HashSet::new();
        // A mesma fila (o mesmo `Arc`) não muda nada. Duas filas vazias (sem o banco, cada uma é
        // outra) também não, porque não têm postagem.
        if !Arc::ptr_eq(&self.locais, &locais) {
            mudaram.extend(self.locais.iter().chain(locais.iter()).filter_map(|r| r.postagem_id));
        }
        if !Arc::ptr_eq(&self.todas, &todas) {
            let diferentes = |a: &TodasAsRespostas, b: &TodasAsRespostas| {
                a.iter()
                    .filter(|(id, lista)| b.get(id).is_none_or(|outra| !Arc::ptr_eq(lista, outra)))
                    .map(|(id, _)| *id)
                    .collect::<Vec<_>>()
            };
            mudaram.extend(diferentes(&todas, &self.todas));
            mudaram.extend(diferentes(&self.todas, &todas));
        }
        self.locais = locais;
        self.todas = todas;
        mudaram
    }

    /// A postagem que o campo responde agora. Devolve as que mudam (a de antes e a de agora).
    pub fn trocar_a_respondida(&mut self, respondendo: Option<i64>) -> HashSet<i64> {
        if self.respondendo == respondendo {
            return HashSet::new();
        }
        let antes = std::mem::replace(&mut self.respondendo, respondendo);
        antes.into_iter().chain(respondendo).collect()
    }

    /// Abre ou fecha o "Ver todas" da postagem `id`. Devolve se ficou aberto.
    pub fn alternar(&mut self, id: i64) -> bool {
        if self.abertas.remove(&id) {
            false
        } else {
            self.abertas.insert(id)
        }
    }
}

/// Quando o "Ver todas" de uma postagem vai buscar de novo (K `LaunchedEffect(verTodas,
/// postagem.respostas, postagem.ultimas.lastOrNull()?.id)`): a contagem e a resposta mais recente
/// do resumo dela.
type ChaveDasRespostas = (i32, i64);

fn chave_das_respostas(postagem: &Mensagem) -> Option<ChaveDasRespostas> {
    let resumo = postagem.postagem.as_ref()?;
    Some((resumo.respostas, resumo.ultimas.last().map_or(0, |r| r.id)))
}

/// O que vai para a fila de envio: o texto, os arquivos da faixa (4.3) e, na resposta de
/// postagem, a postagem; na resposta a uma mensagem (7.4), a `citada`. Com `legenda_depois` (a
/// foto da câmera, 4.24, e a gravação), o texto vai depois dos arquivos.
#[derive(Debug)]
struct ParaEnviar {
    texto: String,
    /// A postagem nova (7.20): o título como foi digitado (o envio apara e corta).
    postagem: Option<String>,
    postagem_id: Option<i64>,
    citada: Option<Mensagem>,
    /// A do "Responder no privado" (7.22): os conteúdos dela vão antes do comentário.
    encaminhada: Option<Mensagem>,
    anexos: Vec<AnexoLocal>,
    legenda_depois: bool,
    /// A agendada (7.24): o horário em que ela sai.
    visivel_em: Option<OffsetDateTime>,
    /// O pedido de confirmação de leitura (7.19), já com a lista que vai ao servidor.
    confirmacao: Option<PedidoDeConfirmacao>,
    /// O campo rico (ENV-21, ENV-28): as partes do campo na ordem (os trechos e as peças), no lugar
    /// do `texto` e dos `anexos`. `None`: o texto e os arquivos, como antes.
    partes: Option<Vec<ParteDoEnvio>>,
}

/// O caminho de uma captura (a gravação de voz da 4.9, a foto da câmera da 4.24) até a fila de
/// envio do chat (K `ControleGravacao.enviar`; W `enviarMensagemComConteudos('', [gravação])` e
/// `onEnviarCamera`): vale fora da tela (a gravação é juntada no `spawn_blocking`). Clonar é
/// barato.
#[derive(Clone)]
pub struct EnviadorDeCapturas {
    envios: Option<mpsc::UnboundedSender<ParaEnviar>>,
    controle: Arc<Estado<Controle>>,
    eventos: Arc<Eventos<EventoDoChat>>,
    /// Para a lista de quem precisa confirmar (7.19): a conta e os bots.
    nucleo: Nucleo,
}

impl EnviadorDeCapturas {
    /// A gravação vai sozinha numa mensagem, sem o texto do campo nem os arquivos da faixa (o botão
    /// só aparece com o campo vazio, como no web). Com a faixa "Respondendo à postagem de …"
    /// (3.18), vai como resposta dela, e a faixa sai (o web tira a `postagemRespondendo`); com a
    /// citação de uma mensagem (7.4), vai como resposta a ela, e a faixa sai (W `responderMensagem`
    /// com a `gravacao`).
    pub fn enviar(&self, gravacao: AnexoLocal) {
        self.por_na_fila(gravacao, String::new());
    }

    /// A foto da câmera com a `legenda` (4.24, ENV-21; W `onEnviarCamera`, o `[arquivo, legenda]`):
    /// a foto primeiro e a legenda (aparada; vazia, só a foto) depois, numa mensagem só, sem o
    /// texto do campo nem os arquivos da faixa. Com a faixa "Respondendo à postagem de …" ou a da
    /// citação, vai como resposta, e a faixa sai, como a gravação.
    pub fn enviar_com_legenda(&self, foto: AnexoLocal, legenda: &str) {
        self.por_na_fila(foto, legenda.trim().to_owned());
    }

    fn por_na_fila(&self, anexo: AnexoLocal, legenda: String) {
        let (mut postagem_id, mut citada, mut postagem, mut encaminhada) = (None, None, None, None);
        let mut confirmando = None;
        let atual = self.controle.atual();
        if atual.respondendo.is_some()
            || atual.citando.is_some()
            || atual.postando.is_some()
            || atual.encaminhando.is_some()
            || atual.confirmando.is_some()
        {
            self.controle.alterar(|c| {
                postagem_id = c.respondendo.take().map(|r| r.postagem_id);
                citada = c.citando.take();
                // Com a faixa da postagem nova (7.20), a captura vira a postagem (K `pegarPostagem`).
                postagem = c.postando.take();
                encaminhada = c.encaminhando.take();
                // Com a faixa da confirmação (7.19), a captura pede a confirmação (W o mesmo envio).
                confirmando = c.confirmando.take();
            });
        }
        let confirmacao =
            confirmando.map(|pedido| confirmacao::pedido_ao_servidor(&self.nucleo, atual.membros.as_deref(), pedido));
        if let Some(envios) = &self.envios {
            // Fechado, o chat já foi: não há a quem mandar.
            let _ = envios.send(ParaEnviar {
                texto: legenda,
                postagem,
                postagem_id,
                citada,
                encaminhada,
                anexos: vec![anexo],
                legenda_depois: true,
                visivel_em: None,
                confirmacao,
                partes: None,
            });
        }
    }

    /// A gravação não virou um arquivo: o aviso na faixa do campo.
    pub fn falhou(&self) {
        self.eventos.enviar(EventoDoChat::GravacaoFalhou);
    }
}

/// O que acontece uma vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDoChat {
    /// A conversa saiu da lista das conversas (eu saí do grupo, por aqui ou por outro caminho): o
    /// chat fecha.
    Sumiu,
    /// Uma carga das mensagens falhou com mensagens na tela: o texto vai para a faixa do chat (a
    /// lista vazia mostra o erro no lugar dela).
    Erro(String),
    /// Uma mensagem desta conversa não foi (3.9): o motivo do servidor (o 403 de permissão) ou,
    /// sem ele, a que nem entrou na fila (o banco falhou). Vai para a faixa acima do campo (W
    /// `MessageInput.vue`, o `erro`).
    NaoEnviada(Option<String>),
    /// Arquivos escolhidos ficaram de fora da faixa (4.3): o motivo vai para a faixa acima do
    /// campo, como o `erro` do web.
    AnexosRecusados(RecusaDosAnexos),
    /// A gravação de voz não virou um arquivo (4.9; K `GravacaoFalhou`): os trechos não se
    /// juntaram. Vai para a faixa acima do campo.
    GravacaoFalhou,
    /// Uma ação sobre uma mensagem não foi (7.3, a reação): o aviso com o título da ação e o texto
    /// (o do servidor, quando ele diz), como o `dialogo.avisar` do web.
    Aviso { titulo: String, mensagem: String },
    /// A encaminhada entrou na fila da conversa `conversa_id` (7.9): o chat passa para ela (W
    /// `selecionarConversa` depois de encaminhar; K `EventoChat.AbrirConversa`).
    Encaminhada(i64),
    /// "Responder no privado" (7.22): a direta `conversa_id` com quem mandou a `mensagem_id` deste
    /// grupo já existe (ou acabou de ser criada). O chat passa para ela, com a mensagem pendente
    /// como encaminhada (W `selecionarConversa` e a `mensagemRespondendo` com a `Encaminhada`; K
    /// `EventoChat.AbrirConversa` com o `encaminharDe`).
    NoPrivado { conversa_id: i64, mensagem_id: i64 },
    /// Ir para a mensagem (7.8): ela já está na lista do banco (a tela a centraliza e destaca
    /// quando a lista dela chegar).
    IrPara(i64),
    /// O texto do rascunho voltou (7.18), com as menções no formato do servidor: a tela o põe no
    /// campo, se ele ainda estiver vazio.
    Rascunho(String),
    /// Os arquivos do rascunho terminaram de voltar do disco (o campo rico): a marca do que não
    /// voltou sai do campo.
    ArquivosDoRascunhoVoltaram,
}

/// O erro do "Ir para a mensagem" (7.8) quando ela não está no contexto da conversa (o texto do
/// web, `App.vue`, acentuado).
pub fn nao_localizada() -> String {
    aylis::tr("Não foi possível localizar esta mensagem no contexto da conversa.")
}

/// As mensagens da conversa na tela (3.3).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MensagensDoChat {
    /// Na ordem do chat (a mais antiga primeiro; W `utils/ordemMensagens.ts`).
    pub lista: ListaDeMensagens,
    /// A conta da sessão (as minhas ficam à direita).
    pub eu: i64,
    /// A conversa é um grupo (3.8): o nome de quem mandou vai acima das bolhas dos outros.
    pub grupo: bool,
    /// A primeira carga das recentes terminou, bem ou mal, e a lista já tem o que ela trouxe: a
    /// abertura põe a lista no lugar e decide a linha "Últimas" (3.15).
    pub carregou: bool,
    /// A lista vazia e a primeira carga no caminho: "Carregando mensagens".
    pub carregando: bool,
    /// A lista vazia e a primeira carga falhou: o texto, com "Tentar de novo".
    pub falha: Option<String>,
    /// As anteriores estão vindo: a pílula "Carregando mensagens anteriores" no topo.
    pub carregando_anteriores: bool,
    /// A última carga das anteriores não trouxe nada e não chegou ao começo (a rede ou o banco
    /// falharam): a pílula oferece "Tentar de novo" (a lista só pede de novo quando cresce).
    pub anteriores_falharam: bool,
    /// O começo da conversa já está na lista: rolar para cima não pede mais nada.
    pub no_inicio: bool,
    /// As minhas respostas de postagem ainda na fila (3.18): embaixo da postagem delas.
    pub respostas_locais: RespostasLocais,
    /// As respostas do "Ver todas" que já vieram (3.18).
    pub todas_as_respostas: TodasAsRespostas,
    /// As minhas agendadas que ainda não saíram (7.24; W `agendadasAtivas`), na ordem do horário:
    /// ficam fora da `lista` (o chat) e no relógio ao lado do microfone, até a hora.
    pub agendadas: Vec<Mensagem>,
}

/// Uma parte da bolha provisória (3.3 e 3.4; as bolhas de cada tipo vêm da 3.5 em diante): o
/// texto de um conteúdo ou o marcador do tipo dele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParteDaBolha {
    /// O texto aparado (como texto, nunca HTML: W1).
    Texto(String),
    Marcador(Marcador),
}

/// O que a bolha mostra no lugar de um conteúdo que ainda não tem a bolha própria (os textos da
/// prévia da lista, 2.6, e os do Kotlin, `Bolhas.kt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marcador {
    /// A mensagem oculta, sem o conteúdo (a bolha dela e o "revelar" são da 3.6).
    Oculta,
    /// Até as bolhas de imagem (Etapa 4).
    Imagem,
    /// Arquivo, áudio e chamada, até as bolhas deles (Etapa 4 e 3.7).
    AnexoOuChamada,
    /// Até a figurinha da Etapa 7.
    Figurinha,
    /// Até a votação da Etapa 7.
    Votacao,
    /// Até o mapa da Etapa 8.
    Localizacao,
    /// Um tipo que esta versão não conhece, ou a mensagem sem nada a mostrar: nunca a bolha vazia.
    Desconhecido,
}

/// As partes da bolha de `mensagem`, um conteúdo por parte, na ordem deles: o texto (os vazios
/// ficam de fora) ou o marcador. A oculta mostra só o marcador dela. Nunca vem vazia (3.4).
pub fn partes_da_bolha(mensagem: &Mensagem) -> Vec<ParteDaBolha> {
    if mensagem.oculta() {
        return vec![ParteDaBolha::Marcador(Marcador::Oculta)];
    }
    partes_do_conteudo(mensagem)
}

/// As partes do conteúdo de `mensagem`, oculta ou não: as da bolha e as da oculta revelada (3.6,
/// MSG-16; o web mostra o conteúdo original, ainda marcado como oculto). Nunca vem vazia.
pub fn partes_do_conteudo(mensagem: &Mensagem) -> Vec<ParteDaBolha> {
    let partes: Vec<ParteDaBolha> = mensagem
        .conteudos
        .iter()
        .filter_map(|c| {
            let marcador = match c.tipo {
                TipoConteudo::Texto => {
                    let texto = c.conteudo.trim();
                    return (!texto.is_empty()).then(|| ParteDaBolha::Texto(texto.to_owned()));
                }
                TipoConteudo::Imagem => Marcador::Imagem,
                TipoConteudo::Arquivo | TipoConteudo::Audio | TipoConteudo::GravacaoAudio | TipoConteudo::Chamada => {
                    Marcador::AnexoOuChamada
                }
                TipoConteudo::Figurinha => Marcador::Figurinha,
                TipoConteudo::Enquete => Marcador::Votacao,
                TipoConteudo::Localizacao => Marcador::Localizacao,
                TipoConteudo::Desconhecido => Marcador::Desconhecido,
            };
            Some(ParteDaBolha::Marcador(marcador))
        })
        .collect();
    if partes.is_empty() {
        vec![ParteDaBolha::Marcador(Marcador::Desconhecido)]
    } else {
        partes
    }
}

/// O que a bolha de chamada mostra (3.7, FC-305, MSG-13; ≈ K `BolhaChamada`; W
/// `components/BolhaChamada.vue`): o resumo da ligação, o conteúdo tipo 6 (doc 01 §9.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BolhaDeChamada {
    pub tipo: TipoChamada,
    /// Mais de duas pessoas: "em grupo", com a linha de cada uma no lugar do detalhe.
    pub em_grupo: bool,
    pub situacao: SituacaoDaChamada,
    /// Fora do grupo, o que vem depois do remetente: a duração, ou o status.
    pub detalhe: DetalheDaChamada,
    /// No grupo, cada participante, com a duração ou o status dele.
    pub participantes: Vec<(String, DetalheDaChamada)>,
}

/// A cor do ícone (como o Kotlin): verde na encerrada, vermelha na recusada e na perdida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoDaChamada {
    Encerrada,
    Falhou,
    Outra,
}

/// O que vem depois de um nome na bolha de chamada (os textos do web).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DetalheDaChamada {
    /// `mm:ss` ([`formatar_duracao`]).
    Duracao(String),
    Recusada,
    Perdida,
    Cancelada,
    /// O participante que recusou.
    Recusou,
    /// O participante que caiu.
    Desconectou,
    /// Um status sem texto: só o nome.
    Nenhum,
}

/// A bolha de chamada de `mensagem`, se for a dela ([`classificar_mensagem`]). O JSON que não se
/// lê vira a chamada vazia, como no web (de áudio, sem status nem participantes).
pub fn bolha_de_chamada(mensagem: &Mensagem) -> Option<BolhaDeChamada> {
    if classificar_mensagem(mensagem) != TipoExibicao::Chamada {
        return None;
    }
    let conteudo = mensagem.conteudos.iter().find(|c| c.tipo == TipoConteudo::Chamada)?;
    let chamada = ler_chamada_da_mensagem(&conteudo.conteudo).unwrap_or(ChamadaNaMensagem {
        chamada_id: 0,
        tipo: TipoChamada::Audio,
        status: 0,
        duracao_segundos: None,
        participantes: Vec::new(),
    });
    let situacao = if chamada.encerrada() {
        SituacaoDaChamada::Encerrada
    } else if chamada.falhou() {
        SituacaoDaChamada::Falhou
    } else {
        SituacaoDaChamada::Outra
    };
    // Fora do grupo, a duração só quando passou de zero (o `dados.duracao &&` do web); no grupo,
    // a de cada um sempre que veio, mesmo zero.
    let detalhe = match chamada.duracao_segundos.filter(|d| *d > 0) {
        Some(segundos) => DetalheDaChamada::Duracao(formatar_duracao(Some(segundos))),
        None => match chamada.status {
            2 => DetalheDaChamada::Recusada,
            5 => DetalheDaChamada::Perdida,
            6 => DetalheDaChamada::Cancelada,
            _ => DetalheDaChamada::Nenhum,
        },
    };
    let em_grupo = chamada.em_grupo();
    let participantes = if em_grupo {
        chamada
            .participantes
            .iter()
            .map(|p| {
                let detalhe = match p.duracao_segundos {
                    Some(segundos) => DetalheDaChamada::Duracao(formatar_duracao(Some(segundos))),
                    None => match p.status {
                        1 => DetalheDaChamada::Perdida,
                        2 => DetalheDaChamada::Recusou,
                        5 => DetalheDaChamada::Desconectou,
                        _ => DetalheDaChamada::Nenhum,
                    },
                };
                (p.nome.clone(), detalhe)
            })
            .collect()
    } else {
        Vec::new()
    };
    Some(BolhaDeChamada {
        tipo: chamada.tipo,
        em_grupo,
        situacao,
        detalhe,
        participantes,
    })
}

/// "Nome · detalhe", ou só o nome quando o detalhe não tem texto (o web deixaria o " · " no fim).
pub fn nome_e_detalhe(nome: &str, detalhe: &str) -> String {
    if detalhe.is_empty() {
        nome.to_owned()
    } else {
        format!("{nome} · {detalhe}")
    }
}

/// O arranjo da linha `indice` de `lista` (3.8): o separador de dia antes da primeira de cada
/// dia, o nome no grupo e o espaço a mais quando muda o remetente. O dia de cada mensagem é o da
/// data efetiva no fuso local (`fuso`: o `conversa_registro::fuso_local` na tela, um fixo nos
/// testes).
pub fn arranjo_da_linha(
    lista: &[Mensagem],
    indice: usize,
    eu: i64,
    grupo: bool,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> Option<ArranjoDaLinha> {
    let par = |m: &Mensagem| {
        let data = m.data_efetiva();
        (m.remetente_id, data.to_offset(fuso(data)).date())
    };
    let atual = par(lista.get(indice)?);
    let anterior = indice.checked_sub(1).and_then(|i| lista.get(i)).map(par);
    Some(arranjar_a_linha(anterior, atual, eu, grupo))
}

/// A hora da bolha (3.8): a da data efetiva, a mesma do separador e da ordem, no fuso local.
pub fn hora_da_mensagem(mensagem: &Mensagem, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> String {
    let data = mensagem.data_efetiva();
    hora_no_fuso(data, fuso(data))
}

/// Um pedaço de uma linha da bolha, com o visual dele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trecho {
    /// O texto como foi escrito (nunca HTML nem formatação: W1).
    Texto(String),
    /// A menção `@[Nome](id)`: `@Nome` com o visual do tema (o cartão e o clique são da 7.11).
    Mencao { nome: String, usuario_id: i64 },
    /// O texto de um [`Marcador`], em itálico (como o Kotlin, `Bolhas.kt`).
    Marcador(String),
    /// O *link* (3.16): `texto` como foi escrito e o `destino` que ele abre (o `www.` com o
    /// `https://`; [`destino_do_link`]).
    Link { texto: String, destino: String },
    /// Um bloco de código (7.14, MSG-15; W `parseCodeBlocks`), sempre sozinho na linha dele: o
    /// `Markdown` desenha o bloco com a faixa da linguagem e do "Copiar", o realce e o recolher
    /// (o `code_header` do form, IR-86 e IR-87). O ```` ```md ````, o ```` ```csv ```` e o
    /// ```` ```tsv ```` têm a prévia, com o "Visualizar"/"Código" (W `useMarkdown.ts`,
    /// `tabelaCsv.ts`).
    Codigo {
        conteudo: String,
        linguagem: Option<String>,
    },
}

/// As linhas da bolha: cada parte começa numa linha, e o texto quebra onde a mensagem quebra. A
/// linha vazia do meio do texto fica (vazia). O marcador de mais de uma linha (a votação, 3.14)
/// fica com uma linha da bolha para cada.
pub fn linhas_da_bolha(partes: &[ParteDaBolha], texto_do_marcador: impl Fn(Marcador) -> String) -> Vec<Vec<Trecho>> {
    let mut linhas = Vec::new();
    for parte in partes {
        match parte {
            ParteDaBolha::Marcador(marcador) => {
                for linha in texto_do_marcador(*marcador).lines() {
                    linhas.push(vec![Trecho::Marcador(linha.to_owned())]);
                }
            }
            ParteDaBolha::Texto(texto) => {
                let texto = texto.replace("\r\n", "\n").replace('\r', "\n");
                // Os blocos de código (7.14) ficam numa linha só deles; o texto em volta segue a
                // regra de sempre.
                let segmentos = separar_blocos_de_codigo(&texto);
                let quantos = segmentos.len();
                for (n, segmento) in segmentos.into_iter().enumerate() {
                    match segmento {
                        SegmentoCodigo::Codigo { conteudo, linguagem } => {
                            linhas.push(vec![Trecho::Codigo { conteudo, linguagem }]);
                        }
                        SegmentoCodigo::Texto(t) => {
                            // A quebra entre o texto e o bloco é do bloco (no web, um `div`): ela
                            // não vira linha vazia.
                            let mut t = t.as_str();
                            if n > 0 {
                                t = t.strip_prefix('\n').unwrap_or(t);
                            }
                            if n + 1 < quantos {
                                t = t.strip_suffix('\n').unwrap_or(t);
                            }
                            if quantos == 1 || !t.is_empty() {
                                linhas_do_texto(t, &mut linhas);
                            }
                        }
                    }
                }
            }
        }
    }
    linhas
}

/// As linhas de um texto sem blocos de código: o texto comum, as menções e os *links*, com a
/// quebra da mensagem.
fn linhas_do_texto(texto: &str, linhas: &mut Vec<Vec<Trecho>>) {
    let mut linha = Vec::new();
    for trecho in separar_texto(texto) {
        match trecho {
            // O nome da menção pode ter quebra (o regex do web aceita): na bolha, um espaço.
            TrechoDeTexto::Mencao { nome, usuario_id } => linha.push(Trecho::Mencao {
                nome: nome.replace('\n', " "),
                usuario_id,
            }),
            // O *link* nunca tem quebra (o `\s` termina o *link*).
            TrechoDeTexto::Link(url) => linha.push(Trecho::Link {
                destino: destino_do_link(&url),
                texto: url,
            }),
            TrechoDeTexto::Texto(t) => {
                for (i, pedaco) in t.split('\n').enumerate() {
                    if i > 0 {
                        linhas.push(std::mem::take(&mut linha));
                    }
                    if !pedaco.is_empty() {
                        linha.push(Trecho::Texto(pedaco.to_owned()));
                    }
                }
            }
        }
    }
    linhas.push(linha);
}

/// O espaço que não quebra: o Markdown tira os espaços do começo da linha e parte o parágrafo na
/// linha vazia; com ele, o recuo e a linha vazia ficam como foram escritos.
const ESPACO_FIXO: char = '\u{A0}';

/// O Markdown da bolha (o `text` do `Markdown`):
/// - cada caractere de pontuação ASCII vai escapado (`\<`, `\*`, `\#`…): o texto aparece como foi
///   escrito, sem HTML, sem formatação e sem os *links* do Markdown (W1);
/// - a menção vira `[@Nome](mention:id)`, o trecho do `spans` do `Markdown`;
/// - o *link* vira `[texto](<destino>)`, os dois escapados: o destino entre `<` e `>` aceita
///   qualquer caractere que o *link* pode ter (ele não tem `<`, `>` nem quebra), e o `\&` não
///   deixa o `&amp;` virar `&`;
/// - o marcador vai em itálico;
/// - cada linha termina com a quebra forçada (`\` no fim). O recuo (espaços e tabs) e a linha
///   vazia viram o [`ESPACO_FIXO`];
/// - o bloco de código (7.14) é um bloco do Markdown, com uma linha em branco antes e depois (a
///   quebra forçada ficaria à mostra no fim do parágrafo): [`escrever_o_bloco_de_codigo`].
pub fn markdown_da_bolha(linhas: &[Vec<Trecho>]) -> String {
    let mut saida = String::new();
    for (i, linha) in linhas.iter().enumerate() {
        let bloco = bloco_de_codigo(linha);
        if i > 0 {
            let depois_de_um_bloco = bloco_de_codigo(&linhas[i - 1]).is_some();
            saida.push_str(if bloco.is_some() || depois_de_um_bloco {
                "\n\n"
            } else {
                "\\\n"
            });
        }
        if let Some((conteudo, linguagem)) = bloco {
            escrever_o_bloco_de_codigo(conteudo, linguagem, &mut saida);
            continue;
        }
        if linha.is_empty() {
            saida.push(ESPACO_FIXO);
            continue;
        }
        for (j, trecho) in linha.iter().enumerate() {
            match trecho {
                Trecho::Texto(texto) if j == 0 => {
                    let resto = texto.trim_start_matches([' ', '\t']);
                    for c in texto[..texto.len() - resto.len()].chars() {
                        let quantos = if c == '\t' { 4 } else { 1 };
                        saida.extend(std::iter::repeat_n(ESPACO_FIXO, quantos));
                    }
                    escapar_markdown(resto, &mut saida);
                }
                Trecho::Texto(texto) => escapar_markdown(texto, &mut saida),
                Trecho::Mencao { nome, usuario_id } => {
                    saida.push_str("[@");
                    escapar_markdown(nome, &mut saida);
                    saida.push_str("](mention:");
                    saida.push_str(&usuario_id.to_string());
                    saida.push(')');
                }
                Trecho::Link { texto, destino } => {
                    saida.push('[');
                    escapar_markdown(texto, &mut saida);
                    saida.push_str("](<");
                    escapar_markdown(destino, &mut saida);
                    saida.push_str(">)");
                }
                Trecho::Marcador(texto) => {
                    saida.push('*');
                    escapar_markdown(texto.trim(), &mut saida);
                    saida.push('*');
                }
                // O bloco vem sozinho na linha ([`linhas_da_bolha`]): no meio de outra, como texto.
                Trecho::Codigo { conteudo, .. } => escapar_markdown(conteudo, &mut saida),
            }
        }
    }
    saida
}

/// O bloco de código da linha, se ela for só ele.
fn bloco_de_codigo(linha: &[Trecho]) -> Option<(&str, Option<&str>)> {
    match linha {
        [Trecho::Codigo { conteudo, linguagem }] => Some((conteudo.as_str(), linguagem.as_deref())),
        _ => None,
    }
}

/// O bloco de código no Markdown da bolha (7.14, MSG-15; 7.32, MSG-26; W `MessageContent.vue`, K
/// `BlocoCodigo`): o código entre cercas de crases maiores que qualquer fileira de crases dele
/// ([`cerca_de_codigo`]): nada de dentro fecha o bloco, e o código aparece como foi escrito, sem
/// HTML nem formatação (W1). A linguagem só tem `[A-Za-z0-9_]` (`separar_blocos_de_codigo`).
///
/// O resto é do `Markdown` do Aylis, com o `code_header` do form (IR-86): a faixa com a
/// linguagem (ou "code") e o "Copiar"/"Copiado!", o realce (IR-87), o recolhido acima de 240 com o
/// "Expandir código"/"Recolher código" e, para o ```` ```md ````, o ```` ```csv ```` e o
/// ```` ```tsv ```` (o `code_previews`), o "Visualizar"/"Código": o md formatado e o CSV/TSV como
/// tabela, com o "Copiar" do texto original; o ```` ```mermaid ```` (9.9, IR-10), o desenho do
/// fluxograma ou da sequência, feito pelo Aylis (o que ele não entende fica só código). Na prévia
/// do md, o *link* `mention:` escrito no bloco
/// é só texto (o Aylis não o deixa imitar a menção da bolha), o HTML não vira nada, o *link* só
/// abre com `http`/`https` (o `ligacao::abrir_o_link`) e a imagem só vem dos recursos do app,
/// nunca da rede. O aberto e o "Código" de cada bloco ficam no form ([`VisualDosBlocos`]).
fn escrever_o_bloco_de_codigo(conteudo: &str, linguagem: Option<&str>, saida: &mut String) {
    let cerca = cerca_de_codigo(conteudo);
    saida.push_str(&cerca);
    saida.push_str(linguagem.unwrap_or_default());
    saida.push('\n');
    saida.push_str(conteudo);
    saida.push('\n');
    saida.push_str(&cerca);
}

/// O que o clique nas faixas dos blocos de código de uma bolha mudou (o `on_code_toggle` do
/// `Markdown`, IR-86): os blocos abertos ("Expandir código") e os que mostram o código no lugar da
/// prévia ("Código"), pelo número da ordem do bloco no texto. Fica no form enquanto o chat está
/// aberto (como o web, que guarda no componente), e volta ao `Markdown` em cada preenchimento da
/// linha: a lista virtual reaproveita as linhas e mede a altura numa cópia.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VisualDosBlocos {
    abertos: std::collections::BTreeSet<usize>,
    como_codigo: std::collections::BTreeSet<usize>,
}

impl VisualDosBlocos {
    /// Aplica o aviso do `on_code_toggle` (`open:2`, `close:2`, `raw:2`, `view:2`). Devolve se
    /// era um aviso conhecido.
    pub fn aplicar(&mut self, aviso: &str) -> bool {
        let Some((acao, numero)) = aviso.split_once(':') else {
            return false;
        };
        let Ok(numero) = numero.trim().parse::<usize>() else {
            return false;
        };
        match acao.trim() {
            "open" => self.abertos.insert(numero),
            "close" => self.abertos.remove(&numero),
            "raw" => self.como_codigo.insert(numero),
            "view" => self.como_codigo.remove(&numero),
            _ => return false,
        };
        true
    }

    /// Nada mudado (a bolha fica como o padrão: recolhida e com a prévia).
    pub fn vazio(&self) -> bool {
        self.abertos.is_empty() && self.como_codigo.is_empty()
    }

    /// O `code_open` do `Markdown` (`"0,2"`).
    pub fn abertos(&self) -> String {
        lista_de_numeros(&self.abertos)
    }

    /// O `code_raw` do `Markdown` (`"1"`).
    pub fn como_codigo(&self) -> String {
        lista_de_numeros(&self.como_codigo)
    }
}

fn lista_de_numeros(numeros: &std::collections::BTreeSet<usize>) -> String {
    numeros.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
}

/// `texto` com a pontuação ASCII escapada (o CommonMark aceita a barra antes de qualquer uma).
fn escapar_markdown(texto: &str, saida: &mut String) {
    for c in texto.chars() {
        if c.is_ascii_punctuation() {
            saida.push('\\');
        }
        saida.push(c);
    }
}

/// Como a lista nova se compara à que está na tela (para a tela não pular: os itens que entram
/// antes dos de agora vão com o `insert_items`, que deixa o primeiro à vista no mesmo pixel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MudancaNaLista {
    /// As de antes continuam, na mesma ordem: `antes` entraram antes delas (as anteriores) e
    /// `depois`, depois delas (as novas); `conteudo`: alguma das de antes mudou por dentro.
    Pontas {
        antes: usize,
        depois: usize,
        conteudo: bool,
    },
    /// Outra lista (a de antes vazia, uma que saiu do meio, a otimista que virou a salva): tudo de
    /// novo.
    Outra,
}

/// A mensagem vai como vista quando aparece (3.10; W `marcarVisualizadas`, K `marcarLidas`): de
/// outra pessoa, já no servidor (id positivo), ainda não vista e não saindo.
pub fn a_marcar_como_vista(mensagem: &Mensagem, eu: i64) -> bool {
    mensagem.id > 0 && mensagem.remetente_id != eu && !mensagem.visualizada && !mensagem.enviando
}

/// A linha que começa em `topo` (a partir do alto da lista) e tem `altura` conta como vista na
/// lista de `altura_da_lista`: o fim dela está à mostra, com 2 de folga. Vale a inteira à mostra e
/// a mais alta que a lista, com o fim à mostra (W `validarMensagensCompletamenteVisiveis`, o
/// `totalmenteVisivel || fimVisivel`).
pub fn fim_a_mostra(topo: f32, altura: f32, altura_da_lista: f32) -> bool {
    let fim = topo + altura;
    fim >= 0.0 && fim <= altura_da_lista + 2.0
}

/// Algum pedaço da linha que começa em `topo` e tem `altura` está na lista de `altura_da_lista`
/// (ATV-05; W `box.bottom > limite.top && box.top < limite.bottom`): basta para a reação contar
/// como vista.
pub fn algo_a_mostra(topo: f32, altura: f32, altura_da_lista: f32) -> bool {
    topo + altura > 0.0 && topo < altura_da_lista
}

/// As reações de outras pessoas na `mensagem` (W `deOutros`): a soma das quantidades, sem a minha.
pub fn reacoes_de_outros(mensagem: &Mensagem) -> i64 {
    mensagem
        .reacoes
        .iter()
        .map(|r| i64::from(r.quantidade) - i64::from(r.reagiu))
        .sum()
}

/// A minha `mensagem` à mostra, já no servidor e com reação de outra pessoa, conclui a atividade da
/// reação (ATV-05; W `useScrollManager`, o `reacoesVistas`): o id e quantas reações de outros ela
/// tem (uma reação nova avisa de novo).
pub fn reacao_a_avisar(mensagem: &Mensagem, eu: i64) -> Option<(i64, i64)> {
    let de_outros = reacoes_de_outros(mensagem);
    (mensagem.id > 0 && mensagem.remetente_id == eu && de_outros > 0).then_some((mensagem.id, de_outros))
}

/// O que vai na coluna à direita da minha bolha (3.11, MSG-08; W `MessageBubble.vue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColunaDoStatus {
    /// De outra pessoa: a linha não tem a coluna.
    Nenhuma,
    /// A minha de chamada: a coluna sem ícone (a chamada não tem status), para a bolha ficar
    /// alinhada com as outras minhas, como no web.
    Vazia,
    /// As outras minhas, a oculta também (como no web): o ícone do status.
    Icone(StatusEntrega),
}

/// A coluna do status da `mensagem`, `minha` ou não, com a bolha de chamada (`de_chamada`) ou
/// não. A otimista leva o relógio (o Kotlin; o web não mostra nada nela).
pub fn coluna_do_status(mensagem: &Mensagem, minha: bool, de_chamada: bool) -> ColunaDoStatus {
    if !minha {
        ColunaDoStatus::Nenhuma
    } else if de_chamada {
        ColunaDoStatus::Vazia
    } else {
        ColunaDoStatus::Icone(status_entrega(mensagem))
    }
}

/// O número da barra do envio embaixo da minha com anexos (4.2, FC-400): a fração que já subiu
/// em por cento, de 0 a 100 (a fração vem da fila de 1 em 1%).
pub fn por_cento_do_envio(fracao: f32) -> u8 {
    if fracao.is_nan() {
        return 0;
    }
    // Entre 0 e 100 depois do `clamp`: a conversão não corta.
    (fracao.clamp(0.0, 1.0) * 100.0).round() as u8
}

/// Compara a lista que está na tela (`antiga`) com a `nova`, pelos ids.
pub fn comparar_listas(antiga: &[Mensagem], nova: &[Mensagem]) -> MudancaNaLista {
    let Some(primeira) = antiga.first() else {
        return MudancaNaLista::Outra;
    };
    let Some(antes) = nova.iter().position(|m| m.id == primeira.id) else {
        return MudancaNaLista::Outra;
    };
    let fim = antes + antiga.len();
    let Some(meio) = nova.get(antes..fim) else {
        return MudancaNaLista::Outra;
    };
    if !meio.iter().zip(antiga).all(|(n, a)| n.id == a.id) {
        return MudancaNaLista::Outra;
    }
    MudancaNaLista::Pontas {
        antes,
        depois: nova.len() - fim,
        conteudo: meio != antiga,
    }
}

/// Perto do fim (3.15; W `LIMIAR_AUTO_SCROLL`): a mensagem nova de outra pessoa, com a lista a esta
/// distância do fim ou menos, faz a lista ir até ela e, com a pessoa olhando, não cria a linha
/// "Últimas" (ela já vê). A lista que volta para perto do fim tira o "Há novas mensagens".
pub const PERTO_DO_FIM: f32 = 500.0;

/// Mais longe do fim que isto, o botão "Ir para o final" aparece (3.15, MSG-05; W
/// `distanteDoFinal`).
pub const LONGE_DO_FIM: f32 = 1000.0;

/// Até esta distância do fim, o chat está no fim (W `usuarioNoFimDoChat`): só então o chip de quem
/// digita ou grava aparece acima do campo (3.17).
pub const NO_FIM: f32 = 56.0;

/// Quanto falta rolar até o fim da lista: o conteúdo acaba em `fim_do_conteudo`, a lista está
/// rolada `deslocamento` e tem a `altura` dada. A lista que não enche a área está no fim (0).
pub fn distancia_do_fim(fim_do_conteudo: f32, deslocamento: f32, altura: f32) -> f32 {
    (fim_do_conteudo - deslocamento - altura).max(0.0)
}

/// A linha "Últimas" do chat aberto (3.15, MSG-03; W `MessageList.vue`, o
/// `primeiroIdNaoLidoSnapshot`; K `primeiraNaoLida`): antes de qual mensagem ela fica. Ela fica
/// enquanto o chat está aberto, mesmo com tudo lido (sumir no meio da leitura faria o texto pular),
/// e sai com ele.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LinhaUltimas {
    antes_de: Option<i64>,
    /// A janela perdeu o foco com a linha na tela: a próxima de outra pessoa começa outro lote
    /// não lido e leva a linha (o lote de antes já foi lido).
    reposicionar: bool,
}

impl LinhaUltimas {
    /// Ao abrir a conversa (W `posicionarEIndicar`): antes da primeira de outra pessoa ainda não
    /// vista ([`a_marcar_como_vista`]), se o contador da conversa (`nao_lidas`) diz que há não
    /// lidas. Uma mensagem pode ter ficado sem a marca de vista com o contador já em zero: aí, sem
    /// linha (e a lista fica no fim).
    pub fn na_abertura(lista: &[Mensagem], eu: i64, nao_lidas: i32) -> Self {
        let antes_de = if nao_lidas > 0 {
            lista.iter().find(|m| a_marcar_como_vista(m, eu)).map(|m| m.id)
        } else {
            None
        };
        Self {
            antes_de,
            reposicionar: false,
        }
    }

    /// A mensagem que a linha precede (`None`: sem linha).
    pub fn antes_de(&self) -> Option<i64> {
        self.antes_de
    }

    /// Chegaram as `novas` no fim da lista (W o `watch` do último id). A primeira de outra pessoa
    /// ainda não vista cria a linha, menos com a pessoa `olhando` e a lista a [`PERTO_DO_FIM`] do
    /// fim ou menos (a `distancia`, de antes de elas chegarem): ela já vê. A linha que já está não
    /// sai do lugar, menos depois de a janela perder o foco ([`Self::perdeu_o_foco`]): aí ela vai
    /// para cima desta. Devolve se a linha mudou de lugar.
    ///
    /// Com várias de uma vez (a recarga depois de o socket cair), a linha vai antes da primeira
    /// delas (o web a põe antes da última; todas são não lidas).
    pub fn chegaram(&mut self, novas: &[Mensagem], eu: i64, olhando: bool, distancia: f32) -> bool {
        let Some(nova) = novas.iter().find(|m| a_marcar_como_vista(m, eu)) else {
            return false;
        };
        if olhando && distancia <= PERTO_DO_FIM {
            return false;
        }
        if self.antes_de.is_some() && !self.reposicionar {
            return false;
        }
        self.reposicionar = false;
        let mudou = self.antes_de != Some(nova.id);
        self.antes_de = Some(nova.id);
        mudou
    }

    /// A janela perdeu o foco (W `aoDesfocarJanelaIndicador`; doc 03 §7.11: outro app na frente,
    /// minimizada, na bandeja): com a linha na tela, a próxima que chegar a leva.
    pub fn perdeu_o_foco(&mut self) {
        if self.antes_de.is_some() {
            self.reposicionar = true;
        }
    }
}

/// O que a lista faz quando chegam mensagens no fim (3.15, MSG-05; W `useScrollManager`, o
/// `watch` das mensagens).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AoChegar {
    /// Vai até o fim, onde a nova está.
    Rolar,
    /// Fica onde está: ir ao fim tiraria a linha "Últimas" da tela.
    Ficar,
    /// Fica onde está, e o botão "Há novas mensagens" aparece.
    AvisarNovas,
}

/// A minha (`minha`) sempre leva ao fim: a pessoa mandou, mesmo de mais acima. A de outra pessoa
/// leva ao fim com a lista a [`PERTO_DO_FIM`] ou menos (a `distancia`, de antes de ela chegar),
/// menos quando isso tiraria da tela a linha "Últimas" (`segura`, [`a_ultimas_segura`]); mais
/// longe, avisa.
pub fn ao_chegar(minha: bool, distancia: f32, segura: bool) -> AoChegar {
    if minha {
        AoChegar::Rolar
    } else if distancia > PERTO_DO_FIM {
        AoChegar::AvisarNovas
    } else if segura {
        AoChegar::Ficar
    } else {
        AoChegar::Rolar
    }
}

/// A linha "Últimas" segura a lista onde está (W o `indicadorTop`; 🆕 `8b43965`): ela está à
/// mostra, com o `topo` (a partir do começo do conteúdo) abaixo do alto da lista rolada
/// `deslocamento`, e a lista no fim (o `fim_do_conteudo` menos a `altura`) a deixaria acima do
/// alto. Já fora da tela, por cima, ela não segura: a que chega leva ao fim normalmente. Quem
/// chama confere antes que a linha ainda conta (a conversa tem não lidas; o
/// `indicadorNaoLidasAtivo` do web).
pub fn a_ultimas_segura(topo: f32, deslocamento: f32, fim_do_conteudo: f32, altura: f32) -> bool {
    let no_fim = (fim_do_conteudo - altura).max(0.0);
    topo >= deslocamento && topo < no_fim
}

/// Como estão as cargas das mensagens (≈ K `carga`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Carga {
    /// A primeira carga (as recentes) terminou, bem ou mal.
    carregou: bool,
    /// A primeira carga falhou com a lista vazia: o texto do erro.
    falha: Option<String>,
    /// Uma carga das anteriores está no caminho.
    anteriores: bool,
    /// A última carga das anteriores não trouxe nada sem chegar ao começo.
    anteriores_falharam: bool,
    /// O começo da conversa já chegou.
    inicio: bool,
    /// A lista pediu as anteriores antes de a primeira carga terminar: vão depois dela (a lista
    /// pede uma vez por quantidade, e a quantidade pode não mudar).
    pedida: bool,
    /// As recentes vêm de novo (a conversa aberta outra vez, 3.13).
    recarregando: bool,
}

/// O que as cargas das mensagens usam (clonável para as tarefas).
#[derive(Clone)]
struct Cargas {
    repositorio: MensagensRepositorio,
    conversa_id: i64,
    servidor: String,
    carga: Arc<Estado<Carga>>,
    mensagens: Arc<Estado<MensagensDoChat>>,
    eventos: Arc<Eventos<EventoDoChat>>,
    /// A lista do banco em dia depois da carga (a releitura vem depois da gravação).
    em_dia: EmDia,
}

impl Cargas {
    /// A primeira carga (as recentes), ou elas de novo ([`ChatViewModel::recarregar`]); depois,
    /// as anteriores que a lista pediu antes. A carga só conta como feita com a lista já relida:
    /// a abertura decide a linha "Últimas" com o que a carga trouxe (3.15).
    async fn recentes(self) {
        let resultado = self.repositorio.carregar_recentes(self.conversa_id).await;
        match resultado {
            Ok(pagina) => {
                self.em_dia.esperar().await;
                let mut pedida = false;
                self.carga.alterar(|c| {
                    c.carregou = true;
                    c.recarregando = false;
                    // De novo, o começo que já tinha chegado continua: as recentes não sabem dele.
                    c.inicio |= pagina.ponta;
                    pedida = std::mem::take(&mut c.pedida);
                });
                if pedida && self.comecar_anteriores() {
                    self.anteriores().await;
                }
            }
            Err(erro) => {
                let texto = self.texto_do_erro(&erro);
                let vazia = self.mensagens.atual().lista.is_empty();
                self.carga.alterar(|c| {
                    c.carregou = true;
                    c.recarregando = false;
                    c.pedida = false;
                    if vazia {
                        c.falha = Some(texto.clone());
                    }
                });
                if !vazia {
                    self.eventos.enviar(EventoDoChat::Erro(texto));
                }
            }
        }
    }

    /// Marca a carga das anteriores como começada, se cabe uma agora (uma de cada vez, depois da
    /// primeira carga e antes do começo da conversa). Antes de a primeira carga terminar, fica
    /// pedida.
    fn comecar_anteriores(&self) -> bool {
        let mut comecar = false;
        self.carga.alterar(|c| {
            if !c.carregou {
                c.pedida = true;
            } else if !(c.anteriores || c.inicio || c.falha.is_some()) {
                c.anteriores = true;
                c.anteriores_falharam = false;
                comecar = true;
            }
        });
        comecar
    }

    /// As anteriores: veio menos que o pedido, a conversa começa ali.
    async fn anteriores(self) {
        let resultado = self.repositorio.carregar_anteriores(self.conversa_id).await;
        let pagina = match resultado {
            Ok(pagina) => Some(pagina),
            Err(erro) => {
                self.eventos.enviar(EventoDoChat::Erro(self.texto_do_erro(&erro)));
                None
            }
        };
        self.carga.alterar(|c| {
            c.anteriores = false;
            match pagina {
                Some(Pagina { ponta: true, .. }) => c.inicio = true,
                // Nada novo sem chegar ao começo (a rede falhou, ou o banco não gravou e já foi ao
                // registro): a lista não pede de novo sozinha.
                Some(Pagina { novas: 0, .. }) | None => c.anteriores_falharam = true,
                Some(_) => {}
            }
        });
    }

    /// Ir para a mensagem `mensagem_id` (7.8): depois da primeira carga, ela no banco (o contexto e,
    /// se preciso, as páginas até ela), e a tela vai até ela com a lista em dia; a que não está no
    /// contexto vira o erro do web, e a rede que falhou, o texto dela, na faixa do chat.
    async fn ir_para(self, mensagem_id: i64) {
        let mut carga = self.carga.assinar();
        if carga.wait_for(|c| c.carregou).await.is_err() {
            return;
        }
        match self.repositorio.trazer_ate(self.conversa_id, mensagem_id).await {
            Ok(true) => {
                self.em_dia.esperar().await;
                self.eventos.enviar(EventoDoChat::IrPara(mensagem_id));
            }
            Ok(false) => self.eventos.enviar(EventoDoChat::Erro(nao_localizada())),
            Err(erro) => self.eventos.enviar(EventoDoChat::Erro(self.texto_do_erro(&erro))),
        }
    }

    fn texto_do_erro(&self, erro: &ErroApi) -> String {
        mensagens::erro_api(erro, &self.servidor)
    }
}

/// O que chega de fora da conversa para o cabeçalho.
#[derive(Debug, Clone, Default)]
pub struct Arredores {
    /// Os ids dos bots entre os contatos (2.27).
    pub bots: HashSet<i64>,
    pub presencas: HashMap<i64, PresencaContato>,
    /// Quem está com esta conversa aberta agora (2.21).
    pub presentes: HashSet<i64>,
    /// Os participantes do grupo (`None` antes de chegarem).
    pub membros: Option<Vec<MembroConversa>>,
    pub atividade: AtividadeNaConversa,
    /// As permissões de uso de ligar (2.20).
    pub pode_chamada_de_voz: bool,
    pub pode_chamada_de_video: bool,
    /// A permissão de uso `compartilhar_tela` (só o cliente confere, doc 01 §9).
    pub pode_compartilhar_tela: bool,
}

/// O cabeçalho de `conversa`, com `agora` e o `fuso` de cada instante (o "visto por último").
pub fn montar_cabecalho(
    conversa: &Conversa,
    arredores: &Arredores,
    agora: OffsetDateTime,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> CabecalhoDoChat {
    let grupo = conversa.tipo == TipoConversa::Grupo;
    let outro = conversa.destinatario_id.filter(|_| !grupo);
    let com_bot = conversa.com_bot(&arredores.bots);
    let atividade = &arredores.atividade;
    let (nomes, gravando) = if atividade.gravando.is_empty() {
        (&atividade.digitando, false)
    } else {
        (&atividade.gravando, true)
    };
    let subtitulo = if !nomes.is_empty() {
        SubtituloDoChat::Atividade {
            nomes: nomes.clone(),
            gravando,
        }
    } else if grupo {
        match &arredores.membros {
            Some(membros) if !membros.is_empty() => {
                SubtituloDoChat::Membros(membros.iter().map(|m| m.nome.clone()).collect())
            }
            _ => SubtituloDoChat::Nenhum,
        }
    } else {
        let presenca = outro.map(|id| {
            subtitulo_presenca(
                arredores.presencas.get(&id),
                arredores.presentes.contains(&id),
                agora,
                fuso,
            )
        });
        match presenca {
            None | Some(SubtituloPresenca::Nenhum) => SubtituloDoChat::Nenhum,
            Some(presenca) => SubtituloDoChat::Presenca(presenca),
        }
    };
    CabecalhoDoChat {
        titulo: conversa.titulo(),
        emoji: conversa.emoji.clone().filter(|e| !e.trim().is_empty()),
        foto: conversa
            .avatar_url
            .as_ref()
            .and_then(crate::telas::dados_do_grupo::identificador_da_imagem),
        grupo,
        presenca: outro
            .map(|id| Presenca::de(arredores.presencas.get(&id)))
            .unwrap_or_default(),
        com_bot,
        subtitulo,
        chamada_de_voz: arredores.pode_chamada_de_voz && !com_bot,
        chamada_de_video: arredores.pode_chamada_de_video && !com_bot,
        compartilhar_tela: arredores.pode_chamada_de_video && arredores.pode_compartilhar_tela && !com_bot,
    }
}

/// O que só o ViewModel muda: os participantes, a postagem que o campo responde, a mensagem que ele
/// responde (7.4, inteira: a otimista leva a citação) e os arquivos da faixa do campo.
#[derive(Debug, Clone, Default, PartialEq)]
struct Controle {
    membros: Option<Vec<MembroConversa>>,
    respondendo: Option<RespostaAPostagem>,
    /// A postagem nova (7.20): o título digitado na faixa (vazio: sem título).
    postando: Option<String>,
    citando: Option<Mensagem>,
    /// A do "Responder no privado" (7.22), inteira: a otimista leva os conteúdos dela.
    encaminhando: Option<Mensagem>,
    /// O "+" › "Confirmar leitura" (7.19): a próxima mensagem pede a confirmação.
    confirmando: Option<confirmacao::ConfirmacaoNoCampo>,
    anexos: Vec<AnexoNoCampo>,
}

pub struct ChatViewModel {
    nucleo: Nucleo,
    conversa_id: i64,
    estado: Arc<Estado<EstadoDoChat>>,
    eventos: Arc<Eventos<EventoDoChat>>,
    mensagens: Arc<Estado<MensagensDoChat>>,
    /// As cargas das mensagens (`None` sem o banco: não há onde guardar, e a lista fica vazia).
    cargas: Option<Cargas>,
    /// A lista do banco desta conversa, enquanto o chat vive.
    _observacao: Option<Observacao>,
    /// Os textos para a fila de envio, na ordem em que a pessoa mandou (uma tarefa só os põe na
    /// fila, um de cada vez). `None` sem o banco: não há fila.
    envios: Option<mpsc::UnboundedSender<ParaEnviar>>,
    /// As escolhas do diálogo de arquivos (4.3) e os arquivos soltos sobre a conversa (4.14), na
    /// ordem: uma tarefa as descreve e põe na faixa, uma de cada vez.
    escolhas: mpsc::UnboundedSender<String>,
    /// Os participantes, a postagem que o campo responde (3.18) e os arquivos da faixa (4.3).
    controle: Arc<Estado<Controle>>,
    /// As respostas do "Ver todas" que já vieram (3.18).
    todas_as_respostas: Arc<Estado<TodasAsRespostas>>,
    /// A chave do resumo de cada postagem cujas respostas já foram (ou estão indo) buscar: a mesma
    /// não vai de novo; a que falhou sai e vai no próximo pedido.
    respostas_pedidas: Arc<Mutex<HashMap<i64, ChaveDasRespostas>>>,
    /// O aviso de que estou digitando (3.17).
    digitando: AvisoDeDigitando,
    tarefas: Vec<tokio::task::AbortHandle>,
    /// O "Ir para a mensagem" no caminho (7.8): o novo para o anterior.
    salto: Mutex<Option<tokio::task::AbortHandle>>,
    /// O rascunho da conversa (7.18). `None` sem o banco: não há onde guardar.
    rascunho: Option<rascunho::RascunhoDoChat>,
}

impl ChatViewModel {
    /// A conversa `conversa_id` aberta: ela vira a aberta no núcleo, o cabeçalho começa a juntar o
    /// que mostra, e as mensagens chegam (as do banco e as recentes do servidor).
    pub fn new(nucleo: Nucleo, conversa_id: i64) -> Self {
        nucleo.definir_conversa_aberta(Some(conversa_id));
        let controle = Arc::new(Estado::new(Controle::default()));
        let estado = Arc::new(Estado::new(EstadoDoChat::default()));
        let eventos = Arc::new(Eventos::new());
        let eu = nucleo.usuario().borrow().unwrap_or_default();
        // O tipo não muda; a conversa aberta pela lista (ou pela "Nova conversa") já está nela.
        let grupo = nucleo
            .conversas()
            .atuais()
            .iter()
            .any(|c| c.id == conversa_id && c.tipo == TipoConversa::Grupo);
        let mensagens = Arc::new(Estado::new(MensagensDoChat {
            eu,
            grupo,
            carregando: nucleo.mensagens().is_some(),
            ..MensagensDoChat::default()
        }));
        let carga = Arc::new(Estado::new(Carga {
            // Sem o banco, nada a carregar.
            carregou: nucleo.mensagens().is_none(),
            ..Carga::default()
        }));
        let observacao = nucleo.mensagens().map(|r| r.observar(conversa_id));
        let cargas = nucleo
            .mensagens()
            .zip(observacao.as_ref())
            .map(|(repositorio, observacao)| Cargas {
                repositorio: repositorio.clone(),
                conversa_id,
                servidor: nome_do_servidor(&nucleo),
                carga: Arc::clone(&carga),
                mensagens: Arc::clone(&mensagens),
                eventos: Arc::clone(&eventos),
                em_dia: observacao.em_dia(),
            });
        let todas_as_respostas = Arc::new(Estado::new(TodasAsRespostas::default()));
        let juntar_mensagens = nucleo.rt().spawn(juntar_as_mensagens(
            Listas {
                lista: observacao.as_ref().map(Observacao::assinar),
                respostas: observacao.as_ref().map(Observacao::assinar_respostas),
                todas: todas_as_respostas.assinar(),
            },
            carga.assinar(),
            (eu, grupo),
            Arc::clone(&mensagens),
        ));
        let primeira_carga = cargas.clone().map(|c| nucleo.rt().spawn(c.recentes()).abort_handle());
        let fontes = Fontes {
            conversas: nucleo.conversas().assinar(),
            contatos: nucleo.contatos().map(|c| c.assinar_outros()),
            controle: controle.assinar(),
            presencas: nucleo.sincronizacao().map(|s| s.presenca().presencas().assinar()),
            presentes: nucleo.sincronizacao().map(|s| s.presenca().presentes().assinar()),
            digitando: nucleo.sincronizacao().map(|s| s.presenca().digitando().assinar()),
            gravando: nucleo.sincronizacao().map(|s| s.presenca().gravando().assinar()),
            permissoes: nucleo.permissoes().de_uso().assinar(),
        };
        let juntar = nucleo.rt().spawn(juntar(
            nucleo.clone(),
            conversa_id,
            fontes,
            Arc::clone(&controle),
            Arc::clone(&estado),
            Arc::clone(&eventos),
        ));
        // Quem está com a conversa aberta agora; depois, os WS 63 (2.21).
        if let Some(sync) = nucleo.sincronizacao() {
            let presenca = sync.presenca().clone();
            nucleo.rt().spawn(async move {
                presenca.carregar_presentes(conversa_id).await;
            });
        }
        let ouvir = nucleo.rt().spawn(ouvir_o_socket(
            nucleo.clone(),
            conversa_id,
            nucleo.tempo_real().assinar(),
            Arc::clone(&controle),
        ));
        let mut tarefas = vec![
            juntar.abort_handle(),
            ouvir.abort_handle(),
            juntar_mensagens.abort_handle(),
        ];
        tarefas.extend(primeira_carga);
        let mut envios = None;
        if let Some(envio) = nucleo.envio() {
            let (fila, textos) = mpsc::unbounded_channel();
            envios = Some(fila);
            let por = nucleo
                .rt()
                .spawn(por_na_fila(envio.clone(), conversa_id, textos, Arc::clone(&eventos)));
            let recusas = nucleo
                .rt()
                .spawn(ouvir_as_recusas(envio.recusas(), conversa_id, Arc::clone(&eventos)));
            tarefas.extend([por.abort_handle(), recusas.abort_handle()]);
        }
        let (escolhas, escolhidos) = mpsc::unbounded_channel();
        let faixa = nucleo.rt().spawn(por_na_faixa(
            nucleo.clone(),
            escolhidos,
            Arc::clone(&controle),
            Arc::clone(&eventos),
        ));
        tarefas.push(faixa.abort_handle());
        // O rascunho volta ao campo, e cada mudança dele é gravada (7.18).
        let rascunho = rascunho::RascunhoDoChat::novo(&nucleo, conversa_id, &controle);
        tarefas.extend(rascunho.as_ref().map(|r| r.iniciar(Arc::clone(&eventos))));
        let digitando = AvisoDeDigitando::da_conversa(nucleo.rt().clone(), nucleo.api().clone(), conversa_id);
        Self {
            nucleo,
            conversa_id,
            estado,
            eventos,
            mensagens,
            cargas,
            _observacao: observacao,
            envios,
            escolhas,
            controle,
            todas_as_respostas,
            respostas_pedidas: Arc::default(),
            digitando,
            tarefas,
            salto: Mutex::new(None),
            rascunho,
        }
    }

    /// O Enter (ou o botão) no campo (3.9): o `texto` vai para a fila de envio, e a otimista entra
    /// na lista pelo banco, antes da rede. Só espaços não vai (o `EnvioMensagens` confere). O aviso
    /// de digitando pendente não sai, e o próximo sai na hora (W `limparDigitandoConversaAtiva`).
    ///
    /// Com a faixa "Respondendo à postagem de …" (3.18), o texto vai como resposta dela, e a faixa
    /// sai (W `postagemRespondendo.value = null`).
    ///
    /// Os arquivos da faixa do campo (4.3) vão na mesma mensagem, depois do texto e na ordem da
    /// faixa (até a decisão do FC-416; o encaminhamento e a figurinha entram antes deles quando
    /// chegarem), e a faixa esvazia. Só arquivos, sem texto, também vai. Sem texto e sem arquivo,
    /// nada acontece.
    ///
    /// O rascunho da conversa sai do banco na hora (7.18; W `limparCampo`).
    pub fn enviar(&self, texto: String) {
        self.mandar(texto, None, None);
    }

    /// O campo rico (ENV-21, ENV-28; W `enviarBlocos`): as `partes` do campo na ordem (os trechos e
    /// as peças: os arquivos, o código e a figurinha), como o [`enviar`](Self::enviar) (as faixas da
    /// postagem, da citação, da confirmação e do encaminhamento vão juntas, e o rascunho sai); com
    /// `quando`, a agendada (7.24). Os arquivos do estado (`anexos`) saem dele sem ir: o que vai é o
    /// que está no campo. Só um trecho de texto vai como o [`enviar`](Self::enviar).
    pub fn enviar_o_campo(&self, partes: Vec<ParteDoEnvio>, quando: Option<OffsetDateTime>) {
        if quando.is_some() && self.controle.atual().respondendo.is_some() {
            return;
        }
        let texto = partes
            .iter()
            .filter_map(|p| match p {
                ParteDoEnvio::Texto(t) => Some(t.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        self.mandar(texto, quando, Some(partes));
    }

    /// O "Agendar" da janela "Agendar mensagem" (7.24, FC-514, ENV-13; W `enviarAgendada`; K
    /// `ChatViewModel.agendar`): a mesma mensagem do [`enviar`](Self::enviar) (o texto, os arquivos
    /// da faixa e a citação), com o `visivel_em` em `quando` (a janela já conferiu o intervalo). Ela
    /// fica fora do chat, no relógio ao lado do microfone, até a hora. Com a faixa da resposta de
    /// postagem, nada vai: o servidor recusa a agendada (o botão nem aparece).
    pub fn agendar(&self, texto: String, quando: OffsetDateTime) {
        if self.controle.atual().respondendo.is_some() {
            return;
        }
        self.mandar(texto, Some(quando), None);
    }

    /// O "Cancelar" da lista "Mensagens agendadas", já confirmado (7.24, ENV-14; W
    /// `MensagensAgendadasModal.cancelar`; K `ChatViewModel.cancelarAgendada`): o `DELETE
    /// /mensagem`, e o servidor a apaga de vez (ninguém a viu; doc 01 §10.9), e ela sai da lista
    /// quando a resposta chega ([`MensagensRepositorio::ocultar`]). A que ainda está na fila (o id
    /// local) só sai da fila, como o "Apagar". A recusa vira o aviso "Não foi possível cancelar",
    /// com o texto do servidor (W).
    pub fn cancelar_agendada(&self, mensagem_id: i64) {
        let atual = self.mensagens.atual();
        let Some(mensagem) = atual.agendadas.iter().find(|m| m.id == mensagem_id) else {
            return;
        };
        if mensagem.remetente_id != atual.eu {
            return;
        }
        if mensagem_id <= 0 {
            self.apagar(mensagem_id);
            return;
        }
        let Some(repositorio) = self.nucleo.mensagens().cloned() else {
            return;
        };
        let (conversa_id, eventos, servidor, conversas) = (
            self.conversa_id,
            Arc::clone(&self.eventos),
            nome_do_servidor(&self.nucleo),
            self.nucleo.conversas().clone(),
        );
        self.nucleo.rt().spawn(async move {
            match repositorio.ocultar(conversa_id, mensagem_id).await {
                Ok(()) => {
                    if let Err(erro) = conversas.atualizar().await {
                        tracing::debug!(conversa_id, erro = %erro.para_registro(), "a lista não foi relida depois de cancelar");
                    }
                }
                Err(erro) => eventos.enviar(EventoDoChat::Aviso {
                    titulo: aylis::tr("Não foi possível cancelar"),
                    mensagem: mensagens::erro_api(&erro, &servidor),
                }),
            }
        });
    }

    /// O [`enviar`](Self::enviar) e o [`agendar`](Self::agendar): com `visivel_em`, a agendada.
    fn mandar(&self, texto: String, visivel_em: Option<OffsetDateTime>, partes: Option<Vec<ParteDoEnvio>>) {
        let atual = self.controle.atual();
        let com_texto = !texto.trim().is_empty();
        // O campo rico: as peças contam (e os arquivos do estado ficam de fora).
        // Mais de uma parte (o código é um texto só dele) também vai em partes.
        let com_pecas = partes
            .as_ref()
            .is_some_and(|p| p.len() > 1 || p.iter().any(|p| !matches!(p, ParteDoEnvio::Texto(_))));
        let com_arquivos = if partes.is_some() {
            com_pecas
        } else {
            !atual.anexos.is_empty()
        };
        // A do "Responder no privado" (7.22) pode ir sem texto: leva os conteúdos dela (K
        // `encaminhando`).
        if !com_texto && !com_arquivos && atual.encaminhando.is_none() {
            return;
        }
        self.digitando.reiniciar();
        if let Some(rascunho) = &self.rascunho {
            rascunho.enviou();
        }
        let (mut postagem_id, mut citada, mut postagem, mut encaminhada) = (None, None, None, None);
        let mut confirmando = None;
        let mut anexos = Vec::new();
        if atual.respondendo.is_some()
            || atual.citando.is_some()
            || atual.postando.is_some()
            || atual.encaminhando.is_some()
            || atual.confirmando.is_some()
            || !atual.anexos.is_empty()
        {
            // Tirados de uma vez: a escolha que chega agora fica para a próxima mensagem. A faixa
            // da postagem nova (7.20) sai com o título: esta mensagem vira a postagem. A da
            // confirmação (7.19) sai também: esta mensagem pede a confirmação.
            self.controle.alterar(|c| {
                postagem_id = c.respondendo.take().map(|r| r.postagem_id);
                citada = c.citando.take();
                postagem = c.postando.take();
                encaminhada = c.encaminhando.take();
                confirmando = c.confirmando.take();
                anexos = std::mem::take(&mut c.anexos).into_iter().map(|a| a.anexo).collect();
            });
        }
        if partes.is_some() {
            // O que vai é o que está no campo (os do estado que saíram do texto não vão).
            anexos.clear();
        }
        // Só um trecho de texto: o caminho de sempre.
        let partes = partes.filter(|_| com_pecas);
        let confirmacao =
            confirmando.map(|pedido| confirmacao::pedido_ao_servidor(&self.nucleo, atual.membros.as_deref(), pedido));
        if let Some(envios) = &self.envios {
            // Fechado, o chat já foi: não há a quem mandar.
            let _ = envios.send(ParaEnviar {
                texto,
                postagem,
                postagem_id,
                citada,
                encaminhada,
                anexos,
                legenda_depois: false,
                visivel_em,
                confirmacao,
                partes,
            });
        }
    }

    /// A figurinha `id` escolhida no seletor (7.13, FC-509, ENV-04; W `escolherFigurinha` com o
    /// campo vazio; K `SeletorDeFigurinhas`): vai na hora, sozinha, pela fila (a otimista aparece
    /// antes da rede). Com a faixa da postagem (3.18) ou a da citação (7.4), vai como resposta, e a
    /// faixa sai. O texto do campo fica onde está: o campo do desktop não é rico (IR-30), e a
    /// figurinha não entra no meio do texto como no web. Sem a permissão `figurinha`, nada vai.
    pub fn enviar_figurinha(&self, id: &str) {
        if !self.nucleo.permissoes().de_uso().atual().pode(codigo::FIGURINHA) {
            return;
        }
        let Some(envio) = self.nucleo.envio().cloned() else {
            return;
        };
        let (mut postagem_id, mut citada, mut confirmando) = (None, None, None);
        let atual = self.controle.atual();
        if atual.respondendo.is_some() || atual.citando.is_some() || atual.confirmando.is_some() {
            self.controle.alterar(|c| {
                postagem_id = c.respondendo.take().map(|r| r.postagem_id);
                citada = c.citando.take();
                // A faixa da confirmação (7.19): a figurinha pede a confirmação.
                confirmando = c.confirmando.take();
            });
        }
        let confirmacao =
            confirmando.map(|pedido| confirmacao::pedido_ao_servidor(&self.nucleo, atual.membros.as_deref(), pedido));
        let envio = envio.com_confirmacao(confirmacao);
        let (conversa_id, figurinha, eventos) = (self.conversa_id, id.to_owned(), Arc::clone(&self.eventos));
        self.nucleo.rt().spawn(async move {
            match envio
                .enviar_figurinha(conversa_id, postagem_id, citada.as_ref(), &figurinha)
                .await
            {
                Ok(_) | Err(ErroEnvio::Vazia | ErroEnvio::SemSessao) => {}
                Err(erro) => {
                    tracing::warn!(conversa_id, ?erro, "a figurinha não entrou na fila de envio");
                    eventos.enviar(EventoDoChat::NaoEnviada(None));
                }
            }
        });
    }

    /// O "Enviar" da janela "Inserir código" (7.29, FC-515, ENV-10; W `onEnviarCodigo`, o
    /// `enviarBlocos([{ texto: blocoDeCodigo(payload) }])`): o `bloco` cercado vai na hora, sozinho,
    /// pela fila, e o que está no campo (o texto, os arquivos e as peças da faixa) fica lá. Com a
    /// faixa da postagem (3.18), a da citação (7.4) ou a da confirmação (7.19), vai com ela, e a
    /// faixa sai, como a figurinha. O bloco vazio não vai.
    pub fn enviar_codigo(&self, bloco: String) {
        if bloco.trim().is_empty() {
            return;
        }
        let Some(envio) = self.nucleo.envio().cloned() else {
            return;
        };
        let (mut postagem_id, mut citada, mut confirmando) = (None, None, None);
        let atual = self.controle.atual();
        if atual.respondendo.is_some() || atual.citando.is_some() || atual.confirmando.is_some() {
            self.controle.alterar(|c| {
                postagem_id = c.respondendo.take().map(|r| r.postagem_id);
                citada = c.citando.take();
                confirmando = c.confirmando.take();
            });
        }
        let confirmacao =
            confirmando.map(|pedido| confirmacao::pedido_ao_servidor(&self.nucleo, atual.membros.as_deref(), pedido));
        let envio = envio.com_confirmacao(confirmacao);
        let (conversa_id, eventos) = (self.conversa_id, Arc::clone(&self.eventos));
        self.nucleo.rt().spawn(async move {
            let posta = match (postagem_id, citada) {
                (Some(postagem_id), _) => envio.responder_postagem(conversa_id, postagem_id, &bloco).await,
                (None, Some(citada)) => {
                    envio
                        .responder_mensagem(conversa_id, &citada, &bloco, Vec::new(), false)
                        .await
                }
                (None, None) => envio.enviar_texto(conversa_id, &bloco).await,
            };
            match posta {
                Ok(_) | Err(ErroEnvio::Vazia | ErroEnvio::SemSessao) => {}
                Err(erro) => {
                    tracing::warn!(conversa_id, ?erro, "o código não entrou na fila de envio");
                    eventos.enviar(EventoDoChat::NaoEnviada(None));
                }
            }
        });
    }

    /// O caminho das gravações de voz (4.9) e das fotos da câmera (4.24) deste chat até a fila de
    /// envio.
    pub fn enviador_de_capturas(&self) -> EnviadorDeCapturas {
        EnviadorDeCapturas {
            envios: self.envios.clone(),
            controle: Arc::clone(&self.controle),
            eventos: Arc::clone(&self.eventos),
            nucleo: self.nucleo.clone(),
        }
    }

    /// Os arquivos escolhidos no diálogo (4.3), com os caminhos juntados pelo Aylis
    /// ([`caminhos_do_dialogo`]): uma tarefa os descreve fora da tela e os põe no fim da faixa do
    /// campo, na ordem, menos os que ficam de fora ([`escolher_os_anexos`], com o motivo na faixa
    /// de erro). As miniaturas das imagens chegam depois.
    pub fn anexar_do_dialogo(&self, juntos: String) {
        // Fechado, o chat já foi.
        let _ = self.escolhas.send(juntos);
    }

    /// Os arquivos soltos sobre a conversa (4.14, GER-04; W `handleFilesDropped`, no `App.vue`),
    /// com os caminhos juntados com `;` pela zona de soltar do Aylis, como os do diálogo: o mesmo
    /// caminho até a faixa do campo, na mesma fila, sem enviar. A ordem de chegada fica.
    pub fn anexar_soltos(&self, juntos: String) {
        let _ = self.escolhas.send(juntos);
    }

    /// Os arquivos colados no campo (4.15, FC-412; W `inserirArquivos`, no `aoColarNoChat`): os
    /// copiados no Explorer e a captura de tela gravada no cache. Caminhos absolutos, juntados com
    /// `;` como os do diálogo ([`caminhos_do_dialogo`] os separa de volta): o mesmo caminho até a
    /// faixa, na mesma fila, sem enviar.
    pub fn anexar_colados(&self, caminhos: Vec<PathBuf>) {
        let juntos: Vec<String> = caminhos.iter().map(|c| c.display().to_string()).collect();
        let _ = self.escolhas.send(juntos.join(";"));
    }

    /// O "Remover" do arquivo `caminho` da faixa do campo (4.3).
    pub fn remover_anexo(&self, caminho: &Path) {
        if self.controle.atual().anexos.iter().any(|a| a.anexo.caminho == caminho) {
            self.controle
                .alterar(|c| c.anexos.retain(|a| a.anexo.caminho != caminho));
        }
    }

    /// "Responder à postagem" (3.18, MSG-22; W `responderPostagem`): a próxima mensagem do campo
    /// vai para baixo da `postagem`, e a faixa "Respondendo à postagem de …" aparece acima do
    /// campo. A minha ainda saindo (sem id do servidor) não recebe resposta. A citação de uma
    /// mensagem (7.4) sai: uma faixa ou a outra.
    pub fn responder_postagem(&self, postagem: &Mensagem) {
        if let Some(resposta) = RespostaAPostagem::da(postagem) {
            self.controle.alterar(|c| {
                c.respondendo = Some(resposta);
                c.citando = None;
                // A faixa da postagem nova (7.20) sai: uma ou a outra (K `CampoPostagem`).
                c.postando = None;
                c.encaminhando = None;
            });
        }
    }

    /// O × da faixa (3.18): a próxima mensagem volta ao fluxo.
    pub fn nao_responder_postagem(&self) {
        if self.controle.atual().respondendo.is_some() {
            self.controle.alterar(|c| c.respondendo = None);
        }
    }

    /// O "Responder" do menu da mensagem `mensagem_id` (7.4, FC-502, ENV-06; W `responderMensagem`,
    /// K `ChatViewModel.responder`): a próxima mensagem do campo (o texto, os arquivos, a gravação,
    /// a foto da câmera) vai como resposta a ela, e a faixa com a citação aparece acima do campo. Só
    /// na que abre o menu ([`acoes::abre_o_menu`]: o id do servidor, sem ser oculta nem ligação) e
    /// com a permissão `responder`. A faixa "Respondendo à postagem de …" sai (K `responder`).
    pub fn responder(&self, mensagem_id: i64) {
        let lista = self.mensagens.atual().lista;
        let Some(mensagem) = lista.iter().find(|m| m.id == mensagem_id) else {
            return;
        };
        if !acoes::abre_o_menu(mensagem) || !self.estado.atual().acoes.responder {
            return;
        }
        let mensagem = mensagem.clone();
        self.controle.alterar(|c| {
            c.respondendo = None;
            c.citando = Some(mensagem);
            c.encaminhando = None;
        });
    }

    /// O × "Cancelar resposta" e o Esc do campo (7.4): a próxima mensagem vai sem a citação (nem
    /// a encaminhada do "Responder no privado", 7.22: a mesma faixa, W `cancelarResposta`).
    pub fn nao_responder(&self) {
        let atual = self.controle.atual();
        if atual.citando.is_some() || atual.encaminhando.is_some() {
            self.controle.alterar(|c| {
                c.citando = None;
                c.encaminhando = None;
            });
        }
    }

    /// O "Responder no privado" do menu da mensagem `mensagem_id` deste grupo (7.22, FC-512,
    /// ENV-07; W `responderNoPrivado`; K `ChatViewModel.responderNoPrivado`): a direta com quem a
    /// mandou é achada (ou criada, W `obterOuCriarConversaDireta`) fora da tela, e o chat passa
    /// para ela com a mensagem pendente como encaminhada ([`EventoDoChat::NoPrivado`]; lá,
    /// [`trazer_do_grupo`](Self::trazer_do_grupo)). Só no grupo, na de outra pessoa que abre o
    /// menu ([`acoes::responde_no_privado`]) e com as permissões `responder` e `encaminhar`.
    ///
    /// - os tipos copiados precisam da permissão de cada um, como o "Encaminhar" (S28: o servidor
    ///   só confere o `encaminhar`): sem ela, o aviso "Erro ao encaminhar mensagem" com o que
    ///   falta, e a direta não abre. A original sem nada que se copie (a votação) vai só com o
    ///   comentário;
    /// - a direta que não sai vira o aviso "Não foi possível responder no privado", com o texto
    ///   do servidor.
    pub fn responder_no_privado(&self, mensagem_id: i64) {
        let lista = self.mensagens.atual().lista;
        let Some(mensagem) = lista.iter().find(|m| m.id == mensagem_id) else {
            return;
        };
        let eu = self.nucleo.usuario().borrow().unwrap_or_default();
        if !acoes::responde_no_privado(mensagem, eu, self.grupo(), self.estado.atual().acoes) {
            return;
        }
        let conteudos = conteudos_para_encaminhar(&mensagem.conteudos);
        if !conteudos.is_empty()
            && let Err(recusa) = conferir_o_encaminhar(&self.nucleo.permissoes().de_uso().atual(), &conteudos)
        {
            self.eventos.enviar(EventoDoChat::Aviso {
                titulo: aylis::tr("Erro ao encaminhar mensagem"),
                mensagem: encaminhar::texto_da_recusa(&recusa),
            });
            return;
        }
        let (remetente_id, conversas, eventos, servidor) = (
            mensagem.remetente_id,
            self.nucleo.conversas().clone(),
            Arc::clone(&self.eventos),
            nome_do_servidor(&self.nucleo),
        );
        let titulo = aylis::tr("Não foi possível responder no privado");
        self.nucleo.rt().spawn(async move {
            match conversas.obter_ou_criar_direta(remetente_id).await {
                Ok(conversa_id) => eventos.enviar(EventoDoChat::NoPrivado {
                    conversa_id,
                    mensagem_id,
                }),
                Err(ErroDaDireta::SemSessao) => {}
                Err(ErroDaDireta::Api(erro) | ErroDaDireta::Incompleta { erro, .. }) => {
                    eventos.enviar(EventoDoChat::Aviso {
                        titulo,
                        mensagem: mensagens::erro_api(&erro, &servidor),
                    });
                }
            }
        });
    }

    /// A `mensagem` do grupo chega a esta direta pelo "Responder no privado" (7.22; W a
    /// `mensagemRespondendo` com a `Encaminhada`): a faixa "Encaminhando de <remetente>" aparece
    /// acima do campo, e a próxima mensagem leva os conteúdos dela antes do comentário (pode ir
    /// sem texto). A citação e a resposta à postagem saem: uma faixa por vez. A minha ainda
    /// saindo (sem o id do servidor) não vale.
    pub fn trazer_do_grupo(&self, mensagem: Mensagem) {
        if mensagem.id <= 0 {
            return;
        }
        self.controle.alterar(|c| {
            c.respondendo = None;
            c.citando = None;
            c.encaminhando = Some(mensagem);
        });
    }

    /// O "Ver todas as N" da `postagem` (3.18; W `alternarTodas`, que relê a cada vez que abre):
    /// as respostas dela vão ser buscadas de novo, mesmo que já tenham vindo.
    pub fn abrir_as_respostas(&self, postagem: &Mensagem) {
        self.travar_as_pedidas().remove(&postagem.id);
        self.buscar_as_respostas(postagem);
    }

    /// As respostas da `postagem` com o "Ver todas" aberto (3.18; `GET /postagem/respostas`), fora
    /// da thread da tela. A tela pede a cada vez que preenche a linha; só vai quando o resumo dela
    /// mudou desde a última busca (uma resposta nova, a minha que foi): a mesma chave não vai de
    /// novo, e a que falhou vai no próximo pedido. Até virem, ficam as 2 últimas do resumo.
    pub fn buscar_as_respostas(&self, postagem: &Mensagem) {
        let (Some(chave), Some(mensagens)) = (chave_das_respostas(postagem), self.nucleo.mensagens().cloned()) else {
            return;
        };
        let postagem_id = postagem.id;
        if postagem_id <= 0 || self.travar_as_pedidas().insert(postagem_id, chave) == Some(chave) {
            return;
        }
        let (conversa_id, todas, pedidas) = (
            self.conversa_id,
            Arc::clone(&self.todas_as_respostas),
            Arc::clone(&self.respostas_pedidas),
        );
        self.nucleo.rt().spawn(async move {
            match mensagens.respostas_da_postagem(conversa_id, postagem_id).await {
                Ok(lista) => todas.alterar(|t| {
                    Arc::make_mut(t).insert(postagem_id, Arc::new(lista));
                }),
                Err(erro) => {
                    tracing::debug!(conversa_id, postagem_id, erro = %erro.para_registro(), "as respostas da postagem não vieram");
                    let mut pedidas = pedidas.lock().unwrap_or_else(PoisonError::into_inner);
                    if pedidas.get(&postagem_id) == Some(&chave) {
                        pedidas.remove(&postagem_id);
                    }
                }
            }
        });
    }

    fn travar_as_pedidas(&self) -> std::sync::MutexGuard<'_, HashMap<i64, ChaveDasRespostas>> {
        self.respostas_pedidas.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// O texto do campo mudou para `texto` (3.17, ENV-15): com algo além de espaços, os outros
    /// sabem que estou digitando (no máximo um aviso a cada 2,5 s; K `aoDigitar`). O campo que
    /// esvazia não avisa.
    pub fn ao_digitar(&self, texto: &str) {
        if !texto.trim().is_empty() {
            self.digitando.avisar();
        }
    }

    /// O campo mudou (o digitado, a menção escolhida ou colada): `texto` é o dele com as menções
    /// no formato do servidor (`@[Nome](id)`). O rascunho da conversa acompanha (7.18).
    pub fn ao_mudar_o_campo(&self, texto: String) {
        if let Some(rascunho) = &self.rascunho {
            rascunho.campo_mudou(texto);
        }
    }

    /// A minha reação `emoji` na mensagem `mensagem_id`, posta ou tirada (7.3, FC-501, ENV-17; W
    /// `MessageList.reagir`; K `ChatViewModel.reagir`): o menu, a barra, a lista "Mais emojis", os
    /// chips e o "+N". A tela mostra na hora (o banco, [`MensagensRepositorio::reagir`]).
    ///
    /// - só na que tem o id do servidor e não está oculta, com a permissão `reagir` (o chip sem ela
    ///   não alterna, como o Kotlin);
    /// - o 6º emoji meu não vai: o aviso "Não foi possível reagir", com o texto do web, antes da
    ///   otimista;
    /// - a recusa do servidor desfaz a reação e vira o mesmo aviso, com o texto dele.
    pub fn reagir(&self, mensagem_id: i64, emoji: String) {
        let lista = self.mensagens.atual().lista;
        let Some(mensagem) = lista.iter().find(|m| m.id == mensagem_id) else {
            return;
        };
        if mensagem_id <= 0 || mensagem.oculta() || !emoji_aceito(&emoji) || !self.estado.atual().acoes.reagir {
            return;
        }
        let titulo = aylis::tr("Não foi possível reagir");
        if !pode_reagir(&mensagem.reacoes, &emoji) {
            self.eventos.enviar(EventoDoChat::Aviso {
                titulo,
                mensagem: aylis::tr("Você já reagiu com 5 emojis nesta mensagem."),
            });
            return;
        }
        let (Some(repositorio), Some(sessao)) = (self.nucleo.mensagens().cloned(), self.nucleo.sessao().atual()) else {
            return;
        };
        let (conversa_id, eventos, servidor) = (
            self.conversa_id,
            Arc::clone(&self.eventos),
            nome_do_servidor(&self.nucleo),
        );
        self.nucleo.rt().spawn(async move {
            let eu = (sessao.usuario_id, sessao.nome.as_str());
            let resultado = repositorio
                .reagir(conversa_id, mensagem_id, &emoji, eu, OffsetDateTime::now_utc())
                .await;
            if let Err(erro) = resultado {
                eventos.enviar(EventoDoChat::Aviso {
                    titulo,
                    mensagem: mensagens::erro_api(&erro, &servidor),
                });
            }
        });
    }

    /// O "Ocultar" do menu da minha mensagem `mensagem_id`, já confirmado (7.5, FC-503, ENV-18; W
    /// `MessageList.excluirMensagem`; K `ChatViewModel.ocultar`): o `DELETE /mensagem`, e a bolha
    /// vira "Mensagem oculta" (a agendada que não saiu some) quando a resposta chega
    /// ([`MensagensRepositorio::ocultar`]). Só na minha que abre o menu ([`acoes::abre_o_menu`]) e
    /// com a permissão `ocultar`.
    ///
    /// - deu certo: a lista das conversas é relida (a prévia pode ser esta mensagem; K);
    /// - a recusa vira o aviso "Não foi possível ocultar", com o texto do servidor (W).
    pub fn ocultar(&self, mensagem_id: i64) {
        let atual = self.mensagens.atual();
        let Some(mensagem) = atual.lista.iter().find(|m| m.id == mensagem_id) else {
            return;
        };
        if !acoes::abre_o_menu(mensagem) || mensagem.remetente_id != atual.eu || !self.estado.atual().acoes.ocultar {
            return;
        }
        let Some(repositorio) = self.nucleo.mensagens().cloned() else {
            return;
        };
        let (conversa_id, eventos, servidor, conversas) = (
            self.conversa_id,
            Arc::clone(&self.eventos),
            nome_do_servidor(&self.nucleo),
            self.nucleo.conversas().clone(),
        );
        self.nucleo.rt().spawn(async move {
            match repositorio.ocultar(conversa_id, mensagem_id).await {
                Ok(()) => {
                    if let Err(erro) = conversas.atualizar().await {
                        tracing::debug!(conversa_id, erro = %erro.para_registro(), "a lista não foi relida depois de ocultar");
                    }
                }
                Err(erro) => eventos.enviar(EventoDoChat::Aviso {
                    titulo: aylis::tr("Não foi possível ocultar"),
                    mensagem: mensagens::erro_api(&erro, &servidor),
                }),
            }
        });
    }

    /// "Confirmar leitura" no chip da bolha da mensagem `mensagem_id` (7.19, FC-521, MSG-21; W
    /// `MessageList.confirmarLeitura`; K `ChatViewModel.confirmarLeitura`): o `POST
    /// /mensagem/confirmar`, e o chip vira "Leitura confirmada" com a mensagem relida
    /// ([`MensagensRepositorio::confirmar_leitura`]): a caixa só fica marcada com a resposta (W).
    /// Só na que tem o id do servidor, me pede (`pode_confirmar`) e não está oculta (o servidor
    /// daria 400). A recusa (o 403 de quem saiu da lista, S25; a rede) vira o aviso "Não foi
    /// possível confirmar a leitura", com o texto do servidor (W).
    pub fn confirmar_leitura(&self, mensagem_id: i64) {
        let lista = self.mensagens.atual().lista;
        let Some(mensagem) = lista.iter().find(|m| m.id == mensagem_id) else {
            return;
        };
        let me_pede = mensagem.confirmacao.as_ref().is_some_and(|c| c.pode_confirmar);
        if mensagem_id <= 0 || mensagem.oculta() || !me_pede {
            return;
        }
        let Some(repositorio) = self.nucleo.mensagens().cloned() else {
            return;
        };
        let (conversa_id, eventos, servidor) = (
            self.conversa_id,
            Arc::clone(&self.eventos),
            nome_do_servidor(&self.nucleo),
        );
        self.nucleo.rt().spawn(async move {
            if let Err(erro) = repositorio.confirmar_leitura(conversa_id, mensagem_id).await {
                eventos.enviar(EventoDoChat::Aviso {
                    titulo: aylis::tr("Não foi possível confirmar a leitura"),
                    mensagem: mensagens::erro_api(&erro, &servidor),
                });
            }
        });
    }

    /// "Pedir confirmação de leitura" no menu da minha mensagem `mensagem_id` (7.26, FC-525,
    /// ENV-27; W `MessageList.pedirConfirmacao`; K `ChatViewModel.pedirConfirmacaoDepois`): o `POST
    /// /mensagem/pedir-confirmacao`, e o chip "Aguardando confirmação" aparece com a mensagem
    /// relida ([`MensagensRepositorio::pedir_confirmacao`]). Só na minha que ainda pode pedir
    /// ([`pode_pedir_confirmacao`]: até 24 h) e com a permissão (`acoes.pedir_confirmacao`, que já
    /// tira a direta com bot).
    ///
    /// - na direta, sem a lista (o servidor pede à outra pessoa);
    /// - no grupo, todos os outros membros sem os bots ([`lista_de_confirmacao`], CON-16): o
    ///   "Todos" que o "Quem precisa confirmar" do web traz marcado. A escolha um a um vem da
    ///   janela, pelo [`pedir_confirmacao_de`](Self::pedir_confirmacao_de) (7.19);
    /// - a recusa vira o aviso "Não foi possível pedir a confirmação", com o texto do servidor (W).
    pub fn pedir_confirmacao(&self, mensagem_id: i64) {
        self.pedir_confirmacao_de(mensagem_id, None);
    }

    /// O [`pedir_confirmacao`](Self::pedir_confirmacao) com a `escolha` do "Quem precisa
    /// confirmar" (7.26, ENV-27; W `pedirConfirmacaoDe`): `None`, todos (sem os bots); senão, os
    /// escolhidos, sem os bots. Na direta, a escolha não conta (o servidor pede à outra pessoa).
    pub fn pedir_confirmacao_de(&self, mensagem_id: i64, escolha: Option<Vec<i64>>) {
        let atual = self.mensagens.atual();
        let Some(mensagem) = atual.lista.iter().find(|m| m.id == mensagem_id) else {
            return;
        };
        let agora = OffsetDateTime::now_utc();
        if !pode_pedir_confirmacao(mensagem, atual.eu, agora) || !self.estado.atual().acoes.pedir_confirmacao {
            return;
        }
        let Some(repositorio) = self.nucleo.mensagens().cloned() else {
            return;
        };
        let usuarios = if atual.grupo {
            let outros: Vec<i64> = self
                .controle
                .atual()
                .membros
                .unwrap_or_default()
                .iter()
                .map(|m| m.usuario_id)
                .filter(|&id| id != atual.eu)
                .collect();
            let bots = ids_dos_bots(&self.nucleo.contatos().map(|c| c.outros()).unwrap_or_default());
            lista_de_confirmacao(escolha.as_deref(), &outros, &bots)
        } else {
            None
        };
        let (conversa_id, eventos, servidor) = (
            self.conversa_id,
            Arc::clone(&self.eventos),
            nome_do_servidor(&self.nucleo),
        );
        self.nucleo.rt().spawn(async move {
            if let Err(erro) = repositorio.pedir_confirmacao(conversa_id, mensagem_id, usuarios).await {
                eventos.enviar(EventoDoChat::Aviso {
                    titulo: aylis::tr("Não foi possível pedir a confirmação"),
                    mensagem: mensagens::erro_api(&erro, &servidor),
                });
            }
        });
    }

    /// O "Encaminhar" da mensagem `mensagem_id` para o `destino` escolhido na janela (7.9, FC-506,
    /// ENV-08; W `encaminharMensagemParaConversa`; K `ChatViewModel.encaminhar`): a encaminhada vai
    /// pela fila de envio (3.9), com a referência `tipo: 2` e os conteúdos da original renumerados
    /// ([`EnvioMensagens::encaminhar_mensagem`]), e o chat passa para a conversa que a recebeu
    /// ([`EventoDoChat::Encaminhada`]). Só na que abre o menu ([`acoes::abre_o_menu`]), sem a
    /// votação (FC-518) e com a permissão `encaminhar`.
    ///
    /// - a permissão de cada tipo encaminhado é conferida aqui, antes de mandar: o servidor só confere
    ///   o `encaminhar` (S28). Sem ela, o aviso "Erro ao encaminhar mensagem" com o que falta, e nada
    ///   vai;
    /// - o contato sem a direta comigo ganha a direta antes (W `obterOuCriarConversaDireta`); a
    ///   recusa do servidor vira o mesmo aviso, com o texto dele;
    /// - o banco que falha também vira o aviso.
    pub fn encaminhar(&self, mensagem_id: i64, destino: DestinoEncaminhar) {
        let lista = self.mensagens.atual().lista;
        let Some(mensagem) = lista.iter().find(|m| m.id == mensagem_id) else {
            return;
        };
        if !acoes::abre_o_menu(mensagem) || !acoes::encaminha(mensagem) || !self.estado.atual().acoes.encaminhar {
            return;
        }
        let titulo = aylis::tr("Erro ao encaminhar mensagem");
        let conteudos = conteudos_para_encaminhar(&mensagem.conteudos);
        if let Err(recusa) = conferir_o_encaminhar(&self.nucleo.permissoes().de_uso().atual(), &conteudos) {
            self.eventos.enviar(EventoDoChat::Aviso {
                titulo,
                mensagem: encaminhar::texto_da_recusa(&recusa),
            });
            return;
        }
        let Some(envio) = self.nucleo.envio().cloned() else {
            return;
        };
        let (original, conversas, eventos, servidor) = (
            mensagem.clone(),
            self.nucleo.conversas().clone(),
            Arc::clone(&self.eventos),
            nome_do_servidor(&self.nucleo),
        );
        let nao_foi = aylis::tr("Não foi possível enviar a mensagem.");
        self.nucleo.rt().spawn(async move {
            let conversa_id = match destino {
                DestinoEncaminhar::ParaConversa { conversa_id, .. } => conversa_id,
                DestinoEncaminhar::ParaContato { contato_id, .. } => {
                    match conversas.obter_ou_criar_direta(contato_id).await {
                        Ok(conversa_id) => conversa_id,
                        Err(ErroDaDireta::SemSessao) => return,
                        Err(ErroDaDireta::Api(erro) | ErroDaDireta::Incompleta { erro, .. }) => {
                            eventos.enviar(EventoDoChat::Aviso {
                                titulo,
                                mensagem: mensagens::erro_api(&erro, &servidor),
                            });
                            return;
                        }
                    }
                }
            };
            match envio.encaminhar_mensagem(conversa_id, &original).await {
                Ok(_) => eventos.enviar(EventoDoChat::Encaminhada(conversa_id)),
                Err(ErroEnvio::SemSessao) => {}
                Err(erro) => {
                    tracing::warn!(
                        conversa_id,
                        origem = original.id,
                        ?erro,
                        "a encaminhada não entrou na fila"
                    );
                    eventos.enviar(EventoDoChat::Aviso {
                        titulo,
                        mensagem: nao_foi,
                    });
                }
            }
        });
    }

    /// O "Reenviar" da que não foi: volta à fila, com as tentativas zeradas.
    pub fn reenviar(&self, id_local: i64) {
        if let Some(envio) = self.nucleo.envio().filter(|_| id_local < 0).cloned() {
            self.nucleo.rt().spawn(async move { envio.reenviar(id_local).await });
        }
    }

    /// O "Apagar" da que não foi: sai da fila e da lista.
    pub fn apagar(&self, id_local: i64) {
        if let Some(envio) = self.nucleo.envio().filter(|_| id_local < 0).cloned() {
            self.nucleo.rt().spawn(async move { envio.descartar(id_local).await });
        }
    }

    /// As mensagens que a pessoa viu, com a janela ativa (3.10, MSG-04): vão ao servidor como
    /// vistas, fora da thread da tela. Quem escolhe é a tela ([`a_marcar_como_vista`] e o que está
    /// à mostra); a que já foi pedida não vai de novo. Não cai com o chat: a resposta ainda acerta
    /// o banco e o contador.
    pub fn marcar_vistas(&self, ids: Vec<i64>) {
        if ids.is_empty() {
            return;
        }
        if let Some(mensagens) = self.nucleo.mensagens().cloned() {
            let conversa_id = self.conversa_id;
            self.nucleo.rt().spawn(async move {
                mensagens.marcar_vistas(conversa_id, ids).await;
            });
        }
    }

    /// As minhas mensagens com reação de outra pessoa que a pessoa viu, com a janela ativa (ATV-05):
    /// `vistas` com o id e as reações de outros ([`reacao_a_avisar`]). Vão ao `POST
    /// /atividades/reacoes-vistas` fora da thread da tela; o repositório das atividades não manda
    /// a mesma de novo (só com uma reação nova) e a que falhou volta a ir na próxima olhada.
    pub fn avisar_reacoes_vistas(&self, vistas: Vec<(i64, i64)>) {
        if vistas.is_empty() {
            return;
        }
        if let Some(sync) = self.nucleo.sincronizacao().cloned() {
            self.nucleo.rt().spawn(async move {
                sync.atividades().concluir_reacoes_vistas(&vistas).await;
            });
        }
    }

    /// As postagens com respostas não lidas que a pessoa viu, com a janela ativa (3.12, FC-316):
    /// as respostas vão ao servidor como vistas, fora da thread da tela, e o contador da conversa
    /// desce. A tela escolhe com a regra das vistas; a que já foi não vai de novo.
    pub fn visualizar_postagens(&self, postagens: Vec<PostagemAMostra>) {
        if postagens.is_empty() {
            return;
        }
        if let Some(mensagens) = self.nucleo.mensagens().cloned() {
            let conversa_id = self.conversa_id;
            self.nucleo.rt().spawn(async move {
                mensagens.visualizar_postagens(conversa_id, postagens).await;
            });
        }
    }

    pub fn conversa_id(&self) -> i64 {
        self.conversa_id
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoChat> {
        self.estado.assinar()
    }

    pub fn mensagens(&self) -> watch::Receiver<MensagensDoChat> {
        self.mensagens.assinar()
    }

    /// A fração enviada das minhas com anexos, pelo id local (4.2, FC-400; W `useUploadProgress.ts`):
    /// a barra embaixo da bolha. `None` sem o banco: não há fila.
    pub fn progresso_dos_envios(&self) -> Option<watch::Receiver<ProgressoDosEnvios>> {
        self.nucleo.envio().map(EnvioMensagens::progresso)
    }

    /// A lista chegou perto do topo (ou o "Tentar de novo" da pílula): as anteriores, uma carga
    /// de cada vez, até o começo da conversa.
    pub fn carregar_anteriores(&self) {
        let Some(cargas) = &self.cargas else {
            return;
        };
        if cargas.comecar_anteriores() {
            self.nucleo.rt().spawn(cargas.clone().anteriores());
        }
    }

    /// O "Tentar de novo" da lista vazia: a primeira carga de novo.
    pub fn tentar_de_novo(&self) {
        let Some(cargas) = &self.cargas else {
            return;
        };
        let mut tentar = false;
        cargas.carga.alterar(|c| {
            if c.falha.is_some() {
                c.falha = None;
                c.carregou = false;
                tentar = true;
            }
        });
        if tentar {
            self.nucleo.rt().spawn(cargas.clone().recentes());
        }
    }

    /// A conversa aberta de novo (3.13, FC-314; W `App.vue` `abrirConversaPorId` e
    /// `selecionarConversa`): o clique na linha da conversa que já está aberta e, depois, o toast
    /// (Etapa 5) e o *link* (FC-617). As recentes vêm de novo, para a que chegou sem o aviso do
    /// socket; a lista fica na tela enquanto isso. A que falhou com a lista vazia tenta de novo; com
    /// as recentes no caminho, nada.
    pub fn recarregar(&self) {
        let Some(cargas) = &self.cargas else {
            return;
        };
        let mut recarregar = false;
        cargas.carga.alterar(|c| {
            if c.falha.is_some() {
                c.falha = None;
                c.carregou = false;
                recarregar = true;
            } else if c.carregou && !c.recarregando {
                c.recarregando = true;
                recarregar = true;
            }
        });
        if recarregar {
            self.nucleo.rt().spawn(cargas.clone().recentes());
        }
    }

    /// Ir para a mensagem `mensagem_id` desta conversa (7.8, FC-505; W `irParaMensagem`; K
    /// `ChatViewModel.irParaMensagem`): o clique na citação, o "Ver na conversa" da pasta e o
    /// `?mensagem=` do `conversa://`. O id ≤ 0 (a marca do id local) não vai. Depois da primeira
    /// carga, ela vem ao banco ([`MensagensRepositorio::trazer_ate`]) e chega o
    /// [`EventoDoChat::IrPara`]; a que não está no contexto, o [`EventoDoChat::Erro`] com o texto do
    /// web ([`nao_localizada`]). Um salto novo para o anterior.
    pub fn ir_para_mensagem(&self, mensagem_id: i64) {
        if mensagem_id <= 0 {
            return;
        }
        let Some(cargas) = &self.cargas else {
            return;
        };
        let tarefa = self.nucleo.rt().spawn(cargas.clone().ir_para(mensagem_id));
        let anterior = self
            .salto
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(tarefa.abort_handle());
        if let Some(anterior) = anterior {
            anterior.abort();
        }
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDoChat> {
        self.eventos.assinar()
    }

    /// A conversa aberta é um grupo (pelo cabeçalho de agora).
    pub fn grupo(&self) -> bool {
        self.estado.atual().cabecalho.is_some_and(|c| c.grupo)
    }
}

impl Drop for ChatViewModel {
    /// As tarefas param, o que mudou no rascunho desde o último gravado vai ao banco (7.18), e a
    /// conversa deixa de ser a aberta (se outra não abriu antes).
    fn drop(&mut self) {
        for tarefa in &self.tarefas {
            tarefa.abort();
        }
        if let Some(rascunho) = &self.rascunho {
            rascunho.fechou();
        }
        if let Some(salto) = self.salto.get_mut().unwrap_or_else(PoisonError::into_inner).take() {
            salto.abort();
        }
        if self.nucleo.uso().situacao().atual().conversa_aberta == Some(self.conversa_id) {
            self.nucleo.definir_conversa_aberta(None);
        }
    }
}

/// Pede os participantes, se a conversa é um grupo (pela lista de agora). A falha deixa os de
/// antes (ou nenhum: o subtítulo fica vazio, como no web) e vai só ao registro.
fn carregar_os_membros(nucleo: &Nucleo, conversa_id: i64, controle: &Arc<Estado<Controle>>) {
    let grupo = nucleo
        .conversas()
        .atuais()
        .iter()
        .any(|c| c.id == conversa_id && c.tipo == TipoConversa::Grupo);
    if !grupo {
        return;
    }
    let nucleo = nucleo.clone();
    let controle = Arc::clone(controle);
    nucleo.rt().clone().spawn(async move {
        match nucleo.conversas().membros(conversa_id).await {
            Ok(membros) => controle.alterar(|c| c.membros = Some(membros)),
            Err(erro) => tracing::warn!(conversa_id, %erro, "os participantes do cabeçalho não vieram"),
        }
    });
}

/// Põe os `textos` na fila de envio, um de cada vez, na ordem em que chegaram: a otimista de cada
/// um ganha o id na mesma ordem. A que não entra (o banco falhou) vai para a faixa.
async fn por_na_fila(
    envio_do_nucleo: EnvioMensagens,
    conversa_id: i64,
    mut textos: mpsc::UnboundedReceiver<ParaEnviar>,
    eventos: Arc<Eventos<EventoDoChat>>,
) {
    while let Some(ParaEnviar {
        texto,
        postagem,
        postagem_id,
        citada,
        encaminhada,
        anexos,
        legenda_depois,
        visivel_em,
        confirmacao,
        partes,
    }) = textos.recv().await
    {
        // O pedido de confirmação de leitura (7.19) vai nesta mensagem, seja qual for o caminho.
        let envio = envio_do_nucleo.com_confirmacao(confirmacao);
        // O campo rico (ENV-21, ENV-28): as partes na ordem do campo.
        if let Some(partes) = partes {
            let posta = match encaminhada {
                // "Responder no privado" (7.22): os conteúdos da do grupo e depois o comentário,
                // com o texto e os arquivos do campo (a figurinha não vai nesse caminho).
                Some(original) => {
                    let mut arquivos = Vec::new();
                    for parte in &partes {
                        if let ParteDoEnvio::Arquivo(a) = parte {
                            arquivos.push(a.clone());
                        }
                    }
                    envio
                        .responder_no_privado(conversa_id, &original, &texto, arquivos, false)
                        .await
                }
                None => {
                    // A resposta de postagem não leva a citação nem se agenda (o servidor recusa).
                    let (citada, visivel_em) = if postagem_id.is_some() {
                        (None, None)
                    } else {
                        (citada, visivel_em)
                    };
                    envio
                        .enviar_em_partes(
                            conversa_id,
                            partes,
                            postagem_id,
                            citada.as_ref(),
                            postagem.as_deref(),
                            visivel_em,
                        )
                        .await
                }
            };
            match posta {
                Ok(_) | Err(ErroEnvio::Vazia) => {}
                Err(erro) => {
                    tracing::warn!(conversa_id, ?erro, "a mensagem do campo não entrou na fila de envio");
                    eventos.enviar(EventoDoChat::NaoEnviada(None));
                }
            }
            continue;
        }
        // "Responder no privado" (7.22): os conteúdos da do grupo e depois o comentário.
        if let Some(original) = encaminhada {
            match envio
                .responder_no_privado(conversa_id, &original, &texto, anexos, legenda_depois)
                .await
            {
                Ok(_) | Err(ErroEnvio::Vazia) => {}
                Err(erro) => {
                    tracing::warn!(conversa_id, ?erro, "a resposta no privado não entrou na fila de envio");
                    eventos.enviar(EventoDoChat::NaoEnviada(None));
                }
            }
            continue;
        }
        // A agendada (7.24); nunca é resposta de postagem (o servidor recusa).
        if let (Some(quando), None) = (visivel_em, postagem_id) {
            let posta = envio
                .agendar(conversa_id, citada.as_ref(), &texto, anexos, quando)
                .await;
            match posta {
                Ok(_) | Err(ErroEnvio::Vazia) => {}
                Err(erro) => {
                    tracing::warn!(conversa_id, ?erro, "a agendada não entrou na fila de envio");
                    eventos.enviar(EventoDoChat::NaoEnviada(None));
                }
            }
            continue;
        }
        let posta = match (postagem_id, citada) {
            // A postagem nova (7.20), com a citação, se houver (o servidor deixa).
            (None, citada) if postagem.is_some() => {
                let titulo = postagem.unwrap_or_default();
                envio
                    .postar(conversa_id, &titulo, citada.as_ref(), &texto, anexos, legenda_depois)
                    .await
            }
            (None, Some(citada)) => {
                envio
                    .responder_mensagem(conversa_id, &citada, &texto, anexos, legenda_depois)
                    .await
            }
            _ if legenda_depois => envio.enviar_com_legenda(conversa_id, postagem_id, anexos, &texto).await,
            (Some(postagem_id), _) => {
                envio
                    .responder_postagem_com_anexos(conversa_id, postagem_id, &texto, anexos)
                    .await
            }
            (None, None) => envio.enviar_com_anexos(conversa_id, &texto, anexos).await,
        };
        match posta {
            Ok(_) | Err(ErroEnvio::Vazia) => {}
            Err(erro) => {
                tracing::warn!(conversa_id, ?erro, "a mensagem não entrou na fila de envio");
                eventos.enviar(EventoDoChat::NaoEnviada(None));
            }
        }
    }
}

/// Põe as escolhas do diálogo na faixa do campo (4.3), uma de cada vez, na ordem: os arquivos são
/// descritos fora do runtime (o tamanho e o começo de cada um: [`AnexoLocal::descrever`]; o que não
/// abre fica de fora, como no Kotlin), separados ([`escolher_os_anexos`], com as permissões de
/// agora) e postos no fim da faixa. As miniaturas das imagens saem depois, fora do runtime, sem
/// segurar a próxima escolha; a do arquivo que saiu da faixa antes dela não volta.
async fn por_na_faixa(
    nucleo: Nucleo,
    mut escolhas: mpsc::UnboundedReceiver<String>,
    controle: Arc<Estado<Controle>>,
    eventos: Arc<Eventos<EventoDoChat>>,
) {
    while let Some(juntos) = escolhas.recv().await {
        por_os_arquivos_na_faixa(&nucleo, caminhos_do_dialogo(&juntos), &controle, &eventos).await;
    }
}

/// Põe `caminhos` no fim da faixa do campo: o caminho das escolhas do diálogo ([`por_na_faixa`]) e
/// o dos arquivos do rascunho que voltou (7.18), com as mesmas regras (o que não abre fica de fora;
/// o tamanho, o repetido e a permissão de agora, por [`escolher_os_anexos`]).
async fn por_os_arquivos_na_faixa(
    nucleo: &Nucleo,
    caminhos: Vec<PathBuf>,
    controle: &Arc<Estado<Controle>>,
    eventos: &Eventos<EventoDoChat>,
) {
    let descritos = tokio::task::spawn_blocking(move || {
        caminhos
            .into_iter()
            .filter_map(|caminho| match AnexoLocal::descrever(&caminho, false) {
                Ok(anexo) => Some(anexo),
                Err(erro) => {
                    // Sem o caminho: o nome do arquivo é da pessoa.
                    tracing::warn!(tipo = ?erro.kind(), "o arquivo escolhido não abriu: fica de fora");
                    None
                }
            })
            .collect::<Vec<_>>()
    })
    .await;
    let Ok(descritos) = descritos else {
        tracing::error!("a descrição dos arquivos escolhidos caiu");
        return;
    };
    let permissoes = nucleo.permissoes().de_uso().atual();
    let (novos, recusa) = escolher_os_anexos(descritos, &permissoes, &controle.atual().anexos);
    if !recusa.vazia() {
        eventos.enviar(EventoDoChat::AnexosRecusados(recusa));
    }
    if novos.is_empty() {
        return;
    }
    controle.alterar(|c| {
        c.anexos.extend(novos.iter().map(|anexo| AnexoNoCampo {
            anexo: anexo.clone(),
            miniatura: None,
        }));
    });
    let controle = Arc::clone(controle);
    tokio::task::spawn_blocking(move || {
        for anexo in novos {
            let Some(jpeg) = miniatura_do_anexo(&anexo) else {
                continue;
            };
            let jpeg: Arc<[u8]> = jpeg.into();
            let na_faixa = |c: &Controle| c.anexos.iter().any(|a| a.anexo.caminho == anexo.caminho);
            if na_faixa(&controle.atual()) {
                controle.alterar(|c| {
                    for a in c.anexos.iter_mut().filter(|a| a.anexo.caminho == anexo.caminho) {
                        a.miniatura = Some(Arc::clone(&jpeg));
                    }
                });
            }
        }
    });
}

/// As recusas do servidor (o 403 de permissão) das mensagens desta conversa: o motivo vai para a
/// faixa. As perdidas (o canal cheio) ficam só com a bolha "Não enviada".
async fn ouvir_as_recusas(
    mut recusas: broadcast::Receiver<RecusaEnvio>,
    conversa_id: i64,
    eventos: Arc<Eventos<EventoDoChat>>,
) {
    loop {
        match recusas.recv().await {
            Ok(recusa) if recusa.conversa_id == conversa_id => {
                eventos.enviar(EventoDoChat::NaoEnviada(Some(recusa.motivo)));
            }
            Ok(_) | Err(RecvError::Lagged(_)) => {}
            Err(RecvError::Closed) => return,
        }
    }
}

/// O WS 40 da conversa (alguém entrou ou saiu do grupo): os participantes de novo. Os eventos
/// perdidos (o canal cheio) também pedem de novo.
async fn ouvir_o_socket(
    nucleo: Nucleo,
    conversa_id: i64,
    mut eventos: broadcast::Receiver<EventoSocket>,
    controle: Arc<Estado<Controle>>,
) {
    loop {
        match eventos.recv().await {
            Ok(EventoSocket::ConversaAtualizada { conversa_id: id, .. }) if id == conversa_id => {
                carregar_os_membros(&nucleo, conversa_id, &controle);
            }
            Ok(_) => {}
            Err(RecvError::Lagged(_)) => carregar_os_membros(&nucleo, conversa_id, &controle),
            Err(RecvError::Closed) => return,
        }
    }
}

/// Os canais que o cabeçalho junta (`None`: sem o banco, não há contatos nem presença).
struct Fontes {
    conversas: watch::Receiver<Vec<Conversa>>,
    contatos: Option<watch::Receiver<Vec<Contato>>>,
    controle: watch::Receiver<Controle>,
    presencas: Option<watch::Receiver<HashMap<i64, PresencaContato>>>,
    presentes: Option<watch::Receiver<PorConversa>>,
    /// Quem digita e quem grava em cada conversa (os WS 4 e 5, 3.17).
    digitando: Option<watch::Receiver<PorConversa>>,
    gravando: Option<watch::Receiver<PorConversa>>,
    permissoes: watch::Receiver<PermissoesDeUso>,
}

/// Junta as fontes e publica o estado a cada mudança. O grupo pede os participantes quando aparece
/// na lista (o grupo recém-criado pode abrir antes de a recarga dela chegar). A conversa que
/// estava na lista e saiu dela manda o [`EventoDoChat::Sumiu`], uma vez.
async fn juntar(
    nucleo: Nucleo,
    conversa_id: i64,
    mut f: Fontes,
    controle: Arc<Estado<Controle>>,
    estado: Arc<Estado<EstadoDoChat>>,
    eventos: Arc<Eventos<EventoDoChat>>,
) {
    let mut visto = false;
    loop {
        let conversa = f
            .conversas
            .borrow_and_update()
            .iter()
            .find(|c| c.id == conversa_id)
            .cloned();
        match (&conversa, visto) {
            (Some(c), false) => {
                visto = true;
                if c.tipo == TipoConversa::Grupo {
                    carregar_os_membros(&nucleo, conversa_id, &controle);
                }
            }
            (Some(_), true) => {}
            (None, true) => {
                visto = false;
                eventos.enviar(EventoDoChat::Sumiu);
            }
            (None, false) => {}
        }
        let controle = f.controle.borrow_and_update().clone();
        let respondendo = controle.respondendo.clone();
        let postando = controle.postando.is_some();
        let confirmando = controle.confirmando.as_ref().map(confirmacao::FaixaDaConfirmacao::da);
        let citando = controle.citando.as_ref().and_then(RespostaAMensagem::da);
        let encaminhando = controle.encaminhando.as_ref().and_then(RespostaAMensagem::da);
        let anexos = controle.anexos.clone();
        let permissoes = f.permissoes.borrow_and_update().clone();
        let contatos = f
            .contatos
            .as_mut()
            .map(|c| c.borrow_and_update().clone())
            .unwrap_or_default();
        let nomes = nomes_de_quem_digita(controle.membros.as_deref().unwrap_or_default(), &contatos);
        let eu = nucleo.usuario().borrow().unwrap_or_default();
        let atividade = {
            let digitando = f.digitando.as_mut().map(|d| d.borrow_and_update().clone());
            let gravando = f.gravando.as_mut().map(|g| g.borrow_and_update().clone());
            atividade_na_conversa(
                eu,
                digitando.as_ref().and_then(|d| d.get(&conversa_id)),
                gravando.as_ref().and_then(|g| g.get(&conversa_id)),
                &nomes,
            )
        };
        let arredores = Arredores {
            bots: ids_dos_bots(&contatos),
            presencas: f
                .presencas
                .as_mut()
                .map(|p| p.borrow_and_update().clone())
                .unwrap_or_default(),
            presentes: f
                .presentes
                .as_mut()
                .and_then(|p| p.borrow_and_update().get(&conversa_id).cloned())
                .unwrap_or_default(),
            membros: controle.membros,
            atividade,
            pode_chamada_de_voz: permissoes.pode(codigo::CHAMADA_AUDIO),
            pode_chamada_de_video: permissoes.pode(codigo::CHAMADA_VIDEO),
            pode_compartilhar_tela: permissoes.pode(codigo::COMPARTILHAR_TELA),
        };
        let agora = OffsetDateTime::now_utc();
        estado.definir(EstadoDoChat {
            cabecalho: conversa
                .as_ref()
                .map(|c| montar_cabecalho(c, &arredores, agora, conversa_registro::fuso_local)),
            respondendo,
            postando,
            confirmando,
            citando,
            encaminhando,
            anexos,
            pode_anexar: permissoes.algum_anexo(),
            pode_gravar: permissoes.pode(codigo::AUDIO),
            pode_fotografar: permissoes.pode(codigo::IMAGEM),
            pode_gravar_video: permissoes.pode(codigo::VIDEO),
            pode_postar: postagem::pode_postar(conversa.as_ref(), &permissoes),
            pode_criar_votacao: nova_votacao::pode_criar(conversa.as_ref(), &permissoes),
            pode_agendar: permissoes.pode(codigo::AGENDAR),
            acoes: acoes::PermissoesDasAcoes {
                reagir: permissoes.pode(codigo::REAGIR),
                responder: permissoes.pode(codigo::RESPONDER),
                ocultar: permissoes.pode(codigo::OCULTAR),
                encaminhar: permissoes.pode(codigo::ENCAMINHAR),
                // A direta com bot não pede confirmação (CON-16, S27).
                pedir_confirmacao: permissoes.pode(codigo::CONFIRMACAO)
                    && !conversa.as_ref().is_some_and(|c| c.com_bot(&arredores.bots)),
            },
        });
        let mudou = tokio::select! {
            r = f.conversas.changed() => r,
            r = f.controle.changed() => r,
            r = f.permissoes.changed() => r,
            r = mudanca_de(&mut f.contatos) => r,
            r = mudanca_de(&mut f.presencas) => r,
            r = mudanca_de(&mut f.presentes) => r,
            r = mudanca_de(&mut f.digitando) => r,
            r = mudanca_de(&mut f.gravando) => r,
        };
        if mudou.is_err() {
            return;
        }
    }
}

/// Junta a lista do banco (`None` sem o banco) e o estado das cargas, e publica a cada mudança.
/// O que [`juntar_as_mensagens`] ouve além da carga: a lista do banco, as minhas respostas de
/// postagem na fila (as duas `None` sem o banco) e as do "Ver todas".
struct Listas {
    lista: Option<watch::Receiver<Option<ListaDeMensagens>>>,
    respostas: Option<watch::Receiver<RespostasLocais>>,
    todas: watch::Receiver<TodasAsRespostas>,
}

async fn juntar_as_mensagens(
    mut listas: Listas,
    mut carga: watch::Receiver<Carga>,
    (eu, grupo): (i64, bool),
    saida: Arc<Estado<MensagensDoChat>>,
) {
    loop {
        // A carga antes da lista: com a carga feita, a lista lida depois já tem o que ela trouxe
        // (a carga só fica feita com a lista relida).
        let c = carga.borrow_and_update().clone();
        // As respostas antes da lista: o banco publica as respostas primeiro, e a lista nova chega
        // com as respostas dela.
        let respostas_locais = listas
            .respostas
            .as_mut()
            .map(|r| r.borrow_and_update().clone())
            .unwrap_or_default();
        let todas_as_respostas = listas.todas.borrow_and_update().clone();
        // Antes da primeira leitura do banco, a lista de agora (vazia) fica.
        let atual = listas
            .lista
            .as_mut()
            .and_then(|l| l.borrow_and_update().clone())
            .unwrap_or_else(|| saida.atual().lista);
        // As agendadas que ainda não saíram ficam fora do chat até a hora (7.24).
        let (atual, agendadas, proxima) = agendadas::separar(atual, OffsetDateTime::now_utc());
        let vazia = atual.is_empty() && agendadas.is_empty();
        saida.definir(MensagensDoChat {
            lista: atual,
            eu,
            grupo,
            carregou: c.carregou,
            carregando: vazia && !c.carregou,
            falha: c.falha.filter(|_| vazia),
            carregando_anteriores: c.anteriores,
            anteriores_falharam: c.anteriores_falharam,
            no_inicio: c.inicio,
            respostas_locais,
            todas_as_respostas,
            agendadas,
        });
        let mudou = tokio::select! {
            r = carga.changed() => r,
            r = mudanca_de(&mut listas.lista) => r,
            r = mudanca_de(&mut listas.respostas) => r,
            r = listas.todas.changed() => r,
            // Na hora da próxima agendada, ela entra no chat (W `useAgora(proximaAgendada)`).
            () = agendadas::ate_a_saida(proxima) => Ok(()),
        };
        if mudou.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::presenca::{EstadoPresenca, VistoPorUltimo};
    use conversa_modelo::tipo_de_anexo::MIME_GENERICO;
    use time::macros::{date, datetime, offset};

    use super::*;

    const AGORA: OffsetDateTime = datetime!(2026-11-13 15:00 UTC);

    fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    /// Um arquivo escolhido, sem disco: o tipo e o MIME como o `AnexoLocal::descrever` daria.
    fn escolhido(nome: &str, tipo: TipoConteudo, mime: &'static str, tamanho: u64) -> AnexoLocal {
        AnexoLocal {
            caminho: PathBuf::from(format!("C:\\Arquivos\\{nome}")),
            nome: nome.into(),
            tamanho,
            tipo,
            extensao: nome.rsplit_once('.').map(|(_, e)| e.to_owned()).unwrap_or_default(),
            mime,
        }
    }

    fn nomes(anexos: &[AnexoLocal]) -> Vec<&str> {
        anexos.iter().map(|a| a.nome.as_str()).collect()
    }

    #[test]
    fn os_escolhidos_entram_na_ordem_sem_repetir_e_sem_o_grande() {
        let foto = escolhido("foto.png", TipoConteudo::Imagem, "image/png", 2_000);
        let contrato = escolhido("contrato.pdf", TipoConteudo::Arquivo, "application/pdf", 9_000);
        let filme = escolhido(
            "filme.mp4",
            TipoConteudo::Arquivo,
            "video/mp4",
            TAMANHO_MAXIMO_DO_ANEXO + 1,
        );
        let gigante = escolhido(
            "backup.zip",
            TipoConteudo::Arquivo,
            "application/zip",
            TAMANHO_MAXIMO_DO_ANEXO + 5,
        );
        let no_limite = escolhido(
            "limite.bin",
            TipoConteudo::Arquivo,
            MIME_GENERICO,
            TAMANHO_MAXIMO_DO_ANEXO,
        );
        let ja = [AnexoNoCampo {
            anexo: foto.clone(),
            miniatura: None,
        }];
        let (novos, recusa) = escolher_os_anexos(
            vec![contrato.clone(), foto, filme, contrato, gigante, no_limite],
            &PermissoesDeUso::default(),
            &ja,
        );
        assert_eq!(
            nomes(&novos),
            ["contrato.pdf", "limite.bin"],
            "na ordem, sem a foto da faixa nem o repetido"
        );
        assert_eq!(
            recusa,
            RecusaDosAnexos {
                barrados: Vec::new(),
                grande: Some("filme.mp4".into()),
            },
            "o primeiro grande"
        );
        assert!(!recusa.vazia());
        assert!(RecusaDosAnexos::default().vazia());
    }

    #[test]
    fn o_tipo_sem_a_permissao_fica_de_fora_com_os_codigos_na_ordem_do_web() {
        let so_arquivos = PermissoesDeUso::carregadas([codigo::ARQUIVO.to_string()]);
        let (novos, recusa) = escolher_os_anexos(
            vec![
                escolhido("musica.mp3", TipoConteudo::Audio, "audio/mpeg", 10),
                escolhido("contrato.pdf", TipoConteudo::Arquivo, "application/pdf", 10),
                escolhido("filme.mp4", TipoConteudo::Arquivo, "video/mp4", 10),
                escolhido("foto.png", TipoConteudo::Imagem, "image/png", 10),
                escolhido("outra.jpg", TipoConteudo::Imagem, "image/jpeg", 10),
            ],
            &so_arquivos,
            &[],
        );
        assert_eq!(nomes(&novos), ["contrato.pdf"]);
        assert_eq!(recusa.barrados, [codigo::IMAGEM, codigo::VIDEO, codigo::AUDIO]);
        assert_eq!(recusa.grande, None);
        // O grande sem a permissão é só barrado.
        let sem_video = PermissoesDeUso::carregadas([codigo::IMAGEM.to_string()]);
        let (novos, recusa) = escolher_os_anexos(
            vec![escolhido(
                "filme.mp4",
                TipoConteudo::Arquivo,
                "video/mp4",
                TAMANHO_MAXIMO_DO_ANEXO + 1,
            )],
            &sem_video,
            &[],
        );
        assert!(novos.is_empty());
        assert_eq!(
            recusa,
            RecusaDosAnexos {
                barrados: vec![codigo::VIDEO],
                grande: None,
            }
        );
    }

    #[test]
    fn os_caminhos_do_dialogo_separam_no_caminho_absoluto() {
        if cfg!(windows) {
            assert_eq!(
                caminhos_do_dialogo(r"C:\Fotos\a.png;C:\Notas;fiscais\março;abril.pdf;\\servidor\pasta\b.txt"),
                [
                    PathBuf::from(r"C:\Fotos\a.png"),
                    PathBuf::from(r"C:\Notas;fiscais\março;abril.pdf"),
                    PathBuf::from(r"\\servidor\pasta\b.txt"),
                ]
            );
        } else {
            assert_eq!(
                caminhos_do_dialogo("/fotos/a.png;/notas;fiscais/março;abril.pdf"),
                [
                    PathBuf::from("/fotos/a.png"),
                    PathBuf::from("/notas;fiscais/março;abril.pdf"),
                ]
            );
        }
        assert!(caminhos_do_dialogo("").is_empty());
    }

    fn conversa(id: i64, tipo: TipoConversa, descricao: Option<&str>, destinatario: Option<i64>) -> Conversa {
        Conversa {
            id,
            tipo,
            descricao: descricao.map(Into::into),
            nome: None,
            destinatario_id: destinatario,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas: 0,
            fixada_ordem: None,
            arquivada_em: None,
            avatar_url: None,
            emoji: None,
            chamada: false,
        }
    }

    fn membro(usuario_id: i64, nome: &str) -> MembroConversa {
        MembroConversa {
            vinculo_id: 300 + usuario_id,
            usuario_id,
            nome: nome.into(),
            avatar_url: None,
        }
    }

    fn presenca(estado: EstadoPresenca, visto_em: Option<OffsetDateTime>) -> PresencaContato {
        PresencaContato { estado, visto_em }
    }

    fn podendo_ligar() -> Arredores {
        Arredores {
            pode_chamada_de_voz: true,
            pode_chamada_de_video: true,
            ..Arredores::default()
        }
    }

    #[test]
    fn o_grupo_mostra_os_participantes_e_a_atividade_vence() {
        let grupo = Conversa {
            emoji: Some("🏠".into()),
            ..conversa(44, TipoConversa::Grupo, Some("Projeto"), None)
        };
        let mut arredores = podendo_ligar();
        let cab = montar_cabecalho(&grupo, &arredores, AGORA, sao_paulo);
        assert_eq!(cab.titulo, "Projeto");
        assert_eq!(cab.emoji.as_deref(), Some("🏠"));
        assert!(cab.grupo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Nenhum,
            "antes de os participantes chegarem"
        );
        assert_eq!(cab.presenca, Presenca::Nenhuma, "o grupo não tem bolinha");
        assert!(cab.chamada_de_voz && cab.chamada_de_video);

        arredores.membros = Some(vec![membro(7, "Ana Souza"), membro(8, "Bruno Lima")]);
        let cab = montar_cabecalho(&grupo, &arredores, AGORA, sao_paulo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Membros(vec!["Ana Souza".into(), "Bruno Lima".into()])
        );

        // Quem digita vence os participantes; quem grava vence quem digita.
        arredores.atividade.digitando = vec!["Bruno".into()];
        let cab = montar_cabecalho(&grupo, &arredores, AGORA, sao_paulo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Atividade {
                nomes: vec!["Bruno".into()],
                gravando: false
            }
        );
        arredores.atividade.gravando = vec!["Carla".into()];
        let cab = montar_cabecalho(&grupo, &arredores, AGORA, sao_paulo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Atividade {
                nomes: vec!["Carla".into()],
                gravando: true
            }
        );
    }

    #[test]
    fn quem_digita_e_quem_grava_pelo_nome_do_contato_ou_do_participante() {
        let contato = |id: i64, nome: &str| Contato {
            id,
            nome: nome.into(),
            login: format!("u{id}"),
            email: None,
            telefone: None,
            avatar_url: None,
            bot: false,
            criado_em: None,
        };
        let membros = [
            membro(8, "Bruno (no grupo)"),
            membro(9, "Davi"),
            membro(10, "Carla"),
            membro(12, " "),
        ];
        let contatos = [contato(8, "Bruno Lima"), contato(10, "  "), contato(11, "Elisa")];
        let nomes = nomes_de_quem_digita(&membros, &contatos);
        // O do contato vence; de quem não é contato, o do participante; o contato sem nome não
        // apaga o do participante, e ninguém fica com nome em branco.
        assert_eq!(
            nomes,
            HashMap::from([
                (8, "Bruno Lima".to_string()),
                (9, "Davi".to_string()),
                (10, "Carla".to_string()),
                (11, "Elisa".to_string()),
            ])
        );
        let ids: HashSet<i64> = [8, 9, 10, 11, 12].into();
        assert_eq!(
            atividade_na_conversa(7, Some(&ids), None, &nomes).digitando,
            ["Bruno Lima", "Carla", "Davi", "Elisa", "Usuário #12"]
        );
    }

    #[test]
    fn quem_digita_e_quem_grava_pelo_nome_sem_mim_e_na_ordem_do_nome() {
        let nomes = HashMap::from([
            (8, "Bruno Lima".to_string()),
            (9, "álvaro Dias".to_string()),
            (10, "Carla Ávila".to_string()),
            (11, "  ".to_string()),
        ]);
        let ids = |lista: &[i64]| -> HashSet<i64> { lista.iter().copied().collect() };
        let atividade = atividade_na_conversa(7, Some(&ids(&[7, 10, 8, 9])), Some(&ids(&[77, 11])), &nomes);
        // Sem acento nem maiúscula na ordem (o "álvaro" antes do "Bruno"), e sem mim.
        assert_eq!(atividade.digitando, ["álvaro Dias", "Bruno Lima", "Carla Ávila"]);
        // Quem ninguém conhece (ou tem o nome em branco) fica com o id, como no web.
        assert_eq!(atividade.gravando, ["Usuário #11", "Usuário #77"]);
        // Só eu, ou ninguém: nada a mostrar.
        assert_eq!(
            atividade_na_conversa(7, Some(&ids(&[7])), None, &nomes),
            AtividadeNaConversa::default()
        );
    }

    #[test]
    fn a_direta_mostra_a_presenca_do_outro_e_a_bolinha() {
        let direta = conversa(42, TipoConversa::Direta, None, Some(8));
        let mut arredores = podendo_ligar();
        let cab = montar_cabecalho(&direta, &arredores, AGORA, sao_paulo);
        assert!(!cab.grupo);
        assert_eq!(cab.subtitulo, SubtituloDoChat::Nenhum, "offline sem o visto: nada");
        assert_eq!(cab.presenca, Presenca::Nenhuma);

        arredores.presencas.insert(8, presenca(EstadoPresenca::Ativo, None));
        let cab = montar_cabecalho(&direta, &arredores, AGORA, sao_paulo);
        assert_eq!(cab.subtitulo, SubtituloDoChat::Presenca(SubtituloPresenca::AtivoAgora));
        assert_eq!(cab.presenca, Presenca::Ativo);

        // Ausente e com esta conversa aberta: "nesta conversa", com o visto.
        arredores.presencas.insert(
            8,
            presenca(EstadoPresenca::Ausente, Some(datetime!(2026-11-13 14:05 UTC))),
        );
        arredores.presentes.insert(8);
        let cab = montar_cabecalho(&direta, &arredores, AGORA, sao_paulo);
        assert_eq!(
            cab.subtitulo,
            SubtituloDoChat::Presenca(SubtituloPresenca::NestaConversa(Some(VistoPorUltimo::Hoje {
                hora: "11:05".into()
            })))
        );
        assert_eq!(cab.presenca, Presenca::Ausente);

        // Na direta, a atividade também vence a presença (os nomes não aparecem, mas vêm).
        arredores.atividade.digitando = vec!["Bruno".into()];
        let cab = montar_cabecalho(&direta, &arredores, AGORA, sao_paulo);
        assert!(matches!(
            cab.subtitulo,
            SubtituloDoChat::Atividade { gravando: false, .. }
        ));
    }

    #[test]
    fn ligar_segue_as_permissoes_e_nunca_com_bot() {
        let direta = conversa(42, TipoConversa::Direta, None, Some(8));
        let so_voz = Arredores {
            pode_chamada_de_voz: true,
            ..Arredores::default()
        };
        let cab = montar_cabecalho(&direta, &so_voz, AGORA, sao_paulo);
        assert!(cab.chamada_de_voz);
        assert!(!cab.chamada_de_video);
        assert!(!cab.compartilhar_tela, "sem o vídeo, sem a tela");
        assert!(!cab.com_bot);

        // O "Compartilhar tela" (CHA-02): o vídeo e a permissão `compartilhar_tela`.
        let cab = montar_cabecalho(&direta, &podendo_ligar(), AGORA, sao_paulo);
        assert!(!cab.compartilhar_tela, "sem a permissão da tela");
        let com_tela = Arredores {
            pode_compartilhar_tela: true,
            ..podendo_ligar()
        };
        let cab = montar_cabecalho(&direta, &com_tela, AGORA, sao_paulo);
        assert!(cab.compartilhar_tela);

        let com_bot = Arredores {
            bots: HashSet::from([8]),
            ..podendo_ligar()
        };
        let cab = montar_cabecalho(&direta, &com_bot, AGORA, sao_paulo);
        assert!(cab.com_bot);
        assert!(!cab.chamada_de_voz && !cab.chamada_de_video, "bot nunca atende");
        let cab = montar_cabecalho(
            &direta,
            &Arredores {
                pode_compartilhar_tela: true,
                ..com_bot.clone()
            },
            AGORA,
            sao_paulo,
        );
        assert!(!cab.compartilhar_tela, "nem a tela com o bot");

        // O grupo com um bot entre os participantes não é "com bot" (só a direta).
        let grupo = conversa(44, TipoConversa::Grupo, Some("Projeto"), None);
        let cab = montar_cabecalho(&grupo, &com_bot, AGORA, sao_paulo);
        assert!(!cab.com_bot);
        assert!(cab.chamada_de_voz && cab.chamada_de_video);
    }

    fn conteudo(tipo: TipoConteudo, texto: &str) -> conversa_modelo::mensagem::Conteudo {
        conversa_modelo::mensagem::Conteudo {
            id: None,
            ordem: 1,
            tipo,
            conteudo: texto.into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: conversa_modelo::mensagem::StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn mensagem(id: i64, conteudos: Vec<conversa_modelo::mensagem::Conteudo>) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: AGORA,
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos,
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    fn texto(id: i64, texto: &str) -> Mensagem {
        mensagem(id, vec![conteudo(TipoConteudo::Texto, texto)])
    }

    fn chamada(json: &str) -> Mensagem {
        mensagem(9, vec![conteudo(TipoConteudo::Chamada, json)])
    }

    #[test]
    fn a_bolha_de_chamada_tem_o_tipo_a_situacao_e_o_detalhe_do_web() {
        // A direta encerrada: o vídeo, verde, com a duração (as datas sem fuso do §9.8).
        let encerrada = chamada(
            r#"{"chamada_id":10,"tipo":2,"status":4,"iniciada":"2026-10-06 12:00:00",
                "finalizada":"2026-10-06 12:02:05","duracao":125,
                "participantes":[{"usuario_id":7,"nome":"Ana","status":4,"duracao":125},
                                 {"usuario_id":8,"nome":"Bruno","status":4,"duracao":125}]}"#,
        );
        assert_eq!(
            bolha_de_chamada(&encerrada),
            Some(BolhaDeChamada {
                tipo: TipoChamada::Video,
                em_grupo: false,
                situacao: SituacaoDaChamada::Encerrada,
                detalhe: DetalheDaChamada::Duracao("02:05".into()),
                participantes: Vec::new(),
            })
        );
        // Sem duração (ou zero): o status. A recusada e a perdida em vermelho; a cancelada, não.
        for (status, situacao, detalhe) in [
            (2, SituacaoDaChamada::Falhou, DetalheDaChamada::Recusada),
            (5, SituacaoDaChamada::Falhou, DetalheDaChamada::Perdida),
            (6, SituacaoDaChamada::Outra, DetalheDaChamada::Cancelada),
            (3, SituacaoDaChamada::Outra, DetalheDaChamada::Nenhum),
        ] {
            let json = format!(r#"{{"chamada_id":11,"tipo":1,"status":{status},"duracao":0,"participantes":[]}}"#);
            let bolha = bolha_de_chamada(&chamada(&json)).expect("a bolha");
            assert_eq!(
                (bolha.tipo, bolha.situacao, bolha.detalhe),
                (TipoChamada::Audio, situacao, detalhe)
            );
        }
        // Em grupo (mais de dois): a linha de cada um, com a duração (mesmo zero) ou o status.
        let grupo = chamada(
            r#"{"chamada_id":12,"tipo":1,"status":4,"duracao":60,"participantes":[
                {"usuario_id":7,"nome":"Ana","status":4,"duracao":60},
                {"usuario_id":8,"nome":"Bruno","status":4,"duracao":0},
                {"usuario_id":9,"nome":"Caio","status":1,"duracao":null},
                {"usuario_id":10,"nome":"Duda","status":2},
                {"usuario_id":11,"nome":"Eva","status":5},
                {"usuario_id":12,"nome":"Fábio","status":3}]}"#,
        );
        let bolha = bolha_de_chamada(&grupo).expect("a bolha do grupo");
        assert!(bolha.em_grupo);
        assert_eq!(
            bolha.participantes,
            [
                ("Ana".into(), DetalheDaChamada::Duracao("01:00".into())),
                ("Bruno".into(), DetalheDaChamada::Duracao("00:00".into())),
                ("Caio".into(), DetalheDaChamada::Perdida),
                ("Duda".into(), DetalheDaChamada::Recusou),
                ("Eva".into(), DetalheDaChamada::Desconectou),
                ("Fábio".into(), DetalheDaChamada::Nenhum),
            ]
        );
        // O JSON que não se lê: a chamada vazia, como no web.
        let invalida = bolha_de_chamada(&chamada("não é json")).expect("a bolha vazia");
        assert_eq!(
            (invalida.tipo, invalida.situacao, invalida.detalhe, invalida.em_grupo),
            (
                TipoChamada::Audio,
                SituacaoDaChamada::Outra,
                DetalheDaChamada::Nenhum,
                false
            )
        );
        // Só a mensagem com a chamada sozinha e à mostra.
        assert_eq!(bolha_de_chamada(&texto(1, "oi")), None);
        let oculta = Mensagem {
            excluida_em: Some(AGORA),
            ..encerrada
        };
        assert_eq!(bolha_de_chamada(&oculta), None);
        assert_eq!(nome_e_detalhe("Bruno", "02:05"), "Bruno · 02:05");
        assert_eq!(nome_e_detalhe("Bruno", ""), "Bruno");
    }

    #[test]
    fn a_bolha_provisoria_mostra_o_texto_ou_um_marcador_nunca_vazia() {
        let varios = mensagem(
            1,
            vec![
                conteudo(TipoConteudo::Imagem, "abc"),
                conteudo(TipoConteudo::Texto, " Olha a foto "),
                conteudo(TipoConteudo::Texto, "   "),
                conteudo(TipoConteudo::Texto, "<b>e esta</b>"),
            ],
        );
        assert_eq!(
            partes_da_bolha(&varios),
            [
                ParteDaBolha::Marcador(Marcador::Imagem),
                ParteDaBolha::Texto("Olha a foto".into()),
                ParteDaBolha::Texto("<b>e esta</b>".into()),
            ],
            "um conteúdo por parte, na ordem, sem os vazios, e o HTML como texto"
        );
        for (tipo, esperado) in [
            (TipoConteudo::Imagem, Marcador::Imagem),
            (TipoConteudo::Arquivo, Marcador::AnexoOuChamada),
            (TipoConteudo::Audio, Marcador::AnexoOuChamada),
            (TipoConteudo::GravacaoAudio, Marcador::AnexoOuChamada),
            (TipoConteudo::Chamada, Marcador::AnexoOuChamada),
            (TipoConteudo::Figurinha, Marcador::Figurinha),
            (TipoConteudo::Enquete, Marcador::Votacao),
            (TipoConteudo::Localizacao, Marcador::Localizacao),
            (TipoConteudo::Desconhecido, Marcador::Desconhecido),
        ] {
            assert_eq!(
                partes_da_bolha(&mensagem(2, vec![conteudo(tipo, "x")])),
                [ParteDaBolha::Marcador(esperado)],
                "{tipo:?}"
            );
        }
        // Sem nada a mostrar (sem conteúdo, ou só texto em branco): o marcador, nunca vazia.
        for vazia in [mensagem(3, Vec::new()), texto(3, " \n ")] {
            assert_eq!(
                partes_da_bolha(&vazia),
                [ParteDaBolha::Marcador(Marcador::Desconhecido)]
            );
        }
        let oculta = Mensagem {
            excluida_em: Some(AGORA),
            ..texto(4, "segredo")
        };
        assert_eq!(
            partes_da_bolha(&oculta),
            [ParteDaBolha::Marcador(Marcador::Oculta)],
            "a oculta não mostra o texto"
        );
        // Revelada, a oculta mostra o conteúdo original (3.6), com os marcadores dos outros tipos.
        assert_eq!(partes_do_conteudo(&oculta), [ParteDaBolha::Texto("segredo".into())]);
        let oculta_com_imagem = Mensagem {
            excluida_em: Some(AGORA),
            ..mensagem(
                5,
                vec![
                    conteudo(TipoConteudo::Imagem, "x"),
                    conteudo(TipoConteudo::Texto, " legenda "),
                ],
            )
        };
        assert_eq!(
            partes_do_conteudo(&oculta_com_imagem),
            [
                ParteDaBolha::Marcador(Marcador::Imagem),
                ParteDaBolha::Texto("legenda".into())
            ]
        );
    }

    fn marcador_de_teste(marcador: Marcador) -> String {
        format!("[{marcador:?}]")
    }

    #[test]
    fn as_linhas_da_bolha_quebram_onde_a_mensagem_quebra_com_as_mencoes() {
        let t = |s: &str| Trecho::Texto(s.into());
        let partes = [
            ParteDaBolha::Marcador(Marcador::Imagem),
            ParteDaBolha::Texto("oi @[Ana](7),\r\n\r\n  tudo @[Bia\nLima](8)\rcerto?".into()),
        ];
        assert_eq!(
            linhas_da_bolha(&partes, marcador_de_teste),
            vec![
                vec![Trecho::Marcador("[Imagem]".into())],
                vec![
                    t("oi "),
                    Trecho::Mencao {
                        nome: "Ana".into(),
                        usuario_id: 7
                    },
                    t(",")
                ],
                vec![],
                vec![
                    t("  tudo "),
                    Trecho::Mencao {
                        nome: "Bia Lima".into(),
                        usuario_id: 8
                    }
                ],
                vec![t("certo?")],
            ]
        );
    }

    /// O marcador de mais de uma linha (a votação, 3.14): uma linha da bolha para cada.
    #[test]
    fn o_marcador_de_duas_linhas_fica_com_duas_linhas_na_bolha() {
        let partes = [
            ParteDaBolha::Marcador(Marcador::Votacao),
            ParteDaBolha::Texto("e aí?".into()),
        ];
        let linhas = linhas_da_bolha(&partes, |_| "📊 Votação\nAbra a votação no web".into());
        assert_eq!(
            linhas,
            vec![
                vec![Trecho::Marcador("📊 Votação".into())],
                vec![Trecho::Marcador("Abra a votação no web".into())],
                vec![Trecho::Texto("e aí?".into())],
            ]
        );
        assert_eq!(
            markdown_da_bolha(&linhas),
            "*📊 Votação*\\\n*Abra a votação no web*\\\ne aí\\?"
        );
    }

    #[test]
    fn o_markdown_da_bolha_escapa_a_pontuacao_e_monta_mencao_marcador_e_quebras() {
        let linhas = vec![
            vec![Trecho::Marcador(" 📊 Votação ".into())],
            vec![
                Trecho::Texto("<b>oi</b> ".into()),
                Trecho::Mencao {
                    nome: "Ana_B".into(),
                    usuario_id: 7,
                },
            ],
            vec![],
            vec![Trecho::Texto(" \tx".into())],
        ];
        assert_eq!(
            markdown_da_bolha(&linhas),
            "*📊 Votação*\\\n\\<b\\>oi\\<\\/b\\> [@Ana\\_B](mention:7)\\\n\u{A0}\\\n\u{A0}\u{A0}\u{A0}\u{A0}\u{A0}x"
        );
    }

    /// O *link* (3.16): um trecho com o texto como foi escrito e o destino, e no Markdown o
    /// `[texto](<destino>)` escapado.
    #[test]
    fn o_link_vira_trecho_da_bolha_e_link_do_markdown() {
        let t = |s: &str| Trecho::Texto(s.into());
        let link = |texto: &str, destino: &str| Trecho::Link {
            texto: texto.into(),
            destino: destino.into(),
        };
        let partes = [ParteDaBolha::Texto(
            "veja www.a.com/x_y.\nhttps://b.com/(c) @[Ana](7)".into(),
        )];
        let linhas = linhas_da_bolha(&partes, marcador_de_teste);
        assert_eq!(
            linhas,
            vec![
                vec![t("veja "), link("www.a.com/x_y", "https://www.a.com/x_y"), t(".")],
                vec![
                    link("https://b.com/(c)", "https://b.com/(c)"),
                    t(" "),
                    Trecho::Mencao {
                        nome: "Ana".into(),
                        usuario_id: 7
                    }
                ],
            ]
        );
        assert_eq!(
            markdown_da_bolha(&linhas),
            "veja [www\\.a\\.com\\/x\\_y](<https\\:\\/\\/www\\.a\\.com\\/x\\_y>)\\.\\\n\
             [https\\:\\/\\/b\\.com\\/\\(c\\)](<https\\:\\/\\/b\\.com\\/\\(c\\)>) [@Ana](mention:7)"
        );
    }

    /// W1: nada do que a pessoa escreve vira HTML, formatação, título, lista, citação, tabela,
    /// código ou *link* do Markdown. O Markdown da bolha, lido pelo mesmo leitor do `Markdown` do
    /// Aylis, dá um parágrafo só, com o texto de cada linha como foi escrito. Os únicos *links*
    /// são as menções e os da regra do web (3.16), na ordem e com o destino exato, e todos abrem
    /// só no navegador.
    #[test]
    fn o_texto_da_mensagem_aparece_como_foi_escrito_nunca_como_html_nem_formatacao() {
        use aylis::markdown::{Block, Inline, parse};
        use conversa_modelo::texto::abre_no_navegador;
        // Os *links* seguidos com o mesmo destino contam como um (o leitor parte o texto de um
        // *link* em vários pedaços).
        fn sem_repetir(destinos: Vec<String>) -> Vec<String> {
            let mut saida: Vec<String> = Vec::new();
            for destino in destinos {
                if saida.last() != Some(&destino) {
                    saida.push(destino);
                }
            }
            saida
        }
        let casos = [
            "<b>negrito?</b> <script>alert(1)</script> <img src=x onerror=y>",
            "**negrito** _itálico_ ~~riscado~~ `código` ***os dois***",
            "# título\n## outro\nTítulo\n===\nSub\n---",
            "1. um\n2) dois\n- três\n+ quatro\n* cinco\n- [ ] tarefa",
            "> citação\n>> dentro",
            "| a | b |\n|---|---|\n| 1 | 2 |",
            // A cerca que não abre bloco no web (o espaço antes da linguagem) e a de tis ficam
            // como texto; o bloco de código de verdade é da 7.14 (o teste abaixo).
            "``` js\nconst a = 1\n```\n~~~\nb\n~~~",
            "x\n    recuado como código\n\tcom tab\n  - lista recuada",
            "[link](http://exemplo.com) <http://exemplo.com> ![img](x.png) [ref]\n\n[ref]: http://x",
            "&amp; &lt;b&gt; &#65; \\* \\ fim\\",
            "a\n\n\nb\n***\n___",
            "@[Ana](7) <b>@[<i>x</i>](8)</b>",
            "linha com espaços no fim   \nfim",
            // Os *links* (3.16): o `javascript:` e o *link* do Markdown nunca viram *link*.
            "[x](javascript:alert(1)) javascript:alert(1) <javascript:alert(1)> [y](<javascript:x>)",
            "veja https://a.com/x_(y)*z~`[]\\&amp;?q=1, e www.b.com.",
            "(https://pt.wikipedia.org/wiki/Java_(linguagem)) <https://c.com> \"https://d.com\"",
            "recuados:\n  https://a.com\n\twww.b.com/<b>\n@[Ana](7)https://c.com/@[Bia](8)",
            "[https://a.com](https://b.com) ![i](https://c.com/x.png) https://d.com/**x**",
            // O caractere de controle fica no link (o `\s` não o tira): o destino entre `<` e `>`
            // o aceita.
            "controle: https://a.com/\u{7}x\u{1F}y fim",
        ];
        for texto in casos {
            // O texto chega aparado (`partes_da_bolha`).
            assert_eq!(texto, texto.trim(), "o caso {texto:?} já vem aparado");
            let linhas = linhas_da_bolha(&[ParteDaBolha::Texto(texto.into())], marcador_de_teste);
            let blocos = parse(&markdown_da_bolha(&linhas));
            let [Block::Paragraph(inlines)] = blocos.as_slice() else {
                panic!("{texto:?} não deu um parágrafo só: {blocos:?}");
            };
            let mut lido = String::new();
            let mut links = Vec::new();
            for inline in inlines {
                match inline {
                    Inline::Text { text, emphasis, link } => {
                        assert!(
                            !emphasis.bold && !emphasis.italic && !emphasis.code && !emphasis.strike,
                            "{texto:?}: formatação em {text:?}"
                        );
                        if let Some(link) = link {
                            assert!(
                                link.starts_with("mention:") || abre_no_navegador(link),
                                "{texto:?}: link {link:?}"
                            );
                            links.push(link.clone());
                        }
                        lido.push_str(text);
                    }
                    Inline::Break => lido.push('\n'),
                    Inline::Image { .. } => panic!("{texto:?}: imagem"),
                }
            }
            let trechos = separar_texto(texto);
            let destinos: Vec<String> = trechos
                .iter()
                .filter_map(|t| match t {
                    TrechoDeTexto::Texto(_) => None,
                    TrechoDeTexto::Mencao { usuario_id, .. } => Some(format!("mention:{usuario_id}")),
                    TrechoDeTexto::Link(url) => Some(destino_do_link(url)),
                })
                .collect();
            assert_eq!(sem_repetir(links), sem_repetir(destinos), "{texto:?}: os links");
            // O que deve aparecer: as menções como @Nome, os *links* como foram escritos, o
            // recuo e a linha vazia com o espaço fixo.
            let esperado: String = trechos
                .into_iter()
                .map(|t| match t {
                    TrechoDeTexto::Texto(t) | TrechoDeTexto::Link(t) => t,
                    TrechoDeTexto::Mencao { nome, .. } => format!("@{nome}"),
                })
                .collect::<String>()
                .split('\n')
                .map(|linha| {
                    let resto = linha.trim_start_matches([' ', '\t']);
                    let recuo: String = linha[..linha.len() - resto.len()]
                        .chars()
                        .map(|c| if c == '\t' { "\u{A0}".repeat(4) } else { "\u{A0}".into() })
                        .collect();
                    if linha.is_empty() {
                        "\u{A0}".to_string()
                    } else {
                        format!("{recuo}{resto}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(lido, esperado, "{texto:?}");
        }
    }

    /// O bloco de código (7.14, MSG-15): uma linha da bolha só dele, sem as quebras que o separam
    /// do texto, e no Markdown o bloco cercado (a faixa com a linguagem é do `code_header` do
    /// `Markdown`, IR-86), que o leitor do `Markdown` do Aylis lê como código, com a linguagem e o
    /// texto exatos.
    #[test]
    fn o_bloco_de_codigo_fica_numa_linha_so_dele_e_vira_bloco_do_markdown() {
        use aylis::markdown::{Block, parse};
        let t = |s: &str| Trecho::Texto(s.into());
        let codigo = |conteudo: &str, linguagem: Option<&str>| Trecho::Codigo {
            conteudo: conteudo.into(),
            linguagem: linguagem.map(Into::into),
        };
        let partes = [ParteDaBolha::Texto(
            "antes\n```ts\nconst a = '````';\n```\n\nmeio\n```\nx < y && z\n```".into(),
        )];
        let linhas = linhas_da_bolha(&partes, marcador_de_teste);
        assert_eq!(
            linhas,
            vec![
                vec![t("antes")],
                vec![codigo("const a = '````';", Some("ts"))],
                // A linha vazia que a pessoa deixou fica; a quebra do bloco, não.
                vec![],
                vec![t("meio")],
                vec![codigo("x < y && z", None)],
            ]
        );
        let markdown = markdown_da_bolha(&linhas);
        assert_eq!(
            markdown,
            "antes\n\n`````ts\nconst a = '````';\n`````\n\n\u{A0}\\\nmeio\n\n```\nx < y && z\n```"
        );
        let blocos = parse(&markdown);
        let codigos: Vec<(&str, &str)> = blocos
            .iter()
            .filter_map(|b| match b {
                Block::Code { lang, text } => Some((lang.as_str(), text.as_str())),
                _ => None,
            })
            .collect();
        assert_eq!(codigos, vec![("ts", "const a = '````';"), ("", "x < y && z")]);
        // Sem a linha em itálico de antes (o contorno da IR-86): só os dois parágrafos do texto.
        let paragrafos = blocos.iter().filter(|b| matches!(b, Block::Paragraph(_))).count();
        assert_eq!(paragrafos, 2, "{blocos:?}");
    }

    /// Só o bloco: a bolha é ele (a do `TipoExibicao::Codigo`), e a cerca do bloco que termina
    /// colado nas crases também vale.
    #[test]
    fn a_mensagem_so_de_codigo_e_o_bloco_colado_nas_crases() {
        let linhas = linhas_da_bolha(&[ParteDaBolha::Texto("```py\nprint(1)```".into())], marcador_de_teste);
        assert_eq!(
            linhas,
            vec![vec![Trecho::Codigo {
                conteudo: "print(1)".into(),
                linguagem: Some("py".into())
            }]]
        );
        assert_eq!(markdown_da_bolha(&linhas), "```py\nprint(1)\n```");
        // O texto sem bloco continua como antes: uma linha, escapada.
        let sem_bloco = linhas_da_bolha(&[ParteDaBolha::Texto("``` não é bloco```".into())], marcador_de_teste);
        assert_eq!(markdown_da_bolha(&sem_bloco), "\\`\\`\\` não é bloco\\`\\`\\`");
    }

    /// A prévia de um bloco como o `Markdown` da bolha a monta: o `code_header` e o
    /// `code_previews` do form (IR-86), na largura `largura`, com a fonte de teste (7 por letra).
    fn previa_da_bolha(markdown: &str, cru: &[usize]) -> aylis::markdown::Layout {
        use aylis::markdown::{CodeBlocks, CodeLabels, Layout, Palette, parse, span_schemes};
        let mut paleta = Palette::from_theme(&aylis::core::Theme::light(), 0.0);
        paleta.spans = span_schemes("mention");
        paleta.code_blocks = Some(CodeBlocks {
            max_height: 240.0,
            previews: span_schemes("md, markdown, csv, tsv"),
            open: Vec::new(),
            raw: cru.to_vec(),
            header_bg: aylis::core::Color::BLACK,
            labels: CodeLabels::default(),
        });
        let mut medir = |s: &str, _: &aylis::core::TextStyle| s.chars().count() as f32 * 7.0;
        let mut imagens = |_: &str| None;
        Layout::build(&parse(markdown), 400.0, &paleta, &mut medir, &mut imagens)
    }

    fn textos_da_previa(layout: &aylis::markdown::Layout) -> Vec<String> {
        layout
            .items
            .iter()
            .filter_map(|i| match i {
                aylis::markdown::Item::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// O ```` ```md ```` vai cercado, como foi escrito (o "Copiar" copia o original), e a prévia
    /// do Aylis (o "Visualizar" do web, `useMarkdown.ts`) sai formatada, sem HTML e sem menção de
    /// mentira: o `mention:` escrito no bloco não vira *link*, e o *link* que não é `http`/`https`
    /// continua sem abrir.
    #[test]
    fn o_bloco_md_vai_cercado_e_a_previa_nao_tem_mencao_de_mentira() {
        use aylis::markdown::Item;
        let conteudo =
            "# Título\n- item [Ana](mention:7) <mention:8>\n\n[r]:  Mention:9\n\n<b>x</b> [y](javascript:z) [r]";
        let texto = format!("```md\n{conteudo}\n```");
        let linhas = linhas_da_bolha(&[ParteDaBolha::Texto(texto.clone())], marcador_de_teste);
        let markdown = markdown_da_bolha(&linhas);
        assert_eq!(markdown, texto, "o bloco como foi escrito");
        let previa = previa_da_bolha(&markdown, &[]);
        let textos = textos_da_previa(&previa);
        assert!(textos.iter().any(|t| t.contains("Título")), "o título: {textos:?}");
        assert!(!textos.iter().any(|t| t.contains("# Título")), "formatado: {textos:?}");
        assert!(textos.iter().any(|t| t.contains("Ana")), "{textos:?}");
        let links: Vec<String> = previa
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text { link: Some(link), .. } => Some(link.clone()),
                _ => None,
            })
            .collect();
        assert!(!links.is_empty(), "os links continuam links: {textos:?}");
        for link in &links {
            assert!(
                !link.to_ascii_lowercase().starts_with("mention:"),
                "menção de mentira: {link:?}"
            );
            assert!(!conversa_modelo::texto::abre_no_navegador(link), "{link:?}");
        }
        // O "Copiar" leva o original, e o "Código" mostra o texto cru.
        let copia = previa.items.iter().find_map(|i| match i {
            Item::Copy { text, .. } => Some(text.clone()),
            _ => None,
        });
        assert_eq!(copia.as_deref(), Some(conteudo));
        let cru = textos_da_previa(&previa_da_bolha(&markdown, &[0]));
        assert!(cru.iter().any(|t| t.contains("# Título")), "o código: {cru:?}");
    }

    /// A tabela do ```` ```csv ```` (7.32, MSG-26; W `tabelaCsv.ts`): na bolha, o bloco cercado com
    /// os dados originais; na prévia, as células, com o "Copiar" dos dados como vieram.
    #[test]
    fn o_bloco_csv_vai_cercado_e_a_previa_e_a_tabela() {
        let dados = "nome;valor\nAna;10\nBia;2,5";
        let texto = format!("```csv\n{dados}\n```");
        let linhas = linhas_da_bolha(&[ParteDaBolha::Texto(texto.clone())], marcador_de_teste);
        let markdown = markdown_da_bolha(&linhas);
        assert_eq!(markdown, texto);
        let previa = previa_da_bolha(&markdown, &[]);
        let textos = textos_da_previa(&previa);
        for celula in ["nome", "valor", "Ana", "10", "Bia", "2,5"] {
            assert!(textos.iter().any(|t| t == celula), "{celula}: {textos:?}");
        }
        assert!(
            !textos.iter().any(|t| t.contains("nome;valor")),
            "a tabela, não o texto: {textos:?}"
        );
        let copia = previa.items.iter().find_map(|i| match i {
            aylis::markdown::Item::Copy { text, .. } => Some(text.clone()),
            _ => None,
        });
        assert_eq!(copia.as_deref(), Some(dados), "o Copiar leva os dados originais");
    }

    /// O que o clique nas faixas dos blocos mudou (o `on_code_toggle`, IR-86) e volta ao
    /// `Markdown` como o `code_open` e o `code_raw`.
    #[test]
    fn o_visual_dos_blocos_guarda_os_abertos_e_os_em_codigo() {
        let mut visual = VisualDosBlocos::default();
        assert!(visual.vazio());
        assert!(visual.aplicar("open:2") && visual.aplicar("open:0") && visual.aplicar("raw:1"));
        assert_eq!(
            (visual.abertos(), visual.como_codigo()),
            ("0,2".to_string(), "1".to_string())
        );
        assert!(visual.aplicar("close:2") && visual.aplicar("view:1"));
        assert_eq!(
            (visual.abertos(), visual.como_codigo()),
            ("0".to_string(), String::new())
        );
        assert!(!visual.aplicar("abrir:1") && !visual.aplicar("open") && !visual.aplicar("open:x"));
        assert!(visual.aplicar("close:0") && visual.vazio());
    }

    /// As mensagens das *fixtures* (TODO 3.4: os tipos 1 a 9 e um desconhecido): toda bolha tem
    /// o que mostrar, e cada tipo sem a bolha própria tem o marcador dele.
    #[test]
    fn as_mensagens_das_fixtures_nunca_dao_bolha_vazia() {
        let ler = |nome: &str| -> Vec<Mensagem> {
            serde_json::from_value::<Vec<conversa_rede::dto::MensagemDto>>(conversa_testes::fixtures::ler_json(nome))
                .unwrap_or_else(|erro| panic!("{nome}: {erro}"))
                .into_iter()
                .map(conversa_rede::dto::MensagemDto::para_modelo)
                .collect()
        };
        let antigas = ler("mensagens.json");
        let atuais = ler("mensagens-atuais.json");
        let mut tipos = std::collections::HashSet::new();
        for m in antigas.iter().chain(&atuais) {
            tipos.extend(m.conteudos.iter().map(|c| c.tipo));
            let partes = partes_da_bolha(m);
            assert!(!partes.is_empty(), "a {}", m.id);
            assert!(
                partes
                    .iter()
                    .all(|p| !matches!(p, ParteDaBolha::Texto(t) if t.trim().is_empty())),
                "a {}: {partes:?}",
                m.id
            );
        }
        // Os tipos 6 a 9 e um desconhecido (os outros estão no teste de cima).
        assert!(
            (6..=9).all(|codigo| tipos.contains(&TipoConteudo::de(codigo)))
                && tipos.contains(&TipoConteudo::Desconhecido),
            "as fixtures têm os tipos 6 a 9 e um desconhecido: {tipos:?}"
        );
        let marcadores = |m: &Mensagem| -> Vec<Marcador> {
            partes_da_bolha(m)
                .into_iter()
                .filter_map(|p| match p {
                    ParteDaBolha::Marcador(marcador) => Some(marcador),
                    ParteDaBolha::Texto(_) => None,
                })
                .collect()
        };
        assert_eq!(marcadores(&antigas[2]), [Marcador::Oculta]);
        assert_eq!(
            marcadores(&antigas[5]),
            [Marcador::Votacao, Marcador::Localizacao, Marcador::Figurinha]
        );
        assert_eq!(
            marcadores(&atuais[1]),
            [
                Marcador::Localizacao,
                Marcador::AnexoOuChamada,
                Marcador::AnexoOuChamada,
                Marcador::Desconhecido
            ]
        );
    }

    #[test]
    fn a_comparacao_acha_as_anteriores_as_novas_e_o_que_mudou() {
        let de = |ids: &[i64]| ids.iter().map(|&id| texto(id, "a")).collect::<Vec<_>>();
        let tela = de(&[5, 6, 7]);
        assert_eq!(comparar_listas(&[], &tela), MudancaNaLista::Outra, "a primeira lista");
        assert_eq!(
            comparar_listas(&tela, &tela),
            MudancaNaLista::Pontas {
                antes: 0,
                depois: 0,
                conteudo: false
            }
        );
        assert_eq!(
            comparar_listas(&tela, &de(&[2, 3, 4, 5, 6, 7, 8])),
            MudancaNaLista::Pontas {
                antes: 3,
                depois: 1,
                conteudo: false
            },
            "as anteriores no topo e uma nova no fim"
        );
        let mut mudou = de(&[1, 5, 6, 7]);
        mudou[2] = texto(6, "editada");
        assert_eq!(
            comparar_listas(&tela, &mudou),
            MudancaNaLista::Pontas {
                antes: 1,
                depois: 0,
                conteudo: true
            }
        );
        assert_eq!(
            comparar_listas(&tela, &de(&[5, 7])),
            MudancaNaLista::Outra,
            "uma saiu do meio"
        );
        assert_eq!(
            comparar_listas(&de(&[5, 6, -1]), &de(&[5, 6, 9])),
            MudancaNaLista::Outra,
            "a otimista virou a salva"
        );
        assert_eq!(comparar_listas(&tela, &de(&[6, 7, 8])), MudancaNaLista::Outra);
        assert_eq!(comparar_listas(&tela, &[]), MudancaNaLista::Outra);
    }

    /// TODO 3.8: o arranjo de cada linha vem da data efetiva (o `visivel_em` da agendada vence o
    /// `inserida`) no fuso dado; a mesma lista muda de dia com o fuso, e na direta não há nome.
    #[test]
    fn o_arranjo_da_linha_vem_da_data_efetiva_no_fuso() {
        let em = |id: i64, de: i64, quando: OffsetDateTime| Mensagem {
            remetente_id: de,
            inserida: quando,
            ..texto(id, "oi")
        };
        let lista = vec![
            em(1, 8, datetime!(2026-11-12 23:30 UTC)),
            em(2, 8, datetime!(2026-11-13 01:00 UTC)),
            // A agendada: salva no dia 10, à mostra no dia 13 (o dia é o do `visivel_em`).
            Mensagem {
                visivel_em: Some(datetime!(2026-11-13 12:00 UTC)),
                ..em(3, 9, datetime!(2026-11-10 08:00 UTC))
            },
        ];
        let arranjos = |fuso: UtcOffset, grupo: bool| {
            (0..lista.len())
                .map(|i| arranjo_da_linha(&lista, i, 7, grupo, |_| fuso).expect("a linha"))
                .collect::<Vec<_>>()
        };
        let dias = |a: &[ArranjoDaLinha]| a.iter().map(|a| a.dia).collect::<Vec<_>>();
        let nomes = |a: &[ArranjoDaLinha]| a.iter().map(|a| (a.remetente, a.mudou_remetente)).collect::<Vec<_>>();
        // Em UTC: o dia 12, e o 13 nas outras duas (a terceira, de outra pessoa, com o espaço).
        let utc = arranjos(UtcOffset::UTC, true);
        assert_eq!(
            dias(&utc),
            [Some(date!(2026 - 11 - 12)), Some(date!(2026 - 11 - 13)), None]
        );
        assert_eq!(nomes(&utc), [(true, false), (true, false), (true, true)]);
        // Em Brasília: as duas primeiras no dia 12 (a segunda sem o nome), a agendada no 13.
        let brasilia = arranjos(offset!(-3), true);
        assert_eq!(
            dias(&brasilia),
            [Some(date!(2026 - 11 - 12)), None, Some(date!(2026 - 11 - 13))]
        );
        assert_eq!(nomes(&brasilia), [(true, false), (false, false), (true, false)]);
        // Na direta, nunca o nome; o espaço na troca de remetente continua.
        let direta = arranjos(UtcOffset::UTC, false);
        assert_eq!(nomes(&direta), [(false, false), (false, false), (false, true)]);
        // Fora da lista, nada.
        assert_eq!(arranjo_da_linha(&lista, 3, 7, true, |_| UtcOffset::UTC), None);
    }

    /// TODO 3.8: a hora da bolha é a da data efetiva no fuso dado.
    #[test]
    fn a_hora_da_bolha_e_a_da_data_efetiva_no_fuso() {
        let salva = Mensagem {
            inserida: datetime!(2026-11-13 02:05 UTC),
            ..texto(1, "oi")
        };
        assert_eq!(hora_da_mensagem(&salva, |_| offset!(-3)), "23:05");
        assert_eq!(hora_da_mensagem(&salva, |_| UtcOffset::UTC), "02:05");
        let agendada = Mensagem {
            visivel_em: Some(datetime!(2026-11-13 10:30 UTC)),
            ..salva
        };
        assert_eq!(hora_da_mensagem(&agendada, |_| offset!(-3)), "07:30");
    }

    #[test]
    fn so_a_de_outro_no_servidor_nao_vista_e_nao_saindo_vai_como_vista() {
        let nao_vista = Mensagem {
            visualizada: false,
            ..texto(10, "oi")
        };
        assert!(a_marcar_como_vista(&nao_vista, 7));
        assert!(!a_marcar_como_vista(&texto(10, "oi"), 7), "já vista");
        assert!(!a_marcar_como_vista(&nao_vista, 8), "minha");
        let otimista = Mensagem {
            id: -1,
            ..nao_vista.clone()
        };
        assert!(!a_marcar_como_vista(&otimista, 7), "ainda no aparelho");
        let saindo = Mensagem {
            enviando: true,
            ..nao_vista
        };
        assert!(!a_marcar_como_vista(&saindo, 7), "saindo");
    }

    #[test]
    fn a_linha_conta_como_vista_com_o_fim_a_mostra() {
        // A lista tem 300; a linha tem 60.
        assert!(fim_a_mostra(0.0, 60.0, 300.0), "inteira, no alto");
        assert!(fim_a_mostra(240.0, 60.0, 300.0), "inteira, no fim");
        assert!(fim_a_mostra(241.5, 60.0, 300.0), "a folga de 2");
        assert!(!fim_a_mostra(250.0, 60.0, 300.0), "o fim cortado embaixo");
        assert!(
            fim_a_mostra(-30.0, 60.0, 300.0),
            "o começo cortado em cima, o fim à mostra"
        );
        assert!(!fim_a_mostra(-70.0, 60.0, 300.0), "acima da lista");
        // A mais alta que a lista: só com o fim à mostra.
        assert!(fim_a_mostra(-200.0, 400.0, 300.0));
        assert!(!fim_a_mostra(-50.0, 400.0, 300.0));
    }

    #[test]
    fn a_reacao_conta_como_vista_com_algum_pedaco_a_mostra() {
        assert!(algo_a_mostra(0.0, 60.0, 300.0), "inteira");
        assert!(algo_a_mostra(250.0, 60.0, 300.0), "o fim cortado embaixo");
        assert!(algo_a_mostra(-50.0, 60.0, 300.0), "o começo cortado em cima");
        assert!(algo_a_mostra(-50.0, 400.0, 300.0), "a mais alta que a lista");
        assert!(!algo_a_mostra(-60.0, 60.0, 300.0), "logo acima da lista");
        assert!(!algo_a_mostra(300.0, 60.0, 300.0), "logo abaixo da lista");
    }

    #[test]
    fn so_a_minha_no_servidor_com_reacao_de_outros_avisa() {
        let reacao = |emoji: &str, quantidade: i32, reagiu: bool| conversa_modelo::mensagem::Reacao {
            emoji: emoji.into(),
            quantidade,
            reagiu,
            usuarios: Vec::new(),
        };
        let com = |id: i64, reacoes| Mensagem { reacoes, ..minha(id) };
        // Dois no 👍 (um sou eu) e um no ❤️: duas de outros.
        let duas = com(10, vec![reacao("👍", 2, true), reacao("❤️", 1, false)]);
        assert_eq!(reacoes_de_outros(&duas), 2);
        assert_eq!(reacao_a_avisar(&duas, 7), Some((10, 2)));
        assert_eq!(
            reacao_a_avisar(&com(11, vec![reacao("👍", 1, true)]), 7),
            None,
            "só a minha"
        );
        assert_eq!(reacao_a_avisar(&com(12, Vec::new()), 7), None, "sem reação");
        assert_eq!(reacao_a_avisar(&duas, 8), None, "de outra pessoa");
        let otimista = Mensagem { id: -3, ..duas };
        assert_eq!(reacao_a_avisar(&otimista, 7), None, "ainda no aparelho");
    }

    #[test]
    fn a_coluna_do_status_so_nas_minhas_e_vazia_na_de_chamada() {
        // `texto` vem recebida e vista.
        let vista = texto(10, "oi");
        assert_eq!(coluna_do_status(&vista, false, false), ColunaDoStatus::Nenhuma);
        assert_eq!(coluna_do_status(&vista, false, true), ColunaDoStatus::Nenhuma);
        assert_eq!(
            coluna_do_status(&vista, true, false),
            ColunaDoStatus::Icone(StatusEntrega::Lida)
        );
        assert_eq!(coluna_do_status(&vista, true, true), ColunaDoStatus::Vazia);
        let oculta = Mensagem {
            excluida_em: Some(AGORA),
            recebida: true,
            visualizada: false,
            ..texto(11, "oi")
        };
        assert_eq!(
            coluna_do_status(&oculta, true, false),
            ColunaDoStatus::Icone(StatusEntrega::Entregue),
            "a oculta também"
        );
        let otimista = Mensagem {
            id: -2,
            ..texto(0, "oi")
        };
        assert_eq!(
            coluna_do_status(&otimista, true, false),
            ColunaDoStatus::Icone(StatusEntrega::Enviando)
        );
    }

    /// Uma do Bruno (8) ainda não vista, ou uma minha (7).
    fn do_bruno(id: i64) -> Mensagem {
        Mensagem {
            visualizada: false,
            ..texto(id, "oi")
        }
    }

    fn minha(id: i64) -> Mensagem {
        Mensagem {
            remetente_id: 7,
            ..texto(id, "oi")
        }
    }

    // Os testes do indicador "Últimas" do web (`tests/unit/MessageList.test.ts`), portados.

    #[test]
    fn ao_abrir_com_nao_lidas_a_linha_fica_acima_da_primeira_nao_lida() {
        let lista = [texto(1, "oi"), minha(2), do_bruno(3), do_bruno(4)];
        assert_eq!(LinhaUltimas::na_abertura(&lista, 7, 2).antes_de(), Some(3));
        // O contador em zero: a marca que ficou sem a vista não cria a linha.
        assert_eq!(LinhaUltimas::na_abertura(&lista, 7, 0).antes_de(), None);
        // Só as minhas e as já vistas: sem linha.
        assert_eq!(LinhaUltimas::na_abertura(&lista[..2], 7, 3).antes_de(), None);
        assert_eq!(LinhaUltimas::na_abertura(&[], 7, 3).antes_de(), None);
    }

    #[test]
    fn mensagem_nova_sem_foco_cria_a_linha_acima_dela_e_as_seguintes_nao_a_movem() {
        let mut linha = LinhaUltimas::na_abertura(&[texto(1, "oi")], 7, 0);
        assert!(linha.chegaram(&[do_bruno(2)], 7, false, 0.0), "sem foco, no fim");
        assert_eq!(linha.antes_de(), Some(2));
        assert!(!linha.chegaram(&[do_bruno(3)], 7, false, 0.0), "a seguinte não move");
        assert_eq!(linha.antes_de(), Some(2));
    }

    #[test]
    fn depois_de_perder_o_foco_a_proxima_leva_a_linha_para_ela() {
        let mut linha = LinhaUltimas::default();
        linha.chegaram(&[do_bruno(2)], 7, false, 0.0);
        linha.perdeu_o_foco();
        // Com a pessoa olhando perto do fim, a que chega não leva (e o pedido fica).
        assert!(!linha.chegaram(&[do_bruno(3)], 7, true, 100.0));
        assert_eq!(linha.antes_de(), Some(2));
        assert!(linha.chegaram(&[do_bruno(4)], 7, false, 0.0));
        assert_eq!(linha.antes_de(), Some(4));
        // Levou uma vez: a seguinte não move mais.
        assert!(!linha.chegaram(&[do_bruno(5)], 7, false, 0.0));
        assert_eq!(linha.antes_de(), Some(4));
        // Sem linha, perder o foco não muda nada.
        let mut sem = LinhaUltimas::default();
        sem.perdeu_o_foco();
        assert_eq!(sem, LinhaUltimas::default());
    }

    #[test]
    fn a_minha_ou_a_dos_outros_com_a_pessoa_olhando_perto_do_fim_nao_cria() {
        let mut linha = LinhaUltimas::default();
        assert!(!linha.chegaram(&[do_bruno(2)], 7, true, 0.0), "olhando, no fim");
        assert!(!linha.chegaram(&[do_bruno(3)], 7, true, PERTO_DO_FIM), "olhando, a 500");
        assert!(!linha.chegaram(&[minha(4)], 7, false, 0.0), "a minha");
        assert!(
            !linha.chegaram(&[texto(5, "oi")], 7, false, 0.0),
            "já vista em outro aparelho"
        );
        assert_eq!(linha.antes_de(), None);
        // Olhando, mas longe do fim: a pessoa não vê a que chegou.
        assert!(linha.chegaram(&[do_bruno(6)], 7, true, PERTO_DO_FIM + 1.0));
        assert_eq!(linha.antes_de(), Some(6));
    }

    #[test]
    fn varias_de_uma_vez_a_linha_vai_antes_da_primeira_de_outra_pessoa() {
        let mut linha = LinhaUltimas::default();
        assert!(linha.chegaram(&[minha(2), do_bruno(3), do_bruno(4)], 7, false, 0.0));
        assert_eq!(linha.antes_de(), Some(3));
    }

    // As regras da rolagem do web (`useScrollManager.ts`, o `watch` das mensagens).

    #[test]
    fn a_que_chega_leva_ao_fim_so_perto_do_fim_e_a_minha_sempre() {
        assert_eq!(ao_chegar(false, 0.0, false), AoChegar::Rolar);
        assert_eq!(ao_chegar(false, PERTO_DO_FIM, false), AoChegar::Rolar);
        assert_eq!(ao_chegar(false, PERTO_DO_FIM + 1.0, false), AoChegar::AvisarNovas);
        assert_eq!(ao_chegar(true, 5000.0, false), AoChegar::Rolar, "a minha, de longe");
        assert_eq!(
            ao_chegar(true, 0.0, true),
            AoChegar::Rolar,
            "a minha não respeita a linha"
        );
        assert_eq!(ao_chegar(false, 100.0, true), AoChegar::Ficar, "a linha segura");
        assert_eq!(
            ao_chegar(false, PERTO_DO_FIM + 1.0, true),
            AoChegar::AvisarNovas,
            "longe, avisa"
        );
    }

    #[test]
    fn a_linha_so_segura_a_lista_quando_esta_a_mostra_e_sairia_por_cima() {
        // A lista de 400, rolada 1000; o conteúdo acaba em 1500 (no fim: rolada 1100).
        assert!(
            a_ultimas_segura(1050.0, 1000.0, 1500.0, 400.0),
            "à mostra; no fim, sairia"
        );
        assert!(
            !a_ultimas_segura(1200.0, 1000.0, 1500.0, 400.0),
            "no fim, continua à mostra"
        );
        assert!(a_ultimas_segura(1000.0, 1000.0, 1500.0, 400.0), "bem no alto");
        // 🆕 `8b43965`: já fora da tela, por cima, ela não segura.
        assert!(!a_ultimas_segura(900.0, 1000.0, 1500.0, 400.0));
        // O conteúdo que não enche a lista: no fim é rolada 0, e nada sai.
        assert!(!a_ultimas_segura(10.0, 0.0, 300.0, 400.0));
    }

    /// A postagem `id` do Bruno com o `titulo`, `respostas` no total, `nao_lidas` e as `ultimas`.
    fn postagem(id: i64, titulo: Option<&str>, respostas: i32, nao_lidas: i32, ultimas: Vec<Mensagem>) -> Mensagem {
        Mensagem {
            postagem: Some(conversa_modelo::mensagem::Postagem {
                titulo: titulo.map(str::to_owned),
                respostas,
                nao_lidas,
                ultimas,
            }),
            ..texto(id, "Reunião na **sexta**")
        }
    }

    /// A resposta `id` à postagem `postagem_id`.
    fn resposta(id: i64, postagem_id: i64) -> Mensagem {
        Mensagem {
            postagem_id: Some(postagem_id),
            ..texto(id, &format!("Resposta {id}"))
        }
    }

    #[test]
    fn a_faixa_da_resposta_mostra_o_titulo_ou_o_resumo_e_so_vale_para_a_postagem_do_servidor() {
        let faixa = RespostaAPostagem::da(&postagem(200, Some("  Aviso "), 0, 0, Vec::new())).expect("a faixa");
        assert_eq!(faixa.postagem_id, 200);
        assert_eq!(faixa.remetente, "Bruno");
        assert_eq!(
            faixa.resumo,
            ResumoDaPostagem::Titulo("Aviso".into()),
            "o título, sem as pontas"
        );
        // Sem título (ou só espaços), o texto resumido; sem texto, o tipo do anexo.
        let sem_titulo = RespostaAPostagem::da(&postagem(200, Some("  "), 0, 0, Vec::new())).expect("a faixa");
        assert_eq!(
            sem_titulo.resumo,
            ResumoDaPostagem::Texto("Reunião na **sexta**".into())
        );
        let com = |tipo: TipoConteudo| Mensagem {
            conteudos: vec![conteudo(tipo, "anexo-1")],
            ..postagem(200, None, 0, 0, Vec::new())
        };
        let resumo = |m: &Mensagem| RespostaAPostagem::da(m).map(|f| f.resumo);
        assert_eq!(resumo(&com(TipoConteudo::Imagem)), Some(ResumoDaPostagem::Imagem));
        assert_eq!(resumo(&com(TipoConteudo::Audio)), Some(ResumoDaPostagem::Audio));
        assert_eq!(resumo(&com(TipoConteudo::GravacaoAudio)), Some(ResumoDaPostagem::Audio));
        assert_eq!(resumo(&com(TipoConteudo::Arquivo)), Some(ResumoDaPostagem::Arquivo));
        // A minha ainda saindo (id local) e a mensagem comum não recebem resposta.
        assert_eq!(RespostaAPostagem::da(&postagem(-3, None, 0, 0, Vec::new())), None);
        assert_eq!(RespostaAPostagem::da(&texto(5, "oi")), None);
    }

    #[test]
    fn a_faixa_da_citacao_mostra_quem_mandou_e_o_resumo_so_com_o_id_do_servidor() {
        let faixa = RespostaAMensagem::da(&texto(5, "Você vem amanhã?")).expect("a faixa");
        assert_eq!(faixa.mensagem_id, 5);
        assert_eq!(faixa.remetente, mensagem(5, Vec::new()).remetente);
        assert_eq!(faixa.resumo, ResumoDaPostagem::Texto("Você vem amanhã?".into()));
        // Sem texto, o tipo do primeiro anexo (W `resumoMensagem`); a gravação também é "Áudio".
        let com = |tipos: &[TipoConteudo]| {
            let conteudos = tipos.iter().map(|&t| conteudo(t, "anexo-1")).collect();
            RespostaAMensagem::da(&mensagem(5, conteudos)).map(|f| f.resumo)
        };
        assert_eq!(
            com(&[TipoConteudo::Arquivo, TipoConteudo::Imagem]),
            Some(ResumoDaPostagem::Imagem)
        );
        assert_eq!(com(&[TipoConteudo::GravacaoAudio]), Some(ResumoDaPostagem::Audio));
        assert_eq!(com(&[TipoConteudo::Arquivo]), Some(ResumoDaPostagem::Arquivo));
        assert_eq!(
            com(&[TipoConteudo::Imagem, TipoConteudo::Texto]),
            Some(ResumoDaPostagem::Texto("anexo-1".into())),
            "o texto vence o anexo"
        );
        // A minha ainda saindo (id local) não vira citação.
        assert_eq!(RespostaAMensagem::da(&texto(-2, "oi")), None);
    }

    #[test]
    fn o_cartao_mostra_as_ultimas_ou_todas_e_depois_as_minhas_na_fila() {
        let ultimas = vec![resposta(202, 200), resposta(203, 200)];
        let p = postagem(200, None, 3, 1, ultimas);
        let todas = vec![resposta(201, 200), resposta(202, 200), resposta(203, 200)];
        let locais = vec![resposta(-1, 200), resposta(-2, 999)];
        let ids = |r: &RespostasDoCartao<'_>| r.visiveis.iter().map(|m| m.id).collect::<Vec<_>>();

        // Fechado: as 2 últimas e a minha desta postagem (não a de outra); o "Ver todas as 3".
        let fechado = respostas_do_cartao(&p, false, Some(&todas), &locais).expect("é postagem");
        assert_eq!(ids(&fechado), [202, 203, -1]);
        assert_eq!((fechado.total, fechado.novas, fechado.ver_todas), (3, 1, Some(false)));
        // Aberto, com as que vieram: todas; sem elas ainda, as últimas.
        let aberto = respostas_do_cartao(&p, true, Some(&todas), &locais).expect("é postagem");
        assert_eq!(ids(&aberto), [201, 202, 203, -1]);
        assert_eq!(aberto.ver_todas, Some(true), "o \"Mostrar menos\"");
        let esperando = respostas_do_cartao(&p, true, None, &[]).expect("é postagem");
        assert_eq!(ids(&esperando), [202, 203]);
        // Todas já no resumo: sem o "Ver todas".
        let duas = postagem(200, None, 2, 0, vec![resposta(202, 200), resposta(203, 200)]);
        assert_eq!(
            respostas_do_cartao(&duas, false, None, &[]).map(|r| r.ver_todas),
            Some(None)
        );
        assert_eq!(respostas_do_cartao(&texto(5, "oi"), false, None, &[]), None);
    }

    #[test]
    fn o_estado_dos_cartoes_diz_quais_postagens_mudaram() {
        let mut estado = EstadoDasPostagens::default();
        // Sem o banco, a fila vazia nova não muda nada.
        assert!(
            estado
                .trocar_as_respostas(Arc::default(), Arc::clone(&estado.todas))
                .is_empty()
        );
        // A minha na fila: a postagem dela muda; a mesma fila de novo, nada.
        let fila: RespostasLocais = Arc::new(vec![resposta(-1, 200)]);
        let todas = Arc::clone(&estado.todas);
        assert_eq!(
            estado.trocar_as_respostas(Arc::clone(&fila), Arc::clone(&todas)),
            HashSet::from([200])
        );
        assert!(
            estado
                .trocar_as_respostas(Arc::clone(&fila), Arc::clone(&todas))
                .is_empty()
        );
        // As do "Ver todas" de outra postagem: só ela muda (a 200 continua com a mesma lista).
        let mut mapa = HashMap::new();
        mapa.insert(300, Arc::new(vec![resposta(301, 300)]));
        let com_300: TodasAsRespostas = Arc::new(mapa.clone());
        assert_eq!(
            estado.trocar_as_respostas(Arc::clone(&fila), Arc::clone(&com_300)),
            HashSet::from([300])
        );
        mapa.insert(200, Arc::new(vec![resposta(201, 200)]));
        assert_eq!(
            estado.trocar_as_respostas(Arc::clone(&fila), Arc::new(mapa)),
            HashSet::from([200]),
            "a 300 com a mesma lista não muda"
        );
        // A fila que esvazia: a postagem que tinha a minha muda.
        assert_eq!(
            estado.trocar_as_respostas(Arc::default(), Arc::clone(&estado.todas)),
            HashSet::from([200])
        );
        // A lista que sai do "Ver todas" (o mapa novo sem ela): a postagem dela muda.
        assert_eq!(
            estado.trocar_as_respostas(Arc::default(), Arc::clone(&com_300)),
            HashSet::from([200]),
            "a 300 continua com a mesma lista"
        );

        // A postagem respondida: a de antes e a de agora.
        assert_eq!(estado.trocar_a_respondida(Some(200)), HashSet::from([200]));
        assert!(estado.trocar_a_respondida(Some(200)).is_empty());
        assert_eq!(estado.trocar_a_respondida(Some(300)), HashSet::from([200, 300]));
        assert_eq!(estado.trocar_a_respondida(None), HashSet::from([300]));

        // O "Ver todas" abre e fecha.
        assert!(estado.alternar(200));
        assert!(estado.abertas.contains(&200));
        assert!(!estado.alternar(200));
        assert!(estado.abertas.is_empty());
    }

    #[test]
    fn as_respostas_sao_buscadas_de_novo_quando_o_resumo_muda() {
        let p = postagem(200, None, 3, 0, vec![resposta(202, 200), resposta(203, 200)]);
        assert_eq!(chave_das_respostas(&p), Some((3, 203)));
        let nova = postagem(200, None, 4, 1, vec![resposta(203, 200), resposta(204, 200)]);
        assert_ne!(chave_das_respostas(&nova), chave_das_respostas(&p));
        assert_eq!(
            chave_das_respostas(&postagem(200, None, 0, 0, Vec::new())),
            Some((0, 0))
        );
        assert_eq!(chave_das_respostas(&texto(5, "oi")), None);
    }

    #[test]
    fn a_distancia_do_fim_nunca_e_negativa() {
        assert!((distancia_do_fim(1500.0, 1000.0, 400.0) - 100.0).abs() < f32::EPSILON);
        assert!(distancia_do_fim(1500.0, 1100.0, 400.0).abs() < f32::EPSILON, "no fim");
        assert!(
            distancia_do_fim(300.0, 0.0, 400.0).abs() < f32::EPSILON,
            "não enche a lista"
        );
    }

    #[test]
    fn o_numero_da_barra_do_envio_vai_de_0_a_100() {
        assert_eq!(por_cento_do_envio(0.0), 0);
        // O `f32` de 0,29 vezes 100 dá 28,999998: o número arredonda, não corta.
        assert_eq!(por_cento_do_envio(0.29), 29);
        assert_eq!(por_cento_do_envio(0.5), 50);
        assert_eq!(por_cento_do_envio(1.0), 100);
        assert_eq!(por_cento_do_envio(1.7), 100);
        assert_eq!(por_cento_do_envio(-0.2), 0);
        assert_eq!(por_cento_do_envio(f32::NAN), 0);
    }
}
