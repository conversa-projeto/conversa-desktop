//! O `PreferenciasStore` (≈ `PreferenciasStore.kt`): o que sobrevive ao "Sair da conta", em
//! `%APPDATA%\Conversa\preferencias.json`, gravado de forma atômica (temporário + renomear).
//! Nada de segredo aqui: nem senha, nem token.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use conversa_modelo::janela_de_conversa::LugarDaJanela;
use conversa_modelo::perifericos::PerifericosEscolhidos;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::gravacao::{gravar_atomico, ler_se_existir};

/// As preferências. Os campos do Kotlin que valem no desktop; os do Android (notificações, tela
/// cheia, bateria, conexão em segundo plano, certificado próprio aceito) ficam de fora. As chaves que
/// esta versão não conhece (de uma versão mais nova do app) são mantidas em [`Preferencias::outras`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferencias {
    /// O endereço do servidor (FC-105, TODO 1.13).
    pub endereco_servidor: Option<String>,
    /// O último login digitado (só o login, nunca a senha), para preencher o campo.
    pub ultimo_login: Option<String>,
    /// O `dispositivo_id` de cada conta, pela [`chave_do_login`]: reenviado em todo login (sem ele,
    /// cada login cria um dispositivo novo) e mantido no "Sair da conta" (DSK-40).
    pub dispositivos: BTreeMap<String, i64>,
    /// `"sistema"`, `"claro"` ou `"escuro"`; `None` = nunca escolheu.
    pub tema: Option<String>,
    /// O zoom da interface em porcento (DSK-27, TODO 8.21; Ctrl+=, Ctrl+− e Ctrl+0); `None` = o
    /// normal (100%). Vale para todas as contas, neste computador.
    #[serde(default)]
    pub zoom: Option<u16>,
    /// O tema pronto das cores (TODO 8.22: `"padrao"`, `"teams"`, `"whatsapp"`, `"messenger"`, as
    /// chaves do web); `None` = o padrão.
    #[serde(default)]
    pub tema_pronto: Option<String>,
    /// As cores editadas à mão (TODO 9.12): `"claro"`/`"escuro"` → token do `cores.md` → `#rrggbb`.
    #[serde(default)]
    pub cores_personalizadas: BTreeMap<String, BTreeMap<String, String>>,
    /// A qualidade das chamadas em texto; `None` = o padrão.
    pub config_chamada: Option<String>,
    /// "Sugerir a continuação ao digitar" (ENV-25): ligada até a pessoa desligar, como no web.
    pub sugestoes_ia: bool,
    /// As sugestões de pasta da IA que a pessoa ignorou (CON-18), por `"usuario:conversa"`.
    pub sugestoes_ignoradas: BTreeMap<String, Vec<i64>>,
    /// O X (e o Alt+F4) da janela principal esconde na bandeja em vez de fechar o app (DSK-04,
    /// TODO 2.19): ligado até a pessoa desligar (a escolha fica nas Configurações, Etapa 8).
    pub fechar_para_a_bandeja: bool,
    /// O aviso de que o Conversa continua aberto na bandeja já apareceu (na primeira vez que o X
    /// escondeu a janela).
    pub aviso_da_bandeja_visto: bool,
    /// A barra de navegação da esquerda oculta (GER-10, TODO 2.30): uma aba no pé da borda a traz
    /// de volta. Como o `conversa.menuOculto` do web, vale para todas as contas.
    pub menu_oculto: bool,
    /// Os sons do app mudos (DSK-06, TODO 5.2): nenhum som de mensagem. Desligado até a pessoa
    /// ligar (a escolha fica nas Configurações, Etapa 8); vale para todas as contas.
    #[serde(default)]
    pub sons_mudos: bool,
    /// A saída de áudio dos sons (o nome do `AudioOutput`, DSK-06); `None` = a padrão do sistema.
    /// A que sumiu (o fone desligado) toca na padrão. É a saída escolhida em Chamadas e
    /// dispositivos › Sessão e periféricos (TODO 8.20), a mesma da chamada (6.14).
    #[serde(default)]
    pub saida_dos_sons: Option<String>,
    /// O microfone escolhido (o nome do `AudioInput`, TODO 8.20): o da gravação (4.9) e da
    /// chamada (6.14); `None` = o padrão do Windows. O que sumiu grava no padrão até voltar.
    #[serde(default)]
    pub microfone_escolhido: Option<String>,
    /// A câmera escolhida (o identificador do `CameraView`, TODO 8.20): a da foto (4.24) e da
    /// chamada de vídeo (6.14); `None` = a primeira.
    #[serde(default)]
    pub camera_escolhida: Option<String>,
    /// A velocidade dos áudios das mensagens (ANX-18, TODO 9.8; o `conversa.velocidadeAudio` do
    /// web): 1, 1,5, 2 ou 3, a mesma para todos os áudios e todas as contas; `None` = 1x.
    #[serde(default)]
    pub velocidade_do_audio: Option<f64>,
    /// Baixar as imagens e os vídeos recebidos só ao clicar (MSG-18, TODO 4.22; a "conexão lenta"
    /// do web, aqui uma escolha da pessoa): a bolha mostra "Clique para abrir" ou "Clique para
    /// carregar" até o clique. Desligada até a pessoa ligar (a escolha fica nas Configurações,
    /// Etapa 8); vale para todas as contas.
    #[serde(default)]
    pub midia_so_ao_clicar: bool,
    /// O "Não perturbe" do app ligado até este instante (segundos Unix, UTC; DSK-07, TODO 5.10):
    /// sem toast e sem som de mensagem até lá. O que já passou é o modo desligado (volta sozinho).
    /// Vale para todas as contas, como o mudo.
    #[serde(default)]
    pub nao_perturbe_ate: Option<i64>,
    /// No silêncio (o "Não perturbe" do app ou o do Windows), a chamada recebida só pisca a barra de
    /// tarefas, sem o toque (TODO 5.10; a chamada é da Etapa 6, a escolha das Configurações, da 8).
    /// Desligado: a chamada toca.
    #[serde(default)]
    pub chamada_so_pisca_no_silencio: bool,
    /// Onde a janela separada de cada conversa estava quando fechou (TODO 9.6, CON-10, DSK-16),
    /// pela [`chave_da_conversa`](conversa_modelo::janela_de_conversa::chave_da_conversa): a
    /// próxima abre ali. Vale neste computador, para todas as contas.
    #[serde(default)]
    pub janelas_de_conversa: BTreeMap<String, LugarDaJanela>,
    /// As impressões SHA-256 dos certificados fixados, por host (registro `2026-11-28-60`): o de
    /// rede local aceito na primeira conexão e o que a pessoa confiou ("Confiar neste
    /// certificado?"). Vale neste computador; não é segredo.
    #[serde(default)]
    pub certificados_fixados: BTreeMap<String, String>,
    #[serde(flatten)]
    pub outras: Map<String, Value>,
}

