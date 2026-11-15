//! A ordem do fim da sessão num teste só (a junção da rodada 5: o `Encerramento` do 2.4 com a
//! chamada da 6.2 e os toasts da 5.5): o socket fecha, a chamada acaba, os toasts da conta fecham e
//! só então a sessão acaba (o token sai e a tela vai para o login), como o `sair()` do web, que
//! limpa tudo antes do `auth.logout()`.
//!
//! A ordem sai do registro (o `tracing`), que é escrito na hora, na thread do teste: o binário tem
//! um teste só e começa pela captura (o aviso do `RegistroCapturado`). A chamada é uma falsa que
//! registra quando acaba e anota o que viu; o gerenciador de verdade fica nos testes do
//! `conversa-chamada`.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use conversa_banco::Banco;
use conversa_dados::{ChamadaDaSessao, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_testes::{RegistroCapturado, RespostaFalsa, ServidorHttpFalso, SocketFalso, sincronizacao_vazia};

const A_CHAMADA_ACABOU: &str = "a chamada falsa acabou";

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
            tracing::info!("{A_CHAMADA_ACABOU}");
        })
    }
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

#[tokio::test]
async fn sair_da_conta_fecha_o_socket_a_chamada_os_toasts_e_por_ultimo_a_sessao() {
    let (registro, _guarda) = RegistroCapturado::instalar();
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
            // Com o banco, o núcleo tem os toasts (5.3).
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    assert!(nucleo.toasts().is_some(), "os toasts, com o banco");
    nucleo.sessao().salvar(sessao()).await;
    let _conexao = socket.proxima().await;
    let chamada = Arc::new(ChamadaFalsa {
        nucleo: nucleo.clone(),
        vistos: Mutex::new(Vec::new()),
    });
    let fraca: Weak<ChamadaFalsa> = Arc::downgrade(&chamada);
    nucleo.ligar_a_chamada(fraca);

    nucleo.sair_da_conta().await;

    let linhas = registro.linhas();
    let inicio = linhas
        .iter()
        .position(|l| l.contains("sair da conta (pedido da pessoa)"))
        .expect("o pedido no registro");
    let depois = &linhas[inicio..];
    let onde = |trecho: &str| {
        depois
            .iter()
            .position(|l| l.contains(trecho))
            .unwrap_or_else(|| panic!("sem a linha \"{trecho}\" no registro: {depois:#?}"))
    };
    let ordem = [
        onde("desligar o tempo real"),
        onde(A_CHAMADA_ACABOU),
        onde("os toasts da conta fecham"),
        onde("fim da sessão"),
        onde("os dados da conta foram apagados"),
    ];
    assert!(
        ordem.windows(2).all(|par| par[0] < par[1]),
        "a ordem: o socket, a chamada, os toasts, a sessão e os dados ({ordem:?}): {depois:#?}"
    );
    // A chamada viu o socket já fechado e a sessão ainda aberta.
    assert_eq!(
        *chamada.vistos.lock().unwrap_or_else(PoisonError::into_inner),
        [(EstadoConexao::Desconectado, true)]
    );
    assert!(nucleo.sessao().atual().is_none());
}
