//! A administração de pessoas (TODO 8.18, FC-815, CFG-11; TODO 8.19, FC-817, SIP-06; W
//! `components/ConfiguracaoUsuarios.vue`, `components/ConfiguracaoAcessos.vue` e
//! `components/ConfiguracaoSipUsuario.vue`):
//!
//! - **as pessoas** pelo `GET /permissoes` (permissão `permissoes`): cada uma com as permissões,
//!   o "Usuário desde", a marca de bot e o espaço usado;
//! - **o "Novo usuário"** pelo `PUT /usuario/novo`: a pessoa (nome, login, e-mail e senha) ou o bot
//!   (nome e instruções), com o padrão de permissões do servidor (a lista não vai: a vazia criaria
//!   a conta sem nenhuma, pegadinha 104). A senha só passa pela memória, no corpo do pedido;
//! - **o ramal SIP** de cada pessoa pelo `GET`/`PUT`/`DELETE /sip/usuario` (permissão `sip`). As
//!   senhas **nunca voltam** (S40: o servidor manda só `tem_senha`/`tem_senha_turn`) e não vão ao
//!   registro; a vazia no formulário vai `null` e mantém a salva.

use conversa_modelo::Segredo;
use conversa_modelo::administracao::{NovoUsuario, RamalNoFormulario};
use conversa_rede::dto::{
    NovoUsuarioDto, NovoUsuarioRequisicao, PermissoesDto, SalvarSipUsuarioRequisicao, SipUsuarioDto,
};
use conversa_rede::{ConversaApi, ErroApi};

/// A administração das pessoas. Clonar é barato (a mesma API).
#[derive(Clone)]
pub struct AdministracaoRepositorio {
    api: ConversaApi,
}

/// O texto, ou `None` se vazio (o `valor || null` do web).
fn ou_nulo(valor: &str) -> Option<String> {
    (!valor.is_empty()).then(|| valor.to_owned())
}

/// O pedido do `PUT /usuario/novo` com o que a pessoa preencheu: o nome, o login e o e-mail sem os
/// espaços das pontas; a senha e as instruções como vieram. Sem a lista de permissões (o padrão do
/// servidor).
pub fn pedido_do_novo_usuario(novo: &NovoUsuario) -> NovoUsuarioRequisicao {
    if novo.bot {
        NovoUsuarioRequisicao {
            nome: novo.nome.trim().to_owned(),
            bot: true,
            instrucoes: Some(novo.instrucoes.clone()),
            ..NovoUsuarioRequisicao::default()
        }
    } else {
        NovoUsuarioRequisicao {
            nome: novo.nome.trim().to_owned(),
            login: Some(novo.login.trim().to_owned()),
            email: Some(novo.email.trim().to_owned()),
            senha: Some(Segredo::new(novo.senha.clone())),
            ..NovoUsuarioRequisicao::default()
        }
    }
}

/// O pedido do `PUT /sip/usuario` (o `salvarSipUsuario` do web): os opcionais vazios vão `null`;
/// as senhas vazias também (mantêm as salvas); sem o servidor TURN, nem o usuário nem a senha dele.
pub fn pedido_do_ramal(usuario_id: i64, ramal: &RamalNoFormulario) -> SalvarSipUsuarioRequisicao {
    let com_turn = !ramal.turn_server.is_empty();
    SalvarSipUsuarioRequisicao {
        usuario_id,
        sip_user: ramal.sip_user.clone(),
        sip_password: (!ramal.sip_password.is_empty()).then(|| Segredo::new(ramal.sip_password.clone())),
        domain: ramal.domain.clone(),
        ws_server: ramal.ws_server.clone(),
        auth_user: ou_nulo(&ramal.auth_user),
        display_name: ou_nulo(&ramal.display_name),
        turn_server: ou_nulo(&ramal.turn_server),
        turn_user: if com_turn { ou_nulo(&ramal.turn_user) } else { None },
        turn_password: (com_turn && !ramal.turn_password.is_empty()).then(|| Segredo::new(ramal.turn_password.clone())),
        ativo: ramal.ativo,
    }
}

impl AdministracaoRepositorio {
    /// A administração com a API do núcleo (`nucleo.api()`).
    pub fn new(api: ConversaApi) -> Self {
        Self { api }
    }

