//! Inserir e ler cada entidade (FC-110, TODO 1.11), com o banco em memória: os casos do
//! `BancoTest.kt` do Kotlin e os das consultas que ele não cobre.

use std::sync::{Arc, Mutex};

use conversa_banco::*;
use conversa_modelo::UrlAssinada;
use time::macros::datetime;
use time::{Duration, OffsetDateTime};

const AGORA: OffsetDateTime = datetime!(2026-10-06 12:00:00.123 UTC);

fn banco() -> Banco {
    Banco::em_memoria().expect("banco em memória")
}

fn conversa(id: i64) -> ConversaEntidade {
    ConversaEntidade {
        id,
        tipo: 1,
        descricao: None,
        nome: Some("Bruno".into()),
        destinatario_id: Some(8),
        ultima_mensagem_id: 0,
        ultima_mensagem_em: Some(AGORA),
        ultima_mensagem_texto: Some("oi".into()),
        nao_lidas: 2,
        fixada_ordem: None,
        arquivada_em: None,
        avatar_url: None,
        emoji: None,
        chamada: false,
    }
}

fn mensagem_entidade(id: i64, conversa_id: i64, data: OffsetDateTime) -> MensagemEntidade {
    MensagemEntidade {
        id,
        conversa_id,
        remetente_id: 7,
        remetente: "Ana".into(),
        inserida: data,
        visivel_em: None,
        excluida_em: None,
        data_efetiva: data,
        referencia_json: None,
        recebida: true,
        visualizada: false,
        reproduzida: false,
        enviando: false,
        falhou: false,
        postagem_json: None,
        confirmacao_json: None,
        postagem_id: None,
        pastas: Vec::new(),
    }
}

fn mensagem(id: i64, conversa_id: i64, data: OffsetDateTime) -> MensagemCompleta {
    MensagemCompleta {
        mensagem: mensagem_entidade(id, conversa_id, data),
        conteudos: vec![ConteudoEntidade {
            mensagem_id: id,
            ordem: 1,
            id: Some(500 + id),
            tipo: 1,
            conteudo: format!("texto {id}"),
            ..Default::default()
        }],
        reacoes: vec![ReacaoEntidade {
            mensagem_id: id,
            emoji: "👍".into(),
            quantidade: 1,
            reagiu: true,
            usuarios_json: "[]".into(),
            ordem: 0,
        }],
    }
}

fn ids_das(mensagens: &[MensagemCompleta]) -> Vec<i64> {
    mensagens.iter().map(|m| m.mensagem.id).collect()
}

#[test]
fn conversas_substituir_remove_as_que_sairam() {
    let banco = banco();
    banco
        .substituir_conversas(&[conversa(1), conversa(2)])
        .expect("substituir");
    banco
        .substituir_conversas(&[conversa(2), conversa(3)])
        .expect("substituir");
    let ids: Vec<i64> = banco.conversas().expect("conversas").iter().map(|c| c.id).collect();
    assert_eq!(ids, [2, 3]);
    assert_eq!(banco.conversas().expect("conversas")[0].ultima_mensagem_em, Some(AGORA));
    banco.substituir_conversas(&[]).expect("substituir");
    assert!(banco.conversas().expect("conversas").is_empty());
}

#[test]
fn conversa_com_todos_os_campos_volta_igual() {
    let banco = banco();
    let completa = ConversaEntidade {
        id: 42,
        tipo: 2,
        descricao: Some("Família".into()),
        nome: None,
        destinatario_id: None,
        ultima_mensagem_id: 900,
        ultima_mensagem_em: Some(AGORA),
        ultima_mensagem_texto: Some("até já".into()),
        nao_lidas: 0,
        fixada_ordem: Some(1),
        arquivada_em: Some(AGORA + Duration::hours(1)),
        avatar_url: Some(UrlAssinada::new(
            "https://s/storage/avatar/42.jpg?X-Amz-Signature=ASSINATURA",
        )),
        emoji: Some("🏡".into()),
        chamada: true,
    };
    banco.salvar_conversas(std::slice::from_ref(&completa)).expect("salvar");
    assert_eq!(banco.conversa(42).expect("conversa"), Some(completa.clone()));
    assert_eq!(banco.conversa(43).expect("conversa"), None);

    // Salvar de novo atualiza (o `@Upsert`).
    let mudada = ConversaEntidade {
        nao_lidas: 5,
        emoji: None,
        ..completa
    };
    banco.salvar_conversas(std::slice::from_ref(&mudada)).expect("salvar");
    assert_eq!(banco.conversas().expect("conversas"), [mudada]);

    banco.remover_conversa(42).expect("remover");
    assert!(banco.conversas().expect("conversas").is_empty());
}

#[test]
fn fixadas_e_arquivar_desafixa() {
    let banco = banco();
    banco
        .salvar_conversas(&[conversa(1), conversa(2), conversa(3), conversa(4)])
        .expect("salvar");
    let ordem = |banco: &Banco| -> Vec<(i64, Option<i32>)> {
        banco
            .conversas()
            .expect("conversas")
            .iter()
            .map(|c| (c.id, c.fixada_ordem))
            .collect()
    };

    banco.aplicar_fixadas(&[3, 1, 2]).expect("fixar");
    assert_eq!(ordem(&banco), [(1, Some(2)), (2, Some(3)), (3, Some(1)), (4, None)]);

    // Arquivar a 1 a desfixa, e as outras sobem (contrato §11.7).
    banco.marcar_arquivada(1, Some(AGORA)).expect("arquivar");
    assert_eq!(ordem(&banco), [(1, None), (2, Some(2)), (3, Some(1)), (4, None)]);
    assert_eq!(
        banco.conversa(1).expect("conversa").and_then(|c| c.arquivada_em),
        Some(AGORA)
    );

    // Desarquivar não mexe nas fixadas.
    banco.marcar_arquivada(1, None).expect("desarquivar");
    assert_eq!(ordem(&banco), [(1, None), (2, Some(2)), (3, Some(1)), (4, None)]);
    assert_eq!(banco.conversa(1).expect("conversa").and_then(|c| c.arquivada_em), None);

    banco.aplicar_fixadas(&[]).expect("desafixar todas");
    assert!(ordem(&banco).iter().all(|(_, o)| o.is_none()));
}

