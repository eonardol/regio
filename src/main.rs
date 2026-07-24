mod capture;
mod ocr;
mod overlay;
mod toolbar;
mod tray;

use gtk::prelude::*;
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::Arc;
use std::os::unix::net::{UnixListener, UnixStream};
use std::io::{Read, Write};
use capture::ScreenCapture;
use overlay::{Overlay, Selection};
use toolbar::Toolbar;
use ocr::OcrEngine;

fn get_socket_path() -> std::path::PathBuf {
    let mut path = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir());
    path.push("regio.sock");
    path
}


fn main() {
    tr::tr_init!("/usr/share/locale");
    gtk::init().expect("GTK init failed");
    gtk::Window::set_default_icon_name("io.github.eonardol.regio");

    let args: Vec<String> = std::env::args().collect();
    let capture_mode = args.len() > 1 && args[1] == "--capture";

    let ocr = OcrEngine::new().ok().map(Arc::new);

    if capture_mode {
        let socket_path = get_socket_path();
        if let Ok(mut stream) = UnixStream::connect(&socket_path) {
            let _ = stream.write_all(b"capture");
            println!("Signaled existing Regio instance to capture.");
            return;
        }

        let _ = std::fs::remove_file(&socket_path);
        let listener = UnixListener::bind(&socket_path).ok();
        if let Some(l) = &listener {
            l.set_nonblocking(true).ok();
        }

        let state = Rc::new(RefCell::new(AppState {
            overlay: None,
            captured_image: None,
            ocr,
            active_operations: 0,
            is_standalone: true,
        }));

        trigger_capture(Rc::clone(&state));

        let s = Rc::clone(&state);
        glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
            if let Some(l) = &listener {
                if let Ok((mut stream, _)) = l.accept() {
                    let mut buf = [0; 16];
                    if let Ok(n) = stream.read(&mut buf) {
                        if buf[..n].starts_with(b"capture") {
                            trigger_capture(Rc::clone(&s));
                        }
                    }
                }
            }
            glib::ControlFlow::Continue
        });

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
            active_operations: 0,
            is_standalone: false,
        }));

        let tray = tray::Tray::new();

        let socket_path = get_socket_path();
        let _ = std::fs::remove_file(&socket_path);
        let listener = UnixListener::bind(&socket_path).ok();
        if let Some(l) = &listener {
            l.set_nonblocking(true).ok();
        }

        let s = Rc::clone(&state);
        glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
            if let Some(l) = &listener {
                if let Ok((mut stream, _)) = l.accept() {
                    let mut buf = [0; 16];
                    if let Ok(n) = stream.read(&mut buf) {
                        if buf[..n].starts_with(b"capture") {
                            trigger_capture(Rc::clone(&s));
                        }
                    }
                }
            }

            while let Ok(action) = tray.receiver.try_recv() {
                match action {
                    tray::TrayAction::Capture => {
                        trigger_capture(Rc::clone(&s));
                    }
                    tray::TrayAction::About => {
                        let dialog = gtk::MessageDialog::new::<gtk::Window>(None, gtk::DialogFlags::empty(), gtk::MessageType::Info, gtk::ButtonsType::Close, "");
                        dialog.set_title("Regio");
                        dialog.set_icon_name(Some("io.github.eonardol.regio"));
                        let version = env!("CARGO_PKG_VERSION");
                        let text = format!(
                            "<b>Regio v{version}</b>\n\n\
                             {}\n\n\
                             <small>Built with DeepSeek V4 Flash via OpenCode</small>",
                             tr::tr!("A screenshot tool for Linux Mint inspired by Windows")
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
    active_operations: usize,
    is_standalone: bool,
}

fn trigger_capture(state: Rc<RefCell<AppState>>) {
    if state.borrow().overlay.is_some() {
        println!("Capture already in progress, ignoring request.");
        return;
    }

    state.borrow_mut().active_operations += 1;

    let (rgba, w, h) = match ScreenCapture::capture_fullscreen() {
        Ok(r) => (r.rgba, r.width, r.height),
        Err(e) => { 
            eprintln!("Capture error: {}", e);
            let mut app = state.borrow_mut();
            app.active_operations -= 1;
            if app.is_standalone && app.active_operations == 0 {
                gtk::main_quit();
            }
            return; 
        }
    };

    let s = Rc::clone(&state);
    let s2 = Rc::clone(&state);
    let s3 = Rc::clone(&state);

    let is_done_flag = Rc::new(std::cell::Cell::new(false));
    let on_done = move || {
        if !is_done_flag.get() {
            is_done_flag.set(true);
            let mut app = s.borrow_mut();
            app.active_operations = app.active_operations.saturating_sub(1);
            if app.is_standalone && app.active_operations == 0 {
                gtk::main_quit();
            }
        }
    };

    let on_done_cancel = on_done.clone();

    let overlay = Overlay::new(
        rgba.clone(), w, h,
        move |sel: Selection| on_selection(sel, Rc::clone(&s2), on_done.clone()),
        move || {
            let mut app = s3.borrow_mut();
            app.overlay = None;
            app.captured_image = None;
            drop(app);
            on_done_cancel();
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
