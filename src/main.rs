mod capture;
mod ocr;
mod overlay;
mod toolbar;
mod tray;

use gtk::prelude::*;
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::Arc;
use capture::ScreenCapture;
use overlay::{Overlay, Selection};
use toolbar::Toolbar;
use ocr::OcrEngine;

fn main() {
    tr::tr_init!("/usr/share/locale");
    gtk::init().expect("GTK init failed");

    let args: Vec<String> = std::env::args().collect();
    let capture_mode = args.len() > 1 && args[1] == "--capture";

    let ocr = OcrEngine::new().ok().map(Arc::new);

    if capture_mode {
        let (rgba, w, h) = match ScreenCapture::capture_fullscreen() {
            Ok(r) => (r.rgba, r.width, r.height),
            Err(e) => { eprintln!("Capture error: {}", e); return; }
        };

        let state = Rc::new(RefCell::new(AppState {
            overlay: None,
            captured_image: Some(capture::CaptureData { rgba: rgba.clone(), width: w, height: h }),
            ocr,
        }));

        let overlay = {
            let state = Rc::clone(&state);
            Overlay::new(
                rgba, w, h,
                move |sel| on_selection(sel, Rc::clone(&state), gtk::main_quit),
                gtk::main_quit,
            )
        };
        state.borrow_mut().overlay = Some(overlay);

        gtk::main();
    } else {
        if ocr.is_some() {
            println!("OCR engine loaded (Tesseract)");
        } else {
            println!("OCR engine not available — Tesseract not installed?");
        }

        let state = Rc::new(RefCell::new(AppState {
            overlay: None,
            captured_image: None,
            ocr,
        }));

        let tray = tray::Tray::new();

        let s = Rc::clone(&state);
        glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
            while let Ok(action) = tray.receiver.try_recv() {
                match action {
                    tray::TrayAction::Capture => {
                        trigger_capture(Rc::clone(&s));
                    }
                    tray::TrayAction::About => {
                        let dialog = gtk::MessageDialog::new::<gtk::Window>(None, gtk::DialogFlags::empty(), gtk::MessageType::Info, gtk::ButtonsType::Close, "");
                        dialog.set_title("Regio");
                        let version = env!("CARGO_PKG_VERSION");
                        let text = format!(
                            "<b>Regio v{version}</b>\n\n\
                             {}\n\n\
                             <small>Built with DeepSeek V4 Flash via OpenCode</small>",
                            tr::tr!("A screenshot tool for Linux with OCR.")
                        );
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
            "Regio v{} — tray icon ready. Use system shortcut or tray menu to capture.",
            env!("CARGO_PKG_VERSION")
        );
        gtk::main();
    }
}

struct AppState {
    overlay: Option<Overlay>,
    captured_image: Option<capture::CaptureData>,
    ocr: Option<Arc<OcrEngine>>,
}

fn trigger_capture(state: Rc<RefCell<AppState>>) {
    let (rgba, w, h) = match ScreenCapture::capture_fullscreen() {
        Ok(r) => (r.rgba, r.width, r.height),
        Err(e) => { eprintln!("Capture error: {}", e); return; }
    };

    let s = Rc::clone(&state);
    let s2 = Rc::clone(&state);
    let overlay = Overlay::new(
        rgba.clone(), w, h,
        move |sel: Selection| on_selection(sel, Rc::clone(&s), || {}),
        move || {
            s2.borrow_mut().overlay = None;
            s2.borrow_mut().captured_image = None;
        },
    );

    let mut app = state.borrow_mut();
    app.overlay = Some(overlay);
    app.captured_image = Some(capture::CaptureData { rgba, width: w, height: h });
}

fn on_selection<F: Fn() + 'static + Clone>(sel: Selection, state: Rc<RefCell<AppState>>, on_done: F) {
    let (captured, ocr) = {
        let mut app = state.borrow_mut();
        app.overlay = None;
        (app.captured_image.take(), app.ocr.clone())
    };

    let Some(data) = captured else { return };
    let img = image::RgbaImage::from_raw(data.width as u32, data.height as u32, data.rgba)
        .expect("Invalid image data");
    let cropped = ScreenCapture::crop_region(&img, sel.x, sel.y, sel.w, sel.h);

    Toolbar::new(cropped, sel.x, sel.y, sel.h, ocr, move |action| {
        match action {
            toolbar::ToolbarAction::Copied => println!("Image copied to clipboard"),
            toolbar::ToolbarAction::Saved(p) => println!("Image saved: {}", p),
            toolbar::ToolbarAction::Cancelled => println!("Cancelled"),
        }
        on_done();
    });
}
