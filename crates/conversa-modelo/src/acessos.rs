//! A tela Pessoas › Usuários das Configurações (TODO 8.11 e 8.12, FC-808, FC-813, CFG-08; ≈ K
//! `feature/config` `AcessosTela.kt`, `AcessosViewModel`; W `components/ConfiguracaoAcessos.vue` e
//! `utils/permissoesUso.ts`): quem tem cada permissão. As regras puras ficam aqui; quem lê e grava
//! é o `AdministracaoRepositorio` do `conversa-dados`, e quem mostra é a tela.
//!
//! - **Os grupos** (o `grupos` do web): as de administração primeiro, depois as de uso nos grupos do
//!   web ("Enviar", "Mensagens", "Grupos", "Chamadas", "Configurações"), e a de uso que o servidor
//!   criar e não estiver num grupo daqui fica em "Outras". Cada permissão com o nome curto do web
//!   (`localizacao` em "Enviar", `permissoes` como "Pessoas"); sem nome curto, a descrição dela.
//! - **As próprias marcadas ficam travadas**: o servidor não deixa ninguém retirar as próprias
//!   (inclui o FC-816 do Android).
//! - **A lista** é de linhas: a da pessoa e, só na aberta, a de cada grupo com as permissões dele
//!   (duas por linha, como as duas colunas do web); a busca olha o nome e o login, sem diferença de
//!   maiúsculas.

use std::collections::BTreeSet;

use time::OffsetDateTime;

use crate::permissoes::codigo;

/// Uma permissão do sistema (`GET /permissoes`): `uso` separa as de uso das de administração.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissaoDoSistema {
    pub codigo: String,
    pub descricao: String,
    pub uso: bool,
}

/// Uma pessoa (ou bot) na lista, com as permissões que tem.
#[derive(Debug, Clone, PartialEq)]
pub struct PessoaComAcessos {
    pub id: i64,
    pub nome: String,
    pub login: String,
    pub permissoes: BTreeSet<String>,
    /// "Usuário desde"; `None` em conta antiga (a coluna fica vazia).
    pub criado_em: Option<OffsetDateTime>,
    pub bot: bool,
    /// Os bytes dos arquivos que a pessoa enviou.
    pub espaco: f64,
}

/// O `GET /permissoes` inteiro.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AcessosDoSistema {
    pub permissoes: Vec<PermissaoDoSistema>,
    pub pessoas: Vec<PessoaComAcessos>,
    /// Ninguém tem a permissão Pessoas ainda: todos mexem nas configurações e nas permissões.
    pub modo_aberto: bool,
}

/// Os grupos de uso do web, na ordem e com os códigos de cada um (o `GRUPOS_USO`).
pub const GRUPOS_DE_USO: [(&str, &[&str]); 5] = [
    (
        "Enviar",
        &[
            codigo::EMOJI,
            codigo::FIGURINHA,
            codigo::IMAGEM,
            codigo::VIDEO,
            codigo::AUDIO,
            codigo::ARQUIVO,
            codigo::LOCALIZACAO,
        ],
    ),
    (
        "Mensagens",
        &[
            codigo::RESPONDER,
            codigo::ENCAMINHAR,
            codigo::REAGIR,
            codigo::AGENDAR,
            codigo::CONFIRMACAO,
            codigo::OCULTAR,
        ],
    ),
    ("Grupos", &[codigo::GRUPO, codigo::POSTAGEM, codigo::VOTACAO]),
    (
        "Chamadas",
        &[
            codigo::CHAMADA_AUDIO,
            codigo::CHAMADA_VIDEO,
            codigo::COMPARTILHAR_TELA,
            codigo::TELEFONIA,
        ],
    ),
    (
        "Configurações",
        &[
            codigo::NOME,
            codigo::EMAIL,
            codigo::AVATAR,
            codigo::SENHA,
            codigo::PRIVACIDADE,
            codigo::CORES,
            codigo::CONFIG_CHAMADAS,
        ],
    ),
];

