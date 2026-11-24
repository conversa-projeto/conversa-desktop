//! A aba Pessoas › Usuários das Configurações (TODO 8.18, FC-815, CFG-11; TODO 8.19, FC-817,
//! SIP-06; W `components/ConfiguracaoUsuarios.vue`, `ConfiguracaoAcessos.vue` e
//! `ConfiguracaoSipUsuario.vue`): a lista das pessoas, o "Novo usuário" (pessoa ou bot) e a
//! telefonia (SIP) da pessoa aberta. Quem mostra é o [`ligacao`] (o `frmUsuarios`); as regras puras
//! ficam no `conversa_modelo::administracao`, e a rede no `AdministracaoRepositorio`.
//!
//! - **A lista** vem do `GET /permissoes` a cada vez que a aba aparece (e no "Atualizar"), com o
//!   login, o "Usuário desde", o espaço usado e o selo "Bot".
//! - **O "Novo usuário"** cria pela `PUT /usuario/novo` com o padrão de permissões do servidor; o
//!   aviso diz o que foi criado ("Conta de X criada (login y)." ou "Bot X criado.") e a lista lê de
//!   novo. O bot só com a IA configurada.
//! - **A telefonia** da pessoa aberta (com a permissão `sip`): o ramal do `GET /sip/usuario`, salvo
//!   pelo `PUT` e excluído pelo `DELETE` (com confirmação). As senhas **nunca voltam** (S40): os
//!   campos de senha ficam vazios, com "Salva (vazio mantém)" quando há uma.

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{AdministracaoRepositorio, Estado, Nucleo};
use conversa_modelo::administracao::{NovoUsuario, ProblemaDoRamal, RamalNoFormulario, problema_do_ramal};
use conversa_modelo::perfil::tamanho_do_espaco;
use conversa_rede::ErroApi;
use conversa_rede::dto::{SipUsuarioDto, UsuarioPermissoesDto};
use time::OffsetDateTime;
use tokio::sync::watch;

use crate::mensagens;
use crate::telas::login::nome_do_servidor;

/// Uma pessoa na lista.
#[derive(Debug, Clone, PartialEq)]
pub struct PessoaNaLista {
    pub id: i64,
    pub nome: String,
    pub login: String,
    pub bot: bool,
    /// A segunda linha: o login, o "Usuário desde dd/mm/aaaa" e o espaço usado.
    pub detalhe: String,
}

/// Um aviso no alto da tela ou da telefonia: o erro (vermelho) ou o que deu certo (verde).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Aviso {
    Erro(String),
    Sucesso(String),
}

/// A telefonia da pessoa aberta.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EstadoDoRamal {
    pub usuario_id: i64,
    pub carregando: bool,
    pub salvando: bool,
    /// A pessoa tem ramal ("Salvar ramal" e "Excluir ramal"; sem ele, "Criar ramal").
    pub existe: bool,
    pub tem_senha: bool,
    pub tem_senha_turn: bool,
    /// O ramal salvo, para os campos (as senhas sempre vazias: nunca voltam).
    pub salvo: RamalNoFormulario,
    /// Muda a cada vez que os campos devem receber o [`salvo`](Self::salvo) (chegou, foi salvo
    /// ou excluído); o que a pessoa digitou fica enquanto não muda.
    pub versao: u64,
    pub aviso: Option<Aviso>,
}

/// O que a aba mostra.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EstadoDosUsuarios {
    /// "Carregando..." até a lista chegar.
    pub carregando: bool,
    pub pessoas: Vec<PessoaNaLista>,
    /// A pessoa aberta.
    pub escolhida: Option<i64>,
    pub aviso: Option<Aviso>,
    /// O "Novo usuário" aberto, e criando.
    pub novo_aberto: bool,
    pub criando: bool,
    /// Muda quando o "Novo usuário" deve voltar vazio (abriu de novo ou criou).
    pub versao_do_novo: u64,
    /// A telefonia da pessoa aberta (só com a permissão `sip`).
    pub ramal: Option<EstadoDoRamal>,
}