    /// `GET /permissoes`: as permissões do sistema e as pessoas.
    pub async fn pessoas(&self) -> Result<PermissoesDto, ErroApi> {
        self.api.permissoes().await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "a lista de pessoas não veio");
        })
    }

    /// `PUT /usuario/novo`: cria a pessoa ou o bot. A senha sai da memória com o pedido.
    pub async fn criar(&self, novo: &NovoUsuario) -> Result<NovoUsuarioDto, ErroApi> {
        let pedido = pedido_do_novo_usuario(novo);
        let resultado = self.api.cadastrar_usuario_novo(&pedido).await;
        drop(pedido);
        let criado = resultado.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "o usuário novo não foi criado");
        })?;
        tracing::info!(id = criado.id, bot = criado.bot, "o administrador criou um usuário");
        Ok(criado)
    }

    /// `GET /sip/usuario`: o ramal da pessoa, sem as senhas; `None` sem ramal.
    pub async fn ramal(&self, usuario_id: i64) -> Result<Option<SipUsuarioDto>, ErroApi> {
        let ramal = self.api.sip_do_usuario(usuario_id).await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "o ramal da pessoa não veio");
        })?;
        Ok(ramal.tem_ramal().then_some(ramal))
    }

    /// `PUT /sip/usuario`: cria ou altera o ramal e devolve o salvo (sem as senhas). A resposta
    /// sem ramal é inválida (o "O ramal não foi salvo." do web).
    pub async fn salvar_ramal(&self, usuario_id: i64, ramal: &RamalNoFormulario) -> Result<SipUsuarioDto, ErroApi> {
        let pedido = pedido_do_ramal(usuario_id, ramal);
        let resultado = self.api.salvar_sip_do_usuario(&pedido).await;
        drop(pedido);
        let salvo = resultado.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "o ramal da pessoa não foi salvo");
        })?;
        if !salvo.tem_ramal() {
            tracing::warn!("o servidor respondeu ao ramal salvo sem o ramal");
            return Err(ErroApi::RespostaInvalida {
                motivo: "o ramal salvo veio vazio".into(),
            });
        }
        tracing::info!(usuario_id, "o administrador salvou o ramal de uma pessoa");
        Ok(salvo)
    }

    /// `DELETE /sip/usuario`: apaga o ramal da pessoa.
    pub async fn excluir_ramal(&self, usuario_id: i64) -> Result<(), ErroApi> {
        self.api.excluir_sip_do_usuario(usuario_id).await.inspect_err(|erro| {
            tracing::warn!(erro = %erro.para_registro(), "o ramal da pessoa não foi excluído");
        })?;
        tracing::info!(usuario_id, "o administrador excluiu o ramal de uma pessoa");
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ramal() -> RamalNoFormulario {
        RamalNoFormulario {
            sip_user: "1001".into(),
            domain: "pbx.test".into(),
            ws_server: "wss://pbx.test/ws".into(),
            ..RamalNoFormulario::default()
        }
    }

    #[test]
    fn as_senhas_vazias_vao_nulas_e_o_turn_sem_servidor_nao_leva_usuario_nem_senha() {
        let sem_turn = RamalNoFormulario {
            turn_user: "sobrou".into(),
            turn_password: "sobrou".into(),
            ..ramal()
        };
        let pedido = pedido_do_ramal(8, &sem_turn);
        assert_eq!(
            serde_json::to_value(&pedido).expect("json"),
            serde_json::json!({
                "usuario_id": 8, "sip_user": "1001", "sip_password": null, "domain": "pbx.test",
                "ws_server": "wss://pbx.test/ws", "auth_user": null, "display_name": null,
                "turn_server": null, "turn_user": null, "turn_password": null, "ativo": true
            })
        );
        let com_turn = RamalNoFormulario {
            sip_password: "nova".into(),
            turn_server: "turns:pbx.test:443".into(),
            turn_user: "webrtc".into(),
            ..ramal()
        };
        let pedido = pedido_do_ramal(8, &com_turn);
        assert_eq!(pedido.sip_password.as_ref().map(Segredo::valor), Some("nova"));
        assert_eq!(pedido.turn_user.as_deref(), Some("webrtc"));
        assert_eq!(pedido.turn_password, None, "a senha do TURN vazia mantém a salva");
    }

    #[test]
    fn a_pessoa_nova_vai_com_login_e_senha_e_o_bot_so_com_as_instrucoes() {
        let pessoa = NovoUsuario {
            nome: " Carla ".into(),
            login: " carla ".into(),
            email: "carla@exemplo.test".into(),
            senha: " com espaço ".into(),
            instrucoes: "ignoradas".into(),
            ..NovoUsuario::default()
        };
        let pedido = pedido_do_novo_usuario(&pessoa);
        assert_eq!(
            (pedido.nome.as_str(), pedido.login.as_deref()),
            ("Carla", Some("carla"))
        );
        assert_eq!(pedido.senha.as_ref().map(Segredo::valor), Some(" com espaço "));
        assert_eq!((pedido.bot, pedido.instrucoes, pedido.permissoes), (false, None, None));

        let bot = NovoUsuario {
            bot: true,
            login: "ignorado".into(),
            senha: "ignorada".into(),
            ..pessoa
        };
        let pedido = pedido_do_novo_usuario(&bot);
        assert!(pedido.bot);
        assert_eq!((pedido.login, pedido.email, pedido.senha), (None, None, None));
        assert_eq!(pedido.instrucoes.as_deref(), Some("ignoradas"));
    }
}
