//! A API REST do Conversa, tipada (≈ K `ConversaApi.kt`; doc 01 §4): um método por rota, com o
//! caminho relativo a `<base>/api/`, o DTO de ida e o de volta.
//!
//! Na 1.8, o esqueleto e as rotas da sessão. Cada etapa acrescenta as rotas que usa, no bloco da
//! área (como no Kotlin). O token, a *query*, os prazos e o registro são do [`ClienteHttp`]; cada
//! rota diz a sua [`Rota`] (autenticada, pública ou o login), que marca as públicas e classifica a
//! falha como [`ErroApi`] (1.9).

use serde::de::{DeserializeOwned, IgnoredAny};

use crate::dto::ChamadaHistoricoDto;
use crate::dto::{
    AdicionarUsuarioChamadaRequisicao, ChamarNovamenteRequisicao, ChatChamadaDto, DadosChamadaDto, IceDto,
    IniciarChamadaRequisicao, RecusarChamadaRequisicao,
};
use crate::dto::{
    AlterarConversaRequisicao, AlterarDispositivoRequisicao, AlterarPastaRequisicao, ArquivadaResposta,
    ArquivarRequisicao, CadastroDto, CadastroRequisicao, ChamadaPendenteDto, ContatoDto, ConversaCriadaDto,
    ConversaDto, CriarConversaRequisicao, CriarPastaRequisicao, DispositivoDto, EnviarMensagemRequisicao, FixadasDto,
    IdDto, IdsDto, IncluirMembroRequisicao, LoginRequisicao, LoginResposta, MarcarStatusRequisicao, MembroDto,
    MensagemCriadaDto, MensagemDto, MensagemExcluidaDto, NovaMensagemDto, PastaDto, PresencaContatoDto, QuantidadeDto,
    RecursosDto, RespostasVistasDto, StatusMensagemDto, SucessoDto, UsuarioDto, VinculoConversaDto,
    VisualizarPostagemRequisicao,
};
use crate::dto::{AlterarSenhaRequisicao, AlterarUsuarioRequisicao, EspacoDto, PrivacidadeDto};
use crate::dto::{AtividadeDto, ConcluidasDto, ReacoesVistasRequisicao};
use crate::erro::{ErroApi, Rota};
use crate::http::{ClienteHttp, FalhaHttp, Method, Requisicao};

/// As rotas do servidor. Clonar é barato (o mesmo [`ClienteHttp`]).
#[derive(Debug, Clone)]
pub struct ConversaApi {
    http: ClienteHttp,
}

impl ConversaApi {
    pub fn new(http: ClienteHttp) -> Self {
        Self { http }
    }

    /// O cliente de baixo, para o que não é rota da API (anexos, WHIP/WHEP).
    pub fn http(&self) -> &ClienteHttp {
        &self.http
    }

    // --- Sessão (doc 01 §2) ---

    /// `POST /login` (pública, §2.1). Sem token na resposta = resposta inválida (AUT-01).
    pub async fn login(&self, corpo: &LoginRequisicao) -> Result<LoginResposta, ErroApi> {
        let resposta: LoginResposta = self
            .json(Rota::Login, Requisicao::api(Method::POST, "login").json(corpo))
            .await?;
        if resposta.token.esta_vazio() {
            tracing::warn!("o login respondeu 200 sem o token");
            return Err(ErroApi::RespostaInvalida {
                motivo: "o login veio sem o token".into(),
            });
        }
        Ok(resposta)
    }

    /// `GET /cadastro` (pública, §2.6): o cadastro pela tela de login está aberto?
    pub async fn cadastro(&self) -> Result<CadastroDto, ErroApi> {
        self.json(Rota::Publica, Ok(Requisicao::api(Method::GET, "cadastro")))
            .await
    }

    /// `PUT /usuario` (pública, §2.5). Não devolve token: depois, o login.
    pub async fn cadastrar(&self, corpo: &CadastroRequisicao) -> Result<UsuarioDto, ErroApi> {
        self.json(Rota::Publica, Requisicao::api(Method::PUT, "usuario").json(corpo))
            .await
    }

