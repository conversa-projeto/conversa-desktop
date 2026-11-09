//! Os textos que a tela mostra para os erros do núcleo, pelo catálogo (`locales/pt-BR.json`). O
//! núcleo diz o que houve (tipos, sem texto de tela); daqui sai o que a pessoa lê e o que ela
//! pode fazer. Os do `ErroApi` entram na 1.9.

use conversa_rede::tls::{CertificadoRecusado, MotivoDoCertificado};

/// O aviso de certificado recusado (TODO 1.7, FC-106; a tela "Servidor" da 1.13 mostra). A
/// validação nunca é desligada: o caminho é instalar a autoridade ou corrigir o certificado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvisoDeCertificado {
    pub titulo: String,
    pub mensagem: String,
    /// O que fazer deste lado, quando há (o guia do mkcert no desenvolvimento).
    pub guia: Option<String>,
}

/// O aviso para o certificado recusado ao conectar em `endereco` (o servidor como a pessoa
/// digitou, sem o caminho).
pub fn certificado_recusado(recusa: &CertificadoRecusado, endereco: &str) -> AvisoDeCertificado {
    let (mensagem, guia) = match recusa.motivo {
        MotivoDoCertificado::AutoridadeDesconhecida => (
            iron::tr_with(
                "O certificado de {0} não foi emitido por uma autoridade em que este computador confia. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            Some(iron::tr(
                "Se for um servidor de desenvolvimento com certificado do mkcert, instale a autoridade dele neste computador: copie o rootCA.pem da pasta que o comando mkcert -CAROOT mostra no computador do servidor e rode certutil -user -addstore Root rootCA.pem. Depois, tente de novo.",
            )),
        ),
        MotivoDoCertificado::OutroEndereco => (
            iron::tr_with(
                "O certificado do servidor não vale para o endereço {0}. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            Some(iron::tr(
                "Use o endereço que está no certificado ou um certificado que inclua este endereço. No servidor de desenvolvimento, rode de novo o bin/setup-cert.bat com ele.",
            )),
        ),
        MotivoDoCertificado::ForaDaValidade => (
            iron::tr_with(
                "O certificado de {0} está vencido ou ainda não começou a valer. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            Some(iron::tr(
                "Confira a data e a hora deste computador. Se estiverem certas, o certificado do servidor precisa ser renovado.",
            )),
        ),
        MotivoDoCertificado::Revogado => (
            iron::tr_with(
                "O certificado de {0} foi revogado por quem o emitiu. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            None,
        ),
        MotivoDoCertificado::Outro => (
            iron::tr_with(
                "O certificado de {0} não passou na verificação. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            None,
        ),
    };
    AvisoDeCertificado {
        titulo: iron::tr("Certificado não confiável"),
        mensagem,
        guia,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn recusa(motivo: MotivoDoCertificado) -> CertificadoRecusado {
        CertificadoRecusado {
            motivo,
            detalhe: "invalid peer certificate".into(),
        }
    }

    #[test]
    fn autoridade_desconhecida_traz_o_guia_do_mkcert() {
        let aviso = certificado_recusado(&recusa(MotivoDoCertificado::AutoridadeDesconhecida), "192.168.2.6");
        assert_eq!(aviso.titulo, "Certificado não confiável");
        assert!(aviso.mensagem.contains("192.168.2.6"), "{}", aviso.mensagem);
        let guia = aviso.guia.expect("o guia do mkcert");
        for passo in ["mkcert -CAROOT", "rootCA.pem", "certutil -user -addstore Root"] {
            assert!(guia.contains(passo), "falta {passo:?} no guia: {guia}");
        }
    }

    #[test]
    fn cada_motivo_tem_a_sua_mensagem_com_o_endereco() {
        let motivos = [
            MotivoDoCertificado::AutoridadeDesconhecida,
            MotivoDoCertificado::OutroEndereco,
            MotivoDoCertificado::ForaDaValidade,
            MotivoDoCertificado::Revogado,
            MotivoDoCertificado::Outro,
        ];
        let mut mensagens = std::collections::BTreeSet::new();
        for motivo in motivos {
            let aviso = certificado_recusado(&recusa(motivo), "conversa.exemplo");
            assert!(
                aviso.mensagem.contains("conversa.exemplo"),
                "{motivo:?}: {}",
                aviso.mensagem
            );
            assert!(!aviso.mensagem.contains("{0}"), "{motivo:?}: {}", aviso.mensagem);
            // O detalhe técnico vai para o registro, não para a tela.
            assert!(!aviso.mensagem.contains("invalid peer"), "{motivo:?}");
            mensagens.insert(aviso.mensagem);
        }
        assert_eq!(mensagens.len(), motivos.len(), "duas mensagens iguais");
        let guia = |motivo| certificado_recusado(&recusa(motivo), "x").guia;
        assert!(guia(MotivoDoCertificado::OutroEndereco).is_some_and(|g| g.contains("setup-cert.bat")));
        assert!(guia(MotivoDoCertificado::ForaDaValidade).is_some_and(|g| g.contains("data e a hora")));
        assert_eq!(guia(MotivoDoCertificado::Revogado), None);
    }
}
