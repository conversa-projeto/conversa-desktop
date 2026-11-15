
/// Um Taskbar de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taskbar {
    pub id: ComponentId,
}

impl Handle for Taskbar {
    fn id(&self) -> ComponentId {
        self.id
    }
}

impl Taskbar {
    pub fn progress(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "progress"))
    }
    pub fn set_progress(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "progress", Into::<String>::into(value))
    }
    pub fn value(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "value").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_value(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "value", value)
    }
    pub fn badge(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "badge"))
    }
    pub fn set_badge(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "badge", Into::<String>::into(value))
    }
    pub fn badge_color(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "badge_color"))
    }
    pub fn set_badge_color(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "badge_color", Into::<String>::into(value))
    }
    pub fn buttons(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "buttons"))
    }
    pub fn set_buttons(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "buttons", Into::<String>::into(value))
    }
    pub fn tasks(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "tasks"))
    }
    pub fn set_tasks(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "tasks", Into::<String>::into(value))
    }
}
