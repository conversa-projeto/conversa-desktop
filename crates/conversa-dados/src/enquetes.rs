//! As enquetes (votação em grupo; TODO 7.15 e 7.16, FC-516 e FC-517; ≈ K `core/data`
//! `enquetes/EnquetesRepositorio.kt`; W `stores/enquetes.ts`; doc 01 §10.13).
//!
//! - **A mensagem leva só o id** (o conteúdo tipo 8): a votação vem do `GET /enquete?id=` e fica
//!   na memória, por id ([`EnquetesRepositorio::enquetes`]); as bolhas leem daqui;
//! - **leituras simultâneas** da mesma votação viram uma só, como o `lendo` do web e o
//!   `emAndamento` do Kotlin: quem pede enquanto a primeira está no ar espera a resposta dela;
//! - **votar, encerrar e mudar a data final** voltam a votação inteira, que substitui a guardada;
//!   votar manda sempre a lista completa (pegadinha 48);
//! - **o WS 62** relê só a votação que já foi lida (alguma bolha a abriu): as outras ficam para
//!   quando aparecerem;
//! - **criar** (`PUT /enquete`, só grupo) manda as opções preenchidas, sem os espaços das pontas,
//!   e a data final em ISO; a mensagem da votação chega pelo fluxo de sempre (WS 2);
//! - **o fim da sessão** esquece tudo, e a resposta pedida antes dele não volta.
//!
//! A pergunta, as opções e os nomes são conteúdo de mensagem: nada disso vai ao registro.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_modelo::enquete::{Enquete, opcoes_preenchidas};
use conversa_rede::dto::{CriarEnqueteRequisicao, EnqueteDto};
use conversa_rede::json::escrever_instante;
use conversa_rede::{ConversaApi, ErroApi};
use time::OffsetDateTime;

use crate::Estado;

/// As votações já lidas, por id.
pub type EnquetesPorId = HashMap<i64, Enquete>;

/// As leituras de uma votação: uma de cada vez, e quem esperou a vez pega o resultado da que
/// terminou enquanto esperava.
#[derive(Default)]
struct Leituras {
    /// Quantas leituras terminaram (quem chega anota antes de esperar a vez).
    feitas: AtomicU64,
    /// A vez, com o resultado da última leitura.
    vez: tokio::sync::Mutex<Option<Result<Enquete, ErroApi>>>,
}

pub struct EnquetesRepositorio {
    api: ConversaApi,
    enquetes: Estado<EnquetesPorId>,
    leituras: Mutex<HashMap<i64, Arc<Leituras>>>,
    /// Muda a cada [`limpar`](Self::limpar): a resposta pedida antes do fim da sessão não entra.
    geracao: AtomicU64,
}