/// O título do grupo das de administração e o das de uso sem grupo daqui.
pub const ADMINISTRACAO: &str = "Administração";
pub const OUTRAS: &str = "Outras";

/// O nome curto de cada permissão nas telas Acessos e Bots (o `NOMES_PERMISSAO` do web).
pub fn nome_curto(codigo: &str) -> Option<&'static str> {
    Some(match codigo {
        codigo::PARAMETROS => "Sistema",
        codigo::PERMISSOES => "Pessoas",
        codigo::BOTS => "Bots",
        codigo::FERRAMENTAS => "Ferramentas",
        codigo::CONHECIMENTO => "Conhecimento",
        codigo::SIP => "Configurar o SIP",
        codigo::EMOJI => "Emojis no texto",
        codigo::FIGURINHA => "Figurinhas",
        codigo::IMAGEM => "Imagens",
        codigo::VIDEO => "Vídeos",
        codigo::AUDIO => "Áudios e gravações",
        codigo::ARQUIVO => "Arquivos",
        codigo::LOCALIZACAO => "Localização e trajeto",
        codigo::RESPONDER => "Responder",
        codigo::ENCAMINHAR => "Encaminhar",
        codigo::REAGIR => "Reagir",
        codigo::AGENDAR => "Agendar mensagens",
        codigo::CONFIRMACAO => "Pedir confirmação de leitura",
        codigo::GRUPO => "Criar grupos",
        codigo::POSTAGEM => "Postagens",
        codigo::VOTACAO => "Votações",
        codigo::CHAMADA_AUDIO => "Chamadas de áudio",
        codigo::CHAMADA_VIDEO => "Chamadas de vídeo",
        codigo::COMPARTILHAR_TELA => "Compartilhar a tela",
        codigo::TELEFONIA => "Telefonia (SIP)",
        codigo::OCULTAR => "Ocultar mensagens",
        codigo::NOME => "Mudar o nome",
        codigo::EMAIL => "Mudar o e-mail e telefone",
        codigo::AVATAR => "Mudar o avatar",
        codigo::SENHA => "Trocar a senha",
        codigo::PRIVACIDADE => "Mudar a privacidade",
        codigo::CORES => "Mudar as cores",
        codigo::CONFIG_CHAMADAS => "Configurações de chamada",
        _ => return None,
    })
}

/// O nome na tela: o curto do web ou, sem ele, a descrição do servidor (e, sem ela, o código).
pub fn nome_da_permissao(permissao: &PermissaoDoSistema) -> String {
    match nome_curto(&permissao.codigo) {
        Some(nome) => nome.to_owned(),
        None if !permissao.descricao.trim().is_empty() => permissao.descricao.clone(),
        None => permissao.codigo.clone(),
    }
}

/// Um grupo de permissões no painel da pessoa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrupoDePermissoes {
    /// O título como o web ([`ADMINISTRACAO`], um dos [`GRUPOS_DE_USO`] ou [`OUTRAS`]).
    pub titulo: &'static str,
    pub permissoes: Vec<PermissaoDoSistema>,
}

impl AcessosDoSistema {
    /// Os grupos do painel: administração, os de uso do web (só os que o servidor tem, sem grupo
    /// vazio) e "Outras".
    pub fn grupos(&self) -> Vec<GrupoDePermissoes> {
        let administracao: Vec<_> = self.permissoes.iter().filter(|p| !p.uso).cloned().collect();
        let uso: Vec<_> = self.permissoes.iter().filter(|p| p.uso).collect();
        let mut grupos = Vec::new();
        if !administracao.is_empty() {
            grupos.push(GrupoDePermissoes {
                titulo: ADMINISTRACAO,
                permissoes: administracao,
            });
        }
        for (titulo, codigos) in GRUPOS_DE_USO {
            let permissoes: Vec<_> = codigos
                .iter()
                .filter_map(|c| uso.iter().find(|p| p.codigo == *c).map(|p| (*p).clone()))
                .collect();
            if !permissoes.is_empty() {
                grupos.push(GrupoDePermissoes { titulo, permissoes });
            }
        }
        let outras: Vec<_> = uso
            .iter()
            .filter(|p| {
                !GRUPOS_DE_USO
                    .iter()
                    .any(|(_, codigos)| codigos.contains(&p.codigo.as_str()))
            })
            .map(|p| (*p).clone())
            .collect();
        if !outras.is_empty() {
            grupos.push(GrupoDePermissoes {
                titulo: OUTRAS,
                permissoes: outras,
            });
        }
        grupos
    }

