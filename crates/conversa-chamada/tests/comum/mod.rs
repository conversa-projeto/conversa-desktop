//! A cena dos testes do gerenciador: os falsos de `conversa_chamada::falsos`, o socket como um
//! `broadcast` que o teste alimenta, o usuário 7 (a Ana) e o relógio que anda com o tempo pausado
//! do `tokio` (o `#[tokio::test(start_paused = true)]`). Nada toca, nada abre o microfone, nada vai
//! a um servidor.
//!
//! Como no Kotlin, o monitor de 4 s roda para sempre durante a chamada: o tempo só anda pelo
//! [`Cena::passar`], aos poucos (cada temporizador dispara na hora dele), e o [`rodar`] deixa as
//! tarefas prontas andarem (o `runCurrent` do Kotlin).

#![allow(dead_code, reason = "cada binário de teste usa uma parte da cena")]

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use conversa_chamada::falsos::{
    CapturaFalsa, Diario, JanelasFalsas, MidiaFalsa, RemotoFalso, SinaisFalsos, ToastsFalsos, ToqueFalso, participante,
};
use conversa_chamada::{AvisoChamada, EstadoChamada, FaseChamada, GerenciadorChamadas, PecasDaChamada};
use conversa_modelo::Relogio;
use conversa_modelo::chamada::{
    Chamada, ChamadaPendente, ParticipanteChamada, StatusChamada, StatusParticipante, TipoChamada,
};
use conversa_modelo::conexao::MotivoDoFechamento;
use conversa_rede::EventoSocket;
use time::OffsetDateTime;
use time::macros::datetime;
use tokio::sync::{broadcast, watch};

pub const EU: i64 = 7;
pub const OUTRO: i64 = 8;
pub const TERCEIRO: i64 = 9;
pub const RECEBIDA: i64 = 20;
pub const INICIO: OffsetDateTime = datetime!(2026-10-08 12:00 UTC);

/// A hora que anda com o tempo (pausado) do `tokio`, a partir de [`INICIO`].
struct RelogioDoTeste {
    comeco: tokio::time::Instant,
}

impl Relogio for RelogioDoTeste {
    fn agora(&self) -> OffsetDateTime {
        INICIO + (tokio::time::Instant::now() - self.comeco)
    }
}

/// Deixa andar tudo o que está pronto (sem mexer no relógio).
pub async fn rodar() {
    for _ in 0..200 {
        tokio::task::yield_now().await;
    }
}

pub fn p(usuario_id: i64, status: StatusParticipante) -> ParticipanteChamada {
    participante(usuario_id, status)
}

/// Uma chamada criada pelo `criado_por` às [`INICIO`].
pub fn chamada(
    id: i64,
    tipo: TipoChamada,
    participantes: Vec<ParticipanteChamada>,
    status: StatusChamada,
    criado_por: i64,
) -> Chamada {
    Chamada {
        id,
        tipo,
        status,
        criado_em: Some(INICIO),
        criado_por: Some(criado_por),
        iniciada: None,
        finalizada: None,
        conversa_chat_id: None,
        participantes,
    }
}

pub fn pendente(id: i64, criado_em: OffsetDateTime) -> ChamadaPendente {
    ChamadaPendente {
        id,
        tipo: TipoChamada::Audio,
        status: StatusChamada::Pendente,
        conversa_id: 42,
        criado_em: Some(criado_em),
        criado_por: Some(OUTRO),
    }
}

pub struct Cena {
    pub g: GerenciadorChamadas,
    pub diario: Diario,
    pub remoto: Arc<RemotoFalso>,
    pub midia: Arc<MidiaFalsa>,
    pub toque: Arc<ToqueFalso>,
    pub janelas: Arc<JanelasFalsas>,
    pub sinais: Arc<SinaisFalsos>,
    /// A captura de tela falsa (6.31): um monitor e uma janela, e nada é capturado.
    pub captura: Arc<CapturaFalsa>,
    pub eventos: broadcast::Sender<EventoSocket>,
    pub usuario: watch::Sender<Option<i64>>,
    /// Cada aviso da regra D14, na ordem.
    pub d14: Arc<Mutex<Vec<bool>>>,
    /// A pessoa longe do computador (o `ConexaoTempoReal::pessoa_longe`): `None`, no computador.
    pub longe: watch::Sender<Option<MotivoDoFechamento>>,
    /// As pendentes da sincronização (o `SyncManager::chamadas_pendentes`): `None` até a primeira.
    pub pendentes: watch::Sender<Option<Vec<ChamadaPendente>>>,
    avisos: Mutex<broadcast::Receiver<AvisoChamada>>,
}

