//! O rascunho do campo de cada conversa (TODO 7.18, FC-519, ENV-23; K `core/data`
//! `rascunhos/RascunhosRepositorio.kt`; W `services/rascunhos.ts` e o rascunho do
//! `MessageInput.vue`): o texto com as menções no formato do servidor (`@[Nome](id)`), os
//! arquivos da faixa do campo e a mensagem que o campo responde, um por conta e conversa, na
//! tabela `rascunho` do banco local (a versão 2 do esquema).
//!
//! - **Por conta**, com a chave do web (`usuarioId:conversaId`): o banco é apagado no "Sair da
//!   conta" (W2, 2.4), e mesmo o banco que não apagou não mostra o rascunho de uma conta a outra.
//! - **Vazio apaga** (W `gravarRascunho`; K `guardar`).
//! - **Na ordem:** as gravações seguidas da mesma conversa valem na ordem em que foram pedidas; a
//!   mais antiga que chegue atrasada é ignorada (K, a `versao` de cada conversa).
//! - **Nada depois do "Sair da conta"** (registro `2026-11-13-14`): a gravação anota a geração do
//!   banco **antes** de olhar a sessão e grava pelo `no_banco_da_conta`. O fim da sessão tira a
//!   sessão antes de apagar o banco: a pedida antes do fim não chega depois do `apagar_tudo`, e a
//!   pedida depois dele não acha a sessão.
//! - O texto, as menções e os caminhos dos arquivos nunca vão ao registro.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_banco::{Banco, RascunhoEntidade};
use conversa_modelo::Relogio;
use conversa_modelo::mensagem::TipoReferencia;
use serde::{Deserialize, Serialize};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::no_banco::{no_banco, no_banco_da_conta};
use crate::sessao::SessaoRepositorio;

/// O rascunho do campo de uma conversa (K `Rascunho`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rascunho {
    /// O texto do campo, com as menções no formato do servidor (`@[Nome](id)`).
    pub texto: String,
    /// Os arquivos da faixa do campo, na ordem: os caminhos (ao voltar, cada um é lido de novo).
    pub anexos: Vec<PathBuf>,
    /// A mensagem que o campo responde: o tipo da referência e o id dela no servidor.
    pub referencia: Option<(TipoReferencia, i64)>,
}

impl Rascunho {
    /// Nada a guardar (K `vazio`: o texto só com espaços também).
    pub fn vazio(&self) -> bool {
        self.texto.trim().is_empty() && self.anexos.is_empty() && self.referencia.is_none()
    }
}

/// Um arquivo da faixa no `anexosJson` (≈ K `AnexoRascunhoDto`, só com o caminho: o nome, o
/// tamanho e o tipo são lidos do arquivo de novo ao voltar, que pode ter mudado ou sumido).
#[derive(Debug, Serialize, Deserialize)]
struct AnexoDoRascunho {
    caminho: String,
}