/// O texto do erro da API: o do servidor, quando é para a pessoa; o `padrao` no 5xx; o da rede.
fn texto_da_api(erro: &ErroApi, padrao: &str, servidor: &str) -> String {
    if let Some(texto) = erro.texto_do_servidor() {
        return texto.to_owned();
    }
    match erro {
        ErroApi::Servidor { .. } | ErroApi::RespostaInvalida { .. } => padrao.to_owned(),
        _ => mensagens::erro_api(erro, servidor),
    }
}

/// O texto de cada problema do ramal (as mensagens do servidor e do web).
pub fn texto_do_problema(problema: ProblemaDoRamal) -> String {
    match problema {
        ProblemaDoRamal::Ramal => aylis::tr("Ramal inválido: informe só o número ou nome do ramal, sem espaços."),
        ProblemaDoRamal::UsuarioDeAutenticacao => aylis::tr("Usuário de autenticação inválido."),
        ProblemaDoRamal::SemSenha => aylis::tr("Informe a senha do ramal."),
        ProblemaDoRamal::Dominio => aylis::tr("Domínio SIP inválido (ex.: voip.empresa.com)."),
        ProblemaDoRamal::WebSocket => {
            aylis::tr("Servidor WebSocket inválido: deve começar com wss:// (ex.: wss://voip.empresa.com:8089/ws).")
        }
        ProblemaDoRamal::Turn => {
            aylis::tr("Servidor TURN inválido: deve começar com turn: ou turns: (ex.: turns:voip.empresa.com:443).")
        }
        ProblemaDoRamal::UsuarioDoTurn => aylis::tr("Informe o usuário do TURN."),
    }
}

/// "dd/mm/aaaa" no fuso do sistema.
fn data_curta(instante: OffsetDateTime) -> String {
    let local = instante.to_offset(conversa_registro::fuso_local(instante));
    format!("{:02}/{:02}/{:04}", local.day(), u8::from(local.month()), local.year())
}

/// A pessoa como a lista mostra: o login (o bot não entra pelo login), o "Usuário desde" (sem a
/// data, nada) e o espaço usado.
pub fn pessoa_na_lista(usuario: &UsuarioPermissoesDto) -> PessoaNaLista {
    let mut partes = Vec::new();
    if !usuario.bot && !usuario.login.is_empty() {
        partes.push(usuario.login.clone());
    }
    if let Some(desde) = usuario.criado_em {
        partes.push(aylis::tr_with("Usuário desde {0}", &[&data_curta(desde)]));
    }
    partes.push(tamanho_do_espaco(usuario.espaco));
    PessoaNaLista {
        id: usuario.id,
        nome: usuario.nome.clone(),
        login: usuario.login.clone(),
        bot: usuario.bot,
        detalhe: partes.join(" · "),
    }
}

/// O ramal salvo nos campos: os opcionais `null` vazios e as senhas sempre vazias.
pub fn ramal_nos_campos(ramal: &SipUsuarioDto) -> RamalNoFormulario {
    RamalNoFormulario {
        sip_user: ramal.sip_user.clone().unwrap_or_default(),
        sip_password: String::new(),
        domain: ramal.domain.clone().unwrap_or_default(),
        ws_server: ramal.ws_server.clone().unwrap_or_default(),
        auth_user: ramal.auth_user.clone().unwrap_or_default(),
        display_name: ramal.display_name.clone().unwrap_or_default(),
        turn_server: ramal.turn_server.clone().unwrap_or_default(),
        turn_user: ramal.turn_user.clone().unwrap_or_default(),
        turn_password: String::new(),
        ativo: ramal.ativo,
    }
}