impl Cena {
    /// O gerenciador no runtime do teste (de uma thread só), na conta da Ana (7).
    pub fn montar() -> Self {
        Self::montar_com_pendentes(None)
    }

    /// Como o [`montar`](Self::montar), com a sincronização que já achou `pendentes` antes de o
    /// gerenciador nascer.
    pub fn montar_com_pendentes(pendentes_de_antes: Option<Vec<ChamadaPendente>>) -> Self {
        let diario = Diario::default();
        let remoto = Arc::new(RemotoFalso::new(diario.clone(), EU));
        let midia = Arc::new(MidiaFalsa::new(diario.clone()));
        let toque = Arc::new(ToqueFalso::new(diario.clone()));
        let janelas = Arc::new(JanelasFalsas::new(diario.clone()));
        let sinais = Arc::new(SinaisFalsos::new(diario.clone()));
        let captura = Arc::new(CapturaFalsa::new(diario.clone()));
        let (eventos, recebidos) = broadcast::channel(64);
        let (usuario, eu) = watch::channel(Some(EU));
        let d14 = Arc::new(Mutex::new(Vec::new()));
        let (longe, pessoa_longe) = watch::channel(None);
        let (pendentes, da_sincronizacao) = watch::channel(pendentes_de_antes);
        let g = GerenciadorChamadas::novo(
            tokio::runtime::Handle::current(),
            PecasDaChamada {
                remoto: Arc::clone(&remoto) as _,
                midia: Arc::clone(&midia) as _,
                toque: Arc::clone(&toque) as _,
                toasts: Arc::new(ToastsFalsos::new(diario.clone())),
                janelas: Arc::clone(&janelas) as _,
                sinais: Arc::clone(&sinais) as _,
                relogio: Arc::new(RelogioDoTeste {
                    comeco: tokio::time::Instant::now(),
                }),
                usuario: eu,
                eventos: recebidos,
                chamada_ativa: {
                    let d14 = Arc::clone(&d14);
                    Arc::new(move |ativa| d14.lock().unwrap_or_else(PoisonError::into_inner).push(ativa))
                },
                pessoa_longe,
                pendentes: da_sincronizacao,
                captura: Arc::clone(&captura) as _,
            },
        );
        janelas.olhar(g.estado());
        let avisos = Mutex::new(g.avisos());
        Self {
            g,
            diario,
            remoto,
            midia,
            toque,
            janelas,
            sinais,
            captura,
            eventos,
            usuario,
            d14,
            longe,
            pendentes,
            avisos,
        }
    }

    /// A pessoa sai do computador (`Some`) ou volta (`None`), e tudo o que isso faz andar.
    pub async fn pessoa_longe(&self, motivo: Option<MotivoDoFechamento>) {
        self.longe.send_replace(motivo);
        rodar().await;
    }

    /// A sincronização achou estas pendentes (o `Estado` dela avisa a cada busca, mesmo com a
    /// lista igual), e tudo o que isso faz andar.
    pub async fn sincronizou(&self, lista: Vec<ChamadaPendente>) {
        self.pendentes.send_replace(Some(lista));
        rodar().await;
    }

    pub fn atual(&self) -> EstadoChamada {
        self.g.atual()
    }

    pub fn fase(&self) -> FaseChamada {
        self.g.atual().fase
    }

    /// O que o servidor falso recebeu.
    pub fn remoto(&self) -> Vec<String> {
        self.diario.de("remoto")
    }

    /// O que a mídia falsa fez.
    pub fn midia(&self) -> Vec<String> {
        self.diario.de("midia")
    }

    pub fn remoto_com(&self, comeco: &str) -> Vec<String> {
        self.remoto().into_iter().filter(|l| l.starts_with(comeco)).collect()
    }

    pub fn midia_com(&self, comeco: &str) -> Vec<String> {
        self.midia().into_iter().filter(|l| l.starts_with(comeco)).collect()
    }

    /// O último aviso da regra D14 (`None`: nenhum ainda).
    pub fn ativa(&self) -> Option<bool> {
        self.d14.lock().unwrap_or_else(PoisonError::into_inner).last().copied()
    }