fn trava<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl EnquetesRepositorio {
    pub(crate) fn new(api: ConversaApi) -> Self {
        Self {
            api,
            enquetes: Estado::default(),
            leituras: Mutex::default(),
            geracao: AtomicU64::new(0),
        }
    }

    /// As votações já lidas (as bolhas assinam e se refazem quando muda).
    pub fn enquetes(&self) -> &Estado<EnquetesPorId> {
        &self.enquetes
    }

    /// A votação `id`, se já foi lida.
    pub fn enquete(&self, id: i64) -> Option<Enquete> {
        self.enquetes.assinar().borrow().get(&id).cloned()
    }

    /// A votação `id`: a guardada ou, sem ela, o `GET /enquete?id=` (W `carregar(id)`).
    pub async fn abrir(&self, id: i64) -> Result<Enquete, ErroApi> {
        match self.enquete(id) {
            Some(guardada) => Ok(guardada),
            None => self.carregar(id).await,
        }
    }

    /// `GET /enquete?id=`, sempre do servidor (K `carregar`). Duas bolhas pedindo a mesma votação
    /// ao mesmo tempo fazem uma leitura só: a segunda espera a primeira e fica com o resultado
    /// dela, também com o erro.
    pub async fn carregar(&self, id: i64) -> Result<Enquete, ErroApi> {
        let leituras = Arc::clone(trava(&self.leituras).entry(id).or_default());
        let antes = leituras.feitas.load(Ordering::SeqCst);
        let mut vez = leituras.vez.lock().await;
        if leituras.feitas.load(Ordering::SeqCst) != antes
            && let Some(resultado) = vez.as_ref()
        {
            return resultado.clone();
        }
        let geracao = self.geracao.load(Ordering::SeqCst);
        let resultado = self.api.enquete(id).await.map(EnqueteDto::para_modelo);
        match &resultado {
            Ok(enquete) => self.guardar(geracao, enquete.clone()),
            Err(erro) => tracing::info!(%erro, enquete = id, "a votação não abriu"),
        }
        *vez = Some(resultado.clone());
        leituras.feitas.fetch_add(1, Ordering::SeqCst);
        resultado
    }

    /// WS 62 (alguém votou, tirou o voto, encerrou ou mudou a data final): relê só a votação que
    /// já foi lida (W `aoAtualizar`). Na falha, fica a de antes.
    pub async fn ao_atualizar(&self, id: i64) {
        if self.enquetes.assinar().borrow().contains_key(&id) {
            let _ = self.carregar(id).await;
        }
    }

    /// `POST /enquete/votar`: o meu voto passa a ser `opcoes` (vazia tira). A resposta substitui a
    /// guardada.
    pub async fn votar(&self, id: i64, opcoes: &[i64]) -> Result<Enquete, ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        let resultado = self.api.votar_enquete(id, opcoes).await;
        self.depois(geracao, resultado)
    }

    /// `POST /enquete/encerrar` ("Encerrar votação"): ninguém vota mais.
    pub async fn encerrar(&self, id: i64) -> Result<Enquete, ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        let resultado = self.api.encerrar_enquete(id).await;
        self.depois(geracao, resultado)
    }

    /// `PATCH /enquete`: define ou muda a data final; `None` tira a data (`encerra_em: null`).
    pub async fn alterar_prazo(&self, id: i64, encerra_em: Option<OffsetDateTime>) -> Result<Enquete, ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        let resultado = self
            .api
            .alterar_prazo_enquete(id, encerra_em.map(escrever_instante))
            .await;
        self.depois(geracao, resultado)
    }

    /// `PUT /enquete` (só grupo): a pergunta sem os espaços das pontas, as opções preenchidas e a
    /// data final, se houver. Devolve o id da votação; a mensagem dela chega pelo WS 2 (e por quem
    /// chamou, que relê as mensagens da conversa, como o web).
    pub async fn criar(
        &self,
        conversa_id: i64,
        pergunta: &str,
        opcoes: &[String],
        multipla: bool,
        encerra_em: Option<OffsetDateTime>,
    ) -> Result<i64, ErroApi> {
        let corpo = CriarEnqueteRequisicao {
            conversa_id,
            pergunta: pergunta.trim().to_owned(),
            opcoes: opcoes_preenchidas(opcoes),
            multipla,
            encerra_em: encerra_em.map(escrever_instante),
        };
        let criada = self.api.criar_enquete(&corpo).await?;
        tracing::info!(conversa = conversa_id, enquete = criada.enquete_id, "votação criada");
        Ok(criada.enquete_id)
    }

    /// O fim da sessão: esquece as votações; o que estava no ar não volta.
    pub fn limpar(&self) {
        self.geracao.fetch_add(1, Ordering::SeqCst);
        trava(&self.leituras).clear();
        self.enquetes.definir(EnquetesPorId::new());
    }

    /// A resposta de votar, encerrar ou mudar a data: guarda a votação que voltou.
    fn depois(&self, geracao: u64, resultado: Result<EnqueteDto, ErroApi>) -> Result<Enquete, ErroApi> {
        let enquete = resultado.map(EnqueteDto::para_modelo)?;
        self.guardar(geracao, enquete.clone());
        Ok(enquete)
    }

    fn guardar(&self, geracao: u64, enquete: Enquete) {
        if self.geracao.load(Ordering::SeqCst) != geracao {
            return;
        }
        self.enquetes.alterar(|enquetes| {
            enquetes.insert(enquete.id, enquete);
        });
    }
}