#[test]
fn nao_lidas_nunca_abaixo_de_zero() {
    let banco = banco();
    banco.salvar_conversas(&[conversa(1)]).expect("salvar");
    banco.descontar_nao_lidas(1, 1).expect("descontar");
    assert_eq!(banco.conversa(1).expect("conversa").map(|c| c.nao_lidas), Some(1));
    banco.descontar_nao_lidas(1, 5).expect("descontar");
    assert_eq!(banco.conversa(1).expect("conversa").map(|c| c.nao_lidas), Some(0));
}

#[test]
fn mensagens_com_conteudos_e_reacoes_em_ordem_de_data() {
    let banco = banco();
    banco
        .salvar_completas(&[
            mensagem(2, 42, AGORA + Duration::seconds(10)),
            mensagem(1, 42, AGORA),
            mensagem(3, 43, AGORA),
        ])
        .expect("salvar");
    let lista = banco.mensagens_da_conversa(42).expect("mensagens");
    assert_eq!(ids_das(&lista), [1, 2]);
    assert_eq!(lista[0].conteudos[0].conteudo, "texto 1");
    assert_eq!(lista[0].reacoes[0].emoji, "👍");
    assert_eq!(banco.ultima_salva(42).expect("última"), Some(2));
    assert_eq!(banco.primeira_salva(42).expect("primeira"), Some(1));
    assert_eq!(banco.ultima_salva(99).expect("última"), None);
    assert_eq!(banco.primeira_salva(99).expect("primeira"), None);

    // Regravar troca os conteúdos por completo.
    let sem_filhos = MensagemCompleta {
        conteudos: vec![],
        reacoes: vec![],
        ..mensagem(1, 42, AGORA)
    };
    banco.salvar_completas(&[sem_filhos]).expect("salvar");
    let lida = banco.mensagem(1).expect("mensagem").expect("existe");
    assert!(lida.conteudos.is_empty() && lida.reacoes.is_empty());

    banco.atualizar_oculta(2, Some(AGORA)).expect("ocultar");
    assert_eq!(
        banco
            .mensagem(2)
            .expect("mensagem")
            .expect("existe")
            .mensagem
            .excluida_em,
        Some(AGORA)
    );
    banco.atualizar_oculta(2, None).expect("mostrar");
    assert_eq!(
        banco
            .mensagem(2)
            .expect("mensagem")
            .expect("existe")
            .mensagem
            .excluida_em,
        None
    );

    // Status agregado só vale para as minhas mensagens (contrato §10.5).
    let remetente = banco
        .mensagem(2)
        .expect("mensagem")
        .expect("existe")
        .mensagem
        .remetente_id;
    banco
        .atualizar_status_da_minha(2, remetente + 1, true, true, true)
        .expect("status");
    assert!(
        !banco
            .mensagem(2)
            .expect("mensagem")
            .expect("existe")
            .mensagem
            .visualizada
    );
    banco
        .atualizar_status_da_minha(2, remetente, true, true, false)
        .expect("status");
    let m = banco.mensagem(2).expect("mensagem").expect("existe").mensagem;
    assert!(m.recebida && m.visualizada && !m.reproduzida);

    // Remover leva os conteúdos e as reações junto (`ON DELETE CASCADE`).
    banco.remover_mensagem(2).expect("remover");
    assert_eq!(banco.mensagem(2).expect("mensagem"), None);
    assert!(banco.reacoes_de(2).expect("reações").is_empty());
    banco
        .salvar_completas(&[MensagemCompleta {
            conteudos: vec![],
            reacoes: vec![],
            ..mensagem(2, 42, AGORA)
        }])
        .expect("salvar");
    assert!(
        banco
            .mensagem(2)
            .expect("mensagem")
            .expect("existe")
            .conteudos
            .is_empty()
    );
}

