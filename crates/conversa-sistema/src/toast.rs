//! O toast do Windows com o som do app (TODO 5.2 e 5.3, FC-603, FC-613; o contorno da IR-19): o
//! XML do toast como o do Aylis (`aylis-platform-winit`, `notify.rs`), mais o
//! `<audio silent="true"/>` quando o pedido é [`PedidoDeToast::silencioso`]. O Aylis não manda o
//! `<audio>` (o `priority: low` do `Notification` não chega ao XML), e o toast tocaria o som do
//! Windows junto com o do app (5.2). O app põe este serviço no lugar do do Aylis antes do
//! `app.run()` (o Aylis só põe o dele quando não há nenhum), atrás do *trait* [`ToastsDoSistema`];
//! nos testes, um falso (nenhum teste mostra toast de verdade).
//!
//! - **O nome** que aparece no toast vem do AppUserModelID registrado para o usuário
//!   (`HKCU\Software\Classes\AppUserModelId\<id>`, com o `DisplayName`), na primeira vez, como o
//!   Aylis faz (o instalador também registra, Etapa 9).
//! - **A imagem** é um arquivo: o toast só lê PNG, JPEG e GIF, e pela extensão. O arquivo sem
//!   extensão (o do cache de anexos) vai para uma cópia temporária com a extensão do tipo de
//!   verdade (pelos primeiros bytes); o que não é desses tipos (o WebP) fica de fora, e o toast sai
//!   com o ícone do app (sem a imagem, em vez de não sair).
//! - **O toque** (no corpo ou num botão) chega ao `ao_tocar` com os argumentos: [`CLIQUE`] no
//!   corpo, o identificador da ação num botão.
//! - **A ativação por protocolo** (CON-12; o resto da IR-19 sem o ativador COM): com o
//!   [`PedidoDeToast::link`], o corpo e os botões de [`PedidoDeToast::acoes_pelo_link`] saem com o
//!   `activationType="protocol"` e o link (`conversa://conversa/<id>`) no `launch` e no
//!   `arguments`. O Windows abre o link pelo protocolo registrado (5.8): com o app fechado, ele
//!   começa com o link no argumento; com o app aberto, a segunda instância o repassa à primeira
//!   (1.17). O app desktop sem pacote não precisa do ativador COM para isso; os outros botões
//!   (`activationType="foreground"`) só chegam ao `ao_tocar` com o app aberto.
//! - **O ativador COM** (IR-19, resolvida no app; CON-12, DSK-05): os botões de
//!   [`PedidoDeToast::acoes_em_segundo_plano`] saem com o `activationType="background"` e os
//!   argumentos deles, e o [`PedidoDeToast::campo_de_texto`] vira o `<input>` (o botão do
//!   [`PedidoDeToast::acao_do_campo`] fica ao lado dele, com o `hint-inputId`). Esses toques não
//!   passam pelo `ao_tocar`: chegam ao [`crate::ativador`], também com o app fechado.
//!
//! Nada de título nem de corpo no registro: só a etiqueta.

use std::path::PathBuf;

/// O argumento do toque no corpo do toast.
pub const CLIQUE: &str = "clique";

/// Quem recebe o toque no toast (de qualquer thread): os argumentos dele.
pub type AoTocar = Box<dyn Fn(String) + Send + Sync + 'static>;

