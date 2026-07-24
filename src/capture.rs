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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crop_region_full() {
        let img = RgbaImage::from_raw(100, 100, vec![0u8; 100 * 100 * 4]).unwrap();
        let cropped = ScreenCapture::crop_region(&img, 0, 0, 100, 100);
        assert_eq!(cropped.width(), 100);
        assert_eq!(cropped.height(), 100);
    }

    #[test]
    fn test_crop_region_partial() {
        let img = RgbaImage::from_raw(100, 100, vec![0u8; 100 * 100 * 4]).unwrap();
        let cropped = ScreenCapture::crop_region(&img, 10, 20, 30, 40);
        assert_eq!(cropped.width(), 30);
        assert_eq!(cropped.height(), 40);
    }

    #[test]
    fn test_crop_region_clamps_negative() {
        let img = RgbaImage::from_raw(100, 100, vec![0u8; 100 * 100 * 4]).unwrap();
        let cropped = ScreenCapture::crop_region(&img, -10, -20, 50, 60);
        assert_eq!(cropped.width(), 50);
        assert_eq!(cropped.height(), 60);
    }

    #[test]
    fn test_crop_region_out_of_bounds() {
        let img = RgbaImage::from_raw(100, 100, vec![0u8; 100 * 100 * 4]).unwrap();
        let cropped = ScreenCapture::crop_region(&img, 80, 80, 100, 100);
        assert_eq!(cropped.width(), 20);
        assert_eq!(cropped.height(), 20);
    }

    #[test]
    fn test_crop_region_pixel_accuracy() {
        let mut img = RgbaImage::new(10, 10);
        img.put_pixel(5, 5, image::Rgba([255, 0, 0, 255]));
        let cropped = ScreenCapture::crop_region(&img, 5, 5, 1, 1);
        assert_eq!(cropped.get_pixel(0, 0), &image::Rgba([255, 0, 0, 255]));
    }
}
