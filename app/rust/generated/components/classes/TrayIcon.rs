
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

/// Quem disparou um handler tipado (`sender: TrayIcon`): só um TrayIcon.
impl aylis::prelude::FromSender for TrayIcon {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("TrayIcon")).then_some(Self { id })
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
    pub fn badge_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "badge_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_badge_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "badge_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn visible(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "visible").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_visible(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "visible", value)
    }
    pub fn menu_items(self, ui: &Ui) -> Vec<TrayMenuItem> {
        TrayMenuItem::list_from_text(&handles::text(ui, handles::read(ui, self.id, "menu_items")))
    }
    pub fn set_menu_items(self, ui: &mut Ui, value: &[TrayMenuItem]) {
        handles::write(ui, self.id, "menu_items", PropValue::String(TrayMenuItem::list_text(value)))
    }
    pub fn menu_theme(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "menu_theme"))
    }
    pub fn set_menu_theme(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "menu_theme", Into::<String>::into(value))
    }
    pub fn popup_menu(self, ui: &Ui) -> Option<ComponentId> {
        handles::read_ref(ui, self.id, "popup_menu")
    }
    pub fn set_popup_menu(self, ui: &mut Ui, value: impl Into<handles::Ref>) {
        handles::write(ui, self.id, "popup_menu", Into::<handles::Ref>::into(value))
    }
    pub fn guid(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "guid"))
    }
    pub fn set_guid(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "guid", Into::<String>::into(value))
    }
    pub fn tray_uid(self, ui: &Ui) -> i64 {
        handles::read(ui, self.id, "tray_uid").and_then(|v| v.to_i64().ok()).unwrap_or_default()
    }
    pub fn set_tray_uid(self, ui: &mut Ui, value: i64) {
        handles::write(ui, self.id, "tray_uid", value)
    }
    pub fn on_click(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_click"))
    }
    pub fn set_on_click(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_click", Into::<String>::into(value))
    }
    pub fn on_dbl_click(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_dbl_click"))
    }
    pub fn set_on_dbl_click(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_dbl_click", Into::<String>::into(value))
    }
    pub fn on_menu(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_menu"))
    }
    pub fn set_on_menu(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_menu", Into::<String>::into(value))
    }
    pub fn on_context(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_context"))
    }
    pub fn set_on_context(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_context", Into::<String>::into(value))
    }
    pub fn show_balloon(self, ui: &mut Ui, title: &str, text: &str) -> Result<(), String> {
        handles::try_call(ui, self.id, "show_balloon", &[PropValue::String(title.to_string()), PropValue::String(text.to_string())]).map(|_| ())
    }
    pub fn open_menu(self, ui: &mut Ui, x: i64, y: i64) -> Result<(), String> {
        handles::try_call(ui, self.id, "open_menu", &[x.into(), y.into()]).map(|_| ())
    }
}
