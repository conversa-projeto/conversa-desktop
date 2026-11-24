//! As figurinhas animadas (TODO 7.12 e 7.13, FC-417, FC-509, ENV-04; W `utils/figurinhas.ts` e
//! `utils/figurinhasNoto.ts`; K `core/model` `Figurinhas.kt`). As animações Lottie ficam nos assets
//! do app (`app/assets/figurinhas/<pacote>/<nome>.json`, as mesmas do web); a mensagem leva só o
//! identificador `pacote/nome` (o conteúdo tipo 7).
//!
//! Desde o web `d202c06` o seletor tem só o pacote "Noto" (55, Animated Noto Emoji © Google, CC BY
//! 4.0, com o crédito no seletor). Os pacotes antigos do web (básico, rostos, coisas) não vêm para
//! o desktop: como no web, a mensagem antiga com um deles mostra o quadro "Figurinha".

/// Uma figurinha do catálogo: o identificador `pacote/nome` e o nome em português.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Figurinha {
    pub id: &'static str,
    pub nome: &'static str,
}

/// O crédito que a licença de um pacote de terceiros pede, mostrado no seletor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreditoFigurinhas {
    pub texto: &'static str,
    pub link: &'static str,
}

/// Um pacote de figurinhas (W `PacoteFigurinhas`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacoteFigurinhas {
    pub id: &'static str,
    pub nome: &'static str,
    pub credito: Option<CreditoFigurinhas>,
    pub figurinhas: &'static [Figurinha],
}

/// A pasta das animações dentro do projeto do app (o `assets/` vai inteiro no executável). Fora
/// do `assets/lottie/`, que é da IDE do Aylis: o "Gerar código" apaga de lá as animações que nenhum
/// form ou código cita como `"noto:nome"`.
pub const PASTA_DAS_FIGURINHAS: &str = "assets/figurinhas";

/// O tamanho da figurinha na bolha (W `BolhaFigurinha.vue`, `:tamanho="160"`).
pub const TAMANHO_NA_BOLHA: f32 = 160.0;

/// O tamanho da figurinha no seletor (W `EmojiPicker.vue`, `:tamanho="64"`).
pub const TAMANHO_NO_SELETOR: f32 = 64.0;

const fn f(id: &'static str, nome: &'static str) -> Figurinha {
    Figurinha { id, nome }
}

/// As 55 do "Noto", na ordem do seletor do web (`utils/figurinhasNoto.ts`).
const NOTO: &[Figurinha] = &[
    f("noto/chorando-de-rir", "Chorando de rir"),
    f("noto/rolando-de-rir", "Rolando de rir"),
    f("noto/sorriso", "Sorriso"),
    f("noto/ufa", "Ufa"),
    f("noto/piscadinha", "Piscadinha"),
    f("noto/apaixonado", "Apaixonado"),
    f("noto/cheio-de-amor", "Cheio de amor"),
    f("noto/beijinho", "Beijinho"),
    f("noto/legal", "Legal"),
    f("noto/deslumbrado", "Deslumbrado"),
    f("noto/festejando", "Festejando"),
    f("noto/abraco", "Abraço"),
    f("noto/ops", "Ops"),
    f("noto/pensando", "Pensando"),
    f("noto/desconfiado", "Desconfiado"),
    f("noto/revirando-os-olhos", "Revirando os olhos"),
    f("noto/de-cabeca-para-baixo", "De cabeça para baixo"),
    f("noto/envergonhado", "Envergonhado"),
    f("noto/por-favorzinho", "Por favorzinho"),
    f("noto/triste", "Triste"),
    f("noto/chorando", "Chorando"),
    f("noto/bravo", "Bravo"),
    f("noto/assustado", "Assustado"),
    f("noto/cabeca-explodindo", "Cabeça explodindo"),
    f("noto/bocejando", "Bocejando"),
    f("noto/dormindo", "Dormindo"),
    f("noto/doente", "Doente"),
    f("noto/morri", "Morri"),
    f("noto/palhaco", "Palhaço"),
    f("noto/fantasma", "Fantasma"),
    f("noto/joinha", "Joinha"),
    f("noto/negativo", "Negativo"),
    f("noto/palmas", "Palmas"),
    f("noto/aleluia", "Aleluia"),
    f("noto/por-favor", "Por favor"),
    f("noto/tchau", "Tchau"),
    f("noto/forca", "Força"),
    f("noto/combinado", "Combinado"),
    f("noto/paz", "Paz"),
    f("noto/de-olho", "De olho"),
    f("noto/coracao", "Coração"),
    f("noto/coracao-partido", "Coração partido"),
    f("noto/fogo", "Fogo"),
    f("noto/cem", "Cem"),
    f("noto/brilhos", "Brilhos"),
    f("noto/festa", "Festa"),
    f("noto/confete", "Confete"),
    f("noto/presente", "Presente"),
    f("noto/bolo", "Bolo"),
    f("noto/foguete", "Foguete"),
    f("noto/ideia", "Ideia"),
    f("noto/raio", "Raio"),
    f("noto/arco-iris", "Arco-íris"),
    f("noto/cafe", "Café"),
    f("noto/brinde", "Brinde"),
];

