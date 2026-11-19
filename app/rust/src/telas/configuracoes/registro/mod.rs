//! A aba "Registro do app" das Configurações (TODO 8.3, FC-953 a parte P1, DSK-21; K
//! `feature/config` `RegistroTela.kt` + `RegistroTelaTest.kt`): as regras, sem os componentes.
//! Quem mexe no form (`forms/configuracoes/registro.json`) é o [`ligacao`].
//!
//! - **A leitura** ([`ler`]): as últimas [`MAXIMO_LINHAS`] linhas dos arquivos, agrupadas em
//!   entradas (a pilha de um erro fica na entrada dela), no máximo [`MAXIMO_ENTRADAS`], a mais nova
//!   em cima; o dia do arquivo mais antigo e o tamanho de todos. Lê o disco: fora da thread da tela.
//! - **O filtro** "Só avisos e erros": os níveis `W`, `E` e `A` ([`eh_problema`]).
//! - **O diagnóstico** ([`diagnostico`]): o app, o sistema, o servidor, o período do registro e as
//!   últimas entradas (as do filtro), da mais antiga à mais nova, para colar numa conversa com quem
//!   vai investigar. O texto inteiro passa pelo [`Sigilo`] no fim (os segredos em uso, o `Bearer`,
//!   as chaves sensíveis), além do que cada linha já passou ao ser gravada: nada de token, senha
//!   nem conteúdo. Não leva o nome do computador.
//! - **Os textos curtos** do Kotlin: o momento ("31/10 15:46:12") e o tamanho ("121 B", "55 kB",
//!   "4,1 MB").

pub mod ligacao;

use conversa_registro::{ArquivosDoRegistro, EntradaDoRegistro, Sigilo, agrupar_entradas};
use time::Date;

/// As linhas lidas para a tela: o bastante para ela (a pasta tem tudo; K `MAXIMO_LINHAS`).
pub const MAXIMO_LINHAS: usize = 4_000;
/// As entradas à mostra, no máximo (K `MAXIMO_ENTRADAS`; o texto do form diz "1.500").
pub const MAXIMO_ENTRADAS: usize = 1_500;
/// As entradas que vão no diagnóstico (as mais recentes do filtro).
pub const MAXIMO_NO_DIAGNOSTICO: usize = 300;

/// O que a aba mostra, lido dos arquivos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeituraDoRegistro {
    /// As entradas, a mais nova primeiro, já sem os segredos guardados.
    pub entradas: Vec<EntradaDoRegistro>,
    /// O dia do arquivo mais antigo (nenhum arquivo: `None`).
    pub desde: Option<Date>,
    /// O tamanho de todos os arquivos, em bytes.
    pub tamanho: u64,
}

/// Lê o registro (disco: fora da thread da tela). O texto de cada entrada passa pelo `sigilo` de
/// novo: a tela também não mostra um segredo que tenha escapado da gravação.
pub fn ler(arquivos: &ArquivosDoRegistro, sigilo: &Sigilo) -> LeituraDoRegistro {
    let linhas = arquivos.ultimas_linhas(MAXIMO_LINHAS);
    let mut entradas = agrupar_entradas(&linhas);
    let sobra = entradas.len().saturating_sub(MAXIMO_ENTRADAS);
    entradas.drain(..sobra);
    entradas.reverse();
    for entrada in &mut entradas {
        entrada.texto = sigilo.esconder(&entrada.texto);
    }
    let lista = arquivos.lista();
    LeituraDoRegistro {
        entradas,
        desde: lista.first().map(|a| a.dia),
        tamanho: arquivos.tamanho_total(),
    }
}

/// Aviso, erro ou falha (o app parou): o que o "Só avisos e erros" deixa.
pub fn eh_problema(entrada: &EntradaDoRegistro) -> bool {
    matches!(entrada.nivel, 'W' | 'E' | 'A')
}

/// As entradas que a lista mostra, na ordem dela (a mais nova primeiro).
pub fn visiveis(entradas: &[EntradaDoRegistro], so_problemas: bool) -> Vec<EntradaDoRegistro> {
    entradas
        .iter()
        .filter(|e| !so_problemas || eh_problema(e))
        .cloned()
        .collect()
}

/// "2026-10-31 15:46:12.345 -03:00" → "31/10 15:46:12" (o que não tem esse formato fica como veio).
pub fn momento_curto(momento: &str) -> String {
    match (momento.get(8..10), momento.get(5..7), momento.get(11..19)) {
        (Some(dia), Some(mes), Some(hora)) if momento.len() >= 19 => format!("{dia}/{mes} {hora}"),
        _ => momento.to_owned(),
    }
}

