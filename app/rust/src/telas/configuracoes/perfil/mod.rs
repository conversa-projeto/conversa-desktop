//! O Perfil na aba Conta › Perfil das Configurações (TODO 8.7, FC-802, AUT-06, AUT-07, AUT-08, e
//! 8.25, FC-423, ANX-17; ≈ K `feature/config` `PerfilViewModel.kt` e `Armazenamento.kt`; W
//! `components/ProfileSettingsModal.vue` e `components/EspacoUsado.vue`): a foto (trocar e
//! remover), o "Armazenamento", nome e e-mail, e a senha. Quem embute e mostra é o [`ligacao`]; as
//! regras puras ficam no `conversa_modelo::perfil`, e a rede no `PerfilRepositorio`.
//!
//! - **As mensagens** são as do web, acentuadas; o erro do servidor que é para a pessoa ("Senha
//!   atual incorreta!", "Você não tem permissão para: …") aparece como veio.
//! - **Nome e e-mail:** só vai o que a pessoa pode mudar (2.20) e mudou (pegadinha 76). Sem
//!   mudança, nada vai, e o "Dados atualizados com sucesso." aparece do mesmo jeito.
//! - **A senha** só passa pela memória: os campos dão o texto no clique, ele vai ao pedido e cai
//!   com ele. A senha trocada limpa os três campos ([`EstadoDoPerfil::senhas_trocadas`]), e sair
//!   da aba libera o form inteiro.
//! - **A foto** no avatar: a que subiu agora (o JPEG, sem baixar), senão a da sessão baixada
//!   pelos downloads (4.5); sem nenhuma, a inicial do nome.

pub mod ligacao;

use std::path::PathBuf;
use std::sync::Arc;

use conversa_dados::{ErroAnexo, ErroDoPerfil, Estado, Nucleo, PerfilRepositorio};
use conversa_modelo::caminho_de_anexo::e_identificador_valido;
use conversa_modelo::perfil::{ErroDaSenha, MudancaDosDados, mudanca_dos_dados, validar_troca_de_senha};
use conversa_rede::ErroApi;
use tokio::sync::watch;

use crate::mensagens;
use crate::telas::login::nome_do_servidor;

/// Um aviso de uma seção do Perfil: o de sucesso (`ok`) ou o de erro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub ok: bool,
    pub texto: String,
}

impl Aviso {
    fn ok(texto: String) -> Self {
        Self { ok: true, texto }
    }

    fn erro(texto: String) -> Self {
        Self { ok: false, texto }
    }
}

/// A foto que o avatar do Perfil mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FotoDoPerfil {
    /// A que subiu agora (o JPEG que foi), já na tela.
    Posta(Arc<[u8]>),
    /// A da sessão, pelo identificador validado: baixada pelos downloads.
    Baixada(String),
}

/// O "Armazenamento".
#[derive(Debug, Clone, PartialEq, Default)]
pub enum EspacoUsado {
    /// "Calculando..."
    #[default]
    Calculando,
    /// Os bytes do `GET /usuario/espaco`.
    Pronto(f64),
    /// O texto do erro (o do servidor, senão "Não foi possível calcular o espaço usado").
    Erro(String),
}

/// O que a aba mostra.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EstadoDoPerfil {
    /// O nome da conta (a inicial do avatar).
    pub nome: String,
    pub foto: Option<FotoDoPerfil>,
    /// A foto subindo ou saindo: "Enviando..." e os dois botões travados.
    pub enviando_foto: bool,
    pub aviso_foto: Option<String>,
    pub espaco: EspacoUsado,
    pub salvando_dados: bool,
    pub aviso_dados: Option<Aviso>,
    pub salvando_senha: bool,
    pub aviso_senha: Option<Aviso>,
    /// Sobe a cada senha trocada: a tela limpa os três campos (≈ K `senhasTrocadas`).
    pub senhas_trocadas: u32,
}

