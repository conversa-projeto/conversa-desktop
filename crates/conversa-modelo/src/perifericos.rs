//! Os periféricos de mídia do computador (TODO 8.20, FC-818, CFG-03, DSK-30; W
//! `ProfileSettingsModal.vue`, a aba "Sessão e periféricos" e o `carregarDispositivosMidia`): os
//! microfones, as saídas de áudio e as câmeras, com as etiquetas "Padrão" e "Comunicação" do web
//! (o `deviceId` `default` e `communications` do navegador; aqui, os papéis do Windows), e a
//! **escolha lembrada** de cada tipo (melhoria em relação ao web, que só lista).
//!
//! - **A escolha** ([`PerifericosEscolhidos`]) é o nome do microfone e da saída (o nome é o que o
//!   `aylis-media` abre) e o identificador da câmera; `None` é "o padrão do Windows".
//! - **O escolhido que sumiu** (o fone desligado, a câmera USB tirada) dá lugar ao padrão, sem
//!   esquecer a escolha: ele volta a valer quando aparecer de novo ([`PerifericosEscolhidos::para_abrir`]).
//! - **A lista da tela** ([`linhas_da_lista`]) tem, por tipo, o título, a opção "Padrão do Windows" e
//!   os periféricos, com a marca do escolhido.
//!
//! Quem lista é o app (o `aylis-media` e os papéis do `conversa-sistema`); quem guarda é o
//! `PerifericosRepositorio` do `conversa-dados`; quem abre é a gravação (4.9), a câmera (4.24), os
//! sons (5.2) e, quando a mídia real existir, a chamada (6.14).

/// O tipo do periférico, na ordem da tela (a do web: microfone, câmera e saída aparecem como o
/// navegador lista; aqui, agrupados).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TipoDePeriferico {
    Microfone,
    Saida,
    Camera,
}

impl TipoDePeriferico {
    /// Todos, na ordem da tela.
    pub const TODOS: [TipoDePeriferico; 3] = [Self::Microfone, Self::Saida, Self::Camera];
}

/// A etiqueta do web: "Padrão" (o `default`) vence a "Comunicação" (o `communications`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Etiqueta {
    Padrao,
    Comunicacao,
}

/// Um periférico ligado ao computador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Periferico {
    pub tipo: TipoDePeriferico,
    /// O que guarda a escolha e abre o periférico: o nome, no áudio; o identificador, na câmera.
    pub id: String,
    /// O nome para a pessoa.
    pub nome: String,
    /// O padrão do Windows (o "Padrão" do web).
    pub padrao: bool,
    /// O de comunicação do Windows (o "Comunicação" do web).
    pub comunicacao: bool,
}

impl Periferico {
    /// A etiqueta da linha (a do web: uma só, a "Padrão" primeiro).
    pub fn etiqueta(&self) -> Option<Etiqueta> {
        if self.padrao {
            Some(Etiqueta::Padrao)
        } else if self.comunicacao {
            Some(Etiqueta::Comunicacao)
        } else {
            None
        }
    }
}

/// Os papéis do Windows (o padrão e o de comunicação de cada sentido), pelo nome do periférico:
/// o `aylis-media` não diz o padrão da entrada nem o de comunicação (IR-128). `None`: o Windows não
/// disse (nenhum, ou outro sistema).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PapeisDoWindows {
    pub microfone_padrao: Option<String>,
    pub microfone_comunicacao: Option<String>,
    pub saida_padrao: Option<String>,
    pub saida_comunicacao: Option<String>,
}

/// Uma câmera da lista do sistema (o identificador e o nome).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraListada {
    pub id: String,
    pub nome: String,
}

