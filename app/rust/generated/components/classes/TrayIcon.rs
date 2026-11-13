
/// Um TrayIcon de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrayIcon {
    pub id: ComponentId,
}

impl Handle for TrayIcon {
    fn id(&self) -> ComponentId {
        self.id
    }
}

impl TrayIcon {
    pub fn icons(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "icons"))
    }
    pub fn set_icons(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "icons", Into::<String>::into(value))
    }
    pub fn interval(self, ui: &Ui) -> f64 {
        handles::read(ui, self.id, "interval").and_then(|v| v.to_f64().ok()).unwrap_or_default()
    }
    pub fn set_interval(self, ui: &mut Ui, value: f64) {
        handles::write(ui, self.id, "interval", value)
    }
    pub fn hint(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "hint"))
    }
    pub fn set_hint(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "hint", Into::<String>::into(value))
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
    pub fn visible(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "visible").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_visible(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "visible", value)
    }
    pub fn menu_items(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "menu_items"))
    }
    pub fn set_menu_items(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "menu_items", Into::<String>::into(value))
    }
    pub fn menu_theme(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "menu_theme"))
    }
    pub fn set_menu_theme(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "menu_theme", Into::<String>::into(value))
    }
    pub fn popup_menu(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "popup_menu"))
    }
    pub fn set_popup_menu(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "popup_menu", Into::<String>::into(value))
    }
    pub fn show_balloon(self, ui: &mut Ui, title: &str, text: &str) -> Result<(), String> {
        handles::try_call(ui, self.id, "show_balloon", &[PropValue::String(title.to_string()), PropValue::String(text.to_string())]).map(|_| ())
    }
}
