use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::Instant;

use conversa_modelo::{Relogio, RelogioDoSistema};
use time::format_description::BorrowedFormatItem;
use time::macros::format_description;
use time::{Date, Duration, OffsetDateTime, UtcOffset};

const FORMATO_DIA: &[BorrowedFormatItem<'static>] = format_description!("[year]-[month]-[day]");

/// Os limites do registro (os do Kotlin).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limites {
    /// Um dia passa para a parte seguinte (`AAAA-MM-DD.2.log`) ao chegar aqui.
    pub arquivo: u64,
    /// Teto para tudo junto: um laço de erros não enche o disco (sai o mais antigo).
    pub total: u64,
    /// Quantos dias guardar, contando hoje.
    pub dias: u32,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            arquivo: 5 * 1024 * 1024,
            total: 60 * 1024 * 1024,
            dias: 7,
        }
    }
}

/// Um arquivo do registro: o dia e a parte (um dia grande demais continua em `AAAA-MM-DD.2.log`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArquivoDoRegistro {
    pub caminho: PathBuf,
    pub dia: Date,
    pub parte: u32,
}

/// O fuso do computador no momento (o dia do arquivo é o dia local, como no Kotlin). Sem como saber
/// (alguns sistemas não deixam ler o fuso com várias threads), UTC.
pub fn fuso_local(momento: OffsetDateTime) -> UtcOffset {
    UtcOffset::local_offset_at(momento).unwrap_or(UtcOffset::UTC)
}

/// Os arquivos do registro, um por dia em `pasta` (`AAAA-MM-DD.log`), sem nada do Aylis
/// (≈ `ArquivosDoRegistro` do Kotlin). Guarda os últimos [`Limites::dias`], contando hoje; um dia
/// passa para a parte seguinte ao chegar em [`Limites::arquivo`], e o total nunca passa de
/// [`Limites::total`] (sai o mais antigo, nunca o aberto).
///
/// Quem escreve é a thread do [`Registro`](crate::Registro); um *panic* escreve da thread dele. Por
/// isso o arquivo aberto fica atrás de uma trava.
pub struct ArquivosDoRegistro {
    pasta: PathBuf,
    relogio: Arc<dyn Relogio>,
    fuso: fn(OffsetDateTime) -> UtcOffset,
    limites: Limites,
    aberto: Mutex<Aberto>,
}

#[derive(Default)]
struct Aberto {
    saida: Option<BufWriter<File>>,
    caminho: Option<PathBuf>,
    dia: Option<Date>,
    tamanho: u64,
}

impl ArquivosDoRegistro {
    pub fn new(
        pasta: PathBuf,
        relogio: Arc<dyn Relogio>,
        fuso: fn(OffsetDateTime) -> UtcOffset,
        limites: Limites,
    ) -> Self {
        Self {
            pasta,
            relogio,
            fuso,
            limites,
            aberto: Mutex::new(Aberto::default()),
        }
    }

    /// Com o relógio e o fuso do sistema e os limites padrão.
    pub fn do_sistema(pasta: PathBuf) -> Self {
        Self::new(pasta, Arc::new(RelogioDoSistema), fuso_local, Limites::default())
    }

    pub fn pasta(&self) -> &Path {
        &self.pasta
    }

    /// Agora, no fuso do computador (o momento de cada linha).
    pub fn agora_local(&self) -> OffsetDateTime {
        let agora = self.relogio.agora();
        agora.to_offset((self.fuso)(agora))
    }

    fn hoje(&self) -> Date {
        self.agora_local().date()
    }

    /// Acrescenta as linhas no arquivo de hoje e grava no disco. Um erro de disco descarta o lote:
    /// não há onde registrar a falha do próprio registro; o próximo lote tenta abrir de novo.
    pub fn escrever(&self, linhas: &[String]) {
        if linhas.is_empty() {
            return;
        }
        let mut aberto = self.trava();
        if self.escrever_aberto(&mut aberto, linhas).is_err() {
            fechar(&mut aberto);
        }
    }

