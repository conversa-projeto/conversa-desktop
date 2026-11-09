use time::OffsetDateTime;
use time::format_description::BorrowedFormatItem;
use time::macros::format_description;

use crate::Sigilo;

/// `2026-10-31 15:46:12.345 -03:00`: o fuso fica em cada linha (o computador pode trocar de fuso).
const FORMATO_MOMENTO: &[BorrowedFormatItem<'static>] = format_description!(
    "[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3] [offset_hour sign:mandatory]:[offset_minute]"
);

/// Onde fica a letra do nível: logo depois do momento (30 caracteres) e de um espaço.
const POSICAO_NIVEL: usize = 31;

/// O nível de uma entrada, com a letra do logcat que o Kotlin também usa no arquivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nivel {
    /// `V`: o `TRACE` do `tracing` (não vai para o arquivo; a camada guarda do `DEBUG` para cima).
    Detalhe,
    /// `D`
    Depuracao,
    /// `I`
    Informacao,
    /// `W`
    Aviso,
    /// `E`
    Erro,
    /// `A`: o app parou por um erro não tratado (*panic*).
    Falha,
}

impl Nivel {
    pub fn letra(self) -> char {
        match self {
            Nivel::Detalhe => 'V',
            Nivel::Depuracao => 'D',
            Nivel::Informacao => 'I',
            Nivel::Aviso => 'W',
            Nivel::Erro => 'E',
            Nivel::Falha => 'A',
        }
    }
}

impl From<&tracing::Level> for Nivel {
    fn from(nivel: &tracing::Level) -> Self {
        match *nivel {
            tracing::Level::TRACE => Nivel::Detalhe,
            tracing::Level::DEBUG => Nivel::Depuracao,
            tracing::Level::INFO => Nivel::Informacao,
            tracing::Level::WARN => Nivel::Aviso,
            tracing::Level::ERROR => Nivel::Erro,
        }
    }
}

/// Uma entrada do registro: `momento N/area [thread] mensagem`. A mensagem passa pelo [`Sigilo`];
/// uma mensagem com várias linhas (a pilha de um erro) continua nas linhas seguintes, como veio.
pub fn linha_do_registro(
    momento: OffsetDateTime,
    nivel: Nivel,
    area: Option<&str>,
    thread: &str,
    mensagem: &str,
    sigilo: &Sigilo,
) -> String {
    let momento = momento.format(FORMATO_MOMENTO).unwrap_or_else(|_| momento.to_string());
    format!(
        "{momento} {}/{} [{}] {}",
        nivel.letra(),
        area.unwrap_or("-"),
        nome_curto_da_thread(thread),
        sigilo.esconder(mensagem)
    )
}

/// O nome da thread até o primeiro espaço, com no máximo 32 caracteres (há bibliotecas que põem o
/// endereço no nome da thread).
fn nome_curto_da_thread(nome: &str) -> String {
    nome.split(' ').next().unwrap_or_default().chars().take(32).collect()
}

/// Uma entrada lida do arquivo, para a tela do registro (Etapa 8). `texto` é o que vem depois do nível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntradaDoRegistro {
    pub momento: String,
    pub nivel: char,
    pub texto: String,
}

/// A linha começa uma entrada (e não é a continuação da pilha de um erro)?
pub fn comeca_entrada(linha: &str) -> bool {
    partes_da_entrada(linha).is_some()
}

fn partes_da_entrada(linha: &str) -> Option<EntradaDoRegistro> {
    let b = linha.as_bytes();
    let formato = b.len() > POSICAO_NIVEL + 1
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b' '
        && b[13] == b':'
        && b[POSICAO_NIVEL + 1] == b'/';
    if !formato {
        return None;
    }
    let momento = linha.get(..POSICAO_NIVEL - 1)?;
    let nivel = linha.get(POSICAO_NIVEL..POSICAO_NIVEL + 1)?.chars().next()?;
    let texto = linha.get(POSICAO_NIVEL + 2..)?;
    Some(EntradaDoRegistro {
        momento: momento.to_string(),
        nivel,
        texto: texto.to_string(),
    })
}

/// Agrupa as linhas em entradas: as de continuação vão para a entrada de cima. As que sobram no
/// começo (o corte pegou o meio de uma pilha) viram uma entrada sem momento.
pub fn agrupar_entradas(linhas: &[String]) -> Vec<EntradaDoRegistro> {
    let mut entradas: Vec<EntradaDoRegistro> = Vec::new();
    for linha in linhas {
        if let Some(entrada) = partes_da_entrada(linha) {
            entradas.push(entrada);
        } else if let Some(ultima) = entradas.last_mut() {
            ultima.texto.push('\n');
            ultima.texto.push_str(linha);
        } else {
            entradas.push(EntradaDoRegistro {
                momento: String::new(),
                nivel: '?',
                texto: linha.clone(),
            });
        }
    }
    entradas
}

#[cfg(test)]
mod testes {
    use super::*;
    use time::macros::datetime;

    const MOMENTO: OffsetDateTime = datetime!(2026-10-31 15:46:12.345 -03:00);

    #[test]
    fn linha_com_momento_fuso_nivel_area_e_thread_curta() {
        let sigilo = Sigilo::new();
        let linha = linha_do_registro(
            MOMENTO,
            Nivel::Informacao,
            Some("rede::http"),
            "tokio-runtime-worker https://10.0.5.78/api/...",
            "GET /api/conversas → 200",
            &sigilo,
        );
        assert_eq!(
            linha,
            "2026-10-31 15:46:12.345 -03:00 I/rede::http [tokio-runtime-worker] GET /api/conversas → 200"
        );
        assert_eq!(
            linha_do_registro(MOMENTO, Nivel::Erro, None, "main", "x", &sigilo),
            "2026-10-31 15:46:12.345 -03:00 E/- [main] x"
        );
    }

    #[test]
    fn a_mensagem_passa_pelo_sigilo() {
        let sigilo = Sigilo::new();
        sigilo.guardar("token", Some("abc123def456"));
        let linha = linha_do_registro(
            MOMENTO,
            Nivel::Aviso,
            Some("sessao"),
            "main",
            "token abc123def456",
            &sigilo,
        );
        assert!(linha.ends_with("W/sessao [main] token ***"), "{linha}");
    }

    #[test]
    fn agrupa_a_pilha_do_erro_na_entrada_de_cima() {
        let sigilo = Sigilo::new();
        let linhas = vec![
            "   3: conversa::sobra".to_string(),
            linha_do_registro(MOMENTO, Nivel::Aviso, Some("envio"), "w", "falhou", &sigilo),
            "erro de rede: x".to_string(),
            "   0: conversa_dados::envio".to_string(),
            linha_do_registro(MOMENTO, Nivel::Depuracao, Some("sync"), "w", "ok", &sigilo),
        ];

        let entradas = agrupar_entradas(&linhas);

        assert_eq!(entradas.len(), 3);
        assert_eq!(entradas[0].nivel, '?');
        assert_eq!(
            entradas[1],
            EntradaDoRegistro {
                momento: "2026-10-31 15:46:12.345 -03:00".into(),
                nivel: 'W',
                texto: "envio [w] falhou\nerro de rede: x\n   0: conversa_dados::envio".into(),
            }
        );
        assert_eq!(entradas[2].texto, "sync [w] ok");
    }

    #[test]
    fn uma_linha_com_acento_no_lugar_do_momento_nao_quebra_a_leitura() {
        assert!(!comeca_entrada("2026-1á-31 15:46:12.345 -03:00 I/x [m] y"));
        assert!(!comeca_entrada("curta"));
        assert!(!comeca_entrada(""));
    }
}