/// Um toast a mostrar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PedidoDeToast {
    /// O AppUserModelID de quem notifica (o do processo, `Conversa.Desktop`).
    pub app_id: String,
    /// O nome que aparece no toast.
    pub app_name: String,
    pub titulo: String,
    pub corpo: String,
    /// A imagem, num arquivo; `None`: o ícone do app.
    pub imagem: Option<PathBuf>,
    /// A imagem já lida (um asset do app, PNG); vence a [`imagem`](Self::imagem).
    pub imagem_png: Vec<u8>,
    /// A imagem grande, embaixo do texto, em vez da miniatura ao lado.
    pub imagem_grande: bool,
    /// Identifica o toast: mostrar de novo com a mesma etiqueta troca o anterior.
    pub etiqueta: u32,
    /// Os botões: (identificador, texto).
    pub acoes: Vec<(String, String)>,
    /// O link que o clique no corpo abre pelo protocolo (`conversa://conversa/<id>`); `None`: o
    /// clique chega ao `ao_tocar` com o [`CLIQUE`], só com o app aberto.
    pub link: Option<String>,
    /// Os botões (pelo identificador) que abrem o [`link`](Self::link) pelo protocolo, como o
    /// clique no corpo; sem o link, ficam como os outros.
    pub acoes_pelo_link: Vec<String>,
    /// O campo de texto do toast (o `<input type="text">`, antes dos botões): (identificador,
    /// dica). O valor chega pelo ativador COM ([`crate::ativador`]).
    pub campo_de_texto: Option<(String, String)>,
    /// Os botões que vão em segundo plano pelo ativador COM (o `activationType="background"`):
    /// (identificador do botão, argumentos que ele leva). Vencem o [`acoes_pelo_link`](Self::acoes_pelo_link).
    pub acoes_em_segundo_plano: Vec<(String, String)>,
    /// O botão ao lado do campo (o `hint-inputId`), pelo identificador.
    pub acao_do_campo: Option<String>,
    /// Sem o som do Windows (o app toca o dele).
    pub silencioso: bool,
    /// Fica na tela até a pessoa tirar.
    pub fixo: bool,
    /// A barra de progresso, de 0 a 1.
    pub progresso: Option<f32>,
}

/// Quem mostra e tira os toasts.
pub trait ToastsDoSistema {
    /// Mostra o `pedido` (troca o da mesma etiqueta); o toque vai ao `ao_tocar`.
    fn mostrar(&mut self, pedido: &PedidoDeToast, ao_tocar: Option<AoTocar>) -> Result<(), String>;
    /// Tira o toast da etiqueta (da tela e da central de notificações).
    fn esconder(&mut self, etiqueta: u32) -> Result<(), String>;
}

