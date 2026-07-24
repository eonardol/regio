use std::io::Cursor;
use std::sync::Mutex;
use image::RgbaImage;

pub struct OcrEngine(Mutex<leptess::LepTess>);

impl OcrEngine {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let lt = leptess::LepTess::new(None, "eng")?;
        Ok(Self(Mutex::new(lt)))
    }

    pub fn recognize(&self, image: &RgbaImage) -> Result<String, Box<dyn std::error::Error>> {
        let mut buf = Cursor::new(Vec::new());
        let dyn_img = image::DynamicImage::from(image.clone());
        dyn_img.write_to(&mut buf, image::ImageFormat::Png)?;

        let mut lt = self.0.lock().expect("OCR mutex poisoned");
        lt.set_image_from_mem(buf.get_ref())?;
        let text = lt.get_utf8_text()?;
        Ok(text.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ocr_engine_creation() {
        let engine = OcrEngine::new();
        assert!(engine.is_ok(), "Tesseract should be installed for tests");
    }

    #[test]
    fn test_recognize_empty_image() {
        let engine = OcrEngine::new().expect("Tesseract required");
        let img = RgbaImage::new(100, 100);
        let result = engine.recognize(&img);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_recognize_white_image() {
        let engine = OcrEngine::new().expect("Tesseract required");
        let img = RgbaImage::from_pixel(100, 100, image::Rgba([255, 255, 255, 255]));
        let result = engine.recognize(&img);
        assert!(result.is_ok());
    }
}