    /// Os avisos que chegaram desde a última vez.
    pub fn avisos(&self) -> Vec<AvisoChamada> {
        let mut avisos = self.avisos.lock().unwrap_or_else(PoisonError::into_inner);
        let mut lista = Vec::new();
        while let Ok(aviso) = avisos.try_recv() {
            lista.push(aviso);
        }
        lista
    }

    /// Um evento do socket, e tudo o que ele faz andar.
    pub async fn evento(&self, evento: EventoSocket) {
        self.eventos.send(evento).expect("o gerenciador ouve o socket");
        rodar().await;
    }

    pub async fn recebida(&self, chamada_id: i64, de: i64) {
        self.evento(EventoSocket::ChamadaRecebida {
            chamada_id,
            usuario_id: de,
        })
        .await;
    }

    pub async fn finalizada(&self, chamada_id: i64) {
        self.evento(EventoSocket::ChamadaFinalizada {
            chamada_id,
            usuario_id: OUTRO,
        })
        .await;
    }

    pub async fn recusou(&self, chamada_id: i64, quem: i64) {
        self.evento(EventoSocket::UsuarioRecusou {
            chamada_id,
            usuario_id: quem,
        })
        .await;
    }

    pub async fn entrou(&self, chamada_id: i64, quem: i64) {
        self.evento(EventoSocket::UsuarioEntrou {
            chamada_id,
            usuario_id: quem,
        })
        .await;
    }

    pub async fn saiu(&self, chamada_id: i64, quem: i64) {
        self.evento(EventoSocket::UsuarioSaiu {
            chamada_id,
            usuario_id: quem,
        })
        .await;
    }

    pub async fn video_ativado(&self, chamada_id: i64, quem: i64) {
        self.evento(EventoSocket::VideoAtivado {
            chamada_id,
            usuario_id: quem,
        })
        .await;
    }

    pub async fn sinal(&self, chamada_id: i64, quem: i64, dados: serde_json::Value) {
        let serde_json::Value::Object(dados) = dados else {
            panic!("o sinal é um objeto");
        };
        self.evento(EventoSocket::SinalChamada {
            chamada_id,
            usuario_id: quem,
            dados,
        })
        .await;
    }

    /// O tempo anda `quanto`, aos poucos: cada temporizador dispara na hora dele.
    pub async fn passar(&self, quanto: Duration) {
        let passo = Duration::from_millis(100);
        let mut falta = quanto;
        while !falta.is_zero() {
            let agora = falta.min(passo);
            tokio::time::advance(agora).await;
            rodar().await;
            falta -= agora;
        }
    }

    /// Liguei de áudio para `outros`, na conversa 42: está chamando.
    pub async fn ligando(&self, outros: &[i64]) {
        self.g.ligar(TipoChamada::Audio, outros.to_vec(), Some(42));
        rodar().await;
        assert_eq!(self.fase(), FaseChamada::Chamando);
    }

    /// O Outro (8) me ligou (51) e está tocando.
    pub async fn tocando(&self, tipo: TipoChamada, outros: Vec<ParticipanteChamada>) {
        let mut participantes = outros;
        participantes.push(p(EU, StatusParticipante::Pendente));
        self.remoto
            .definir_dados(chamada(RECEBIDA, tipo, participantes, StatusChamada::Pendente, OUTRO));
        self.recebida(RECEBIDA, OUTRO).await;
        assert!(self.atual().tocando(), "está tocando: {:?}", self.atual());
    }

    /// Tocando de áudio com o Outro já na chamada.
    pub async fn tocando_do_outro(&self) {
        self.tocando(TipoChamada::Audio, vec![p(OUTRO, StatusParticipante::Entrou)])
            .await;
    }

    /// Atendi a recebida de áudio: ativa.
    pub async fn ativa_recebida(&self, outros: Vec<ParticipanteChamada>) {
        self.tocando(TipoChamada::Audio, outros).await;
        self.g.atender(false);
        rodar().await;
        self.remoto.mudar_status(RECEBIDA, EU, StatusParticipante::Entrou);
        assert_eq!(self.fase(), FaseChamada::Ativa);
    }

    /// Atendi a recebida de áudio do Outro: ativa.
    pub async fn ativa_com_o_outro(&self) {
        self.ativa_recebida(vec![p(OUTRO, StatusParticipante::Entrou)]).await;
    }
}