/// O do sistema: os toasts do Windows; nos outros, nenhum (fica o do Aylis).
pub fn do_sistema() -> Option<Box<dyn ToastsDoSistema>> {
    #[cfg(windows)]
    {
        Some(Box::new(imp::ToastsDoWindows::default()))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// A extensão do tipo de imagem pelos primeiros bytes, se é um que o toast lê (PNG, JPEG, GIF).
pub fn extensao_da_imagem(cabeca: &[u8]) -> Option<&'static str> {
    if cabeca.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if cabeca.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if cabeca.starts_with(b"GIF87a") || cabeca.starts_with(b"GIF89a") {
        Some("gif")
    } else {
        None
    }
}

/// O XML do toast (`ToastGeneric`), com a imagem já num arquivo que o toast lê
/// (`imagem`, o caminho absoluto) e, no silencioso, o `<audio silent="true"/>`. Com o link, o
/// corpo e os botões que o abrem vão pelo protocolo (o `activationType="protocol"`).
pub fn xml_do_toast(pedido: &PedidoDeToast, imagem: Option<&str>) -> String {
    let imagem = imagem.map_or_else(String::new, |caminho| {
        let colocacao = if pedido.imagem_grande {
            r#"placement="hero""#
        } else {
            r#"placement="appLogoOverride" hint-crop="circle""#
        };
        let uri = caminho.trim_start_matches(r"\\?\").replace('\\', "/");
        format!(r#"<image {colocacao} src="file:///{}"/>"#, escapar(&uri))
    });
    let progresso = pedido.progresso.map_or_else(String::new, |p| {
        let p = p.clamp(0.0, 1.0);
        format!(
            r#"<progress value="{p:.3}" status="{}"/>"#,
            escapar(&format!("{:.0}%", p * 100.0))
        )
    });
    let acoes: String = pedido
        .acoes
        .iter()
        .map(|(id, texto)| {
            let em_segundo_plano = pedido
                .acoes_em_segundo_plano
                .iter()
                .find(|(acao, _)| acao == id)
                .map(|(_, argumentos)| argumentos.as_str());
            let (argumentos, ativacao) = match (em_segundo_plano, &pedido.link) {
                (Some(argumentos), _) => (argumentos, "background"),
                (None, Some(link)) if pedido.acoes_pelo_link.contains(id) => (link.as_str(), "protocol"),
                _ => (id.as_str(), "foreground"),
            };
            let campo = match (&pedido.campo_de_texto, &pedido.acao_do_campo) {
                (Some((campo, _)), Some(acao)) if acao == id => format!(r#" hint-inputId="{}""#, escapar(campo)),
                _ => String::new(),
            };
            format!(
                r#"<action content="{}" arguments="{}" activationType="{ativacao}"{campo}/>"#,
                escapar(texto),
                escapar(argumentos)
            )
        })
        .collect();
    let campo = pedido.campo_de_texto.as_ref().map_or_else(String::new, |(id, dica)| {
        format!(
            r#"<input id="{}" type="text" placeHolderContent="{}"/>"#,
            escapar(id),
            escapar(dica)
        )
    });
    let acoes = if acoes.is_empty() && campo.is_empty() {
        acoes
    } else {
        format!("<actions>{campo}{acoes}</actions>")
    };
    let cenario = if pedido.fixo { r#" scenario="reminder""# } else { "" };
    let audio = if pedido.silencioso {
        r#"<audio silent="true"/>"#
    } else {
        ""
    };
    let inicio = match &pedido.link {
        Some(link) => format!(r#"launch="{}" activationType="protocol""#, escapar(link)),
        None => format!(r#"launch="{CLIQUE}""#),
    };
    format!(
        r#"<toast {inicio}{cenario}><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text>{imagem}{progresso}</binding></visual>{acoes}{audio}</toast>"#,
        escapar(&pedido.titulo),
        escapar(&pedido.corpo)
    )
}

fn escapar(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(windows)]
mod imp {
    use std::collections::{HashMap, HashSet};
    use std::io::Read;
    use std::path::{Path, PathBuf};

    use windows::Data::Xml::Dom::XmlDocument;
    use windows::Foundation::TypedEventHandler;
    use windows::UI::Notifications::{ToastActivatedEventArgs, ToastNotification, ToastNotificationManager};
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW,
        RegSetValueExW,
    };
    use windows::core::{HSTRING, IInspectable, Interface, PCWSTR};

    use super::{AoTocar, PedidoDeToast, ToastsDoSistema, extensao_da_imagem, xml_do_toast};

    /// Os toasts do Windows (WinRT `ToastNotificationManager`).
    #[derive(Default)]
    pub(super) struct ToastsDoWindows {
        registrados: HashSet<String>,
        /// Os mostrados, para trocar e tirar pela etiqueta, com a cópia temporária da imagem.
        mostrados: HashMap<u32, (ToastNotification, Option<PathBuf>)>,
        app_id: String,
    }

    fn erro(e: windows::core::Error) -> String {
        format!("toast: {}", e.message())
    }

    /// Registra o AppUserModelID (o nome que aparece no toast) para o usuário atual.
    fn registrar(app_id: &str, app_name: &str) -> Result<(), String> {
        let caminho = HSTRING::from(format!("Software\\Classes\\AppUserModelId\\{app_id}"));
        let mut chave = HKEY::default();
        // SAFETY: chamadas do registro com ponteiros válidos durante a chamada; a chave é fechada
        // no fim.
        unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &caminho,
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut chave,
                None,
            )
            .ok()
            .map_err(|e| e.message())?;
            let nome: Vec<u16> = app_name.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = std::slice::from_raw_parts(nome.as_ptr().cast::<u8>(), nome.len() * 2);
            let resultado = RegSetValueExW(chave, &HSTRING::from("DisplayName"), None, REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| e.message());
            let _ = RegCloseKey(chave);
            resultado
        }
    }

    /// A cópia temporária da imagem, com a extensão do tipo dela, ou `None` se ela não é de um
    /// tipo que o toast lê.
    fn copia_da_imagem(etiqueta: u32, original: &Path) -> Option<PathBuf> {
        let mut cabeca = Vec::with_capacity(16);
        std::fs::File::open(original)
            .and_then(|f| f.take(16).read_to_end(&mut cabeca))
            .ok()?;
        let extensao = extensao_da_imagem(&cabeca)?;
        let destino = std::env::temp_dir().join(format!("conversa-toast-{}-{etiqueta}.{extensao}", std::process::id()));
        std::fs::copy(original, &destino).ok()?;
        Some(destino)
    }

    fn apagar(copia: Option<PathBuf>) {
        if let Some(copia) = copia {
            let _ = std::fs::remove_file(copia);
        }
    }

    impl ToastsDoSistema for ToastsDoWindows {
        fn mostrar(&mut self, pedido: &PedidoDeToast, ao_tocar: Option<AoTocar>) -> Result<(), String> {
            if !self.registrados.contains(&pedido.app_id) {
                registrar(&pedido.app_id, &pedido.app_name)?;
                self.registrados.insert(pedido.app_id.clone());
            }
            let copia = if pedido.imagem_png.is_empty() {
                pedido
                    .imagem
                    .as_deref()
                    .and_then(|imagem| copia_da_imagem(pedido.etiqueta, imagem))
            } else {
                let destino =
                    std::env::temp_dir().join(format!("conversa-toast-{}-{}.png", std::process::id(), pedido.etiqueta));
                std::fs::write(&destino, &pedido.imagem_png).map_err(|e| format!("toast: {e}"))?;
                Some(destino)
            };
            let caminho = copia.as_deref().map(|c| {
                std::fs::canonicalize(c)
                    .unwrap_or_else(|_| c.to_path_buf())
                    .display()
                    .to_string()
            });
            let xml = xml_do_toast(pedido, caminho.as_deref());
            let documento = XmlDocument::new().map_err(erro)?;
            documento.LoadXml(&HSTRING::from(xml)).map_err(erro)?;
            let toast = ToastNotification::CreateToastNotification(&documento).map_err(erro)?;
            // A mesma etiqueta troca o anterior.
            toast
                .SetTag(&HSTRING::from(pedido.etiqueta.to_string()))
                .map_err(erro)?;
            if let Some(ao_tocar) = ao_tocar {
                let tratador = TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, argumentos| {
                    let argumentos = argumentos
                        .as_ref()
                        .and_then(|a| a.cast::<ToastActivatedEventArgs>().ok())
                        .and_then(|a| a.Arguments().ok())
                        .map(|s| s.to_string())
                        .unwrap_or_default();
                    ao_tocar(argumentos);
                    Ok(())
                });
                toast.Activated(&tratador).map_err(erro)?;
            }
            let notificador =
                ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(&pedido.app_id)).map_err(erro)?;
            if let Some((anterior, copia_anterior)) = self.mostrados.remove(&pedido.etiqueta) {
                let _ = notificador.Hide(&anterior);
                if copia_anterior != copia {
                    apagar(copia_anterior);
                }
            }
            notificador.Show(&toast).map_err(erro)?;
            self.app_id = pedido.app_id.clone();
            self.mostrados.insert(pedido.etiqueta, (toast, copia));
            Ok(())
        }

        fn esconder(&mut self, etiqueta: u32) -> Result<(), String> {
            let Some((toast, copia)) = self.mostrados.remove(&etiqueta) else {
                return Ok(());
            };
            apagar(copia);
            let notificador =
                ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(&self.app_id)).map_err(erro)?;
            notificador.Hide(&toast).map_err(erro)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pedido() -> PedidoDeToast {
        PedidoDeToast {
            app_id: "Conversa.Desktop".into(),
            app_name: "Conversa".into(),
            titulo: "Bruno Lima · 14:05".into(),
            corpo: "a <b> & \"c\"".into(),
            etiqueta: 1042,
            ..PedidoDeToast::default()
        }
    }

    #[test]
    fn o_silencioso_leva_o_audio_mudo_e_o_outro_nao() {
        let silencioso = PedidoDeToast {
            silencioso: true,
            ..pedido()
        };
        assert!(xml_do_toast(&silencioso, None).ends_with(r#"<audio silent="true"/></toast>"#));
        assert!(!xml_do_toast(&pedido(), None).contains("<audio"));
    }

    #[test]
    fn o_texto_vai_escapado_e_o_clique_no_corpo_tem_o_argumento() {
        let xml = xml_do_toast(&pedido(), None);
        assert!(xml.starts_with(r#"<toast launch="clique"><visual><binding template="ToastGeneric">"#));
        assert!(xml.contains("<text>Bruno Lima · 14:05</text><text>a &lt;b&gt; &amp; &quot;c&quot;</text>"));
        assert!(!xml.contains("<image"));
        assert!(!xml.contains("<actions>"));
    }

    #[test]
    fn as_acoes_e_a_imagem_redonda_ao_lado() {
        let pedido = PedidoDeToast {
            acoes: vec![
                ("lida".into(), "Marcar como lida".into()),
                ("responder".into(), "Responder".into()),
            ],
            silencioso: true,
            ..pedido()
        };
        let xml = xml_do_toast(
            &pedido,
            Some(r"\\?\C:\Users\x\AppData\Local\Temp\conversa-toast-1-1042.png"),
        );
        assert!(xml.contains(
            r#"<image placement="appLogoOverride" hint-crop="circle" src="file:///C:/Users/x/AppData/Local/Temp/conversa-toast-1-1042.png"/>"#
        ));
        assert!(xml.contains(
            r#"<actions><action content="Marcar como lida" arguments="lida" activationType="foreground"/><action content="Responder" arguments="responder" activationType="foreground"/></actions><audio silent="true"/></toast>"#
        ));
    }

    #[test]
    fn a_imagem_grande_o_fixo_e_o_progresso() {
        let pedido = PedidoDeToast {
            imagem_grande: true,
            fixo: true,
            progresso: Some(0.5),
            ..pedido()
        };
        let xml = xml_do_toast(&pedido, Some("C:/x.png"));
        assert!(xml.starts_with(r#"<toast launch="clique" scenario="reminder">"#));
        assert!(xml.contains(r#"<image placement="hero" src="file:///C:/x.png"/>"#));
        assert!(xml.contains(r#"<progress value="0.500" status="50%"/>"#));
    }

    #[test]
    fn com_o_link_o_corpo_e_o_responder_vao_pelo_protocolo_e_o_marcar_como_lida_nao() {
        let pedido = PedidoDeToast {
            acoes: vec![
                ("lida".into(), "Marcar como lida".into()),
                ("responder".into(), "Responder".into()),
            ],
            link: Some("conversa://conversa/42".into()),
            acoes_pelo_link: vec!["responder".into()],
            fixo: true,
            ..pedido()
        };
        let xml = xml_do_toast(&pedido, None);
        assert!(
            xml.starts_with(
                r#"<toast launch="conversa://conversa/42" activationType="protocol" scenario="reminder"><visual>"#
            ),
            "{xml}"
        );
        assert!(
            xml.ends_with(
                r#"<actions><action content="Marcar como lida" arguments="lida" activationType="foreground"/><action content="Responder" arguments="conversa://conversa/42" activationType="protocol"/></actions></toast>"#
            ),
            "{xml}"
        );
        assert!(!xml.contains(CLIQUE), "o corpo não chega pelo `Activated`");
    }

    #[test]
    fn o_link_vai_escapado_e_sem_ele_os_botoes_do_link_ficam_no_app() {
        let com_link = PedidoDeToast {
            acoes: vec![("responder".into(), "Responder".into())],
            link: Some(r#"conversa://conversa/42?mensagem=1&x="<y>""#.into()),
            acoes_pelo_link: vec!["responder".into()],
            ..pedido()
        };
        let xml = xml_do_toast(&com_link, None);
        let escapado = "conversa://conversa/42?mensagem=1&amp;x=&quot;&lt;y&gt;&quot;";
        assert!(
            xml.starts_with(&format!(r#"<toast launch="{escapado}" activationType="protocol">"#)),
            "{xml}"
        );
        assert!(
            xml.contains(&format!(r#"arguments="{escapado}" activationType="protocol""#)),
            "{xml}"
        );
        let sem_link = PedidoDeToast { link: None, ..com_link };
        let xml = xml_do_toast(&sem_link, None);
        assert!(xml.starts_with(r#"<toast launch="clique"><visual>"#), "{xml}");
        assert!(
            xml.contains(r#"arguments="responder" activationType="foreground""#),
            "{xml}"
        );
        assert!(!xml.contains("protocol"), "{xml}");
    }

    #[test]
    fn com_o_ativador_o_campo_vem_antes_e_os_botoes_vao_em_segundo_plano() {
        let pedido = PedidoDeToast {
            acoes: vec![
                ("lida".into(), "Marcar como lida".into()),
                ("responder".into(), "Responder".into()),
            ],
            link: Some("conversa://conversa/42".into()),
            // O segundo plano vence o link.
            acoes_pelo_link: vec!["responder".into()],
            campo_de_texto: Some(("resposta".into(), "Digite uma \"mensagem\"".into())),
            acoes_em_segundo_plano: vec![
                ("lida".into(), "toast;acao=lida;conversa=42".into()),
                ("responder".into(), "toast;acao=responder;conversa=42".into()),
            ],
            acao_do_campo: Some("responder".into()),
            silencioso: true,
            ..pedido()
        };
        let xml = xml_do_toast(&pedido, None);
        assert!(
            xml.starts_with(r#"<toast launch="conversa://conversa/42" activationType="protocol"><visual>"#),
            "o corpo continua pelo protocolo: {xml}"
        );
        assert!(
            xml.ends_with(concat!(
                r#"<actions><input id="resposta" type="text" placeHolderContent="Digite uma &quot;mensagem&quot;"/>"#,
                r#"<action content="Marcar como lida" arguments="toast;acao=lida;conversa=42" activationType="background"/>"#,
                r#"<action content="Responder" arguments="toast;acao=responder;conversa=42" activationType="background" hint-inputId="resposta"/>"#,
                r#"</actions><audio silent="true"/></toast>"#
            )),
            "{xml}"
        );
        assert!(!xml.contains("foreground"), "{xml}");
    }

    #[test]
    fn so_o_campo_sem_botoes_ainda_tem_as_acoes() {
        let pedido = PedidoDeToast {
            campo_de_texto: Some(("resposta".into(), "Digite".into())),
            acao_do_campo: Some("responder".into()),
            ..pedido()
        };
        let xml = xml_do_toast(&pedido, None);
        assert!(
            xml.ends_with(
                r#"<actions><input id="resposta" type="text" placeHolderContent="Digite"/></actions></toast>"#
            ),
            "{xml}"
        );
        assert!(!xml.contains("hint-inputId"), "sem o botão, sem o hint: {xml}");
    }

    #[test]
    fn so_png_jpeg_e_gif_viram_imagem_do_toast() {
        assert_eq!(extensao_da_imagem(b"\x89PNG\r\n\x1a\n...."), Some("png"));
        assert_eq!(extensao_da_imagem(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(extensao_da_imagem(b"GIF89a.."), Some("gif"));
        assert_eq!(extensao_da_imagem(b"RIFF\x10\0\0\0WEBPVP8 "), None);
        assert_eq!(extensao_da_imagem(b""), None);
    }
}
