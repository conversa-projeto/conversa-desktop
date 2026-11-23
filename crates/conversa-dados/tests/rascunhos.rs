//! Teste da 7.18 (`TODO.md`, FC-519, ENV-23): o `RascunhosRepositorio`, com os casos do
//! `RascunhosRepositorioTest.kt` do Kotlin que valem aqui (a lista de conversas com o
//! "Rascunho:" é só do Kotlin) e os do desktop, com o banco em memória e o servidor falso (nada
//! sai da máquina):
//! - guarda o texto com as menções, os arquivos e a resposta, e o vazio apaga;
//! - as gravações seguidas valem na ordem;
//! - cada conta vê os seus (a chave do web, `usuarioId:conversaId`); sem sessão, nada;
//! - a gravação pedida antes do "Sair da conta" não chega ao banco depois dele;
//! - os arquivos que não se leem voltam como nenhum, com o texto;
//! - a citação volta do banco, só a da mesma conversa (o `MensagensRepositorio::buscar`).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use conversa_banco::{Banco, RascunhoEntidade};
use conversa_dados::{ConfigDoNucleo, MotivoDoFim, Nucleo, Rascunho, RascunhosRepositorio};
use conversa_modelo::Segredo;
use conversa_modelo::mensagem::TipoReferencia;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{ConversaFalsa, ServidorHttpFalso, sincronizacao_vazia};
use time::macros::datetime;

const ANA: i64 = 7;
const BRUNO: i64 = 8;
const PRAZO: Duration = Duration::from_secs(5);

