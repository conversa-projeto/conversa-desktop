//! O registro do gerenciador de chamadas (TODO 6.2): cada mudança do estado vai ao registro como
//! um resumo, com os ids, as fases e a mídia, **sem** os nomes das pessoas. Num binário só dele,
//! começando pela captura (o aviso do `RegistroCapturado`).

mod comum;

use comum::*;
use conversa_modelo::chamada::StatusChamada;
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente};
use conversa_modelo::chamada::TipoChamada;
use conversa_testes::RegistroCapturado;

#[tokio::test(start_paused = true)]
async fn cada_mudanca_vai_ao_registro_como_resumo_sem_os_nomes() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let c = Cena::montar();
    let mut bruno = p(OUTRO, Entrou);
    bruno.nome = "Bruno Lima".into();
    let mut ana = p(EU, Pendente);
    ana.nome = "Ana Souza".into();
    c.remoto.definir_dados(chamada(
        RECEBIDA,
        TipoChamada::Audio,
        vec![bruno, ana],
        StatusChamada::Pendente,
        OUTRO,
    ));

    c.recebida(RECEBIDA, OUTRO).await;
    c.g.atender(false);
    rodar().await;
    c.finalizada(RECEBIDA).await;

    let linhas = captura.com("chamada");
    assert!(
        linhas
            .iter()
            .any(|l| l.contains("recebendo chamada 20 (audio, ligou: 8)")),
        "{linhas:#?}"
    );
    assert!(linhas.iter().any(|l| l.contains("ativa chamada 20")), "{linhas:#?}");
    assert!(linhas.iter().any(|l| l.contains("sem chamada")), "{linhas:#?}");
    let todas = captura.linhas();
    let com_nome: Vec<_> = todas
        .iter()
        .filter(|l| l.contains("Bruno") || l.contains("Ana") || l.contains("Souza"))
        .collect();
    assert!(com_nome.is_empty(), "nomes no registro: {com_nome:#?}");
}
