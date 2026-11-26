//! Pessoas › Usuários das Configurações, uma tela só como o web (TODO 8.11, 8.12, 8.18 e 8.19;
//! FC-808, FC-813, FC-815, FC-817; CFG-08, CFG-11, SIP-06, AUT-09; ≈ K `feature/config`
//! `AcessosTela.kt`, `AcessosViewModel`; W `components/ConfiguracaoUsuarios.vue`, que tem o "Novo
//! usuário" em cima e o `ConfiguracaoAcessos.vue` embaixo, com o `ConfiguracaoSipUsuario.vue` no
//! painel da pessoa): o "Novo usuário", a lista de pessoas e bots, que se abre na pessoa com as
//! permissões dela, e a telefonia (SIP) da pessoa aberta. Quem mostra é o [`ligacao`]; as regras
//! puras ficam no `conversa_modelo::acessos` e no `conversa_modelo::administracao`, e a rede no
//! `AdministracaoRepositorio` (a lista e as permissões) e no `PessoasRepositorio` (o "Novo usuário"
//! e o ramal).
//!
//! - **Lida do servidor** (`GET /permissoes`) a cada vez que a aba aparece, no "Atualizar" e depois
//!   de criar alguém.
//! - **Cada caixa vai na hora**: `PUT` (marcar) ou `DELETE` (desmarcar) `/permissao/usuario`; a
//!   caixa trava até a resposta e, recusada, volta, com o erro do servidor. Deu certo, as minhas
//!   permissões são lidas de novo (as abas das Configurações acompanham).
//! - **As próprias marcadas ficam travadas** (o servidor recusa retirar).
//! - **O "Novo usuário"** (a permissão `permissoes`, a da aba) cria pela `PUT /usuario/novo` com o
//!   padrão de permissões do servidor; o aviso diz o que foi criado ("Conta de X criada (login y)."
//!   ou "Bot X criado.") e a lista lê de novo. O bot só com a IA configurada.
//! - **A telefonia** da pessoa aberta (só com a permissão `sip`, e não no bot, como o `podeSip` do
//!   web): o ramal do `GET /sip/usuario`, salvo pelo `PUT` e excluído pelo `DELETE` (com
//!   confirmação). As senhas **nunca voltam** (S40): os campos de senha ficam vazios, com "Salva
//!   (vazio mantém)" quando há uma; a digitada só fica na memória até o pedido, e a vazia vai `null`.

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{AdministracaoRepositorio, Estado, Nucleo, PessoasRepositorio};
use conversa_modelo::acessos::{AcessosDoSistema, propria_marcada};
use conversa_modelo::administracao::{NovoUsuario, ProblemaDoRamal, RamalNoFormulario, problema_do_ramal};
use conversa_rede::ErroApi;
use conversa_rede::dto::SipUsuarioDto;
use tokio::sync::watch;

use super::sistema::texto_do_erro;
use crate::mensagens;
use crate::telas::login::nome_do_servidor;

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
pub struct EstadoDosAcessos {
    /// Lendo a lista do servidor ("Carregando..." na primeira vez; o "Atualizar" travado).
    pub carregando: bool,
    /// O `GET /permissoes` (`None`: não veio).
    pub acessos: Option<AcessosDoSistema>,
    /// A caixa indo ao servidor (a pessoa e o código): ela trava até a resposta.
    pub alterando: Option<(i64, String)>,
    /// O erro da leitura, da mudança ou do "Novo usuário", ou o que foi criado.
    pub aviso: Option<Aviso>,
    /// O "Novo usuário" aberto, e criando.
    pub novo_aberto: bool,
    pub criando: bool,
    /// Muda quando o "Novo usuário" deve voltar vazio (abriu de novo ou criou).
    pub versao_do_novo: u64,
    /// A telefonia da pessoa aberta (só com a permissão `sip`, e não no bot).
    pub ramal: Option<EstadoDoRamal>,
}

impl EstadoDosAcessos {
    /// A caixa do `codigo` da pessoa `usuario_id` não deixa mudar: indo ao servidor, ou a própria
    /// marcada de quem está na sessão (`eu`).
    pub fn travada(&self, usuario_id: i64, codigo: &str, eu: Option<i64>) -> bool {
        let indo = self
            .alterando
            .as_ref()
            .is_some_and(|(id, c)| *id == usuario_id && c == codigo);
        let propria = self
            .acessos
            .as_ref()
            .and_then(|a| a.pessoas.iter().find(|p| p.id == usuario_id))
            .is_some_and(|p| propria_marcada(p, eu, codigo));
        indo || propria
    }

    /// O nome da pessoa `usuario_id` na lista (o título da telefonia e a confirmação).
    pub fn nome_da_pessoa(&self, usuario_id: i64) -> Option<&str> {
        self.acessos
            .as_ref()?
            .pessoas
            .iter()
            .find(|p| p.id == usuario_id)
            .map(|p| p.nome.as_str())
    }
}

/// O texto do erro da API no "Novo usuário" e no ramal: o do servidor, quando é para a pessoa; o
/// `padrao` no 5xx e na resposta que não serve (o "O ramal não foi salvo." do web); o da rede.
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

/// O ViewModel de Pessoas › Usuários: um por vez que a aba aparece (cai com o form).
#[derive(Clone)]
pub struct AcessosViewModel {
    nucleo: Nucleo,
    repositorio: AdministracaoRepositorio,
    pessoas: PessoasRepositorio,
    estado: Arc<Estado<EstadoDosAcessos>>,
    eu: Option<i64>,
    /// A permissão `sip` (a telefonia de cada pessoa).
    pode_sip: bool,
}

