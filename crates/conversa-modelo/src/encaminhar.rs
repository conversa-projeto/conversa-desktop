//! O "Encaminhar" (TODO 7.9, FC-506, ENV-08; W `ForwardMessageModal.vue` e `stores/chat.ts`
//! `encaminharMensagemParaConversa`/`clonarConteudosParaEnvio`; K `feature/chat` `Encaminhar.kt` e
//! o `EnvioMensagens` com a `ReferenciaPendente` de encaminhamento):
//!
//! - **os destinos:** as conversas da lista (menos a da mensagem) e, depois, os contatos que ainda
//!   não têm a direta comigo ([`destinos_para_encaminhar`]); a busca procura no título e na
//!   descrição da linha, sem diferenciar maiúsculas ([`corresponde_a_busca`]);
//! - **os conteúdos:** os da original na ordem, renumerados de 1 a n ([`conteudos_para_encaminhar`]);
//!   o `local:` (o arquivo do computador de uma otimista), a votação e o anexo sem o identificador
//!   do servidor (`^[0-9a-f]{64}$`) ficam de fora;
//! - **a permissão** (S28: o servidor só confere o `encaminhar` e aceita os conteúdos que o cliente
//!   manda, sem conferir os dos tipos): o `encaminhar` e a de cada tipo encaminhado
//!   ([`conferir_o_encaminhar`]), conferidas na hora de mandar.

use crate::caminho_de_anexo::e_identificador_valido;
use crate::conversa::{Contato, Conversa, TipoConversa};
use crate::mensagem::{Conteudo, TipoConteudo};
use crate::permissoes::{PermissoesDeUso, codigo, codigo_do_anexo};

/// O prefixo do conteúdo da otimista com um arquivo que ainda não subiu (o do `conversa-dados`).
const PREFIXO_LOCAL: &str = "local:";

/// Para onde encaminhar (W `DestinoLista`; K `DestinoEncaminhar`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestinoEncaminhar {
    /// Uma conversa da lista; o `titulo` vazio fica com o padrão (W "Grupo sem nome", "Conversa
    /// direta").
    ParaConversa {
        conversa_id: i64,
        titulo: Option<String>,
        grupo: bool,
    },
    /// Um contato ainda sem a direta comigo: a direta é criada antes de mandar.
    ParaContato {
        contato_id: i64,
        nome: String,
        email: Option<String>,
    },
}

impl DestinoEncaminhar {
    /// A chave da linha (W `key`).
    pub fn chave(&self) -> String {
        match self {
            Self::ParaConversa { conversa_id, .. } => format!("conversa-{conversa_id}"),
            Self::ParaContato { contato_id, .. } => format!("contato-{contato_id}"),
        }
    }
}

/// Os destinos, como o web: as `conversas` (menos a de `origem`, a da mensagem) e, depois, os
/// `contatos` que ainda não têm a direta comigo (`destinatario_id` de uma direta da lista). O
/// título da conversa é a descrição, no grupo, e o nome (senão a descrição), na direta. Eu (`eu`)
/// fico de fora dos contatos: a direta comigo mesmo não é destino.
pub fn destinos_para_encaminhar(
    conversas: &[Conversa],
    contatos: &[Contato],
    origem: i64,
    eu: i64,
) -> Vec<DestinoEncaminhar> {
    let com_direta: Vec<i64> = conversas
        .iter()
        .filter(|c| c.tipo == TipoConversa::Direta)
        .filter_map(|c| c.destinatario_id)
        .collect();
    let nao_vazio = |texto: &Option<String>| texto.as_ref().filter(|t| !t.trim().is_empty()).cloned();
    let para_conversas = conversas.iter().filter(|c| c.id != origem).map(|c| {
        let grupo = c.tipo == TipoConversa::Grupo;
        let titulo = if grupo {
            nao_vazio(&c.descricao)
        } else {
            nao_vazio(&c.nome).or_else(|| nao_vazio(&c.descricao))
        };
        DestinoEncaminhar::ParaConversa {
            conversa_id: c.id,
            titulo,
            grupo,
        }
    });
    let para_contatos = contatos
        .iter()
        .filter(|c| c.id != eu && !com_direta.contains(&c.id))
        .map(|c| DestinoEncaminhar::ParaContato {
            contato_id: c.id,
            nome: c.nome.clone(),
            email: nao_vazio(&c.email),
        });
    para_conversas.chain(para_contatos).collect()
}

/// A busca do web: o `termo` (aparado, sem diferenciar maiúsculas) no "título descrição" da linha.
/// Sem termo, tudo passa.
pub fn corresponde_a_busca(titulo: &str, descricao: &str, termo: &str) -> bool {
    let termo = termo.trim().to_lowercase();
    termo.is_empty() || format!("{titulo} {descricao}").to_lowercase().contains(&termo)
}

/// O anexo que vai pelo identificador do servidor (2 a 5).
fn e_anexo(tipo: TipoConteudo) -> bool {
    matches!(
        tipo,
        TipoConteudo::Imagem | TipoConteudo::Arquivo | TipoConteudo::Audio | TipoConteudo::GravacaoAudio
    )
}

