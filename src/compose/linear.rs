use eframe::egui;
use image::imageops::FilterType;
use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};

use crate::model::{Align, AppState, Mode};

/// Effective per-image size after user_scale and (optionally) auto-resize.
pub fn effective_sizes(state: &AppState) -> Vec<(u32, u32)> {
    let mut sizes: Vec<(f32, f32)> = state
        .images
        .iter()
        .map(|it| {
            let (w, h) = it.effective_size();
            (w.max(1.0), h.max(1.0))
        })
        .collect();

    if state.auto_resize && !sizes.is_empty() {
        match state.mode {
            Mode::Vertical => {
                let target = sizes
                    .iter()
                    .map(|(w, _)| *w)
                    .fold(f32::INFINITY, f32::min);
                if target.is_finite() && target > 0.0 {
                    for s in sizes.iter_mut() {
                        let scale = target / s.0;
                        s.0 = target;
                        s.1 = (s.1 * scale).max(1.0);
                    }
                }
            }
            Mode::Horizontal => {
                let target = sizes
                    .iter()
                    .map(|(_, h)| *h)
                    .fold(f32::INFINITY, f32::min);
                if target.is_finite() && target > 0.0 {
                    for s in sizes.iter_mut() {
                        let scale = target / s.1;
                        s.1 = target;
                        s.0 = (s.0 * scale).max(1.0);
                    }
                }
            }
            Mode::Canvas => {}
        }
    }

    sizes
        .into_iter()
        .map(|(w, h)| (w.round().max(1.0) as u32, h.round().max(1.0) as u32))
        .collect()
}

pub fn compute_canvas_size(state: &AppState) -> (u32, u32) {
    let sizes = effective_sizes(state);
    let n = sizes.len();
    if n == 0 {
        return (0, 0);
    }
    let b = state.border.thickness.max(0.0) as u32;
    match state.mode {
        Mode::Vertical => {
            let max_w = sizes.iter().map(|(w, _)| *w).max().unwrap_or(0);
            let sum_h: u32 = sizes.iter().map(|(_, h)| *h).sum();
            let w = max_w + 2 * b;
            let h = sum_h + (n as u32 + 1) * b;
            (w, h)
        }
        Mode::Horizontal => {
            let max_h = sizes.iter().map(|(_, h)| *h).max().unwrap_or(0);
            let sum_w: u32 = sizes.iter().map(|(w, _)| *w).sum();
            let w = sum_w + (n as u32 + 1) * b;
            let h = max_h + 2 * b;
            (w, h)
        }
        Mode::Canvas => (0, 0),
    }
}

pub fn render(state: &AppState) -> Option<RgbaImage> {
    if state.images.is_empty() {
        return None;
    }
    let sizes = effective_sizes(state);
    let (w, h) = compute_canvas_size(state);
    if w == 0 || h == 0 {
        return None;
    }
    let bg = color32_to_rgba(state.border.color);
    let mut canvas: RgbaImage = ImageBuffer::from_pixel(w, h, Rgba(bg));
    let b = state.border.thickness.max(0.0) as i64;

    match state.mode {
        Mode::Vertical => {
            let mut y: i64 = b;
            for (it, (iw, ih)) in state.images.iter().zip(sizes.iter()) {
                let Some(full) = &it.full else { continue };
                let resized = if (full.width(), full.height()) != (*iw, *ih) {
                    DynamicImage::ImageRgba8(
                        image::imageops::resize(full.as_ref(), *iw, *ih, FilterType::Triangle),
                    )
                } else {
                    (**full).clone()
                };
                let x = match state.align {
                    Align::StartOrTop => b,
                    Align::Center => b + ((w as i64 - 2 * b - *iw as i64) / 2),
                    Align::EndOrBottom => w as i64 - b - *iw as i64,
                };
                image::imageops::overlay(&mut canvas, &resized, x, y);
                y += *ih as i64 + b;
            }
        }
        Mode::Horizontal => {
            let mut x: i64 = b;
            for (it, (iw, ih)) in state.images.iter().zip(sizes.iter()) {
                let Some(full) = &it.full else { continue };
                let resized = if (full.width(), full.height()) != (*iw, *ih) {
                    DynamicImage::ImageRgba8(
                        image::imageops::resize(full.as_ref(), *iw, *ih, FilterType::Triangle),
                    )
                } else {
                    (**full).clone()
                };
                let y = match state.align {
                    Align::StartOrTop => b,
                    Align::Center => b + ((h as i64 - 2 * b - *ih as i64) / 2),
                    Align::EndOrBottom => h as i64 - b - *ih as i64,
                };
                image::imageops::overlay(&mut canvas, &resized, x, y);
                x += *iw as i64 + b;
            }
        }
        Mode::Canvas => {}
    }
    Some(canvas)
}

pub fn color32_to_rgba(c: egui::Color32) -> [u8; 4] {
    [c.r(), c.g(), c.b(), c.a()]
}

/// Build a preview-size image (max edge ~max_edge px) for live display.
pub fn render_preview(state: &AppState, max_edge: u32) -> Option<RgbaImage> {
    let full = render(state)?;
    let (w, h) = full.dimensions();
    let max = w.max(h);
    if max <= max_edge {
        return Some(full);
    }
    let scale = max_edge as f32 / max as f32;
    let nw = (w as f32 * scale).round() as u32;
    let nh = (h as f32 * scale).round() as u32;
    let dyn_img = DynamicImage::ImageRgba8(full);
    Some(dyn_img.resize_exact(nw, nh, FilterType::Triangle).to_rgba8())
}