impl AcessosViewModel {
    /// A lista da sessão de agora, já pedida ao servidor. `pode_sip`: a permissão `sip`.
    pub fn new(nucleo: Nucleo, pode_sip: bool) -> Self {
        let repositorio = AdministracaoRepositorio::new(
            nucleo.api().clone(),
            nucleo.permissoes().clone(),
            nucleo.recursos().clone(),
        );
        let pessoas = PessoasRepositorio::new(nucleo.api().clone());
        let eu = nucleo.sessao().atual().map(|s| s.usuario_id);
        let vm = Self {
            nucleo,
            repositorio,
            pessoas,
            estado: Arc::new(Estado::new(EstadoDosAcessos::default())),
            eu,
            pode_sip,
        };
        vm.carregar();
        vm
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDosAcessos> {
        self.estado.assinar()
    }

    /// Quem está na sessão (o "(você)" e as próprias travadas).
    pub fn eu(&self) -> Option<i64> {
        self.eu
    }

    pub fn pode_sip(&self) -> bool {
        self.pode_sip
    }

    /// A IA configurada no servidor (o bot só com ela).
    pub fn ia(&self) -> bool {
        self.nucleo.recursos().ia_ligada()
    }

    /// Lê a lista (de novo, no "Atualizar" e depois de criar). Lendo, nada. A telefonia aberta
    /// continua, se a pessoa ainda está na lista.
    pub fn carregar(&self) {
        let mut vai = false;
        self.estado.alterar(|e| {
            if !e.carregando {
                e.carregando = true;
                vai = true;
            }
        });
        if !vai {
            return;
        }
        let (repositorio, estado) = (self.repositorio.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (
            nome_do_servidor(&self.nucleo),
            aylis::tr("Erro ao carregar as permissões"),
        );
        self.nucleo.rt().spawn(async move {
            let lidos = repositorio.acessos().await;
            estado.alterar(move |e| {
                e.carregando = false;
                match lidos {
                    Ok(acessos) => {
                        if e.ramal
                            .as_ref()
                            .is_some_and(|r| !acessos.pessoas.iter().any(|p| p.id == r.usuario_id))
                        {
                            e.ramal = None;
                        }
                        e.acessos = Some(acessos);
                    }
                    Err(erro) => e.aviso = Some(Aviso::Erro(texto_do_erro(&erro, &padrao, &servidor))),
                }
            });
        });
    }

    /// A pessoa tocou a caixa do `codigo` da pessoa `usuario_id`: marca se estava desmarcada, e
    /// desmarca se estava marcada. Carregando, com outra indo, ou travada, nada.
    pub fn alternar(&self, usuario_id: i64, codigo: &str) {
        let eu = self.eu;
        let mut marcar = None;
        self.estado.alterar(|e| {
            if e.carregando || e.alterando.is_some() || e.travada(usuario_id, codigo, eu) {
                return;
            }
            let Some(pessoa) = e
                .acessos
                .as_ref()
                .and_then(|a| a.pessoas.iter().find(|p| p.id == usuario_id))
            else {
                return;
            };
            marcar = Some(!pessoa.permissoes.contains(codigo));
            e.alterando = Some((usuario_id, codigo.to_owned()));
            e.aviso = None;
        });
        let Some(marcar) = marcar else {
            return;
        };
        let (repositorio, estado) = (self.repositorio.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao alterar a permissão"));
        let codigo = codigo.to_owned();
        self.nucleo.rt().spawn(async move {
            let resultado = repositorio.alterar_permissao(usuario_id, &codigo, marcar).await;
            estado.alterar(move |e| {
                e.alterando = None;
                match resultado {
                    Ok(()) => {
                        if let Some(acessos) = e.acessos.as_mut() {
                            acessos.aplicar(usuario_id, &codigo, marcar);
                        }
                    }
                    Err(erro) => e.aviso = Some(Aviso::Erro(texto_do_erro(&erro, &padrao, &servidor))),
                }
            });
        });
    }

    /// A pessoa `aberta` na lista (ou nenhuma): com a permissão `sip`, e se não é bot, a telefonia
    /// dela, lida do servidor; senão, nenhuma.
    pub fn escolher(&self, aberta: Option<i64>) {
        let pode_sip = self.pode_sip;
        let mut ler = None;
        self.estado.alterar(|e| {
            let id = aberta.filter(|&id| {
                pode_sip
                    && e.acessos
                        .as_ref()
                        .and_then(|a| a.pessoas.iter().find(|p| p.id == id))
                        .is_some_and(|p| !p.bot)
            });
            if e.ramal.as_ref().map(|r| r.usuario_id) == id {
                return;
            }
            e.ramal = id.map(|usuario_id| EstadoDoRamal {
                usuario_id,
                carregando: true,
                ..EstadoDoRamal::default()
            });
            ler = id;
        });
        let Some(id) = ler else {
            return;
        };
        let (pessoas, estado) = (self.pessoas.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao carregar o ramal"));
        self.nucleo.rt().spawn(async move {
            let lido = pessoas.ramal(id).await;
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

    /// "Criar": vai ao servidor se está completo e nada está indo. A senha só passa pela memória.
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
            let resultado = vm.pessoas.criar(&novo).await;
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
        let (pessoas, estado) = (self.pessoas.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao salvar o ramal"));
        let salvo_texto = aylis::tr("Ramal salvo.");
        self.nucleo.rt().spawn(async move {
            let resultado = pessoas.salvar_ramal(id, &campos).await;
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
        let (pessoas, estado) = (self.pessoas.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao excluir o ramal"));
        let excluido_texto = aylis::tr("Ramal excluído.");
        self.nucleo.rt().spawn(async move {
            let resultado = pessoas.excluir_ramal(id).await;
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