/// Monta a lista dos periféricos: os `microfones` e as `saidas` pelo nome (o que o `aylis-media`
/// lista), com os `papeis` do Windows, e as `cameras` (a primeira é a padrão, como a câmera do
/// `CameraView` sem escolha). O mesmo nome duas vezes fica uma vez só; nome vazio não entra.
pub fn montar_a_lista(
    microfones: &[String],
    saidas: &[String],
    saida_padrao_do_sistema: Option<&str>,
    cameras: &[CameraListada],
    papeis: &PapeisDoWindows,
) -> Vec<Periferico> {
    let mut lista = Vec::new();
    let mut audio = |tipo, nomes: &[String], padrao: Option<&str>, comunicacao: Option<&str>| {
        let mut vistos: Vec<&str> = Vec::new();
        for nome in nomes {
            let nome = nome.trim();
            if nome.is_empty() || vistos.contains(&nome) {
                continue;
            }
            vistos.push(nome);
            lista.push(Periferico {
                tipo,
                id: nome.to_owned(),
                nome: nome.to_owned(),
                padrao: padrao == Some(nome),
                comunicacao: comunicacao == Some(nome),
            });
        }
    };
    audio(
        TipoDePeriferico::Microfone,
        microfones,
        papeis.microfone_padrao.as_deref(),
        papeis.microfone_comunicacao.as_deref(),
    );
    audio(
        TipoDePeriferico::Saida,
        saidas,
        papeis.saida_padrao.as_deref().or(saida_padrao_do_sistema),
        papeis.saida_comunicacao.as_deref(),
    );
    let mut vistas: Vec<&str> = Vec::new();
    for camera in cameras {
        if camera.id.is_empty() || vistas.contains(&camera.id.as_str()) {
            continue;
        }
        vistas.push(&camera.id);
        let nome = if camera.nome.trim().is_empty() {
            camera.id.clone()
        } else {
            camera.nome.trim().to_owned()
        };
        lista.push(Periferico {
            tipo: TipoDePeriferico::Camera,
            id: camera.id.clone(),
            nome,
            padrao: vistas.len() == 1,
            comunicacao: false,
        });
    }
    lista
}

/// A escolha de cada tipo. `None`: o padrão do Windows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PerifericosEscolhidos {
    /// O nome do microfone.
    pub microfone: Option<String>,
    /// O nome da saída de áudio (a dos sons, dos áudios e da chamada).
    pub saida: Option<String>,
    /// O identificador da câmera.
    pub camera: Option<String>,
}

impl PerifericosEscolhidos {
    /// A escolha do `tipo`.
    pub fn de(&self, tipo: TipoDePeriferico) -> Option<&str> {
        match tipo {
            TipoDePeriferico::Microfone => self.microfone.as_deref(),
            TipoDePeriferico::Saida => self.saida.as_deref(),
            TipoDePeriferico::Camera => self.camera.as_deref(),
        }
    }

    /// Troca a escolha do `tipo` (`None` ou vazio: o padrão).
    pub fn escolher(&mut self, tipo: TipoDePeriferico, id: Option<String>) {
        let id = id.filter(|id| !id.trim().is_empty());
        match tipo {
            TipoDePeriferico::Microfone => self.microfone = id,
            TipoDePeriferico::Saida => self.saida = id,
            TipoDePeriferico::Camera => self.camera = id,
        }
    }

    /// O que abrir no `tipo`, com os `presentes` (os identificadores ligados agora): o escolhido,
    /// se está ligado; senão (ou sem escolha), `None`, o padrão do Windows. A escolha não se perde.
    pub fn para_abrir<'a>(
        &self,
        tipo: TipoDePeriferico,
        presentes: impl IntoIterator<Item = &'a str>,
    ) -> Option<String> {
        let escolhido = self.de(tipo)?;
        presentes
            .into_iter()
            .any(|id| id == escolhido)
            .then(|| escolhido.to_owned())
    }
}

/// Uma linha da lista da tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinhaDePeriferico {
    /// O título do tipo ("Microfones", "Saídas de áudio", "Câmeras").
    Titulo(TipoDePeriferico),
    /// "Padrão do Windows": a escolha `None`.
    PadraoDoWindows { tipo: TipoDePeriferico, escolhido: bool },
    /// Um periférico (o índice na lista), escolhido ou não.
    Periferico { indice: usize, escolhido: bool },
    /// O tipo sem nenhum ligado.
    Nenhum(TipoDePeriferico),
    /// O escolhido que não está ligado agora (vale o padrão até ele voltar).
    Ausente { tipo: TipoDePeriferico, id: String },
}

