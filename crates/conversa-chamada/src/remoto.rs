//! O que o gerenciador pede ao servidor (doc 01 §9.2; ≈ K `core/data` `ChamadasRepositorio.kt`, a
//! interface `ChamadasRemotas`). A *trait* deixa os testes do gerenciador com o servidor que eles
//! controlam (as respostas lentas, as recusas); a de verdade é o [`ChamadasRepositorio`], sobre a
//! [`ConversaApi`].

use conversa_modelo::chamada::{Chamada, TipoChamada};
use conversa_rede::ConversaApi;
use conversa_rede::ErroApi;
use conversa_rede::dto::{
    AdicionarUsuarioChamadaRequisicao, ChamarNovamenteRequisicao, IdDto, IniciarChamadaRequisicao,
    RecusarChamadaRequisicao,
};

use crate::pecas::Futuro;

/// As rotas da chamada que o gerenciador usa.
pub trait ChamadasRemotas: Send + Sync {
    /// `PUT /chamada/iniciar`: `usuarios` já com quem liga.
    fn iniciar(
        &self,
        tipo: TipoChamada,
        usuarios: Vec<i64>,
        conversa_id: Option<i64>,
    ) -> Futuro<'_, Result<Chamada, ErroApi>>;

    /// `GET /chamada/dados?id=`.
    fn dados(&self, chamada_id: i64) -> Futuro<'_, Result<Chamada, ErroApi>>;

    /// `POST /chamada/entrar`.
    fn entrar(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>>;

    /// `POST /chamada/recusar`; com `nao_atendeu`, vira chamada perdida.
    fn recusar(&self, chamada_id: i64, nao_atendeu: bool) -> Futuro<'_, Result<(), ErroApi>>;

    /// `POST /chamada/sair`.
    fn sair(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>>;

    /// `POST /chamada/cancelar`.
    fn cancelar(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>>;

    /// `POST /chamada/video`: avisa os outros que liguei o vídeo (WS 56).
    fn anunciar_video(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>>;

    /// `PUT /chamada/usuario`.
    fn adicionar(&self, chamada_id: i64, usuario_id: i64) -> Futuro<'_, Result<(), ErroApi>>;

    /// `POST /chamada/chamar-novamente`: devolve os dados da chamada.
    fn chamar_novamente(&self, chamada_id: i64, usuario_id: i64) -> Futuro<'_, Result<Chamada, ErroApi>>;

    /// `PUT /chamada/chat`: a conversa do chat da chamada.
    fn chat(&self, chamada_id: i64) -> Futuro<'_, Result<i64, ErroApi>>;
}

/// As rotas de verdade, pela [`ConversaApi`] do núcleo.
#[derive(Debug, Clone)]
pub struct ChamadasRepositorio {
    api: ConversaApi,
}

impl ChamadasRepositorio {
    pub fn new(api: ConversaApi) -> Self {
        Self { api }
    }
}

/// O corpo do `iniciar` como o Kotlin e o web montam: sem repetir ninguém, e a conversa só quando
/// é uma de verdade (o servidor já trata o `<= 0` como sem conversa).
pub fn requisicao_de_iniciar(
    tipo: TipoChamada,
    usuarios: &[i64],
    conversa_id: Option<i64>,
) -> IniciarChamadaRequisicao {
    let mut vistos = Vec::with_capacity(usuarios.len());
    for &usuario in usuarios {
        if !vistos.contains(&usuario) {
            vistos.push(usuario);
        }
    }
    IniciarChamadaRequisicao {
        tipo: Some(tipo.codigo()),
        conversa_id: conversa_id.filter(|id| *id > 0),
        usuarios: vistos.into_iter().map(|id| IdDto { id }).collect(),
    }
}

impl ChamadasRemotas for ChamadasRepositorio {
    fn iniciar(
        &self,
        tipo: TipoChamada,
        usuarios: Vec<i64>,
        conversa_id: Option<i64>,
    ) -> Futuro<'_, Result<Chamada, ErroApi>> {
        Box::pin(async move {
            let corpo = requisicao_de_iniciar(tipo, &usuarios, conversa_id);
            Ok(self.api.iniciar_chamada(&corpo).await?.para_modelo())
        })
    }

    fn dados(&self, chamada_id: i64) -> Futuro<'_, Result<Chamada, ErroApi>> {
        Box::pin(async move { Ok(self.api.dados_chamada(chamada_id).await?.para_modelo()) })
    }

    fn entrar(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move { self.api.entrar_chamada(chamada_id).await.map(|_| ()) })
    }

    fn recusar(&self, chamada_id: i64, nao_atendeu: bool) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move {
            // Como o Kotlin: o `nao_atendeu` só vai quando é `true`.
            let corpo = RecusarChamadaRequisicao {
                id: chamada_id,
                nao_atendeu: nao_atendeu.then_some(true),
            };
            self.api.recusar_chamada(&corpo).await.map(|_| ())
        })
    }

    fn sair(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move { self.api.sair_chamada(chamada_id).await.map(|_| ()) })
    }

    fn cancelar(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move { self.api.cancelar_chamada(chamada_id).await.map(|_| ()) })
    }

    fn anunciar_video(&self, chamada_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move { self.api.ativar_video_chamada(chamada_id).await })
    }

    fn adicionar(&self, chamada_id: i64, usuario_id: i64) -> Futuro<'_, Result<(), ErroApi>> {
        Box::pin(async move {
            let corpo = AdicionarUsuarioChamadaRequisicao { chamada_id, usuario_id };
            self.api.adicionar_usuario_chamada(&corpo).await.map(|_| ())
        })
    }

    fn chamar_novamente(&self, chamada_id: i64, usuario_id: i64) -> Futuro<'_, Result<Chamada, ErroApi>> {
        Box::pin(async move {
            let corpo = ChamarNovamenteRequisicao { chamada_id, usuario_id };
            Ok(self.api.chamar_novamente(&corpo).await?.para_modelo())
        })
    }

    fn chat(&self, chamada_id: i64) -> Futuro<'_, Result<i64, ErroApi>> {
        Box::pin(async move { Ok(self.api.chat_chamada(chamada_id).await?.conversa_id) })
    }
}
