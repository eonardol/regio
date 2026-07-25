use std::env;
use std::io::Cursor;
use std::path::Path;
use std::sync::Mutex;
use image::RgbaImage;

pub struct OcrEngine(Mutex<leptess::LepTess>);

impl OcrEngine {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let custom_path = env::var("TESSDATA_PREFIX").ok();

        let candidate_paths = [
            custom_path.as_deref(),
            Some("/usr/share/tesseract-ocr/5/tessdata"),
            Some("/usr/share/tesseract-ocr/4.00/tessdata"),
            Some("/usr/share/tessdata"),
        ];

        let mut lt = None;

        for path_opt in candidate_paths.into_iter().flatten() {
            if Path::new(path_opt).exists() {
                if let Ok(engine) = leptess::LepTess::new(Some(path_opt), "eng") {
                    lt = Some(engine);
                    break;
                }
            }
        }

        // Fallback: se nessun percorso specifico ha funzionato, prova la risoluzione automatica (None)
        let lt = match lt {
            Some(engine) => engine,
            None => leptess::LepTess::new(None, "eng")?,
        };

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
        assert!(engine.is_ok(), "Tesseract non trovato o lingua 'eng' mancante");
    }

    #[test]
    fn test_recognize_empty_image() {
        let engine = OcrEngine::new().expect("Tesseract richiesto per i test");
        let img = RgbaImage::new(100, 100);
        let result = engine.recognize(&img);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_recognize_white_image() {
        let engine = OcrEngine::new().expect("Tesseract richiesto per i test");
        let img = RgbaImage::from_pixel(100, 100, image::Rgba([255, 255, 255, 255]));
        let result = engine.recognize(&img);
        assert!(result.is_ok());
    }
}