/// "121 B", "55 kB", "4,1 MB" (abaixo de 1 kB, em bytes: logo depois do Apagar, "0 kB" parecia
/// vazio; K `tamanhoLegivel`).
pub fn tamanho_legivel(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    if bytes < KB {
        format!("{bytes} B")
    } else if bytes < MB {
        format!("{} kB", (bytes as f64 / KB as f64).round())
    } else {
        format!("{:.1} MB", bytes as f64 / MB as f64).replace('.', ",")
    }
}

/// "15/11/2026" (o dia do arquivo mais antigo).
pub fn dia_curto(dia: Date) -> String {
    format!("{:02}/{:02}/{}", dia.day(), u8::from(dia.month()), dia.year())
}

/// O texto de uma linha da lista: o momento curto, o nível e o resto da entrada (a pilha de um
/// erro segue nas linhas de baixo).
pub fn texto_da_entrada(entrada: &EntradaDoRegistro) -> String {
    if entrada.momento.is_empty() {
        return entrada.texto.clone();
    }
    format!(
        "{} {} {}",
        momento_curto(&entrada.momento),
        entrada.nivel,
        entrada.texto
    )
}

/// As linhas de texto de uma entrada (a altura da linha na lista).
pub fn linhas_da_entrada(entrada: &EntradaDoRegistro) -> usize {
    entrada.texto.lines().count().max(1)
}

/// O que vai no começo do diagnóstico, juntado ao abrir a aba (fora da thread da tela).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CabecalhoDoDiagnostico {
    /// A versão do app (`0.1.0`).
    pub versao: String,
    /// O sistema e a versão dele (`Windows 10.0.22621`).
    pub sistema: String,
    /// O endereço do servidor salvo (vazio: nenhum).
    pub servidor: String,
}

