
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

impl EventInterceptor {
    pub fn scope(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "scope"))
    }
    pub fn set_scope(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "scope", Into::<String>::into(value))
    }
    pub fn events(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "events"))
    }
    pub fn set_events(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "events", Into::<String>::into(value))
    }
    pub fn classes(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "classes"))
    }
    pub fn set_classes(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "classes", Into::<String>::into(value))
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
