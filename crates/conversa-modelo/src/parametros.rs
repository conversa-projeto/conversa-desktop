//! Os parâmetros do sistema (TODO 8.11 e 8.17, FC-808, FC-812, CFG-07; doc 01 §13.2; W
//! `components/ConfiguracaoSistema.vue`; K `feature/config` `SistemaTela.kt`): valem para todos os
//! usuários e entram em vigor ao salvar. As regras puras ficam aqui; quem lê e grava é o
//! `AdministracaoRepositorio` do `conversa-dados`.
//!
//! - **Só o que mudou vai** (o `alteracao` do web): cada campo diferente do que o servidor mandou.
//! - **A chave do Firebase e os tokens só são gravados**: o servidor nunca os devolve (só o
//!   "configurado"); em branco mantém o salvo, "Remover o token" manda `""` (só os dois tokens).
//!   Ficam num [`Segredo`]: o `Debug` não mostra, e nada deles vai ao registro.

use crate::Segredo;

/// O que o servidor tem (`GET /parametros` e a resposta do `PATCH`), com os textos vazios no
/// lugar do `null`. Sem a chave e sem os tokens: só se estão configurados.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParametrosDoSistema {
    pub cadastro_aberto: bool,
    pub fcm_project_id: String,
    pub fcm_client_email: String,
    pub fcm_chave_configurada: bool,
    pub turn_forcar_relay: bool,
    pub gravacao_dias: i32,
    pub transcritor_url: String,
    pub transcritor_idioma: String,
    pub s3_bucket: String,
    pub ia_url: String,
    pub ia_modelo: String,
    pub ia_token_configurado: bool,
    pub ia_modelo_embeddings: String,
    pub ia_embeddings_url: String,
    pub ia_embeddings_token_configurado: bool,
}

/// O que fazer com um token salvo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum MudancaDoToken {
    /// Em branco: fica o salvo.
    #[default]
    Manter,
    /// O digitado (não vazio).
    Trocar(Segredo),
    /// "Remover o token": vai `""`.
    Remover,
}

impl MudancaDoToken {
    /// O que a tela tem: o digitado vale mais que o "Remover" (como o web).
    pub fn da_tela(digitado: &str, remover: bool) -> Self {
        if !digitado.trim().is_empty() {
            Self::Trocar(Segredo::new(digitado))
        } else if remover {
            Self::Remover
        } else {
            Self::Manter
        }
    }

    fn para_o_servidor(&self) -> Option<Segredo> {
        match self {
            Self::Manter => None,
            Self::Trocar(token) => Some(token.clone()),
            Self::Remover => Some(Segredo::default()),
        }
    }
}

/// O que a pessoa digitou nos campos que nunca voltam.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SegredosDigitados {
    /// A chave privada nova do Firebase (em branco: fica a salva; não se remove).
    pub chave_fcm: String,
    pub token_ia: MudancaDoToken,
    pub token_embeddings: MudancaDoToken,
}

/// O `PATCH /parametros`: só os campos alterados (`None` não vai).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AlteracaoDosParametros {
    pub cadastro_aberto: Option<bool>,
    pub fcm_project_id: Option<String>,
    pub fcm_client_email: Option<String>,
    pub fcm_private_key: Option<Segredo>,
    pub turn_forcar_relay: Option<bool>,
    pub gravacao_dias: Option<i32>,
    pub transcritor_url: Option<String>,
    pub transcritor_idioma: Option<String>,
    pub ia_url: Option<String>,
    pub ia_modelo: Option<String>,
    pub ia_token: Option<Segredo>,
    pub ia_modelo_embeddings: Option<String>,
    pub ia_embeddings_url: Option<String>,
    pub ia_embeddings_token: Option<Segredo>,
}

impl AlteracaoDosParametros {
    /// Nada mudou: o "Salvar" fica desligado.
    pub fn vazia(&self) -> bool {
        *self == Self::default()
    }
}

/// O valor novo, se mudou.
fn se_mudou<T: PartialEq + Clone>(original: &T, novo: &T) -> Option<T> {
    (original != novo).then(|| novo.clone())
}