/// As linhas da tela: por tipo, o título, o "Padrão do Windows" (marcado sem escolha, ou com o
/// escolhido ausente, que vale o padrão), os periféricos (o escolhido marcado) e, com o escolhido
/// ausente, a linha dele. Sem nenhum periférico do tipo, o "Nenhum".
pub fn linhas_da_lista(lista: &[Periferico], escolha: &PerifericosEscolhidos) -> Vec<LinhaDePeriferico> {
    let mut linhas = Vec::new();
    for tipo in TipoDePeriferico::TODOS {
        linhas.push(LinhaDePeriferico::Titulo(tipo));
        let do_tipo: Vec<(usize, &Periferico)> = lista.iter().enumerate().filter(|(_, p)| p.tipo == tipo).collect();
        let escolhido = escolha.de(tipo);
        let presente = escolhido.is_some_and(|id| do_tipo.iter().any(|(_, p)| p.id == id));
        linhas.push(LinhaDePeriferico::PadraoDoWindows {
            tipo,
            escolhido: !presente,
        });
        if do_tipo.is_empty() {
            linhas.push(LinhaDePeriferico::Nenhum(tipo));
        }
        for (indice, periferico) in do_tipo {
            linhas.push(LinhaDePeriferico::Periferico {
                indice,
                escolhido: escolhido == Some(periferico.id.as_str()),
            });
        }
        if let (Some(id), false) = (escolhido, presente) {
            linhas.push(LinhaDePeriferico::Ausente {
                tipo,
                id: id.to_owned(),
            });
        }
    }
    linhas
}

#[cfg(test)]
mod testes {
    use super::*;

    fn nomes(n: &[&str]) -> Vec<String> {
        n.iter().map(|s| (*s).to_owned()).collect()
    }

    fn papeis() -> PapeisDoWindows {
        PapeisDoWindows {
            microfone_padrao: Some("Microfone (Realtek)".into()),
            microfone_comunicacao: Some("Fone USB".into()),
            saida_padrao: Some("Alto-falantes".into()),
            saida_comunicacao: Some("Alto-falantes".into()),
        }
    }

    fn lista() -> Vec<Periferico> {
        montar_a_lista(
            &nomes(&["Microfone (Realtek)", "Fone USB", "Fone USB", " "]),
            &nomes(&["Alto-falantes", "Fone USB"]),
            None,
            &[
                CameraListada {
                    id: "\\\\?\\usb#cam1".into(),
                    nome: "Webcam HD".into(),
                },
                CameraListada {
                    id: "\\\\?\\usb#cam2".into(),
                    nome: String::new(),
                },
            ],
            &papeis(),
        )
    }

    #[test]
    fn a_lista_marca_os_papeis_do_windows_com_a_etiqueta_do_web() {
        let lista = lista();
        let resumo: Vec<(TipoDePeriferico, &str, Option<Etiqueta>)> =
            lista.iter().map(|p| (p.tipo, p.nome.as_str(), p.etiqueta())).collect();
        assert_eq!(
            resumo,
            [
                (
                    TipoDePeriferico::Microfone,
                    "Microfone (Realtek)",
                    Some(Etiqueta::Padrao)
                ),
                (TipoDePeriferico::Microfone, "Fone USB", Some(Etiqueta::Comunicacao)),
                // O padrão e o de comunicação ao mesmo tempo: a "Padrão", como o web.
                (TipoDePeriferico::Saida, "Alto-falantes", Some(Etiqueta::Padrao)),
                (TipoDePeriferico::Saida, "Fone USB", None),
                (TipoDePeriferico::Camera, "Webcam HD", Some(Etiqueta::Padrao)),
                // Sem o nome, o identificador.
                (TipoDePeriferico::Camera, "\\\\?\\usb#cam2", None),
            ]
        );
        assert!(lista[2].comunicacao, "a saída tem os dois papéis");
    }

