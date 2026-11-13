//! Protótipo P4 (TODO 0.8, FC-120): o áudio gravado no web (`audio-<ts>.webm`, Opus) no motor de áudio
//! do Aylis, pelos caminhos da IR-07 (symphonia `mkv` + Opus). Descartável. Uso e resultados: LEIA.md.
//!
//! - `verificar <arquivo>`: duração (a declarada e a contada), a linha do tempo do tom de teste
//!   (440, 880 e 660 Hz) e a precisão da busca, para a frente e para trás.
//! - `player <arquivo> [--ouvir]`: toca pelo `AudioPlayer` do aylis-media (a saída do `MediaPlayer`),
//!   **mudo** a não ser com `--ouvir`; acompanha a posição, uma busca no meio e o fim.
//! - `ogg <entrada.webm> <saida.opus>`: os mesmos pacotes Opus num Ogg (RFC 7845), o contêiner que o
//!   Firefox grava (o Chromium não grava Ogg).

mod fonte;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis_media::{AudioOpener, AudioPlayer, AudioSource};
use ogg::writing::{PacketWriteEndInfo, PacketWriter};

use fonte::{FonteOpus, Pacotes, TAXA, amostras_do_pacote};

/// Os tons da amostra (gravador/pagina.html): 1 s de cada.
const TONS: [f64; 3] = [440.0, 880.0, 660.0];

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["verificar", arquivo] => verificar(arquivo),
        ["player", arquivo] => player(arquivo, false),
        ["player", arquivo, "--ouvir"] => player(arquivo, true),
        ["ogg", entrada, saida] => para_ogg(entrada, saida),
        _ => Err(
            "uso: prototipo-audio verificar <arquivo> | player <arquivo> [--ouvir] | ogg <entrada.webm> <saida.opus>"
                .into(),
        ),
    }
}

fn ler(arquivo: &str) -> Result<(Vec<u8>, String), String> {
    let bytes = std::fs::read(arquivo).map_err(|e| format!("{arquivo}: {e}"))?;
    let extensao = Path::new(arquivo)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_lowercase();
    Ok((bytes, extensao))
}

/// Mistura os canais em um.
fn mono(pcm: &[f32], canais: u16) -> Vec<f32> {
    pcm.chunks(usize::from(canais))
        .map(|q| q.iter().sum::<f32>() / f32::from(canais))
        .collect()
}

/// Índices (em amostras) das subidas por zero, ignorando o silêncio.
fn subidas(sinal: &[f32]) -> Vec<usize> {
    let mut lista = Vec::new();
    for i in 1..sinal.len() {
        if sinal[i - 1] < 0.0 && sinal[i] >= 0.0 && (sinal[i] - sinal[i - 1]).abs() > 0.01 {
            lista.push(i);
        }
    }
    lista
}

/// O instante (s) da primeira subida a partir da qual o período passa a ser o de `depois`, vindo do
/// de `antes`: o meio do caminho entre os dois períodos separa um tom do outro.
fn troca_de_tom(sinal: &[f32], antes: f64, depois: f64) -> Option<f64> {
    let s = subidas(sinal);
    let limite = (f64::from(TAXA) / antes + f64::from(TAXA) / depois) / 2.0;
    let mais_curto = depois > antes;
    s.windows(3).find_map(|w| {
        let p1 = (w[1] - w[0]) as f64;
        let p2 = (w[2] - w[1]) as f64;
        let mudou = if mais_curto {
            p1 < limite && p2 < limite
        } else {
            p1 > limite && p2 > limite
        };
        mudou.then(|| w[0] as f64 / f64::from(TAXA))
    })
}

/// Frequência média pelas subidas por zero (Hz).
fn frequencia(sinal: &[f32]) -> f64 {
    let s = subidas(sinal);
    if s.len() < 2 {
        return 0.0;
    }
    (s.len() - 1) as f64 * f64::from(TAXA) / (s[s.len() - 1] - s[0]) as f64
}

fn ler_tudo(fonte: &mut FonteOpus, ate_segundos: Option<f64>) -> Vec<f32> {
    let limite = ate_segundos.map(|s| (s * f64::from(TAXA)) as usize * usize::from(fonte.channels()));
    let mut pcm = Vec::new();
    while fonte.read(&mut pcm) {
        if limite.is_some_and(|l| pcm.len() >= l) {
            break;
        }
    }
    pcm
}

