//! As regras da administração de pessoas (TODO 8.18, FC-815, CFG-11; TODO 8.19, FC-817, SIP-06;
//! W `components/ConfiguracaoUsuarios.vue`, `components/ConfiguracaoSipUsuario.vue` e
//! `utils/sip.ts`): o "Novo usuário" (pessoa ou bot) e o ramal SIP de cada pessoa, sem rede nem
//! tela. Os textos ficam no app; aqui só o que decide.
//!
//! - **Novo usuário**: a pessoa precisa de nome, login, e-mail e senha de 4 a 72 caracteres; o bot,
//!   de nome e instruções (até 8000), e só com a IA configurada (o `completo` do web). O nome vai
//!   até 60, como o campo do web.
//! - **Ramal**: a mesma conferência do servidor e do web (`problemaRamal`), na mesma ordem. As
//!   senhas do ramal e do TURN nunca vêm do servidor (só `tem_senha`/`tem_senha_turn`, S40): o
//!   campo vazio mantém a salva, e o ramal novo precisa da senha.

/// O tamanho máximo do nome (o `maxlength` do web).
pub const NOME_NO_MAXIMO: usize = 60;
/// O tamanho máximo das instruções do bot (o servidor recusa acima, 400).
pub const INSTRUCOES_NO_MAXIMO: usize = 8000;
/// A senha da pessoa nova: de 4 a 72 caracteres (as regras do cadastro).
pub const SENHA_NO_MINIMO: usize = 4;
pub const SENHA_NO_MAXIMO: usize = 72;

/// O que a pessoa preencheu no "Novo usuário". A senha só passa pela memória até o pedido.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct NovoUsuario {
    pub nome: String,
    /// "É um bot de IA": sem login, e-mail nem senha; com as instruções.
    pub bot: bool,
    pub instrucoes: String,
    pub login: String,
    pub email: String,
    pub senha: String,
}

impl std::fmt::Debug for NovoUsuario {
    // A senha nunca aparece (nem no registro de um erro).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NovoUsuario")
            .field("nome", &self.nome)
            .field("bot", &self.bot)
            .field("login", &self.login)
            .field("email", &self.email)
            .field("senha", &"…")
            .finish_non_exhaustive()
    }
}

impl NovoUsuario {
    /// O "Criar" pode ir (o `completo` do web): com o nome e, na pessoa, login, e-mail e a senha
    /// no tamanho; no bot, as instruções e a IA configurada (`ia`).
    pub fn completo(&self, ia: bool) -> bool {
        let nome = self.nome.trim();
        if nome.is_empty() || nome.chars().count() > NOME_NO_MAXIMO {
            return false;
        }
        if self.bot {
            let instrucoes = self.instrucoes.trim();
            return ia && !instrucoes.is_empty() && self.instrucoes.chars().count() <= INSTRUCOES_NO_MAXIMO;
        }
        let senha = self.senha.chars().count();
        !self.login.trim().is_empty()
            && !self.email.trim().is_empty()
            && (SENHA_NO_MINIMO..=SENHA_NO_MAXIMO).contains(&senha)
    }

    /// O aviso do web quando o bot não pode ser criado: a IA desligada.
    pub fn falta_a_ia(&self, ia: bool) -> bool {
        self.bot && !ia
    }
}

/// O ramal no formulário da aba "Telefonia (SIP)" da pessoa (o `form` do web). As senhas vazias
/// mantêm as salvas.
#[derive(Clone, PartialEq, Eq)]
pub struct RamalNoFormulario {
    pub sip_user: String,
    pub sip_password: String,
    pub domain: String,
    pub ws_server: String,
    pub auth_user: String,
    pub display_name: String,
    pub turn_server: String,
    pub turn_user: String,
    pub turn_password: String,
    pub ativo: bool,
}

impl Default for RamalNoFormulario {
    /// O ramal vazio do web: ativo.
    fn default() -> Self {
        Self {
            sip_user: String::new(),
            sip_password: String::new(),
            domain: String::new(),
            ws_server: String::new(),
            auth_user: String::new(),
            display_name: String::new(),
            turn_server: String::new(),
            turn_user: String::new(),
            turn_password: String::new(),
            ativo: true,
        }
    }
}

impl std::fmt::Debug for RamalNoFormulario {
    // As duas senhas nunca aparecem.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RamalNoFormulario")
            .field("sip_user", &self.sip_user)
            .field("domain", &self.domain)
            .field("ws_server", &self.ws_server)
            .field("turn_server", &self.turn_server)
            .field("ativo", &self.ativo)
            .finish_non_exhaustive()
    }
}