    /// `PATCH /dispositivo` (§7.3): o nome, o modelo, a versão do sistema e a plataforma do
    /// aparelho, sem o `token_fcm` (o desktop não usa FCM). Só o dono altera (403). Volta a linha
    /// do dispositivo.
    pub async fn alterar_dispositivo(&self, corpo: &AlterarDispositivoRequisicao) -> Result<DispositivoDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PATCH, "dispositivo").json(corpo),
        )
        .await
    }

    /// `GET /usuario/permissoes` (linha 47 do §4): os códigos das permissões da conta, as de uso
    /// e as de administração (§13.1).
    pub async fn minhas_permissoes(&self) -> Result<Vec<String>, ErroApi> {
        self.json(
            Rota::Autenticada,
            Ok(Requisicao::api(Method::GET, "usuario/permissoes")),
        )
        .await
    }

    // --- Contatos e presença (doc 01 §5.1 e §15.1; a ressincronização da 1.15) ---

    /// `GET /usuario/contatos`: todas as contas que posso ver (é também a tabela de usuários).
    pub async fn contatos(&self) -> Result<Vec<ContatoDto>, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "usuario/contatos")))
            .await
    }

    /// `GET /contatos/presenca`: o estado (ativo, ausente, offline) e o "visto por último" de quem
    /// tem direta comigo. Não traz o meu (servidor `769bd7d`).
    pub async fn contatos_presenca(&self) -> Result<Vec<PresencaContatoDto>, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "contatos/presenca")))
            .await
    }

    // --- Conversas (doc 01 §11) ---

    /// `GET /conversas` (§11.2): a lista inteira, com o `mensagens_sem_visualizar` de cada uma.
    pub async fn conversas(&self) -> Result<Vec<ConversaDto>, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "conversas")))
            .await
    }

    /// `PUT /conversa` (§11.3): cria a conversa, com o criador já dentro. Nenhum evento sai. O
    /// grupo (`tipo` 2) pede a permissão de uso `grupo` (o 403 traz a mensagem para a pessoa). O
    /// servidor não procura a direta que já existe (S8): quem chama procura antes.
    pub async fn criar_conversa(&self, corpo: &CriarConversaRequisicao) -> Result<ConversaCriadaDto, ErroApi> {
        self.json(Rota::Autenticada, Requisicao::api(Method::PUT, "conversa").json(corpo))
            .await
    }

    /// `PUT /conversa/usuario` (§11.4): põe a pessoa na conversa. Quem já é membro recebe a linha
    /// que existe, sem erro e sem evento; o membro novo gera o WS 40 aos outros. Só um membro põe
    /// outro (403).
    pub async fn incluir_membro(&self, corpo: &IncluirMembroRequisicao) -> Result<VinculoConversaDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PUT, "conversa/usuario").json(corpo),
        )
        .await
    }

    /// `GET /conversa/usuarios?conversa=` (§11.4): os membros, sem ordem. O `id` de cada um é o
    /// do vínculo `conversa_usuario` (o que o `DELETE` pede), e não o do usuário. Quem não é
    /// membro recebe a lista vazia, sem erro.
    pub async fn membros(&self, conversa_id: i64) -> Result<Vec<MembroDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "conversa/usuarios").consulta("conversa", conversa_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `GET /conversa/presentes?conversa=` (§11.9): os **outros** membros com a conversa aberta
    /// agora, entre os que mostram isso. É o estado inicial; depois, os WS 63. Quem não é membro
    /// recebe 403.
    pub async fn presentes(&self, conversa_id: i64) -> Result<Vec<i64>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "conversa/presentes").consulta("conversa", conversa_id);
        let IdsDto(ids) = self.json(Rota::Autenticada, Ok(requisicao)).await?;
        Ok(ids)
    }

    /// `POST /conversa/digitando` (§15.3): estou digitando na conversa `conversa_id`, e o servidor
    /// manda o WS 4 aos outros membros. Não há "parei de digitar": quem recebe expira o aviso.
    /// Só um membro avisa (403). A resposta é `{}`. O cliente HTTP não repete o POST.
    pub async fn avisar_digitando(&self, conversa_id: i64) -> Result<(), ErroApi> {
        self.avisar("conversa/digitando", conversa_id).await
    }

    /// `POST /conversa/gravando` (§15.3): estou gravando áudio na conversa `conversa_id` (o WS 5
    /// aos outros membros), como o [`avisar_digitando`](Self::avisar_digitando).
    pub async fn avisar_gravando(&self, conversa_id: i64) -> Result<(), ErroApi> {
        self.avisar("conversa/gravando", conversa_id).await
    }

    /// `PATCH /conversa` (§11, a linha 13 do §4): o nome, a imagem ou o emoji do grupo. Só um
    /// membro muda (403); o servidor não recusa o nome vazio (quem chama confere). Os outros
    /// membros recebem o WS 40. Volta a linha da conversa.
    pub async fn alterar_conversa(&self, corpo: &AlterarConversaRequisicao) -> Result<ConversaCriadaDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PATCH, "conversa").json(corpo),
        )
        .await
    }

    /// `DELETE /conversa/usuario?id=` (§11.4): tira o vínculo `id` (o `id` do
    /// [`MembroDto`], **não** o `usuario_id`). O próprio vínculo é o "Sair do grupo"; o de outra
    /// pessoa, só quem criou o grupo ([`MembroDto::criador`]) tira, e o resto volta 403 (S15).
    /// Os que ficam e quem foi removido recebem o WS 40.
    pub async fn remover_vinculo(&self, vinculo_id: i64) -> Result<VinculoConversaDto, ErroApi> {
        let requisicao = Requisicao::api(Method::DELETE, "conversa/usuario").consulta("id", vinculo_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `PATCH /conversa/fixadas` (§11, a linha 16 do §4): a ordem completa das minhas fixadas
    /// (posição = índice + 1); a fixada que não vem deixa de ser fixada, e `[]` desafixa todas.
    /// Vale só para mim, e nenhum evento sai (as outras sessões veem na próxima carga, S43).
    pub async fn ordenar_fixadas(&self, corpo: &FixadasDto) -> Result<FixadasDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PATCH, "conversa/fixadas").json(corpo),
        )
        .await
    }

    /// `PATCH /conversa/arquivada` (§11.7, a linha 17 do §4): arquiva ou desarquiva, só para mim.
    /// Arquivar também desfixa; a arquivada não desarquiva sozinha com mensagem nova. Nenhum
    /// evento sai (como as fixadas, S43).
    pub async fn arquivar_conversa(&self, corpo: &ArquivarRequisicao) -> Result<ArquivadaResposta, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PATCH, "conversa/arquivada").json(corpo),
        )
        .await
    }

    // --- Mensagens (doc 01 §10) ---

    /// `GET /mensagens` (§10.4): até 100 por chamada, sempre em ordem crescente. Com
    /// `referencia` 0, as `previas` últimas; senão, as `previas` antes e as `seguintes` depois da
    /// referência (ela junto).
    pub async fn mensagens(
        &self,
        conversa_id: i64,
        referencia: i64,
        previas: u32,
        seguintes: u32,
    ) -> Result<Vec<MensagemDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "mensagens")
            .consulta("conversa", conversa_id)
            .consulta("mensagemreferencia", referencia)
            .consulta("mensagensprevias", previas)
            .consulta("mensagensseguintes", seguintes);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `GET /mensagens/novas?desde=` (§10.10): as conversas com mensagem depois de `desde` (o
    /// `ate` da última vez, como veio; vazio na primeira).
    pub async fn mensagens_novas(&self, desde: &str) -> Result<Vec<NovaMensagemDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "mensagens/novas").consulta("desde", desde);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `GET /mensagem/status?conversa=&mensagem=1,2,3` (§10.5): o status agregado de todos os
    /// destinatários e o `excluida_em`.
    pub async fn status_mensagens(
        &self,
        conversa_id: i64,
        mensagens: &[i64],
    ) -> Result<Vec<StatusMensagemDto>, ErroApi> {
        let ids = mensagens.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        let requisicao = Requisicao::api(Method::GET, "mensagem/status")
            .consulta("conversa", conversa_id)
            .consulta("mensagem", ids);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `GET /mensagem/status/detalhe?id=` (§10.5; TODO 7.23): uma linha por destinatário da minha
    /// mensagem `mensagem_id`, e aqui os status são **datas** (W `getDetalheStatusMensagem`). Só o
    /// autor pede.
    pub async fn status_detalhe(&self, mensagem_id: i64) -> Result<Vec<crate::dto::StatusDetalheDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "mensagem/status/detalhe").consulta("id", mensagem_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `POST /mensagem/visualizar` (§10.5): eu vi a mensagem `mensagem_id` de outra pessoa. A rota
    /// marca uma só (pegadinha 22, S9) e manda o WS 3 aos outros. O cliente HTTP não repete o POST.
    pub async fn visualizar_mensagem(&self, conversa_id: i64, mensagem_id: i64) -> Result<(), ErroApi> {
        let corpo = MarcarStatusRequisicao {
            conversa: conversa_id,
            mensagem: mensagem_id,
        };
        let _: SucessoDto = self
            .json(
                Rota::Autenticada,
                Requisicao::api(Method::POST, "mensagem/visualizar").json(&corpo),
            )
            .await?;
        Ok(())
    }

    /// `POST /mensagem/reproduzir` (§10.5): eu ouvi o áudio da mensagem `mensagem_id` de outra
    /// pessoa (o primeiro *play*, 4.8). Marca uma só, não marca como vista e manda o WS 3 aos
    /// outros. O cliente HTTP não repete o POST.
    pub async fn reproduzir_mensagem(&self, conversa_id: i64, mensagem_id: i64) -> Result<(), ErroApi> {
        let corpo = MarcarStatusRequisicao {
            conversa: conversa_id,
            mensagem: mensagem_id,
        };
        let _: SucessoDto = self
            .json(
                Rota::Autenticada,
                Requisicao::api(Method::POST, "mensagem/reproduzir").json(&corpo),
            )
            .await?;
        Ok(())
    }

    /// `POST /postagem/visualizar` (§10.15): eu vi as respostas da postagem `postagem_id` (elas
    /// ficam fora do fluxo do chat, mas contam nas não lidas da conversa). Volta quantas o servidor
    /// marcou agora, que manda o WS 3 aos outros e o WS 61 a mim. O cliente HTTP não repete o POST.
    pub async fn visualizar_postagem(&self, postagem_id: i64) -> Result<i32, ErroApi> {
        let corpo = VisualizarPostagemRequisicao { postagem_id };
        let resposta: RespostasVistasDto = self
            .json(
                Rota::Autenticada,
                Requisicao::api(Method::POST, "postagem/visualizar").json(&corpo),
            )
            .await?;
        Ok(resposta.vistas)
    }

    /// `GET /postagem/respostas?id=` (§10.15): as respostas da postagem `postagem_id` (as 100 mais
    /// recentes, da mais antiga para a mais nova, com as ocultas). Não marca recebida.
    pub async fn respostas_da_postagem(&self, postagem_id: i64) -> Result<Vec<MensagemDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "postagem/respostas").consulta("id", postagem_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `GET /pesquisar?texto=&conversa=` (§10.11): as mensagens com o `texto` (só o conteúdo de
    /// texto, sem acento nem maiúsculas, as palavras em sequência com qualquer coisa entre elas)
    /// das conversas da conta (`conversa_id` 0) ou de uma conversa e dos chats das ligações feitas
    /// nela (que voltam com o `conversa_id` deles, pegadinha 69). No máximo 100, as mais recentes,
    /// em ordem crescente, sem as ocultas e sem as respostas de postagem. Não marca recebida. O
    /// texto vazio é 400 (`Texto inválido!`). O registro troca o texto por `…` (`http::registro`).
    pub async fn pesquisar(&self, texto: &str, conversa_id: i64) -> Result<Vec<MensagemDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "pesquisar")
            .consulta("texto", texto)
            .consulta("conversa", conversa_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `PUT /mensagem` (§10.3): cria a mensagem. Volta a linha crua (o `id`, o `usuario_id`, a
    /// conversa e as datas), sem os conteúdos nem o status: quem mandou já tem o resto. O 403 diz a
    /// permissão de uso que falta, num texto para a pessoa. O cliente HTTP não repete o PUT.
    pub async fn enviar_mensagem(&self, corpo: &EnviarMensagemRequisicao) -> Result<MensagemCriadaDto, ErroApi> {
        self.json(Rota::Autenticada, Requisicao::api(Method::PUT, "mensagem").json(corpo))
            .await
    }

    /// `PUT /mensagem/reacao` (§10.12): põe ou tira a minha reação `emoji` na mensagem
    /// `mensagem_id` (a mesma rota alterna). O 6º emoji da mesma pessoa é 400 (`Você já reagiu com 5
    /// emojis nesta mensagem.`), e sem a permissão `reagir`, 403, também para tirar. O servidor
    /// manda o WS 7 aos outros. O cliente HTTP não repete o PUT.
    pub async fn reagir_mensagem(&self, mensagem_id: i64, emoji: &str) -> Result<crate::dto::ReacaoResposta, ErroApi> {
        let corpo = crate::dto::ReacaoRequisicao {
            mensagem_id,
            emoji: emoji.to_owned(),
        };
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PUT, "mensagem/reacao").json(&corpo),
        )
        .await
    }

    /// `DELETE /mensagem?id=` (§10.9): oculta a minha mensagem `mensagem_id`. A que já saiu fica
    /// marcada (a resposta traz o `excluida_em`; repetir não muda a data); a agendada que ainda não
    /// saiu é apagada de vez (a resposta é a linha apagada, sem `excluida_em`). Só o autor (403) e
    /// com a permissão `ocultar` (403, também na agendada). O servidor manda o WS 3 aos outros e o
    /// WS 61. O cliente HTTP não repete o DELETE.
    pub async fn ocultar_mensagem(&self, mensagem_id: i64) -> Result<MensagemExcluidaDto, ErroApi> {
        let requisicao = Requisicao::api(Method::DELETE, "mensagem").consulta("id", mensagem_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    // --- Enquetes (doc 01 §10.13; TODO 7.15 e 7.16) ---

    /// `PUT /enquete` (§10.13, linha 65 do §4): cria a votação e a mensagem tipo 8 dela (WS 2 e
    /// WS 3, como uma mensagem). Só em grupo (400 "Votação só pode ser criada em grupos."), com a
    /// permissão `votacao` (403); a pergunta e as opções como o servidor confere (400 com o texto
    /// para a pessoa). Volta a mensagem criada e o `enquete_id`. O cliente HTTP não repete o PUT.
    pub async fn criar_enquete(
        &self,
        corpo: &crate::dto::CriarEnqueteRequisicao,
    ) -> Result<crate::dto::EnqueteCriadaDto, ErroApi> {
        self.json(Rota::Autenticada, Requisicao::api(Method::PUT, "enquete").json(corpo))
            .await
    }

    /// `GET /enquete?id=` (§10.13, linha 66 do §4): a votação com as opções, quem votou em cada
    /// uma e os meus votos. 404 "Votação não encontrada!"; quem não é membro, 403.
    pub async fn enquete(&self, enquete_id: i64) -> Result<crate::dto::EnqueteDto, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "enquete").consulta("id", enquete_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `POST /enquete/votar` (§10.13, linha 67 do §4): o meu voto passa a ser **exatamente** as
    /// `opcoes` (vazia tira; pegadinha 48). Volta a votação; o WS 62 sai a todos os membros,
    /// também a mim.
    pub async fn votar_enquete(&self, enquete_id: i64, opcoes: &[i64]) -> Result<crate::dto::EnqueteDto, ErroApi> {
        let corpo = crate::dto::VotarEnqueteRequisicao {
            enquete_id,
            opcoes: opcoes.to_vec(),
        };
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::POST, "enquete/votar").json(&corpo),
        )
        .await
    }

    /// `POST /enquete/encerrar` (§10.13, linha 68 do §4): só quem criou a votação ou o grupo
    /// (403); já encerrada, 400. Volta a votação; o WS 62 sai.
    pub async fn encerrar_enquete(&self, enquete_id: i64) -> Result<crate::dto::EnqueteDto, ErroApi> {
        let corpo = crate::dto::EncerrarEnqueteRequisicao { enquete_id };
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::POST, "enquete/encerrar").json(&corpo),
        )
        .await
    }

    /// `PATCH /enquete` (§10.13, linha 69 do §4): a data final (`None` vai como `null` e tira a
    /// data). Só quem criou a votação (403); encerrada ou data fora das regras, 400. Volta a
    /// votação; o WS 62 sai.
    pub async fn alterar_prazo_enquete(
        &self,
        enquete_id: i64,
        encerra_em: Option<String>,
    ) -> Result<crate::dto::EnqueteDto, ErroApi> {
        let corpo = crate::dto::PrazoEnqueteRequisicao { enquete_id, encerra_em };
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PATCH, "enquete").json(&corpo),
        )
        .await
    }

    /// `POST /mensagem/confirmar` (§10.14, a linha 73 do §4): confirmo a leitura da mensagem
    /// `mensagem_id` (idempotente). 404; 403 fora da conversa ou fora da lista de quem precisa
    /// confirmar (o texto vai para a pessoa, S25); 400 sem pedido, do próprio autor ou oculta. Na
    /// primeira vez, o servidor manda o WS 8 aos outros. O cliente HTTP não repete o POST.
    pub async fn confirmar_leitura(&self, mensagem_id: i64) -> Result<(), ErroApi> {
        let corpo = crate::dto::MensagemIdDto { mensagem_id };
        let _: crate::dto::MensagemIdDto = self
            .json(
                Rota::Autenticada,
                Requisicao::api(Method::POST, "mensagem/confirmar").json(&corpo),
            )
            .await?;
        Ok(())
    }

    /// `POST /mensagem/pedir-confirmacao` (§10.14, a linha 82 do §4): quem enviou passa a pedir a
    /// confirmação de leitura da mensagem `mensagem_id`, até 24 h depois do envio; `usuarios`
    /// `None` = todos os outros membros. Só o autor e com a permissão `confirmacao` (403); oculta,
    /// já pede, fora do prazo ou lista inválida (400). Volta a `confirmacao` de quem pediu, e o
    /// servidor manda o WS 65 a todos os membros. O cliente HTTP não repete o POST.
    pub async fn pedir_confirmacao(
        &self,
        mensagem_id: i64,
        usuarios: Option<Vec<i64>>,
    ) -> Result<crate::dto::ConfirmacaoDto, ErroApi> {
        let corpo = crate::dto::PedirConfirmacaoRequisicao { mensagem_id, usuarios };
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::POST, "mensagem/pedir-confirmacao").json(&corpo),
        )
        .await
    }

    // --- Chamadas (doc 01 §9) ---

    /// `GET /chamadas/pendentes` (§9.6): as que estão tocando para mim (quem trata é o
    /// gerenciador de chamadas, Etapa 6).
    pub async fn chamadas_pendentes(&self) -> Result<Vec<ChamadaPendenteDto>, ErroApi> {
        self.json(
            Rota::Autenticada,
            Ok(Requisicao::api(Method::GET, "chamadas/pendentes")),
        )
        .await
    }

    /// `PUT /chamada/iniciar` (§9.2): cria a chamada e devolve os dados dela (§9.3). Quem liga vai
    /// em `usuarios` também (senão as ações seguintes dão 404). Sem a permissão do `tipo`, 403 com
    /// o texto para a pessoa. O WS 51 sai aos convidados. O cliente HTTP não repete o PUT.
    pub async fn iniciar_chamada(&self, corpo: &IniciarChamadaRequisicao) -> Result<DadosChamadaDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PUT, "chamada/iniciar").json(corpo),
        )
        .await
    }

    /// `GET /chamada/dados?id=` (§9.3): os participantes com o status de cada um. Quem não é
    /// participante recebe 404.
    pub async fn dados_chamada(&self, chamada_id: i64) -> Result<DadosChamadaDto, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "chamada/dados").consulta("id", chamada_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `POST /chamada/entrar` (§9.2): atendi. O WS 54 sai aos outros **e a mim** (também aos meus
    /// outros aparelhos). A resposta é `{id}`.
    pub async fn entrar_chamada(&self, chamada_id: i64) -> Result<IdDto, ErroApi> {
        self.acao_da_chamada("chamada/entrar", chamada_id).await
    }

    /// `POST /chamada/recusar` (§9.2): o `nao_atendeu` (tocou até o fim, o ocupado) vira chamada
    /// perdida. O WS 53 sai aos outros e a mim. A resposta é `{id}`.
    pub async fn recusar_chamada(&self, corpo: &RecusarChamadaRequisicao) -> Result<IdDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::POST, "chamada/recusar").json(corpo),
        )
        .await
    }

    /// `POST /chamada/sair` (§9.2): o WS 55 aos outros, e **nunca** o 52, mesmo que a chamada
    /// acabe. A resposta é `{id}`.
    pub async fn sair_chamada(&self, chamada_id: i64) -> Result<IdDto, ErroApi> {
        self.acao_da_chamada("chamada/sair", chamada_id).await
    }

    /// `POST /chamada/cancelar` (§9.2): liguei e desisti. O WS 52 aos outros; a resposta é `{id}`.
    pub async fn cancelar_chamada(&self, chamada_id: i64) -> Result<IdDto, ErroApi> {
        self.acao_da_chamada("chamada/cancelar", chamada_id).await
    }

    /// `POST /chamada/video` (§9.2): liguei o vídeo numa chamada de áudio (o WS 56 aos outros; a
    /// chamada passa a `tipo` 2). Sem a permissão `chamada_video`, 403. A resposta é `{}`.
    pub async fn ativar_video_chamada(&self, chamada_id: i64) -> Result<(), ErroApi> {
        let _: IgnoredAny = self.acao_da_chamada("chamada/video", chamada_id).await?;
        Ok(())
    }

    /// `PUT /chamada/usuario` (§9.2): põe mais alguém na chamada (o servidor não confere se já
    /// está). O WS 51 a todos menos a mim. A resposta é `{id}`.
    pub async fn adicionar_usuario_chamada(&self, corpo: &AdicionarUsuarioChamadaRequisicao) -> Result<IdDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PUT, "chamada/usuario").json(corpo),
        )
        .await
    }

    /// `POST /chamada/chamar-novamente` (§9.14): toca de novo para quem recusou ou não atendeu, e
    /// devolve os dados da chamada. Com a chamada acabada, 400.
    pub async fn chamar_novamente(&self, corpo: &ChamarNovamenteRequisicao) -> Result<DadosChamadaDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::POST, "chamada/chamar-novamente").json(corpo),
        )
        .await
    }

    /// `PUT /chamada/chat` (§9.12): o chat da chamada, criado na primeira vez (`{conversa_id}`).
    pub async fn chat_chamada(&self, chamada_id: i64) -> Result<ChatChamadaDto, ErroApi> {
        let corpo = IdDto { id: chamada_id };
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PUT, "chamada/chat").json(&corpo),
        )
        .await
    }

    /// `GET /ice` (§9.5): os servidores ICE (o TURN com a credencial de 1 h) e a
    /// `iceTransportPolicy`, a única resposta em camelCase. A mídia pede **antes de cada** conexão
    /// (TODO 6.3), como o web e o Kotlin: a credencial vence.
    pub async fn ice(&self) -> Result<IceDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "ice")))
            .await
    }

    /// As ações com `{ "id": chamada_id }` no corpo (§9.2).
    async fn acao_da_chamada<T: DeserializeOwned>(&self, caminho: &str, chamada_id: i64) -> Result<T, ErroApi> {
        let corpo = IdDto { id: chamada_id };
        self.json(Rota::Autenticada, Requisicao::api(Method::POST, caminho).json(&corpo))
            .await
    }

    /// `GET /chamadas?participante=0&de=&ate=` (§9.7): o histórico, só as finalizadas (status 2,
    /// 4, 5 e 6), da mais recente para a mais antiga. Sem filtro, as 25 últimas; com um, até 250
    /// (sem cursor). O `de` vai com o `criado_em` em UTC (data, ou data e hora) e o `ate` é o dia
    /// UTC inteiro; vazios, não filtram. O `participante` 0 é todos (o web e o Kotlin mandam
    /// sempre 0).
    pub async fn historico_chamadas(&self, de: &str, ate: &str) -> Result<Vec<ChamadaHistoricoDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "chamadas")
            .consulta("participante", 0)
            .consulta("de", de)
            .consulta("ate", ate);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    // --- Atividades (doc 01 §12) ---

    /// `GET /atividades/novas`: quantas estão pendentes (o contador da aba).
    pub async fn atividades_novas(&self) -> Result<QuantidadeDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "atividades/novas")))
            .await
    }

    /// `GET /atividades?antes=&limite=` (§12; W `getAtividades`): da mais nova para a mais antiga,
    /// só das conversas em que ainda sou membro. `antes` 0 é a primeira página; senão, o `id` da
    /// última da página anterior. O `limite` vai de 1 a 100 (o web e o Kotlin pedem 30).
    pub async fn atividades(&self, antes: i64, limite: u32) -> Result<Vec<AtividadeDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "atividades")
            .consulta("antes", antes)
            .consulta("limite", limite);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `POST /atividade/concluir {id}` (§12, rota 108; W `concluirAtividade`): conclui à mão uma
    /// atividade minha. Responde `{sucesso: true}` sempre (a alheia ou a já concluída não muda
    /// nada); se concluiu agora, o WS 61 vem a mim.
    pub async fn concluir_atividade(&self, atividade_id: i64) -> Result<(), ErroApi> {
        let corpo = IdDto { id: atividade_id };
        let _: IgnoredAny = self
            .json(
                Rota::Autenticada,
                Requisicao::api(Method::POST, "atividade/concluir").json(&corpo),
            )
            .await?;
        Ok(())
    }

    /// `POST /atividades/reacoes-vistas {mensagens}` (§12, rota 109; W `concluirReacoesVistas`):
    /// conclui as atividades de reação das minhas `mensagens` (até 200) que apareceram na tela;
    /// se concluiu alguma, o WS 61 vem a mim.
    pub async fn concluir_reacoes_vistas(&self, mensagens: Vec<i64>) -> Result<ConcluidasDto, ErroApi> {
        let corpo = ReacoesVistasRequisicao { mensagens };
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::POST, "atividades/reacoes-vistas").json(&corpo),
        )
        .await
    }

    // --- Anexos: envio (doc 01 §8.2) ---

    /// `GET /anexo/existe?identificador=` (§8.2, passo 2): `{existe: false}`, ou o anexo com o
    /// `upload_status` (0 pendente, 1 concluído, 2 falhou). Qualquer conta logada consulta
    /// qualquer identificador (§8.3).
    pub async fn anexo_existe(&self, identificador: &str) -> Result<crate::dto::AnexoExisteDto, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "anexo/existe").consulta("identificador", identificador);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `PUT /anexo` (§8.2, passo 3): o novo volta com a URL **de envio** (PUT, 300 s) e o
    /// `upload_status` 0. O que já existe (de qualquer estado) volta com `existe: true`, o `id` em
    /// texto e uma URL **de leitura** (GET, 600 s): o pendente ou o que falhou não recebe outra
    /// URL de envio (pegadinha 38). Mais de 1 GiB, 400 "Arquivo muito grande!".
    pub async fn incluir_anexo(
        &self,
        corpo: &crate::dto::IncluirAnexoRequisicao,
    ) -> Result<crate::dto::IncluirAnexoResposta, ErroApi> {
        self.json(Rota::Autenticada, Requisicao::api(Method::PUT, "anexo").json(corpo))
            .await
    }

    /// `POST /anexo/confirmar?identificador=` (§8.2, passo 5): o identificador na *query*, sem
    /// corpo. 400 "Arquivo não encontrado no armazenamento" se o objeto não está lá; 404 "Anexo
    /// não encontrado".
    pub async fn confirmar_anexo(&self, identificador: &str) -> Result<crate::dto::ConfirmarAnexoDto, ErroApi> {
        let requisicao = Requisicao::api(Method::POST, "anexo/confirmar").consulta("identificador", identificador);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// O `PUT` dos bytes na URL assinada (§8.2, passo 4): os pedaços chegam por `partes` (quem lê
    /// o arquivo), com o `Content-Length` (o MinIO exige) e **sem** o `Authorization` (a URL não é
    /// da API: o cliente HTTP não põe o token, e o MinIO recusaria duas autenticações). A URL
    /// recusada pelo armazenamento ([`url_assinada_recusada`]: o 400 do Garage, o 403 do MinIO) é a
    /// vencida (vale 300 s para começar) e volta à parte, para quem chama pedir outra.
    pub async fn enviar_ao_armazenamento(
        &self,
        url: &conversa_modelo::UrlAssinada,
        partes: tokio::sync::mpsc::Receiver<std::io::Result<Vec<u8>>>,
        mime: &str,
        tamanho: u64,
    ) -> Result<(), EnvioAoArmazenamento> {
        use reqwest::header::HeaderValue;
        let falhou = |falha| EnvioAoArmazenamento::Falhou(classificar(falha, Rota::Publica));
        let endereco = crate::http::Url::parse(url.como_texto())
            .map_err(|_| falhou(FalhaHttp::RequisicaoInvalida("a URL de envio não se lê".into())))?;
        let tipo = HeaderValue::from_str(mime).unwrap_or(HeaderValue::from_static("application/octet-stream"));
        let requisicao = Requisicao::url(Method::PUT, endereco).corpo_do_canal(partes, tipo, tamanho);
        match self.http.sem_resposta(requisicao).await {
            Ok(()) => Ok(()),
            Err(FalhaHttp::Status(resposta)) if url_assinada_recusada(resposta.status) => {
                Err(EnvioAoArmazenamento::UrlVencida)
            }
            Err(falha) => Err(falhou(falha)),
        }
    }

    // --- Anexos: transcrição (doc 01 §8) ---

    /// `PUT /anexo/transcricao {identificador}` (§8.6; linha 39 do §4): começa a transcrição do
    /// áudio (tipo 4 ou 5) e volta na hora com o `status` 1, ou com a que já existe (2, ou 1 há
    /// menos de 30 min). Sem o transcritor configurado, 400 "Transcrição não configurada…"; áudio
    /// de conversa alheia, 403.
    pub async fn pedir_transcricao(&self, identificador: &str) -> Result<crate::dto::TranscricaoDto, ErroApi> {
        let corpo = crate::dto::IdentificadorDto {
            identificador: identificador.to_owned(),
        };
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PUT, "anexo/transcricao").json(&corpo),
        )
        .await
    }

    /// `GET /anexo/transcricao?identificador=` (§8.6; linha 38 do §4): `{status 0..3, texto, erro}`
    /// (0 nenhuma, 1 processando, 2 concluída, 3 erro).
    pub async fn transcricao(&self, identificador: &str) -> Result<crate::dto::TranscricaoDto, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "anexo/transcricao").consulta("identificador", identificador);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    // --- Pastas de mensagens (doc 01 §10.17) ---

    /// `GET /pastas?conversa=` (§10.17): as minhas pastas da conversa e as compartilhadas pela
    /// outra pessoa, por `lower(nome), id`, sem paginação. Em grupo, `[]`; quem não é membro
    /// recebe 403. O `mensagens` de cada uma conta também as ocultas (S31, pegadinha 90).
    pub async fn pastas(&self, conversa_id: i64) -> Result<Vec<PastaDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "pastas").consulta("conversa", conversa_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `PUT /pasta` (§10.17): cria a pasta, com `mensagens: 0`. Só na direta (400), com o nome
    /// de 1 a 60 caracteres depois do `trim` (400) e até 50 pastas minhas na conversa (400). O
    /// WS 67 sai ao dono e, se compartilhada, também à outra pessoa.
    pub async fn criar_pasta(&self, corpo: &CriarPastaRequisicao) -> Result<PastaDto, ErroApi> {
        self.json(Rota::Autenticada, Requisicao::api(Method::PUT, "pasta").json(corpo))
            .await
    }

    /// `PATCH /pasta` (§10.17): só o que vem muda (`cor: ""` tira a cor). Só o dono (403 "Só
    /// quem criou a pasta pode mudá-la."); a que não enxergo, 404. Volta a pasta com a contagem
    /// de agora, e o WS 67 sai (aos dois, se era ou ficou compartilhada).
    pub async fn alterar_pasta(&self, corpo: &AlterarPastaRequisicao) -> Result<PastaDto, ErroApi> {
        self.json(Rota::Autenticada, Requisicao::api(Method::PATCH, "pasta").json(corpo))
            .await
    }

    /// `DELETE /pasta?id=` (§10.17): apaga a pasta e os vínculos (as mensagens ficam). Só o dono;
    /// a resposta é `{id}`, e o WS 67 sai.
    pub async fn excluir_pasta(&self, pasta_id: i64) -> Result<IdDto, ErroApi> {
        let requisicao = Requisicao::api(Method::DELETE, "pasta").consulta("id", pasta_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `GET /pasta/mensagens?id=&antes=` (§10.17): até 50, da mais antiga para a mais nova, pela
    /// data da mensagem; `antes` é a mais antiga já carregada (0: as mais recentes). Traz as
    /// ocultas, com o conteúdo (a tela esconde como no chat), e **não** marca recebida. A pasta que
    /// não enxergo, 404.
    pub async fn mensagens_da_pasta(&self, pasta_id: i64, antes: i64) -> Result<Vec<MensagemDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "pasta/mensagens")
            .consulta("id", pasta_id)
            .consulta("antes", antes);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `PUT /pasta/mensagens` (§10.17): põe de 1 a 500 mensagens da conversa da pasta (a de outra
    /// conversa, 400, e nada entra). O WS 67 `incluir` sai.
    pub async fn por_na_pasta(
        &self,
        corpo: &crate::dto::MensagensDaPastaRequisicao,
    ) -> Result<crate::dto::PorNaPastaDto, ErroApi> {
        let requisicao = Requisicao::api(Method::PUT, "pasta/mensagens").json(corpo);
        self.json(Rota::Autenticada, requisicao).await
    }

    /// `DELETE /pasta/mensagens` com **corpo JSON** (§10.17, S33; o `reqwest` manda corpo no
    /// `DELETE`): tira de 1 a 500 mensagens, só as que estavam. O WS 67 `tirar` sai.
    pub async fn tirar_da_pasta(
        &self,
        corpo: &crate::dto::MensagensDaPastaRequisicao,
    ) -> Result<crate::dto::TirarDaPastaDto, ErroApi> {
        let requisicao = Requisicao::api(Method::DELETE, "pasta/mensagens").json(corpo);
        self.json(Rota::Autenticada, requisicao).await
    }

    /// `POST /pastas/sugerir` (§10.17.1; linha 123 do §4): a IA olha as mensagens recentes que
    /// ainda não estão em pasta, menos as `ignorar` (até 2000; nunca `null`), e sugere a pasta de
    /// cada uma. Roda em segundo plano no servidor (na memória, 30 min): a resposta pode vir
    /// `processando` (consultar pelo `id`) ou já `concluido` (nada a analisar); o pedido igual em
    /// andamento volta o mesmo `id`. **Não** põe nada na pasta. A IA desligada, 400; sem pasta que
    /// eu enxergue na conversa, 400 "Crie uma pasta antes de pedir sugestões."; quem não é membro,
    /// 403. Nenhum WebSocket sai.
    pub async fn pedir_sugestoes_pastas(
        &self,
        corpo: &crate::dto::PedirSugestoesPastasRequisicao,
    ) -> Result<crate::dto::SugestoesPastasDto, ErroApi> {
        let requisicao = Requisicao::api(Method::POST, "pastas/sugerir").json(corpo);
        self.json(Rota::Autenticada, requisicao).await
    }

    /// `GET /pastas/sugestao?id=` (§10.17.1; linha 124 do §4): a análise pedida, pelo `id` (uuid).
    /// Só quem pediu; vencida, inexistente ou perdida num reinício do servidor, 404 "Sugestão não
    /// encontrada (pode ter expirado). Peça de novo."
    pub async fn sugestoes_pastas(&self, id: &str) -> Result<crate::dto::SugestoesPastasDto, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "pastas/sugestao").consulta("id", id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `POST /conversa/resumo` (§13.5; TODO 7.21): a IA resume a conversa no `periodo` (`24h`,
    /// `7d`, `30d` ou `recentes`) em segundo plano, no servidor (na memória, 30 min): a resposta
    /// vem `processando` (consultar pelo `id`) ou já `concluido` (o período vazio). O pedido igual
    /// em andamento volta o mesmo `id`. A IA desligada, 400; quem não é membro, 403.
    pub async fn pedir_resumo(
        &self,
        corpo: &crate::dto::PedirResumoRequisicao,
    ) -> Result<crate::dto::ResumoDto, ErroApi> {
        let requisicao = Requisicao::api(Method::POST, "conversa/resumo").json(corpo);
        self.json(Rota::Autenticada, requisicao).await
    }

    /// `GET /conversa/resumo?id=` (§13.5): o resumo pedido, pelo `id` (uuid). Só quem pediu;
    /// vencido, inexistente ou perdido num reinício do servidor, 404 "Resumo não encontrado (pode
    /// ter expirado). Peça de novo."
    pub async fn resumo(&self, id: &str) -> Result<crate::dto::ResumoDto, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "conversa/resumo").consulta("id", id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `POST /ia/sugestao` (§13.6; TODO 7.30): a continuação do `texto` (até 4000 caracteres)
    /// digitado na conversa. A falha da IA não é erro (200 com a `sugestao` vazia); a IA desligada,
    /// 400; quem não é membro, 403. Largar a tarefa cancela o pedido (o servidor cancela o da IA).
    /// O texto nunca vai ao registro (a linha da requisição não leva corpo).
    pub async fn sugerir_texto(
        &self,
        corpo: &crate::dto::PedirSugestaoRequisicao,
    ) -> Result<crate::dto::SugestaoDto, ErroApi> {
        let requisicao = Requisicao::api(Method::POST, "ia/sugestao").json(corpo);
        self.json(Rota::Autenticada, requisicao).await
    }

    // --- Perfil e privacidade ---

    /// `PATCH /usuario` (§2, linha 46 do §4): só as chaves que vierem no corpo, e o `id` é o do
    /// token (403 "Acesso negado!"). O servidor confere uma permissão de uso por **chave** (a
    /// `nome`, a `email` com o telefone, a `avatar`, a `privacidade`; pegadinha 76): a que falta dá
    /// 403 "Você não tem permissão para: …" e nada é gravado. Com `nome` ou `email`, sai o WS 66.
    /// Volta a linha do usuário, sem a senha.
    pub async fn alterar_usuario(&self, corpo: &AlterarUsuarioRequisicao) -> Result<UsuarioDto, ErroApi> {
        self.json(Rota::Autenticada, Requisicao::api(Method::PATCH, "usuario").json(corpo))
            .await
    }

    /// `POST /alterar-senha` (§2, linha 3 do §4): 400 "Senha atual incorreta!", 400 "Senha
    /// inválida!" acima de 72 caracteres e 403 sem a permissão `senha`. O token continua valendo. O
    /// corpo nunca vai ao registro (a linha da requisição não leva corpo).
    pub async fn alterar_senha(&self, corpo: &AlterarSenhaRequisicao) -> Result<(), ErroApi> {
        let _: IgnoredAny = self
            .json(
                Rota::Autenticada,
                Requisicao::api(Method::POST, "alterar-senha").json(corpo),
            )
            .await?;
        Ok(())
    }

    /// `GET /usuario/espaco` (§8.7, linha 110 do §4): os bytes dos arquivos que a pessoa enviou,
    /// cada um uma vez (S38: conta também o envio que não terminou).
    pub async fn espaco_usado(&self) -> Result<EspacoDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "usuario/espaco")))
            .await
    }

    /// `GET /usuario/privacidade` (§2, linha 71 do §4): o visto por último, a conversa aberta e o
    /// aparecer offline da própria conta.
    pub async fn privacidade(&self) -> Result<PrivacidadeDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Ok(Requisicao::api(Method::GET, "usuario/privacidade")),
        )
        .await
    }

    // --- Sistema (doc 01 §13) ---

    /// `GET /recursos` (§13.3; linha 75 do §4): o que está configurado no servidor (a transcrição,
    /// a IA de conversa e a base de conhecimento), para qualquer conta. Diz se está configurado,
    /// não se responde. Quem guarda e mostra é o FC-419; `conhecimento` não quer dizer `ia`
    /// (pegadinha 102).
    pub async fn recursos(&self) -> Result<RecursosDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "recursos")))
            .await
    }

    /// `GET /parametros` (§13.2, permissão `parametros`): os parâmetros do sistema, sem a chave do
    /// Firebase e sem os tokens (só o "configurado").
    pub async fn parametros(&self) -> Result<crate::dto::ParametrosDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "parametros")))
            .await
    }

    /// `PATCH /parametros` (§13.2): só os campos alterados; volta a linha inteira, como o `GET`. O
    /// corpo, com a chave e os tokens, nunca vai ao registro (a linha da requisição não leva corpo).
    pub async fn alterar_parametros(
        &self,
        corpo: &crate::dto::AlterarParametrosRequisicao,
    ) -> Result<crate::dto::ParametrosDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PATCH, "parametros").json(corpo),
        )
        .await
    }

    /// `GET /permissoes` (§13.1, permissão `permissoes`): as permissões do sistema, as pessoas com
    /// as delas (o espaço e o "Usuário desde") e o modo aberto.
    pub async fn permissoes_do_sistema(&self) -> Result<crate::dto::PermissoesDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "permissoes")))
            .await
    }

    /// `PUT /permissao/usuario {usuario_id, codigo}` (§13.1): concede.
    pub async fn conceder_permissao(
        &self,
        corpo: &crate::dto::PermissaoUsuarioDto,
    ) -> Result<crate::dto::PermissaoUsuarioDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::PUT, "permissao/usuario").json(corpo),
        )
        .await
    }

    /// `DELETE /permissao/usuario?usuario_id=&codigo=` (§13.1): retira. As próprias, o servidor
    /// recusa.
    pub async fn retirar_permissao(
        &self,
        usuario_id: i64,
        codigo: &str,
    ) -> Result<crate::dto::PermissaoUsuarioDto, ErroApi> {
        let requisicao = Requisicao::api(Method::DELETE, "permissao/usuario")
            .consulta("usuario_id", usuario_id)
            .consulta("codigo", codigo);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `POST /parametros/ia/testar` (W `testarIa`, permissão `parametros`): testa a IA com o que
    /// está na tela, antes de salvar. O corpo, com o token, nunca vai ao registro.
    pub async fn testar_ia(&self, corpo: &crate::dto::TestarIaRequisicao) -> Result<crate::dto::TesteIaDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::POST, "parametros/ia/testar").json(corpo),
        )
        .await
    }

    /// `POST /parametros/ia/testar-embeddings` (W `testarEmbeddings`): testa o servidor de
    /// embeddings (o próprio ou o da IA).
    pub async fn testar_embeddings(
        &self,
        corpo: &crate::dto::TestarEmbeddingsRequisicao,
    ) -> Result<crate::dto::TesteEmbeddingsDto, ErroApi> {
        self.json(
            Rota::Autenticada,
            Requisicao::api(Method::POST, "parametros/ia/testar-embeddings").json(corpo),
        )
        .await
    }

    // --- Administração de pessoas (doc 01 §2.6 e §14.1; TODO 8.18 e 8.19). A lista das pessoas é
    // o `permissoes_do_sistema` (`GET /permissoes`). ---

    /// `PUT /usuario/novo` (§2.6; permissão `permissoes`): cria a pessoa ou o bot, mesmo com o
    /// cadastro fechado. As recusas vêm com o texto do servidor ("Preencha nome, login, e-mail e
    /// senha.", "Login já cadastrado!", a IA desligada no bot). O corpo nunca vai ao registro.
    pub async fn cadastrar_usuario_novo(
        &self,
        corpo: &crate::dto::NovoUsuarioRequisicao,
    ) -> Result<crate::dto::NovoUsuarioDto, ErroApi> {
        let requisicao = Requisicao::api(Method::PUT, "usuario/novo").json(corpo);
        self.json(Rota::Autenticada, requisicao).await
    }

    /// `GET /sip/usuario?usuario_id=` (§14.1; permissão `sip`): o ramal da pessoa, sem as senhas;
    /// `{}` sem ramal (e também para a conta que não existe).
    pub async fn sip_do_usuario(&self, usuario_id: i64) -> Result<crate::dto::SipUsuarioDto, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "sip/usuario").consulta("usuario_id", usuario_id);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `PUT /sip/usuario` (§14.1; permissão `sip`): cria ou altera o ramal e devolve o salvo, sem as
    /// senhas. As conferências do servidor (400) vêm com o texto dele; a conta que não existe, 404
    /// "Usuário não encontrado.". Sem WebSocket. O corpo (com as senhas) nunca vai ao registro.
    pub async fn salvar_sip_do_usuario(
        &self,
        corpo: &crate::dto::SalvarSipUsuarioRequisicao,
    ) -> Result<crate::dto::SipUsuarioDto, ErroApi> {
        let requisicao = Requisicao::api(Method::PUT, "sip/usuario").json(corpo);
        self.json(Rota::Autenticada, requisicao).await
    }

    /// `DELETE /sip/usuario?usuario_id=` (§14.1; permissão `sip`): apaga o ramal; `{}` sempre.
    pub async fn excluir_sip_do_usuario(&self, usuario_id: i64) -> Result<(), ErroApi> {
        let requisicao = Requisicao::api(Method::DELETE, "sip/usuario").consulta("usuario_id", usuario_id);
        let _: IgnoredAny = self.json(Rota::Autenticada, Ok(requisicao)).await?;
        Ok(())
    }

    // --- Anexos: baixar (doc 01 §8) ---

    /// `GET /anexo?identificador=` (§8.3): a URL assinada do download, um GET que vale 600 s
    /// (quem guarda e renova é o `DownloadsRepositorio`). Só com o identificador validado (S45):
    /// ele vai na *query*. 404 "Anexo não encontrado"; 400 "Upload ainda não foi concluído" ou
    /// "Upload falhou". A rota não confere se a conta participa de uma conversa com o anexo (S4).
    pub async fn url_do_anexo(
        &self,
        identificador: &conversa_modelo::caminho_de_anexo::IdentificadorDeAnexo,
    ) -> Result<crate::dto::UrlAnexoDto, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "anexo").consulta("identificador", identificador.como_texto());
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    /// `GET /anexos` (§8.5; linha 37 do §4; TODO 8.15 e 8.26): a galeria, do mais novo ao mais
    /// antigo. Vão sempre os seis parâmetros, como o web: a `conversa` (`0` = todas as da pessoa),
    /// o `autor` `0`, a `direcao` (vazia = todas), os `tipos` em CSV, o `antes` (`0` na primeira
    /// página) e o `limite` (60, a página do web). Conversa alheia, 403.
    pub async fn anexos(
        &self,
        consulta: &conversa_modelo::anexos_da_conversa::ConsultaDeAnexos,
    ) -> Result<Vec<crate::dto::AnexoItemDto>, ErroApi> {
        let requisicao = Requisicao::api(Method::GET, "anexos")
            .consulta("conversa", consulta.conversa.max(0))
            .consulta("autor", 0)
            .consulta("direcao", consulta.direcao.chave())
            .consulta("tipos", consulta.filtro.parametro())
            .consulta("antes", consulta.antes.max(0))
            .consulta("limite", conversa_modelo::anexos_da_conversa::LIMITE_ANEXOS);
        self.json(Rota::Autenticada, Ok(requisicao)).await
    }

    // --- Por baixo ---

    /// O `POST` com `{ "id": conversa_id }` dos avisos de digitando e gravando (a resposta, `{}`,
    /// não importa).
    async fn avisar(&self, caminho: &str, conversa_id: i64) -> Result<(), ErroApi> {
        let corpo = IdDto { id: conversa_id };
        let _: IgnoredAny = self
            .json(Rota::Autenticada, Requisicao::api(Method::POST, caminho).json(&corpo))
            .await?;
        Ok(())
    }

    /// Envia a requisição de uma rota do tipo `rota` (a pública sem o token) e lê o JSON. A
    /// requisição chega como `Result` porque o corpo JSON pode não montar.
    async fn json<T: DeserializeOwned>(
        &self,
        rota: Rota,
        requisicao: Result<Requisicao, FalhaHttp>,
    ) -> Result<T, ErroApi> {
        let requisicao = requisicao.map_err(|falha| classificar(falha, rota))?;
        let requisicao = if rota.e_publica() {
            requisicao.publica()
        } else {
            requisicao
        };
        self.http
            .json(requisicao)
            .await
            .map_err(|falha| classificar(falha, rota))
    }
}

