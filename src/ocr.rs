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

        let mut lt = self.0.lock().unwrap();
        lt.set_image_from_mem(buf.get_ref())?;
        let text = lt.get_utf8_text()?;
        Ok(text.trim().to_string())
    }
}