fn sessao(usuario_id: i64) -> Sessao {
    Sessao {
        token: Segredo::new(format!("tok-{usuario_id}")),
        usuario_id,
        nome: "Conta de teste".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

struct Cenario {
    _servidor: ServidorHttpFalso,
    nucleo: Nucleo,
    banco: Arc<Banco>,
}

impl Cenario {
    /// O núcleo com o banco em memória, sem sessão.
    async fn sem_sessao() -> Self {
        let servidor = ServidorHttpFalso::subir().await;
        servidor.despachar(sincronizacao_vazia);
        let banco = Arc::new(Banco::em_memoria().expect("banco"));
        let nucleo = Nucleo::montar(
            tokio::runtime::Handle::current(),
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
        Self {
            _servidor: servidor,
            nucleo,
            banco,
        }
    }

    /// O mesmo, na conta da Ana.
    async fn na_conta() -> Self {
        let cenario = Self::sem_sessao().await;
        cenario.entrar(ANA).await;
        cenario
    }

    async fn entrar(&self, usuario_id: i64) {
        self.nucleo.sessao().salvar(sessao(usuario_id)).await;
        let mut usuario = self.nucleo.usuario();
        tokio::time::timeout(PRAZO, usuario.wait_for(|u| *u == Some(usuario_id)))
            .await
            .expect("o usuário da sessão")
            .expect("o estado existe");
    }

    fn rascunhos(&self) -> &RascunhosRepositorio {
        self.nucleo.rascunhos().expect("com o banco, há rascunhos")
    }
}

fn texto(texto: &str) -> Rascunho {
    Rascunho {
        texto: texto.into(),
        ..Rascunho::default()
    }
}

#[tokio::test]
async fn guarda_o_texto_os_arquivos_e_a_resposta_e_vazio_apaga() {
    let c = Cenario::na_conta().await;
    let rascunho = Rascunho {
        texto: "oi @[Bia](3)".into(),
        anexos: vec![PathBuf::from(r"C:\Users\ana\Imagens\foto.jpg")],
        referencia: Some((TipoReferencia::Resposta, 10)),
    };

    c.rascunhos().guardar(42, rascunho.clone()).await.expect("gravou");

    assert_eq!(c.rascunhos().ler(42).await, Some(rascunho));
    assert_eq!(c.rascunhos().ler(43).await, None);
    let salvo = c.banco.rascunho(ANA, 42).expect("lê").expect("no banco");
    assert_eq!(
        (salvo.referencia_tipo, salvo.referencia_mensagem_id),
        (Some(1), Some(10))
    );

    c.rascunhos().guardar(42, Rascunho::default()).await.expect("gravou");
    assert_eq!(c.rascunhos().ler(42).await, None);
    // Só espaços também é vazio.
    c.rascunhos().guardar(42, texto("oi")).await.expect("gravou");
    c.rascunhos().guardar(42, texto("  \n")).await.expect("gravou");
    assert_eq!(c.rascunhos().ler(42).await, None);
    // O `apagar` (a mensagem foi).
    c.rascunhos().guardar(42, texto("oi")).await.expect("gravou");
    c.rascunhos().apagar(42).await.expect("apagou");
    assert!(c.banco.rascunho(ANA, 42).expect("lê").is_none());
}

#[tokio::test]
async fn as_gravacoes_seguidas_valem_na_ordem() {
    let c = Cenario::na_conta().await;
    // As três pedidas antes de qualquer uma rodar: só a última fica.
    let a = c.rascunhos().guardar(42, texto("a"));
    let ab = c.rascunhos().guardar(42, texto("ab"));
    let abc = c.rascunhos().guardar(42, texto("abc"));
    abc.await.expect("gravou");
    ab.await.expect("terminou");
    a.await.expect("terminou");
    assert_eq!(c.rascunhos().ler(42).await.map(|r| r.texto).as_deref(), Some("abc"));

    // A pedida depois de um "apagar" vale; o "apagar" pedido depois de um texto também.
    let apagar = c.rascunhos().apagar(42);
    let de_novo = c.rascunhos().guardar(42, texto("de novo"));
    de_novo.await.expect("gravou");
    apagar.await.expect("terminou");
    assert_eq!(c.rascunhos().ler(42).await.map(|r| r.texto).as_deref(), Some("de novo"));
    let texto_antes = c.rascunhos().guardar(42, texto("antes"));
    let apagar = c.rascunhos().apagar(42);
    apagar.await.expect("apagou");
    texto_antes.await.expect("terminou");
    assert_eq!(c.rascunhos().ler(42).await, None);
}

#[tokio::test]
async fn cada_conta_ve_os_seus_rascunhos() {
    let c = Cenario::na_conta().await;
    c.rascunhos().guardar(42, texto("da Ana")).await.expect("gravou");

    // Outra conta no mesmo banco (o banco que não apagou): não vê o da Ana.
    c.entrar(BRUNO).await;
    assert_eq!(c.rascunhos().ler(42).await, None);
    c.rascunhos().guardar(42, texto("do Bruno")).await.expect("gravou");
    assert_eq!(
        c.rascunhos().ler(42).await.map(|r| r.texto).as_deref(),
        Some("do Bruno")
    );

    c.entrar(ANA).await;
    assert_eq!(c.rascunhos().ler(42).await.map(|r| r.texto).as_deref(), Some("da Ana"));
    assert_eq!(c.banco.rascunhos(ANA).expect("lê").len(), 1);
    assert_eq!(c.banco.rascunhos(BRUNO).expect("lê").len(), 1);
}

#[tokio::test]
async fn sem_sessao_nada_e_lido_nem_gravado() {
    let c = Cenario::sem_sessao().await;
    c.rascunhos().guardar(42, texto("sem conta")).await.expect("terminou");
    assert_eq!(c.rascunhos().ler(42).await, None);
    for conta in [0, ANA] {
        assert!(
            c.banco.rascunhos(conta).expect("lê").is_empty(),
            "nada na conta {conta}"
        );
    }
}

#[tokio::test]
async fn a_gravacao_pedida_antes_do_sair_da_conta_nao_chega_depois_dele() {
    let c = Cenario::na_conta().await;
    // O teste roda numa thread só: a gravação pedida ainda não rodou quando o banco é apagado
    // (o `apagar_tudo` do fim da sessão passa à geração seguinte).
    let pedida = c.rascunhos().guardar(42, texto("da conta que saiu"));
    c.banco.apagar_tudo().expect("apagou");
    pedida.await.expect("terminou");
    assert!(c.banco.rascunho(ANA, 42).expect("lê").is_none(), "não voltou ao banco");

    // O "Sair da conta" de verdade apaga o que estava gravado; depois dele, sem sessão, nada.
    c.rascunhos().guardar(42, texto("gravado")).await.expect("gravou");
    assert!(c.banco.rascunho(ANA, 42).expect("lê").is_some());
    c.nucleo.sair_da_conta().await;
    assert_eq!(c.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Saiu));
    assert!(c.banco.rascunho(ANA, 42).expect("lê").is_none(), "o sair apagou");
    c.rascunhos()
        .guardar(42, texto("depois do sair"))
        .await
        .expect("terminou");
    assert!(c.banco.rascunho(ANA, 42).expect("lê").is_none(), "sem sessão, nada");
}

#[tokio::test]
async fn os_arquivos_que_nao_se_leem_voltam_como_nenhum() {
    let c = Cenario::na_conta().await;
    c.banco
        .salvar_rascunho(&RascunhoEntidade {
            usuario_id: ANA,
            conversa_id: 42,
            texto: "o texto fica".into(),
            anexos_json: "{quebrado".into(),
            referencia_tipo: None,
            referencia_mensagem_id: None,
            atualizado_em: datetime!(2026-11-22 12:00:00 UTC),
        })
        .expect("gravou");
    assert_eq!(c.rascunhos().ler(42).await, Some(texto("o texto fica")));
}

/// A citação do rascunho volta pelo `MensagensRepositorio::buscar` (K `buscar`): a mensagem do
/// banco, só a desta conversa.
#[tokio::test]
async fn a_citacao_volta_do_banco_so_da_mesma_conversa() {
    let servidor = ServidorHttpFalso::subir().await;
    let conversa = ConversaFalsa::new(42, 5);
    servidor.despachar(move |r| conversa.responder(r));
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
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
    let mensagens = nucleo.mensagens().expect("com o banco, há mensagens");
    mensagens.carregar_recentes(42).await.expect("as recentes");

    let citada = mensagens.buscar(42, 3).await.expect("a 3 está no banco");
    assert_eq!((citada.id, citada.conversa_id), (3, 42));
    assert!(mensagens.buscar(43, 3).await.is_none(), "de outra conversa, não");
    assert!(mensagens.buscar(42, 999).await.is_none(), "fora do banco, não");
}
