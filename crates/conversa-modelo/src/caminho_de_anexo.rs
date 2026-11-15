//! O que de um anexo pode virar caminho de arquivo (TODO 4.5, FC-403, DSK-31; doc 08 S45 e S4): o
//! identificador, aceito só como SHA-256 em hexadecimal minúsculo, e o nome que veio do servidor,
//! sanitizado.
//!
//! O servidor aceita qualquer texto de até 64 caracteres como identificador (S45) e o põe no nome
//! do objeto do MinIO: um conteúdo `..\..\x` viraria um caminho fora do cache (o FMX antigo fazia
//! isso, doc 04 #26). Por isso todo identificador vindo do servidor (o `conteudo` dos tipos 2 a 5,
//! o avatar, a galeria) passa por [`IdentificadorDeAnexo::validar`] antes de virar caminho, chave
//! do cache ou parâmetro de URL, e o download confere o SHA-256 do arquivo contra ele.
//!
//! O nome do anexo (`nome`) nunca entra no caminho do cache. Quem salva com ele (o "Baixar", 4.10)
//! passa por [`nome_de_arquivo_seguro`].

use std::error::Error;
use std::fmt;

/// O tamanho do identificador: o SHA-256 em hexadecimal.
pub const TAMANHO_DO_IDENTIFICADOR: usize = 64;

/// O maior anexo que o servidor aceita (1 GiB, doc 01 §8.2; acima, o `PUT /anexo` dá 400 "Arquivo
/// muito grande!"). O limite único do app: o envio recusa antes de ler o arquivo (4.2), a faixa do
/// campo deixa de fora (4.3), e o download que passa disso não é um anexo do Conversa (4.5).
pub const TAMANHO_MAXIMO_DO_ANEXO: u64 = 1024 * 1024 * 1024;

/// O nome de quando o do servidor não sobra nada.
pub const NOME_PADRAO_DO_ARQUIVO: &str = "arquivo";

/// Até quantos caracteres o nome sanitizado tem (o Windows aceita 255 por parte do caminho; a
/// folga é para o "(2)" de um nome repetido e para pastas fundas).
const MAXIMO_DO_NOME: usize = 150;

/// Um identificador de anexo validado: 64 caracteres de `0-9a-f` (`^[0-9a-f]{64}$`, S45). Só
/// existe pelo [`IdentificadorDeAnexo::validar`]. O `Debug` mostra só o começo: o identificador
/// inteiro dá a URL do anexo a qualquer conta (S4) e é o conteúdo da mensagem.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdentificadorDeAnexo(String);

/// O identificador não é um SHA-256 em hexadecimal minúsculo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentificadorInvalido;

impl fmt::Display for IdentificadorInvalido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("identificador de anexo inválido (só 64 caracteres de 0-9 e a-f)")
    }
}

impl Error for IdentificadorInvalido {}

impl IdentificadorDeAnexo {
    /// Aceita só `^[0-9a-f]{64}$`: nada de maiúsculas, espaços, barras, pontos nem quebra de
    /// linha.
    pub fn validar(texto: &str) -> Result<Self, IdentificadorInvalido> {
        if e_identificador_valido(texto) {
            Ok(Self(texto.to_owned()))
        } else {
            Err(IdentificadorInvalido)
        }
    }

    /// O identificador inteiro: o nome do arquivo no cache, o parâmetro do `GET /anexo`.
    pub fn como_texto(&self) -> &str {
        &self.0
    }

    /// Os 8 primeiros caracteres, para o registro (o inteiro não vai: ver o tipo).
    pub fn resumo(&self) -> &str {
        self.0.get(..8).unwrap_or_default()
    }
}

impl fmt::Debug for IdentificadorDeAnexo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "IdentificadorDeAnexo({}…)", self.resumo())
    }
}