    /// Como [`escrever`](Self::escrever), mas desiste (e devolve `false`) se o arquivo não ficar
    /// livre dentro do `prazo`. É o caminho do *panic*: se ele veio de dentro de uma gravação, a
    /// trava está com a própria thread, e esperar por ela pararia o app em vez de deixá-lo cair.
    pub fn escrever_sem_esperar(&self, linhas: &[String], prazo: std::time::Duration) -> bool {
        let fim = Instant::now() + prazo;
        let mut aberto = loop {
            match self.aberto.try_lock() {
                Ok(aberto) => break aberto,
                Err(TryLockError::Poisoned(envenenada)) => break envenenada.into_inner(),
                Err(TryLockError::WouldBlock) if Instant::now() < fim => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Err(TryLockError::WouldBlock) => return false,
            }
        };
        if !linhas.is_empty() && self.escrever_aberto(&mut aberto, linhas).is_err() {
            fechar(&mut aberto);
        }
        true
    }

    fn escrever_aberto(&self, aberto: &mut Aberto, linhas: &[String]) -> io::Result<()> {
        let hoje = self.hoje();
        if aberto.saida.is_none() || aberto.dia != Some(hoje) {
            self.abrir(aberto, hoje, false)?;
        }
        for linha in linhas {
            if aberto.tamanho >= self.limites.arquivo {
                self.abrir(aberto, hoje, true)?;
            }
            let saida = aberto
                .saida
                .as_mut()
                .ok_or_else(|| io::Error::other("arquivo do registro fechado"))?;
            saida.write_all(linha.as_bytes())?;
            saida.write_all(b"\n")?;
            aberto.tamanho += linha.len() as u64 + 1;
        }
        if let Some(saida) = aberto.saida.as_mut() {
            saida.flush()?;
        }
        Ok(())
    }

    fn abrir(&self, aberto: &mut Aberto, dia: Date, proxima_parte: bool) -> io::Result<()> {
        fechar(aberto);
        fs::create_dir_all(&self.pasta)?;
        let ultima = self.lista().into_iter().rev().find(|a| a.dia == dia);
        let caminho = match ultima {
            None => self.pasta.join(nome_do_arquivo(dia, 1)),
            Some(u) if proxima_parte || tamanho(&u.caminho) >= self.limites.arquivo => {
                self.pasta.join(nome_do_arquivo(dia, u.parte + 1))
            }
            Some(u) => u.caminho,
        };
        let arquivo = OpenOptions::new().create(true).append(true).open(&caminho)?;
        aberto.tamanho = arquivo.metadata().map(|m| m.len()).unwrap_or_default();
        aberto.saida = Some(BufWriter::new(arquivo));
        aberto.caminho = Some(caminho);
        aberto.dia = Some(dia);
        self.limpar_antigos_aberto(aberto);
        Ok(())
    }

    /// Apaga o que passou de [`Limites::dias`] e, se ainda passar de [`Limites::total`], os mais
    /// antigos (nunca o aberto).
    pub fn limpar_antigos(&self) {
        let aberto = self.trava();
        self.limpar_antigos_aberto(&aberto);
    }

    fn limpar_antigos_aberto(&self, aberto: &Aberto) {
        let primeiro_dia = self.hoje() - Duration::days(i64::from(self.limites.dias.max(1)) - 1);
        let (velhos, recentes): (Vec<_>, Vec<_>) = self.lista().into_iter().partition(|a| a.dia < primeiro_dia);
        for a in velhos {
            let _ = fs::remove_file(&a.caminho);
        }
        let mut total: u64 = recentes.iter().map(|a| tamanho(&a.caminho)).sum();
        for a in recentes {
            if total <= self.limites.total {
                break;
            }
            if aberto.caminho.as_deref() == Some(a.caminho.as_path()) {
                continue;
            }
            total = total.saturating_sub(tamanho(&a.caminho));
            let _ = fs::remove_file(&a.caminho);
        }
    }

