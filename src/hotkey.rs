use global_hotkey::{
    GlobalHotKeyManager,
    hotkey::{HotKey, Modifiers, Code},
};

pub struct Hotkey {
    _manager: GlobalHotKeyManager,
}

impl Hotkey {
    pub fn register() -> Self {
        let manager = GlobalHotKeyManager::new().expect("Failed to create hotkey manager");
        let hotkey = HotKey::new(Some(Modifiers::SHIFT), Code::F12);
        manager.register(hotkey).expect("Failed to register hotkey");
        println!("[DEBUG] Hotkey Shift+F12 registered");
        Self { _manager: manager }
    }

    pub fn check_event() -> Option<()> {
        match global_hotkey::GlobalHotKeyEvent::receiver().try_recv() {
            Ok(event) => {
                let state = event.state();
                println!("[DEBUG] Evento hotkey ricevuto: id={:?}, state={:?}", event.id(), state);
                if state == global_hotkey::HotKeyState::Pressed {
                    Some(())
                } else {
                    None
                }
            }
            Err(_) => None,
        }
    }
}
