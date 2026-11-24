//! Um servidor HTTP/1.1 falso em `127.0.0.1` (≈ o `MockWebServer` dos testes do Kotlin): responde
//! o que o teste enfileirou, na ordem, e guarda cada requisição que chegou. É o *fake* da
//! `ConversaApi`: o teste aponta o cliente de verdade para ele.
//!
//! Quando as requisições vão em paralelo (a ressincronização do `SyncManager`, 1.15), a ordem de
//! chegada não é fixa: o [`ServidorHttpFalso::despachar`] responde pela requisição (o método, o
//! caminho, os parâmetros), como o `Dispatcher` do `MockWebServer`.
//!
//! Uma requisição por conexão (`Connection: close`), o que deixa cada caso previsível.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

/// O que o servidor falso responde a uma requisição.
#[derive(Debug, Clone)]
pub struct RespostaFalsa {
    status: u16,
    cabecalhos: Vec<(String, String)>,
    corpo: Vec<u8>,
    atraso_do_corpo: Option<Duration>,
    fechar_sem_responder: bool,
}

impl RespostaFalsa {
    /// Um corpo JSON (`application/json; charset=utf-8`).
    pub fn json(status: u16, corpo: &str) -> Self {
        Self::com_corpo(status, "application/json; charset=utf-8", corpo.as_bytes().to_vec())
    }

    /// Uma página HTML, como a do nginx sem a API.
    pub fn html(status: u16, corpo: &str) -> Self {
        Self::com_corpo(status, "text/html", corpo.as_bytes().to_vec())
    }

    /// Bytes com o tipo dado (um download).
    pub fn com_corpo(status: u16, tipo: &str, corpo: Vec<u8>) -> Self {
        Self {
            status,
            cabecalhos: vec![("Content-Type".into(), tipo.into())],
            corpo,
            atraso_do_corpo: None,
            fechar_sem_responder: false,
        }
    }

    /// Só o status, sem corpo.
    pub fn vazia(status: u16) -> Self {
        Self {
            status,
            cabecalhos: Vec::new(),
            corpo: Vec::new(),
            atraso_do_corpo: None,
            fechar_sem_responder: false,
        }
    }

    /// Lê a requisição e fecha a conexão sem responder (a conexão que caiu).
    pub fn fechar_sem_responder() -> Self {
        Self {
            fechar_sem_responder: true,
            ..Self::vazia(0)
        }
    }

    /// Manda os cabeçalhos na hora e o corpo só depois de `atraso`.
    pub fn com_atraso(mut self, atraso: Duration) -> Self {
        self.atraso_do_corpo = Some(atraso);
        self
    }

    pub fn cabecalho(mut self, nome: &str, valor: &str) -> Self {
        self.cabecalhos.push((nome.into(), valor.into()));
        self
    }
}

/// Uma requisição que chegou ao servidor falso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequisicaoRecebida {
    pub metodo: String,
    /// O caminho com a *query*, como veio (codificado).
    pub alvo: String,
    pub cabecalhos: Vec<(String, String)>,
    /// O corpo; vazio quando passou do [`ServidorHttpFalso::descartar_corpos_acima`].
    pub corpo: Vec<u8>,
    /// Quantos bytes o corpo teve (guardado ou descartado).
    pub tamanho_do_corpo: u64,
    /// O [`ResumoFnv`] do corpo inteiro (guardado ou descartado): o teste confere o arquivo grande
    /// que chegou sem guardá-lo.
    pub resumo_do_corpo: u64,
}

/// O FNV-1a de 64 bits, aos pedaços: o resumo do corpo que o servidor falso descarta (não é
/// criptográfico; só confere que os bytes chegaram iguais e na ordem).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumoFnv(u64);

