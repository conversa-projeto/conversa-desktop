//! O perfil de outra pessoa (TODO 8.8, FC-803, AUT-10, AUT-11; W `components/UserInfoModal.vue`;
//! K `core/ui` `PerfilUsuario.kt`): a janela que o avatar do cabeçalho da direta abre, com a foto
//! (ou a inicial), o nome, o "E-mail", o "Telefone" ("Não informado" quando vazios), o "Usuário
//! desde" (só com a data, 2.28), o "Ligar" (não para bot, e só com a permissão `chamada_audio`,
//! como o Kotlin) e o "Ver anexos" (escondido até a tela dos anexos da conversa, 8.15).
//!
//! Aqui ficam as regras e os textos ([`PerfilNaTela`]); a janela, em [`ligacao`]. Os dados vêm do
//! `conversa_modelo::perfil_usuario` (o contato da direta, ou a própria conversa).

pub mod ligacao;

use conversa_modelo::perfil_usuario::{FichaUsuario, data_do_cadastro};
use time::{OffsetDateTime, UtcOffset};

/// A tela dos anexos da conversa (8.15) ainda não existe: até ela, o "Ver anexos" fica escondido.
pub const COM_OS_ANEXOS_DA_CONVERSA: bool = false;

/// O que a janela mostra, com os textos prontos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerfilNaTela {
    pub nome: String,
    /// O e-mail ou "Não informado".
    pub email: String,
    pub email_informado: bool,
    /// O telefone ou "Não informado".
    pub telefone: String,
    pub telefone_informado: bool,
    /// O "Usuário desde" (`dd/mm/aaaa`); `None`: a linha não aparece.
    pub desde: Option<String>,
    /// O "Ligar" à mostra.
    pub ligar: bool,
    /// O "Ver anexos" à mostra.
    pub ver_anexos: bool,
}

/// O perfil da `ficha` na tela: `pode_ligar` é a permissão `chamada_audio` (2.20; o "Ligar" é de
/// voz), e o bot nunca atende (CON-16); o `fuso` de cada instante dá o dia do cadastro.
pub fn perfil_na_tela(
    ficha: &FichaUsuario,
    pode_ligar: bool,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> PerfilNaTela {
    let (email, email_informado) = texto_ou_nao_informado(ficha.email.as_deref());
    let (telefone, telefone_informado) = texto_ou_nao_informado(ficha.telefone.as_deref());
    PerfilNaTela {
        nome: ficha.nome.clone(),
        email,
        email_informado,
        telefone,
        telefone_informado,
        desde: ficha
            .criado_em
            .map(|criado_em| data_do_cadastro(criado_em, fuso(criado_em))),
        ligar: pode_ligar && !ficha.bot,
        ver_anexos: COM_OS_ANEXOS_DA_CONVERSA,
    }
}

/// O texto, ou "Não informado" (o web e o Kotlin), e se veio.
fn texto_ou_nao_informado(texto: Option<&str>) -> (String, bool) {
    match texto {
        Some(texto) => (texto.to_owned(), true),
        None => (aylis::tr("Não informado"), false),
    }
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;

    fn ficha() -> FichaUsuario {
        FichaUsuario {
            id: 8,
            nome: "Bruno Lima".into(),
            email: Some("bruno@exemplo.test".into()),
            telefone: None,
            avatar_url: None,
            bot: false,
            criado_em: Some(datetime!(2025-03-15 12:00 UTC)),
        }
    }

    #[test]
    fn o_perfil_tem_os_textos_do_web_e_nao_informado_no_que_falta() {
        let perfil = perfil_na_tela(&ficha(), true, |_| UtcOffset::UTC);
        assert_eq!(
            perfil,
            PerfilNaTela {
                nome: "Bruno Lima".into(),
                email: "bruno@exemplo.test".into(),
                email_informado: true,
                telefone: "Não informado".into(),
                telefone_informado: false,
                desde: Some("15/03/2025".into()),
                ligar: true,
                ver_anexos: false,
            }
        );
    }

    #[test]
    fn sem_a_data_do_cadastro_nao_ha_usuario_desde() {
        let sem_data = FichaUsuario {
            criado_em: None,
            ..ficha()
        };
        assert_eq!(perfil_na_tela(&sem_data, true, |_| UtcOffset::UTC).desde, None);
    }

    #[test]
    fn ligar_so_com_a_permissao_e_nunca_para_bot() {
        assert!(perfil_na_tela(&ficha(), true, |_| UtcOffset::UTC).ligar);
        assert!(
            !perfil_na_tela(&ficha(), false, |_| UtcOffset::UTC).ligar,
            "sem a permissão"
        );
        let bot = FichaUsuario { bot: true, ..ficha() };
        assert!(
            !perfil_na_tela(&bot, true, |_| UtcOffset::UTC).ligar,
            "bot nunca atende"
        );
    }
}
