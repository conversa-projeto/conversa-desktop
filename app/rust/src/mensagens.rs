//! Os textos que a tela mostra para os erros do núcleo, pelo catálogo (`locales/pt-BR.json`). O
//! núcleo diz o que houve (tipos, sem texto de tela); daqui sai o que a pessoa lê e o que ela
//! pode fazer.

use conversa_dados::{ErroAnexo, ErroCadastro};
use conversa_modelo::cadastro::ProblemaDoCadastro;
use conversa_rede::tls::{CertificadoRecusado, MotivoDoCertificado};
use conversa_rede::{ErroApi, ResultadoDoTeste, ServerConfig};

use crate::telas::cadastro::ErroDoCadastro;
use crate::telas::login::ErroDoLogin;
use crate::telas::servidor::AvisoDoServidor;

/// O aviso do assistente do servidor (TODO 1.13; os textos do Kotlin, `servidor_aviso_*`) e se é
/// um erro (a cor dele). O certificado recusado traz a mensagem e o guia do [`certificado_recusado`].
pub fn aviso_do_servidor(aviso: &AvisoDoServidor) -> (String, bool) {
    let resultado = match aviso {
        AvisoDoServidor::EnderecoInvalido => return (aylis::tr("Endereço inválido."), true),
        AvisoDoServidor::NaoGravou => {
            return (aylis::tr("Não foi possível salvar o endereço. Tente de novo."), true);
        }
        AvisoDoServidor::Teste { servidor, resultado } => (servidor, resultado),
    };
    match resultado {
        (_, ResultadoDoTeste::Conversa) => (aylis::tr("Conexão OK: é um servidor Conversa."), false),
        (_, ResultadoDoTeste::SemTls) => (
            aylis::tr("O Conversa só conecta com segurança (HTTPS). Use o endereço com https://."),
            true,
        ),
        (_, ResultadoDoTeste::NaoEConversa) => {
            (aylis::tr("O endereço respondeu, mas não é um servidor Conversa."), true)
        }
        (servidor, ResultadoDoTeste::Certificado(recusa)) => {
            let aviso = certificado_recusado(recusa, &servidor_e_porta(servidor));
            let texto = match aviso.guia {
                Some(guia) => format!("{}\n\n{}", aviso.mensagem, guia),
                None => aviso.mensagem,
            };
            (texto, true)
        }
        (_, ResultadoDoTeste::HostNaoEncontrado) => {
            (aylis::tr("Endereço não encontrado. Confira o nome ou o IP."), true)
        }
        (_, ResultadoDoTeste::Indisponivel) => (
            aylis::tr("O servidor está fora do ar. Tente de novo em instantes."),
            true,
        ),
        (_, ResultadoDoTeste::SemResposta) => (
            aylis::tr("O servidor não respondeu a tempo. Verifique a rede e o endereço."),
            true,
        ),
        (_, ResultadoDoTeste::SemConexao(_)) => (
            aylis::tr("Não foi possível conectar. Verifique a rede e o endereço."),
            true,
        ),
    }
}

/// O servidor como a pessoa o reconhece: o nome (ou o IP) e a porta, sem o esquema e o caminho.
fn servidor_e_porta(servidor: &ServerConfig) -> String {
    let base = servidor.base();
    let nome = base.host_str().unwrap_or_default();
    match base.port() {
        Some(porta) => format!("{nome}:{porta}"),
        None => nome.to_owned(),
    }
}