#[test]
fn mensagem_com_todos_os_campos_e_filhos_em_ordem() {
    let banco = banco();
    let mut completa = mensagem(900, 42, AGORA);
    completa.mensagem = MensagemEntidade {
        visivel_em: Some(AGORA + Duration::minutes(5)),
        data_efetiva: AGORA + Duration::minutes(5),
        referencia_json: Some(r#"{"tipo":1,"mensagem_id":800}"#.into()),
        postagem_json: Some(r#"{"titulo":"Aviso"}"#.into()),
        confirmacao_json: Some(r#"{"lista":true}"#.into()),
        pastas: vec![1, 3],
        enviando: true,
        ..completa.mensagem
    };
    // Gravados fora de ordem: voltam pela `ordem`.
    completa.conteudos = vec![
        ConteudoEntidade {
            mensagem_id: 900,
            ordem: 2,
            id: Some(2),
            tipo: 5,
            conteudo: "audio-1".into(),
            nome: "gravação".into(),
            extensao: "m4a".into(),
            transcricao_status: 1,
            transcricao: "".into(),
            chat_chamada_id: None,
            duracao: Some(4.5),
            intensidade: Some(vec![0, 12, 80, 100, 35]),
        },
        ConteudoEntidade {
            mensagem_id: 900,
            ordem: 1,
            id: Some(1),
            tipo: 6,
            conteudo: "{}".into(),
            chat_chamada_id: Some(15),
            ..Default::default()
        },
    ];
    completa.reacoes = vec![
        ReacaoEntidade {
            mensagem_id: 900,
            emoji: "😂".into(),
            quantidade: 1,
            reagiu: false,
            usuarios_json: "[8]".into(),
            ordem: 1,
        },
        ReacaoEntidade {
            mensagem_id: 900,
            emoji: "👍".into(),
            quantidade: 2,
            reagiu: true,
            usuarios_json: "[7,8]".into(),
            ordem: 0,
        },
    ];
    banco.salvar_completas(std::slice::from_ref(&completa)).expect("salvar");

    let lida = banco.mensagem(900).expect("mensagem").expect("existe");
    assert_eq!(lida.mensagem, completa.mensagem);
    assert_eq!(lida.conteudos.iter().map(|c| c.ordem).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(lida.conteudos[1], completa.conteudos[0]);
    assert_eq!(lida.conteudos[0], completa.conteudos[1]);
    assert_eq!(
        lida.reacoes.iter().map(|r| r.emoji.as_str()).collect::<Vec<_>>(),
        ["👍", "😂"]
    );
    assert_eq!(banco.reacoes_de(900).expect("reações"), lida.reacoes);

    // A reação otimista troca só as reações.
    let nova = ReacaoEntidade {
        mensagem_id: 900,
        emoji: "❤️".into(),
        quantidade: 1,
        reagiu: true,
        usuarios_json: "[7]".into(),
        ordem: 0,
    };
    banco.trocar_reacoes(900, std::slice::from_ref(&nova)).expect("trocar");
    let lida = banco.mensagem(900).expect("mensagem").expect("existe");
    assert_eq!(lida.reacoes, [nova]);
    assert_eq!(lida.conteudos.len(), 2);
}

#[test]
fn respostas_de_postagem_ficam_fora_do_fluxo() {
    let banco = banco();
    let mut resposta = mensagem(-1, 42, AGORA);
    resposta.mensagem.postagem_id = Some(10);
    let mut outra = mensagem(-2, 42, AGORA);
    outra.mensagem.postagem_id = Some(10);
    let mut antes = mensagem(-3, 42, AGORA - Duration::seconds(1));
    antes.mensagem.postagem_id = Some(10);
    banco
        .salvar_completas(&[mensagem(10, 42, AGORA), resposta, outra, antes])
        .expect("salvar");

    assert_eq!(ids_das(&banco.mensagens_da_conversa(42).expect("fluxo")), [10]);
    // A ordem do Kotlin: `inserida`, e no empate o id maior antes.
    assert_eq!(ids_das(&banco.respostas_locais(42).expect("respostas")), [-3, -1, -2]);
}

#[test]
fn a_resposta_enviada_sai_da_fila_e_a_postagem_relida_entra() {
    let banco = banco();
    let mut postagem = mensagem(10, 42, AGORA);
    banco.salvar_completas(std::slice::from_ref(&postagem)).expect("salvar");
    let mut resposta = mensagem(0, 42, AGORA);
    resposta.mensagem.postagem_id = Some(10);
    let primeira = banco
        .por_na_fila(resposta.clone(), na_fila("{\"r\":1}"))
        .expect("na fila");
    let segunda = banco.por_na_fila(resposta, na_fila("{\"r\":2}")).expect("na fila");
    assert_eq!(
        ids_das(&banco.respostas_locais(42).expect("respostas")),
        [primeira, segunda]
    );

    // A postagem relida (o servidor mandou o resumo com a resposta) entra com a saída da otimista.
    postagem.mensagem.postagem_json = Some("{\"respostas\":1}".into());
    banco.trocar_a_resposta(primeira, Some(&postagem)).expect("trocar");
    assert_eq!(banco.mensagem(primeira).expect("mensagem"), None);
    assert_eq!(banco.envio_pendente(primeira).expect("fila"), None);
    assert_eq!(
        banco
            .mensagem(10)
            .expect("mensagem")
            .expect("existe")
            .mensagem
            .postagem_json
            .as_deref(),
        Some("{\"respostas\":1}")
    );
    assert_eq!(ids_das(&banco.respostas_locais(42).expect("respostas")), [segunda]);

    // Sem a postagem relida (a rede falhou), a otimista sai do mesmo jeito, e a postagem fica.
    banco.trocar_a_resposta(segunda, None).expect("trocar");
    assert!(banco.respostas_locais(42).expect("respostas").is_empty());
    assert!(banco.envios_pendentes().expect("fila").is_empty());
    assert_eq!(ids_das(&banco.mensagens_da_conversa(42).expect("fluxo")), [10]);
}

#[test]
fn transcricao_vale_para_todos_os_audios_com_o_anexo() {
    let banco = banco();
    let audio = |id: i64, tipo: i32| MensagemCompleta {
        conteudos: vec![ConteudoEntidade {
            mensagem_id: id,
            ordem: 1,
            tipo,
            conteudo: "anexo-7".into(),
            ..Default::default()
        }],
        reacoes: vec![],
        ..mensagem(id, 42, AGORA)
    };
    banco
        .salvar_completas(&[audio(1, 4), audio(2, 5), audio(3, 1)])
        .expect("salvar");
    banco
        .atualizar_transcricao("anexo-7", 2, "bom dia")
        .expect("transcrição");
    let transcricao = |id| {
        let c = &banco.mensagem(id).expect("mensagem").expect("existe").conteudos[0];
        (c.transcricao_status, c.transcricao.clone())
    };
    assert_eq!(transcricao(1), (2, "bom dia".into()));
    assert_eq!(transcricao(2), (2, "bom dia".into()));
    // Um texto igual ao identificador não é áudio: fica.
    assert_eq!(transcricao(3), (0, "".into()));

    banco.gravar_dados_audio(1, 1, 3.25, &[5, 50, 100]).expect("áudio");
    let c = &banco.mensagem(1).expect("mensagem").expect("existe").conteudos[0];
    assert_eq!((c.duracao, c.intensidade.clone()), (Some(3.25), Some(vec![5, 50, 100])));
}

#[test]
fn pastas_da_mensagem() {
    let banco = banco();
    let mut na_pasta = mensagem(1, 42, AGORA);
    na_pasta.mensagem.pastas = vec![3];
    banco
        .salvar_completas(&[na_pasta, mensagem(2, 42, AGORA), mensagem(3, 43, AGORA)])
        .expect("salvar");

    assert_eq!(
        banco.pastas_da_conversa(42).expect("pastas"),
        [PastasDaMensagem { id: 1, pastas: vec![3] }]
    );
    banco.atualizar_pastas(2, &[1, 3]).expect("pôr");
    assert_eq!(
        banco.pastas_das(&[1, 2, 3, 99]).expect("pastas"),
        [
            PastasDaMensagem { id: 1, pastas: vec![3] },
            PastasDaMensagem {
                id: 2,
                pastas: vec![1, 3]
            },
            PastasDaMensagem { id: 3, pastas: vec![] },
        ]
    );
    banco.atualizar_pastas(1, &[]).expect("tirar");
    assert_eq!(
        banco.pastas_da_conversa(42).expect("pastas"),
        [PastasDaMensagem {
            id: 2,
            pastas: vec![1, 3]
        }]
    );
}

#[test]
fn nao_lidas_de_outros_para_a_notificacao() {
    let banco = banco();
    let eu = 7;
    let de = |id: i64, remetente: i64, segundos: i64| {
        let mut m = mensagem(id, 42, AGORA + Duration::seconds(segundos));
        m.mensagem.remetente_id = remetente;
        m
    };
    let mut lida = de(4, 8, 4);
    lida.mensagem.visualizada = true;
    let mut oculta = de(5, 8, 5);
    oculta.mensagem.excluida_em = Some(AGORA);
    banco
        .salvar_completas(&[
            de(1, 8, 1),
            de(2, 8, 2),
            de(3, eu, 3),
            lida,
            oculta,
            de(6, 8, 6),
            de(-7, 8, 7),
        ])
        .expect("salvar");

    assert_eq!(
        ids_das(&banco.nao_lidas_de_outros(42, eu, 10).expect("não lidas")),
        [6, 2, 1]
    );
    assert_eq!(
        ids_das(&banco.nao_lidas_de_outros(42, eu, 2).expect("não lidas")),
        [6, 2]
    );
    assert_eq!(
        banco.nao_lidas_de_outros(42, eu, 10).expect("não lidas")[0].conteudos[0].conteudo,
        "texto 6"
    );
}

/// A ordem do chat e a referência da paginação (TODO 3.3; W `utils/ordemMensagens.ts`): pela data
/// efetiva e, no empate, pelo id; as otimistas no fim e nunca como referência; a resposta de
/// postagem fora do fluxo. A referência é a primeira (ou a última) **na ordem**, não o menor (ou o
/// maior) id: o servidor pagina pela posição dela.
#[test]
fn a_ordem_do_chat_e_a_referencia_da_paginacao() {
    let banco = banco();
    let mut agendada = mensagem(9, 42, AGORA + Duration::hours(1));
    agendada.mensagem.visivel_em = Some(AGORA + Duration::hours(1));
    let mut otimista_antiga = mensagem(-3, 42, AGORA - Duration::days(1));
    otimista_antiga.mensagem.falhou = true;
    let mut resposta = mensagem(12, 42, AGORA - Duration::days(2));
    resposta.mensagem.postagem_id = Some(10);
    banco
        .salvar_completas(&[
            mensagem(11, 42, AGORA),
            mensagem(10, 42, AGORA),
            agendada,
            mensagem(13, 42, AGORA - Duration::minutes(5)),
            otimista_antiga,
            resposta,
        ])
        .expect("salvar");

    assert_eq!(
        ids_das(&banco.mensagens_da_conversa(42).expect("mensagens")),
        [13, 10, 11, 9, -3]
    );
    assert_eq!(
        banco.primeira_salva(42).expect("primeira"),
        Some(13),
        "a primeira na ordem"
    );
    assert_eq!(
        banco.ultima_salva(42).expect("última"),
        Some(9),
        "a agendada vem depois na ordem"
    );
}

#[test]
fn marcas_otimistas() {
    let banco = banco();
    assert_eq!(banco.menor_id().expect("menor"), None);
    let mut otimista = mensagem(-4, 42, AGORA);
    otimista.mensagem.enviando = true;
    banco
        .salvar_completas(&[mensagem(10, 42, AGORA), otimista])
        .expect("salvar");
    assert_eq!(banco.menor_id().expect("menor"), Some(-4));
    // A otimista não conta como salva do servidor.
    assert_eq!(banco.primeira_salva(42).expect("primeira"), Some(10));

    banco.marcar_envio(-4, false, true).expect("falhou");
    let m = banco.mensagem(-4).expect("mensagem").expect("existe").mensagem;
    assert!(!m.enviando && m.falhou);

    banco.marcar_lida_por_mim(10).expect("li");
    banco.marcar_reproduzida_por_mim(10).expect("ouvi");
    let m = banco.mensagem(10).expect("mensagem").expect("existe").mensagem;
    assert!(m.recebida && m.visualizada && m.reproduzida);
}

#[test]
fn as_vistas_descem_as_nao_lidas_so_pelas_que_eram_nao_vistas() {
    let banco = banco();
    banco.salvar_conversas(&[conversa(42)]).expect("salvar");
    let mut ja_vista = mensagem(3, 42, AGORA);
    ja_vista.mensagem.visualizada = true;
    banco
        .salvar_completas(&[
            mensagem(1, 42, AGORA),
            mensagem(2, 42, AGORA),
            ja_vista,
            mensagem(9, 43, AGORA),
        ])
        .expect("salvar");
    let mudancas: Arc<Mutex<Vec<Vec<Tabela>>>> = Arc::default();
    {
        let mudancas = Arc::clone(&mudancas);
        banco.ao_mudar(move |tabelas| mudancas.lock().expect("avisos").push(tabelas.to_vec()));
    }

    // A 3 já estava vista e a 9 é de outra conversa: só a 1 e a 2 descontam, de uma vez.
    assert_eq!(banco.marcar_vistas_por_mim(42, &[1, 2, 3, 9]).expect("marcar"), 2);
    assert_eq!(banco.conversa(42).expect("conversa").map(|c| c.nao_lidas), Some(0));
    for id in [1, 2] {
        let m = banco.mensagem(id).expect("mensagem").expect("existe").mensagem;
        assert!(m.recebida && m.visualizada, "a {id} vista");
    }
    assert!(
        !banco
            .mensagem(9)
            .expect("mensagem")
            .expect("existe")
            .mensagem
            .visualizada
    );
    assert_eq!(
        *mudancas.lock().expect("avisos"),
        [vec![Tabela::Mensagem, Tabela::Conversa]],
        "um aviso só"
    );

    // De novo: nada a descontar.
    banco.salvar_conversas(&[conversa(42)]).expect("salvar");
    assert_eq!(banco.marcar_vistas_por_mim(42, &[1, 2]).expect("marcar"), 0);
    assert_eq!(banco.conversa(42).expect("conversa").map(|c| c.nao_lidas), Some(2));
}

/// A linha da fila de uma otimista (o id vem do `por_na_fila`).
fn na_fila(payload: &str) -> EnvioPendenteEntidade {
    EnvioPendenteEntidade {
        id_fila: 0,
        conversa_id: 42,
        mensagem_id_local: 0,
        payload_json: payload.into(),
        tentativas: 0,
        criado_em: AGORA,
    }
}

#[test]
fn a_fila_poe_a_otimista_com_a_linha_e_troca_pela_real_de_uma_vez() {
    let banco = banco();
    let mudancas: Arc<Mutex<Vec<Vec<Tabela>>>> = Arc::default();
    {
        let mudancas = Arc::clone(&mudancas);
        banco.ao_mudar(move |tabelas| mudancas.lock().expect("avisos").push(tabelas.to_vec()));
    }
    banco.salvar_completas(&[mensagem(10, 42, AGORA)]).expect("salvar");

    // A primeira otimista é a -1 (o menor id é positivo), com os filhos e a linha no mesmo id.
    let mut otimista = mensagem(0, 42, AGORA);
    otimista.mensagem.enviando = true;
    let primeira = banco
        .por_na_fila(otimista.clone(), na_fila("{\"a\":1}"))
        .expect("na fila");
    assert_eq!(primeira, -1);
    let gravada = banco.mensagem(-1).expect("mensagem").expect("existe");
    assert!(gravada.mensagem.enviando);
    assert_eq!(gravada.conteudos[0].mensagem_id, -1);
    assert_eq!(gravada.reacoes[0].mensagem_id, -1);
    let linha = banco.envio_pendente(-1).expect("fila").expect("existe");
    assert_eq!(linha.payload_json, "{\"a\":1}");
    // A segunda fica abaixo da primeira; a gravação avisa as duas tabelas de uma vez.
    let segunda = banco.por_na_fila(otimista, na_fila("{\"a\":2}")).expect("na fila");
    assert_eq!(segunda, -2);
    assert_eq!(
        mudancas.lock().expect("avisos").last(),
        Some(&vec![Tabela::Mensagem, Tabela::EnvioPendente])
    );
    assert_eq!(ids_das(&banco.mensagens_da_conversa(42).expect("chat")), [10, -1, -2]);

    // A linha repetida desfaz a otimista junto: as duas ou nenhuma.
    let repetida = EnvioPendenteEntidade {
        id_fila: linha.id_fila,
        ..na_fila("{}")
    };
    banco
        .por_na_fila(mensagem(0, 42, AGORA), repetida)
        .expect_err("a mesma linha da fila");
    assert_eq!(banco.menor_id().expect("menor"), Some(-2));

    // A troca: a -1 sai com a linha dela, e a 11 entra; a -2 continua na fila.
    banco.trocar_pela_real(-1, &mensagem(11, 42, AGORA)).expect("trocar");
    assert_eq!(ids_das(&banco.mensagens_da_conversa(42).expect("chat")), [10, 11, -2]);
    assert_eq!(banco.envio_pendente(-1).expect("fila"), None);
    assert_eq!(banco.envios_pendentes().expect("fila").len(), 1);

    // Falhou, reenviar volta a sair do zero; apagar tira a otimista e a linha.
    banco.marcar_envio(-2, false, true).expect("falhou");
    banco.contar_tentativa(-2).expect("tentativa");
    banco.reenviar(-2).expect("reenviar");
    let m = banco.mensagem(-2).expect("mensagem").expect("existe").mensagem;
    assert!(m.enviando && !m.falhou);
    assert_eq!(banco.envio_pendente(-2).expect("fila").expect("existe").tentativas, 0);
    banco.descartar_envio(-2).expect("apagar");
    assert_eq!(banco.mensagem(-2).expect("mensagem"), None);
    assert!(banco.envios_pendentes().expect("fila").is_empty());
}

#[test]
fn contatos_atividades_historico_fila_e_estado() {
    let banco = banco();
    let contato = |id: i64, nome: &str| ContatoEntidade {
        id,
        nome: nome.into(),
        login: nome.to_lowercase(),
        email: None,
        telefone: None,
        avatar_url: None,
        bot: false,
        criado_em: None,
    };
    banco
        .substituir_contatos(&[contato(8, "bruno"), contato(9, "Ana")])
        .expect("contatos");
    let nomes: Vec<String> = banco
        .contatos()
        .expect("contatos")
        .into_iter()
        .map(|c| c.nome)
        .collect();
    assert_eq!(nomes, ["Ana", "bruno"]);
    let bot = ContatoEntidade {
        email: Some("ia@x".into()),
        telefone: Some("+55 11 90000-0000".into()),
        avatar_url: Some(UrlAssinada::new("https://s/a.png?X-Amz-Signature=ASSINATURA")),
        bot: true,
        criado_em: Some(AGORA),
        ..contato(10, "IA")
    };
    banco.substituir_contatos(std::slice::from_ref(&bot)).expect("contatos");
    assert_eq!(banco.contatos().expect("contatos"), [bot]);

    let atividade = AtividadeEntidade {
        id: 33,
        tipo: 1,
        criado_em: Some(AGORA),
        pendente: true,
        autor_id: Some(8),
        autor_nome: Some("Bruno".into()),
        autor_avatar_url: None,
        conversa_id: Some(42),
        conversa_tipo: Some(1),
        conversa_descricao: None,
        mensagem_id: Some(101),
        conteudo_tipo: Some(1),
        texto: Some("oi".into()),
        chamada_id: None,
        chamada_tipo: None,
        emoji: Some("😂".into()),
    };
    banco
        .salvar_atividades(&[
            atividade.clone(),
            AtividadeEntidade {
                id: 34,
                ..atividade.clone()
            },
        ])
        .expect("atividades");
    assert_eq!(
        banco
            .atividades()
            .expect("atividades")
            .iter()
            .map(|a| a.id)
            .collect::<Vec<_>>(),
        [34, 33]
    );
    assert_eq!(banco.quantas_atividades().expect("quantas"), 2);
    banco.concluir_atividade(33).expect("concluir");
    assert!(!banco.atividades().expect("atividades")[1].pendente);
    banco
        .trocar_atividades(std::slice::from_ref(&atividade))
        .expect("trocar");
    assert_eq!(banco.atividades().expect("atividades"), [atividade]);

    let chamada = ChamadaHistoricoEntidade {
        id: 10,
        tipo: 1,
        status: 4,
        criado_em: Some(AGORA),
        criado_por: Some(7),
        conversa_id: Some(42),
        iniciada: Some(AGORA),
        finalizada: Some(AGORA + Duration::seconds(125)),
        duracao_segundos: Some(125),
        participantes_json: "[]".into(),
    };
    let sem_data = ChamadaHistoricoEntidade {
        id: 9,
        criado_em: None,
        ..chamada.clone()
    };
    let antiga = ChamadaHistoricoEntidade {
        id: 11,
        criado_em: Some(AGORA - Duration::days(1)),
        ..chamada.clone()
    };
    banco
        .salvar_historico_de_chamadas(&[sem_data, chamada.clone(), antiga])
        .expect("histórico");
    let historico = banco.historico_de_chamadas().expect("histórico");
    assert_eq!(historico.iter().map(|h| h.id).collect::<Vec<_>>(), [10, 11, 9]);
    assert_eq!(historico[0], chamada);

    let envio = EnvioPendenteEntidade {
        id_fila: 0,
        conversa_id: 42,
        mensagem_id_local: -1,
        payload_json: "{}".into(),
        tentativas: 0,
        criado_em: AGORA,
    };
    let id_fila = banco.inserir_envio(&envio).expect("fila");
    banco
        .inserir_envio(&EnvioPendenteEntidade {
            mensagem_id_local: -2,
            ..envio.clone()
        })
        .expect("fila");
    banco.contar_tentativa(-1).expect("tentativa");
    banco.atualizar_payload(-1, r#"{"conteudos":[]}"#).expect("payload");
    let primeiro = banco.envio_pendente(-1).expect("envio").expect("existe");
    assert_eq!(
        primeiro,
        EnvioPendenteEntidade {
            id_fila,
            tentativas: 1,
            payload_json: r#"{"conteudos":[]}"#.into(),
            ..envio.clone()
        }
    );
    banco.zerar_tentativas(-1).expect("zerar");
    let fila = banco.envios_pendentes().expect("fila");
    assert_eq!(
        fila.iter()
            .map(|e| (e.mensagem_id_local, e.tentativas))
            .collect::<Vec<_>>(),
        [(-1, 0), (-2, 0)]
    );
    banco.remover_envio(-1).expect("remover");
    banco.remover_envio(-2).expect("remover");
    assert!(banco.envios_pendentes().expect("fila").is_empty());
    assert_eq!(banco.envio_pendente(-1).expect("envio"), None);

    banco
        .gravar_estado(CURSOR_MENSAGENS, "2026-10-06T12:00:00.123Z")
        .expect("cursor");
    assert_eq!(
        banco.ler_estado(CURSOR_MENSAGENS).expect("cursor").as_deref(),
        Some("2026-10-06T12:00:00.123Z")
    );
    banco
        .gravar_estado(CURSOR_MENSAGENS, "2026-10-06T12:00:01.000Z")
        .expect("cursor");
    assert_eq!(
        banco.ler_estado(CURSOR_MENSAGENS).expect("cursor").as_deref(),
        Some("2026-10-06T12:00:01.000Z")
    );
    assert_eq!(banco.ler_estado("outro").expect("estado"), None);
}

#[test]
fn a_fila_nao_aceita_a_mesma_mensagem_duas_vezes() {
    let banco = banco();
    let envio = EnvioPendenteEntidade {
        id_fila: 0,
        conversa_id: 42,
        mensagem_id_local: -1,
        payload_json: "{}".into(),
        tentativas: 0,
        criado_em: AGORA,
    };
    banco.inserir_envio(&envio).expect("fila");
    let erro = banco.inserir_envio(&envio).expect_err("repetida");
    assert!(matches!(erro, ErroBanco::Sqlite(_)), "{erro:?}");
    // O texto do erro diz a restrição, não o conteúdo.
    assert!(!erro.to_string().contains("{}"), "{erro}");
    assert_eq!(banco.envios_pendentes().expect("fila").len(), 1);
}

#[test]
fn rascunho_e_resumo() {
    let banco = banco();
    let rascunho = RascunhoEntidade {
        usuario_id: 7,
        conversa_id: 42,
        texto: "olá @[Ana](7)".into(),
        anexos_json: "[]".into(),
        referencia_tipo: Some(1),
        referencia_mensagem_id: Some(900),
        atualizado_em: AGORA,
    };
    banco.salvar_rascunho(&rascunho).expect("rascunho");
    banco
        .salvar_rascunho(&RascunhoEntidade {
            conversa_id: 43,
            referencia_tipo: None,
            referencia_mensagem_id: None,
            ..rascunho.clone()
        })
        .expect("rascunho");
    // Por conta (a chave do web, `usuarioId:conversaId`): a mesma conversa em outra conta é outro.
    let de_outra_conta = RascunhoEntidade {
        usuario_id: 8,
        texto: "de outra conta".into(),
        ..rascunho.clone()
    };
    banco.salvar_rascunho(&de_outra_conta).expect("rascunho");
    assert_eq!(banco.rascunho(7, 42).expect("rascunho"), Some(rascunho.clone()));
    assert_eq!(banco.rascunho(8, 42).expect("rascunho"), Some(de_outra_conta));
    assert_eq!(banco.rascunho(9, 42).expect("rascunho"), None);
    assert_eq!(banco.rascunhos(7).expect("rascunhos").len(), 2);
    banco.apagar_rascunho(7, 42).expect("apagar");
    assert_eq!(banco.rascunho(7, 42).expect("rascunho"), None);
    assert!(
        banco.rascunho(8, 42).expect("rascunho").is_some(),
        "o da outra conta fica"
    );
    assert_eq!(
        banco
            .rascunhos(7)
            .expect("rascunhos")
            .iter()
            .map(|r| r.conversa_id)
            .collect::<Vec<_>>(),
        [43]
    );

    let resumo = ResumoEntidade {
        usuario_id: 7,
        conversa_id: 42,
        json: r#"{"status":"concluido"}"#.into(),
        gerado_em: AGORA,
    };
    banco.salvar_resumo(&resumo).expect("resumo");
    assert_eq!(banco.resumo(7, 42).expect("resumo"), Some(resumo.clone()));
    // Por usuário: o de outra conta não aparece.
    assert_eq!(banco.resumo(8, 42).expect("resumo"), None);
    let novo = ResumoEntidade {
        json: "{}".into(),
        gerado_em: AGORA + Duration::hours(1),
        ..resumo
    };
    banco.salvar_resumo(&novo).expect("resumo");
    assert_eq!(banco.resumo(7, 42).expect("resumo"), Some(novo));
}

#[test]
fn as_datas_vao_em_milissegundos() {
    let banco = banco();
    let com_nanos = datetime!(2026-10-06 12:00:00.123456789 UTC);
    banco
        .salvar_rascunho(&RascunhoEntidade {
            usuario_id: 7,
            conversa_id: 1,
            texto: String::new(),
            anexos_json: "[]".into(),
            referencia_tipo: None,
            referencia_mensagem_id: None,
            atualizado_em: com_nanos,
        })
        .expect("rascunho");
    assert_eq!(
        banco.rascunho(7, 1).expect("rascunho").map(|r| r.atualizado_em),
        Some(AGORA)
    );
}

#[test]
fn o_aviso_diz_o_que_mudou() {
    let banco = banco();
    let vistos: Arc<Mutex<Vec<Vec<Tabela>>>> = Arc::default();
    let anotar = Arc::clone(&vistos);
    banco.ao_mudar(move |tabelas| anotar.lock().expect("vistos").push(tabelas.to_vec()));

    banco.salvar_conversas(&[conversa(1)]).expect("salvar");
    banco.conversas().expect("ler não avisa");
    banco.salvar_completas(&[mensagem(1, 1, AGORA)]).expect("salvar");
    banco.salvar_completas(&[]).expect("nada para salvar não avisa");
    banco.gravar_estado("x", "y").expect("estado");
    banco.marcar_arquivada(1, Some(AGORA)).expect("arquivar");
    let envio = EnvioPendenteEntidade {
        id_fila: 0,
        conversa_id: 1,
        mensagem_id_local: -1,
        payload_json: "{}".into(),
        tentativas: 0,
        criado_em: AGORA,
    };
    banco.inserir_envio(&envio).expect("fila");
    // Escrita que falha não avisa.
    banco.inserir_envio(&envio).expect_err("repetida");

    assert_eq!(
        *vistos.lock().expect("vistos"),
        [
            vec![Tabela::Conversa],
            vec![Tabela::Mensagem],
            vec![Tabela::SyncEstado],
            vec![Tabela::Conversa],
            vec![Tabela::EnvioPendente]
        ]
    );
}

#[test]
fn o_aviso_pode_consultar_o_banco() {
    let banco = Arc::new(banco());
    let lidas = Arc::new(Mutex::new(Vec::new()));
    let (b, l) = (Arc::downgrade(&banco), Arc::clone(&lidas));
    banco.ao_mudar(move |_| {
        if let Some(banco) = b.upgrade() {
            l.lock()
                .expect("lidas")
                .push(banco.conversas().expect("conversas").len());
        }
    });
    banco.salvar_conversas(&[conversa(1), conversa(2)]).expect("salvar");
    assert_eq!(*lidas.lock().expect("lidas"), [2]);
}

#[test]
fn apagar_tudo_esvazia_e_avisa() {
    let banco = banco();
    banco.salvar_conversas(&[conversa(1)]).expect("conversa");
    banco.salvar_completas(&[mensagem(1, 1, AGORA)]).expect("mensagem");
    banco.gravar_estado(CURSOR_MENSAGENS, "x").expect("cursor");
    let vistos: Arc<Mutex<Vec<Vec<Tabela>>>> = Arc::default();
    let anotar = Arc::clone(&vistos);
    banco.ao_mudar(move |tabelas| anotar.lock().expect("vistos").push(tabelas.to_vec()));

    banco.apagar_tudo().expect("apagar");
    assert!(banco.conversas().expect("conversas").is_empty());
    assert_eq!(banco.mensagem(1).expect("mensagem"), None);
    assert_eq!(banco.ler_estado(CURSOR_MENSAGENS).expect("cursor"), None);
    assert_eq!(*vistos.lock().expect("vistos"), [Tabela::TODAS.to_vec()]);
}

/// A geração dos dados da conta (achado no fecho da Etapa 2, registro `2026-11-13-14`): a resposta
/// pedida antes do "Sair da conta" não grava depois dele.
#[test]
fn a_gravacao_de_uma_geracao_anterior_ao_apagar_tudo_nao_entra() {
    let banco = banco();
    let antes = banco.geracao();
    let gravou = banco
        .na_geracao(antes, |b| b.salvar_conversas(&[conversa(1)]))
        .expect("grava");
    assert_eq!(gravou, Some(()), "na geração de agora, grava");

    banco.apagar_tudo().expect("apagar");
    let depois = banco.geracao();
    assert_ne!(depois, antes, "o apagar passa à geração seguinte");
    let gravou = banco
        .na_geracao(antes, |b| b.salvar_conversas(&[conversa(2)]))
        .expect("não falha");
    assert_eq!(gravou, None, "a da conta que saiu não grava");
    assert!(banco.conversas().expect("lê").is_empty());

    // A conta seguinte grava na geração dela.
    banco
        .na_geracao(depois, |b| b.salvar_conversas(&[conversa(3)]))
        .expect("grava")
        .expect("na geração de agora");
    assert_eq!(banco.conversas().expect("lê").len(), 1);
}

/// O `apagar_tudo` que chega durante uma gravação conferida espera ela acabar e apaga depois: a
/// gravação nunca fica depois do apagar.
#[test]
fn o_apagar_tudo_espera_a_gravacao_conferida_e_apaga_depois() {
    let banco = Arc::new(banco());
    let geracao = banco.geracao();
    let (comecou, gravando) = std::sync::mpsc::channel();
    let gravacao = std::thread::spawn({
        let banco = Arc::clone(&banco);
        move || {
            banco.na_geracao(geracao, |b| {
                comecou.send(()).expect("avisa");
                // O apagar chega agora, no meio da gravação.
                std::thread::sleep(std::time::Duration::from_millis(300));
                b.salvar_conversas(&[conversa(1)])
            })
        }
    });
    gravando.recv().expect("a gravação começou");
    banco.apagar_tudo().expect("apagar");
    let gravou = gravacao.join().expect("a gravação terminou").expect("grava");
    assert_eq!(gravou, Some(()), "conferida antes do apagar, gravou");
    assert!(banco.conversas().expect("lê").is_empty(), "e o apagar veio depois");
}

#[test]
fn o_arquivo_reaberto_continua_com_os_dados() {
    let pasta = tempfile::tempdir().expect("pasta");
    // A pasta do banco ainda não existe: é criada.
    let caminho = pasta.path().join("Conversa").join("conversa.db");
    {
        let banco = Banco::abrir(&caminho).expect("abrir");
        assert_eq!(banco.versao().expect("versão"), esquema::VERSAO);
        banco.salvar_completas(&[mensagem(1, 42, AGORA)]).expect("salvar");
    }
    let banco = Banco::abrir(&caminho).expect("reabrir");
    assert_eq!(banco.versao().expect("versão"), esquema::VERSAO);
    assert_eq!(banco.mensagem(1).expect("mensagem"), Some(mensagem(1, 42, AGORA)));

    // Depois de apagar tudo, o texto da mensagem não fica no arquivo (nem no WAL).
    banco.apagar_tudo().expect("apagar");
    drop(banco);
    for arquivo in std::fs::read_dir(caminho.parent().expect("pasta")).expect("pasta") {
        let bytes = std::fs::read(arquivo.expect("arquivo").path()).expect("ler");
        assert!(!bytes.windows(7).any(|w| w == b"texto 1"), "o texto ficou no arquivo");
    }
}

#[cfg(windows)]
#[test]
fn o_caminho_padrao_e_o_localappdata() {
    let local = std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA");
    let esperado = std::path::PathBuf::from(local).join("Conversa").join("conversa.db");
    assert_eq!(caminho_padrao(), Some(esperado));
}

#[test]
fn o_banco_vai_entre_threads() {
    fn exige<T: Send + Sync>() {}
    exige::<Banco>();
    let banco = Arc::new(banco());
    let tarefas: Vec<_> = (1..=4)
        .map(|id| {
            let banco = Arc::clone(&banco);
            std::thread::spawn(move || banco.salvar_conversas(&[conversa(id)]).expect("salvar"))
        })
        .collect();
    for tarefa in tarefas {
        tarefa.join().expect("thread");
    }
    assert_eq!(banco.conversas().expect("conversas").len(), 4);
}
