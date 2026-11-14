//! As permissões (GER-09, doc 01 §13.1; ≈ K `core/model` `PermissoesDeUso.kt` e o
//! `CodigoPermissao` do `Sistema.kt`; W `auth.pode`, `utils/permissoesUso.ts`): o que a pessoa
//! pode fazer no chat. O servidor confere em cada rota e responde 403 "Você não tem permissão
//! para: …"; aqui elas só decidem o que aparece.

use std::collections::BTreeSet;

use crate::mensagem::TipoConteudo;

/// Os códigos do servidor (`permissao.codigo`, doc 01 §13.1).
pub mod codigo {
    /// "Sistema": ver e alterar os parâmetros (administração).
    pub const PARAMETROS: &str = "parametros";
    /// "Pessoas": cadastrar pessoas e bots e conceder e retirar permissões (administração).
    pub const PERMISSOES: &str = "permissoes";
    /// Criar bots de IA e editar os próprios (administração).
    pub const BOTS: &str = "bots";
    /// As ferramentas externas dos bots (administração).
    pub const FERRAMENTAS: &str = "ferramentas";
    /// As bases de conhecimento dos bots (administração).
    pub const CONHECIMENTO: &str = "conhecimento";
    /// "Configurar o SIP": o ramal de cada pessoa (administração; usar é o [`TELEFONIA`]).
    pub const SIP: &str = "sip";
    pub const EMOJI: &str = "emoji";
    pub const FIGURINHA: &str = "figurinha";
    pub const IMAGEM: &str = "imagem";
    pub const VIDEO: &str = "video";
    pub const AUDIO: &str = "audio";
    pub const ARQUIVO: &str = "arquivo";
    /// Localizações e trajetos (conteúdo tipo 9).
    pub const LOCALIZACAO: &str = "localizacao";
    pub const RESPONDER: &str = "responder";
    pub const ENCAMINHAR: &str = "encaminhar";
    pub const REAGIR: &str = "reagir";
    pub const POSTAGEM: &str = "postagem";
    pub const VOTACAO: &str = "votacao";
    pub const CONFIRMACAO: &str = "confirmacao";
    pub const AGENDAR: &str = "agendar";
    /// Criar grupos.
    pub const GRUPO: &str = "grupo";
    pub const CHAMADA_AUDIO: &str = "chamada_audio";
    /// Chamadas de vídeo e ligar o vídeo na chamada.
    pub const CHAMADA_VIDEO: &str = "chamada_video";
    /// Só o app confere (não passa pela API).
    pub const COMPARTILHAR_TELA: &str = "compartilhar_tela";
    pub const TELEFONIA: &str = "telefonia";
    pub const OCULTAR: &str = "ocultar";
    pub const NOME: &str = "nome";
    /// O e-mail e o telefone.
    pub const EMAIL: &str = "email";
    pub const AVATAR: &str = "avatar";
    pub const SENHA: &str = "senha";
    pub const PRIVACIDADE: &str = "privacidade";
    /// As cores e o tema claro/escuro (só o app confere).
    pub const CORES: &str = "cores";
    /// As configurações de chamada (só o app confere).
    pub const CONFIG_CHAMADAS: &str = "config_chamadas";
}

/// Os tipos de anexo, na ordem do web (a mensagem dos barrados segue esta ordem).
const ANEXOS: [&str; 4] = [codigo::IMAGEM, codigo::VIDEO, codigo::AUDIO, codigo::ARQUIVO];

/// As extensões que o servidor conta como vídeo no conteúdo 3 (`mensagens.ts`, `EXTENSOES_VIDEO`).
pub(crate) const EXTENSOES_DE_VIDEO: [&str; 6] = ["mp4", "webm", "ogg", "mov", "m4v", "mkv"];

/// O que a pessoa pode fazer: `None` enquanto não carregou, e aí tudo pode (como o web: o
/// servidor confere de qualquer jeito). No modo aberto, o servidor manda todas.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PermissoesDeUso {
    codigos: Option<BTreeSet<String>>,
}

impl PermissoesDeUso {
    /// As do `GET /usuario/permissoes`.
    pub fn carregadas(codigos: impl IntoIterator<Item = String>) -> Self {
        Self {
            codigos: Some(codigos.into_iter().collect()),
        }
    }

    /// Já vieram do servidor.
    pub fn carregou(&self) -> bool {
        self.codigos.is_some()
    }

    pub fn pode(&self, codigo: &str) -> bool {
        self.codigos.as_ref().is_none_or(|c| c.contains(codigo))
    }

    /// Algum tipo de anexo (o "Documento" do "+" abre qualquer arquivo, como o web).
    pub fn algum_anexo(&self) -> bool {
        ANEXOS.iter().any(|c| self.pode(c))
    }
}

