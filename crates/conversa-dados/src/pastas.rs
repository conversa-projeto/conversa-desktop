//! As pastas de mensagens da conversa direta (≈ K `core/data` `pastas/PastasRepositorio.kt`; W
//! `stores/pastas.ts`; doc 01 §10.17; TODO 3.21, FC-223, CON-17; TODO 3.22, FC-318, MSG-23,
//! MSG-24).
//!
//! As pastas de cada conversa lida ficam na memória, como no Kotlin: o painel e o chat leem a
//! conversa ao abrir (`GET /pastas`), e criar, alterar e excluir mudam a lista na hora, com a
//! resposta do servidor. A ressincronização relê as lidas (algum aviso pode ter se perdido com o
//! socket fora do ar).
//!
//! **As marcas** (as pastas de cada mensagem, o `pastas` do `MensagemResposta`) ficam no banco,
//! junto das mensagens (a coluna `mensagem.pastas`), como no Room do Kotlin: o chat as lê de lá, e a
//! próxima leitura das mensagens traz as do servidor. Pôr, tirar, excluir e o WS 67 mudam as
//! marcas na hora; ler a lista tira das mensagens as marcas das pastas que sumiram (excluídas, ou
//! que deixaram de ser compartilhadas).
//!
//! **O WS 67** relê a lista da conversa, se ela já foi lida (o número de cada pasta é o do
//! servidor), e aplica às marcas o que o aviso diz, como o web e o Kotlin. O contorno da S32
//! (recarregar sem aplicar) não é preciso para as marcas: no `incluir`, os ids são os que o servidor
//! validou (da conversa da pasta); no `tirar`, eles vêm como o corpo veio, mas tirar a marca da
//! mensagem que não estava na pasta não muda nada (e a pasta é de uma conversa só).
//!
//! O número de cada pasta é o `mensagens` do servidor, como no web e no Kotlin: ele conta também
//! as mensagens ocultas (S31, pegadinha 90).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use conversa_banco::Banco;
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::pasta::{LIMITE_MENSAGENS_POR_VEZ, Pasta, ordenar_pastas, pastas_depois};
use conversa_rede::dto::{AlterarPastaRequisicao, CriarPastaRequisicao, MensagensDaPastaRequisicao};
use conversa_rede::tempo_real::AcaoDaPasta;
use conversa_rede::{ConversaApi, ErroApi};

use crate::no_banco::no_banco_da_conta;
use crate::{Estado, Eventos};

/// As pastas de cada conversa já lida, em ordem (a do servidor e do web).
pub type PastasPorConversa = BTreeMap<i64, Vec<Pasta>>;

pub struct PastasRepositorio {
    api: ConversaApi,
    /// As marcas das mensagens (a coluna `mensagem.pastas`).
    banco: Arc<Banco>,
    pastas: Estado<PastasPorConversa>,
    /// Uma pasta ganhou ou perdeu mensagens (aqui ou pelo WS 67): a pasta aberta relê.
    mensagens_mudaram: Eventos<i64>,
    /// Muda a cada [`limpar`](Self::limpar): a resposta pedida antes do fim da sessão não volta à
    /// memória.
    geracao: AtomicU64,
}

impl PastasRepositorio {
    pub fn new(api: ConversaApi, banco: Arc<Banco>) -> Self {
        Self {
            api,
            banco,
            pastas: Estado::new(BTreeMap::new()),
            mensagens_mudaram: Eventos::new(),
            geracao: AtomicU64::new(0),
        }
    }

    /// As pastas de cada conversa lida (o painel e o chat assinam).
    pub fn pastas(&self) -> &Estado<PastasPorConversa> {
        &self.pastas
    }

    /// O id da pasta que ganhou ou perdeu mensagens, aqui ou em outro lugar (o WS 67 com `acao`).
    pub fn mensagens_mudaram(&self) -> &Eventos<i64> {
        &self.mensagens_mudaram
    }

    /// As pastas da conversa, se ela já foi lida.
    pub fn da_conversa(&self, conversa_id: i64) -> Option<Vec<Pasta>> {
        self.pastas.atual().get(&conversa_id).cloned()
    }

