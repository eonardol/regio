use image::RgbaImage;

pub struct CaptureData {
    pub rgba: Vec<u8>,
    pub width: i32,
    pub height: i32,
}

pub struct ScreenCapture;

impl ScreenCapture {
    pub fn capture_fullscreen() -> Result<CaptureData, String> {
        let screens = screenshots::Screen::all();
        let primary = screens.into_iter().next().ok_or("No screen found")?;
        let img = primary.capture().ok_or("Capture failed")?;
        let decoded = image::load_from_memory(img.buffer())
            .map_err(|e| format!("Image decode: {}", e))?;
        let rgba = decoded.to_rgba8();
        let (w, h) = (rgba.width() as i32, rgba.height() as i32);
        Ok(CaptureData {
            rgba: rgba.into_raw(),
            width: w,
            height: h,
        })
    }

    pub fn crop_region(full: &RgbaImage, x: i32, y: i32, w: i32, h: i32) -> RgbaImage {
        let x = x.max(0) as u32;
        let y = y.max(0) as u32;
        let w = (w as u32).min(full.width().saturating_sub(x));
        let h = (h as u32).min(full.height().saturating_sub(y));
        let sub = image::imageops::crop_imm(full, x, y, w, h);
        sub.to_image()
    }
}