impl ResumoFnv {
    pub fn novo() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    pub fn juntar(&mut self, pedaco: &[u8]) {
        for byte in pedaco {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    pub fn valor(self) -> u64 {
        self.0
    }

    /// O resumo de `dados` de uma vez.
    pub fn de(dados: &[u8]) -> u64 {
        let mut resumo = Self::novo();
        resumo.juntar(dados);
        resumo.valor()
    }
}

impl Default for ResumoFnv {
    fn default() -> Self {
        Self::novo()
    }
}

impl RequisicaoRecebida {
    /// O caminho, sem a *query*.
    pub fn caminho(&self) -> &str {
        self.alvo.split('?').next().unwrap_or_default()
    }

    /// A *query* como veio, codificada.
    pub fn consulta_crua(&self) -> Option<&str> {
        self.alvo.split_once('?').map(|(_, consulta)| consulta)
    }

    /// O valor de um parâmetro da *query*, decodificado (`%XX` e `+`).
    pub fn parametro(&self, nome: &str) -> Option<String> {
        self.consulta_crua()?.split('&').find_map(|par| {
            let (n, v) = par.split_once('=').unwrap_or((par, ""));
            (decodificar(n) == nome).then(|| decodificar(v))
        })
    }

    /// Um cabeçalho, sem diferenciar maiúsculas no nome.
    pub fn cabecalho(&self, nome: &str) -> Option<&str> {
        self.cabecalhos
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(nome))
            .map(|(_, v)| v.as_str())
    }

    /// O corpo como texto (UTF-8 estrito: o teste de acentos quer saber se veio certo).
    pub fn corpo_texto(&self) -> Option<&str> {
        std::str::from_utf8(&self.corpo).ok()
    }
}

/// Quem responde pela requisição: `None` passa para a fila.
type Despachante = dyn Fn(&RequisicaoRecebida) -> Option<RespostaFalsa> + Send + Sync;

#[derive(Default)]
struct Estado {
    despachante: Option<Arc<Despachante>>,
    fila: VecDeque<RespostaFalsa>,
    recebidas: Vec<RequisicaoRecebida>,
    /// O corpo maior que isto é lido e descartado (o arquivo grande do upload, 4.2).
    limite_do_corpo: Option<usize>,
}

/// O servidor. Para quando é largado.
pub struct ServidorHttpFalso {
    porta: u16,
    estado: Arc<Mutex<Estado>>,
    chegou: Arc<Notify>,
    tarefa: tokio::task::JoinHandle<()>,
}

impl ServidorHttpFalso {
    /// Sobe numa porta livre de `127.0.0.1`. Precisa de um runtime do tokio.
    pub async fn subir() -> Self {
        let ouvinte = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("o servidor falso precisa de uma porta livre");
        let porta = ouvinte
            .local_addr()
            .map(|e| e.port())
            .expect("a porta do servidor falso");
        let estado = Arc::new(Mutex::new(Estado::default()));
        let chegou = Arc::new(Notify::new());
        let tarefa = {
            let estado = Arc::clone(&estado);
            let chegou = Arc::clone(&chegou);
            tokio::spawn(async move {
                while let Ok((conexao, _)) = ouvinte.accept().await {
                    let estado = Arc::clone(&estado);
                    let chegou = Arc::clone(&chegou);
                    tokio::spawn(async move {
                        atender(conexao, &estado, &chegou).await;
                    });
                }
            })
        };
        Self {
            porta,
            estado,
            chegou,
            tarefa,
        }
    }

    pub fn porta(&self) -> u16 {
        self.porta
    }

    /// `http://127.0.0.1:<porta><caminho>` (o `caminho` começa com `/`).
    pub fn url(&self, caminho: &str) -> String {
        format!("http://127.0.0.1:{}{caminho}", self.porta)
    }

    /// Põe uma resposta no fim da fila. Sem resposta na fila, o servidor responde 500 com um
    /// texto que diz isso.
    pub fn responder(&self, resposta: RespostaFalsa) {
        trava(&self.estado).fila.push_back(resposta);
    }

    /// Responde cada requisição pelo que `despachante` devolver para ela; quando ele devolve
    /// `None`, vale a fila. Chamar de novo troca o despachante (a resposta muda no meio do teste).
    pub fn despachar(
        &self,
        despachante: impl Fn(&RequisicaoRecebida) -> Option<RespostaFalsa> + Send + Sync + 'static,
    ) {
        trava(&self.estado).despachante = Some(Arc::new(despachante));
    }