/// Os conteúdos da original para a encaminhada (W `clonarConteudosParaEnvio`; K o `EnvioMensagens`
/// com a referência de encaminhamento): pela `ordem`, renumerados de 1 a n, sem o `local:`, sem a
/// votação (FC-518: a votação não se encaminha) e sem o anexo cujo identificador não é o do
/// servidor. Os campos de cada um vão como estão (o nome e a extensão mostram o anexo na otimista).
pub fn conteudos_para_encaminhar(conteudos: &[Conteudo]) -> Vec<Conteudo> {
    let mut ordenados: Vec<&Conteudo> = conteudos
        .iter()
        .filter(|c| !c.conteudo.starts_with(PREFIXO_LOCAL))
        .filter(|c| c.tipo != TipoConteudo::Enquete)
        .filter(|c| !e_anexo(c.tipo) || e_identificador_valido(&c.conteudo))
        .collect();
    ordenados.sort_by_key(|c| c.ordem);
    ordenados
        .into_iter()
        .zip(1..)
        .map(|(c, ordem)| Conteudo {
            id: None,
            ordem,
            ..c.clone()
        })
        .collect()
}

/// Por que o encaminhamento não vai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecusaDoEncaminhar {
    /// Sem a permissão `encaminhar`.
    SemPermissao,
    /// Sem a permissão de algum tipo encaminhado: os códigos que faltam, sem repetir, na ordem do
    /// web (imagem, vídeo, áudio, arquivo) e depois figurinha e localização.
    Tipos(Vec<&'static str>),
    /// Nada a encaminhar (a original sem conteúdo que vá).
    Vazia,
}

