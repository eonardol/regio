mod capture;
mod hotkey;
mod overlay;
mod toolbar;
mod tray;

use gtk::prelude::*;
use std::rc::Rc;
use std::cell::RefCell;
use capture::ScreenCapture;
use hotkey::Hotkey;
use overlay::{Overlay, Selection};
use toolbar::Toolbar;

fn main() {
    tr::tr_init!("/usr/share/locale");
    gtk::init().expect("GTK init failed");

    let state = Rc::new(RefCell::new(AppState {
        overlay: None,
        captured_image: None,
    }));

    let tray = tray::Tray::new();
    let _hotkey_guard = Hotkey::register();

    let s = Rc::clone(&state);
    glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
        if Hotkey::check_event().is_some() {
            println!("[DEBUG] Hotkey Shift+F12 triggered");
            trigger_capture(Rc::clone(&s));
        }
        while let Ok(action) = tray.receiver.try_recv() {
            match action {
                tray::TrayAction::Capture => {
                    println!("[DEBUG] Capture from tray menu");
                    trigger_capture(Rc::clone(&s));
                }
                tray::TrayAction::About => {
                    let dialog = gtk::MessageDialog::new::<gtk::Window>(None, gtk::DialogFlags::empty(), gtk::MessageType::Info, gtk::ButtonsType::Close, "");
                    dialog.set_title("Regio");
                    let version = env!("CARGO_PKG_VERSION");
                    let text = format!("Regio v{version}\n\n{}", tr::tr!("A modern screenshot tool for Linux."));
                    dialog.set_markup(&text);
                    dialog.connect_response(|dialog, _| dialog.close());
                    dialog.present();
                }
                tray::TrayAction::Quit => {
                    gtk::main_quit();
                    return glib::ControlFlow::Break;
                }
            }
        }
        glib::ControlFlow::Continue
    });

    println!(
        "Regio v{} — tray icon ready. Press Shift+F12 to capture.",
        env!("CARGO_PKG_VERSION")
    );
    gtk::main();
}

struct AppState {
    overlay: Option<Overlay>,
    captured_image: Option<capture::CaptureData>,
}

fn trigger_capture(state: Rc<RefCell<AppState>>) {
    println!("[DEBUG] Starting screen capture...");
    let (rgba, w, h) = match ScreenCapture::capture_fullscreen() {
        Ok(r) => (r.rgba, r.width, r.height),
        Err(e) => { eprintln!("Capture error: {}", e); return; }
    };
    println!("[DEBUG] Capture succeeded: {}x{}", w, h);

    let s = Rc::clone(&state);
    let overlay = Overlay::new(
        rgba.clone(), w, h,
        move |sel: Selection| on_selection(sel, Rc::clone(&s)),
        move || println!("{}", tr::tr!("Capture cancelled")),
    );

    let mut app = state.borrow_mut();
    app.overlay = Some(overlay);
    app.captured_image = Some(capture::CaptureData { rgba, width: w, height: h });
}

fn on_selection(sel: Selection, state: Rc<RefCell<AppState>>) {
    let captured = {
        let mut app = state.borrow_mut();
        app.overlay = None;
        app.captured_image.take()
    };

    let Some(data) = captured else { return };
    let img = image::RgbaImage::from_raw(data.width as u32, data.height as u32, data.rgba)
        .expect("Invalid image data");
    let cropped = ScreenCapture::crop_region(&img, sel.x, sel.y, sel.w, sel.h);

    Toolbar::new(cropped, sel.x, sel.y, sel.h, |action| {
        match action {
            toolbar::ToolbarAction::Copied => println!("Image copied to clipboard"),
            toolbar::ToolbarAction::Saved(p) => println!("Image saved: {}", p),
            toolbar::ToolbarAction::Cancelled => println!("Cancelled"),
        }
    });
}