/// O nome tem a extensão de vídeo (sem diferença de maiúsculas).
pub fn eh_nome_de_video(nome: &str) -> bool {
    nome.rsplit_once('.')
        .is_some_and(|(_, extensao)| EXTENSOES_DE_VIDEO.contains(&extensao.trim().to_lowercase().as_str()))
}

/// A permissão que um anexo pede, como o servidor confere no `PUT /mensagem`: imagem, áudio (e a
/// gravação), figurinha, vídeo (o arquivo com extensão ou `mime` de vídeo) ou arquivo.
pub fn codigo_do_anexo(tipo: TipoConteudo, nome: &str, mime: Option<&str>) -> &'static str {
    match tipo {
        TipoConteudo::Imagem => codigo::IMAGEM,
        TipoConteudo::Audio | TipoConteudo::GravacaoAudio => codigo::AUDIO,
        TipoConteudo::Figurinha => codigo::FIGURINHA,
        _ if mime.is_some_and(|m| m.starts_with("video/")) || eh_nome_de_video(nome) => codigo::VIDEO,
        _ => codigo::ARQUIVO,
    }
}

/// Os códigos que faltam para os `anexos` (tipo, nome, `mime`), sem repetir, na ordem do web.
pub fn anexos_barrados(
    permissoes: &PermissoesDeUso,
    anexos: &[(TipoConteudo, &str, Option<&str>)],
) -> Vec<&'static str> {
    let faltam: BTreeSet<&str> = anexos
        .iter()
        .map(|&(tipo, nome, mime)| codigo_do_anexo(tipo, nome, mime))
        .filter(|c| !permissoes.pode(c))
        .collect();
    ANEXOS.into_iter().filter(|c| faltam.contains(c)).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn antes_de_carregar_tudo_pode_e_carregadas_so_as_da_lista() {
        let antes = PermissoesDeUso::default();
        assert!(!antes.carregou());
        assert!(antes.pode(codigo::REAGIR));
        assert!(antes.algum_anexo());
        let algumas = PermissoesDeUso::carregadas([codigo::ARQUIVO.to_string()]);
        assert!(algumas.carregou());
        assert!(algumas.pode(codigo::ARQUIVO));
        assert!(!algumas.pode(codigo::REAGIR));
        assert!(algumas.algum_anexo());
        assert!(!PermissoesDeUso::carregadas([codigo::REAGIR.to_string()]).algum_anexo());
        let nenhuma = PermissoesDeUso::carregadas(Vec::new());
        assert!(!nenhuma.pode(codigo::GRUPO), "carregada e vazia: nada pode");
    }

    #[test]
    fn o_codigo_de_cada_anexo_como_o_servidor_confere() {
        assert_eq!(
            codigo_do_anexo(TipoConteudo::Imagem, "a.png", Some("image/png")),
            codigo::IMAGEM
        );
        assert_eq!(
            codigo_do_anexo(TipoConteudo::Audio, "a.m4a", Some("audio/mp4")),
            codigo::AUDIO
        );
        assert_eq!(
            codigo_do_anexo(TipoConteudo::GravacaoAudio, "gravacao.webm", None),
            codigo::AUDIO
        );
        assert_eq!(
            codigo_do_anexo(TipoConteudo::Figurinha, "noto/1f600", None),
            codigo::FIGURINHA
        );
        assert_eq!(codigo_do_anexo(TipoConteudo::Arquivo, "filme.MP4", None), codigo::VIDEO);
        assert_eq!(
            codigo_do_anexo(TipoConteudo::Arquivo, "sem-extensao", Some("video/webm")),
            codigo::VIDEO
        );
        assert_eq!(
            codigo_do_anexo(TipoConteudo::Arquivo, "nota.pdf", Some("application/pdf")),
            codigo::ARQUIVO
        );
        assert_eq!(
            codigo_do_anexo(TipoConteudo::Arquivo, "mp4", None),
            codigo::ARQUIVO,
            "sem ponto, sem extensão"
        );
    }

    #[test]
    fn os_anexos_barrados_sem_repetir_na_ordem_do_web() {
        let so_imagem = PermissoesDeUso::carregadas([codigo::IMAGEM.to_string()]);
        let anexos = [
            (TipoConteudo::Arquivo, "b.pdf", Some("application/pdf")),
            (TipoConteudo::Imagem, "a.png", Some("image/png")),
            (TipoConteudo::Arquivo, "c.mp4", Some("video/mp4")),
            (TipoConteudo::Arquivo, "d.txt", Some("text/plain")),
        ];
        assert_eq!(anexos_barrados(&so_imagem, &anexos), [codigo::VIDEO, codigo::ARQUIVO]);
        assert!(anexos_barrados(&PermissoesDeUso::default(), &anexos).is_empty());
    }
}
