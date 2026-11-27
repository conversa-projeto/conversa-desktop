//! O cliente HTTP do Conversa (TODO 1.8, FC-107; doc 07 D10; ≈ K `RedeModulo.kt`,
//! `Interceptadores.kt` e `RegistroHttp.kt`).
//!
//! **Um** `reqwest::Client`, com o TLS da 1.7, para o REST, o WHIP/WHEP, os downloads e os
//! uploads (os corpos em partes vão por um segundo, sem o prazo de leitura, vigiados pelo tempo
//! sem andar, TODO 4.2). Toda requisição passa pelas mesmas camadas, nesta ordem:
//!
//! 1. **Endereço:** o caminho de uma rota (`"usuario/permissoes"`) vai para a base da API do
//!    servidor configurado **naquela hora** ([`EnderecoDaApi`]): trocar o servidor vale na
//!    requisição seguinte, sem refazer o cliente. A *query* é codificada aqui (UTF-8, `%20`).
//! 2. **Autenticação:** `Authorization: Bearer` só para a API do servidor configurado (mesmo
//!    esquema, servidor, porta e o caminho embaixo de `/api/`) e só nas rotas que não são
//!    públicas. URLs assinadas do MinIO (`/storage/…`), o WHIP/WHEP (`/webrtc/…`) e qualquer
//!    outro endereço vão **sem** o token: o MinIO recusa duas autenticações, e o token nunca sai
//!    do servidor. Nenhuma rota põe o token na URL, e o cabeçalho `Authorization` não entra por
//!    fora desta camada.
//! 3. **Repetição:** só GET e HEAD, só quando a conexão falhou antes da resposta, com as esperas do
//!    [`ConfigHttp`]. Neste servidor o PUT cria (mensagem, conta): não é repetido.
//! 4. **Registro:** uma linha por requisição, com o método, o endereço sem segredos
//!    ([`resumo_da_url`]), o status ou a falha, o tempo e os tamanhos. **Nunca** os cabeçalhos nem
//!    o corpo (o token, a senha, o texto das mensagens). O nível sobe com o problema: 2xx em
//!    `debug`, 4xx em `info`, 5xx e falhas em `warn`.
//!
//! O que o servidor respondeu fora do 2xx volta como [`FalhaHttp::Status`], com o corpo para o
//! [`ErroApi`](crate::ErroApi) classificar (1.9): o `{error}` do servidor, a página HTML do nginx,
//! o 401. O 401 de uma requisição que levou o token avisa a sessão expirada na hora
//! ([`AvisoDeSessao`](crate::AvisoDeSessao)), antes de a falha voltar.
//! Redirecionamento não é seguido (a API não redireciona; um 301 é endereço errado).

mod cliente;
mod consulta;
mod falha;
mod registro;

pub use cliente::{AGENTE_DO_APP, ClienteHttp, ConfigHttp, EnderecoDaApi, FonteDoToken, Requisicao, Resposta};
pub(crate) use falha::sem_valores;
pub use falha::{FalhaHttp, RespostaDeErro};
pub use registro::{resumo_da_url, tamanho};
// O `HeaderValue` do tipo do corpo (o `application/sdp` do WHIP/WHEP, TODO 6.4).
pub use reqwest::header::HeaderValue;
pub use reqwest::{Method, Url};