/// O texto do "Salvar senha" que não foi: o da conferência do web.
pub fn texto_do_erro_da_senha(erro: ErroDaSenha) -> String {
    match erro {
        ErroDaSenha::CamposVazios => aylis::tr("Preencha todos os campos de senha."),
        ErroDaSenha::Curta => aylis::tr("A nova senha deve ter pelo menos 6 caracteres."),
        ErroDaSenha::NaoConfere => aylis::tr("A confirmação da senha não confere."),
    }
}

/// O texto do erro da API numa seção do Perfil (≈ K `avisoDeErro`): o do servidor quando é para a
/// pessoa; o 5xx e o técnico, o `padrao` do web (já traduzido por quem chama, com o `tr` na
/// linha, para o catálogo achá-lo); a rede e o resto, o [`mensagens::erro_api`].
fn texto_da_api(erro: &ErroApi, padrao: &str, servidor: &str) -> String {
    if let Some(texto) = erro.texto_do_servidor() {
        return texto.to_owned();
    }
    match erro {
        ErroApi::Servidor { .. } => padrao.to_owned(),
        _ => mensagens::erro_api(erro, servidor),
    }
}

/// O texto do erro de uma seção da conta (o Perfil e a Privacidade), com o `padrao` já traduzido.
pub(super) fn texto_do_perfil(erro: &ErroDoPerfil, padrao: &str, servidor: &str) -> String {
    match erro {
        ErroDoPerfil::SemSessao => aylis::tr("Sua sessão expirou. Entre novamente."),
        ErroDoPerfil::Api(erro) => texto_da_api(erro, padrao, servidor),
        ErroDoPerfil::Anexo(ErroAnexo::Api(erro)) => texto_da_api(erro, padrao, servidor),
        ErroDoPerfil::Anexo(erro) => mensagens::erro_do_anexo(erro, servidor),
    }
}

/// O texto do "Armazenamento" pronto: o tamanho em negrito e o resto do texto do web (a `Label`
/// com `markup`).
pub fn texto_do_espaco(bytes: f64) -> String {
    aylis::tr_with(
        "<b>{0}</b> usados pelos arquivos que você enviou (imagens, arquivos e áudios; cada arquivo conta uma vez, mesmo mandado em várias conversas).",
        &[&conversa_modelo::perfil::tamanho_do_espaco(bytes)],
    )
}

/// O ViewModel do Perfil: um por aba aberta (cai com o form, ao sair da aba ou da sessão).
#[derive(Clone)]
pub struct PerfilViewModel {
    nucleo: Nucleo,
    perfil: PerfilRepositorio,
    estado: Arc<Estado<EstadoDoPerfil>>,
}