    #[test]
    fn sem_o_papel_do_windows_a_saida_usa_a_padrao_do_aylis() {
        let lista = montar_a_lista(
            &[],
            &nomes(&["Alto-falantes", "Fone"]),
            Some("Fone"),
            &[],
            &PapeisDoWindows::default(),
        );
        assert_eq!(
            lista.iter().map(|p| (p.nome.as_str(), p.padrao)).collect::<Vec<_>>(),
            [("Alto-falantes", false), ("Fone", true)]
        );
    }

    #[test]
    fn o_escolhido_que_sumiu_abre_o_padrao_sem_perder_a_escolha() {
        let mut escolha = PerifericosEscolhidos::default();
        assert_eq!(escolha.para_abrir(TipoDePeriferico::Microfone, ["Fone USB"]), None);
        escolha.escolher(TipoDePeriferico::Microfone, Some("Fone USB".into()));
        assert_eq!(
            escolha.para_abrir(TipoDePeriferico::Microfone, ["Microfone", "Fone USB"]),
            Some("Fone USB".into())
        );
        assert_eq!(escolha.para_abrir(TipoDePeriferico::Microfone, ["Microfone"]), None);
        assert_eq!(escolha.microfone.as_deref(), Some("Fone USB"), "a escolha fica");
        assert_eq!(
            escolha.para_abrir(TipoDePeriferico::Saida, ["Fone USB"]),
            None,
            "cada tipo a sua"
        );
        escolha.escolher(TipoDePeriferico::Microfone, Some("  ".into()));
        assert_eq!(escolha.microfone, None, "vazio é o padrão");
        escolha.escolher(TipoDePeriferico::Camera, Some("cam".into()));
        escolha.escolher(TipoDePeriferico::Saida, Some("Fone".into()));
        assert_eq!(
            (
                escolha.de(TipoDePeriferico::Camera),
                escolha.de(TipoDePeriferico::Saida)
            ),
            (Some("cam"), Some("Fone"))
        );
    }

    #[test]
    fn as_linhas_tem_o_titulo_o_padrao_e_o_escolhido_marcado() {
        let lista = lista();
        let escolha = PerifericosEscolhidos {
            microfone: Some("Fone USB".into()),
            saida: Some("Caixa Bluetooth".into()),
            camera: None,
        };
        let linhas = linhas_da_lista(&lista, &escolha);
        use LinhaDePeriferico as L;
        use TipoDePeriferico as T;
        assert_eq!(
            linhas,
            [
                L::Titulo(T::Microfone),
                L::PadraoDoWindows {
                    tipo: T::Microfone,
                    escolhido: false
                },
                L::Periferico {
                    indice: 0,
                    escolhido: false
                },
                L::Periferico {
                    indice: 1,
                    escolhido: true
                },
                L::Titulo(T::Saida),
                // O escolhido ausente: vale o padrão, e a linha dele fica no fim.
                L::PadraoDoWindows {
                    tipo: T::Saida,
                    escolhido: true
                },
                L::Periferico {
                    indice: 2,
                    escolhido: false
                },
                L::Periferico {
                    indice: 3,
                    escolhido: false
                },
                L::Ausente {
                    tipo: T::Saida,
                    id: "Caixa Bluetooth".into()
                },
                L::Titulo(T::Camera),
                L::PadraoDoWindows {
                    tipo: T::Camera,
                    escolhido: true
                },
                L::Periferico {
                    indice: 4,
                    escolhido: false
                },
                L::Periferico {
                    indice: 5,
                    escolhido: false
                },
            ]
        );
        let vazia = linhas_da_lista(&[], &PerifericosEscolhidos::default());
        assert_eq!(vazia.len(), 9, "título, padrão e nenhum, por tipo");
        assert!(vazia.contains(&L::Nenhum(T::Camera)));
    }
}
