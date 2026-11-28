//! O serviço de notificações do app no lugar do do Aylis (TODO 5.2 e 5.3; o contorno da IR-19): o
//! `Notification` do Aylis continua sendo quem mostra (as propriedades, o `show`, o `cancel`, o
//! `on_click` e o `on_action`), e o toast sai pelo `conversa_sistema::toast`, que manda o
//! `<audio silent="true"/>` na prioridade baixa (o som é o do app, 5.2). O Aylis só põe o serviço
//! dele quando não há nenhum: o `main` põe este antes do `app.run()` ([`usar_os_toasts_do_sistema`]).
//! Os testes põem este com um `ToastsDoSistema` falso; nenhum mostra toast de verdade.
//!
//! **A ativação por protocolo (CON-12; o contorno da IR-19 para o app fechado):** o toast de
//! conversa (o número acima da `BASE_DOS_TOASTS`) sai com o link `conversa://conversa/<id>` no
//! clique do corpo e no "Responder" (o `activationType="protocol"`). O Windows abre o link pelo
//! protocolo do app (5.8): fechado, o app começa com ele (o `usar_os_argumentos`, que espera a
//! lista); aberto, a segunda instância o repassa (o `abrir_de_novo`, pela instância única da
//! 1.17), e a conversa abre pelo mesmo caminho do link. O "Marcar como lida" fica no
//! `activationType="foreground"` (o `Activated`, só com o app aberto). Se o `Activated` também
//! chegar com o link, ele é ignorado (o `entregar`): a conversa abre uma vez só, pelo link.

use aylis::core::platform::{NotificationPriority, NotificationService, SystemNotification};
use aylis::core::{ComponentId, EventArgs, Poster, Ui};
use conversa_sistema::protocolo::{LeituraDoLink, ler_link, link_da_conversa};
use conversa_sistema::toast::{AoTocar, CLIQUE, PedidoDeToast, ToastsDoSistema};

use super::{ACAO_RESPONDER, conversa_do_toast};

/// O serviço de notificações do app: o `SystemNotification` do Aylis vira o [`PedidoDeToast`], e o
/// toque volta à tela pelo `Poster`, como no Aylis.
pub struct ToastsEmSilencio {
    sistema: Box<dyn ToastsDoSistema>,
    poster: Poster,
}

impl ToastsEmSilencio {
    pub fn novo(sistema: Box<dyn ToastsDoSistema>, poster: Poster) -> Self {
        Self { sistema, poster }
    }
}

/// Põe os toasts do sistema no lugar dos do Aylis (no Windows; nos outros, fica o do Aylis).
pub fn usar_os_toasts_do_sistema(ui: &mut Ui) {
    if let Some(sistema) = conversa_sistema::toast::do_sistema() {
        let servico = ToastsEmSilencio::novo(sistema, ui.poster());
        ui.services_mut().notifications = Some(Box::new(servico));
    }
}

/// O pedido do sistema para a notificação do Aylis: a prioridade baixa vai em silêncio, e o toast
/// de conversa abre pelo link (o clique e o "Responder").
pub fn pedido_de(n: &SystemNotification) -> PedidoDeToast {
    let link = conversa_do_toast(n.id).and_then(link_da_conversa);
    let acoes_pelo_link = if link.is_some() {
        vec![ACAO_RESPONDER.to_owned()]
    } else {
        Vec::new()
    };
    PedidoDeToast {
        link,
        acoes_pelo_link,
        app_id: n.app_id.clone(),
        app_name: n.app_name.clone(),
        titulo: n.title.clone(),
        corpo: n.body.clone(),
        imagem: (!n.image.is_empty()).then(|| n.image.clone().into()),
        imagem_png: n.image_png.clone(),
        imagem_grande: n.big_image,
        etiqueta: n.id,
        acoes: n.actions.clone(),
        silencioso: n.priority == NotificationPriority::Low,
        fixo: n.ongoing,
        progresso: n.progress,
    }
}

/// O toque no toast volta ao componente, como no Aylis: no corpo, o `on_click`; num botão, o
/// `on_action` com o identificador dele. O link do `conversa://` (o toque que vai pelo protocolo,
/// se o Windows também o mandar ao `Activated`) fica de fora: quem abre é o link, uma vez só.
fn entregar(ui: &mut Ui, componente: ComponentId, argumentos: &str) {
    if ler_link(argumentos) != LeituraDoLink::NaoE {
        tracing::debug!("o toque do toast vai pelo protocolo: o link abre a conversa");
        return;
    }
    if argumentos.is_empty() || argumentos == CLIQUE {
        ui.fire(componente, "on_click", &EventArgs::None);
    } else {
        ui.fire(componente, "on_action", &EventArgs::Text(argumentos.to_owned()));
    }
    ui.process_events();
}

impl NotificationService for ToastsEmSilencio {
    fn notify(&mut self, notificacao: &SystemNotification) -> Result<(), String> {
        let ao_tocar = notificacao.component.map(|componente| {
            let poster = self.poster.clone();
            Box::new(move |argumentos: String| {
                poster.post(move |ui| entregar(ui, componente, &argumentos));
            }) as AoTocar
        });
        self.sistema.mostrar(&pedido_de(notificacao), ao_tocar)
    }

    fn cancel(&mut self, id: u32) -> Result<(), String> {
        self.sistema.esconder(id)
    }
}
