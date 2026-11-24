//! O Perfil da própria conta (TODO 8.7, FC-802, AUT-06, AUT-07, AUT-08; ≈ K `core/model`
//! `Perfil.kt`; W `components/ProfileSettingsModal.vue`): as conferências do web antes de mandar o
//! nome, o e-mail e a senha, e o que vai no `PATCH /usuario`.
//!
//! O servidor confere uma permissão de uso por **chave** do corpo, mesmo com o valor igual
//! (pegadinha 76 do doc 01): por isso só vai a chave que a pessoa pode mudar **e** mudou. O web
//! manda as duas que pode; o Kotlin, as que pode; aqui, como pede a 2.20, só as que mudaram.

/// O mínimo da nova senha: o web confere antes de mandar (o servidor só recusa acima de 72).
pub const MINIMO_DA_SENHA: usize = 6;

/// Por que a troca de senha não vai ao servidor (os textos do web, na ordem dele).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroDaSenha {
    /// "Preencha todos os campos de senha."
    CamposVazios,
    /// "A nova senha deve ter pelo menos 6 caracteres."
    Curta,
    /// "A confirmação da senha não confere."
    NaoConfere,
}

/// As conferências do web, na mesma ordem (≈ K `validarTrocaDeSenha`); `None`: pode mandar. O
/// tamanho conta como o `length` do web (unidades UTF-16), e a senha vai como foi digitada, com
/// os espaços.
pub fn validar_troca_de_senha(atual: &str, nova: &str, confirmacao: &str) -> Option<ErroDaSenha> {
    if atual.is_empty() || nova.is_empty() || confirmacao.is_empty() {
        return Some(ErroDaSenha::CamposVazios);
    }
    if nova.encode_utf16().count() < MINIMO_DA_SENHA {
        return Some(ErroDaSenha::Curta);
    }
    if nova != confirmacao {
        return Some(ErroDaSenha::NaoConfere);
    }
    None
}

/// "Preencha nome e e-mail." quando falta um dos dois (≈ K `dadosDoPerfilValidos`). `None` é o
/// campo travado (sem a permissão dele, 2.20): não vai e não é conferido; os dois travados, nada a
/// salvar.
pub fn dados_do_perfil_validos(nome: Option<&str>, email: Option<&str>) -> bool {
    (nome.is_some() || email.is_some())
        && nome.is_none_or(|n| !n.trim().is_empty())
        && email.is_none_or(|e| !e.trim().is_empty())
}

/// O que o "Salvar dados" faz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MudancaDosDados {
    /// Falta o nome ou o e-mail (ou os dois campos estão travados): "Preencha nome e e-mail."
    Preencha,
    /// Nada mudou: nada vai ao servidor (a mensagem de sucesso aparece do mesmo jeito).
    NadaMudou,
    /// O `PATCH /usuario` com só estas chaves, sem os espaços das pontas.
    Mandar {
        nome: Option<String>,
        email: Option<String>,
    },
}

/// Compara o que está nos campos (`None`: travado) com o que a conta tem e diz o que vai.
pub fn mudanca_dos_dados(
    nome_da_conta: &str,
    email_da_conta: Option<&str>,
    nome: Option<&str>,
    email: Option<&str>,
) -> MudancaDosDados {
    if !dados_do_perfil_validos(nome, email) {
        return MudancaDosDados::Preencha;
    }
    let nome = nome.map(str::trim).filter(|n| *n != nome_da_conta.trim());
    let email = email
        .map(str::trim)
        .filter(|e| *e != email_da_conta.unwrap_or_default().trim());
    if nome.is_none() && email.is_none() {
        return MudancaDosDados::NadaMudou;
    }
    MudancaDosDados::Mandar {
        nome: nome.map(str::to_owned),
        email: email.map(str::to_owned),
    }
}