/// O que vai ao servidor: os campos de `tela` diferentes do `original` e os segredos digitados.
pub fn alteracao(
    original: &ParametrosDoSistema,
    tela: &ParametrosDoSistema,
    segredos: &SegredosDigitados,
) -> AlteracaoDosParametros {
    AlteracaoDosParametros {
        cadastro_aberto: se_mudou(&original.cadastro_aberto, &tela.cadastro_aberto),
        fcm_project_id: se_mudou(&original.fcm_project_id, &tela.fcm_project_id),
        fcm_client_email: se_mudou(&original.fcm_client_email, &tela.fcm_client_email),
        fcm_private_key: (!segredos.chave_fcm.trim().is_empty()).then(|| Segredo::new(segredos.chave_fcm.clone())),
        turn_forcar_relay: se_mudou(&original.turn_forcar_relay, &tela.turn_forcar_relay),
        gravacao_dias: se_mudou(&original.gravacao_dias, &tela.gravacao_dias),
        transcritor_url: se_mudou(&original.transcritor_url, &tela.transcritor_url),
        transcritor_idioma: se_mudou(&original.transcritor_idioma, &tela.transcritor_idioma),
        ia_url: se_mudou(&original.ia_url, &tela.ia_url),
        ia_modelo: se_mudou(&original.ia_modelo, &tela.ia_modelo),
        ia_token: segredos.token_ia.para_o_servidor(),
        ia_modelo_embeddings: se_mudou(&original.ia_modelo_embeddings, &tela.ia_modelo_embeddings),
        ia_embeddings_url: se_mudou(&original.ia_embeddings_url, &tela.ia_embeddings_url),
        ia_embeddings_token: segredos.token_embeddings.para_o_servidor(),
    }
}

/// O maior número de dias das gravações (o `max` do campo do web).
pub const DIAS_NO_MAXIMO: i32 = 36_500;

/// Os dias das gravações digitados: de 0 (guarda para sempre) a [`DIAS_NO_MAXIMO`]; vazio é 0.
pub fn dias_do_texto(texto: &str) -> Option<i32> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Some(0);
    }
    texto
        .parse::<i32>()
        .ok()
        .filter(|dias| (0..=DIAS_NO_MAXIMO).contains(dias))
}

/// O rótulo do token salvo: "(configurado)", "(será removido)" ou "(sem token)" (o do web).
pub fn situacao_do_token(configurado: bool, remover: bool) -> &'static str {
    match (configurado, remover) {
        (true, true) => "(será removido)",
        (true, false) => "(configurado)",
        (false, _) => "(sem token)",
    }
}

/// O teste da IA (W `testarIa`): o que está na tela, antes de salvar; o token digitado, senão o
/// servidor usa o salvo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TesteDaIa {
    pub url: String,
    pub modelo: String,
    pub token: Option<Segredo>,
}

/// O teste dos embeddings (W `testarEmbeddings`): o endereço próprio (vazio, o da IA) e o token
/// digitado do servidor que responde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TesteDosEmbeddings {
    pub url: String,
    pub url_ia: String,
    pub modelo: String,
    pub token: Option<Segredo>,
}

/// O que um teste respondeu.
#[derive(Debug, Clone, PartialEq)]
pub enum ResultadoDoTeste {
    /// A IA respondeu, em `segundos`, com a `resposta` do modelo.
    IaFuncionando { segundos: f64, resposta: String },
    /// Os embeddings responderam, em `segundos`, com vetores de `dimensoes`.
    EmbeddingsFuncionando { segundos: f64, dimensoes: i64 },
    /// O erro (o do servidor ou o da rede).
    Falhou(String),
}

fn token_digitado(digitado: &str) -> Option<Segredo> {
    (!digitado.trim().is_empty()).then(|| Segredo::new(digitado))
}

/// O teste da IA com a `tela` (sem o endereço ou o modelo, nada: o botão fica desligado).
pub fn teste_da_ia(tela: &ParametrosDoSistema, token_ia: &str) -> Option<TesteDaIa> {
    if tela.ia_url.trim().is_empty() || tela.ia_modelo.trim().is_empty() {
        return None;
    }
    Some(TesteDaIa {
        url: tela.ia_url.clone(),
        modelo: tela.ia_modelo.clone(),
        token: token_digitado(token_ia),
    })
}

/// O teste dos embeddings com a `tela` (sem endereço nenhum ou sem o modelo, nada). Com endereço
/// próprio, vai o token digitado dos embeddings; sem, o da IA.
pub fn teste_dos_embeddings(
    tela: &ParametrosDoSistema,
    token_ia: &str,
    token_embeddings: &str,
) -> Option<TesteDosEmbeddings> {
    let proprio = tela.ia_embeddings_url.trim();
    if (proprio.is_empty() && tela.ia_url.trim().is_empty()) || tela.ia_modelo_embeddings.trim().is_empty() {
        return None;
    }
    Some(TesteDosEmbeddings {
        url: proprio.to_owned(),
        url_ia: tela.ia_url.clone(),
        modelo: tela.ia_modelo_embeddings.clone(),
        token: token_digitado(if proprio.is_empty() { token_ia } else { token_embeddings }),
    })
}

/// Os milissegundos em segundos com uma casa (o `toFixed(1)` do web).
pub fn segundos(milissegundos: i64) -> f64 {
    (milissegundos.max(0) as f64 / 100.0).round() / 10.0
}

#[cfg(test)]
mod testes {
    use super::*;

