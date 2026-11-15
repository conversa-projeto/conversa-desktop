//! O serviço de notificações do app no lugar do do Aylis (TODO 5.2 e 5.3; o contorno da IR-19): o
//! `Notification` do Aylis continua sendo quem mostra (as propriedades, o `show`, o `cancel`, o
//! `on_click` e o `on_action`), e o toast sai pelo `conversa_sistema::toast`, que manda o
//! `<audio silent="true"/>` na prioridade baixa (o som é o do app, 5.2). O Aylis só põe o serviço
//! dele quando não há nenhum: o `main` põe este antes do `app.run()` ([`usar_os_toasts_do_sistema`]).
//! Os testes põem este com um `ToastsDoSistema` falso; nenhum mostra toast de verdade.

use aylis::core::platform::{NotificationPriority, NotificationService, SystemNotification};
use aylis::core::{ComponentId, EventArgs, Poster, Ui};
use conversa_sistema::toast::{AoTocar, CLIQUE, PedidoDeToast, ToastsDoSistema};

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

/// O pedido do sistema para a notificação do Aylis: a prioridade baixa vai em silêncio.
pub fn pedido_de(n: &SystemNotification) -> PedidoDeToast {
    PedidoDeToast {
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
/// `on_action` com o identificador dele.
fn entregar(ui: &mut Ui, componente: ComponentId, argumentos: &str) {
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
