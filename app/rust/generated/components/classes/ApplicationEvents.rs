
/// Um ApplicationEvents de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApplicationEvents {
    pub id: ComponentId,
}

impl Handle for ApplicationEvents {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: ApplicationEvents`): só um ApplicationEvents.
impl aylis::prelude::FromSender for ApplicationEvents {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("ApplicationEvents")).then_some(Self { id })
    }
}

impl ApplicationEvents {
    pub fn tag(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "tag").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_tag(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "tag", value)
    }
    pub fn on_exception(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_exception"))
    }
    pub fn set_on_exception(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_exception", Into::<String>::into(value))
    }
    pub fn on_terminate(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_terminate"))
    }
    pub fn set_on_terminate(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_terminate", Into::<String>::into(value))
    }
    pub fn on_second_instance(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_second_instance"))
    }
    pub fn set_on_second_instance(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_second_instance", Into::<String>::into(value))
    }
    pub fn start_with_login(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "start_with_login", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn set_start_with_login(self, ui: &mut Ui, on: bool) -> Result<(), String> {
        handles::try_call(ui, self.id, "set_start_with_login", &[on.into()]).map(|_| ())
    }
    pub fn release_single_instance(self, ui: &mut Ui) -> Result<(), String> {
        handles::try_call(ui, self.id, "release_single_instance", &[]).map(|_| ())
    }
}