/// `texto` casa com `^[0-9a-f]{64}$`.
pub fn e_identificador_valido(texto: &str) -> bool {
    texto.len() == TAMANHO_DO_IDENTIFICADOR && texto.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Os caracteres que não vão num nome de arquivo do Windows: os da sintaxe dos caminhos (o `:`
/// também abriria um *stream* alternativo, como o `Zone.Identifier`).
const PROIBIDOS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// Os nomes de aparelho do Windows: `CON.txt` não é um arquivo, em pasta nenhuma.
const RESERVADOS: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "COM¹", "COM²",
    "COM³", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9", "LPT¹", "LPT²", "LPT³",
];

/// O `nome` que veio do servidor, pronto para ser o nome de um arquivo no Windows (≈ K
/// `nomeSeguro`, com as regras do Windows):
/// - só a última parte (um nome com barras não sobe nem desce pastas);
/// - os caracteres de controle, os de direção do texto (que disfarçam a extensão, como em
///   `foto` + U+202E + `gpj.exe`, que aparece como `fotoexe.jpg`) e os proibidos viram `_`;
/// - sem os espaços do começo e sem os pontos e espaços do fim (o Windows os tira, e `.`/`..` são
///   pastas);
/// - o nome de aparelho (`CON`, `NUL.txt`, `com1.log`) ganha um `_` na frente;
/// - até 150 caracteres, cortando o nome e mantendo a extensão;
/// - o que não sobra nada vira [`NOME_PADRAO_DO_ARQUIVO`].
pub fn nome_de_arquivo_seguro(nome: &str) -> String {
    let ultima = nome.rsplit(['/', '\\']).next().unwrap_or_default();
    let trocado: String = ultima
        .chars()
        .map(|c| {
            if c.is_control() || e_de_direcao(c) || PROIBIDOS.contains(&c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let aparado = aparar(&trocado);
    if aparado.is_empty() {
        return NOME_PADRAO_DO_ARQUIVO.to_owned();
    }
    let nome = if e_reservado(aparado) {
        format!("_{aparado}")
    } else {
        aparado.to_owned()
    };
    cortar(&nome)
}

/// Sem os espaços do começo e sem os pontos e espaços do fim.
fn aparar(nome: &str) -> &str {
    nome.trim_start().trim_end_matches(['.', ' '])
}

/// As marcas invisíveis de direção do texto (LRM, RLM, os *embeddings*, os *overrides* e os
/// *isolates*).
fn e_de_direcao(c: char) -> bool {
    matches!(c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// O nome antes do primeiro ponto é um nome de aparelho (sem diferenciar maiúsculas).
fn e_reservado(nome: &str) -> bool {
    let base = nome.split('.').next().unwrap_or_default().trim_end();
    RESERVADOS.iter().any(|reservado| reservado.eq_ignore_ascii_case(base))
}

/// Até [`MAXIMO_DO_NOME`] caracteres: corta o nome e mantém a extensão (se ela for curta).
fn cortar(nome: &str) -> String {
    if nome.chars().count() <= MAXIMO_DO_NOME {
        return nome.to_owned();
    }
    let (base, extensao) = match nome.rsplit_once('.') {
        Some((base, extensao)) if !base.is_empty() && extensao.chars().count() <= 10 => (base, Some(extensao)),
        _ => (nome, None),
    };
    let cabe = MAXIMO_DO_NOME - extensao.map_or(0, |e| e.chars().count() + 1);
    let base: String = base.chars().take(cabe).collect();
    let base = aparar(&base);
    let base = if base.is_empty() { NOME_PADRAO_DO_ARQUIVO } else { base };
    match extensao {
        Some(extensao) => format!("{base}.{extensao}"),
        None => base.to_owned(),
    }
}

/// As extensões que rodam ou instalam algo quando a pessoa abre o arquivo (TODO 4.10, DSK-31): o
/// "Baixar" pede confirmação, e o "Arquivo salvo" não oferece o "Abrir". A base é a lista de alto
/// risco do Gerenciador de Anexos do Windows, com os *scripts* e os pacotes de hoje (PowerShell,
/// MSIX, imagens de disco que montam e escondem a marca da internet).
pub const EXTENSOES_PERIGOSAS: &[&str] = &[
    "ade",
    "adp",
    "app",
    "appinstaller",
    "application",
    "appref-ms",
    "appx",
    "appxbundle",
    "bas",
    "bat",
    "cer",
    "chm",
    "cmd",
    "com",
    "cpl",
    "crt",
    "csh",
    "dll",
    "exe",
    "fxp",
    "gadget",
    "hlp",
    "hta",
    "img",
    "inf",
    "ins",
    "iso",
    "isp",
    "its",
    "jar",
    "js",
    "jse",
    "ksh",
    "lnk",
    "mad",
    "maf",
    "mag",
    "mam",
    "maq",
    "mar",
    "mas",
    "mat",
    "mau",
    "mav",
    "maw",
    "mda",
    "mdb",
    "mde",
    "mdt",
    "mdw",
    "mdz",
    "msc",
    "msh",
    "msi",
    "msix",
    "msixbundle",
    "msp",
    "mst",
    "ocx",
    "ops",
    "pcd",
    "pif",
    "plg",
    "prf",
    "prg",
    "ps1",
    "ps1xml",
    "ps2",
    "ps2xml",
    "psc1",
    "psc2",
    "psd1",
    "psm1",
    "pst",
    "reg",
    "scf",
    "scr",
    "sct",
    "settingcontent-ms",
    "shb",
    "shs",
    "sys",
    "tmp",
    "url",
    "vb",
    "vbe",
    "vbp",
    "vbs",
    "vhd",
    "vhdx",
    "vsmacros",
    "vss",
    "vst",
    "vsw",
    "ws",
    "wsc",
    "wsf",
    "wsh",
    "xbap",
    "xll",
];

/// O arquivo `nome` roda ou instala algo ao ser aberto (a extensão, sem diferenciar maiúsculas,
/// está em [`EXTENSOES_PERIGOSAS`]). Vale para o nome já sanitizado: o `virus.exe.` do servidor
/// vira `virus.exe` no disco.
pub fn extensao_perigosa(nome: &str) -> bool {
    let extensao = nome
        .rsplit(['/', '\\'])
        .next()
        .and_then(|arquivo| arquivo.rsplit_once('.'))
        .map(|(_, extensao)| extensao.trim().to_ascii_lowercase())
        .unwrap_or_default();
    !extensao.is_empty() && EXTENSOES_PERIGOSAS.contains(&extensao.as_str())
}

/// O `nome` da `vez`-ésima tentativa de não repetir um arquivo que já existe na pasta (como o
/// Explorer): o próprio nome na 0, e `relatorio (1).pdf`, `relatorio (2).pdf`… depois. O número
/// vai antes da última extensão; o nome que começa com ponto (`.config`) não tem extensão.
pub fn nome_sem_repetir(nome: &str, vez: u32) -> String {
    if vez == 0 {
        return nome.to_owned();
    }
    match nome.rsplit_once('.') {
        Some((base, extensao)) if !base.is_empty() => format!("{base} ({vez}).{extensao}"),
        _ => format!("{nome} ({vez})"),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_extensao_que_roda_algo_e_perigosa() {
        for nome in [
            "setup.exe",
            "FOTO.JPG.EXE",
            "atalho.lnk",
            "script.ps1",
            "pacote.msix",
            "disco.iso",
            r"pasta\x.bat",
            "x.Vbs",
        ] {
            assert!(extensao_perigosa(nome), "{nome}");
        }
        for nome in [
            "relatorio.pdf",
            "foto.jpg",
            "exe",
            "planilha.xlsx",
            "notas.txt",
            "sem_extensao",
            ".exe.txt",
            "",
        ] {
            assert!(!extensao_perigosa(nome), "{nome}");
        }
        // O nome sanitizado perde o ponto do fim, e aí a extensão aparece.
        assert!(extensao_perigosa(&nome_de_arquivo_seguro("virus.exe. . ")));
    }

    #[test]
    fn o_nome_repetido_ganha_o_numero_antes_da_extensao() {
        assert_eq!(nome_sem_repetir("relatorio.pdf", 0), "relatorio.pdf");
        assert_eq!(nome_sem_repetir("relatorio.pdf", 1), "relatorio (1).pdf");
        assert_eq!(nome_sem_repetir("copia.tar.gz", 2), "copia.tar (2).gz");
        assert_eq!(nome_sem_repetir("LEIAME", 3), "LEIAME (3)");
        assert_eq!(nome_sem_repetir(".config", 1), ".config (1)");
    }

    const VALIDO: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

    #[test]
    fn o_maior_anexo_e_o_do_servidor() {
        // O `TAMANHO_MAXIMO` do `src/anexos.ts` do servidor: 1 GiB, não 1 GB.
        assert_eq!(TAMANHO_MAXIMO_DO_ANEXO, 1_073_741_824);
    }

    #[test]
    fn so_o_sha256_em_hexadecimal_minusculo_e_aceito() {
        let identificador = IdentificadorDeAnexo::validar(VALIDO).expect("válido");
        assert_eq!(identificador.como_texto(), VALIDO);
        assert_eq!(identificador.resumo(), "9f86d081");
        let recusados = [
            String::new(),
            r"..\..\x".to_owned(),
            "../../x".to_owned(),
            r"C:\Windows\x".to_owned(),
            VALIDO.to_uppercase(),
            VALIDO[..63].to_owned(),
            format!("{VALIDO}0"),
            format!("{VALIDO}\n"),
            format!(" {}", &VALIDO[1..]),
            format!("{}g", &VALIDO[..63]),
            format!("{}z", &VALIDO[..63]),
            format!("{}.", &VALIDO[..63]),
            format!("{}/", &VALIDO[..63]),
            // 64 bytes, mas não 64 caracteres de 0-9a-f.
            format!("{}é", &VALIDO[..62]),
            "%2e%2e%2f".repeat(7) + "x",
        ];
        for texto in &recusados {
            assert_eq!(
                IdentificadorDeAnexo::validar(texto),
                Err(IdentificadorInvalido),
                "{texto:?}"
            );
            assert!(!e_identificador_valido(texto), "{texto:?}");
        }
    }

    #[test]
    fn o_debug_do_identificador_mostra_so_o_comeco() {
        let identificador = IdentificadorDeAnexo::validar(VALIDO).expect("válido");
        let texto = format!("{identificador:?}");
        assert_eq!(texto, "IdentificadorDeAnexo(9f86d081…)");
        assert!(!texto.contains(&VALIDO[8..]));
    }

    #[test]
    fn o_nome_fica_so_com_a_ultima_parte_e_sem_o_que_o_windows_recusa() {
        let casos = [
            ("Relatório final.pdf", "Relatório final.pdf"),
            (r"..\..\Windows\System32\x.dll", "x.dll"),
            ("../../.ssh/authorized_keys", "authorized_keys"),
            ("pasta/sub\\foto.jpg", "foto.jpg"),
            ("a<b>c:d\"e|f?g*h.txt", "a_b_c_d_e_f_g_h.txt"),
            ("nota.txt:Zone.Identifier", "nota.txt_Zone.Identifier"),
            ("linha\nquebrada\t.txt", "linha_quebrada_.txt"),
            ("foto\u{202E}gpj.exe", "foto_gpj.exe"),
            ("  espaços na frente.txt", "espaços na frente.txt"),
            ("termina com ponto. . .", "termina com ponto"),
            ("CON", "_CON"),
            ("nul.txt", "_nul.txt"),
            ("Com1.log", "_Com1.log"),
            ("LPT9 .tar.gz", "_LPT9 .tar.gz"),
            ("CONSOLE.txt", "CONSOLE.txt"),
            ("", NOME_PADRAO_DO_ARQUIVO),
            ("..", NOME_PADRAO_DO_ARQUIVO),
            ("pasta/", NOME_PADRAO_DO_ARQUIVO),
            (" . ", NOME_PADRAO_DO_ARQUIVO),
        ];
        for (nome, esperado) in casos {
            assert_eq!(nome_de_arquivo_seguro(nome), esperado, "{nome:?}");
        }
    }

    #[test]
    fn o_nome_comprido_e_cortado_mantendo_a_extensao() {
        let longo = format!("{}.docx", "á".repeat(400));
        let cortado = nome_de_arquivo_seguro(&longo);
        assert_eq!(cortado.chars().count(), MAXIMO_DO_NOME);
        assert!(cortado.ends_with(".docx"), "{cortado}");
        let sem_extensao = "b".repeat(300);
        assert_eq!(nome_de_arquivo_seguro(&sem_extensao), "b".repeat(MAXIMO_DO_NOME));
        // Uma "extensão" comprida não é extensão: corta tudo junto.
        let ponto_no_meio = format!("a.{}", "c".repeat(300));
        assert_eq!(nome_de_arquivo_seguro(&ponto_no_meio).chars().count(), MAXIMO_DO_NOME);
        // O corte não deixa ponto nem espaço no fim do nome.
        let com_espacos = format!("{} {}.pdf", "d".repeat(145), "e".repeat(20));
        let cortado = nome_de_arquivo_seguro(&com_espacos);
        assert!(!cortado.contains(" .pdf"), "{cortado}");
        assert!(cortado.ends_with(".pdf"), "{cortado}");
    }
}