/// O `PUT` na URL assinada não foi ([`ConversaApi::enviar_ao_armazenamento`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvioAoArmazenamento {
    /// O armazenamento recusou a URL ([`url_assinada_recusada`]): ela venceu (ou a assinatura não
    /// vale). Quem chama pede outra.
    UrlVencida,
    /// A rede ou outro status, classificado como numa rota pública.
    Falhou(ErroApi),
}

/// O armazenamento recusou a URL assinada (ANX-14; ≈ K `urlAssinadaRecusada`, no
/// `AnexosRepositorio.kt`): vencida ou com a assinatura que não confere. Nos dois casos, vale pedir
/// outra URL ao servidor, **uma vez** (quem chama não repete de novo).
/// - **O Garage** (o armazenamento desde o servidor `d9b2646`) responde 400 à vencida
///   (`InvalidRequest`, "Date is too old") e 403 à assinatura errada;
/// - **o MinIO**, que ele substituiu, respondia 403 às duas.
pub fn url_assinada_recusada(status: u16) -> bool {
    matches!(status, 400 | 403)
}

/// O [`ErroApi`] da falha, com o texto técnico do servidor no registro (a pessoa vê a mensagem
/// própria; o status já está na linha do cliente HTTP).
fn classificar(falha: FalhaHttp, rota: Rota) -> ErroApi {
    let erro = ErroApi::classificar(falha, rota);
    if erro.vale_registrar() {
        tracing::warn!("erro da API: {}", erro.para_registro());
    }
    erro
}