impl Default for Preferencias {
    fn default() -> Self {
        Preferencias {
            endereco_servidor: None,
            ultimo_login: None,
            dispositivos: BTreeMap::new(),
            tema: None,
            zoom: None,
            tema_pronto: None,
            cores_personalizadas: BTreeMap::new(),
            config_chamada: None,
            sugestoes_ia: true,
            sugestoes_ignoradas: BTreeMap::new(),
            fechar_para_a_bandeja: true,
            aviso_da_bandeja_visto: false,
            menu_oculto: false,
            sons_mudos: false,
            saida_dos_sons: None,
            microfone_escolhido: None,
            camera_escolhida: None,
            velocidade_do_audio: None,
            midia_so_ao_clicar: false,
            nao_perturbe_ate: None,
            chamada_so_pisca_no_silencio: false,
            janelas_de_conversa: BTreeMap::new(),
            certificados_fixados: BTreeMap::new(),
            outras: Map::new(),
        }
    }
}

/// A chave de uma conta no [`Preferencias::dispositivos`]: o login sem os espaços das pontas e em
/// minúsculas, para `Ana` e `ana ` serem a mesma conta.
pub fn chave_do_login(login: &str) -> String {
    login.trim().to_lowercase()
}

impl Preferencias {
    pub fn dispositivo_de(&self, login: &str) -> Option<i64> {
        self.dispositivos.get(&chave_do_login(login)).copied()
    }

    pub fn guardar_dispositivo(&mut self, login: &str, dispositivo_id: i64) {
        self.dispositivos.insert(chave_do_login(login), dispositivo_id);
    }