    /// `GET /pastas`: lê e guarda as pastas da conversa, em ordem. A pasta que sumiu (excluída,
    /// ou que deixou de ser compartilhada comigo) sai junto, e as marcas dela saem das mensagens.
    pub async fn carregar(&self, conversa_id: i64) -> Result<Vec<Pasta>, ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        let geracao_do_banco = self.banco.geracao();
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
            self.limpar_marcas(geracao_do_banco, conversa_id, lista.iter().map(|p| p.id).collect())
                .await;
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

    /// `DELETE /pasta?id=` (só o dono): a pasta sai da lista, e a marca dela sai das mensagens; as
    /// mensagens ficam na conversa.
    pub async fn excluir(&self, pasta: &Pasta) -> Result<(), ErroApi> {
        let geracao = self.geracao.load(Ordering::SeqCst);
        let geracao_do_banco = self.banco.geracao();
        self.api.excluir_pasta(pasta.id).await?;
        let id = pasta.id;
        self.mudar_a_lista(geracao, pasta.conversa_id, move |lista| lista.retain(|p| p.id != id));
        if self.geracao.load(Ordering::SeqCst) == geracao {
            let ficam = self
                .da_conversa(pasta.conversa_id)
                .unwrap_or_default()
                .iter()
                .map(|p| p.id)
                .collect();
            self.limpar_marcas(geracao_do_banco, pasta.conversa_id, ficam).await;
        }
        Ok(())
    }

    /// `PUT /pasta/mensagens`: põe as mensagens já no servidor (id > 0) na pasta, de 500 em 500. A
    /// marca entra nas bolhas, a lista é relida (o número) e a pasta aberta relê.
    pub async fn por(&self, pasta: &Pasta, mensagens: &[i64]) -> Result<(), ErroApi> {
        let ids = sem_repetir(mensagens.iter().copied().filter(|&id| id > 0));
        if ids.is_empty() {
            return Ok(());
        }
        let geracao = self.geracao.load(Ordering::SeqCst);
        let geracao_do_banco = self.banco.geracao();
        for parte in ids.chunks(LIMITE_MENSAGENS_POR_VEZ) {
            let corpo = MensagensDaPastaRequisicao {
                pasta_id: pasta.id,
                mensagens: parte.to_vec(),
            };
            self.api.por_na_pasta(&corpo).await?;
        }
        self.depois_de_mudar(geracao, geracao_do_banco, pasta, ids, true).await;
        Ok(())
    }

    /// `DELETE /pasta/mensagens` (com o corpo JSON): tira as mensagens da pasta, de 500 em 500. A
    /// marca sai das bolhas, a lista é relida e a pasta aberta relê.
    pub async fn tirar(&self, pasta: &Pasta, mensagens: &[i64]) -> Result<(), ErroApi> {
        let ids = sem_repetir(mensagens.iter().copied());
        if ids.is_empty() {
            return Ok(());
        }
        let geracao = self.geracao.load(Ordering::SeqCst);
        let geracao_do_banco = self.banco.geracao();
        for parte in ids.chunks(LIMITE_MENSAGENS_POR_VEZ) {
            let corpo = MensagensDaPastaRequisicao {
                pasta_id: pasta.id,
                mensagens: parte.to_vec(),
            };
            self.api.tirar_da_pasta(&corpo).await?;
        }
        self.depois_de_mudar(geracao, geracao_do_banco, pasta, ids, false).await;
        Ok(())
    }

    /// `GET /pasta/mensagens`: 50 por página, da mais antiga para a mais nova; `antes` é a mais
    /// antiga já carregada (0: as mais recentes). As ocultas vêm junto (a tela esconde), e nada é
    /// marcado como recebido. Não vão ao banco: a pasta aberta guarda as dela.
    pub async fn mensagens(&self, pasta_id: i64, antes: i64) -> Result<Vec<Mensagem>, ErroApi> {
        let lista = self.api.mensagens_da_pasta(pasta_id, antes).await.inspect_err(|erro| {
            tracing::info!(pasta_id, "as mensagens da pasta não vieram: {}", erro.para_registro())
        })?;
        Ok(lista.into_iter().map(|dto| dto.para_modelo()).collect())
    }

