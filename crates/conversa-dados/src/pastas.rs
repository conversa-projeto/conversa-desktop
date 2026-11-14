//! As pastas de mensagens da conversa direta (≈ K `core/data` `pastas/PastasRepositorio.kt`; W
//! `stores/pastas.ts`; doc 01 §10.17; TODO 3.21, FC-223, CON-17).
//!
//! As pastas de cada conversa lida ficam na memória, como no Kotlin: o painel lê a conversa ao
//! abrir (`GET /pastas`), e criar, alterar e excluir mudam a lista na hora, com a resposta do
//! servidor. O WS 67 relê a lista inteira da conversa, se ela já foi lida (o contorno da S32: o
//! aviso não diz o que mudou, e o "tirar" repete os ids que vieram, sem conferir). A
//! ressincronização relê as lidas (algum aviso pode ter se perdido com o socket fora do ar).
//!
//! O número de cada pasta é o `mensagens` do servidor, como no web e no Kotlin: ele conta também
//! as mensagens ocultas (S31, pegadinha 90). As marcas nas bolhas e a pasta aberta são da 3.22.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use conversa_modelo::pasta::{Pasta, ordenar_pastas};
use conversa_rede::dto::{AlterarPastaRequisicao, CriarPastaRequisicao};
use conversa_rede::{ConversaApi, ErroApi};

use crate::Estado;

/// As pastas de cada conversa já lida, em ordem (a do servidor e do web).
pub type PastasPorConversa = BTreeMap<i64, Vec<Pasta>>;

pub struct PastasRepositorio {
    api: ConversaApi,
    pastas: Estado<PastasPorConversa>,
    /// Muda a cada [`limpar`](Self::limpar): a resposta pedida antes do fim da sessão não volta à
    /// memória.
    geracao: AtomicU64,
}

impl PastasRepositorio {
    pub fn new(api: ConversaApi) -> Self {
        Self {
            api,
            pastas: Estado::new(BTreeMap::new()),
            geracao: AtomicU64::new(0),
        }
    }

    /// As pastas de cada conversa lida (o painel assina).
    pub fn pastas(&self) -> &Estado<PastasPorConversa> {
        &self.pastas
    }

    /// As pastas da conversa, se ela já foi lida.
    pub fn da_conversa(&self, conversa_id: i64) -> Option<Vec<Pasta>> {
        self.pastas.atual().get(&conversa_id).cloned()
    }

