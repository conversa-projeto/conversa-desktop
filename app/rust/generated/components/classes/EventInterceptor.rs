
/// Um EventInterceptor de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventInterceptor {
    pub id: ComponentId,
}

impl Handle for EventInterceptor {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: EventInterceptor`): só um EventInterceptor.
impl aylis::prelude::FromSender for EventInterceptor {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("EventInterceptor")).then_some(Self { id })
    }
}

impl EventInterceptor {
    pub fn scope(self, ui: &Ui) -> aylis::prelude::InterceptScope {
        handles::read_enum::<aylis::prelude::InterceptScope>(ui, self.id, "scope")
    }
    pub fn set_scope(self, ui: &mut Ui, value: aylis::prelude::InterceptScope) {
        handles::write(ui, self.id, "scope", PropValue::enum_value(value))
    }
    pub fn events(self, ui: &Ui) -> Vec<String> {
        handles::read_list(ui, self.id, "events")
    }
    pub fn set_events(self, ui: &mut Ui, value: &[impl AsRef<str>]) {
        handles::write(ui, self.id, "events", handles::list_value(value))
    }
    pub fn classes(self, ui: &Ui) -> Vec<String> {
        handles::read_list(ui, self.id, "classes")
    }
    pub fn set_classes(self, ui: &mut Ui, value: &[impl AsRef<str>]) {
        handles::write(ui, self.id, "classes", handles::list_value(value))
    }
    pub fn enabled(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "enabled").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_enabled(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "enabled", value)
    }
    pub fn tag(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "tag").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_tag(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "tag", value)
    }
}
