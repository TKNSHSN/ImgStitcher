use eframe::egui;
use image::{codecs::jpeg::JpegEncoder, ImageEncoder, RgbaImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

use crate::compose::{canvas as canvas_mod, linear};
use crate::model::{AppState, Mode};

pub fn save_dialog(state: &AppState) -> Result<Option<PathBuf>, String> {
    let Some(img) = render_full(state) else {
        return Err("没有可导出的内容".to_string());
    };
    let path = rfd::FileDialog::new()
        .add_filter("PNG", &["png"])
        .add_filter("JPEG", &["jpg", "jpeg"])
        .add_filter("WebP", &["webp"])
        .set_file_name("stitched.png")
        .save_file();
    let Some(path) = path else { return Ok(None) };
    save_to(&img, &path)?;
    Ok(Some(path))
}

fn save_to(img: &RgbaImage, path: &PathBuf) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "png".to_string());
    match ext.as_str() {
        "jpg" | "jpeg" => {
            let file = File::create(path).map_err(|e| e.to_string())?;
            let mut w = BufWriter::new(file);
            // JPEG does not support alpha; flatten to RGB on white background.
            let (w_px, h_px) = img.dimensions();
            let mut rgb = image::RgbImage::new(w_px, h_px);
            for (x, y, p) in img.enumerate_pixels() {
                let a = p.0[3] as f32 / 255.0;
                let r = (p.0[0] as f32 * a + 255.0 * (1.0 - a)) as u8;
                let g = (p.0[1] as f32 * a + 255.0 * (1.0 - a)) as u8;
                let b = (p.0[2] as f32 * a + 255.0 * (1.0 - a)) as u8;
                rgb.put_pixel(x, y, image::Rgb([r, g, b]));
            }
            JpegEncoder::new_with_quality(&mut w, 92)
                .write_image(
                    rgb.as_raw(),
                    rgb.width(),
                    rgb.height(),
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        _ => img.save(path).map_err(|e| e.to_string()),
    }
}

fn render_full(state: &AppState) -> Option<RgbaImage> {
    match state.mode {
        Mode::Vertical | Mode::Horizontal => linear::render(state),
        Mode::Canvas => render_canvas(state),
    }
}

fn render_canvas(state: &AppState) -> Option<RgbaImage> {
    let bbox = canvas_mod::bounding_box(&state.images)?;
    let w = bbox.width().ceil().max(1.0) as u32;
    let h = bbox.height().ceil().max(1.0) as u32;
    let bg = linear::color32_to_rgba(state.border.color);
    let mut canvas: RgbaImage = image::ImageBuffer::from_pixel(w, h, image::Rgba(bg));
    for it in &state.images {
        if let Some(full) = &it.full {
            let r = it.canvas_rect();
            let x = (r.left() - bbox.left()).round() as i64;
            let y = (r.top() - bbox.top()).round() as i64;
            image::imageops::overlay(&mut canvas, full.as_ref(), x, y);
        }
    }
    Some(canvas)
}

// Keep egui import alive for downstream code referencing it through this module.
fn _silence_unused(_: &egui::Context) {}