/// O texto da tela para um erro da API (TODO 1.9, FC-109; os do Kotlin, `mensagemAmigavel`).
/// O texto do servidor entra quando é para a pessoa ("Senha incorreta!", "Você não tem permissão
/// para: enviar imagens."); o técnico (o 5xx, a validação de esquema) fica no registro. O
/// certificado recusado traz a mensagem do aviso, com `endereco` (o servidor como a pessoa
/// digitou); o guia vem de [`certificado_recusado`].
pub fn erro_api(erro: &ErroApi, endereco: &str) -> String {
    if let Some(texto) = erro.texto_do_servidor() {
        return texto.to_owned();
    }
    match erro {
        ErroApi::SessaoExpirada { .. } => aylis::tr("Sua sessão expirou. Entre novamente."),
        ErroApi::Servidor { status, .. } if *status >= 500 => aylis::tr("O servidor encontrou um erro. Tente de novo."),
        ErroApi::ServidorIndisponivel { .. } => aylis::tr("Servidor indisponível. Tente de novo em instantes."),
        ErroApi::MuitasTentativas => aylis::tr("Muitas tentativas. Aguarde um minuto e tente de novo."),
        ErroApi::SemConexao { .. } => aylis::tr("Sem conexão com o servidor. Verifique a internet e o endereço."),
        ErroApi::Certificado(recusa) => certificado_recusado(recusa, endereco).mensagem,
        ErroApi::ServidorNaoConfigurado => aylis::tr("Configure o endereço do servidor."),
        ErroApi::RespostaInvalida { .. } => aylis::tr("Resposta inesperada do servidor."),
        ErroApi::Servidor { .. } | ErroApi::Interno { .. } => aylis::tr("Algo deu errado. Tente de novo."),
    }
}

/// O anexo que não foi (TODO 4.2, FC-400), com `endereco` (o nome do servidor atual) no da API.
/// O que a pessoa pode fazer: outro arquivo, tentar depois ou nada (o servidor não aceita outro
/// envio do mesmo arquivo; S51).
pub fn erro_do_anexo(erro: &ErroAnexo, endereco: &str) -> String {
    match erro {
        ErroAnexo::MuitoGrande => aylis::tr("O arquivo passa de 1 GB, o limite do Conversa."),
        ErroAnexo::Arquivo(_) => aylis::tr("O arquivo não pôde ser lido. Confira se ele ainda está no lugar."),
        ErroAnexo::ImagemIlegivel => aylis::tr("A imagem não pôde ser lida. Escolha uma imagem PNG, JPEG, GIF ou BMP."),
        ErroAnexo::Pendente | ErroAnexo::UrlRecusada => {
            aylis::tr("O envio do arquivo não terminou no servidor. Tente de novo mais tarde.")
        }
        ErroAnexo::SemComoReenviar => aylis::tr("O servidor não aceita mais este arquivo. Escolha outro."),
        ErroAnexo::Api(erro) => erro_api(erro, endereco),
    }
}

/// O aviso do login (TODO 2.2, AUT-01; os textos do web e do Kotlin), com `servidor` (o nome do
/// servidor atual) no do certificado:
/// - em branco, o "Informe o usuário e a senha." do Kotlin;
/// - o texto do servidor quando é para a pessoa ("Senha incorreta!");
/// - a recusa sem esse texto, o "Erro ao efetuar login" do web;
/// - o certificado recusado com o guia (o mesmo do assistente);
/// - o resto, o [`erro_api`] (o limite de tentativas pede para aguardar).
pub fn erro_do_login(erro: &ErroDoLogin, servidor: &str) -> String {
    let erro = match erro {
        ErroDoLogin::Preencha => return aylis::tr("Informe o usuário e a senha."),
        ErroDoLogin::SessaoExpirou => return aylis::tr("Sua sessão expirou. Entre novamente."),
        ErroDoLogin::Recusado(erro) => erro,
    };
    match erro {
        ErroApi::Servidor { status, .. } if *status < 500 && erro.texto_do_servidor().is_none() => {
            aylis::tr("Erro ao efetuar login")
        }
        ErroApi::Certificado(recusa) => certificado_com_o_guia(recusa, servidor),
        _ => erro_api(erro, servidor),
    }
}

