//! O `PlayerAudio` (TODO 4.8, FC-405, ANX-10; ≈ K `PlayerAudio.kt`) com o abridor falso (sem som):
//! um áudio por vez, a posição, pausar e continuar, a busca, o fim (parado no começo, e o aviso), o
//! que não abre, o parar e o arquivo que abre depois de outro pedido.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_midia::{AbridorDeAudio, AbridorFalso, AoTerminar, AvisoDoPlayer, EstadoAudio, PlayerAudio, Tocador};

const PRAZO: Duration = Duration::from_secs(5);

fn esperar(player: &PlayerAudio, descricao: &str, condicao: impl Fn(&EstadoAudio) -> bool) -> EstadoAudio {
    let prazo = Instant::now() + PRAZO;
    loop {
        let estado = player.estado();
        if condicao(&estado) {
            return estado;
        }
        assert!(Instant::now() < prazo, "não aconteceu em 5 s: {descricao} ({estado:?})");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn tocando(chave: &str) -> impl Fn(&EstadoAudio) -> bool + '_ {
    move |e| e.tocando && e.chave.as_deref() == Some(chave)
}

#[test]
fn um_audio_por_vez_com_a_posicao_e_a_duracao() {
    let falso = AbridorFalso::com_duracao(Some(12.5));
    let player = PlayerAudio::novo(Arc::new(falso.clone()));
    assert_eq!(player.estado(), EstadoAudio::default(), "começa vazio");

    player.tocar("42:1:1", Path::new("a.webm"), "webm");
    let estado = esperar(&player, "o primeiro tocando", tocando("42:1:1"));
    assert_eq!(estado.duracao, Some(12.5));
    assert!(!estado.abrindo);
    falso.avancar(3.25);
    assert_eq!(player.estado().posicao, 3.25);

    // Outro áudio: o primeiro sai do player, e o novo começa do início.
    player.tocar("42:2:1", Path::new("b.m4a"), "m4a");
    let estado = esperar(&player, "o segundo tocando", tocando("42:2:1"));
    assert_eq!(estado.posicao, 0.0);
    assert_eq!(falso.abertos(), [PathBuf::from("a.webm"), PathBuf::from("b.m4a")]);
    assert_eq!(falso.extensoes(), ["webm", "m4a"]);
    assert!(player.avisos().is_empty(), "trocar não é terminar");
}

#[test]
fn a_velocidade_vale_para_o_que_toca_e_para_os_proximos() {
    // 9.8 (ANX-18): a mesma velocidade para todos os áudios.
    let falso = AbridorFalso::com_duracao(Some(30.0));
    let player = PlayerAudio::novo(Arc::new(falso.clone()));
    assert_eq!(player.velocidade(), 1.0, "1x até a primeira troca");
    player.tocar("7:1:1", Path::new("a.webm"), "webm");
    esperar(&player, "tocando", tocando("7:1:1"));
    assert_eq!(falso.velocidade(), 1.0);
    falso.avancar(1.0);

    // Tocando: vale na hora, de onde está.
    player.definir_velocidade(2.0);
    assert_eq!(player.velocidade(), 2.0);
    assert_eq!(falso.velocidade(), 2.0, "o que toca troca na hora");
    falso.avancar(1.0);
    assert_eq!(player.estado().posicao, 3.0, "1 s em 1x e 1 s em 2x");

    // O próximo já abre na velocidade escolhida, e a pausa não a muda.
    player.tocar("7:2:1", Path::new("b.webm"), "webm");
    esperar(&player, "o segundo tocando", tocando("7:2:1"));
    assert_eq!(falso.velocidade(), 2.0, "o próximo abre em 2x");
    player.pausar();
    player.definir_velocidade(3.0);
    player.continuar();
    assert_eq!(falso.velocidade(), 3.0);
    // Parado, a troca fica para o próximo.
    player.parar();
    player.definir_velocidade(1.5);
    player.tocar("7:3:1", Path::new("c.webm"), "webm");
    esperar(&player, "o terceiro tocando", tocando("7:3:1"));
    assert_eq!(falso.velocidade(), 1.5);
}

#[test]
fn pausar_continuar_e_buscar() {
    let falso = AbridorFalso::com_duracao(Some(10.0));
    let player = PlayerAudio::novo(Arc::new(falso.clone()));
    player.tocar("1:1:1", Path::new("a.webm"), "webm");
    esperar(&player, "tocando", tocando("1:1:1"));
    falso.avancar(2.0);

    player.pausar();
    assert!(!player.estado().tocando);
    assert!(!falso.tocando(), "o som parou");
    falso.avancar(5.0);
    assert_eq!(player.estado().posicao, 2.0, "pausado não anda");

    player.buscar(7.5);
    assert_eq!(player.estado().posicao, 7.5);
    assert!(!player.estado().tocando, "buscar não toca");
    player.continuar();
    assert!(player.estado().tocando);
    assert!(falso.tocando());
    assert_eq!(player.estado().chave.as_deref(), Some("1:1:1"));
}

#[test]
fn o_fim_para_no_comeco_avisa_uma_vez_e_continuar_toca_de_novo() {
    let falso = AbridorFalso::com_duracao(Some(4.0));
    let player = PlayerAudio::novo(Arc::new(falso.clone()));
    player.tocar("1:1:2", Path::new("a.webm"), "webm");
    esperar(&player, "tocando", tocando("1:1:2"));
    falso.avancar(3.0);

    falso.terminar();
    let estado = player.estado();
    assert!(!estado.tocando);
    assert_eq!(estado.posicao, 0.0, "terminou: volta ao começo, como o web");
    assert_eq!(estado.chave.as_deref(), Some("1:1:2"), "o áudio continua no player");
    assert_eq!(player.avisos(), [AvisoDoPlayer::Terminou("1:1:2".into())]);
    assert!(player.avisos().is_empty(), "o aviso sai depois de lido");

    player.continuar();
    assert!(player.estado().tocando);
    assert_eq!(falso.posicao(), 0.0, "do começo");
}

#[test]
fn o_que_nao_abre_avisa_e_sai_do_player() {
    let falso = AbridorFalso::default();
    falso.falhar(true);
    let player = PlayerAudio::novo(Arc::new(falso.clone()));
    player.tocar("1:3:1", Path::new("x.webm"), "webm");
    esperar(&player, "a falha", |e| !e.abrindo);
    assert_eq!(player.estado(), EstadoAudio::default());
    assert_eq!(player.avisos(), [AvisoDoPlayer::Falhou("1:3:1".into())]);
}

#[test]
fn parar_tira_o_audio_e_o_fim_de_depois_nao_conta() {
    let falso = AbridorFalso::com_duracao(Some(4.0));
    let player = PlayerAudio::novo(Arc::new(falso.clone()));
    player.tocar("1:1:1", Path::new("a.webm"), "webm");
    esperar(&player, "tocando", tocando("1:1:1"));

    player.parar();
    assert_eq!(player.estado(), EstadoAudio::default());
    // O som que já saiu do player termina depois (o `on_end` atrasado): nada muda.
    falso.terminar();
    assert!(player.avisos().is_empty());
    assert_eq!(player.estado(), EstadoAudio::default());
    // Pausar, continuar e buscar sem áudio não fazem nada.
    player.pausar();
    player.continuar();
    player.buscar(2.0);
    assert_eq!(player.estado(), EstadoAudio::default());
}

/// O abridor que segura o primeiro arquivo até o teste soltar (a saída de áudio demorando).
struct AbridorLento {
    falso: AbridorFalso,
    soltar: Mutex<Option<Receiver<()>>>,
    /// Quantos pedidos já chegaram ao abridor.
    chegaram: Arc<AtomicUsize>,
}

impl AbridorDeAudio for AbridorLento {
    fn abrir(&self, arquivo: &Path, extensao: &str, ao_terminar: AoTerminar) -> Result<Box<dyn Tocador>, String> {
        let espera = self.soltar.lock().expect("trava").take();
        self.chegaram.fetch_add(1, Ordering::SeqCst);
        if let Some(espera) = espera {
            let _ = espera.recv_timeout(PRAZO);
        }
        self.falso.abrir(arquivo, extensao, ao_terminar)
    }
}

#[test]
fn o_arquivo_que_abre_depois_de_outro_pedido_nao_toca() {
    let (soltar, espera): (Sender<()>, Receiver<()>) = channel();
    let falso = AbridorFalso::com_duracao(Some(4.0));
    let chegaram = Arc::new(AtomicUsize::new(0));
    let lento = AbridorLento {
        falso: falso.clone(),
        soltar: Mutex::new(Some(espera)),
        chegaram: Arc::clone(&chegaram),
    };
    let player = PlayerAudio::novo(Arc::new(lento));
    player.tocar("1:1:1", Path::new("lento.webm"), "webm");
    let estado = player.estado();
    assert!(estado.abrindo && !estado.tocando, "abrindo: {estado:?}");
    assert_eq!(estado.chave.as_deref(), Some("1:1:1"));
    let prazo = Instant::now() + PRAZO;
    while chegaram.load(Ordering::SeqCst) == 0 {
        assert!(Instant::now() < prazo, "o primeiro não chegou ao abridor");
        std::thread::sleep(Duration::from_millis(5));
    }

    // O segundo pedido abre e toca antes do primeiro.
    player.tocar("1:2:1", Path::new("rapido.webm"), "webm");
    esperar(&player, "o segundo tocando", tocando("1:2:1"));
    soltar.send(()).expect("solta o primeiro");
    let prazo = Instant::now() + PRAZO;
    while falso.abertos().len() < 2 {
        assert!(Instant::now() < prazo, "o primeiro não terminou de abrir");
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(
        player.estado().chave.as_deref(),
        Some("1:2:1"),
        "o primeiro caiu sem tocar"
    );
    assert!(player.avisos().is_empty());
}
