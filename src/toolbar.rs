use image::RgbaImage;
use gtk::prelude::*;
use gdk::prelude::MonitorExt;
use gtk::{
    Window, WindowType, Button, FileChooserDialog, FileChooserAction, ResponseType,
    Box as GtkBox, Orientation, FileFilter, DrawingArea, Frame, Label, Image as GtkImage,
};
use std::rc::Rc;
use std::cell::Cell;
use std::sync::Arc;
use std::sync::mpsc;

pub enum ToolbarAction {
    Copied,
    Saved(String),
    Cancelled,
}

pub struct Toolbar;

impl Toolbar {
    #[allow(clippy::new_ret_no_self)]
    pub fn new<F>(image: RgbaImage, px: i32, py: i32, sel_h: i32,
                  ocr_engine: Option<Arc<crate::ocr::OcrEngine>>,
                  callback: F)
        where F: Fn(ToolbarAction) + 'static + Clone
    {
        let window = Window::new(WindowType::Toplevel);
        window.set_keep_above(true);
        window.set_title("Regio");
        window.set_skip_taskbar_hint(true);
        window.set_skip_pager_hint(true);
        window.set_type_hint(gdk::WindowTypeHint::Utility);
        window.set_resizable(false);

        let is_done = Rc::new(Cell::new(false));
        let cb_wrapper = {
            let is_done = Rc::clone(&is_done);
            let callback = callback.clone();
            move |action| {
                if !is_done.get() {
                    is_done.set(true);
                    callback(action);
                }
            }
        };

        let vbox = GtkBox::new(Orientation::Vertical, 6);
        vbox.set_spacing(6);
        vbox.set_border_width(6);

        let (img_w, img_h) = (image.width(), image.height());
        let max_preview = 200f64;
        let scale = (max_preview / img_w as f64)
            .min(max_preview / img_h as f64)
            .min(1.0);
        let preview_w = (img_w as f64 * scale) as u32;
        let preview_h = (img_h as f64 * scale) as u32;

        let pixbuf = gdk_pixbuf::Pixbuf::from_bytes(
            &glib::Bytes::from(image.as_raw()),
            gdk_pixbuf::Colorspace::Rgb,
            true,
            8,
            img_w as i32,
            img_h as i32,
            (img_w * 4) as i32,
        );
        let scaled = pixbuf.scale_simple(preview_w as i32, preview_h as i32, gdk_pixbuf::InterpType::Bilinear)
            .expect("Failed to scale preview");

        let scan_y = Rc::new(Cell::new(-1i32));
        let scanning = Rc::new(Cell::new(false));

        let da = DrawingArea::new();
        da.set_size_request(preview_w as i32, preview_h as i32);

        {
            let img = scaled.clone();
            let scan_y = Rc::clone(&scan_y);
            let scanning = Rc::clone(&scanning);
            da.connect_draw(move |_, cr| {
                cr.set_source_pixbuf(&img, 0.0, 0.0);
                let _ = cr.paint();

                if scanning.get() {
                    let sy = scan_y.get();
                    let ih = img.height();
                    if sy >= 0 && sy < ih {
                        cr.set_source_rgba(0.0, 0.0, 0.0, 0.35);
                        cr.rectangle(0.0, 0.0, img.width() as f64, sy as f64);
                        let _ = cr.fill();

                        cr.set_source_rgba(0.29, 0.57, 0.85, 0.9);
                        cr.set_line_width(2.0);
                        let y = sy as f64;
                        cr.move_to(0.0, y);
                        cr.line_to(img.width() as f64, y);
                        let _ = cr.stroke();
                    }
                }

                glib::Propagation::Proceed
            });
        }

        let preview_frame = Frame::new(None);
        preview_frame.set_shadow_type(gtk::ShadowType::EtchedIn);
        preview_frame.set_halign(gtk::Align::Center);
        preview_frame.add(&da);
        vbox.pack_start(&preview_frame, false, false, 0);

        let hbox = GtkBox::new(Orientation::Horizontal, 4);
        hbox.set_spacing(4);

        let copy_btn = Button::new();
        copy_btn.set_image(Some(&GtkImage::from_icon_name(Some("edit-copy-symbolic"), gtk::IconSize::Button)));
        copy_btn.set_always_show_image(true);
        copy_btn.set_label(&tr::tr!("Copy"));

        let save_btn = Button::new();
        save_btn.set_image(Some(&GtkImage::from_icon_name(Some("document-save-symbolic"), gtk::IconSize::Button)));
        save_btn.set_always_show_image(true);
        save_btn.set_label(&tr::tr!("Save"));

        let ocr_btn = Button::new();
        ocr_btn.set_image(Some(&GtkImage::from_icon_name(Some("insert-text-symbolic"), gtk::IconSize::Button)));
        ocr_btn.set_always_show_image(true);
        ocr_btn.set_label(&tr::tr!("OCR"));

        let cancel_btn = Button::new();
        cancel_btn.set_image(Some(&GtkImage::from_icon_name(Some("process-stop-symbolic"), gtk::IconSize::Button)));
        cancel_btn.set_always_show_image(true);
        cancel_btn.set_label(&tr::tr!("Cancel"));

        hbox.pack_start(&copy_btn, true, true, 0);
        hbox.pack_start(&save_btn, true, true, 0);
        hbox.pack_start(&ocr_btn, true, true, 0);
        hbox.pack_start(&cancel_btn, true, true, 0);

        vbox.pack_start(&hbox, false, false, 0);

        let toast_frame = Frame::new(None);
        toast_frame.set_shadow_type(gtk::ShadowType::EtchedIn);
        let toast_label = Label::new(None);
        toast_label.set_use_markup(true);
        toast_label.set_xalign(0.0);
        toast_label.set_margin_start(8);
        toast_label.set_margin_end(8);
        toast_label.set_margin_top(4);
        toast_label.set_margin_bottom(4);
        toast_frame.add(&toast_label);
        vbox.pack_start(&toast_frame, false, false, 0);

        window.add(&vbox);

        let (mx, my, mw, mh) = {
            let display = window.display();
            if let Some(monitor) = display.monitor_at_point(px, py) {
                let rect = monitor.geometry();
                (rect.x(), rect.y(), rect.width(), rect.height())
            } else {
                (0, 0, 1920, 1080)
            }
        };

        let sel_bottom = py + sel_h;
        let above = sel_bottom + 100 > mh / 2;
        let toolbar_py = if above { py - 10 } else { sel_bottom + 10 };

        window.show_all();
        toast_frame.hide();

        let (win_w, win_h) = window.size();
        let max_x = mx + mw - win_w;
        let max_y = my + mh - win_h;
        let fx = px.max(mx).min(max_x);
        let fy = toolbar_py.max(my).min(max_y);
        window.move_(fx, fy);

        let img = Arc::new(image);

        {
            let cb = cb_wrapper.clone();
            let img = Arc::clone(&img);
            let win = window.clone();
            copy_btn.connect_clicked(move |_| {
                copy_to_clipboard(&img);
                cb(ToolbarAction::Copied);
                win.close();
            });
        }

        {
            let cb = cb_wrapper.clone();
            let img = Arc::clone(&img);
            let win = window.clone();
            save_btn.connect_clicked(move |_| {
                let dialog = FileChooserDialog::new(
                    Some(&tr::tr!("Save screenshot")),
                    Some(&win),
                    FileChooserAction::Save,
                );
                dialog.add_button(&tr::tr!("Save"), ResponseType::Accept);
                dialog.add_button(&tr::tr!("Cancel"), ResponseType::Cancel);
                let now = chrono::Local::now();
                dialog.set_current_name(&format!("screenshot-{}.png", now.format("%Y-%m-%d-%H%M%S")));

                let filter = FileFilter::new();
                filter.set_name(Some(&tr::tr!("PNG Image")));
                filter.add_mime_type("image/png");
                dialog.add_filter(filter);

                if dialog.run() == ResponseType::Accept {
                    if let Some(path) = dialog.filename() {
                        let _ = img.save(&path);
                        cb(ToolbarAction::Saved(
                            path.to_string_lossy().to_string()
                        ));
                        dialog.close();
                        win.close();
                        return;
                    }
                }
                dialog.close();
            });
        }

        // OCR button
        if let Some(engine) = ocr_engine {
            let scan_y2 = Rc::clone(&scan_y);
            let scanning2 = Rc::clone(&scanning);
            let da_clone = da.clone();
            let img_full = Arc::clone(&img);
            let btn = ocr_btn.clone();

            let toast_frame2 = toast_frame.clone();
            let toast_label2 = toast_label.clone();
            let win2 = window.clone();

            ocr_btn.connect_clicked(move |_| {
                let win3 = win2.clone();
                let (tx, rx) = mpsc::channel::<String>();

                btn.set_sensitive(false);
                btn.set_label(&tr::tr!("Scanning…"));
                scanning2.set(true);
                scan_y2.set(0);

                let h = preview_h as i32;
                let eng = Arc::clone(&engine);
                let img = Arc::clone(&img_full);

                std::thread::spawn(move || {
                    let result = eng.recognize(&img);
                    let text = match result {
                        Ok(t) => t,
                        Err(e) => format!("__ERROR__{}", e),
                    };
                    let _ = tx.send(text);
                });

                let sy = Rc::clone(&scan_y2);
                let sc = Rc::clone(&scanning2);
                let da2 = da_clone.clone();
                let timeout_id = Rc::new(Cell::new(None::<glib::SourceId>));
                let tid = Rc::clone(&timeout_id);
                let sy2 = sy.clone();

                let timeout_cb = move || {
                    let y = sy.get();
                    if y >= 0 && y < h {
                        sy.set(y + 3);
                        da2.queue_draw();
                        glib::ControlFlow::Continue
                    } else {
                        glib::ControlFlow::Continue
                    }
                };

                tid.set(Some(glib::timeout_add_local(std::time::Duration::from_millis(16), timeout_cb)));

                let btn2 = btn.clone();
                let sc2 = sc.clone();
                let da3 = da_clone.clone();
                let tid2 = Rc::clone(&timeout_id);
                let tf = toast_frame2.clone();
                let tl = toast_label2.clone();

                glib::idle_add_local(move || {
                    let text = match rx.try_recv() {
                        Ok(t) => t,
                        Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            if let Some(id) = tid2.take() {
                                id.remove();
                            }
                            sy2.set(-1);
                            sc2.set(false);
                            da3.queue_draw();
                            btn2.set_sensitive(true);
                            btn2.set_label(&tr::tr!("OCR"));
                            return glib::ControlFlow::Break;
                        }
                    };
                    if let Some(id) = tid2.take() {
                        id.remove();
                    }
                    sy2.set(-1);
                    sc2.set(false);
                    da3.queue_draw();
                    btn2.set_sensitive(true);
                    btn2.set_label(&tr::tr!("OCR"));

                    if text.starts_with("__ERROR__") {
                        let err_msg = text.strip_prefix("__ERROR__").unwrap_or("OCR failed");
                        tl.set_markup(&format!("<span color='red'>✗ {}</span>", glib::markup_escape_text(err_msg)));
                        tf.show();
                        let win4 = win3.clone();
                        glib::idle_add_local(move || {
                            win4.set_resizable(true);
                            win4.resize(1, 1);
                            win4.set_resizable(false);
                            glib::ControlFlow::Break
                        });
                    } else if !text.is_empty() {
                        copy_text_to_clipboard(&text);
                        let snippet = if text.len() > 60 {
                            format!("{}…", glib::markup_escape_text(&text[..60]))
                        } else {
                            glib::markup_escape_text(&text).to_string()
                        };
                        tl.set_markup(&format!("✓ {}: <i>{}</i>", tr::tr!("Copied"), snippet));
                        tf.show();
                        let win4 = win3.clone();
                        glib::idle_add_local(move || {
                            win4.set_resizable(true);
                            win4.resize(1, 1);
                            win4.set_resizable(false);
                            glib::ControlFlow::Break
                        });
                    }

                    glib::ControlFlow::Break
                });
            });
        } else {
            ocr_btn.set_sensitive(false);
            ocr_btn.set_tooltip_text(Some("Tesseract not installed"));
        }