/// O aviso do cadastro (TODO 2.5, AUT-02; os textos do Kotlin e do web), com `servidor` (o nome do
/// servidor atual) no do certificado:
/// - as conferências antes de ir ao servidor, do Kotlin ("Preencha todos os campos.");
/// - o e-mail repetido, "E-mail já cadastrado." (o 500 do Postgres não vai à tela, S7);
/// - o texto do servidor quando é para a pessoa ("Login já cadastrado!", o cadastro fechado);
/// - a recusa sem esse texto, o "Erro ao cadastrar" do web;
/// - o certificado recusado com o guia, como no login;
/// - o resto, o [`erro_api`].
pub fn erro_do_cadastro(erro: &ErroDoCadastro, servidor: &str) -> String {
    let erro = match erro {
        ErroDoCadastro::Conferencia(ProblemaDoCadastro::Preencha) => return aylis::tr("Preencha todos os campos."),
        ErroDoCadastro::Conferencia(ProblemaDoCadastro::EmailInvalido) => {
            return aylis::tr("Informe um e-mail válido.");
        }
        ErroDoCadastro::Conferencia(ProblemaDoCadastro::SenhaCurta) => {
            return aylis::tr("A senha deve ter pelo menos 4 caracteres.");
        }
        ErroDoCadastro::Recusado(ErroCadastro::EmailJaCadastrado) => return aylis::tr("E-mail já cadastrado."),
        ErroDoCadastro::Recusado(ErroCadastro::Api(erro)) => erro,
    };
    match erro {
        ErroApi::Servidor { status, .. } if *status < 500 && erro.texto_do_servidor().is_none() => {
            aylis::tr("Erro ao cadastrar")
        }
        ErroApi::Certificado(recusa) => certificado_com_o_guia(recusa, servidor),
        _ => erro_api(erro, servidor),
    }
}

