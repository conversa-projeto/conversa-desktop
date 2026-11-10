//! A ressincronização no servidor de desenvolvimento (TODO 1.15), pelo TLS de verdade e com a CA
//! do mkcert: `cargo test -p conversa-dados --test sincronizacao_desenvolvimento -- --ignored
//! --nocapture` (uns 2 min e meio).
//!
//! ⚠️ Manda mensagens de uma conta de teste para outra (só no servidor local). Dois logins (o
//! nginx deixa 10 por minuto): `CONVERSA_LOGIN`/`CONVERSA_SENHA`, a conta do desktop (A, que
//! recebe), e `CONVERSA_LOGIN_B`/`CONVERSA_SENHA_B`, a que manda (B). As senhas nunca vão ao
//! repositório nem ao registro. `CONVERSA_SERVIDOR` troca o endereço (padrão
//! `https://localhost`) e `CONVERSA_FORA_S` o tempo com o socket fora (padrão 120).
//!
//! 1. A conecta e a ressincronização da conexão traz a lista;
//! 2. o socket de A cai (desligado de propósito) e, nesse tempo, B manda 3 mensagens na direta
//!    (criada se não existir): nada chega a A;
//! 3. A reconecta: as 3 chegam ao banco, cada uma uma vez só, e outra ressincronização não
//!    duplica nada;
//! 4. conectado, B manda a 4ª: o WS 2 dispara a busca e ela chega sozinha;
//!
//! e no fim A marca as 4 como lidas, para não deixar não lidas na conta de teste.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, SyncManager};
use conversa_rede::dto::{ConteudoEnvioDto, EnviarMensagemRequisicao, LoginRequisicao, LoginResposta};
use conversa_rede::http::{Method, Requisicao};
use conversa_rede::tempo_real::EstadoConexao;
use conversa_rede::{ServerConfig, Token};
use serde_json::{Value, json};

fn variavel(nome: &str) -> Option<String> {
    std::env::var(nome).ok().filter(|valor| !valor.trim().is_empty())
}

async fn entrar(endereco: &str, login: &str, senha: &str) -> (Nucleo, LoginResposta) {
    let nucleo = Nucleo::montar(tokio::runtime::Handle::current(), ConfigDoNucleo::default()).expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(endereco).expect("endereço válido"))
        .expect("salva");
    let conta = nucleo
        .api()
        .login(&LoginRequisicao {
            login: login.to_string(),
            senha: senha.to_string(),
            dispositivo_id: None,
        })
        .await
        .unwrap_or_else(|erro| panic!("login de {login}: {}", erro.para_registro()));
    nucleo.definir_token(Some(conta.token.clone()));
    println!("login de {login} (id {})", conta.id);
    (nucleo, conta)
}