        {
            let win = window.clone();
            let cb = cb_wrapper.clone();
            cancel_btn.connect_clicked(move |_| {
                cb(ToolbarAction::Cancelled);
                win.close();
            });
        }

        // Window manager X button
        {
            let cb = cb_wrapper.clone();
            window.connect_delete_event(move |_, _| {
                cb(ToolbarAction::Cancelled);
                glib::Propagation::Proceed
            });
        }

        // ESC key to cancel
        {
            let win = window.clone();
            let cb = cb_wrapper.clone();
            window.connect_key_press_event(move |_, event| {
                if event.keyval() == gdk::keys::constants::Escape {
                    cb(ToolbarAction::Cancelled);
                    win.close();
                }
                glib::Propagation::Stop
            });
        }

        window.present();
    }
}

fn copy_to_clipboard(image: &RgbaImage) {
    use arboard::Clipboard;
    if let Ok(mut clipboard) = Clipboard::new() {
        let width = image.width() as usize;
        let height = image.height() as usize;
        let bytes = image.as_raw();
        if let Err(e) = clipboard.set_image(arboard::ImageData {
            width,
            height,
            bytes: std::borrow::Cow::Borrowed(bytes),
        }) {
            eprintln!("Clipboard error: {}", e);
        }
    }
}

fn copy_text_to_clipboard(text: &str) {
    use arboard::Clipboard;
    if let Ok(mut clipboard) = Clipboard::new() {
        if let Err(e) = clipboard.set_text(text) {
            eprintln!("Clipboard text error: {}", e);
        }
    }
}