/// O certificado recusado numa linha da tela (o login e o cadastro): a mensagem e o guia.
fn certificado_com_o_guia(recusa: &CertificadoRecusado, servidor: &str) -> String {
    let aviso = certificado_recusado(recusa, servidor);
    match aviso.guia {
        Some(guia) => format!("{}\n\n{}", aviso.mensagem, guia),
        None => aviso.mensagem,
    }
}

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
            aylis::tr_with(
                "O certificado de {0} não foi emitido por uma autoridade em que este computador confia. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            Some(aylis::tr(
                "Se for um servidor de desenvolvimento com certificado do mkcert, instale a autoridade dele neste computador: copie o rootCA.pem da pasta que o comando mkcert -CAROOT mostra no computador do servidor e rode certutil -user -addstore Root rootCA.pem. Depois, tente de novo.",
            )),
        ),
        MotivoDoCertificado::OutroEndereco => (
            aylis::tr_with(
                "O certificado do servidor não vale para o endereço {0}. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            Some(aylis::tr(
                "Use o endereço que está no certificado ou um certificado que inclua este endereço. No servidor de desenvolvimento, rode de novo o bin/setup-cert.bat com ele.",
            )),
        ),
        MotivoDoCertificado::ForaDaValidade => (
            aylis::tr_with(
                "O certificado de {0} está vencido ou ainda não começou a valer. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            Some(aylis::tr(
                "Confira a data e a hora deste computador. Se estiverem certas, o certificado do servidor precisa ser renovado.",
            )),
        ),
        MotivoDoCertificado::Revogado => (
            aylis::tr_with(
                "O certificado de {0} foi revogado por quem o emitiu. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            None,
        ),
        MotivoDoCertificado::CertificadoLocalMudou => (
            aylis::tr_with(
                "O certificado de {0} mudou desde que foi aceito neste computador. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            Some(aylis::tr(
                "Se o certificado do servidor foi trocado de propósito, use \"Esquecer este certificado\" em Configurações › Servidor e teste de novo.",
            )),
        ),
        MotivoDoCertificado::ConfiarNoCertificado => (
            aylis::tr_with(
                "O certificado de {0} não foi emitido por uma autoridade em que este computador confia. Para conectar, confie neste certificado.",
                &[&endereco],
            ),
            None,
        ),
        MotivoDoCertificado::Outro => (
            aylis::tr_with(
                "O certificado de {0} não passou na verificação. A conexão foi recusada para proteger seus dados.",
                &[&endereco],
            ),
            None,
        ),
    };
    AvisoDeCertificado {
        titulo: aylis::tr("Certificado não confiável"),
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
            impressao: None,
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

    #[test]
    fn erro_da_api_mostra_o_texto_do_servidor_so_quando_e_para_a_pessoa() {
        let servidor = |status: u16, detalhe: &str| ErroApi::Servidor {
            status,
            detalhe: detalhe.into(),
        };
        assert_eq!(erro_api(&servidor(401, "Senha incorreta!"), "x"), "Senha incorreta!");
        assert_eq!(
            erro_api(&servidor(403, "Você não tem permissão para: enviar imagens."), "x"),
            "Você não tem permissão para: enviar imagens."
        );
        assert_eq!(
            erro_api(&servidor(500, "relation \"mensagem\" does not exist"), "x"),
            "O servidor encontrou um erro. Tente de novo."
        );
        assert_eq!(
            erro_api(&servidor(400, "Corpo da requisição inválido!"), "x"),
            "Algo deu errado. Tente de novo."
        );
    }

    #[test]
    fn cada_erro_da_api_tem_o_seu_texto() {
        let erros = [
            ErroApi::SessaoExpirada { detalhe: None },
            ErroApi::Servidor {
                status: 502,
                detalhe: "Erro 502".into(),
            },
            ErroApi::ServidorIndisponivel { status: Some(502) },
            ErroApi::MuitasTentativas,
            ErroApi::SemConexao {
                motivo: "connection refused".into(),
            },
            ErroApi::Certificado(recusa(MotivoDoCertificado::AutoridadeDesconhecida)),
            ErroApi::ServidorNaoConfigurado,
            ErroApi::RespostaInvalida {
                motivo: "invalid type".into(),
            },
            ErroApi::Interno {
                motivo: "caminho de rota inválido".into(),
            },
        ];
        let mut textos = std::collections::BTreeSet::new();
        for erro in &erros {
            let texto = erro_api(erro, "conversa.exemplo");
            // O motivo técnico vai para o registro, não para a tela.
            for tecnico in ["connection refused", "invalid", "caminho de rota", "Erro 502"] {
                assert!(!texto.contains(tecnico), "{erro:?}: {texto}");
            }
            textos.insert(texto);
        }
        assert_eq!(textos.len(), erros.len(), "dois erros com o mesmo texto: {textos:#?}");
        assert!(
            erro_api(&erros[5], "conversa.exemplo").contains("conversa.exemplo"),
            "o certificado diz o endereço"
        );
    }

    #[test]
    fn o_aviso_do_login() {
        let recusado = |erro| erro_do_login(&ErroDoLogin::Recusado(erro), "conversa.exemplo");
        assert_eq!(
            erro_do_login(&ErroDoLogin::Preencha, "x"),
            "Informe o usuário e a senha."
        );
        assert_eq!(
            recusado(ErroApi::Servidor {
                status: 401,
                detalhe: "Senha incorreta!".into(),
            }),
            "Senha incorreta!"
        );
        // A recusa sem um texto para a pessoa: o do web.
        assert_eq!(
            recusado(ErroApi::Servidor {
                status: 400,
                detalhe: "Corpo da requisição inválido!".into(),
            }),
            "Erro ao efetuar login"
        );
        assert_eq!(
            recusado(ErroApi::MuitasTentativas),
            "Muitas tentativas. Aguarde um minuto e tente de novo."
        );
        let certificado = recusado(ErroApi::Certificado(recusa(
            MotivoDoCertificado::AutoridadeDesconhecida,
        )));
        assert!(certificado.contains("conversa.exemplo"), "{certificado}");
        assert!(certificado.contains("mkcert -CAROOT"), "o guia: {certificado}");
    }

    #[test]
    fn o_aviso_do_cadastro() {
        let conferencia = |p| erro_do_cadastro(&ErroDoCadastro::Conferencia(p), "x");
        assert_eq!(conferencia(ProblemaDoCadastro::Preencha), "Preencha todos os campos.");
        assert_eq!(
            conferencia(ProblemaDoCadastro::EmailInvalido),
            "Informe um e-mail válido."
        );
        assert_eq!(
            conferencia(ProblemaDoCadastro::SenhaCurta),
            "A senha deve ter pelo menos 4 caracteres."
        );
        let recusado = |erro| erro_do_cadastro(&ErroDoCadastro::Recusado(erro), "conversa.exemplo");
        assert_eq!(recusado(ErroCadastro::EmailJaCadastrado), "E-mail já cadastrado.");
        let do_servidor = |status, detalhe: &str| {
            recusado(ErroCadastro::Api(ErroApi::Servidor {
                status,
                detalhe: detalhe.into(),
            }))
        };
        assert_eq!(do_servidor(400, "Login já cadastrado!"), "Login já cadastrado!");
        let fechado = "O cadastro está fechado: peça a um administrador para criar sua conta.";
        assert_eq!(do_servidor(403, fechado), fechado);
        // A recusa sem um texto para a pessoa: o do web.
        assert_eq!(
            do_servidor(400, "Campo \"email\" é obrigatório e não foi informado!"),
            "Erro ao cadastrar"
        );
        // O 500 cru do Postgres não vai à tela.
        assert_eq!(
            do_servidor(500, "value too long for type character varying(100)"),
            "O servidor encontrou um erro. Tente de novo."
        );
        let certificado = recusado(ErroCadastro::Api(ErroApi::Certificado(recusa(
            MotivoDoCertificado::AutoridadeDesconhecida,
        ))));
        assert!(certificado.contains("mkcert -CAROOT"), "o guia: {certificado}");
    }

    #[test]
    fn cada_aviso_do_servidor_tem_o_seu_texto() {
        let servidor = ServerConfig::a_partir_de("https://conversa.exemplo:8443/api").expect("válido");
        let teste = |resultado| AvisoDoServidor::Teste {
            servidor: servidor.clone(),
            resultado,
        };
        let avisos = [
            AvisoDoServidor::EnderecoInvalido,
            AvisoDoServidor::NaoGravou,
            teste(ResultadoDoTeste::Conversa),
            teste(ResultadoDoTeste::SemTls),
            teste(ResultadoDoTeste::NaoEConversa),
            teste(ResultadoDoTeste::Certificado(recusa(
                MotivoDoCertificado::AutoridadeDesconhecida,
            ))),
            teste(ResultadoDoTeste::HostNaoEncontrado),
            teste(ResultadoDoTeste::Indisponivel),
            teste(ResultadoDoTeste::SemResposta),
            teste(ResultadoDoTeste::SemConexao("connection refused".into())),
        ];
        let mut textos = std::collections::BTreeSet::new();
        for aviso in &avisos {
            let (texto, erro) = aviso_do_servidor(aviso);
            assert!(!texto.is_empty(), "{aviso:?}");
            // O motivo técnico vai para o registro, não para a tela.
            assert!(!texto.contains("connection refused"), "{aviso:?}: {texto}");
            assert_eq!(erro, *aviso != teste(ResultadoDoTeste::Conversa), "{aviso:?}");
            textos.insert(texto);
        }
        assert_eq!(textos.len(), avisos.len(), "dois avisos com o mesmo texto: {textos:#?}");
        // O certificado: o servidor com a porta (sem o esquema nem o caminho) e o guia do mkcert.
        let (certificado, _) = aviso_do_servidor(&avisos[5]);
        assert!(certificado.contains("conversa.exemplo:8443"), "{certificado}");
        assert!(!certificado.contains("https://"), "{certificado}");
        assert!(certificado.contains("mkcert -CAROOT"), "{certificado}");
    }

    #[test]
    fn cada_anexo_que_nao_foi_tem_o_seu_texto_sem_o_motivo_tecnico() {
        let erros = [
            ErroAnexo::MuitoGrande,
            ErroAnexo::Arquivo("os bytes mudaram no meio do envio".into()),
            ErroAnexo::ImagemIlegivel,
            ErroAnexo::Pendente,
            ErroAnexo::SemComoReenviar,
            ErroAnexo::Api(ErroApi::SemConexao {
                motivo: "connection refused".into(),
            }),
        ];
        let mut textos = std::collections::BTreeSet::new();
        for erro in &erros {
            let texto = erro_do_anexo(erro, "conversa.exemplo");
            assert!(!texto.is_empty(), "{erro:?}");
            assert!(
                !texto.contains("mudaram") && !texto.contains("refused"),
                "{erro:?}: {texto}"
            );
            textos.insert(texto);
        }
        assert_eq!(textos.len(), erros.len(), "dois erros com o mesmo texto: {textos:#?}");
        // A URL recusada de novo é o mesmo caso da pendente para a pessoa: tentar mais tarde.
        assert_eq!(
            erro_do_anexo(&ErroAnexo::UrlRecusada, "x"),
            erro_do_anexo(&ErroAnexo::Pendente, "x")
        );
    }
}