/// O pacote "Noto" (W `PACOTE_NOTO`), com o crédito da licença (S5).
pub const PACOTE_NOTO: PacoteFigurinhas = PacoteFigurinhas {
    id: "noto",
    nome: "Noto",
    credito: Some(CreditoFigurinhas {
        texto: "Animated Noto Emoji © Google, CC BY 4.0",
        link: "https://creativecommons.org/licenses/by/4.0/",
    }),
    figurinhas: NOTO,
};

/// Os pacotes do seletor: só o "Noto", como no web desde o `d202c06`.
pub const PACOTES_FIGURINHAS: &[PacoteFigurinhas] = &[PACOTE_NOTO];

/// As figurinhas do seletor, na ordem dele (os pacotes um depois do outro).
pub fn figurinhas_do_seletor() -> impl Iterator<Item = &'static Figurinha> {
    PACOTES_FIGURINHAS.iter().flat_map(|p| p.figurinhas.iter())
}

/// A figurinha do catálogo com o identificador `id`; a desconhecida (um pacote antigo, um nome
/// novo de outra versão) é `None`.
pub fn figurinha(id: &str) -> Option<&'static Figurinha> {
    figurinhas_do_seletor().find(|f| f.id == id)
}

/// O nome da figurinha (a dica e o nome acessível); a desconhecida é `None` (a tela diz
/// "Figurinha", como o `nomeFigurinha` do web).
pub fn nome_da_figurinha(id: &str) -> Option<&'static str> {
    figurinha(id).map(|f| f.nome)
}

/// O caminho da animação no projeto (`assets/figurinhas/noto/fogo.json`), o `source` do `Lottie`.
/// Só para o que está no catálogo: o conteúdo vem de outra pessoa e não pode apontar para fora da
/// pasta (`../`) nem para outro arquivo do app.
pub fn caminho_da_figurinha(id: &str) -> Option<String> {
    figurinha(id).map(|f| format!("{PASTA_DAS_FIGURINHAS}/{}.json", f.id))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_seletor_tem_so_o_pacote_noto_do_web_55_com_o_credito_da_licenca() {
        let pacotes: Vec<(&str, usize)> = PACOTES_FIGURINHAS.iter().map(|p| (p.id, p.figurinhas.len())).collect();
        assert_eq!(pacotes, vec![("noto", 55)]);
        assert_eq!(
            PACOTE_NOTO.credito.map(|c| c.texto),
            Some("Animated Noto Emoji © Google, CC BY 4.0")
        );
        assert_eq!(
            PACOTE_NOTO.credito.map(|c| c.link),
            Some("https://creativecommons.org/licenses/by/4.0/")
        );
        assert_eq!(
            PACOTE_NOTO.figurinhas.first(),
            Some(&f("noto/chorando-de-rir", "Chorando de rir"))
        );
        assert_eq!(PACOTE_NOTO.figurinhas.last(), Some(&f("noto/brinde", "Brinde")));
    }

    #[test]
    fn os_identificadores_sao_unicos_e_todos_do_pacote_noto() {
        let mut ids: Vec<&str> = figurinhas_do_seletor().map(|f| f.id).collect();
        assert_eq!(ids.len(), 55);
        assert!(ids.iter().all(|id| id.starts_with("noto/")));
        // Só letras minúsculas sem acento e o hífen depois do pacote: o nome vira nome de arquivo.
        assert!(
            ids.iter()
                .all(|id| { id["noto/".len()..].chars().all(|c| c.is_ascii_lowercase() || c == '-') })
        );
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 55);
    }

    #[test]
    fn nome_e_caminho_so_para_o_que_esta_no_catalogo() {
        assert_eq!(nome_da_figurinha("noto/arco-iris"), Some("Arco-íris"));
        assert_eq!(
            caminho_da_figurinha("noto/arco-iris").as_deref(),
            Some("assets/figurinhas/noto/arco-iris.json")
        );
        assert_eq!(nome_da_figurinha("noto/abraco"), Some("Abraço"));
        // Os pacotes antigos do web ficam de fora (o quadro "Figurinha", como no web).
        assert_eq!(nome_da_figurinha("basico/coracao"), None);
        assert_eq!(caminho_da_figurinha("rostos/legal"), None);
        assert_eq!(nome_da_figurinha("pacote/novo"), None);
        // O conteúdo vem de outra pessoa: nada de sair da pasta.
        assert_eq!(caminho_da_figurinha("../../forms/chat/chat"), None);
        assert_eq!(caminho_da_figurinha("noto/../../themes/conversa-claro"), None);
        assert_eq!(caminho_da_figurinha(""), None);
        assert_eq!(caminho_da_figurinha("noto/FOGO"), None);
    }
}
