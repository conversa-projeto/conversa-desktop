use std::error::Error;

const MAXIMO_CAUSAS: usize = 4;
const MAXIMO_MENSAGEM: usize = 300;

/// O erro numa linha: `Tipo: mensagem ← causa ← causa`, até 4 níveis (≈ `resumoDoErro` do Kotlin).
///
/// O Rust não tem o nome do tipo das causas em tempo de execução: o tipo vai só no erro de fora (o
/// nome curto, sem o caminho do módulo), e as causas entram com a mensagem delas. Um erro que se
/// descreve melhor no registro (o status HTTP do `ErroApi`) faz isso no próprio `Display`.
pub fn resumo_do_erro<E: Error + 'static>(erro: &E) -> String {
    let nome = nome_curto(std::any::type_name::<E>());
    let primeira = match mensagem(erro) {
        Some(m) => format!("{nome}: {m}"),
        None => nome.to_string(),
    };
    juntar(primeira, erro.source())
}

/// Como [`resumo_do_erro`], para um erro sem tipo conhecido (`Box<dyn Error>`): só as mensagens.
pub fn resumo_do_erro_dyn(erro: &(dyn Error + 'static)) -> String {
    let primeira = mensagem(erro).unwrap_or_else(|| "erro sem mensagem".to_string());
    juntar(primeira, erro.source())
}

fn juntar(primeira: String, mut causa: Option<&(dyn Error + 'static)>) -> String {
    let mut partes = vec![primeira];
    while let Some(c) = causa
        && partes.len() < MAXIMO_CAUSAS
    {
        if let Some(m) = mensagem(c) {
            partes.push(m);
        }
        causa = c.source();
    }
    partes.join(" ← ")
}

fn mensagem(erro: &dyn Error) -> Option<String> {
    let texto = erro.to_string();
    let texto = texto.trim();
    if texto.is_empty() {
        return None;
    }
    Some(texto.replace(['\r', '\n'], " ").chars().take(MAXIMO_MENSAGEM).collect())
}

/// `std::io::error::Error` → `Error`; `a::B<c::D>` → `B`.
fn nome_curto(tipo: &str) -> &str {
    let sem_genericos = tipo.split('<').next().unwrap_or(tipo);
    sem_genericos.rsplit("::").next().unwrap_or(sem_genericos)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fmt;

    #[derive(Debug)]
    struct FalhaNoEnvio {
        causa: TempoEsgotado,
    }

    impl fmt::Display for FalhaNoEnvio {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("falhou o envio")
        }
    }

    impl Error for FalhaNoEnvio {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.causa)
        }
    }

    #[derive(Debug)]
    struct TempoEsgotado;

    impl fmt::Display for TempoEsgotado {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("tempo esgotado\nem 30 s")
        }
    }

    impl Error for TempoEsgotado {}

    #[derive(Debug)]
    struct Vazio;

    impl fmt::Display for Vazio {
        fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
            Ok(())
        }
    }

    impl Error for Vazio {}

    #[test]
    fn resumo_do_erro_com_as_causas() {
        let erro = FalhaNoEnvio { causa: TempoEsgotado };
        assert_eq!(
            resumo_do_erro(&erro),
            "FalhaNoEnvio: falhou o envio ← tempo esgotado em 30 s"
        );
        assert_eq!(resumo_do_erro(&Vazio), "Vazio");
    }

    #[test]
    fn o_erro_de_entrada_e_saida_do_sistema() {
        let erro = std::io::Error::new(std::io::ErrorKind::TimedOut, "sem resposta");
        assert_eq!(resumo_do_erro(&erro), "Error: sem resposta");
    }

    #[test]
    fn sem_tipo_conhecido_so_as_mensagens() {
        let erro: Box<dyn Error> = Box::new(FalhaNoEnvio { causa: TempoEsgotado });
        assert_eq!(
            resumo_do_erro_dyn(erro.as_ref()),
            "falhou o envio ← tempo esgotado em 30 s"
        );
    }

    #[test]
    fn mensagem_longa_e_cortada() {
        let erro = std::io::Error::other("x".repeat(1000));
        assert_eq!(resumo_do_erro(&erro).chars().count(), "Error: ".len() + MAXIMO_MENSAGEM);
    }
}