    pub fn sugestoes_ignoradas_de(&self, usuario_id: i64, conversa_id: i64) -> &[i64] {
        self.sugestoes_ignoradas
            .get(&format!("{usuario_id}:{conversa_id}"))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn ignorar_sugestoes(&mut self, usuario_id: i64, conversa_id: i64, pastas: Vec<i64>) {
        self.sugestoes_ignoradas
            .insert(format!("{usuario_id}:{conversa_id}"), pastas);
    }

    /// Os periféricos escolhidos (TODO 8.20): o microfone, a saída e a câmera.
    pub fn perifericos(&self) -> PerifericosEscolhidos {
        PerifericosEscolhidos {
            microfone: self.microfone_escolhido.clone(),
            saida: self.saida_dos_sons.clone(),
            camera: self.camera_escolhida.clone(),
        }
    }

    /// Guarda os periféricos `escolhidos`.
    pub fn guardar_perifericos(&mut self, escolhidos: &PerifericosEscolhidos) {
        self.microfone_escolhido = escolhidos.microfone.clone();
        self.saida_dos_sons = escolhidos.saida.clone();
        self.camera_escolhida = escolhidos.camera.clone();
    }
}

/// Por que as preferências não foram gravadas.
#[derive(Debug)]
pub enum ErroPreferencias {
    /// Sem `%APPDATA%` (nem `$HOME` fora do Windows): não há onde gravar.
    SemPasta,
    Arquivo(std::io::Error),
}

impl fmt::Display for ErroPreferencias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroPreferencias::SemPasta => f.write_str("sem pasta para as preferências (APPDATA)"),
            ErroPreferencias::Arquivo(e) => write!(f, "o arquivo das preferências: {e}"),
        }
    }
}

impl std::error::Error for ErroPreferencias {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroPreferencias::Arquivo(e) => Some(e),
            ErroPreferencias::SemPasta => None,
        }
    }
}

/// `%APPDATA%\Conversa\preferencias.json` (fora do Windows, `$XDG_CONFIG_HOME/conversa/preferencias.json`
/// ou `~/.config/conversa/preferencias.json`).
pub fn caminho_padrao_das_preferencias() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .filter(|p| !p.is_empty())
            .map(|p| PathBuf::from(p).join("Conversa").join("preferencias.json"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|h| !h.is_empty())
                    .map(|h| PathBuf::from(h).join(".config"))
            })
            .map(|p| p.join("conversa").join("preferencias.json"))
    }
}

/// As preferências na memória, gravadas a cada [`PreferenciasStore::alterar`].
#[derive(Debug)]
pub struct PreferenciasStore {
    caminho: PathBuf,
    atuais: Mutex<Preferencias>,
}

impl PreferenciasStore {
    /// Lê o arquivo. Sem arquivo, ou ilegível (editado à mão, de outro formato), começa do padrão; a
    /// próxima gravação o troca. A gravação atômica não deixa arquivo pela metade.
    pub fn abrir(caminho: PathBuf) -> Result<PreferenciasStore, ErroPreferencias> {
        let atuais = match ler_se_existir(&caminho).map_err(ErroPreferencias::Arquivo)? {
            Some(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
            None => Preferencias::default(),
        };
        Ok(PreferenciasStore {
            caminho,
            atuais: Mutex::new(atuais),
        })
    }

    /// As do sistema, em [`caminho_padrao_das_preferencias`].
    pub fn abrir_padrao() -> Result<PreferenciasStore, ErroPreferencias> {
        PreferenciasStore::abrir(caminho_padrao_das_preferencias().ok_or(ErroPreferencias::SemPasta)?)
    }

    pub fn caminho(&self) -> &Path {
        &self.caminho
    }

    /// Uma cópia das preferências atuais.
    pub fn ler(&self) -> Preferencias {
        self.travar().clone()
    }

    /// Muda e grava. Se a gravação falhar, nada muda (nem na memória).
    pub fn alterar(&self, mudanca: impl FnOnce(&mut Preferencias)) -> Result<(), ErroPreferencias> {
        let mut atuais = self.travar();
        let mut novas = atuais.clone();
        mudanca(&mut novas);
        let json = serde_json::to_vec_pretty(&novas).map_err(|e| ErroPreferencias::Arquivo(e.into()))?;
        gravar_atomico(&self.caminho, &json).map_err(ErroPreferencias::Arquivo)?;
        *atuais = novas;
        Ok(())
    }

    fn travar(&self) -> MutexGuard<'_, Preferencias> {
        // Envenenado = um *panic* dentro de uma mudança, que não chegou a trocar o valor.
        self.atuais.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
