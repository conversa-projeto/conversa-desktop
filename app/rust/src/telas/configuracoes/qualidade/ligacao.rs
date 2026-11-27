//! A qualidade das chamadas no form das Configurações (o `lytAbaQualidade`, TODO 8.14): a aba
//! mostra a escolha guardada (o `QualidadeDasChamadasRepositorio` do núcleo) a cada vez que
//! aparece; cada chave e cada seletor troca a escolha, que vale na hora (a gravação vai às
//! preferências fora da thread da tela, e a mídia da chamada a segue pelo `seguir_a_qualidade`).
//!
//! O `on_change` que volta do `set_checked` e do `set_item_index` pelo código (o Aylis faz como a
//! VCL) monta a mesma configuração de agora: o repositório não grava nem avisa a mesma.

use aylis::prelude::*;
use conversa_modelo::config_chamada::ConfigChamada;

use super::{ChaveDaQualidade, SeletorDaQualidade, descricao_da_banda, descricao_da_tela, descricao_do_audio};
use crate::generated::{FrmConfiguracoesComponents, SegmentedControl, Switch};

/// A chave de cada opção da seção Áudio.
fn chave(c: &FrmConfiguracoesComponents, opcao: ChaveDaQualidade) -> Switch {
    match opcao {
        ChaveDaQualidade::ReducaoRuido => c.swtReducaoRuido,
        ChaveDaQualidade::CancelamentoEco => c.swtCancelamentoEco,
        ChaveDaQualidade::GanhoAutomatico => c.swtGanhoAutomatico,
    }
}

/// O seletor de cada escolha.
fn seletor(c: &FrmConfiguracoesComponents, qual: SeletorDaQualidade) -> SegmentedControl {
    match qual {
        SeletorDaQualidade::Audio => c.segQualidadeAudio,
        SeletorDaQualidade::Resolucao => c.segResolucao,
        SeletorDaQualidade::Quadros => c.segQuadros,
        SeletorDaQualidade::Banda => c.segBanda,
        SeletorDaQualidade::Tela => c.segPrioridadeTela,
    }
}

/// A opção da chave `sender`, se for uma delas.
pub(crate) fn chave_do_sender(c: &FrmConfiguracoesComponents, sender: ComponentId) -> Option<ChaveDaQualidade> {
    ChaveDaQualidade::TODAS
        .into_iter()
        .find(|&opcao| chave(c, opcao).id == sender)
}

/// O seletor `sender`, se for um deles.
pub(crate) fn seletor_do_sender(c: &FrmConfiguracoesComponents, sender: ComponentId) -> Option<SeletorDaQualidade> {
    SeletorDaQualidade::TODOS
        .into_iter()
        .find(|&qual| seletor(c, qual).id == sender)
}

/// A escolha de agora (sem o núcleo, o padrão).
pub fn escolhida(ui: &Ui) -> ConfigChamada {
    crate::telas::nucleo(ui).map_or(ConfigChamada::PADRAO, |nucleo| nucleo.qualidade_das_chamadas().atual())
}

/// A aba apareceu (ou a escolha mudou): as chaves, os seletores e as descrições com a de agora.
pub fn pintar_a_aba(ui: &mut Ui, c: FrmConfiguracoesComponents) {
    let config = escolhida(ui);
    for opcao in ChaveDaQualidade::TODAS {
        chave(&c, opcao).set_checked(ui, opcao.ligada(&config));
    }
    for qual in SeletorDaQualidade::TODOS {
        seletor(&c, qual).set_item_index(ui, qual.indice(&config));
    }
    pintar_as_descricoes(ui, &c, &config);
}

fn pintar_as_descricoes(ui: &mut Ui, c: &FrmConfiguracoesComponents, config: &ConfigChamada) {
    c.lblDescricaoQualidadeAudio
        .set_text(ui, descricao_do_audio(config.qualidade_audio));
    c.lblDescricaoBanda.set_text(ui, descricao_da_banda(config.banda));
    c.lblDescricaoPrioridadeTela
        .set_text(ui, descricao_da_tela(config.prioridade_tela));
}

/// Guarda a `nova` (vale na hora) e repinta as descrições. A mesma de agora não faz nada.
pub fn escolher(ui: &mut Ui, c: FrmConfiguracoesComponents, nova: ConfigChamada) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if nucleo.qualidade_das_chamadas().definir(nova) {
        pintar_as_descricoes(ui, &c, &nova);
    }
}

/// Uma chave da seção Áudio mudou.
pub fn tocar_na_chave(ui: &mut Ui, c: FrmConfiguracoesComponents, opcao: ChaveDaQualidade, ligada: bool) {
    let nova = opcao.com(escolhida(ui), ligada);
    escolher(ui, c, nova);
}

/// Um seletor mudou para a posição `indice` (fora dele, nada).
pub fn tocar_no_seletor(ui: &mut Ui, c: FrmConfiguracoesComponents, qual: SeletorDaQualidade, indice: i64) {
    if let Some(nova) = qual.com(escolhida(ui), indice) {
        escolher(ui, c, nova);
    }
}

/// "Restaurar padrão": os padrões, e a aba repintada com eles.
pub fn restaurar_o_padrao(ui: &mut Ui, c: FrmConfiguracoesComponents) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if nucleo.qualidade_das_chamadas().restaurar_padrao() {
        tracing::info!("a qualidade das chamadas voltou ao padrão");
    }
    pintar_a_aba(ui, c);
}