    /// O corpo com mais de `limite` bytes é lido aos pedaços e descartado: fica só o tamanho e o
    /// resumo ([`RequisicaoRecebida::tamanho_do_corpo`], [`RequisicaoRecebida::resumo_do_corpo`]).
    /// O upload de um arquivo grande não enche a memória do teste (TODO 4.2: a memória medida é a
    /// do processo, e o servidor falso roda nele).
    pub fn descartar_corpos_acima(&self, limite: usize) {
        trava(&self.estado).limite_do_corpo = Some(limite);
    }

    /// As requisições que chegaram até agora, na ordem.
    pub fn recebidas(&self) -> Vec<RequisicaoRecebida> {
        trava(&self.estado).recebidas.clone()
    }

    /// As que chegaram com o método e o caminho dados (sem a *query*): `("GET", "/api/conversas")`.
    pub fn recebidas_em(&self, metodo: &str, caminho: &str) -> Vec<RequisicaoRecebida> {
        trava(&self.estado)
            .recebidas
            .iter()
            .filter(|r| r.metodo == metodo && r.caminho() == caminho)
            .cloned()
            .collect()
    }

    /// Espera chegar a `n`-ésima requisição (contando de 1) e a devolve; até 5 s.
    pub async fn esperar(&self, n: usize) -> RequisicaoRecebida {
        let prazo = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            let aviso = self.chegou.notified();
            if let Some(requisicao) = trava(&self.estado).recebidas.get(n - 1).cloned() {
                return requisicao;
            }
            if tokio::time::timeout_at(prazo, aviso).await.is_err() {
                panic!("a requisição {n} não chegou ao servidor falso em 5 s");
            }
        }
    }
}

impl Drop for ServidorHttpFalso {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}