    /// Os arquivos do registro, do mais antigo ao mais novo (os outros arquivos da pasta ficam de fora).
    pub fn lista(&self) -> Vec<ArquivoDoRegistro> {
        let mut lista: Vec<ArquivoDoRegistro> = fs::read_dir(&self.pasta)
            .map(|dir| dir.filter_map(Result::ok).filter_map(|e| ler_nome(&e.path())).collect())
            .unwrap_or_default();
        lista.sort_by_key(|a| (a.dia, a.parte));
        lista
    }

    pub fn tamanho_total(&self) -> u64 {
        self.lista().iter().map(|a| tamanho(&a.caminho)).sum()
    }

    /// As últimas `maximo` linhas, da mais antiga à mais nova (pode começar no meio de uma entrada).
    pub fn ultimas_linhas(&self, maximo: usize) -> Vec<String> {
        let _aberto = self.trava();
        let mut resultado = std::collections::VecDeque::new();
        for a in self.lista().iter().rev() {
            let linhas: Vec<String> = File::open(&a.caminho)
                .map(|f| BufReader::new(f).lines().map_while(Result::ok).collect())
                .unwrap_or_default();
            for linha in linhas.into_iter().rev() {
                if resultado.len() >= maximo {
                    return resultado.into();
                }
                resultado.push_front(linha);
            }
        }
        resultado.into()
    }

    /// Apaga todo o registro (a pessoa pediu, na tela do registro). O próximo lote começa um arquivo novo.
    pub fn apagar_tudo(&self) {
        let mut aberto = self.trava();
        fechar(&mut aberto);
        for a in self.lista() {
            let _ = fs::remove_file(&a.caminho);
        }
    }

    /// Fecha o arquivo aberto (grava o que estiver no *buffer*).
    pub fn fechar(&self) {
        fechar(&mut self.trava());
    }

