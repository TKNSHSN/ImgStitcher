use eframe::egui;
use image::{DynamicImage, GenericImageView};
use image::imageops::FilterType;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::model::ImageItem;

pub fn pick_files() -> Vec<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            "图片",
            &["png", "jpg", "jpeg", "bmp", "gif", "tiff", "webp"],
        )
        .pick_files()
        .unwrap_or_default()
}

/// Returned shape: (path, scaled_image, scaled_size, original_size)
pub fn load_images(
    paths: Vec<PathBuf>,
    max_edge: u32,
) -> Vec<(PathBuf, Arc<DynamicImage>, (u32, u32), (u32, u32))> {
    paths
        .into_par_iter()
        .filter_map(|p| match image::open(&p) {
            Ok(img) => {
                let orig = img.dimensions();
                let (w, h) = orig;
                let max = w.max(h);
                let scaled = if max > max_edge {
                    let s = max_edge as f32 / max as f32;
                    let nw = (w as f32 * s).round().max(1.0) as u32;
                    let nh = (h as f32 * s).round().max(1.0) as u32;
                    img.resize_exact(nw, nh, FilterType::Triangle)
                } else {
                    img
                };
                let size = scaled.dimensions();
                Some((p, Arc::new(scaled), size, orig))
            }
            Err(e) => {
                log::warn!("无法解码图片 {:?}: {}", p, e);
                None
            }
        })
        .collect()
}

pub fn make_thumbnail(ctx: &egui::Context, name: &str, img: &DynamicImage) -> egui::TextureHandle {
    let thumb = img.thumbnail(192, 192);
    let rgba = thumb.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
}

pub fn ensure_thumbs(items: &mut [ImageItem], ctx: &egui::Context) {
    for it in items.iter_mut() {
        if it.thumb.is_none() {
            if let Some(full) = &it.full {
                it.thumb = Some(make_thumbnail(ctx, &format!("thumb-{}", it.id), full));
            }
        }
    }
}

pub fn file_name_of(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("image")
        .to_string()
}