/// Por que o ramal não vai (as mensagens do servidor, `sip.ts`, na mesma ordem do web).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemaDoRamal {
    /// "Ramal inválido: informe só o número ou nome do ramal, sem espaços."
    Ramal,
    /// "Usuário de autenticação inválido."
    UsuarioDeAutenticacao,
    /// "Informe a senha do ramal." (só no ramal novo)
    SemSenha,
    /// "Domínio SIP inválido (ex.: voip.empresa.com)."
    Dominio,
    /// "Servidor WebSocket inválido: deve começar com wss:// (ex.: wss://voip.empresa.com:8089/ws)."
    WebSocket,
    /// "Servidor TURN inválido: deve começar com turn: ou turns: (ex.: turns:voip.empresa.com:443)."
    Turn,
    /// "Informe o usuário do TURN."
    UsuarioDoTurn,
}

/// Sem espaço, `@` nem `:`, e não vazio (o `semEspaco` do web).
fn sem_espaco(valor: &str) -> bool {
    !valor.is_empty() && !valor.chars().any(|c| c.is_whitespace() || c == '@' || c == ':')
}

/// `^[a-z0-9.-]+(:\d+)?$`, sem diferenciar maiúsculas.
fn dominio_valido(dominio: &str) -> bool {
    let (host, porta) = match dominio.split_once(':') {
        Some((host, porta)) => (host, Some(porta)),
        None => (dominio, None),
    };
    let host_ok = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    let porta_ok = porta.is_none_or(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    host_ok && porta_ok
}

/// `^wss?://[^\s/]+`, sem diferenciar maiúsculas (só o começo é conferido, como no servidor).
fn websocket_valido(endereco: &str) -> bool {
    let minusculo = endereco.to_ascii_lowercase();
    let resto = minusculo
        .strip_prefix("wss://")
        .or_else(|| minusculo.strip_prefix("ws://"));
    resto
        .and_then(|r| r.chars().next())
        .is_some_and(|c| !c.is_whitespace() && c != '/')
}

/// `^turns?:[^\s]+$`, sem diferenciar maiúsculas.
fn turn_valido(endereco: &str) -> bool {
    let minusculo = endereco.to_ascii_lowercase();
    let resto = minusculo
        .strip_prefix("turns:")
        .or_else(|| minusculo.strip_prefix("turn:"));
    resto.is_some_and(|r| !r.is_empty() && !r.chars().any(char::is_whitespace))
}

/// O primeiro problema do `ramal` (o `problemaRamal` do web); `novo` = a pessoa ainda não tem
/// ramal, e a senha é obrigatória. Nada é aparado: o espaço no começo já reprova, como no
/// servidor.
pub fn problema_do_ramal(ramal: &RamalNoFormulario, novo: bool) -> Option<ProblemaDoRamal> {
    if !sem_espaco(&ramal.sip_user) {
        return Some(ProblemaDoRamal::Ramal);
    }
    if !ramal.auth_user.is_empty() && !sem_espaco(&ramal.auth_user) {
        return Some(ProblemaDoRamal::UsuarioDeAutenticacao);
    }
    if novo && ramal.sip_password.is_empty() {
        return Some(ProblemaDoRamal::SemSenha);
    }
    if !dominio_valido(&ramal.domain) {
        return Some(ProblemaDoRamal::Dominio);
    }
    if !websocket_valido(&ramal.ws_server) {
        return Some(ProblemaDoRamal::WebSocket);
    }
    if !ramal.turn_server.is_empty() && !turn_valido(&ramal.turn_server) {
        return Some(ProblemaDoRamal::Turn);
    }
    if !ramal.turn_server.is_empty() && ramal.turn_user.is_empty() {
        return Some(ProblemaDoRamal::UsuarioDoTurn);
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pessoa() -> NovoUsuario {
        NovoUsuario {
            nome: "Carla Dias".into(),
            login: "carla".into(),
            email: "carla@exemplo.test".into(),
            senha: "1234".into(),
            ..NovoUsuario::default()
        }
    }

    fn ramal() -> RamalNoFormulario {
        RamalNoFormulario {
            sip_user: "1001".into(),
            sip_password: "segredo".into(),
            domain: "voip.empresa.com".into(),
            ws_server: "wss://voip.empresa.com:8089/ws".into(),
            ..RamalNoFormulario::default()
        }
    }

    #[test]
    fn a_pessoa_nova_precisa_de_nome_login_email_e_senha_de_4_a_72() {
        assert!(pessoa().completo(false), "a pessoa não precisa da IA");
        for faltando in [
            NovoUsuario {
                nome: "  ".into(),
                ..pessoa()
            },
            NovoUsuario {
                login: String::new(),
                ..pessoa()
            },
            NovoUsuario {
                email: " ".into(),
                ..pessoa()
            },
            NovoUsuario {
                senha: "123".into(),
                ..pessoa()
            },
            NovoUsuario {
                senha: "a".repeat(73),
                ..pessoa()
            },
            NovoUsuario {
                nome: "n".repeat(61),
                ..pessoa()
            },
        ] {
            assert!(!faltando.completo(true), "{faltando:?}");
        }
        assert!(
            NovoUsuario {
                senha: "a".repeat(72),
                ..pessoa()
            }
            .completo(false)
        );
    }

    #[test]
    fn o_bot_novo_precisa_das_instrucoes_e_da_ia_e_nao_de_login() {
        let bot = NovoUsuario {
            nome: "Assistente".into(),
            bot: true,
            instrucoes: "Responde com educação.".into(),
            ..NovoUsuario::default()
        };
        assert!(bot.completo(true));
        assert!(!bot.completo(false), "sem a IA, não");
        assert!(bot.falta_a_ia(false) && !bot.falta_a_ia(true));
        assert!(!pessoa().falta_a_ia(false), "o aviso é só do bot");
        assert!(
            !NovoUsuario {
                instrucoes: " ".into(),
                ..bot.clone()
            }
            .completo(true)
        );
        assert!(
            !NovoUsuario {
                instrucoes: "a".repeat(8001),
                ..bot
            }
            .completo(true)
        );
    }

    #[test]
    fn a_senha_nao_aparece_no_debug() {
        let novo = NovoUsuario {
            senha: "senha-secreta".into(),
            ..pessoa()
        };
        assert!(!format!("{novo:?}").contains("senha-secreta"));
        let ramal = RamalNoFormulario {
            sip_password: "senha-do-ramal".into(),
            turn_password: "senha-do-turn".into(),
            ..ramal()
        };
        assert!(!format!("{ramal:?}").contains("senha-do"));
    }

    #[test]
    fn o_ramal_confere_na_ordem_do_servidor() {
        assert_eq!(problema_do_ramal(&ramal(), true), None);
        let casos = [
            (
                RamalNoFormulario {
                    sip_user: String::new(),
                    ..ramal()
                },
                ProblemaDoRamal::Ramal,
            ),
            (
                RamalNoFormulario {
                    sip_user: "10 01".into(),
                    ..ramal()
                },
                ProblemaDoRamal::Ramal,
            ),
            (
                RamalNoFormulario {
                    sip_user: "1001@pbx".into(),
                    ..ramal()
                },
                ProblemaDoRamal::Ramal,
            ),
            (
                RamalNoFormulario {
                    sip_user: " 1001".into(),
                    ..ramal()
                },
                ProblemaDoRamal::Ramal,
            ),
            (
                RamalNoFormulario {
                    auth_user: "a:b".into(),
                    ..ramal()
                },
                ProblemaDoRamal::UsuarioDeAutenticacao,
            ),
            (
                RamalNoFormulario {
                    sip_password: String::new(),
                    ..ramal()
                },
                ProblemaDoRamal::SemSenha,
            ),
            (
                RamalNoFormulario {
                    domain: "voip empresa".into(),
                    ..ramal()
                },
                ProblemaDoRamal::Dominio,
            ),
            (
                RamalNoFormulario {
                    domain: "voip.com:porta".into(),
                    ..ramal()
                },
                ProblemaDoRamal::Dominio,
            ),
            (
                RamalNoFormulario {
                    ws_server: "https://voip".into(),
                    ..ramal()
                },
                ProblemaDoRamal::WebSocket,
            ),
            (
                RamalNoFormulario {
                    ws_server: "wss:///ws".into(),
                    ..ramal()
                },
                ProblemaDoRamal::WebSocket,
            ),
            (
                RamalNoFormulario {
                    turn_server: "stun:voip".into(),
                    ..ramal()
                },
                ProblemaDoRamal::Turn,
            ),
            (
                RamalNoFormulario {
                    turn_server: "turns:voip.empresa.com:443".into(),
                    ..ramal()
                },
                ProblemaDoRamal::UsuarioDoTurn,
            ),
        ];
        for (ramal, problema) in casos {
            assert_eq!(problema_do_ramal(&ramal, true), Some(problema), "{ramal:?}");
        }
        // O primeiro da ordem ganha: o ramal antes do domínio.
        let dois = RamalNoFormulario {
            sip_user: String::new(),
            domain: String::new(),
            ..ramal()
        };
        assert_eq!(problema_do_ramal(&dois, true), Some(ProblemaDoRamal::Ramal));
    }

    #[test]
    fn o_ramal_salvo_aceita_a_senha_vazia_e_os_formatos_do_web() {
        let sem_senha = RamalNoFormulario {
            sip_password: String::new(),
            ..ramal()
        };
        assert_eq!(problema_do_ramal(&sem_senha, false), None, "vazio mantém a salva");
        let completo = RamalNoFormulario {
            domain: "PBX.Empresa.com:5060".into(),
            ws_server: "WS://pbx:8088/ws".into(),
            auth_user: "webrtc".into(),
            turn_server: "TURN:pbx.empresa.com:3478".into(),
            turn_user: "turno".into(),
            ..ramal()
        };
        assert_eq!(problema_do_ramal(&completo, false), None);
    }
}
