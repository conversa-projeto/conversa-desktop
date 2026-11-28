//! Um teste por DTO, com as *fixtures* do contrato em `testes/fixtures/` (TODO 1.10, FC-108; ≈ K
//! `DesserializacaoTest.kt`). As antigas são do servidor de outubro (sem `pendente`, `uso`,
//! `emoji`…) e conferem a tolerância; as `*-atuais` e as novas trazem os campos de agora.

use conversa_modelo::atividade::TipoAtividade;
use conversa_modelo::chamada::{StatusChamada, TipoChamada};
use conversa_modelo::conversa::TipoConversa;
use conversa_modelo::mensagem::{StatusTranscricao, TipoConteudo, TipoReferencia};
use conversa_modelo::pasta::StatusSugestoes;
use conversa_modelo::resumo::{PeriodoResumo, StatusResumo};
use conversa_rede::Campo;
use conversa_rede::dto::*;
use conversa_testes::fixtures;
use serde::de::DeserializeOwned;
use time::Duration;
use time::macros::datetime;

fn ler<T: DeserializeOwned>(nome: &str) -> T {
    serde_json::from_str(&fixtures::ler(nome)).unwrap_or_else(|erro| panic!("{nome}: {erro}"))
}

fn de_texto<T: DeserializeOwned>(json: &str) -> T {
    serde_json::from_str(json).unwrap_or_else(|erro| panic!("{json}: {erro}"))
}

fn json<T: serde::Serialize>(valor: &T) -> String {
    serde_json::to_string(valor).expect("json")
}

