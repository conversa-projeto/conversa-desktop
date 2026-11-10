//! O histórico de chamadas (≈ `ChamadaHistoricoDao`).

use rusqlite::{Row, params};

use crate::colunas::{data, ms};
use crate::{Banco, ChamadaHistoricoEntidade, ErroBanco, Tabela};

const SALVAR: &str = "INSERT OR REPLACE INTO chamada_historico (id, tipo, status, criadoEm, criadoPor, conversaId, \
     iniciada, finalizada, duracaoSegundos, participantesJson) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)";

fn da_linha(linha: &Row<'_>) -> rusqlite::Result<ChamadaHistoricoEntidade> {
    Ok(ChamadaHistoricoEntidade {
        id: linha.get("id")?,
        tipo: linha.get("tipo")?,
        status: linha.get("status")?,
        criado_em: data(linha.get("criadoEm")?),
        criado_por: linha.get("criadoPor")?,
        conversa_id: linha.get("conversaId")?,
        iniciada: data(linha.get("iniciada")?),
        finalizada: data(linha.get("finalizada")?),
        duracao_segundos: linha.get("duracaoSegundos")?,
        participantes_json: linha.get("participantesJson")?,
    })
}

impl Banco {
    /// Da mais nova para a mais antiga (sem data, no fim).
    pub fn historico_de_chamadas(&self) -> Result<Vec<ChamadaHistoricoEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM chamada_historico ORDER BY criadoEm DESC, id DESC")?
                .query_map([], da_linha)?
                .collect()
        })
    }

    pub fn salvar_historico_de_chamadas(&self, chamadas: &[ChamadaHistoricoEntidade]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::ChamadaHistorico], |c| {
            let mut salvar = c.prepare_cached(SALVAR)?;
            for h in chamadas {
                salvar.execute(params![
                    h.id,
                    h.tipo,
                    h.status,
                    ms(h.criado_em),
                    h.criado_por,
                    h.conversa_id,
                    ms(h.iniciada),
                    ms(h.finalizada),
                    h.duracao_segundos,
                    h.participantes_json,
                ])?;
            }
            Ok(())
        })
    }
}