/// As respostas vazias da ressincronização do `SyncManager` (2.7: com o banco, o núcleo
/// ressincroniza a cada conexão do socket): nenhuma mensagem nova, nenhuma conversa, ninguém
/// online, ninguém com a conversa aberta (2.21), nenhuma atividade, nenhuma chamada tocando e
/// nenhum contato; e nenhuma mensagem no chat que abrir (`GET /mensagens`, 3.3). Para o
/// despachante dos testes que não são da sincronização, assim os pedidos dela não tomam as
/// respostas da fila: `servidor.despachar(conversa_testes::sincronizacao_vazia)`. As outras rotas
/// vão para a fila.
pub fn sincronizacao_vazia(requisicao: &RequisicaoRecebida) -> Option<RespostaFalsa> {
    if requisicao.metodo != "GET" {
        return None;
    }
    match requisicao.caminho() {
        "/api/mensagens"
        | "/api/mensagens/novas"
        | "/api/conversas"
        | "/api/contatos/presenca"
        | "/api/conversa/presentes"
        | "/api/chamadas/pendentes"
        | "/api/usuario/contatos"
        | "/api/atividades" => Some(RespostaFalsa::json(200, "[]")),
        "/api/atividades/novas" => Some(RespostaFalsa::json(200, r#"{"quantidade":0}"#)),
        _ => None,
    }
}

fn trava(estado: &Mutex<Estado>) -> MutexGuard<'_, Estado> {
    estado.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn atender(conexao: TcpStream, estado: &Mutex<Estado>, chegou: &Notify) {
    let mut leitor = BufReader::new(conexao);
    let limite = trava(estado).limite_do_corpo;
    let Some(requisicao) = ler_requisicao(&mut leitor, limite).await else {
        return;
    };
    // O despachante roda fora da trava: ele pode olhar o que já chegou.
    let despachante = trava(estado).despachante.clone();
    let despachada = despachante.and_then(|despachar| despachar(&requisicao));
    let resposta = {
        let mut estado = trava(estado);
        estado.recebidas.push(requisicao);
        despachada.or_else(|| estado.fila.pop_front())
    };
    chegou.notify_waiters();
    let resposta = resposta.unwrap_or_else(|| {
        RespostaFalsa::com_corpo(
            500,
            "text/plain",
            b"nenhuma resposta na fila do servidor falso".to_vec(),
        )
    });
    let mut conexao = leitor.into_inner();
    if resposta.fechar_sem_responder {
        let _ = conexao.shutdown().await;
        return;
    }
    let mut cabeca = format!("HTTP/1.1 {} {}\r\n", resposta.status, razao(resposta.status));
    for (nome, valor) in &resposta.cabecalhos {
        cabeca.push_str(&format!("{nome}: {valor}\r\n"));
    }
    cabeca.push_str(&format!(
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.corpo.len()
    ));
    if conexao.write_all(cabeca.as_bytes()).await.is_err() || conexao.flush().await.is_err() {
        return;
    }
    if let Some(atraso) = resposta.atraso_do_corpo {
        tokio::time::sleep(atraso).await;
    }
    let _ = conexao.write_all(&resposta.corpo).await;
    let _ = conexao.shutdown().await;
}

/// A linha de pedido, os cabeçalhos e o corpo (`Content-Length` ou `chunked`).
async fn ler_requisicao(leitor: &mut BufReader<TcpStream>, limite: Option<usize>) -> Option<RequisicaoRecebida> {
    let mut linha = String::new();
    leitor.read_line(&mut linha).await.ok()?;
    let mut partes = linha.split_whitespace();
    let metodo = partes.next()?.to_string();
    let alvo = partes.next()?.to_string();
    let mut cabecalhos = Vec::new();
    loop {
        let mut linha = String::new();
        if leitor.read_line(&mut linha).await.ok()? == 0 {
            return None;
        }
        let linha = linha.trim_end_matches(['\r', '\n']);
        if linha.is_empty() {
            break;
        }
        let (nome, valor) = linha.split_once(':')?;
        cabecalhos.push((nome.trim().to_string(), valor.trim().to_string()));
    }
    let valor_de = |nome: &str| {
        cabecalhos
            .iter()
            .find(|(n, _): &&(String, String)| n.eq_ignore_ascii_case(nome))
            .map(|(_, v)| v.clone())
    };
    let mut corpo = CorpoLido::novo(limite);
    if valor_de("transfer-encoding").is_some_and(|v| v.eq_ignore_ascii_case("chunked")) {
        loop {
            let mut tamanho = String::new();
            leitor.read_line(&mut tamanho).await.ok()?;
            let tamanho = usize::from_str_radix(tamanho.trim().split(';').next()?, 16).ok()?;
            if tamanho == 0 {
                let mut fim = String::new();
                leitor.read_line(&mut fim).await.ok()?;
                break;
            }
            corpo.ler(leitor, tamanho).await?;
            let mut fim_do_pedaco = [0; 2];
            leitor.read_exact(&mut fim_do_pedaco).await.ok()?;
        }
    } else if let Some(tamanho) = valor_de("content-length").and_then(|v| v.parse::<usize>().ok()) {
        corpo.ler(leitor, tamanho).await?;
    }
    let CorpoLido {
        dados, tamanho, resumo, ..
    } = corpo;
    Some(RequisicaoRecebida {
        metodo,
        alvo,
        cabecalhos,
        corpo: dados,
        tamanho_do_corpo: tamanho,
        resumo_do_corpo: resumo.valor(),
    })
}

/// O corpo que chega: guardado até o limite; passou dele, só o tamanho e o resumo.
struct CorpoLido {
    dados: Vec<u8>,
    tamanho: u64,
    resumo: ResumoFnv,
    limite: Option<usize>,
}

impl CorpoLido {
    fn novo(limite: Option<usize>) -> Self {
        Self {
            dados: Vec::new(),
            tamanho: 0,
            resumo: ResumoFnv::novo(),
            limite,
        }
    }

    /// Lê `quanto` bytes, em pedaços de 64 KiB.
    async fn ler(&mut self, leitor: &mut BufReader<TcpStream>, quanto: usize) -> Option<()> {
        let mut pedaco = vec![0; quanto.min(64 * 1024)];
        let mut falta = quanto;
        while falta > 0 {
            let agora = falta.min(pedaco.len());
            leitor.read_exact(&mut pedaco[..agora]).await.ok()?;
            self.juntar(&pedaco[..agora]);
            falta -= agora;
        }
        Some(())
    }

    fn juntar(&mut self, pedaco: &[u8]) {
        self.tamanho += pedaco.len() as u64;
        self.resumo.juntar(pedaco);
        match self.limite {
            Some(limite) if self.tamanho > limite as u64 => self.dados = Vec::new(),
            _ => self.dados.extend_from_slice(pedaco),
        }
    }
}

fn razao(status: u16) -> &'static str {
    match status {
        200 => "OK",
        301 => "Moved Permanently",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Status",
    }
}

/// `%XX` e `+` de volta para o texto (UTF-8 com troca do que não for).
fn decodificar(texto: &str) -> String {
    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => saida.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                match u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"), 16) {
                    Ok(byte) => {
                        saida.push(byte);
                        i += 2;
                    }
                    Err(_) => saida.push(b'%'),
                }
            }
            byte => saida.push(byte),
        }
        i += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn decodifica_a_query() {
        assert_eq!(decodificar("reuni%C3%A3o%20amanh%C3%A3"), "reunião amanhã");
        assert_eq!(decodificar("a+b"), "a b");
        assert_eq!(decodificar("100%"), "100%");
        assert_eq!(decodificar("%F0%9F%98%80"), "😀");
    }

    #[tokio::test]
    async fn responde_o_que_foi_enfileirado_e_guarda_o_que_chegou() {
        let servidor = ServidorHttpFalso::subir().await;
        servidor.responder(RespostaFalsa::json(201, r#"{"ok":true}"#));
        let mut conexao = TcpStream::connect(("127.0.0.1", servidor.porta()))
            .await
            .expect("conecta");
        conexao
            .write_all(b"POST /api/x?texto=ol%C3%A1 HTTP/1.1\r\nHost: a\r\nContent-Length: 2\r\n\r\n{}")
            .await
            .expect("escreve");
        let mut resposta = String::new();
        conexao.read_to_string(&mut resposta).await.expect("lê");
        assert!(resposta.starts_with("HTTP/1.1 201 "), "{resposta}");
        assert!(resposta.ends_with(r#"{"ok":true}"#), "{resposta}");

        let recebida = servidor.esperar(1).await;
        assert_eq!(recebida.metodo, "POST");
        assert_eq!(recebida.caminho(), "/api/x");
        assert_eq!(recebida.parametro("texto").as_deref(), Some("olá"));
        assert_eq!(recebida.cabecalho("content-length"), Some("2"));
        assert_eq!(recebida.corpo_texto(), Some("{}"));
    }

    async fn pedir(servidor: &ServidorHttpFalso, alvo: &str) -> String {
        let mut conexao = TcpStream::connect(("127.0.0.1", servidor.porta()))
            .await
            .expect("conecta");
        conexao
            .write_all(format!("GET {alvo} HTTP/1.1\r\nHost: a\r\n\r\n").as_bytes())
            .await
            .expect("escreve");
        let mut resposta = String::new();
        conexao.read_to_string(&mut resposta).await.expect("lê");
        resposta
    }

    #[tokio::test]
    async fn o_despachante_responde_pela_requisicao_e_o_resto_vai_para_a_fila() {
        let servidor = ServidorHttpFalso::subir().await;
        servidor.despachar(|r| match (r.caminho(), r.parametro("conversa").as_deref()) {
            ("/api/mensagens", Some("42")) => Some(RespostaFalsa::json(200, "[42]")),
            ("/api/conversas", _) => Some(RespostaFalsa::json(200, "[]")),
            _ => None,
        });
        servidor.responder(RespostaFalsa::json(200, r#""da fila""#));

        assert!(pedir(&servidor, "/api/conversas").await.ends_with("[]"));
        assert!(pedir(&servidor, "/api/mensagens?conversa=42").await.ends_with("[42]"));
        assert!(pedir(&servidor, "/api/conversas").await.ends_with("[]"), "vale sempre");
        assert!(
            pedir(&servidor, "/api/mensagens?conversa=50")
                .await
                .ends_with(r#""da fila""#)
        );
        assert!(
            pedir(&servidor, "/api/outra").await.starts_with("HTTP/1.1 500 "),
            "a fila acabou"
        );

        assert_eq!(servidor.recebidas().len(), 5);
        assert_eq!(servidor.recebidas_em("GET", "/api/conversas").len(), 2);
        assert_eq!(servidor.recebidas_em("GET", "/api/mensagens").len(), 2);
        assert!(servidor.recebidas_em("POST", "/api/conversas").is_empty());
    }
}