/// A permissão de encaminhar os `conteudos` (os de [`conteudos_para_encaminhar`]): o `encaminhar`
/// e, como o servidor não confere os tipos no encaminhamento (S28), a de cada anexo (a regra do
/// [`codigo_do_anexo`]), a da figurinha e a da localização.
pub fn conferir_o_encaminhar(permissoes: &PermissoesDeUso, conteudos: &[Conteudo]) -> Result<(), RecusaDoEncaminhar> {
    if !permissoes.pode(codigo::ENCAMINHAR) {
        return Err(RecusaDoEncaminhar::SemPermissao);
    }
    if conteudos.is_empty() {
        return Err(RecusaDoEncaminhar::Vazia);
    }
    let pedidas: Vec<&'static str> = conteudos
        .iter()
        .filter_map(|c| match c.tipo {
            tipo if e_anexo(tipo) || tipo == TipoConteudo::Figurinha => {
                let nome = if c.extensao.trim().is_empty() {
                    c.nome.clone()
                } else {
                    format!("arquivo.{}", c.extensao.trim())
                };
                Some(codigo_do_anexo(tipo, &nome, None))
            }
            TipoConteudo::Localizacao => Some(codigo::LOCALIZACAO),
            _ => None,
        })
        .collect();
    let ordem = [
        codigo::IMAGEM,
        codigo::VIDEO,
        codigo::AUDIO,
        codigo::ARQUIVO,
        codigo::FIGURINHA,
        codigo::LOCALIZACAO,
    ];
    let faltam: Vec<&'static str> = ordem
        .into_iter()
        .filter(|c| pedidas.contains(c) && !permissoes.pode(c))
        .collect();
    if faltam.is_empty() {
        Ok(())
    } else {
        Err(RecusaDoEncaminhar::Tipos(faltam))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::mensagem::StatusTranscricao;

    const ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn conversa(
        id: i64,
        tipo: TipoConversa,
        descricao: Option<&str>,
        nome: Option<&str>,
        destinatario: Option<i64>,
    ) -> Conversa {
        Conversa {
            id,
            tipo,
            descricao: descricao.map(Into::into),
            nome: nome.map(Into::into),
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

    fn contato(id: i64, nome: &str, email: Option<&str>) -> Contato {
        Contato {
            id,
            nome: nome.into(),
            login: nome.to_lowercase(),
            email: email.map(Into::into),
            telefone: None,
            avatar_url: None,
            bot: false,
            criado_em: None,
        }
    }

    fn conteudo(ordem: i32, tipo: TipoConteudo, texto: &str) -> Conteudo {
        Conteudo {
            id: Some(900 + i64::from(ordem)),
            ordem,
            tipo,
            conteudo: texto.into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn conversas() -> Vec<Conversa> {
        vec![
            conversa(1, TipoConversa::Grupo, Some("Equipe"), None, None),
            conversa(2, TipoConversa::Direta, None, Some("Bruno"), Some(8)),
            conversa(3, TipoConversa::Grupo, Some(" "), None, None),
        ]
    }

    fn contatos() -> Vec<Contato> {
        vec![
            contato(7, "Ana", Some("ana@exemplo.com")),
            contato(8, "Bruno", Some("bruno@exemplo.com")),
            contato(9, "Carla", Some("carla@exemplo.com")),
            contato(10, "Davi", Some(" ")),
        ]
    }

    // Os casos do `EncaminharTest.kt`, com os do web.
    #[test]
    fn conversas_menos_a_de_origem_depois_os_contatos_sem_direta() {
        let destinos = destinos_para_encaminhar(&conversas(), &contatos(), 1, 7);
        assert_eq!(
            destinos.iter().map(DestinoEncaminhar::chave).collect::<Vec<_>>(),
            ["conversa-2", "conversa-3", "contato-9", "contato-10"]
        );
        assert_eq!(
            destinos[0],
            DestinoEncaminhar::ParaConversa {
                conversa_id: 2,
                titulo: Some("Bruno".into()),
                grupo: false
            }
        );
        assert_eq!(
            destinos[1],
            DestinoEncaminhar::ParaConversa {
                conversa_id: 3,
                titulo: None,
                grupo: true
            },
            "o grupo sem nome fica com o título padrão"
        );
        assert_eq!(
            destinos[3],
            DestinoEncaminhar::ParaContato {
                contato_id: 10,
                nome: "Davi".into(),
                email: None
            },
            "sem e-mail, a descrição padrão"
        );
    }

    #[test]
    fn a_direta_sem_nome_usa_a_descricao() {
        let lista = [conversa(4, TipoConversa::Direta, Some("Suporte"), Some(" "), Some(20))];
        assert_eq!(
            destinos_para_encaminhar(&lista, &[], 0, 7),
            [DestinoEncaminhar::ParaConversa {
                conversa_id: 4,
                titulo: Some("Suporte".into()),
                grupo: false
            }]
        );
    }

    #[test]
    fn a_busca_procura_no_titulo_e_na_descricao_sem_diferenciar_maiusculas() {
        assert!(corresponde_a_busca("Equipe", "Grupo existente", "EQUI"));
        assert!(corresponde_a_busca("Carla", "carla@exemplo.com", "carla@"));
        assert!(corresponde_a_busca("Bruno", "Conversa direta existente", "  "));
        assert!(corresponde_a_busca("Bruno", "Conversa direta existente", " direta "));
        assert!(!corresponde_a_busca("Bruno", "Conversa direta existente", "carla"));
    }

    #[test]
    fn os_conteudos_vao_na_ordem_renumerados_sem_o_local_a_votacao_e_o_anexo_invalido() {
        let original = vec![
            conteudo(5, TipoConteudo::Texto, "legenda"),
            conteudo(2, TipoConteudo::Imagem, ID),
            conteudo(3, TipoConteudo::Imagem, "local:C:/fotos/praia.jpg"),
            conteudo(4, TipoConteudo::Enquete, "77"),
            conteudo(7, TipoConteudo::Arquivo, "../../Windows/win.ini"),
            conteudo(9, TipoConteudo::GravacaoAudio, ID),
        ];
        let encaminhados = conteudos_para_encaminhar(&original);
        assert_eq!(
            encaminhados
                .iter()
                .map(|c| (c.ordem, c.tipo, c.conteudo.as_str(), c.id))
                .collect::<Vec<_>>(),
            [
                (1, TipoConteudo::Imagem, ID, None),
                (2, TipoConteudo::Texto, "legenda", None),
                (3, TipoConteudo::GravacaoAudio, ID, None),
            ]
        );
        assert!(conteudos_para_encaminhar(&[]).is_empty());
    }

    #[test]
    fn a_permissao_e_o_encaminhar_e_a_de_cada_tipo() {
        let tudo = PermissoesDeUso::default();
        let foto = conteudo(1, TipoConteudo::Imagem, ID);
        let mut video = conteudo(2, TipoConteudo::Arquivo, ID);
        video.extensao = "mp4".into();
        let texto = conteudo(3, TipoConteudo::Texto, "oi");
        assert_eq!(conferir_o_encaminhar(&tudo, &[foto.clone(), texto.clone()]), Ok(()));
        let sem_encaminhar = PermissoesDeUso::carregadas([codigo::IMAGEM.to_string()]);
        assert_eq!(
            conferir_o_encaminhar(&sem_encaminhar, std::slice::from_ref(&texto)),
            Err(RecusaDoEncaminhar::SemPermissao)
        );
        let so_encaminhar = PermissoesDeUso::carregadas([codigo::ENCAMINHAR.to_string()]);
        assert_eq!(
            conferir_o_encaminhar(&so_encaminhar, std::slice::from_ref(&texto)),
            Ok(())
        );
        assert_eq!(
            conferir_o_encaminhar(&so_encaminhar, &[video.clone(), texto, foto.clone(), foto]),
            Err(RecusaDoEncaminhar::Tipos(vec![codigo::IMAGEM, codigo::VIDEO]))
        );
        let local = conteudo(4, TipoConteudo::Localizacao, "{}");
        assert_eq!(
            conferir_o_encaminhar(&so_encaminhar, &[local]),
            Err(RecusaDoEncaminhar::Tipos(vec![codigo::LOCALIZACAO]))
        );
        assert_eq!(conferir_o_encaminhar(&tudo, &[]), Err(RecusaDoEncaminhar::Vazia));
    }
}