/// Os campos de texto sem os espaços das pontas (o `v-model.trim` do web); as senhas como vieram.
fn aparado(ramal: RamalNoFormulario) -> RamalNoFormulario {
    RamalNoFormulario {
        sip_user: ramal.sip_user.trim().to_owned(),
        domain: ramal.domain.trim().to_owned(),
        ws_server: ramal.ws_server.trim().to_owned(),
        auth_user: ramal.auth_user.trim().to_owned(),
        display_name: ramal.display_name.trim().to_owned(),
        turn_server: ramal.turn_server.trim().to_owned(),
        turn_user: ramal.turn_user.trim().to_owned(),
        ..ramal
    }
}

/// O ViewModel da aba: um por vez que ela aparece (cai quando ela sai).
#[derive(Clone)]
pub struct UsuariosViewModel {
    nucleo: Nucleo,
    administracao: AdministracaoRepositorio,
    /// A permissão `sip` (a telefonia de cada pessoa).
    pode_sip: bool,
    estado: Arc<Estado<EstadoDosUsuarios>>,
}

impl UsuariosViewModel {
    /// A aba da sessão de agora, com a lista já pedida.
    pub fn new(nucleo: Nucleo, pode_sip: bool) -> Self {
        let administracao = AdministracaoRepositorio::new(nucleo.api().clone());
        let vm = Self {
            nucleo,
            administracao,
            pode_sip,
            estado: Arc::new(Estado::new(EstadoDosUsuarios::default())),
        };
        vm.carregar();
        vm
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDosUsuarios> {
        self.estado.assinar()
    }

    pub fn pode_sip(&self) -> bool {
        self.pode_sip
    }

    /// A IA configurada no servidor (o bot só com ela).
    pub fn ia(&self) -> bool {
        self.nucleo.recursos().ia_ligada()
    }

    /// Lê a lista de novo (`GET /permissoes`). A pessoa aberta continua, se ainda está nela.
    pub fn carregar(&self) {
        self.estado.alterar(|e| e.carregando = true);
        let (administracao, estado) = (self.administracao.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao carregar as pessoas"));
        self.nucleo.rt().spawn(async move {
            let lida = administracao.pessoas().await;
            estado.alterar(move |e| {
                e.carregando = false;
                match lida {
                    Ok(pessoas) => {
                        e.pessoas = pessoas.usuarios.iter().map(pessoa_na_lista).collect();
                        if e.escolhida.is_some_and(|id| !e.pessoas.iter().any(|p| p.id == id)) {
                            e.escolhida = None;
                            e.ramal = None;
                        }
                    }
                    Err(erro) => e.aviso = Some(Aviso::Erro(texto_da_api(&erro, &padrao, &servidor))),
                }
            });
        });
    }

    /// Abre a pessoa `id`: com a permissão `sip`, lê o ramal dela.
    pub fn escolher(&self, id: i64) {
        let mut mudou = false;
        self.estado.alterar(|e| {
            if e.escolhida == Some(id) {
                return;
            }
            mudou = true;
            e.escolhida = Some(id);
            e.ramal = self.pode_sip.then(|| EstadoDoRamal {
                usuario_id: id,
                carregando: true,
                ..EstadoDoRamal::default()
            });
        });
        if !mudou || !self.pode_sip {
            return;
        }
        let (administracao, estado) = (self.administracao.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao carregar o ramal"));
        self.nucleo.rt().spawn(async move {
            let lido = administracao.ramal(id).await;
            estado.alterar(move |e| {
                // A pessoa mudou enquanto o ramal vinha: este não entra.
                let Some(ramal) = e.ramal.as_mut().filter(|r| r.usuario_id == id) else {
                    return;
                };
                ramal.carregando = false;
                match lido {
                    Ok(salvo) => preencher(ramal, salvo.as_ref()),
                    Err(erro) => ramal.aviso = Some(Aviso::Erro(texto_da_api(&erro, &padrao, &servidor))),
                }
            });
        });
    }

    /// "Novo usuário": o formulário vazio (o aviso de antes sai).
    pub fn abrir_o_novo(&self) {
        self.estado.alterar(|e| {
            e.novo_aberto = true;
            e.aviso = None;
            e.versao_do_novo += 1;
        });
    }

    /// "Cancelar".
    pub fn fechar_o_novo(&self) {
        self.estado.alterar(|e| e.novo_aberto = false);
    }

    /// "Criar": vai ao servidor se está completo e nada está indo.
    pub fn criar(&self, novo: NovoUsuario) {
        let ia = self.ia();
        let mut vai = false;
        self.estado.alterar(|e| {
            if e.criando || !e.novo_aberto || !novo.completo(ia) {
                return;
            }
            vai = true;
            e.criando = true;
            e.aviso = None;
        });
        if !vai {
            return;
        }
        let vm = self.clone();
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao criar o usuário"));
        self.nucleo.rt().spawn(async move {
            let resultado = vm.administracao.criar(&novo).await;
            drop(novo);
            let criou = resultado.is_ok();
            vm.estado.alterar(move |e| {
                e.criando = false;
                match resultado {
                    Ok(conta) => {
                        let texto = match (conta.bot, conta.login) {
                            (true, _) | (false, None) => aylis::tr_with("Bot {0} criado.", &[&conta.nome]),
                            (false, Some(login)) => {
                                aylis::tr_with("Conta de {0} criada (login {1}).", &[&conta.nome, &login])
                            }
                        };
                        e.aviso = Some(Aviso::Sucesso(texto));
                        e.novo_aberto = false;
                        e.versao_do_novo += 1;
                    }
                    Err(erro) => e.aviso = Some(Aviso::Erro(texto_da_api(&erro, &padrao, &servidor))),
                }
            });
            if criou {
                vm.carregar();
            }
        });
    }

    /// "Salvar ramal" / "Criar ramal": confere como o web e o servidor e manda.
    pub fn salvar_o_ramal(&self, campos: RamalNoFormulario) {
        let campos = aparado(campos);
        let mut vai = None;
        self.estado.alterar(|e| {
            let Some(ramal) = e.ramal.as_mut().filter(|r| !r.carregando && !r.salvando) else {
                return;
            };
            if let Some(problema) = problema_do_ramal(&campos, !ramal.existe) {
                ramal.aviso = Some(Aviso::Erro(texto_do_problema(problema)));
                return;
            }
            ramal.salvando = true;
            ramal.aviso = None;
            vai = Some(ramal.usuario_id);
        });
        let Some(id) = vai else {
            return;
        };
        let (administracao, estado) = (self.administracao.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao salvar o ramal"));
        let salvo_texto = aylis::tr("Ramal salvo.");
        self.nucleo.rt().spawn(async move {
            let resultado = administracao.salvar_ramal(id, &campos).await;
            drop(campos);
            estado.alterar(move |e| {
                let Some(ramal) = e.ramal.as_mut().filter(|r| r.usuario_id == id) else {
                    return;
                };
                ramal.salvando = false;
                match resultado {
                    Ok(salvo) => {
                        preencher(ramal, Some(&salvo));
                        ramal.aviso = Some(Aviso::Sucesso(salvo_texto));
                    }
                    Err(erro) => ramal.aviso = Some(Aviso::Erro(texto_da_api(&erro, &padrao, &servidor))),
                }
            });
        });
    }

    /// "Excluir ramal" (a confirmação já foi): apaga e os campos voltam vazios.
    pub fn excluir_o_ramal(&self) {
        let mut vai = None;
        self.estado.alterar(|e| {
            let Some(ramal) = e.ramal.as_mut().filter(|r| r.existe && !r.carregando && !r.salvando) else {
                return;
            };
            ramal.salvando = true;
            ramal.aviso = None;
            vai = Some(ramal.usuario_id);
        });
        let Some(id) = vai else {
            return;
        };
        let (administracao, estado) = (self.administracao.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao excluir o ramal"));
        let excluido_texto = aylis::tr("Ramal excluído.");
        self.nucleo.rt().spawn(async move {
            let resultado = administracao.excluir_ramal(id).await;
            estado.alterar(move |e| {
                let Some(ramal) = e.ramal.as_mut().filter(|r| r.usuario_id == id) else {
                    return;
                };
                ramal.salvando = false;
                match resultado {
                    Ok(()) => {
                        preencher(ramal, None);
                        ramal.aviso = Some(Aviso::Sucesso(excluido_texto));
                    }
                    Err(erro) => ramal.aviso = Some(Aviso::Erro(texto_da_api(&erro, &padrao, &servidor))),
                }
            });
        });
    }
}

/// O ramal que chegou (ou nenhum) nos campos: as marcas das senhas e a versão nova.
fn preencher(ramal: &mut EstadoDoRamal, salvo: Option<&SipUsuarioDto>) {
    ramal.existe = salvo.is_some();
    ramal.tem_senha = salvo.is_some_and(|s| s.tem_senha);
    ramal.tem_senha_turn = salvo.is_some_and(|s| s.tem_senha_turn);
    ramal.salvo = salvo.map(ramal_nos_campos).unwrap_or_default();
    ramal.versao += 1;
}

#[cfg(test)]
mod testes {
    use super::*;

    fn usuario(json: &str) -> UsuarioPermissoesDto {
        serde_json::from_str(json).expect("usuário")
    }

    #[test]
    fn a_pessoa_na_lista_tem_login_data_e_espaco_e_o_bot_sem_login() {
        let ana = pessoa_na_lista(&usuario(
            r#"{"id":7,"nome":"Ana","login":"ana","criado_em":"2026-10-01T15:00:00.000Z","espaco":0}"#,
        ));
        assert!(ana.detalhe.starts_with("ana · Usuário desde "), "{}", ana.detalhe);
        assert!(ana.detalhe.contains("/10/2026"), "{}", ana.detalhe);
        let bot = pessoa_na_lista(&usuario(
            r#"{"id":40,"nome":"Assistente","login":"assistente","bot":true}"#,
        ));
        assert!(bot.bot);
        assert!(!bot.detalhe.contains("assistente"), "{}", bot.detalhe);
        assert!(!bot.detalhe.contains("desde"), "sem a data, nada");
    }

    #[test]
    fn o_ramal_salvo_vai_aos_campos_sem_as_senhas() {
        let dto: SipUsuarioDto = serde_json::from_str(
            r#"{"id":3,"sip_user":"1001","domain":"pbx.test","ws_server":"wss://pbx.test/ws","turn_server":null,"ativo":false,"tem_senha":true}"#,
        )
        .expect("ramal");
        let campos = ramal_nos_campos(&dto);
        assert_eq!((campos.sip_user.as_str(), campos.domain.as_str()), ("1001", "pbx.test"));
        assert!(campos.sip_password.is_empty() && campos.turn_password.is_empty());
        assert!(campos.turn_server.is_empty() && !campos.ativo);

        let mut estado = EstadoDoRamal::default();
        preencher(&mut estado, Some(&dto));
        assert!(estado.existe && estado.tem_senha && !estado.tem_senha_turn);
        assert_eq!(estado.versao, 1);
        preencher(&mut estado, None);
        assert!(!estado.existe && !estado.tem_senha);
        assert_eq!(estado.salvo, RamalNoFormulario::default());
        assert_eq!(estado.versao, 2);
    }

    #[test]
    fn os_campos_do_ramal_sao_aparados_mas_as_senhas_nao() {
        let campos = aparado(RamalNoFormulario {
            sip_user: " 1001 ".into(),
            domain: " pbx.test".into(),
            sip_password: " com espaço ".into(),
            ..RamalNoFormulario::default()
        });
        assert_eq!((campos.sip_user.as_str(), campos.domain.as_str()), ("1001", "pbx.test"));
        assert_eq!(campos.sip_password, " com espaço ");
    }
}
