use std::sync::mpsc;
use ksni::{self, blocking::TrayMethods, Icon, ToolTip};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug)]
pub enum TrayAction {
    Capture,
    About,
    Quit,
}

struct TrayIcon {
    tx: mpsc::Sender<TrayAction>,
    autostart_enabled: bool,
}

fn autostart_path() -> std::path::PathBuf {
    let mut path = if let Ok(val) = std::env::var("XDG_CONFIG_HOME") {
        if !val.is_empty() {
            std::path::PathBuf::from(val)
        } else {
            let mut p = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/".to_string()));
            p.push(".config");
            p
        }
    } else {
        let mut p = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/".to_string()));
        p.push(".config");
        p
    };
    path.push("autostart");
    path.push("io.github.eonardol.regio.desktop");
    path
}

fn toggle_autostart(enable: bool) {
    let path = autostart_path();
    if enable {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let desktop_file = r#"[Desktop Entry]
Name=Regio
Comment=A screenshot tool for Linux Mint inspired by Windows
Exec=regio
Icon=io.github.eonardol.regio
Terminal=false
Type=Application
Categories=Utility;
X-GNOME-Autostart-enabled=true
"#;
        let _ = std::fs::write(path, desktop_file);
    } else {
        let _ = std::fs::remove_file(path);
    }
}

impl ksni::Tray for TrayIcon {
    fn id(&self) -> String {
        "io.github.eonardol.regio".into()
    }

    fn title(&self) -> String {
        format!("Regio v{}", VERSION)
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: format!("Regio v{}", VERSION),
            description: tr::tr!("A screenshot tool for Linux Mint inspired by Windows").to_string(),
            icon_name: "io.github.eonardol.regio".into(),
            icon_pixmap: self.icon_pixmap(),
        }
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let icon_bytes: &[u8] = include_bytes!("../data/icons/io.github.eonardol.regio.png");
        let img = image::load_from_memory(icon_bytes)
            .map(|img| img.to_rgba8())
            .unwrap_or_default();
        let width = img.width() as i32;
        let height = img.height() as i32;
        // ksni expects ARGB, we have RGBA – rotate channels
        let mut data = img.into_raw();
        for pixel in data.chunks_exact_mut(4) {
            pixel.rotate_right(1); // RGBA → ARGB
        }
        vec![Icon {
            width,
            height,
            data,
        }]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(TrayAction::Capture);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        let tx_capture = self.tx.clone();
        let tx_about = self.tx.clone();
        let tx_quit = self.tx.clone();
        vec![
            StandardItem {
                label: tr::tr!("Capture screenshot").to_string(),
                activate: Box::new(move |_this: &mut Self| {
                    let _ = tx_capture.send(TrayAction::Capture);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            CheckmarkItem {
                label: tr::tr!("Start at Login").to_string(),
                checked: self.autostart_enabled,
                activate: Box::new(move |this: &mut Self| {
                    this.autostart_enabled = !this.autostart_enabled;
                    toggle_autostart(this.autostart_enabled);
                }),
                ..Default::default()
            }.into(),
            MenuItem::Separator,
            StandardItem {
                label: format!("{} v{}", tr::tr!("About Regio"), VERSION),
                activate: Box::new(move |_this: &mut Self| {
                    let _ = tx_about.send(TrayAction::About);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: tr::tr!("Quit").to_string(),
                activate: Box::new(move |_this: &mut Self| {
                    let _ = tx_quit.send(TrayAction::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub struct Tray {
    _handle: ksni::blocking::Handle<TrayIcon>,
    pub receiver: mpsc::Receiver<TrayAction>,
}

impl Tray {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let tray_icon = TrayIcon { 
            tx,
            autostart_enabled: autostart_path().exists(),
        };
        let handle = tray_icon.spawn().expect("Failed to create tray icon");
        Self {
            _handle: handle,
            receiver: rx,
        }
    }
}