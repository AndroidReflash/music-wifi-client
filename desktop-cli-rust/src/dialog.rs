use desktop_core::settings::HotkeyAction;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    Settings,
    GlobalHotkeys,
    DeleteConfirm(usize),
    HotkeyCapture(HotkeyAction),
    GlobalHotkeyCapture(HotkeyAction),
    ServerAddress,
    FolderPicker,
}
