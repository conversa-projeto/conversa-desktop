//! O perfil de outra pessoa (TODO 8.8, FC-803, AUT-10, AUT-11; ≈ K `core/model` `Perfil.kt`, a
//! `FichaUsuario` e o `fichaDaConversa`; W `utils/userProfile.ts` `resolverUsuarioDaConversa` e
//! `components/UserInfoModal.vue`): quem é o outro da conversa direta e o que a janela do perfil
//! dele mostra.
//!
//! Os dados vêm do contato (`GET /usuario/contatos`, que hoje não traz a foto: ela vem da
//! conversa); sem o contato, da própria conversa, só com o nome e a foto. O e-mail e o telefone
//! vazios viram `None` (a janela diz "Não informado"); sem a data do cadastro, a janela não mostra o
//! "Usuário desde".

use time::{OffsetDateTime, UtcOffset};

use crate::conversa::{Contato, Conversa, TipoConversa};
use crate::protegido::UrlAssinada;

/// O perfil de outra pessoa (≈ K `FichaUsuario`; W `UsuarioPopup`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FichaUsuario {
    pub id: i64,
    pub nome: String,
    /// `None` quando vazio: "Não informado".
    pub email: Option<String>,
    /// `None` quando vazio: "Não informado".
    pub telefone: Option<String>,
    /// A foto do contato ou, sem ela, a da conversa direta.
    pub avatar_url: Option<UrlAssinada>,
    /// Bot de IA (CON-16), que nunca atende: o perfil não oferece "Ligar".
    pub bot: bool,
    /// "Usuário desde" (2.28); sem a data, a linha não aparece.
    pub criado_em: Option<OffsetDateTime>,
}

/// O outro da `conversa` direta, como o `resolverUsuarioDaConversa` do web (≈ K
/// `fichaDaConversa`); no grupo, `None`. Os dados vêm do contato dele entre os `contatos`; sem
/// ele, da própria conversa (o título e a foto).
pub fn ficha_da_conversa(conversa: &Conversa, contatos: &[Contato]) -> Option<FichaUsuario> {
    if conversa.tipo != TipoConversa::Direta {
        return None;
    }
    let foto = conversa.avatar_url.clone().filter(url_com_texto);
    let Some(contato) = contatos
        .iter()
        .find(|contato| Some(contato.id) == conversa.destinatario_id)
    else {
        return Some(FichaUsuario {
            id: conversa.destinatario_id.unwrap_or(conversa.id),
            nome: conversa.titulo(),
            email: None,
            telefone: None,
            avatar_url: foto,
            bot: false,
            criado_em: None,
        });
    };
    Some(FichaUsuario {
        id: contato.id,
        nome: contato.nome.clone(),
        email: com_texto(contato.email.as_deref()),
        telefone: com_texto(contato.telefone.as_deref()),
        avatar_url: contato.avatar_url.clone().filter(url_com_texto).or(foto),
        bot: contato.bot,
        criado_em: contato.criado_em,
    })
}

/// O "Usuário desde" no formato fixo do pt-BR, `dd/mm/aaaa` no `fuso` (o `toLocaleDateString`
/// do web com dia, mês e ano de dois, dois e quatro dígitos; o `dd/MM/yyyy` do Kotlin), nunca o da
/// localidade do Windows.
pub fn data_do_cadastro(criado_em: OffsetDateTime, fuso: UtcOffset) -> String {
    let local = criado_em.to_offset(fuso);
    format!("{:02}/{:02}/{:04}", local.day(), u8::from(local.month()), local.year())
}

/// O texto que não é só espaço, como veio; o vazio vira `None`.
fn com_texto(texto: Option<&str>) -> Option<String> {
    texto.filter(|t| !t.trim().is_empty()).map(str::to_owned)
}

