use std::rc::Rc;
use std::cell::Cell;
use gtk::prelude::*;
use gtk::{Window, WindowType, DrawingArea, EventBox};
use gdk::prelude::GdkContextExt;
use cairo::Operator;

fn theme_overlay_color() -> (f64, f64, f64, f64) {
    let names = ["accent_bg_color", "theme_selected_bg_color", "selected_bg_color"];
    let dummy = gtk::Window::new(WindowType::Toplevel);
    let ctx = dummy.style_context();
    for name in &names {
        if let Some(c) = ctx.lookup_color(name) {
            return (c.red(), c.green(), c.blue(), 0.4);
        }
    }
    // fallback: blue from desktop icon #3584e4 at 40% opacity
    (0.208, 0.518, 0.894, 0.4)
}

#[derive(Clone, Copy)]
pub struct Selection {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[allow(dead_code)]
pub struct Overlay {
    pub window: Window,
}

impl Overlay {
    pub fn new<F1, F2>(rgba_data: Vec<u8>, width: i32, height: i32,
                       on_selection: F1, on_cancel: F2) -> Self
        where F1: Fn(Selection) + 'static,
              F2: Fn() + 'static
    {
        let overlay_color = theme_overlay_color();

        let pixbuf = gdk_pixbuf::Pixbuf::from_bytes(
            &glib::Bytes::from(&rgba_data),
            gdk_pixbuf::Colorspace::Rgb,
            true,
            8,
            width,
            height,
            width * 4,
        );

        let window = Window::new(WindowType::Toplevel);
        window.set_title(&tr::tr!("Regio Screenshot"));
        window.fullscreen();
        window.set_keep_above(true);
        window.set_decorated(false);
        window.set_skip_taskbar_hint(true);
        window.set_skip_pager_hint(true);
        window.set_app_paintable(true);

        if let Some(screen) = gtk::prelude::GtkWindowExt::screen(&window) {
            if let Some(visual) = screen.rgba_visual() {
                window.set_visual(Some(&visual));
            }
        }

        let drawing = DrawingArea::new();
        window.add(&drawing);

        let start_x = Rc::new(Cell::new(0i32));
        let start_y = Rc::new(Cell::new(0i32));
        let end_x = Rc::new(Cell::new(0i32));
        let end_y = Rc::new(Cell::new(0i32));
        let selecting = Rc::new(Cell::new(false));

        let evbox = EventBox::new();
        window.remove(&drawing);
        evbox.add(&drawing);
        window.add(&evbox);
        evbox.set_events(
            gdk::EventMask::BUTTON_PRESS_MASK
                | gdk::EventMask::BUTTON_RELEASE_MASK
                | gdk::EventMask::POINTER_MOTION_MASK
                | gdk::EventMask::KEY_PRESS_MASK,
        );
        evbox.set_can_focus(true);
        evbox.grab_focus();

        let on_selection = Rc::new(on_selection);
        let on_cancel = Rc::new(on_cancel);

        // button-press-event
        {
            let sx = Rc::clone(&start_x);
            let sy = Rc::clone(&start_y);
            let ex = Rc::clone(&end_x);
            let ey = Rc::clone(&end_y);
            let sel = Rc::clone(&selecting);
            evbox.connect_button_press_event(move |_, event| {
                let (x, y) = event.position();
                sx.set(x as i32);
                sy.set(y as i32);
                ex.set(x as i32);
                ey.set(y as i32);
                sel.set(true);
                glib::Propagation::Stop
            });
        }

        // motion-notify-event
        {
            let dr = drawing.clone();
            let ex = Rc::clone(&end_x);
            let ey = Rc::clone(&end_y);
            let sel = Rc::clone(&selecting);
            evbox.connect_motion_notify_event(move |_, event| {
                if sel.get() {
                    let (x, y) = event.position();
                    ex.set(x as i32);
                    ey.set(y as i32);
                    dr.queue_draw();
                }
                glib::Propagation::Stop
            });
        }

        // button-release-event
        {
            let sx = Rc::clone(&start_x);
            let sy = Rc::clone(&start_y);
            let ex = Rc::clone(&end_x);
            let ey = Rc::clone(&end_y);
            let sel = Rc::clone(&selecting);
            let win = window.clone();
            let cb = Rc::clone(&on_selection);
            evbox.connect_button_release_event(move |_, _| {
                sel.set(false);
                let (mut x1, mut y1) = (sx.get(), sy.get());
                let (mut x2, mut y2) = (ex.get(), ey.get());
                if x1 > x2 { std::mem::swap(&mut x1, &mut x2); }
                if y1 > y2 { std::mem::swap(&mut y1, &mut y2); }
                let w = x2 - x1;
                let h = y2 - y1;
                if w > 5 && h > 5 {
                    win.close();
                    let sel = Selection { x: x1, y: y1, w, h };
                    let cb = Rc::clone(&cb);
                    glib::idle_add_local(move || {
                        cb(sel);
                        glib::ControlFlow::Break
                    });
                }
                glib::Propagation::Stop
            });
        }

        // key-press-event (Escape to cancel)
        {
            let win = window.clone();
            let cb = Rc::clone(&on_cancel);
            evbox.connect_key_press_event(move |_, event| {
                if event.keyval() == gdk::keys::constants::Escape {
                    win.close();
                    let cb = Rc::clone(&cb);
                    glib::idle_add_local(move || {
                        cb();
                        glib::ControlFlow::Break
                    });
                }
                glib::Propagation::Stop
            });
        }

        // draw
        {
            let sx = Rc::clone(&start_x);
            let sy = Rc::clone(&start_y);
            let ex = Rc::clone(&end_x);
            let ey = Rc::clone(&end_y);
            let sel = Rc::clone(&selecting);
            let (or, og, ob, oa) = overlay_color;
            drawing.connect_draw(move |_, cr| {
                cr.set_source_pixbuf(&pixbuf, 0.0, 0.0);
                let _ = cr.paint();

                // colored overlay on entire window
                cr.set_operator(Operator::Over);
                cr.set_source_rgba(or, og, ob, oa);
                cr.paint().ok();

                let (x1, y1) = (sx.get(), sy.get());
                let (x2, y2) = (ex.get(), ey.get());

                // normalize selection rect
                let (mut rx, mut ry) = (x1, y1);
                let (mut rw, mut rh) = (x2, y2);
                if rx > rw { std::mem::swap(&mut rx, &mut rw); }
                if ry > rh { std::mem::swap(&mut ry, &mut rh); }
                let w = rw - rx;
                let h = rh - ry;

                if sel.get() && w > 0 && h > 0 {
                    // punch out selection area to reveal underlying screenshot
                    cr.set_operator(Operator::Clear);
                    cr.rectangle(rx as f64, ry as f64, w as f64, h as f64);
                    let _ = cr.fill();

                    // selection border
                    cr.set_operator(Operator::Over);
                    cr.set_source_rgb(1.0, 1.0, 1.0);
                    cr.set_line_width(2.0);
                    let r = (w.min(h) as f64 * 0.03).clamp(1.0, 8.0);
                    rounded_rectangle(cr, rx as f64, ry as f64, w as f64, h as f64, r);
                    let _ = cr.stroke();
                }

                glib::Propagation::Proceed
            });
        }

        window.show_all();
        window.present();

        if let Some(gdk_win) = window.window() {
            if let Some(cursor) = gdk::Cursor::for_display(&window.display(), gdk::CursorType::Crosshair) {
                gdk_win.set_cursor(Some(&cursor));
            }
        }

        Self { window }
    }
}

fn rounded_rectangle(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    cr.move_to(x + r, y);
    cr.line_to(x + w - r, y);
    cr.arc(x + w - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0);
    cr.line_to(x + w, y + h - r);
    cr.arc(x + w - r, y + h - r, r, 0.0, std::f64::consts::FRAC_PI_2);
    cr.line_to(x + r, y + h);
    cr.arc(x + r, y + h - r, r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
    cr.line_to(x, y + r);
    cr.arc(x + r, y + r, r, std::f64::consts::PI, -std::f64::consts::FRAC_PI_2);
    cr.close_path();
}