fn verificar(arquivo: &str) -> Result<(), String> {
    let (bytes, extensao) = ler(arquivo)?;
    let tamanho = bytes.len();
    // O caminho de hoje do MediaPlayer do Aylis (o symphonia com os codecs padrão), com o `mkv` e o `ogg`
    // já ligados por este protótipo: o que a IR-07 precisa acrescentar.
    match aylis_media::SymphoniaSource::open(bytes.clone(), Some(&extensao)) {
        Ok(s) => println!(
            "MediaPlayer do Aylis hoje (SymphoniaSource): abre; {} Hz, duração {:?}",
            s.sample_rate(),
            s.duration()
        ),
        Err(e) => println!("MediaPlayer do Aylis hoje (SymphoniaSource): {e}"),
    }
    let t = Instant::now();
    let mut f = FonteOpus::abrir(bytes, &extensao)?;
    let abrir = t.elapsed();
    let canais = f.channels();
    println!(
        "{arquivo}: {tamanho} bytes, {}, Opus {canais} canal(is), pre-skip {} amostras, OpusHead {}",
        f.info.conteiner,
        f.info.pre_skip,
        if f.info.opus_head.is_some() {
            "presente"
        } else {
            "ausente"
        }
    );
    println!(
        "duração declarada pelo contêiner: {}",
        match (f.info.duracao_declarada, f.info.base_tempo) {
            (Some(n), Some(b)) => format!("{n} unidades de {}/{} s", b.numer, b.denom),
            (Some(n), None) => format!("{n} unidades"),
            _ => "nenhuma".into(),
        }
    );
    println!(
        "duração contada pelos pacotes: {:.3} s (aberto em {:.1} ms, com a contagem)",
        f.duracao(),
        abrir.as_secs_f64() * 1000.0
    );

    let t = Instant::now();
    let pcm = ler_tudo(&mut f, None);
    let decodificar = t.elapsed();
    let sinal = mono(&pcm, canais);
    let decodificado = sinal.len() as f64 / f64::from(TAXA);
    println!(
        "decodificado: {decodificado:.3} s em {:.1} ms ({:.0}× o tempo real); {} pacotes recusados",
        decodificar.as_secs_f64() * 1000.0,
        decodificado / decodificar.as_secs_f64().max(1e-9),
        f.pacotes_ruins
    );
    if (decodificado - f.duracao()).abs() > 0.001 {
        return Err(format!(
            "decodificado {decodificado:.3} s ≠ duração contada {:.3} s",
            f.duracao()
        ));
    }

    let inicio = subidas(&sinal).first().map_or(0.0, |&i| i as f64 / f64::from(TAXA));
    let t1 = troca_de_tom(&sinal, TONS[0], TONS[1]).ok_or("não achei a troca de 440 para 880 Hz")?;
    let corte1 = (t1 * f64::from(TAXA)) as usize;
    let t2 = troca_de_tom(&sinal[corte1..], TONS[1], TONS[2])
        .map(|t| t + t1)
        .ok_or("não achei a troca de 880 para 660 Hz")?;
    let corte2 = (t2 * f64::from(TAXA)) as usize;
    let medir = |a: f64, b: f64| frequencia(&sinal[(a * f64::from(TAXA)) as usize..(b * f64::from(TAXA)) as usize]);
    println!(
        "linha do tempo: som a partir de {inicio:.3} s; {:.1} Hz até {t1:.3} s; {:.1} Hz até {t2:.3} s; {:.1} Hz até {decodificado:.3} s",
        medir(inicio + 0.05, t1 - 0.05),
        medir(t1 + 0.05, t2 - 0.05),
        medir(t2 + 0.05, decodificado - 0.05)
    );
    let _ = (corte1, corte2);

    // Busca: 250 ms antes de cada troca, a troca tem de aparecer 250 ms depois do ponto buscado.
    // A ordem testa a busca para a frente (depois de ler tudo) e para trás.
    let mut pior = 0.0f64;
    for (nome, troca, antes, depois) in [
        ("880 → 660 Hz", t2, TONS[1], TONS[2]),
        ("440 → 880 Hz", t1, TONS[0], TONS[1]),
    ] {
        let alvo = troca - 0.25;
        let t = Instant::now();
        f.seek(alvo);
        let trecho = mono(&ler_tudo(&mut f, Some(0.5)), canais);
        let tempo = t.elapsed();
        let achado =
            troca_de_tom(&trecho, antes, depois).ok_or(format!("busca para {alvo:.3} s: sem a troca {nome}"))?;
        let erro_ms = (achado - 0.25) * 1000.0;
        pior = pior.max(erro_ms.abs());
        println!(
            "busca para {alvo:.3} s: a troca {nome} apareceu {:.1} ms depois (esperado 250,0; erro {erro_ms:+.2} ms; busca e 0,5 s lidos em {:.1} ms)",
            achado * 1000.0,
            tempo.as_secs_f64() * 1000.0
        );
    }
    f.seek(0.0);
    let de_novo = mono(&ler_tudo(&mut f, None), canais);
    println!(
        "busca para 0 depois de tudo: {:.3} s decodificados de novo, {} amostras diferentes da primeira leitura",
        de_novo.len() as f64 / f64::from(TAXA),
        de_novo
            .iter()
            .zip(&sinal)
            .filter(|(a, b)| (*a - *b).abs() > 1e-6)
            .count()
    );
    if pior > 2.0 {
        return Err(format!("busca com erro de {pior:.2} ms"));
    }
    println!(
        "RESULTADO: ok (duração {:.3} s; busca com erro máximo de {pior:.2} ms)",
        f.duracao()
    );
    Ok(())
}