    /// `GET /pastas`: lê e guarda as pastas da conversa, em ordem. A pasta que sumiu (excluída,
    /// ou que deixou de ser compartilhada comigo) sai junto.
    pub async fn carregar(&self, conversa_id: i64) -> Result<Vec<Pasta>, ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        let mut lista: Vec<Pasta> = self
            .api
            .pastas(conversa_id)
            .await
            .inspect_err(|erro| tracing::info!(conversa_id, "as pastas não vieram: {}", erro.para_registro()))?
            .into_iter()
            .map(|dto| dto.para_modelo())
            .collect();
        ordenar_pastas(&mut lista);
        if self.geracao.load(Ordering::SeqCst) == geracao {
            let guardar = lista.clone();
            self.pastas.alterar(move |mapa| {
                mapa.insert(conversa_id, guardar);
            });
        }
        Ok(lista)
    }

    /// `PUT /pasta`: cria a pasta, sem cor e só minha (como o "+" do web), com o nome sem os
    /// espaços das pontas. Quem chama confere o nome vazio; o servidor recusa o comprido, a 51ª e
    /// a do grupo (o texto dele vem no erro).
    pub async fn criar(&self, conversa_id: i64, nome: &str) -> Result<Pasta, ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        let corpo = CriarPastaRequisicao {
            conversa_id,
            nome: nome.trim().to_owned(),
            cor: String::new(),
            compartilhada: false,
        };
        let nova = self.api.criar_pasta(&corpo).await?.para_modelo();
        let guardar = nova.clone();
        self.mudar_a_lista(geracao, conversa_id, move |lista| {
            lista.retain(|p| p.id != guardar.id);
            lista.push(guardar);
        });
        Ok(nova)
    }

    /// `PATCH /pasta {id, nome}` (só o dono), com o nome sem os espaços das pontas.
    pub async fn renomear(&self, pasta: &Pasta, nome: &str) -> Result<Pasta, ErroApi> {
        self.alterar(
            pasta,
            AlterarPastaRequisicao {
                id: pasta.id,
                nome: Some(nome.trim().to_owned()),
                ..AlterarPastaRequisicao::default()
            },
        )
        .await
    }

    /// `PATCH /pasta {id, cor}` (só o dono): `""` volta à cor do tema.
    pub async fn mudar_a_cor(&self, pasta: &Pasta, cor: &str) -> Result<Pasta, ErroApi> {
        self.alterar(
            pasta,
            AlterarPastaRequisicao {
                id: pasta.id,
                cor: Some(cor.to_owned()),
                ..AlterarPastaRequisicao::default()
            },
        )
        .await
    }

    /// `PATCH /pasta {id, compartilhada}` (só o dono): a outra pessoa da conversa passa a ver a
    /// pasta, ou deixa de ver.
    pub async fn compartilhar(&self, pasta: &Pasta, compartilhada: bool) -> Result<Pasta, ErroApi> {
        self.alterar(
            pasta,
            AlterarPastaRequisicao {
                id: pasta.id,
                compartilhada: Some(compartilhada),
                ..AlterarPastaRequisicao::default()
            },
        )
        .await
    }

    /// `DELETE /pasta?id=` (só o dono): a pasta sai da lista; as mensagens ficam na conversa.
    pub async fn excluir(&self, pasta: &Pasta) -> Result<(), ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        self.api.excluir_pasta(pasta.id).await?;
        let id = pasta.id;
        self.mudar_a_lista(geracao, pasta.conversa_id, move |lista| lista.retain(|p| p.id != id));
        Ok(())
    }

    /// O WS 67: alguém (eu em outro aparelho, ou a outra pessoa na compartilhada) mexeu numa
    /// pasta da conversa. Relê a lista inteira, se a conversa já foi lida (S32).
    pub async fn ao_aviso(&self, conversa_id: i64) {
        if self.pastas.atual().contains_key(&conversa_id) {
            let _ = self.carregar(conversa_id).await;
        }
    }

    /// A ressincronização: relê as conversas já lidas (algum WS 67 pode ter se perdido).
    pub async fn recarregar_lidas(&self) {
        let lidas: Vec<i64> = self.pastas.atual().keys().copied().collect();
        for conversa_id in lidas {
            let _ = self.carregar(conversa_id).await;
        }
    }

    /// Saiu da conta.
    pub fn limpar(&self) {
        self.geracao.fetch_add(1, Ordering::SeqCst);
        self.pastas.definir(BTreeMap::new());
    }

    async fn alterar(&self, pasta: &Pasta, corpo: AlterarPastaRequisicao) -> Result<Pasta, ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        let alterada = self.api.alterar_pasta(&corpo).await?.para_modelo();
        let guardar = alterada.clone();
        self.mudar_a_lista(geracao, pasta.conversa_id, move |lista| {
            match lista.iter_mut().find(|p| p.id == guardar.id) {
                Some(atual) => *atual = guardar,
                None => lista.push(guardar),
            }
        });
        Ok(alterada)
    }

    /// Muda a lista da conversa já lida e a põe em ordem de novo. A conversa que não foi lida
    /// fica para a leitura dela; a sessão que acabou não volta.
    fn mudar_a_lista(&self, geracao: u64, conversa_id: i64, mudar: impl FnOnce(&mut Vec<Pasta>)) {
        if self.geracao.load(Ordering::SeqCst) != geracao {
            return;
        }
        self.pastas.alterar(move |mapa| {
            if let Some(lista) = mapa.get_mut(&conversa_id) {
                mudar(lista);
                ordenar_pastas(lista);
            }
        });
    }
}
