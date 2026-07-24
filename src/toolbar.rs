use image::RgbaImage;
use gtk::prelude::*;
use gdk::prelude::MonitorExt;
use glib::translate::ToGlibPtr;
use gtk::{Window, WindowType, Button, FileChooserDialog, FileChooserAction, ResponseType, Box as GtkBox, Orientation, FileFilter};
use std::rc::Rc;
use std::borrow::Cow;

pub enum ToolbarAction {
    Copied,
    Saved(String),
    Cancelled,
}

pub struct Toolbar;

impl Toolbar {
    pub fn new<F>(image: RgbaImage, px: i32, py: i32, sel_h: i32, callback: F)
        where F: Fn(ToolbarAction) + 'static + Clone
    {
        let window = Window::new(WindowType::Toplevel);
        window.set_keep_above(true);
        window.set_decorated(false);
        window.set_skip_taskbar_hint(true);
        window.set_skip_pager_hint(true);
        window.set_resizable(false);

        let vbox = GtkBox::new(Orientation::Vertical, 6);
        vbox.set_spacing(6);
        vbox.set_border_width(6);

        let (img_w, img_h) = (image.width(), image.height());
        let preview_width = 200u32;
        let preview_height = (img_h * preview_width / img_w.max(1)).min(200);
        let scale_w = preview_width as i32;
        let scale_h = preview_height as i32;

        let pixbuf = gdk_pixbuf::Pixbuf::from_bytes(
            &glib::Bytes::from(image.as_raw()),
            gdk_pixbuf::Colorspace::Rgb,
            true,
            8,
            img_w as i32,
            img_h as i32,
            (img_w * 4) as i32,
        );
        let scaled = pixbuf.scale_simple(scale_w, scale_h, gdk_pixbuf::InterpType::Bilinear)
            .expect("Failed to scale preview");

        let preview = gtk::Image::from_pixbuf(Some(&scaled));
        vbox.pack_start(&preview, false, false, 0);

        let hbox = GtkBox::new(Orientation::Horizontal, 4);
        hbox.set_spacing(4);

        let copy_btn = Button::with_label(&tr::tr!("Copy"));
        let save_btn = Button::with_label(&tr::tr!("Save"));
        let cancel_btn = Button::with_label(&tr::tr!("Cancel"));

        hbox.pack_start(&copy_btn, true, true, 0);
        hbox.pack_start(&save_btn, true, true, 0);
        hbox.pack_start(&cancel_btn, true, true, 0);

        vbox.pack_start(&hbox, false, false, 0);

        window.add(&vbox);

        let (mx, my, mw, mh) = {
            let display = window.display();
            if let Some(monitor) = display.monitor_at_point(px, py) {
                let rect = monitor.geometry();
                unsafe {
                    let r = rect.to_glib_none().0;
                    ((*r).x, (*r).y, (*r).width, (*r).height)
                }
            } else {
                (0, 0, 1920, 1080)
            }
        };

        let sel_bottom = py + sel_h;
        let above = sel_bottom + 100 > mh / 2;
        let toolbar_py = if above { py - 10 } else { sel_bottom + 10 };

        window.show_all();

        let (win_w, win_h) = window.size();
        let max_x = mx + mw - win_w;
        let max_y = my + mh - win_h;
        let fx = px.max(mx).min(max_x);
        let fy = toolbar_py.max(my).min(max_y);
        window.move_(fx, fy);

        let img = Rc::new(image);

        {
            let cb = callback.clone();
            let img = Rc::clone(&img);
            let win = window.clone();
            copy_btn.connect_clicked(move |_| {
                copy_to_clipboard(&img);
                cb(ToolbarAction::Copied);
                win.close();
            });
        }

        {
            let cb = callback.clone();
            let img = Rc::clone(&img);
            let win = window.clone();
            save_btn.connect_clicked(move |_| {
                let dialog = FileChooserDialog::new(
                    Some(&tr::tr!("Save screenshot")),
                    Some(&win),
                    FileChooserAction::Save,
                );
                dialog.add_button(&tr::tr!("Save"), ResponseType::Accept);
                dialog.add_button(&tr::tr!("Cancel"), ResponseType::Cancel);
                dialog.set_current_name("screenshot.png");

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
                    }
                }
                dialog.close();
                win.close();
            });
        }

        {
            let win = window.clone();
            cancel_btn.connect_clicked(move |_| {
                callback(ToolbarAction::Cancelled);
                win.close();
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
            bytes: Cow::Borrowed(bytes),
        }) {
            eprintln!("Clipboard error: {}", e);
        }
    }
}