    /// As pessoas que a busca acha: o termo no nome ou no login, sem diferença de maiúsculas
    /// (vazio, todas).
    pub fn filtradas(&self, busca: &str) -> Vec<&PessoaComAcessos> {
        let termo = busca.trim().to_lowercase();
        self.pessoas
            .iter()
            .filter(|p| {
                termo.is_empty() || p.nome.to_lowercase().contains(&termo) || p.login.to_lowercase().contains(&termo)
            })
            .collect()
    }

    /// Quantas das permissões do sistema a pessoa tem (o "N de M" da linha).
    pub fn total_da_pessoa(&self, pessoa: &PessoaComAcessos) -> usize {
        self.permissoes
            .iter()
            .filter(|p| pessoa.permissoes.contains(&p.codigo))
            .count()
    }

    /// Os nomes das de administração que a pessoa tem, separados por vírgula (o selo
    /// "Administração" e a dica dele); vazio sem nenhuma.
    pub fn administracao_da_pessoa(&self, pessoa: &PessoaComAcessos) -> String {
        self.permissoes
            .iter()
            .filter(|p| !p.uso && pessoa.permissoes.contains(&p.codigo))
            .map(|p| nome_curto(&p.codigo).map_or_else(|| p.codigo.clone(), str::to_owned))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Concedeu ou retirou: a pessoa fica com ou sem o código; a primeira de Pessoas encerra o
    /// modo aberto (como o web).
    pub fn aplicar(&mut self, usuario_id: i64, codigo_da_permissao: &str, marcar: bool) {
        if let Some(pessoa) = self.pessoas.iter_mut().find(|p| p.id == usuario_id) {
            if marcar {
                pessoa.permissoes.insert(codigo_da_permissao.to_owned());
            } else {
                pessoa.permissoes.remove(codigo_da_permissao);
            }
        }
        if marcar && codigo_da_permissao == codigo::PERMISSOES {
            self.modo_aberto = false;
        }
    }
}

/// A própria permissão marcada: travada (o servidor não deixa retirar).
pub fn propria_marcada(pessoa: &PessoaComAcessos, eu: Option<i64>, codigo_da_permissao: &str) -> bool {
    eu == Some(pessoa.id) && pessoa.permissoes.contains(codigo_da_permissao)
}

/// Uma linha da lista de Pessoas › Usuários.
#[derive(Debug, Clone, PartialEq)]
pub enum LinhaDeAcessos {
    /// A pessoa (o índice em [`AcessosDoSistema::pessoas`]); `aberta` mostra o painel embaixo.
    Pessoa { indice: usize, aberta: bool },
    /// O título de um grupo do painel da pessoa aberta.
    Grupo { titulo: &'static str },
    /// Até duas permissões do grupo, lado a lado (a da direita pode faltar).
    Permissoes {
        pessoa: usize,
        esquerda: PermissaoDoSistema,
        direita: Option<PermissaoDoSistema>,
    },
}

/// As linhas da lista: as pessoas que a busca acha e, embaixo da `aberta` (o id), os grupos dela.
pub fn linhas(acessos: &AcessosDoSistema, busca: &str, aberta: Option<i64>) -> Vec<LinhaDeAcessos> {
    let termo = busca.trim().to_lowercase();
    let grupos = acessos.grupos();
    let mut linhas = Vec::new();
    for (indice, pessoa) in acessos.pessoas.iter().enumerate() {
        let achou = termo.is_empty()
            || pessoa.nome.to_lowercase().contains(&termo)
            || pessoa.login.to_lowercase().contains(&termo);
        if !achou {
            continue;
        }
        let esta_aberta = aberta == Some(pessoa.id);
        linhas.push(LinhaDeAcessos::Pessoa {
            indice,
            aberta: esta_aberta,
        });
        if !esta_aberta {
            continue;
        }
        for grupo in &grupos {
            linhas.push(LinhaDeAcessos::Grupo { titulo: grupo.titulo });
            for par in grupo.permissoes.chunks(2) {
                if let [esquerda, resto @ ..] = par {
                    linhas.push(LinhaDeAcessos::Permissoes {
                        pessoa: indice,
                        esquerda: esquerda.clone(),
                        direita: resto.first().cloned(),
                    });
                }
            }
        }
    }
    linhas
}

/// "dd/mm/aaaa" (o `toLocaleDateString('pt-BR')` do web), no fuso de `deslocamento`.
pub fn data_curta(data: OffsetDateTime, deslocamento: time::UtcOffset) -> String {
    let local = data.to_offset(deslocamento);
    format!("{:02}/{:02}/{:04}", local.day(), u8::from(local.month()), local.year())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn permissao(codigo: &str, uso: bool) -> PermissaoDoSistema {
        PermissaoDoSistema {
            codigo: codigo.into(),
            descricao: format!("descrição de {codigo}"),
            uso,
        }
    }

    fn pessoa(id: i64, nome: &str, login: &str, codigos: &[&str]) -> PessoaComAcessos {
        PessoaComAcessos {
            id,
            nome: nome.into(),
            login: login.into(),
            permissoes: codigos.iter().map(|c| (*c).to_owned()).collect(),
            criado_em: None,
            bot: false,
            espaco: 0.0,
        }
    }

    fn sistema() -> AcessosDoSistema {
        AcessosDoSistema {
            permissoes: vec![
                permissao(codigo::REAGIR, true),
                permissao(codigo::PARAMETROS, false),
                permissao(codigo::LOCALIZACAO, true),
                permissao("nova_do_servidor", true),
                permissao(codigo::EMOJI, true),
                permissao(codigo::PERMISSOES, false),
            ],
            pessoas: vec![
                pessoa(7, "Ana Souza", "ana", &[codigo::PERMISSOES, codigo::REAGIR]),
                pessoa(8, "Bruno Lima", "bruno.l", &[codigo::EMOJI]),
            ],
            modo_aberto: true,
        }
    }

    #[test]
    fn os_grupos_tem_a_administracao_primeiro_os_de_uso_do_web_e_as_outras() {
        let grupos = sistema().grupos();
        let titulos: Vec<_> = grupos.iter().map(|g| g.titulo).collect();
        assert_eq!(titulos, [ADMINISTRACAO, "Enviar", "Mensagens", OUTRAS]);
        let enviar: Vec<_> = grupos[1].permissoes.iter().map(|p| p.codigo.as_str()).collect();
        assert_eq!(
            enviar,
            [codigo::EMOJI, codigo::LOCALIZACAO],
            "a ordem do web, a localização em Enviar"
        );
        assert_eq!(grupos[3].permissoes[0].codigo, "nova_do_servidor");
        assert_eq!(
            nome_da_permissao(&grupos[3].permissoes[0]),
            "descrição de nova_do_servidor"
        );
        assert_eq!(nome_da_permissao(&permissao(codigo::PERMISSOES, false)), "Pessoas");
        assert_eq!(nome_curto(codigo::LOCALIZACAO), Some("Localização e trajeto"));
    }

    #[test]
    fn a_busca_olha_o_nome_e_o_login_e_o_total_conta_as_do_sistema() {
        let acessos = sistema();
        assert_eq!(acessos.filtradas("  BRUNO ").len(), 1);
        assert_eq!(acessos.filtradas("ana")[0].id, 7);
        assert_eq!(acessos.filtradas("").len(), 2);
        assert!(acessos.filtradas("ninguém").is_empty());
        let ana = &acessos.pessoas[0];
        assert_eq!(acessos.total_da_pessoa(ana), 2);
        assert_eq!(acessos.administracao_da_pessoa(ana), "Pessoas");
        assert_eq!(acessos.administracao_da_pessoa(&acessos.pessoas[1]), "");
    }

    #[test]
    fn as_proprias_marcadas_ficam_travadas() {
        let acessos = sistema();
        let ana = &acessos.pessoas[0];
        assert!(propria_marcada(ana, Some(7), codigo::PERMISSOES));
        assert!(
            !propria_marcada(ana, Some(7), codigo::EMOJI),
            "a desmarcada pode marcar"
        );
        assert!(
            !propria_marcada(ana, Some(8), codigo::PERMISSOES),
            "a de outra pessoa pode retirar"
        );
        assert!(!propria_marcada(ana, None, codigo::PERMISSOES));
    }

    #[test]
    fn conceder_e_retirar_mudam_a_pessoa_e_a_primeira_de_pessoas_encerra_o_modo_aberto() {
        let mut acessos = sistema();
        acessos.aplicar(8, codigo::REAGIR, true);
        assert!(acessos.pessoas[1].permissoes.contains(codigo::REAGIR));
        assert!(acessos.modo_aberto, "outra permissão não encerra");
        acessos.aplicar(8, codigo::PERMISSOES, true);
        assert!(!acessos.modo_aberto);
        acessos.aplicar(7, codigo::REAGIR, false);
        assert!(!acessos.pessoas[0].permissoes.contains(codigo::REAGIR));
    }

    #[test]
    fn a_lista_abre_so_a_pessoa_aberta_com_os_grupos_em_pares() {
        let acessos = sistema();
        let fechada = linhas(&acessos, "", None);
        assert_eq!(
            fechada,
            [
                LinhaDeAcessos::Pessoa {
                    indice: 0,
                    aberta: false
                },
                LinhaDeAcessos::Pessoa {
                    indice: 1,
                    aberta: false
                },
            ]
        );
        let aberta = linhas(&acessos, "", Some(7));
        assert_eq!(
            aberta[0],
            LinhaDeAcessos::Pessoa {
                indice: 0,
                aberta: true
            }
        );
        assert_eq!(aberta[1], LinhaDeAcessos::Grupo { titulo: ADMINISTRACAO });
        assert!(matches!(
            &aberta[2],
            LinhaDeAcessos::Permissoes { pessoa: 0, esquerda, direita: Some(direita) }
                if esquerda.codigo == codigo::PARAMETROS && direita.codigo == codigo::PERMISSOES
        ));
        assert_eq!(
            aberta.last(),
            Some(&LinhaDeAcessos::Pessoa {
                indice: 1,
                aberta: false
            })
        );
        // Grupo de um só: a direita falta.
        assert!(aberta.iter().any(|l| matches!(
            l,
            LinhaDeAcessos::Permissoes { direita: None, esquerda, .. } if esquerda.codigo == codigo::REAGIR
        )));
        // A busca que esconde a aberta esconde o painel dela.
        assert_eq!(
            linhas(&acessos, "bruno", Some(7)),
            [LinhaDeAcessos::Pessoa {
                indice: 1,
                aberta: false
            }]
        );
    }

    #[test]
    fn a_data_curta_no_fuso_da_tela() {
        let data = time::macros::datetime!(2026-10-01 02:00 UTC);
        assert_eq!(data_curta(data, time::UtcOffset::UTC), "01/10/2026");
        assert_eq!(data_curta(data, time::macros::offset!(-3)), "30/09/2026");
    }
}