/// Os rascunhos da conta da sessão, no banco local. Clonar é barato (o mesmo repositório).
#[derive(Clone)]
pub struct RascunhosRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    banco: Arc<Banco>,
    sessao: SessaoRepositorio,
    relogio: Arc<dyn Relogio>,
    /// A última gravação pedida de cada conta e conversa (K `versoes`). A trava fica com a
    /// gravação até o fim: duas da mesma conversa nunca se cruzam no banco.
    versoes: Mutex<HashMap<(i64, i64), u64>>,
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl RascunhosRepositorio {
    pub(crate) fn new(rt: Handle, banco: Arc<Banco>, sessao: SessaoRepositorio, relogio: Arc<dyn Relogio>) -> Self {
        Self {
            interno: Arc::new(Interno {
                rt,
                banco,
                sessao,
                relogio,
                versoes: Mutex::new(HashMap::new()),
            }),
        }
    }

    /// O rascunho da conversa `conversa_id` na conta da sessão (`None`: sem rascunho, sem sessão
    /// ou o banco que falhou, que vai ao registro). O `anexosJson` que não se lê volta sem os
    /// arquivos (o texto e a resposta ficam).
    pub async fn ler(&self, conversa_id: i64) -> Option<Rascunho> {
        let usuario_id = self.interno.sessao.atual()?.usuario_id;
        let salvo = no_banco(&self.interno.banco, "o rascunho", move |b| {
            b.rascunho(usuario_id, conversa_id)
        })
        .await
        .flatten()?;
        Some(Rascunho {
            texto: salvo.texto,
            anexos: anexos_do_json(&salvo.anexos_json),
            referencia: salvo
                .referencia_tipo
                .zip(salvo.referencia_mensagem_id)
                .map(|(tipo, id)| (TipoReferencia::de(tipo), id)),
        })
    }

    /// Grava o rascunho da conversa `conversa_id` na conta da sessão, fora da thread de quem
    /// chama (K `guardar`, no escopo do app: o chat que fecha não perde o último); o vazio apaga.
    /// Sem sessão, nada. A tarefa devolvida termina com a gravação feita (ou deixada de lado: uma
    /// mais nova da mesma conversa já foi pedida, ou a conta saiu).
    pub fn guardar(&self, conversa_id: i64, rascunho: Rascunho) -> JoinHandle<()> {
        // A geração antes da sessão: o fim da sessão tira a sessão antes de apagar o banco.
        let geracao = self.interno.banco.geracao();
        let Some(usuario_id) = self.interno.sessao.atual().map(|s| s.usuario_id) else {
            return self.interno.rt.spawn(async {});
        };
        let chave = (usuario_id, conversa_id);
        let versao = {
            let mut versoes = travar(&self.interno.versoes);
            let versao = versoes.entry(chave).or_default();
            *versao += 1;
            *versao
        };
        let entidade = (!rascunho.vazio()).then(|| RascunhoEntidade {
            usuario_id,
            conversa_id,
            anexos_json: anexos_em_json(&rascunho.anexos),
            referencia_tipo: rascunho.referencia.map(|(tipo, _)| tipo.codigo()),
            referencia_mensagem_id: rascunho.referencia.map(|(_, id)| id),
            texto: rascunho.texto,
            atualizado_em: self.interno.relogio.agora(),
        });
        let interno = Arc::clone(&self.interno);
        self.interno.rt.spawn(async move {
            let banco = Arc::clone(&interno.banco);
            let _ = no_banco_da_conta(&banco, geracao, "o rascunho", move |b| {
                let versoes = travar(&interno.versoes);
                if versoes.get(&chave) != Some(&versao) {
                    return Ok(());
                }
                match &entidade {
                    Some(entidade) => b.salvar_rascunho(entidade),
                    None => b.apagar_rascunho(usuario_id, conversa_id),
                }
            })
            .await;
        })
    }

    /// Apaga o rascunho da conversa `conversa_id` (a mensagem foi: W `limparCampo`).
    pub fn apagar(&self, conversa_id: i64) -> JoinHandle<()> {
        self.guardar(conversa_id, Rascunho::default())
    }
}

/// Os caminhos no `anexosJson`. O caminho que não é texto (um nome fora do Unicode no Windows)
/// fica de fora, sem ir ao registro.
fn anexos_em_json(anexos: &[PathBuf]) -> String {
    let lista: Vec<AnexoDoRascunho> = anexos
        .iter()
        .filter_map(|caminho| {
            let caminho = caminho.to_str();
            if caminho.is_none() {
                tracing::warn!("um arquivo do rascunho tem o caminho fora do Unicode: fica de fora");
            }
            caminho.map(|c| AnexoDoRascunho { caminho: c.to_owned() })
        })
        .collect();
    serde_json::to_string(&lista).unwrap_or_else(|erro| {
        tracing::warn!(tipo = ?erro.classify(), "os arquivos do rascunho não viraram JSON: ficam de fora");
        "[]".to_owned()
    })
}