impl PerfilViewModel {
    /// O Perfil da sessão de agora, com o "Armazenamento" já pedido.
    pub fn new(nucleo: Nucleo) -> Self {
        let perfil = PerfilRepositorio::new(nucleo.api().clone(), nucleo.sessao().clone(), nucleo.anexos().clone());
        let sessao = nucleo.sessao().atual();
        let estado = EstadoDoPerfil {
            nome: sessao.as_ref().map(|s| s.nome.clone()).unwrap_or_default(),
            foto: sessao
                .and_then(|s| s.avatar_identificador)
                .filter(|id| e_identificador_valido(id))
                .map(FotoDoPerfil::Baixada),
            ..EstadoDoPerfil::default()
        };
        let vm = Self {
            nucleo,
            perfil,
            estado: Arc::new(Estado::new(estado)),
        };
        vm.carregar_o_espaco();
        vm
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoPerfil> {
        self.estado.assinar()
    }

    /// O nome e o e-mail da conta de agora (os campos começam com eles).
    pub fn dados_da_conta(&self) -> (String, String) {
        self.nucleo
            .sessao()
            .atual()
            .map(|s| (s.nome, s.email.unwrap_or_default()))
            .unwrap_or_default()
    }

    /// Pede o "Armazenamento" ao servidor (a aba apareceu).
    pub fn carregar_o_espaco(&self) {
        self.estado.alterar(|e| e.espaco = EspacoUsado::Calculando);
        let (perfil, estado) = (self.perfil.clone(), Arc::clone(&self.estado));
        let servidor = nome_do_servidor(&self.nucleo);
        let padrao = aylis::tr("Não foi possível calcular o espaço usado");
        self.nucleo.rt().spawn(async move {
            let espaco = match perfil.espaco_usado().await {
                Ok(bytes) => EspacoUsado::Pronto(bytes),
                Err(erro) => EspacoUsado::Erro(texto_da_api(&erro, &padrao, &servidor)),
            };
            estado.alterar(move |e| e.espaco = espaco);
        });
    }

    /// Começa a mexer na foto: `false` se outra já está indo.
    fn comecar_a_foto(&self) -> bool {
        let mut comecou = false;
        self.estado.alterar(|e| {
            if !e.enviando_foto {
                e.enviando_foto = true;
                e.aviso_foto = None;
                comecou = true;
            }
        });
        comecou
    }

    /// A imagem escolhida na caixa: recortada, enviada e posta no perfil.
    pub fn trocar_foto(&self, caminho: PathBuf) {
        if !self.comecar_a_foto() {
            return;
        }
        let (perfil, estado) = (self.perfil.clone(), Arc::clone(&self.estado));
        let servidor = nome_do_servidor(&self.nucleo);
        let padrao = aylis::tr("Erro ao enviar avatar");
        self.nucleo.rt().spawn(async move {
            let resultado = perfil.trocar_foto(&caminho).await;
            estado.alterar(move |e| {
                e.enviando_foto = false;
                match resultado {
                    Ok(foto) => e.foto = Some(FotoDoPerfil::Posta(foto.jpeg)),
                    Err(erro) => e.aviso_foto = Some(texto_do_perfil(&erro, &padrao, &servidor)),
                }
            });
        });
    }

    /// "Remover": o perfil fica sem a foto.
    pub fn remover_foto(&self) {
        if !self.comecar_a_foto() {
            return;
        }
        let (perfil, estado) = (self.perfil.clone(), Arc::clone(&self.estado));
        let servidor = nome_do_servidor(&self.nucleo);
        let padrao = aylis::tr("Erro ao remover avatar");
        self.nucleo.rt().spawn(async move {
            let resultado = perfil.remover_foto().await;
            estado.alterar(move |e| {
                e.enviando_foto = false;
                match resultado {
                    Ok(()) => e.foto = None,
                    Err(erro) => e.aviso_foto = Some(texto_do_perfil(&erro, &padrao, &servidor)),
                }
            });
        });
    }

    /// "Salvar dados" com o que está nos campos (`None`: o campo travado, sem a permissão).
    pub fn salvar_dados(&self, nome: Option<&str>, email: Option<&str>) {
        if self.estado.atual().salvando_dados {
            return;
        }
        let (nome_da_conta, email_da_conta) = self.dados_da_conta();
        let email_da_conta = Some(email_da_conta).filter(|e| !e.is_empty());
        let (nome, email) = match mudanca_dos_dados(&nome_da_conta, email_da_conta.as_deref(), nome, email) {
            MudancaDosDados::Preencha => {
                let aviso = Aviso::erro(aylis::tr("Preencha nome e e-mail."));
                self.estado.alterar(move |e| e.aviso_dados = Some(aviso));
                return;
            }
            MudancaDosDados::NadaMudou => {
                let aviso = Aviso::ok(aylis::tr("Dados atualizados com sucesso."));
                self.estado.alterar(move |e| e.aviso_dados = Some(aviso));
                return;
            }
            MudancaDosDados::Mandar { nome, email } => (nome, email),
        };
        self.estado.alterar(|e| {
            e.salvando_dados = true;
            e.aviso_dados = None;
        });
        let (perfil, estado) = (self.perfil.clone(), Arc::clone(&self.estado));
        let servidor = nome_do_servidor(&self.nucleo);
        let padrao = aylis::tr("Não foi possível salvar os dados do usuário.");
        self.nucleo.rt().spawn(async move {
            let novo_nome = nome.clone();
            let aviso = match perfil.alterar_dados(nome, email).await {
                Ok(()) => Aviso::ok(aylis::tr("Dados atualizados com sucesso.")),
                Err(erro) => Aviso::erro(texto_do_perfil(&erro, &padrao, &servidor)),
            };
            estado.alterar(move |e| {
                e.salvando_dados = false;
                if aviso.ok
                    && let Some(nome) = novo_nome
                {
                    e.nome = nome;
                }
                e.aviso_dados = Some(aviso);
            });
        });
    }

    /// "Salvar senha": as conferências do web antes; só então o pedido. As três senhas vêm dos
    /// campos e caem com o pedido.
    pub fn salvar_senha(&self, atual: String, nova: String, confirmacao: String) {
        if self.estado.atual().salvando_senha {
            return;
        }
        if let Some(erro) = validar_troca_de_senha(&atual, &nova, &confirmacao) {
            let aviso = Aviso::erro(texto_do_erro_da_senha(erro));
            self.estado.alterar(move |e| e.aviso_senha = Some(aviso));
            return;
        }
        drop(confirmacao);
        self.estado.alterar(|e| {
            e.salvando_senha = true;
            e.aviso_senha = None;
        });
        let (perfil, estado) = (self.perfil.clone(), Arc::clone(&self.estado));
        let servidor = nome_do_servidor(&self.nucleo);
        let padrao = aylis::tr("Não foi possível alterar a senha.");
        self.nucleo.rt().spawn(async move {
            let resultado = perfil.alterar_senha(&atual, &nova).await;
            drop((atual, nova));
            estado.alterar(move |e| {
                e.salvando_senha = false;
                match resultado {
                    Ok(()) => {
                        e.aviso_senha = Some(Aviso::ok(aylis::tr("Senha alterada com sucesso.")));
                        e.senhas_trocadas += 1;
                    }
                    Err(erro) => {
                        e.aviso_senha = Some(Aviso::erro(texto_do_perfil(&erro, &padrao, &servidor)));
                    }
                }
            });
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_erros_da_senha_tem_os_textos_do_web() {
        assert_eq!(
            texto_do_erro_da_senha(ErroDaSenha::CamposVazios),
            "Preencha todos os campos de senha."
        );
        assert_eq!(
            texto_do_erro_da_senha(ErroDaSenha::Curta),
            "A nova senha deve ter pelo menos 6 caracteres."
        );
        assert_eq!(
            texto_do_erro_da_senha(ErroDaSenha::NaoConfere),
            "A confirmação da senha não confere."
        );
    }

    #[test]
    fn o_erro_da_api_mostra_o_do_servidor_ou_o_padrao_do_web() {
        let recusa = ErroApi::Servidor {
            status: 400,
            detalhe: "Senha atual incorreta!".into(),
        };
        let padrao = "Não foi possível alterar a senha.";
        assert_eq!(texto_da_api(&recusa, padrao, "s"), "Senha atual incorreta!");
        let interno = ErroApi::Servidor {
            status: 500,
            detalhe: "erro interno".into(),
        };
        assert_eq!(texto_da_api(&interno, padrao, "s"), padrao);
        assert_eq!(
            texto_do_perfil(
                &ErroDoPerfil::Anexo(ErroAnexo::ImagemIlegivel),
                "Erro ao enviar avatar",
                "s"
            ),
            "A imagem não pôde ser lida. Escolha uma imagem PNG, JPEG, GIF ou BMP."
        );
        assert_eq!(
            texto_do_perfil(
                &ErroDoPerfil::Anexo(ErroAnexo::Api(interno)),
                "Erro ao enviar avatar",
                "s"
            ),
            "Erro ao enviar avatar"
        );
    }

    #[test]
    fn o_espaco_pronto_tem_o_tamanho_em_negrito_e_o_texto_do_web() {
        assert_eq!(
            texto_do_espaco(52_428_800.0),
            "<b>50.0 MB</b> usados pelos arquivos que você enviou (imagens, arquivos e áudios; cada arquivo conta uma vez, mesmo mandado em várias conversas)."
        );
    }
}