fn url_com_texto(url: &UrlAssinada) -> bool {
    !url.como_texto().trim().is_empty()
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;

    fn direta(destinatario: Option<i64>, avatar: Option<&str>) -> Conversa {
        Conversa {
            id: 42,
            tipo: TipoConversa::Direta,
            descricao: None,
            nome: Some("Bruno (da conversa)".into()),
            destinatario_id: destinatario,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas: 0,
            fixada_ordem: None,
            arquivada_em: None,
            avatar_url: avatar.map(UrlAssinada::new),
            emoji: None,
            chamada: false,
        }
    }

    fn bruno() -> Contato {
        Contato {
            id: 8,
            nome: "Bruno Lima".into(),
            login: "bruno".into(),
            email: Some("bruno@exemplo.test".into()),
            telefone: Some("  ".into()),
            avatar_url: None,
            bot: false,
            criado_em: Some(datetime!(2025-03-15 12:00 UTC)),
        }
    }

    #[test]
    fn a_direta_traz_os_dados_do_contato_com_a_foto_da_conversa() {
        let ficha = ficha_da_conversa(&direta(Some(8), Some("https://s/conversa/a?x=1")), &[bruno()])
            .expect("a direta tem perfil");
        assert_eq!(ficha.id, 8);
        assert_eq!(ficha.nome, "Bruno Lima", "o nome do contato, não o da conversa");
        assert_eq!(ficha.email.as_deref(), Some("bruno@exemplo.test"));
        assert_eq!(ficha.telefone, None, "o telefone só com espaços é \"Não informado\"");
        assert_eq!(
            ficha.avatar_url.as_ref().map(UrlAssinada::como_texto),
            Some("https://s/conversa/a?x=1"),
            "os contatos não trazem a foto: ela vem da conversa"
        );
        assert!(!ficha.bot);
        assert_eq!(ficha.criado_em, Some(datetime!(2025-03-15 12:00 UTC)));
    }

    #[test]
    fn a_foto_do_contato_vence_a_da_conversa_e_o_bot_vem_do_contato() {
        let contato = Contato {
            avatar_url: Some(UrlAssinada::new("https://s/usuario/b")),
            bot: true,
            ..bruno()
        };
        let ficha = ficha_da_conversa(&direta(Some(8), Some("https://s/conversa/a")), &[contato]).expect("o perfil");
        assert_eq!(
            ficha.avatar_url.as_ref().map(UrlAssinada::como_texto),
            Some("https://s/usuario/b")
        );
        assert!(ficha.bot);
    }

    #[test]
    fn sem_o_contato_o_perfil_vem_da_conversa() {
        let ficha = ficha_da_conversa(&direta(Some(99), None), &[bruno()]).expect("o perfil");
        assert_eq!(ficha.id, 99);
        assert_eq!(ficha.nome, "Bruno (da conversa)");
        assert_eq!((ficha.email, ficha.telefone, ficha.criado_em), (None, None, None));
        assert!(!ficha.bot);
        // Sem o outro na conversa: o id dela, como o web.
        let ficha = ficha_da_conversa(&direta(None, None), &[bruno()]).expect("o perfil");
        assert_eq!(ficha.id, 42);
    }

    #[test]
    fn o_grupo_nao_tem_perfil_de_pessoa() {
        let grupo = Conversa {
            tipo: TipoConversa::Grupo,
            ..direta(Some(8), None)
        };
        assert_eq!(ficha_da_conversa(&grupo, &[bruno()]), None);
    }

    #[test]
    fn a_data_do_cadastro_e_dia_mes_e_ano_no_fuso_local() {
        let madrugada_em_utc = datetime!(2025-03-15 01:30 UTC);
        assert_eq!(data_do_cadastro(madrugada_em_utc, UtcOffset::UTC), "15/03/2025");
        // Em Brasília (-3), ainda é o dia anterior.
        assert_eq!(data_do_cadastro(madrugada_em_utc, offset!(-3)), "14/03/2025");
        assert_eq!(
            data_do_cadastro(datetime!(2026-11-05 12:00 UTC), offset!(-3)),
            "05/11/2026"
        );
    }
}
