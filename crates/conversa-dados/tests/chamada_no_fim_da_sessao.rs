//! A chamada no fim da sessão (TODO 6.2 e 2.4): o `Encerramento` acaba com a chamada pela
//! [`ChamadaDaSessao`] que o gerenciador liga ao núcleo, **depois** de fechar o socket e **antes**
//! de acabar com a sessão (o mesmo jeito dos toasts, 5.5). Com uma chamada falsa que anota o que vê
//! quando é chamada; o gerenciador de verdade fica nos testes do `conversa-chamada`.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use conversa_dados::{ChamadaDaSessao, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, sincronizacao_vazia};

/// O que a chamada viu quando o fim da sessão a chamou: o socket e se a sessão ainda existia.
type Visto = (EstadoConexao, bool);

struct ChamadaFalsa {
    nucleo: Nucleo,
    vistos: Mutex<Vec<Visto>>,
}

impl ChamadaDaSessao for ChamadaFalsa {
    fn encerrar_pelo_fim_da_sessao(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            let visto = (
                self.nucleo.tempo_real().estado(),
                self.nucleo.sessao().atual().is_some(),
            );
            self.vistos.lock().unwrap_or_else(PoisonError::into_inner).push(visto);
        })
    }
}

impl ChamadaFalsa {
    fn vistos(&self) -> Vec<Visto> {
        self.vistos.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

async fn montar() -> (ServidorHttpFalso, Arc<SocketFalso>, Nucleo) {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| {
        sincronizacao_vazia(r).or_else(|| Some(RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#)))
    });
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    (http, socket, nucleo)
}

fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-da-sessao".to_string()),
        usuario_id: 7,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

async fn na_conta(nucleo: &Nucleo, socket: &SocketFalso) {
    nucleo.sessao().salvar(sessao()).await;
    let _conexao = socket.proxima().await;
}

fn ligar(nucleo: &Nucleo) -> Arc<ChamadaFalsa> {
    let chamada = Arc::new(ChamadaFalsa {
        nucleo: nucleo.clone(),
        vistos: Mutex::new(Vec::new()),
    });
    let fraca: Weak<ChamadaFalsa> = Arc::downgrade(&chamada);
    nucleo.ligar_a_chamada(fraca);
    chamada
}

#[tokio::test]
async fn sair_da_conta_acaba_com_a_chamada_com_o_socket_ja_fechado_e_antes_da_sessao() {
    let (_http, socket, nucleo) = montar().await;
    na_conta(&nucleo, &socket).await;
    let chamada = ligar(&nucleo);

    nucleo.sair_da_conta().await;

    assert_eq!(chamada.vistos(), [(EstadoConexao::Desconectado, true)]);
    // Sem sessão, sair de novo não chama a chamada de novo.
    nucleo.sair_da_conta().await;
    assert_eq!(chamada.vistos().len(), 1);
}

#[tokio::test]
async fn o_401_acaba_com_a_chamada_pelo_mesmo_caminho() {
    let (http, socket, nucleo) = montar().await;
    na_conta(&nucleo, &socket).await;
    let chamada = ligar(&nucleo);
    http.despachar(|_| Some(RespostaFalsa::json(401, r#"{"error":"Token inválido ou expirado"}"#)));

    let _ = nucleo.api().minhas_permissoes().await;
    let mut sessao = nucleo.sessao().assinar();
    tokio::time::timeout(std::time::Duration::from_secs(5), sessao.wait_for(Option::is_none))
        .await
        .expect("a sessão acaba")
        .expect("o repositório existe");

    assert_eq!(chamada.vistos(), [(EstadoConexao::Desconectado, true)]);
}

#[tokio::test]
async fn a_chamada_que_ja_saiu_nao_e_chamada() {
    let (_http, socket, nucleo) = montar().await;
    na_conta(&nucleo, &socket).await;
    let chamada = ligar(&nucleo);
    drop(chamada);

    nucleo.sair_da_conta().await;

    assert!(nucleo.sessao().atual().is_none(), "o fim da sessão segue sem ela");
}