    /// O WS 67: alguém (eu em outro aparelho, ou a outra pessoa na compartilhada) mexeu numa pasta
    /// da conversa. Com `acao`, a marca entra ou sai das `mensagens` (veja o começo do módulo) e a
    /// pasta aberta relê; a lista da conversa é relida, se já foi lida.
    pub async fn ao_aviso(&self, conversa_id: i64, pasta_id: i64, mensagens: &[i64], acao: Option<AcaoDaPasta>) {
        if let Some(acao) = acao
            && !mensagens.is_empty()
        {
            let geracao_do_banco = self.banco.geracao();
            let incluir = acao == AcaoDaPasta::Incluir;
            self.marcar(
                geracao_do_banco,
                sem_repetir(mensagens.iter().copied()),
                pasta_id,
                incluir,
            )
            .await;
        }
        if self.pastas.atual().contains_key(&conversa_id) {
            let _ = self.carregar(conversa_id).await;
        }
        if acao.is_some() {
            self.mensagens_mudaram.enviar(pasta_id);
        }
    }

    /// A ressincronização: relê as conversas já lidas (algum WS 67 pode ter se perdido).
    pub async fn recarregar_lidas(&self) {
        let lidas: Vec<i64> = self.pastas.atual().keys().copied().collect();
        for conversa_id in lidas {
            let _ = self.carregar(conversa_id).await;
        }
    }

    /// Saiu da conta (as marcas saem com o banco).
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

    /// Pôs ou tirou daqui: as marcas, a lista (o número) e a pasta aberta. A resposta que chega
    /// depois do fim da sessão não muda nada.
    async fn depois_de_mudar(&self, geracao: u64, geracao_do_banco: u64, pasta: &Pasta, ids: Vec<i64>, incluir: bool) {
        self.marcar(geracao_do_banco, ids, pasta.id, incluir).await;
        if self.geracao.load(Ordering::SeqCst) != geracao {
            return;
        }
        let _ = self.carregar(pasta.conversa_id).await;
        self.mensagens_mudaram.enviar(pasta.id);
    }

    /// A marca da `pasta_id` entra (`incluir`) ou sai das mensagens `ids` que estão no banco. Grava
    /// só se a conta ainda é a de quando o pedido saiu (`geracao_do_banco`).
    async fn marcar(&self, geracao_do_banco: u64, ids: Vec<i64>, pasta_id: i64, incluir: bool) {
        no_banco_da_conta(&self.banco, geracao_do_banco, "marcas das pastas", move |banco| {
            for parte in ids.chunks(LIMITE_MENSAGENS_POR_VEZ) {
                for linha in banco.pastas_das(parte)? {
                    let novas = pastas_depois(&linha.pastas, pasta_id, incluir);
                    if novas != linha.pastas {
                        banco.atualizar_pastas(linha.id, &novas)?;
                    }
                }
            }
            Ok(())
        })
        .await;
    }

    /// Tira das mensagens da conversa as marcas das pastas que não estão em `existentes`.
    async fn limpar_marcas(&self, geracao_do_banco: u64, conversa_id: i64, existentes: Vec<i64>) {
        no_banco_da_conta(&self.banco, geracao_do_banco, "marcas das pastas", move |banco| {
            for linha in banco.pastas_da_conversa(conversa_id)? {
                let ficam: Vec<i64> = linha
                    .pastas
                    .iter()
                    .copied()
                    .filter(|p| existentes.contains(p))
                    .collect();
                if ficam.len() != linha.pastas.len() {
                    banco.atualizar_pastas(linha.id, &ficam)?;
                }
            }
            Ok(())
        })
        .await;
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

/// Os ids na ordem em que vieram, sem repetir.
fn sem_repetir(ids: impl Iterator<Item = i64>) -> Vec<i64> {
    let mut vistos = std::collections::HashSet::new();
    ids.filter(|id| vistos.insert(*id)).collect()
}