async fn esperar_estado(nucleo: &Nucleo, esperado: EstadoConexao) {
    let mut estado = nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(Duration::from_secs(15), estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o estado não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

async fn ate_que(o_que: &str, prazo: Duration, condicao: impl Fn() -> bool) {
    let inicio = Instant::now();
    while !condicao() {
        assert!(inicio.elapsed() < prazo, "não aconteceu em {prazo:?}: {o_que}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// A direta de B com A (o servidor não deduplica: procura antes de criar, §11.3).
async fn direta(b: &Nucleo, a_id: i64) -> i64 {
    let conversas = b.api().conversas().await.expect("as conversas de B");
    if let Some(c) = conversas
        .iter()
        .find(|c| c.tipo == 1 && c.destinatario_id == Some(a_id))
    {
        return c.id;
    }
    let criada: Value = b
        .http()
        .json(
            Requisicao::api(Method::PUT, "conversa")
                .json(&json!({ "tipo": 1 }))
                .expect("json"),
        )
        .await
        .expect("cria a direta");
    let id = criada["id"].as_i64().expect("o id da conversa");
    b.http()
        .sem_resposta(
            Requisicao::api(Method::PUT, "conversa/usuario")
                .json(&json!({ "usuario_id": a_id, "conversa_id": id }))
                .expect("json"),
        )
        .await
        .expect("põe A na direta");
    println!("direta criada: {id}");
    id
}

async fn mandar(b: &Nucleo, conversa_id: i64, n: usize) -> i64 {
    let corpo = EnviarMensagemRequisicao {
        conversa_id,
        conteudos: vec![ConteudoEnvioDto {
            ordem: 1,
            tipo: 1,
            conteudo: Some(format!("Teste da sincronização do desktop (TODO 1.15): {n}/4")),
        }],
        ..EnviarMensagemRequisicao::default()
    };
    let enviada: Value = b
        .http()
        .json(Requisicao::api(Method::PUT, "mensagem").json(&corpo).expect("json"))
        .await
        .expect("B manda a mensagem");
    enviada["id"].as_i64().expect("o id da mensagem")
}

fn ids_da_conversa(banco: &Banco, conversa_id: i64) -> Vec<i64> {
    banco
        .mensagens_da_conversa(conversa_id)
        .expect("banco")
        .iter()
        .map(|m| m.mensagem.id)
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "⚠️ manda mensagens entre duas contas de teste: precisa do servidor de desenvolvimento e de CONVERSA_LOGIN/SENHA e CONVERSA_LOGIN_B/SENHA_B"]
async fn no_servidor_de_desenvolvimento_o_que_chegou_com_o_socket_fora_aparece_ao_religar() {
    let endereco = variavel("CONVERSA_SERVIDOR").unwrap_or_else(|| "https://localhost".into());
    let login_a = variavel("CONVERSA_LOGIN").expect("CONVERSA_LOGIN: a conta que recebe");
    let senha_a = variavel("CONVERSA_SENHA").expect("CONVERSA_SENHA");
    let login_b = variavel("CONVERSA_LOGIN_B").expect("CONVERSA_LOGIN_B: a conta que manda");
    let senha_b = variavel("CONVERSA_SENHA_B").expect("CONVERSA_SENHA_B");
    let fora = Duration::from_secs(
        variavel("CONVERSA_FORA_S")
            .map(|s| s.parse::<u64>().expect("CONVERSA_FORA_S em segundos"))
            .unwrap_or(120),
    );

    let (a, conta_a) = entrar(&endereco, &login_a, &senha_a).await;
    let (b, _) = entrar(&endereco, &login_b, &senha_b).await;
    let conversa_id = direta(&b, conta_a.id).await;

    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let sync = SyncManager::novo(
        tokio::runtime::Handle::current(),
        a.api().clone(),
        a.tempo_real().clone(),
        Arc::clone(&banco),
        Arc::new(Estado::new(Some(conta_a.id))),
        ConfigSincronizacao::default(),
    );
    sync.iniciar();

    // 1. Conecta: a ressincronização da conexão traz a lista.
    a.tempo_real().conectar(conta_a.token.clone());
    esperar_estado(&a, EstadoConexao::Conectado).await;
    ate_que("a lista de A com a direta", Duration::from_secs(15), || {
        banco.conversa(conversa_id).expect("banco").is_some()
    })
    .await;
    // A da conexão termina de gravar o que trouxe.
    tokio::time::sleep(Duration::from_secs(2)).await;
    let antes = ids_da_conversa(&banco, conversa_id);
    println!(
        "1. conectado; a direta {conversa_id} com {} mensagens no banco",
        antes.len()
    );

    // 2. O socket cai; B manda 3.
    a.tempo_real().desconectar();
    esperar_estado(&a, EstadoConexao::Desconectado).await;
    let inicio = Instant::now();
    let mut enviadas = Vec::new();
    for n in 1..=3 {
        enviadas.push(mandar(&b, conversa_id, n).await);
    }
    println!("2. socket fora; B mandou {enviadas:?}; esperando {fora:?}");
    tokio::time::sleep(fora.saturating_sub(inicio.elapsed())).await;
    let durante = ids_da_conversa(&banco, conversa_id);
    assert!(
        enviadas.iter().all(|id| !durante.contains(id)),
        "com o socket fora, nada chega (não há busca periódica sem a ConexaoTempoReal)"
    );

    // 3. Religa: tudo chega, uma vez cada.
    a.tempo_real().conectar(conta_a.token.clone());
    esperar_estado(&a, EstadoConexao::Conectado).await;
    ate_que("as 3 no banco de A", Duration::from_secs(15), || {
        let ids = ids_da_conversa(&banco, conversa_id);
        enviadas.iter().all(|id| ids.contains(id))
    })
    .await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    let depois = ids_da_conversa(&banco, conversa_id);
    let unicos: BTreeSet<i64> = depois.iter().copied().collect();
    assert_eq!(unicos.len(), depois.len(), "nenhuma duplicada");
    sync.ressincronizar().await;
    assert_eq!(
        ids_da_conversa(&banco, conversa_id),
        depois,
        "outra ressincronização não muda nada"
    );
    println!("3. religado: as 3 chegaram ({} na direta), sem duplicar", depois.len());

    // 4. Conectado: o WS 2 é o gatilho.
    let quarta = mandar(&b, conversa_id, 4).await;
    ate_que("a 4ª pelo WS 2", Duration::from_secs(10), || {
        ids_da_conversa(&banco, conversa_id).contains(&quarta)
    })
    .await;
    println!("4. a {quarta} chegou pelo WS 2");
    enviadas.push(quarta);

    // A conta de teste fica sem não lidas.
    for id in &enviadas {
        a.http()
            .sem_resposta(
                Requisicao::api(Method::POST, "mensagem/visualizar")
                    .json(&json!({ "conversa": conversa_id, "mensagem": id }))
                    .expect("json"),
            )
            .await
            .expect("A marca como lida");
    }
    a.tempo_real().desconectar();
    a.definir_token(None::<Token>);
}