/// O diagnóstico para copiar: o cabeçalho, o período do registro e as últimas
/// [`MAXIMO_NO_DIAGNOSTICO`] entradas das `entradas` (a mais nova primeiro, como a lista; com
/// `so_problemas`, só os avisos e erros), da mais antiga à mais nova. Tudo passa pelo `sigilo`.
pub fn diagnostico(
    cabecalho: &CabecalhoDoDiagnostico,
    leitura: &LeituraDoRegistro,
    so_problemas: bool,
    sigilo: &Sigilo,
) -> String {
    let mut texto = String::from("Diagnóstico do Conversa\n");
    texto.push_str(&format!("App: Conversa {}\n", cabecalho.versao));
    texto.push_str(&format!("Sistema: {}\n", cabecalho.sistema));
    let servidor = if cabecalho.servidor.is_empty() {
        "(nenhum)"
    } else {
        cabecalho.servidor.as_str()
    };
    texto.push_str(&format!("Servidor: {servidor}\n"));
    match leitura.desde {
        Some(desde) => texto.push_str(&format!(
            "Registro: desde {} · {}\n",
            dia_curto(desde),
            tamanho_legivel(leitura.tamanho)
        )),
        None => texto.push_str("Registro: vazio\n"),
    }
    let escolhidas: Vec<&EntradaDoRegistro> = leitura
        .entradas
        .iter()
        .filter(|e| !so_problemas || eh_problema(e))
        .take(MAXIMO_NO_DIAGNOSTICO)
        .collect();
    let filtro = if so_problemas { " (só avisos e erros)" } else { "" };
    texto.push_str(&format!(
        "Entradas: as {} mais recentes{filtro}, da mais antiga à mais nova\n\n",
        escolhidas.len()
    ));
    for entrada in escolhidas.into_iter().rev() {
        if entrada.momento.is_empty() {
            texto.push_str(&entrada.texto);
        } else {
            texto.push_str(&format!("{} {} {}", entrada.momento, entrada.nivel, entrada.texto));
        }
        texto.push('\n');
    }
    sigilo.esconder(&texto)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn entrada(momento: &str, nivel: char, texto: &str) -> EntradaDoRegistro {
        EntradaDoRegistro {
            momento: momento.to_owned(),
            nivel,
            texto: texto.to_owned(),
        }
    }

    // K `RegistroTelaTest`: o tamanho em bytes abaixo de 1 kB.
    #[test]
    fn tamanho_em_bytes_abaixo_de_1_kb() {
        assert_eq!(tamanho_legivel(0), "0 B");
        assert_eq!(tamanho_legivel(121), "121 B");
        assert_eq!(tamanho_legivel(1023), "1023 B");
        assert_eq!(tamanho_legivel(1024), "1 kB");
        assert_eq!(tamanho_legivel(56_320), "55 kB");
        assert_eq!(tamanho_legivel(4_300_000), "4,1 MB");
    }

    // K `RegistroTelaTest`: o momento curto.
    #[test]
    fn momento_curto_como_o_kotlin() {
        assert_eq!(momento_curto("2026-10-31 15:46:12.345 -03:00"), "31/10 15:46:12");
        assert_eq!(momento_curto("curto"), "curto");
    }

    #[test]
    fn o_filtro_deixa_so_os_avisos_os_erros_e_as_falhas() {
        let entradas = vec![
            entrada("2026-11-15 10:00:03.000 -04:00", 'A', "app/main [main] parou"),
            entrada("2026-11-15 10:00:02.000 -04:00", 'E', "rede [tokio] falhou"),
            entrada("2026-11-15 10:00:01.000 -04:00", 'I', "app [main] abriu"),
            entrada("2026-11-15 10:00:00.000 -04:00", 'W', "dados [tokio] devagar"),
            entrada("2026-11-15 09:59:59.000 -04:00", 'D', "banco [tokio] leu"),
        ];
        assert_eq!(visiveis(&entradas, false), entradas);
        let niveis: Vec<char> = visiveis(&entradas, true).iter().map(|e| e.nivel).collect();
        assert_eq!(niveis, ['A', 'E', 'W']);
        assert_eq!(texto_da_entrada(&entradas[1]), "15/11 10:00:02 E rede [tokio] falhou");
        assert_eq!(texto_da_entrada(&entrada("", '?', "  at pilha")), "  at pilha");
        assert_eq!(linhas_da_entrada(&entrada("", 'E', "um\n  at dois\n  at tres")), 3);
    }

    #[test]
    fn o_diagnostico_vai_do_mais_antigo_ao_mais_novo_sem_os_segredos() {
        let sigilo = Sigilo::new();
        sigilo.guardar("token", Some("tok-123456-abcdef"));
        let leitura = LeituraDoRegistro {
            entradas: vec![
                entrada(
                    "2026-11-15 10:00:02.000 -04:00",
                    'E',
                    "rede [tokio] 401 com tok-123456-abcdef",
                ),
                entrada(
                    "2026-11-15 10:00:01.000 -04:00",
                    'I',
                    r#"sessao [tokio] {"senha":"s3gred0!"}"#,
                ),
                entrada(
                    "2026-11-15 10:00:00.000 -04:00",
                    'W',
                    "rede [tokio] Authorization: Bearer eyJabc.def",
                ),
            ],
            desde: Date::from_calendar_date(2026, time::Month::November, 13).ok(),
            tamanho: 56_320,
        };
        let cabecalho = CabecalhoDoDiagnostico {
            versao: "0.1.0".into(),
            sistema: "Windows 10.0.22621".into(),
            servidor: "https://conversa.exemplo:3000".into(),
        };
        let texto = diagnostico(&cabecalho, &leitura, false, &sigilo);
        assert!(texto.starts_with(
            "Diagnóstico do Conversa\nApp: Conversa 0.1.0\nSistema: Windows 10.0.22621\nServidor: https://conversa.exemplo:3000\nRegistro: desde 13/11/2026 · 55 kB\nEntradas: as 3 mais recentes, da mais antiga à mais nova\n\n"
        ), "{texto}");
        let w = texto.find(" W rede").expect("o aviso");
        let e = texto.find(" E rede").expect("o erro");
        assert!(w < e, "do mais antigo ao mais novo:\n{texto}");
        for segredo in ["tok-123456-abcdef", "s3gred0!", "eyJabc"] {
            assert!(!texto.contains(segredo), "{segredo} no diagnóstico:\n{texto}");
        }

        let so_problemas = diagnostico(&CabecalhoDoDiagnostico::default(), &leitura, true, &sigilo);
        assert!(so_problemas.contains("Servidor: (nenhum)\n"));
        assert!(
            so_problemas.contains("Entradas: as 2 mais recentes (só avisos e erros)"),
            "{so_problemas}"
        );
        assert!(!so_problemas.contains(" I sessao"));
        let vazio = diagnostico(&cabecalho, &LeituraDoRegistro::default(), false, &sigilo);
        assert!(
            vazio.contains("Registro: vazio\nEntradas: as 0 mais recentes"),
            "{vazio}"
        );
    }
}