    fn do_servidor() -> ParametrosDoSistema {
        ParametrosDoSistema {
            transcritor_url: "http://transcritor:8000".into(),
            transcritor_idioma: "pt".into(),
            s3_bucket: "chat".into(),
            ia_url: "http://ia.local:1234/v1".into(),
            ia_modelo: "modelo-de-teste".into(),
            ia_token_configurado: true,
            ia_modelo_embeddings: "embeddings-de-teste".into(),
            ..ParametrosDoSistema::default()
        }
    }

    #[test]
    fn so_o_que_mudou_vai() {
        let original = do_servidor();
        let sem_mudanca = alteracao(&original, &original, &SegredosDigitados::default());
        assert!(sem_mudanca.vazia());

        let tela = ParametrosDoSistema {
            cadastro_aberto: true,
            gravacao_dias: 30,
            ia_modelo: "outro".into(),
            ..original.clone()
        };
        let mudou = alteracao(&original, &tela, &SegredosDigitados::default());
        assert_eq!(
            mudou,
            AlteracaoDosParametros {
                cadastro_aberto: Some(true),
                gravacao_dias: Some(30),
                ia_modelo: Some("outro".into()),
                ..AlteracaoDosParametros::default()
            }
        );
        assert!(!mudou.vazia());
    }

    #[test]
    fn os_segredos_so_vao_digitados_e_o_remover_manda_vazio() {
        let original = do_servidor();
        let segredos = SegredosDigitados {
            chave_fcm: "   ".into(),
            token_ia: MudancaDoToken::da_tela("", true),
            token_embeddings: MudancaDoToken::da_tela("token-novo", true),
        };
        let mudou = alteracao(&original, &original, &segredos);
        assert_eq!(mudou.fcm_private_key, None, "a chave em branco fica a salva");
        assert_eq!(mudou.ia_token, Some(Segredo::default()), "remover manda \"\"");
        assert_eq!(
            mudou.ia_embeddings_token.as_ref().map(Segredo::valor),
            Some("token-novo"),
            "o digitado vale mais que o remover"
        );
        assert!(!format!("{mudou:?}").contains("token-novo"), "o Debug não mostra");
        assert_eq!(MudancaDoToken::da_tela(" ", false), MudancaDoToken::Manter);
    }

    #[test]
    fn os_dias_das_gravacoes_de_zero_ao_maximo() {
        assert_eq!(dias_do_texto(""), Some(0));
        assert_eq!(dias_do_texto(" 30 "), Some(30));
        assert_eq!(dias_do_texto("36500"), Some(DIAS_NO_MAXIMO));
        assert_eq!(dias_do_texto("36501"), None);
        assert_eq!(dias_do_texto("-1"), None);
        assert_eq!(dias_do_texto("trinta"), None);
    }

    #[test]
    fn a_situacao_do_token_como_o_web() {
        assert_eq!(situacao_do_token(true, false), "(configurado)");
        assert_eq!(situacao_do_token(true, true), "(será removido)");
        assert_eq!(situacao_do_token(false, true), "(sem token)");
    }

    #[test]
    fn os_testes_com_o_que_esta_na_tela_e_o_token_certo() {
        let tela = do_servidor();
        let ia = teste_da_ia(&tela, "").expect("com endereço e modelo");
        assert_eq!(
            (ia.url.as_str(), ia.modelo.as_str(), ia.token),
            ("http://ia.local:1234/v1", "modelo-de-teste", None)
        );
        assert_eq!(
            teste_da_ia(&tela, "tk")
                .and_then(|t| t.token)
                .as_ref()
                .map(Segredo::valor),
            Some("tk")
        );
        let sem_modelo = ParametrosDoSistema {
            ia_modelo: " ".into(),
            ..tela.clone()
        };
        assert!(
            teste_da_ia(&sem_modelo, "").is_none(),
            "sem o modelo, o botão desligado"
        );

        // Sem endereço próprio, o token da IA; com, o dos embeddings.
        let mesmo = teste_dos_embeddings(&tela, "da-ia", "dos-embeddings").expect("com o da IA");
        assert_eq!(mesmo.url, "");
        assert_eq!(mesmo.token.as_ref().map(Segredo::valor), Some("da-ia"));
        let proprio = ParametrosDoSistema {
            ia_embeddings_url: "http://192.168.0.20:1234".into(),
            ..tela.clone()
        };
        let outro = teste_dos_embeddings(&proprio, "da-ia", "dos-embeddings").expect("com o próprio");
        assert_eq!(outro.url, "http://192.168.0.20:1234");
        assert_eq!(outro.token.as_ref().map(Segredo::valor), Some("dos-embeddings"));
        let sem_nada = ParametrosDoSistema {
            ia_url: String::new(),
            ..tela
        };
        assert!(teste_dos_embeddings(&sem_nada, "", "").is_none());
        assert!((segundos(1234) - 1.2).abs() < f64::EPSILON);
    }
}