    fn trava(&self) -> MutexGuard<'_, Aberto> {
        // Um panic com a trava na mão (o próprio panic sendo registrado) não pode calar o registro.
        self.aberto.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn fechar(aberto: &mut Aberto) {
    if let Some(mut saida) = aberto.saida.take() {
        let _ = saida.flush();
    }
    *aberto = Aberto::default();
}

fn tamanho(caminho: &Path) -> u64 {
    fs::metadata(caminho).map(|m| m.len()).unwrap_or_default()
}

/// `AAAA-MM-DD.log` (parte 1) ou `AAAA-MM-DD.N.log`.
pub fn nome_do_arquivo(dia: Date, parte: u32) -> String {
    let dia = dia.format(FORMATO_DIA).unwrap_or_else(|_| dia.to_string());
    if parte <= 1 {
        format!("{dia}.log")
    } else {
        format!("{dia}.{parte}.log")
    }
}

/// `AAAA-MM-DD.log` ou `AAAA-MM-DD.N.log` (N ≥ 2), e que seja arquivo; qualquer outro nome não é do registro.
pub fn ler_nome(caminho: &Path) -> Option<ArquivoDoRegistro> {
    if !caminho.is_file() {
        return None;
    }
    let nome = caminho.file_name()?.to_str()?.strip_suffix(".log")?;
    let mut partes = nome.split('.');
    let dia = Date::parse(partes.next()?, FORMATO_DIA).ok()?;
    let parte = match partes.next() {
        None => 1,
        Some(p) => p.parse::<u32>().ok().filter(|n| *n >= 2)?,
    };
    if partes.next().is_some() {
        return None;
    }
    Some(ArquivoDoRegistro {
        caminho: caminho.to_path_buf(),
        dia,
        parte,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use conversa_testes::RelogioControlado;
    use time::macros::datetime;

    struct Caso {
        _pasta: tempfile::TempDir,
        raiz: PathBuf,
        relogio: RelogioControlado,
    }

    fn caso() -> Caso {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let raiz = pasta.path().to_path_buf();
        Caso {
            _pasta: pasta,
            raiz,
            relogio: RelogioControlado::em(datetime!(2026-10-31 12:00:00 UTC)),
        }
    }

    impl Caso {
        fn arquivos(&self, arquivo: u64, total: u64) -> ArquivosDoRegistro {
            let limites = Limites {
                arquivo,
                total,
                dias: 7,
            };
            ArquivosDoRegistro::new(
                self.raiz.clone(),
                Arc::new(self.relogio.clone()),
                |_| UtcOffset::UTC,
                limites,
            )
        }

        fn padrao(&self) -> ArquivosDoRegistro {
            self.arquivos(1024, 1024 * 1024)
        }

        fn nomes(&self) -> Vec<String> {
            let mut nomes: Vec<String> = fs::read_dir(&self.raiz)
                .expect("ler a pasta")
                .filter_map(|e| e.ok()?.file_name().into_string().ok())
                .collect();
            nomes.sort();
            nomes
        }

        fn escrever_arquivo(&self, nome: &str, texto: &str) {
            fs::write(self.raiz.join(nome), texto).expect("escrever o arquivo");
        }

        fn ler(&self, nome: &str) -> Vec<String> {
            fs::read_to_string(self.raiz.join(nome))
                .expect("ler o arquivo")
                .lines()
                .map(String::from)
                .collect()
        }
    }

    fn linhas(textos: &[&str]) -> Vec<String> {
        textos.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn escreve_no_arquivo_do_dia_e_acrescenta_no_mesmo_arquivo() {
        let c = caso();
        let registro = c.padrao();
        registro.escrever(&linhas(&["a", "b"]));
        registro.fechar();
        c.padrao().escrever(&linhas(&["c"]));

        assert_eq!(c.nomes(), ["2026-10-31.log"]);
        assert_eq!(c.ler("2026-10-31.log"), ["a", "b", "c"]);
    }

    #[test]
    fn virou_o_dia_arquivo_novo() {
        let c = caso();
        let registro = c.padrao();
        registro.escrever(&linhas(&["sexta"]));
        c.relogio.definir(datetime!(2026-11-01 00:00:01 UTC));
        registro.escrever(&linhas(&["sabado"]));

        assert_eq!(c.nomes(), ["2026-10-31.log", "2026-11-01.log"]);
        assert_eq!(c.ler("2026-11-01.log"), ["sabado"]);
    }

    #[test]
    fn o_dia_e_o_do_fuso_local() {
        let c = caso();
        c.relogio.definir(datetime!(2026-11-01 01:30:00 UTC));
        let menos_tres = ArquivosDoRegistro::new(
            c.raiz.clone(),
            Arc::new(c.relogio.clone()),
            |_| UtcOffset::from_hms(-3, 0, 0).unwrap_or(UtcOffset::UTC),
            Limites::default(),
        );
        menos_tres.escrever(&linhas(&["ainda é sábado em Brasília"]));
        assert_eq!(c.nomes(), ["2026-10-31.log"]);
    }

    #[test]
    fn dia_grande_continua_na_parte_seguinte() {
        let c = caso();
        let registro = c.arquivos(100, 1024 * 1024);
        let esperadas: Vec<String> = (0..30).map(|i| format!("linha {i:02}")).collect();
        registro.escrever(&esperadas);

        let nomes = c.nomes();
        assert!(
            nomes.contains(&"2026-10-31.log".to_string()) && nomes.contains(&"2026-10-31.2.log".to_string()),
            "{nomes:?}"
        );
        let partes: Vec<u32> = registro.lista().iter().map(|a| a.parte).collect();
        assert!(partes.windows(2).all(|p| p[0] < p[1]), "{partes:?}");
        // Nada se perde e a ordem fica, lendo as partes em sequência.
        assert_eq!(registro.ultimas_linhas(100), esperadas);
        for a in registro.lista() {
            assert!(
                tamanho(&a.caminho) <= 100 + 8,
                "{:?} com {} bytes",
                a.caminho,
                tamanho(&a.caminho)
            );
        }
    }

    #[test]
    fn guarda_sete_dias_contando_hoje() {
        let c = caso();
        let primeiro = datetime!(2026-10-22 00:00 UTC).date();
        for dia in 0..10 {
            c.escrever_arquivo(&nome_do_arquivo(primeiro + Duration::days(dia), 1), "x\n");
        }
        c.escrever_arquivo("2026-10-24.2.log", "x\n");
        c.escrever_arquivo("outro.txt", "não é do registro");

        c.padrao().limpar_antigos();

        assert_eq!(
            c.nomes(),
            [
                "2026-10-25.log",
                "2026-10-26.log",
                "2026-10-27.log",
                "2026-10-28.log",
                "2026-10-29.log",
                "2026-10-30.log",
                "2026-10-31.log",
                "outro.txt",
            ]
        );
    }

    #[test]
    fn passou_do_teto_total_sai_o_mais_antigo_e_nunca_o_aberto() {
        let c = caso();
        c.escrever_arquivo("2026-10-29.log", &"x".repeat(400));
        c.escrever_arquivo("2026-10-30.log", &"x".repeat(400));
        let registro = c.arquivos(10_000, 700);

        registro.escrever(&["y".repeat(300)]);

        assert_eq!(c.nomes(), ["2026-10-30.log", "2026-10-31.log"]);
    }

    #[test]
    fn ultimas_linhas_atravessam_os_arquivos() {
        let c = caso();
        c.escrever_arquivo("2026-10-30.log", "1\n2\n3\n");
        let registro = c.padrao();
        registro.escrever(&linhas(&["4", "5"]));

        assert_eq!(registro.ultimas_linhas(3), ["3", "4", "5"]);
        assert_eq!(registro.ultimas_linhas(50), ["1", "2", "3", "4", "5"]);
    }

    #[test]
    fn apaga_tudo_e_comeca_de_novo() {
        let c = caso();
        c.escrever_arquivo("2026-10-30.log", "ontem\n");
        let registro = c.padrao();
        registro.escrever(&linhas(&["hoje"]));

        registro.apagar_tudo();
        assert!(registro.lista().is_empty());
        registro.escrever(&linhas(&["depois de apagar"]));
        assert_eq!(registro.ultimas_linhas(10), ["depois de apagar"]);
    }

    #[test]
    fn sem_esperar_desiste_com_o_arquivo_preso_na_mesma_thread() {
        let c = caso();
        let registro = c.padrao();
        let presa = registro.trava();
        let prazo = std::time::Duration::from_millis(50);
        assert!(!registro.escrever_sem_esperar(&linhas(&["no meio de uma gravação"]), prazo));
        drop(presa);
        assert!(registro.escrever_sem_esperar(&linhas(&["livre"]), prazo));
        assert_eq!(registro.ultimas_linhas(10), ["livre"]);
    }

    #[test]
    fn so_le_nomes_do_registro() {
        let c = caso();
        let ler = |nome: &str| {
            c.escrever_arquivo(nome, "");
            ler_nome(&c.raiz.join(nome))
        };

        assert_eq!(ler("2026-10-31.log").map(|a| a.parte), Some(1));
        assert_eq!(ler("2026-10-31.3.log").map(|a| a.parte), Some(3));
        assert_eq!(ler("2026-10-31.1.log"), None);
        assert_eq!(ler("2026-13-31.log"), None);
        assert_eq!(ler("2026-10-31.a.log"), None);
        assert_eq!(ler("2026-10-31.2.3.log"), None);
        assert_eq!(ler("registro.zip"), None);
        fs::create_dir(c.raiz.join("2026-10-29.log")).expect("criar a pasta");
        assert_eq!(ler_nome(&c.raiz.join("2026-10-29.log")), None);
    }
}