/// O "Armazenamento" (8.25, FC-423; W `EspacoUsado.vue`; S38): o tamanho, como o `formatarTamanho`
/// do web, dos bytes que o `GET /usuario/espaco` manda (um `float8`: o negativo e o que não é
/// número contam como 0).
pub fn tamanho_do_espaco(bytes: f64) -> String {
    let bytes = if bytes.is_finite() && bytes > 0.0 {
        bytes.round() as u64
    } else {
        0
    };
    crate::tipo_de_anexo::formatar_tamanho(bytes)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_troca_de_senha_confere_na_ordem_do_web() {
        assert_eq!(
            validar_troca_de_senha("", "123456", "123456"),
            Some(ErroDaSenha::CamposVazios)
        );
        assert_eq!(validar_troca_de_senha("velha", "", ""), Some(ErroDaSenha::CamposVazios));
        assert_eq!(
            validar_troca_de_senha("velha", "12345", ""),
            Some(ErroDaSenha::CamposVazios)
        );
        assert_eq!(
            validar_troca_de_senha("velha", "12345", "12345"),
            Some(ErroDaSenha::Curta)
        );
        // Curta vem antes de não conferir, como no web.
        assert_eq!(validar_troca_de_senha("velha", "123", "456"), Some(ErroDaSenha::Curta));
        assert_eq!(
            validar_troca_de_senha("velha", "123456", "123457"),
            Some(ErroDaSenha::NaoConfere)
        );
        assert_eq!(validar_troca_de_senha("velha", "123456", "123456"), None);
        // Seis espaços contam (a senha vai como foi digitada); o acento conta um.
        assert_eq!(validar_troca_de_senha("velha", "      ", "      "), None);
        assert_eq!(
            validar_troca_de_senha("velha", "ação1", "ação1"),
            Some(ErroDaSenha::Curta)
        );
        assert_eq!(validar_troca_de_senha("velha", "ação12", "ação12"), None);
    }

    #[test]
    fn nome_e_email_sao_obrigatorios_menos_o_campo_travado() {
        assert!(dados_do_perfil_validos(Some("Ana"), Some("ana@exemplo.test")));
        assert!(!dados_do_perfil_validos(Some(" "), Some("ana@exemplo.test")));
        assert!(!dados_do_perfil_validos(Some("Ana"), Some("")));
        assert!(dados_do_perfil_validos(None, Some("ana@exemplo.test")));
        assert!(dados_do_perfil_validos(Some("Ana"), None));
        assert!(!dados_do_perfil_validos(Some(" "), None));
        assert!(!dados_do_perfil_validos(None, None));
    }

    #[test]
    fn so_vai_o_que_mudou_sem_os_espacos_das_pontas() {
        let conta = ("Ana Souza", Some("ana@exemplo.test"));
        let mudanca = |nome, email| mudanca_dos_dados(conta.0, conta.1, nome, email);
        assert_eq!(
            mudanca(Some("Ana Souza"), Some("ana@exemplo.test")),
            MudancaDosDados::NadaMudou
        );
        assert_eq!(
            mudanca(Some(" Ana Souza "), Some("ana@exemplo.test ")),
            MudancaDosDados::NadaMudou
        );
        assert_eq!(
            mudanca(Some(" Ana Lima "), Some("ana@exemplo.test")),
            MudancaDosDados::Mandar {
                nome: Some("Ana Lima".into()),
                email: None
            }
        );
        assert_eq!(
            mudanca(Some("Ana Souza"), Some("ana@novo.test")),
            MudancaDosDados::Mandar {
                nome: None,
                email: Some("ana@novo.test".into())
            }
        );
        assert_eq!(
            mudanca(Some("Ana Lima"), Some("ana@novo.test")),
            MudancaDosDados::Mandar {
                nome: Some("Ana Lima".into()),
                email: Some("ana@novo.test".into())
            }
        );
        // O campo travado (sem a permissão) não vai, nem conta como mudança.
        assert_eq!(
            mudanca(Some("Ana Lima"), None),
            MudancaDosDados::Mandar {
                nome: Some("Ana Lima".into()),
                email: None
            }
        );
        assert_eq!(mudanca(None, Some("ana@exemplo.test")), MudancaDosDados::NadaMudou);
        assert_eq!(mudanca(Some(""), Some("ana@exemplo.test")), MudancaDosDados::Preencha);
        assert_eq!(mudanca(None, None), MudancaDosDados::Preencha);
        // A conta sem e-mail: o e-mail novo vai.
        assert_eq!(
            mudanca_dos_dados("Ana", None, Some("Ana"), Some("ana@x.test")),
            MudancaDosDados::Mandar {
                nome: None,
                email: Some("ana@x.test".into())
            }
        );
    }

    #[test]
    fn o_espaco_usado_e_o_tamanho_do_web() {
        assert_eq!(tamanho_do_espaco(0.0), "0 B");
        assert_eq!(tamanho_do_espaco(512.0), "512 B");
        assert_eq!(tamanho_do_espaco(52_428_800.0), "50.0 MB");
        assert_eq!(tamanho_do_espaco(1_610_612_736.0), "1.5 GB");
        assert_eq!(tamanho_do_espaco(-3.0), "0 B");
        assert_eq!(tamanho_do_espaco(f64::NAN), "0 B");
    }
}