/// Uma linha da tabela: o nome da *fixture* e a função que a lê com o DTO dela.
type LeituraDaFixture = (&'static str, fn(&str));

/// Cada *fixture* e o DTO que a lê. Uma *fixture* nova sem linha aqui reprova
/// [`toda_fixture_tem_um_dto`].
macro_rules! tabela {
    ($($nome:literal => $tipo:ty),* $(,)?) => {
        vec![$(($nome, (|nome: &str| { ler::<$tipo>(nome); }) as fn(&str))),*]
    };
}

fn dto_de_cada_fixture() -> Vec<LeituraDaFixture> {
    tabela! {
        "anexo-existe.json" => AnexoExisteDto,
        "anexo-put-existente.json" => IncluirAnexoResposta,
        "anexo-put-novo.json" => IncluirAnexoResposta,
        "anexo-url.json" => UrlAnexoDto,
        "anexos.json" => Vec<AnexoItemDto>,
        "atividades-casos.json" => Vec<AtividadeDto>,
        "atividades-novas.json" => QuantidadeDto,
        "atividades-pendentes.json" => Vec<AtividadeDto>,
        "atividades.json" => Vec<AtividadeDto>,
        "cadastro-fechado.json" => CadastroDto,
        // As ações da chamada (6.2) no formato do doc 01 §9 (o `capturar-fixtures` só pega os GET).
        "chamada-acao.json" => IdDto,
        "chamada-chat.json" => ChatChamadaDto,
        "chamada-dados.json" => DadosChamadaDto,
        "chamada-iniciada.json" => DadosChamadaDto,
        "chamada-recebida.json" => DadosChamadaDto,
        "chamadas-historico-atual.json" => Vec<ChamadaHistoricoDto>,
        "chamadas-historico.json" => Vec<ChamadaHistoricoDto>,
        "chamadas-pendentes.json" => Vec<ChamadaPendenteDto>,
        "contatos-atuais.json" => Vec<ContatoDto>,
        "contatos-online.json" => IdsDto,
        "contatos.json" => Vec<ContatoDto>,
        "conversa-presentes.json" => IdsDto,
        "conversas-atuais.json" => Vec<ConversaDto>,
        "conversas-casos.json" => Vec<ConversaDto>,
        "conversas.json" => Vec<ConversaDto>,
        "enquete.json" => EnqueteDto,
        "espaco.json" => EspacoDto,
        // Um evento do WebSocket de cada tipo: quem lê é o `EventoSocket` (`evento_socket.rs`).
        "eventos-socket.json" => Vec<serde_json::Value>,
        "ice-lista.json" => IceDto,
        "ice.json" => IceDto,
        "login.json" => LoginResposta,
        "membros.json" => Vec<MembroDto>,
        "mensagem-enviada.json" => MensagemCriadaDto,
        "mensagem-status-detalhe.json" => Vec<StatusDetalheDto>,
        "mensagem-status.json" => Vec<StatusMensagemDto>,
        "mensagens-atuais.json" => Vec<MensagemDto>,
        "mensagens-novas.json" => Vec<NovaMensagemDto>,
        "mensagens.json" => Vec<MensagemDto>,
        "parametros-atuais.json" => ParametrosDto,
        "parametros.json" => ParametrosDto,
        "pastas-sugestao.json" => SugestoesPastasDto,
        "pastas.json" => Vec<PastaDto>,
        "permissoes-uso.json" => PermissoesDto,
        "permissoes.json" => PermissoesDto,
        "presenca.json" => Vec<PresencaContatoDto>,
        "privacidade.json" => PrivacidadeDto,
        "recursos.json" => RecursosDto,
        "resumo.json" => ResumoDto,
        "sip-pabx.json" => SipDto,
        "sip-usuario-vazio.json" => SipUsuarioDto,
        "sip-usuario.json" => SipUsuarioDto,
        "sip-vazio.json" => SipDto,
        "sip.json" => SipDto,
        "transcricao.json" => TranscricaoDto,
        "usuario-novo.json" => NovoUsuarioDto,
        "usuario-permissoes.json" => Vec<String>,
        "usuario.json" => UsuarioDto,
    }
}

#[test]
fn toda_fixture_tem_um_dto() {
    let tabela = dto_de_cada_fixture();
    let sem_dto: Vec<_> = fixtures::nomes()
        .into_iter()
        .filter(|nome| !tabela.iter().any(|(fixture, _)| fixture == nome))
        .collect();
    assert!(sem_dto.is_empty(), "fixtures sem DTO na tabela: {sem_dto:?}");
    for (nome, ler) in tabela {
        ler(nome);
    }
}

#[test]
fn login() {
    let login: LoginResposta = ler("login.json");
    assert_eq!(login.id, 7);
    assert_eq!(login.telefone, None);
    assert_eq!(login.dispositivo.as_ref().map(|d| d.id), Some(12));
    assert!(login.token.valor().starts_with("eyJ"));
    assert!(!format!("{login:?}").contains("eyJ"));
}

#[test]
fn cadastro_e_usuario() {
    assert!(!ler::<CadastroDto>("cadastro-fechado.json").aberto);
    assert!(de_texto::<CadastroDto>(r#"{"aberto":null}"#).aberto);
    let usuario: UsuarioDto = ler("usuario.json");
    assert_eq!(usuario.avatar_anexo_id, Some(9));
    assert_eq!(usuario.criado_em, Some(datetime!(2026-10-01 09:00 UTC)));
}

#[test]
fn conversas() {
    let lista: Vec<_> = ler::<Vec<ConversaDto>>("conversas-casos.json")
        .into_iter()
        .map(ConversaDto::para_modelo)
        .collect();
    assert_eq!(lista[0].tipo, TipoConversa::Direta);
    assert_eq!(lista[0].nao_lidas, 3);
    assert_eq!(
        lista[0].ultima_mensagem_em,
        Some(datetime!(2026-10-06 12:00:00.123 UTC))
    );
    assert!(lista[0].fixada());
    assert_eq!(lista[1].titulo(), "Conversa #43");
    assert!(lista[1].arquivada());
    assert_eq!(lista[1].ultima_mensagem_id, 0);
    assert_eq!(lista[2].titulo(), "Projeto");
    // O servidor de outubro não mandava `emoji` nem `chamada`.
    assert!(lista.iter().all(|c| c.emoji.is_none() && !c.chamada));

    let reais = ler::<Vec<ConversaDto>>("conversas.json");
    assert_eq!(reais.len(), 13);
    let direta = reais.into_iter().find(|c| c.id == 1).expect("conversa 1").para_modelo();
    assert!(direta.arquivada());
    assert_eq!(direta.nao_lidas, 7);
}

#[test]
fn conversa_com_emoji_do_grupo_e_chat_de_ligacao() {
    let lista: Vec<_> = ler::<Vec<ConversaDto>>("conversas-atuais.json")
        .into_iter()
        .map(ConversaDto::para_modelo)
        .collect();
    let resumo: Vec<_> = lista.iter().map(|c| (c.id, c.emoji.as_deref(), c.chamada)).collect();
    assert_eq!(resumo, [(15, Some("🎉"), true), (3, None, false), (42, None, false)]);
    assert_eq!(lista[1].descricao.as_deref(), Some("Grupo criado pelo B"));
    assert_eq!(lista[1].fixada_ordem, Some(2));
    let avatar = format!("{:?}", lista[1].avatar_url);
    assert!(
        !avatar.contains("ASSINATURA") && !avatar.contains("CREDENCIAL"),
        "{avatar}"
    );
    assert_eq!(lista[2].destinatario_id, Some(8));
}

#[test]
fn mensagens() {
    let lista: Vec<_> = ler::<Vec<MensagemDto>>("mensagens.json")
        .into_iter()
        .map(MensagemDto::para_modelo)
        .collect();

    let com_resposta = &lista[1];
    let ordens: Vec<_> = com_resposta.conteudos.iter().map(|c| c.ordem).collect();
    assert_eq!(ordens, [1, 2]);
    assert_eq!(com_resposta.conteudos[1].tipo, TipoConteudo::Imagem);
    let referencia = com_resposta.referencia.as_ref().expect("referência");
    assert_eq!(referencia.tipo, TipoReferencia::Resposta);
    let respondida = referencia.mensagem.as_ref().expect("respondida");
    assert_eq!(respondida.conteudos[0].conteudo, "Olá, tudo bem? 😀");
    let encaminhada = respondida.referencia.as_ref().expect("encaminhada");
    assert_eq!(encaminhada.tipo, TipoReferencia::Encaminhamento);
    assert!(encaminhada.mensagem.as_ref().expect("original").oculta());
    let reacao = &com_resposta.reacoes[0];
    assert_eq!((reacao.quantidade, reacao.reagiu), (2, true));
    assert_eq!(reacao.usuarios[0].nome, "Bruno Lima");

    let oculta = &lista[2];
    assert!(oculta.oculta());
    assert!(oculta.referencia.is_none() && oculta.reacoes.is_empty());

    let agendada = &lista[3];
    assert_eq!(agendada.data_efetiva(), datetime!(2026-10-07 09:00 UTC));
    assert_eq!(agendada.conteudos[0].tipo, TipoConteudo::GravacaoAudio);

    // O tipo 9 era "desconhecido" em outubro e hoje é a localização: um texto que não é
    // localização não vira ponto nenhum (a bolha mostra "Localização").
    let tipos: Vec<_> = lista[5].conteudos.iter().map(|c| c.tipo).collect();
    assert_eq!(
        tipos,
        [
            TipoConteudo::Enquete,
            TipoConteudo::Localizacao,
            TipoConteudo::Figurinha
        ]
    );
    assert_eq!(ler_localizacao(&lista[5].conteudos[1].conteudo), None);
}

#[test]
fn resumo_da_chamada_no_conteudo_tipo_6_com_datas_sem_fuso() {
    let lista = ler::<Vec<MensagemDto>>("mensagens.json");
    let conteudo = lista
        .iter()
        .flat_map(|m| &m.conteudos)
        .find(|c| c.tipo == 6)
        .and_then(|c| c.conteudo.clone())
        .expect("tipo 6");
    let chamada = ler_chamada_da_mensagem(&conteudo).expect("chamada");
    assert_eq!(chamada.chamada_id, 10);
    assert_eq!(chamada.tipo, TipoChamada::Audio);
    assert!(chamada.encerrada());
    assert_eq!(chamada.duracao_segundos, Some(125));

    let grupo = ler_chamada_da_mensagem(
        r#"{"chamada_id":11,"tipo":2,"status":5,"iniciada":null,"finalizada":null,"duracao":null,
           "participantes":[{"usuario_id":7,"nome":"Ana","status":4,"duracao":60},{"usuario_id":8,"nome":"Bruno","status":1,"duracao":null},
           {"usuario_id":9,"nome":"Caio","status":2,"duracao":null}]}"#,
    )
    .expect("grupo");
    assert!(grupo.em_grupo() && grupo.falhou());
    let duracoes: Vec<_> = grupo.participantes.iter().map(|p| p.duracao_segundos).collect();
    assert_eq!(duracoes, [Some(60), None, None]);
    assert_eq!(ler_chamada_da_mensagem("não é json"), None);
}

#[test]
fn postagem_com_as_ultimas_respostas_e_confirmacao_com_lista() {
    let lista: Vec<_> = ler::<Vec<MensagemDto>>("mensagens-atuais.json")
        .into_iter()
        .map(MensagemDto::para_modelo)
        .collect();
    let aviso = &lista[0];
    let postagem = aviso.postagem.as_ref().expect("postagem");
    assert_eq!(postagem.titulo.as_deref(), Some("Teste de postagem"));
    assert_eq!((postagem.respostas, postagem.nao_lidas), (2, 1));
    let resposta = &postagem.ultimas[0];
    assert_eq!(resposta.postagem_id, Some(1170));
    assert_eq!(resposta.conteudos[0].conteudo, "Resposta");

    let confirmacao = aviso.confirmacao.as_ref().expect("confirmação");
    assert!(confirmacao.pode_confirmar && !confirmacao.confirmou);
    let nomes: Vec<_> = confirmacao.destinatarios.iter().map(|d| d.nome.as_str()).collect();
    assert_eq!(nomes, ["Ana Souza", "Carla Dias"]);
    assert_eq!(confirmacao.usuarios[0].usuario_id, 9);
    assert_eq!(
        confirmacao.usuarios[0].confirmada_em,
        Some(datetime!(2026-10-13 23:10 UTC))
    );
    let avatar = format!("{:?}", aviso.reacoes[0].usuarios[0].avatar_url);
    assert!(!avatar.contains("ASSINATURA"), "{avatar}");
    assert!(aviso.pastas.is_empty());
}

#[test]
fn localizacao_audio_chat_da_ligacao_e_pastas() {
    let mensagem = ler::<Vec<MensagemDto>>("mensagens-atuais.json").remove(1).para_modelo();
    let tipos: Vec<_> = mensagem.conteudos.iter().map(|c| c.tipo).collect();
    assert_eq!(
        tipos,
        [
            TipoConteudo::Localizacao,
            TipoConteudo::GravacaoAudio,
            TipoConteudo::Chamada,
            TipoConteudo::Desconhecido
        ]
    );

    let local = ler_localizacao(&mensagem.conteudos[0].conteudo).expect("localização");
    assert!(local.trajeto());
    assert_eq!(local.pontos[0].nome.as_deref(), Some("Praça da Sé"));
    assert_eq!(local.pontos[1].nome, None);
    assert_eq!((local.distancia, local.duracao), (Some(3120.0), Some(540.0)));
    // Lida e escrita de novo, sai igual ao que o web mandou.
    assert_eq!(localizacao_para_json(&local), mensagem.conteudos[0].conteudo);

    let audio = &mensagem.conteudos[1];
    assert_eq!(audio.duracao, Some(4.5));
    assert_eq!(audio.intensidade.as_deref(), Some(&[0, 12, 80, 100, 35][..]));
    assert_eq!(audio.transcricao_status, StatusTranscricao::Concluida);

    let ligacao = &mensagem.conteudos[2];
    assert_eq!(ligacao.chat_chamada_id, Some(15));
    let resumo = ler_chamada_da_mensagem(&ligacao.conteudo).expect("resumo");
    assert_eq!(resumo.tipo, TipoChamada::Video);

    assert_eq!(mensagem.pastas, [1, 3]);
    // Quem não é membro do chat da ligação não recebe o campo.
    let sem_chat: ConteudoDto = de_texto(r#"{"ordem":1,"tipo":6}"#);
    assert_eq!(sem_chat.chat_chamada_id, None);
}

#[test]
fn mensagem_enviada_novas_e_status() {
    let enviada: MensagemCriadaDto = ler("mensagem-enviada.json");
    assert_eq!((enviada.id, enviada.usuario_id), (106, Some(7)));
    assert_eq!(enviada.inserida, Some(datetime!(2026-10-06 12:30 UTC)));

    let novas: Vec<NovaMensagemDto> = ler("mensagens-novas.json");
    assert_eq!(novas[0].ate, "2026-10-06T12:20:00.123Z");

    let status: Vec<StatusMensagemDto> = ler("mensagem-status.json");
    assert!(status[0].visualizada);
    assert_eq!(status[1].excluida_em, Some(datetime!(2026-10-06 12:06 UTC)));

    let detalhe: Vec<StatusDetalheDto> = ler("mensagem-status-detalhe.json");
    assert_eq!(detalhe[0].visualizada, Some(datetime!(2026-10-06 12:03 UTC)));
    assert_eq!(detalhe[1].recebida, None);
}

#[test]
fn dados_da_chamada() {
    let chamada = ler::<DadosChamadaDto>("chamada-dados.json").para_modelo();
    assert_eq!(chamada.status, StatusChamada::Pendente);
    assert_eq!(chamada.tipo, TipoChamada::Video);
    assert_eq!(chamada.participantes.len(), 2);
    assert!(chamada.participantes[1].entrou_em.is_some());
    assert_eq!(chamada.conversa_chat_id, None);
}

#[test]
fn pendentes_sem_usuarios_e_historico() {
    let pendentes: Vec<ChamadaPendenteDto> = ler("chamadas-pendentes.json");
    let pendente = pendentes.into_iter().next().expect("pendente").para_modelo();
    assert_eq!(pendente.conversa_id, 0);

    let historico: Vec<ChamadaHistoricoDto> = ler("chamadas-historico.json");
    assert_eq!(historico.len(), 25);
    assert_eq!(historico[5].duracao, Some(49));
    assert_eq!(historico[7].clone().para_modelo().status, StatusChamada::Recusada);

    let atual: Vec<_> = ler::<Vec<ChamadaHistoricoDto>>("chamadas-historico-atual.json")
        .into_iter()
        .map(ChamadaHistoricoDto::para_modelo)
        .collect();
    assert_eq!(atual[0].conversa_chat_id, Some(15));
    assert_eq!(atual[0].conversa_id, Some(42));
    assert!(atual[0].participantes[0].avatar_url.is_some());
    // `conversa_id: 0` é "sem conversa".
    assert_eq!(atual[1].conversa_id, None);
    assert!(atual[1].participantes.is_empty());
}

#[test]
fn ice_com_urls_em_texto_ou_lista() {
    let ice = ler::<IceDto>("ice.json").para_modelo();
    assert!(ice.somente_relay);
    assert_eq!(ice.servidores[0].urls, ["turn:localhost:3478?transport=tcp"]);
    assert_eq!(ice.servidores[0].usuario.as_deref(), Some("1791610773:1"));
    assert!(!format!("{ice:?}").contains("Y3JlZGVu"), "a credencial no Debug");

    let lista = ler::<IceDto>("ice-lista.json").para_modelo();
    assert!(!lista.somente_relay);
    assert_eq!(lista.servidores[0].urls.len(), 2);
}

#[test]
fn atividades() {
    let antigas: Vec<_> = ler::<Vec<AtividadeDto>>("atividades-casos.json")
        .into_iter()
        .map(AtividadeDto::para_modelo)
        .collect();
    assert_eq!(antigas[0].tipo, TipoAtividade::Reacao);
    assert_eq!(antigas[0].emoji.as_deref(), Some("😂"));
    // O `nova` de outubro não é o `pendente` de hoje.
    assert!(!antigas[0].pendente);
    assert_eq!(antigas[1].tipo, TipoAtividade::ChamadaPerdida);
    assert_eq!(antigas[1].chamada_tipo, Some(TipoChamada::Video));

    let atuais: Vec<_> = ler::<Vec<AtividadeDto>>("atividades-pendentes.json")
        .into_iter()
        .map(AtividadeDto::para_modelo)
        .collect();
    assert_eq!(atuais[0].tipo, TipoAtividade::Confirmacao);
    assert!(atuais[0].pendente);
    assert_eq!(atuais[0].conversa_tipo, Some(TipoConversa::Grupo));
    assert_eq!(atuais[1].tipo, TipoAtividade::Desconhecido);
    assert_eq!(atuais[1].autor_id, None);

    assert_eq!(ler::<QuantidadeDto>("atividades-novas.json").quantidade, 3);
}

#[test]
fn enquete() {
    let enquete = ler::<EnqueteDto>("enquete.json").para_modelo();
    assert_eq!(enquete.opcoes.len(), 2);
    assert_eq!(enquete.meus_votos, [1]);
    assert_eq!(enquete.total_votantes, 1);
    let prazo = datetime!(2026-10-09 18:00 UTC);
    assert_eq!(enquete.encerra_em, Some(prazo));
    assert_eq!(enquete.encerrada_em, None);
    assert!(enquete.pode_encerrar && enquete.pode_alterar_prazo);
    assert!(!enquete.fechada(prazo - Duration::seconds(1)));
    assert!(enquete.fechada(prazo));

    // Sem os campos (servidor antigo): aberta e sem permissões.
    let antiga = de_texto::<EnqueteDto>(r#"{"id":1,"conversa_id":2,"pergunta":"?"}"#).para_modelo();
    assert!(!antiga.fechada(prazo));
    assert!(!antiga.pode_encerrar);
}

#[test]
fn prazo_da_enquete_vai_sempre_com_null_para_tirar() {
    let tirar = PrazoEnqueteRequisicao {
        enquete_id: 42,
        encerra_em: None,
    };
    assert_eq!(json(&tirar), r#"{"enquete_id":42,"encerra_em":null}"#);
    let definir = PrazoEnqueteRequisicao {
        enquete_id: 42,
        encerra_em: Some("2026-10-09T18:00:00Z".into()),
    };
    assert_eq!(
        json(&definir),
        r#"{"enquete_id":42,"encerra_em":"2026-10-09T18:00:00Z"}"#
    );
}

#[test]
fn anexo_novo_e_anexo_existente_com_id_em_texto() {
    let novo: IncluirAnexoResposta = ler("anexo-put-novo.json");
    assert!(!novo.existe);
    assert_eq!((novo.id, novo.upload_status), (5, Some(0)));
    let existente: IncluirAnexoResposta = ler("anexo-put-existente.json");
    assert!(existente.existe);
    assert_eq!((existente.id, existente.upload_status), (5, None));
    assert!(!format!("{existente:?}").contains("ASSINATURA"));

    let existe: AnexoExisteDto = ler("anexo-existe.json");
    assert_eq!((existe.id, existe.tipo), (Some(5), Some(3)));
    let url: UrlAnexoDto = ler("anexo-url.json");
    assert!(url.url.como_texto().ends_with("ASSINATURA"));
    let anexos: Vec<AnexoItemDto> = ler("anexos.json");
    assert_eq!(anexos[0].nome.as_deref(), Some("relatório.pdf"));
    assert_eq!((anexos[0].tamanho, anexos[0].url.is_none()), (2048, true));
    let transcricao: TranscricaoDto = ler("transcricao.json");
    assert_eq!((transcricao.status, transcricao.texto.as_str()), (2, "bom dia a todos"));
}

#[test]
fn sip_vazio_do_dono_e_com_o_turn_do_pabx() {
    assert_eq!(ler::<SipDto>("sip-vazio.json"), SipDto::default());
    let sip: SipDto = ler("sip.json");
    assert_eq!(sip.sip_password.as_ref().map(|s| s.valor()), Some("senha-de-teste"));
    assert!(!format!("{sip:?}").contains("senha-de-teste"));

    let pabx: SipDto = ler("sip-pabx.json");
    assert_eq!(pabx.turn_server.as_deref(), Some("turns:pbx.test:443"));
    assert_eq!(pabx.turn_user.as_deref(), Some("webrtc"));
    assert!(pabx.turn_password.is_some());
    assert_eq!(pabx.auth_user, None);
}

#[test]
fn sip_do_usuario_na_visao_do_administrador_sem_as_senhas() {
    // TODO 8.19: `{}` sem ramal; com ramal, só `tem_senha`/`tem_senha_turn` (S40).
    let vazio: SipUsuarioDto = ler("sip-usuario-vazio.json");
    assert_eq!(vazio, SipUsuarioDto::default());
    assert!(!vazio.tem_ramal());
    let ramal: SipUsuarioDto = ler("sip-usuario.json");
    assert!(ramal.tem_ramal());
    assert_eq!(
        (ramal.usuario_id, ramal.sip_user.as_deref(), ramal.domain.as_deref()),
        (Some(8), Some("1001"), Some("pbx.test"))
    );
    assert_eq!(ramal.ws_server.as_deref(), Some("wss://pbx.test:8089/ws"));
    assert_eq!(
        (ramal.turn_server.as_deref(), ramal.turn_user.as_deref()),
        (Some("turns:pbx.test:443"), Some("webrtc"))
    );
    assert!(ramal.ativo && ramal.tem_senha && ramal.tem_senha_turn);
    assert_eq!((ramal.auth_user, ramal.display_name), (None, None));
    // Uma senha que viesse por engano não é lida (o DTO não tem o campo).
    let com_senha: SipUsuarioDto = de_texto(r#"{"id":3,"sip_password":"vazou","tem_senha":true}"#);
    assert!(!format!("{com_senha:?}").contains("vazou"));
}

#[test]
fn usuario_novo_criado_pelo_administrador() {
    // TODO 8.18: `{id, nome, login, bot}`; o bot pode vir sem login.
    let pessoa: NovoUsuarioDto = ler("usuario-novo.json");
    assert_eq!(
        pessoa,
        NovoUsuarioDto {
            id: 41,
            nome: "Carla Dias".into(),
            login: Some("carla".into()),
            bot: false,
        }
    );
    let bot: NovoUsuarioDto = de_texto(r#"{"id":42,"nome":"Assistente","login":null,"bot":true}"#);
    assert_eq!((bot.login, bot.bot), (None, true));
}

#[test]
fn contatos_presenca_e_presentes() {
    let contatos: Vec<_> = ler::<Vec<ContatoDto>>("contatos-atuais.json")
        .into_iter()
        .map(ContatoDto::para_modelo)
        .collect();
    assert!(contatos[0].criado_em.is_some() && !contatos[0].bot);
    assert!(contatos[1].bot && contatos[1].criado_em.is_none());
    let antigos: Vec<ContatoDto> = ler("contatos.json");
    assert_eq!(antigos[1].telefone.as_deref(), Some("11 90000-0000"));
    assert!(!antigos[1].bot);

    let presenca: Vec<PresencaContatoDto> = ler("presenca.json");
    let estados: Vec<_> = presenca.iter().map(|p| p.estado.as_str()).collect();
    assert_eq!(estados, ["ativo", "ausente", "offline"]);
    assert_eq!(presenca[2].visto_em, None);
    let sem_estado: PresencaContatoDto = de_texto(r#"{"usuario_id":5,"estado":null}"#);
    assert_eq!(sem_estado.estado, "offline");

    assert_eq!(ler::<IdsDto>("contatos-online.json").0, [8, 9]);
    assert_eq!(ler::<IdsDto>("conversa-presentes.json").0, [7, 8]);
    assert_eq!(de_texto::<IdsDto>("null").0, Vec::<i64>::new());

    let dtos = ler::<Vec<MembroDto>>("membros.json");
    // Quem criou vem marcado; sem o campo (o servidor de antes), ninguém.
    assert_eq!(dtos.iter().map(|m| m.criador).collect::<Vec<_>>(), [true, false]);
    let membros: Vec<_> = dtos.into_iter().map(MembroDto::para_modelo).collect();
    assert_eq!((membros[0].vinculo_id, membros[0].usuario_id), (31, 7));
}

#[test]
fn permissoes_de_uso_parametros_e_recursos() {
    let atuais: PermissoesDto = ler("permissoes-uso.json");
    let uso: Vec<_> = atuais.permissoes.iter().map(|p| p.uso).collect();
    assert_eq!(uso, [true, true, false]);
    assert_eq!(atuais.usuarios[0].espaco, 1_048_576.5);
    assert!(atuais.usuarios[1].bot);
    assert_eq!((atuais.usuarios[1].criado_em, atuais.usuarios[1].espaco), (None, 0.0));

    let antigas: PermissoesDto = ler("permissoes.json");
    assert!(antigas.permissoes.iter().all(|p| !p.uso));
    assert!(
        antigas
            .usuarios
            .iter()
            .all(|u| u.criado_em.is_none() && u.espaco == 0.0)
    );
    assert_eq!(
        ler::<Vec<String>>("usuario-permissoes.json"),
        ["parametros", "permissoes"]
    );

    let parametros: ParametrosDto = ler("parametros-atuais.json");
    assert!(parametros.ia_token_configurado && !parametros.cadastro_aberto);
    assert!(!parametros.turn_forcar_relay);
    assert_eq!(parametros.ia_modelo_embeddings.as_deref(), Some("embeddings-de-teste"));
    let antigos: ParametrosDto = ler("parametros.json");
    assert!(antigos.cadastro_aberto, "sem o campo, o cadastro é aberto");
    assert_eq!(antigos.ia_url, None);

    let recursos: RecursosDto = ler("recursos.json");
    assert_eq!(
        (recursos.transcricao, recursos.ia, recursos.conhecimento),
        (true, false, true)
    );
    assert_eq!(de_texto::<RecursosDto>("{}"), RecursosDto::default());
}

#[test]
fn espaco_privacidade_pastas_e_resumo() {
    assert_eq!(ler::<EspacoDto>("espaco.json").bytes, 52_428_800.0);
    assert_eq!(de_texto::<EspacoDto>(r#"{"bytes":123456}"#).bytes, 123_456.0);

    let privacidade: PrivacidadeDto = ler("privacidade.json");
    assert_eq!(
        (
            privacidade.mostrar_visto_em,
            privacidade.mostrar_na_conversa,
            privacidade.aparecer_offline
        ),
        (false, true, false)
    );
    let padrao: PrivacidadeDto = de_texto("{}");
    assert_eq!(
        (
            padrao.mostrar_visto_em,
            padrao.mostrar_na_conversa,
            padrao.aparecer_offline
        ),
        (true, true, false)
    );

    let pastas: Vec<_> = ler::<Vec<PastaDto>>("pastas.json")
        .into_iter()
        .map(PastaDto::para_modelo)
        .collect();
    assert_eq!(pastas[0].cor, "#f59e0b");
    assert!(pastas[1].compartilhada && pastas[1].cor.is_empty());

    let sugestao = ler::<SugestoesPastasDto>("pastas-sugestao.json").para_modelo();
    assert_eq!(sugestao.status, StatusSugestoes::Concluido);
    assert_eq!(sugestao.sugestoes[0].pasta_id, 1);

    let dto: ResumoDto = ler("resumo.json");
    let resumo = dto.clone().para_modelo();
    assert_eq!(
        (resumo.periodo, resumo.status),
        (PeriodoResumo::Dias7, StatusResumo::Concluido)
    );
    assert_eq!(resumo.assuntos[0].pendencias, ["Fechar orçamento"]);
    assert_eq!(ResumoDto::do_modelo(&resumo), dto);
}

#[test]
fn nulos_nao_sao_enviados_a_nao_ser_o_nulo_de_proposito() {
    let dispositivo = AlterarDispositivoRequisicao {
        id: 12,
        ..Default::default()
    };
    assert_eq!(json(&dispositivo), r#"{"id":12}"#);

    let limpar_telefone = AlterarUsuarioRequisicao {
        id: 7,
        telefone: Campo::Nulo,
        ..Default::default()
    };
    assert_eq!(json(&limpar_telefone), r#"{"id":7,"telefone":null}"#);
    let privacidade = AlterarUsuarioRequisicao {
        id: 7,
        aparecer_offline: Some(true),
        ..Default::default()
    };
    assert_eq!(json(&privacidade), r#"{"id":7,"aparecer_offline":true}"#);
}

#[test]
fn imagem_ou_emoji_do_grupo_manda_os_dois_campos_um_deles_nulo() {
    let imagem = AlterarConversaRequisicao {
        id: 3,
        avatar_anexo_id: Campo::Valor(12),
        emoji: Campo::Nulo,
        ..Default::default()
    };
    assert_eq!(json(&imagem), r#"{"id":3,"avatar_anexo_id":12,"emoji":null}"#);
    // Renomear continua só com a descrição.
    let renomear = AlterarConversaRequisicao {
        id: 3,
        descricao: Some("Novo nome".into()),
        ..Default::default()
    };
    assert_eq!(json(&renomear), r#"{"id":3,"descricao":"Novo nome"}"#);
}

fn envio(conversa_id: i64) -> EnviarMensagemRequisicao {
    EnviarMensagemRequisicao {
        conversa_id,
        conteudos: vec![ConteudoEnvioDto {
            ordem: 1,
            tipo: 1,
            conteudo: Some("oi".into()),
        }],
        ..Default::default()
    }
}

const CONTEUDOS: &str = r#""conteudos":[{"ordem":1,"tipo":1,"conteudo":"oi"}]"#;

#[test]
fn envio_de_postagem_e_de_resposta_a_postagem_usam_os_nomes_do_contrato() {
    let com_titulo = EnviarMensagemRequisicao {
        postagem: Some(PostagemEnvioDto {
            titulo: Some("Aviso".into()),
        }),
        ..envio(42)
    };
    assert_eq!(
        json(&com_titulo),
        format!(r#"{{"conversa_id":42,{CONTEUDOS},"postagem":{{"titulo":"Aviso"}}}}"#)
    );
    // Sem título: o servidor aceita o objeto vazio.
    let sem_titulo = EnviarMensagemRequisicao {
        postagem: Some(PostagemEnvioDto::default()),
        ..envio(42)
    };
    assert_eq!(
        json(&sem_titulo),
        format!(r#"{{"conversa_id":42,{CONTEUDOS},"postagem":{{}}}}"#)
    );
    let resposta = EnviarMensagemRequisicao {
        postagem_id: Some(104),
        ..envio(42)
    };
    assert_eq!(
        json(&resposta),
        format!(r#"{{"conversa_id":42,{CONTEUDOS},"postagem_id":104}}"#)
    );
}

#[test]
fn confirmacao_de_leitura_no_envio_e_no_pedir_depois() {
    let todos = EnviarMensagemRequisicao {
        pede_confirmacao: Some(true),
        ..envio(42)
    };
    assert_eq!(
        json(&todos),
        format!(r#"{{"conversa_id":42,{CONTEUDOS},"pede_confirmacao":true}}"#)
    );
    let lista = EnviarMensagemRequisicao {
        pede_confirmacao: Some(true),
        confirmacao_usuarios: Some(vec![8, 9]),
        ..envio(42)
    };
    assert_eq!(
        json(&lista),
        format!(r#"{{"conversa_id":42,{CONTEUDOS},"pede_confirmacao":true,"confirmacao_usuarios":[8,9]}}"#)
    );
    // Sem a lista: todos os outros membros.
    let depois = PedirConfirmacaoRequisicao {
        mensagem_id: 5,
        usuarios: None,
    };
    assert_eq!(json(&depois), r#"{"mensagem_id":5}"#);
    let depois_com_lista = PedirConfirmacaoRequisicao {
        mensagem_id: 5,
        usuarios: Some(vec![8]),
    };
    assert_eq!(json(&depois_com_lista), r#"{"mensagem_id":5,"usuarios":[8]}"#);
}

#[test]
fn envio_de_mensagem_com_referencia_usa_os_nomes_do_contrato() {
    let corpo = EnviarMensagemRequisicao {
        mensagem_referencia: Some(ReferenciaEnvioDto {
            tipo: 1,
            origem_mensagem_id: 99,
        }),
        ..envio(42)
    };
    assert_eq!(
        json(&corpo),
        format!(r#"{{"conversa_id":42,{CONTEUDOS},"mensagem_referencia":{{"tipo":1,"origem_mensagem_id":99}}}}"#)
    );
}
