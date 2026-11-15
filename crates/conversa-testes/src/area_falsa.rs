//! O *fake* da área de transferência (TODO 4.15 e 4.7): o teste põe o que "foi copiado" e o colar do
//! campo lê daqui; o "Copiar imagem" do visualizador escreve aqui. Nada toca a área do Windows (que
//! é do usuário e de todos os programas abertos).

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use conversa_modelo::sistema::ImagemParaCopiar;
use conversa_sistema::area_de_transferencia::{AreaDeTransferencia, Colado};

/// A área de transferência dos testes: guarda um [`Colado`], conta as leituras e guarda as imagens
/// copiadas.
#[derive(Debug)]
pub struct AreaFalsa {
    conteudo: Mutex<Colado>,
    leituras: AtomicUsize,
    copiadas: Mutex<Vec<ImagemParaCopiar>>,
    recusar_copias: Mutex<Option<String>>,
}

impl Default for AreaFalsa {
    fn default() -> Self {
        Self::new(Colado::Nada)
    }
}

impl AreaFalsa {
    pub fn new(conteudo: Colado) -> Self {
        Self {
            conteudo: Mutex::new(conteudo),
            leituras: AtomicUsize::new(0),
            copiadas: Mutex::new(Vec::new()),
            recusar_copias: Mutex::new(None),
        }
    }

    /// "Copia" `conteudo` (o que estava antes sai).
    pub fn copiar(&self, conteudo: Colado) {
        *self.conteudo.lock().unwrap() = conteudo;
    }

    /// Quantas vezes o app leu a área (o "Colar" de cada tecla ou do menu é uma).
    pub fn leituras(&self) -> usize {
        self.leituras.load(Ordering::SeqCst)
    }

    /// As imagens que o app copiou, na ordem.
    pub fn copiadas(&self) -> Vec<ImagemParaCopiar> {
        self.copiadas.lock().unwrap().clone()
    }

    /// As próximas cópias falham com `erro` (outro programa segurando a área); `None` volta a
    /// aceitar.
    pub fn recusar_copias(&self, erro: Option<&str>) {
        *self.recusar_copias.lock().unwrap() = erro.map(str::to_owned);
    }
}

impl AreaDeTransferencia for AreaFalsa {
    fn ler(&self) -> Colado {
        self.leituras.fetch_add(1, Ordering::SeqCst);
        self.conteudo.lock().unwrap().clone()
    }

    fn tem_algo(&self) -> bool {
        *self.conteudo.lock().unwrap() != Colado::Nada
    }

    /// Guarda a cópia e passa a ter a imagem para colar (como a área do Windows, que dá o
    /// `CF_DIBV5` ao colar do app).
    fn copiar_imagem(&self, imagem: &ImagemParaCopiar) -> Result<(), String> {
        if let Some(erro) = self.recusar_copias.lock().unwrap().clone() {
            return Err(erro);
        }
        self.copiadas.lock().unwrap().push(imagem.clone());
        *self.conteudo.lock().unwrap() = Colado::Imagem(imagem.imagem.clone());
        Ok(())
    }
}
