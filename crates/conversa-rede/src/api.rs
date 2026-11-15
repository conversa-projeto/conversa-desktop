//! A API REST do Conversa, tipada (≈ K `ConversaApi.kt`; doc 01 §4): um método por rota, com o
//! caminho relativo a `<base>/api/`, o DTO de ida e o de volta.
//!
//! Na 1.8, o esqueleto e as rotas da sessão. Cada etapa acrescenta as rotas que usa, no bloco da
//! área (como no Kotlin). O token, a *query*, os prazos e o registro são do [`ClienteHttp`]; cada
//! rota diz a sua [`Rota`] (autenticada, pública ou o login), que marca as públicas e classifica a
//! falha como [`ErroApi`] (1.9).

use serde::de::{DeserializeOwned, IgnoredAny};

use crate::dto::{
    AlterarConversaRequisicao, AlterarDispositivoRequisicao, AlterarPastaRequisicao, ArquivadaResposta,
    ArquivarRequisicao, CadastroDto, CadastroRequisicao, ChamadaPendenteDto, ContatoDto, ConversaCriadaDto,
    ConversaDto, CriarConversaRequisicao, CriarPastaRequisicao, DispositivoDto, EnviarMensagemRequisicao, FixadasDto,
    IdDto, IdsDto, IncluirMembroRequisicao, LoginRequisicao, LoginResposta, MarcarStatusRequisicao, MembroDto,
    MensagemCriadaDto, MensagemDto, NovaMensagemDto, PastaDto, PresencaContatoDto, QuantidadeDto, RecursosDto,
    RespostasVistasDto, StatusMensagemDto, SucessoDto, UsuarioDto, VinculoConversaDto, VisualizarPostagemRequisicao,
};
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
    /// [`MembroDto`], **não** o `usuario_id`). Hoje o servidor só aceita o próprio vínculo, o
    /// "Sair do grupo" (S15): o de outra pessoa volta 403. Nenhum evento sai.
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

    /// `PUT /mensagem` (§10.3): cria a mensagem. Volta a linha crua (o `id`, o `usuario_id`, a
    /// conversa e as datas), sem os conteúdos nem o status: quem mandou já tem o resto. O 403 diz a
    /// permissão de uso que falta, num texto para a pessoa. O cliente HTTP não repete o PUT.
    pub async fn enviar_mensagem(&self, corpo: &EnviarMensagemRequisicao) -> Result<MensagemCriadaDto, ErroApi> {
        self.json(Rota::Autenticada, Requisicao::api(Method::PUT, "mensagem").json(corpo))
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

    // --- Atividades (doc 01 §12) ---

    /// `GET /atividades/novas`: quantas estão pendentes (o contador da aba).
    pub async fn atividades_novas(&self) -> Result<QuantidadeDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "atividades/novas")))
            .await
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

    // --- Sistema (doc 01 §13) ---

    /// `GET /recursos` (§13.3; linha 75 do §4): o que está configurado no servidor (a transcrição,
    /// a IA de conversa e a base de conhecimento), para qualquer conta. Diz se está configurado,
    /// não se responde. Quem guarda e mostra é o FC-419; `conhecimento` não quer dizer `ia`
    /// (pegadinha 102).
    pub async fn recursos(&self) -> Result<RecursosDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "recursos")))
            .await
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

/// O [`ErroApi`] da falha, com o texto técnico do servidor no registro (a pessoa vê a mensagem
/// própria; o status já está na linha do cliente HTTP).
fn classificar(falha: FalhaHttp, rota: Rota) -> ErroApi {
    let erro = ErroApi::classificar(falha, rota);
    if erro.vale_registrar() {
        tracing::warn!("erro da API: {}", erro.para_registro());
    }
    erro
}
