//! Client-side avatar cropping, rotation, and automatic downscaling before upload.

use std::sync::Arc;

use gpui_kit::{Image, ImageFormat};

#[cfg(not(target_arch = "wasm32"))]
use image::{
    DynamicImage, ImageFormat as ImgFormat, codecs::jpeg::JpegEncoder, imageops::FilterType,
};

#[derive(Clone)]
pub struct AvatarCropDraft {
    pub filename: String,
    pub zoom: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub rotation_quarters: u8,
    pub preview_image: Option<Arc<Image>>,
    #[cfg(not(target_arch = "wasm32"))]
    working_image: Arc<DynamicImage>,
}

impl AvatarCropDraft {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_bytes(filename: String, bytes: &[u8]) -> Result<Self, String> {
        let mut decoded = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
        // Downscale ultra-large camera photos once so interactive crop & export stay instant.
        if decoded.width().max(decoded.height()) > 1600 {
            decoded = decoded.resize(1600, 1600, FilterType::Triangle);
        }
        let mut draft = Self {
            filename,
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            rotation_quarters: 0,
            preview_image: None,
            working_image: Arc::new(decoded),
        };
        draft.refresh_preview();
        Ok(draft)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn cropped_square(&self, output_px: u32, filter: FilterType) -> DynamicImage {
        let rotated = match self.rotation_quarters % 4 {
            1 => self.working_image.rotate90(),
            2 => self.working_image.rotate180(),
            3 => self.working_image.rotate270(),
            _ => (*self.working_image).clone(),
        };
        let (w, h) = (rotated.width(), rotated.height());
        let base_side = w.min(h) as f32;
        let zoom = self.zoom.clamp(1.0, 3.0);
        let crop_side = (base_side / zoom).round().clamp(16.0, base_side) as u32;

        let max_shift_x = ((w - crop_side) as f32) / 2.0;
        let max_shift_y = ((h - crop_side) as f32) / 2.0;
        let center_x = (w as f32) / 2.0 + self.offset_x.clamp(-1.0, 1.0) * max_shift_x;
        let center_y = (h as f32) / 2.0 + self.offset_y.clamp(-1.0, 1.0) * max_shift_y;

        let x = (center_x - (crop_side as f32) / 2.0)
            .round()
            .clamp(0.0, (w - crop_side) as f32) as u32;
        let y = (center_y - (crop_side as f32) / 2.0)
            .round()
            .clamp(0.0, (h - crop_side) as f32) as u32;

        rotated
            .crop_imm(x, y, crop_side, crop_side)
            .resize_exact(output_px, output_px, filter)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn refresh_preview(&mut self) {
        let preview = self.cropped_square(240, FilterType::Triangle);
        let mut buf = std::io::Cursor::new(Vec::new());
        if preview.write_to(&mut buf, ImgFormat::Png).is_ok() {
            self.preview_image = Some(Arc::new(Image::from_bytes(
                ImageFormat::Png,
                buf.into_inner(),
            )));
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn refresh_preview(&mut self) {}

    #[cfg(not(target_arch = "wasm32"))]
    pub fn export_jpeg(&self) -> Result<Vec<u8>, String> {
        let final_img = self.cropped_square(512, FilterType::Lanczos3).to_rgb8();
        let mut out = Vec::new();
        let encoder = JpegEncoder::new_with_quality(&mut out, 88);
        final_img
            .write_with_encoder(encoder)
            .map_err(|e| e.to_string())?;
        Ok(out)
    }

    pub fn reset(&mut self) {
        self.zoom = 1.0;
        self.offset_x = 0.0;
        self.offset_y = 0.0;
        self.rotation_quarters = 0;
        self.refresh_preview();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::AvatarCropDraft;
    use image::{ImageBuffer, ImageFormat, Rgb};

    #[test]
    fn large_image_crops_and_resizes_to_512_jpeg() {
        let img = ImageBuffer::from_fn(1200, 900, |x, y| {
            Rgb([(x % 255) as u8, (y % 255) as u8, 128])
        });
        let mut raw = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut raw, ImageFormat::Png)
            .expect("encode png");

        let mut draft =
            AvatarCropDraft::from_bytes("photo.png".to_string(), &raw.into_inner()).expect("load");
        draft.zoom = 1.5;
        draft.offset_x = 0.25;
        draft.rotation_quarters = 1;
        draft.refresh_preview();
        assert!(draft.preview_image.is_some());

        let exported = draft.export_jpeg().expect("export jpeg");
        assert!(exported.len() < 500_000);
        let check = image::load_from_memory(&exported).expect("decode exported");
        assert_eq!(check.width(), 512);
        assert_eq!(check.height(), 512);
    }
}