fn player(arquivo: &str, ouvir: bool) -> Result<(), String> {
    let (bytes, extensao) = ler(arquivo)?;
    let fim: Arc<Mutex<Option<Instant>>> = Arc::default();
    let fim_audio = Arc::clone(&fim);
    // A fonte abre na thread do áudio do Aylis, como o MediaPlayer faz.
    let abridor: AudioOpener =
        Box::new(move || FonteOpus::abrir(bytes, &extensao).map(|f| Box::new(f) as Box<dyn AudioSource>));
    let player = AudioPlayer::open(
        abridor,
        Some(Box::new(move || {
            if let Ok(mut f) = fim_audio.lock() {
                f.get_or_insert_with(Instant::now);
            }
        })),
    )?;
    player.set_volume(if ouvir { 0.8 } else { 0.0 });
    let duracao = player.duration().ok_or("o AudioPlayer não deu a duração")?;
    println!(
        "AudioPlayer do Aylis: duração {duracao:.3} s; volume {}",
        if ouvir { "0,8 (--ouvir)" } else { "0 (mudo)" }
    );
    let t0 = Instant::now();
    player.play();
    let mut buscou = false;
    let terminou = loop {
        std::thread::sleep(Duration::from_millis(250));
        let agora = t0.elapsed().as_secs_f64();
        println!(
            "  {agora:5.2} s: posição {:.3} s, tocando {}",
            player.position(),
            player.is_playing()
        );
        if !buscou && agora >= 1.0 {
            buscou = true;
            player.seek(2.0);
            println!("  {agora:5.2} s: busca para 2,000 s");
        }
        if let Some(f) = fim.lock().ok().and_then(|f| *f) {
            break Some(f);
        }
        if agora > duracao + 5.0 {
            break None;
        }
    };
    let terminou = terminou.ok_or("o on_end não chegou")?;
    let total = terminou.duration_since(t0).as_secs_f64();
    // Tocou ~1 s, buscou 2,0 s e tocou o resto: o fim chega em ~1 + (duração − 2) s.
    println!(
        "RESULTADO: on_end aos {total:.3} s de relógio (esperado ~{:.3} s: 1 s tocado, busca para 2 s, o resto), posição final {:.3} s",
        1.0 + duracao - 2.0,
        player.position()
    );
    Ok(())
}

/// Os pacotes do WebM num Ogg Opus (RFC 7845): `OpusHead`, `OpusTags` e o áudio com o granulo de cada
/// página (amostras a 48 kHz desde o começo, com o pre-skip).
fn para_ogg(entrada: &str, saida: &str) -> Result<(), String> {
    let (bytes, extensao) = ler(entrada)?;
    let (mut pacotes, info) = Pacotes::abrir(&bytes.into(), &extensao)?;
    let cabecalho = info.opus_head.ok_or("a entrada não trouxe o OpusHead")?;
    let mut lista = Vec::new();
    while let Some(p) = pacotes.proximo() {
        lista.push(p);
    }
    let mut arquivo = Vec::new();
    {
        let mut ogg = PacketWriter::new(&mut arquivo);
        let serie = 0x5034_0001;
        let erro = |e: std::io::Error| format!("ogg: {e}");
        ogg.write_packet(cabecalho, serie, PacketWriteEndInfo::EndPage, 0)
            .map_err(erro)?;
        let fornecedor = concat!("conversa-desktop prototipo-audio ", env!("CARGO_PKG_VERSION"));
        let mut tags = b"OpusTags".to_vec();
        tags.extend((fornecedor.len() as u32).to_le_bytes());
        tags.extend(fornecedor.as_bytes());
        tags.extend(0u32.to_le_bytes());
        ogg.write_packet(tags, serie, PacketWriteEndInfo::EndPage, 0)
            .map_err(erro)?;
        let mut granulo = 0;
        let ultimo = lista.len().saturating_sub(1);
        for (i, pacote) in lista.into_iter().enumerate() {
            granulo += amostras_do_pacote(&pacote);
            let fim = if i == ultimo {
                PacketWriteEndInfo::EndStream
            } else if (i + 1) % 50 == 0 {
                PacketWriteEndInfo::EndPage
            } else {
                PacketWriteEndInfo::NormalPacket
            };
            ogg.write_packet(pacote, serie, fim, granulo).map_err(erro)?;
        }
    }
    std::fs::write(saida, &arquivo).map_err(|e| format!("{saida}: {e}"))?;
    println!("{saida}: {} bytes", arquivo.len());
    Ok(())
}