/// Os caminhos do `anexosJson`; o que não se lê dá nenhum.
fn anexos_do_json(json: &str) -> Vec<PathBuf> {
    match serde_json::from_str::<Vec<AnexoDoRascunho>>(json) {
        Ok(lista) => lista.into_iter().map(|a| PathBuf::from(a.caminho)).collect(),
        Err(erro) => {
            tracing::warn!(tipo = ?erro.classify(), "os arquivos do rascunho não foram lidos: ficam de fora");
            Vec::new()
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_caminhos_vao_e_voltam_pelo_json() {
        let anexos = vec![
            PathBuf::from(r"C:\Users\ana\Documentos\pauta da reunião.pdf"),
            PathBuf::from(r"C:\Users\ana\Imagens\foto.png"),
        ];
        let json = anexos_em_json(&anexos);
        assert_eq!(anexos_do_json(&json), anexos);
        assert_eq!(anexos_em_json(&[]), "[]");
    }

    #[test]
    fn o_json_que_nao_se_le_da_nenhum_arquivo() {
        assert!(anexos_do_json("").is_empty());
        assert!(anexos_do_json("{\"caminho\": 1}").is_empty());
    }

    #[test]
    fn vazio_e_sem_texto_sem_arquivo_e_sem_resposta() {
        assert!(Rascunho::default().vazio());
        assert!(
            Rascunho {
                texto: "  \n ".into(),
                ..Rascunho::default()
            }
            .vazio()
        );
        assert!(
            !Rascunho {
                referencia: Some((TipoReferencia::Resposta, 10)),
                ..Rascunho::default()
            }
            .vazio()
        );
        assert!(
            !Rascunho {
                anexos: vec![PathBuf::from("a.txt")],
                ..Rascunho::default()
            }
            .vazio()
        );
    }

    /// A gravação que ficou para trás (uma mais nova da mesma conversa já foi pedida) não passa
    /// por cima da nova (K, a `versao`). O runtime do teste só roda a tarefa da velha no `await`:
    /// antes dele, a versão da conversa sobe como se a nova tivesse sido pedida.
    #[tokio::test]
    async fn a_gravacao_que_ficou_para_tras_nao_chega_ao_banco() {
        use conversa_modelo::Segredo;
        use conversa_modelo::sessao::Sessao;
        use conversa_rede::ServerConfig;
        use conversa_rede::http::ConfigHttp;
        use conversa_testes::{ServidorHttpFalso, sincronizacao_vazia};

        use crate::{ConfigDoNucleo, Nucleo};

        let servidor = ServidorHttpFalso::subir().await;
        servidor.despachar(sincronizacao_vazia);
        let banco = Arc::new(Banco::em_memoria().expect("banco"));
        let nucleo = Nucleo::montar(
            Handle::current(),
            ConfigDoNucleo {
                banco: Some(Arc::clone(&banco)),
                http: ConfigHttp {
                    repetir_apos: Vec::new(),
                    ..ConfigHttp::default()
                },
                ..ConfigDoNucleo::default()
            },
        )
        .expect("núcleo");
        nucleo
            .servidor()
            .salvar(ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço"))
            .expect("servidor salvo");
        nucleo
            .sessao()
            .salvar(Sessao {
                token: Segredo::new(String::from("tok-7")),
                usuario_id: 7,
                nome: "Conta de teste".into(),
                email: None,
                telefone: None,
                avatar_identificador: None,
                dispositivo_id: Some(12),
            })
            .await;
        let rascunhos = nucleo.rascunhos().expect("com o banco, há rascunhos").clone();

        let velha = rascunhos.guardar(
            42,
            Rascunho {
                texto: "a velha".into(),
                ..Rascunho::default()
            },
        );
        if let Some(versao) = travar(&rascunhos.interno.versoes).get_mut(&(7, 42)) {
            *versao += 1;
        }
        velha.await.expect("a gravação termina");
        assert_eq!(
            banco.rascunho(7, 42).expect("lê o banco"),
            None,
            "a velha não passa por cima"
        );
    }
}
