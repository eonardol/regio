use std::sync::mpsc;
use tray_icon::{
    TrayIconBuilder, TrayIcon, TrayIconEvent, Icon,
    menu::{Menu, MenuItem, MenuEvent, PredefinedMenuItem},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug)]
pub enum TrayAction {
    Capture,
    About,
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    pub receiver: mpsc::Receiver<TrayAction>,
}

impl Tray {
    pub fn new() -> Self {
        let menu = Menu::new();

        let capture_item = MenuItem::with_id("capture", tr::tr!("Capture screenshot"), true, None);
        let about_item = MenuItem::with_id("about", tr::tr!("About Regio v{}", VERSION), true, None);
        let quit_item = MenuItem::with_id("quit", tr::tr!("Quit"), true, None);
        let sep1 = PredefinedMenuItem::separator();
        let sep2 = PredefinedMenuItem::separator();

        let _ = menu.append_items(&[
            &capture_item,
            &sep1,
            &about_item,
            &sep2,
            &quit_item,
        ]);

        let icon = create_tray_icon();

        let tray_tooltip = format!("Regio v{} - Capture screen regions · OCR support", VERSION);
        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(&tray_tooltip)
            .with_icon(icon)
            .build()
            .expect("Failed to create tray icon");

        let (tx, rx) = mpsc::channel();

        {
            let tx = tx.clone();
            std::thread::spawn(move || {
                loop {
                    if let Ok(event) = TrayIconEvent::receiver().recv() {
                        match event {
                            TrayIconEvent::Click { button: tray_icon::MouseButton::Left, .. }
                            | TrayIconEvent::DoubleClick { .. } => {
                                let _ = tx.send(TrayAction::Capture);
                            }
                            _ => {}
                        }
                    }
                }
            });
        }

        std::thread::spawn(move || {
            loop {
                if let Ok(event) = MenuEvent::receiver().recv() {
                    match event.id().as_ref() {
                        "capture" => { let _ = tx.send(TrayAction::Capture); }
                        "about" => { let _ = tx.send(TrayAction::About); }
                        "quit" => { let _ = tx.send(TrayAction::Quit); }
                        _ => {}
                    }
                }
            }
        });

        Self {
            _icon: tray_icon,
            receiver: rx,
        }
    }
}

fn create_tray_icon() -> Icon {
    let icon_data: &[u8] = include_bytes!("../data/icons/io.github.eonardol.regio.png");
    let rgba = image::load_from_memory(icon_data)
        .expect("Failed to load icon image")
        .to_rgba8();
    let width = rgba.width();
    let height = rgba.height();
    let pixels = rgba.into_raw();
    Icon::from_rgba(pixels, width, height).expect("Failed to create icon")
}
