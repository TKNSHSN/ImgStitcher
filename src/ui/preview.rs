use eframe::egui;
use image::RgbaImage;

use crate::compose::linear;
use crate::model::{AppState, Mode};

pub struct PreviewCache {
    pub signature: u64,
    pub texture: Option<egui::TextureHandle>,
    pub size_px: (u32, u32),
}

impl Default for PreviewCache {
    fn default() -> Self {
        Self {
            signature: 0,
            texture: None,
            size_px: (0, 0),
        }
    }
}

pub fn show(
    state: &mut AppState,
    cache: &mut PreviewCache,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
) {
    if state.images.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.heading("暂未导入图片");
            ui.label("点击顶部「导入图片」开始，或将图片直接拖入窗口。");
        });
        return;
    }

    let sig = signature(state);
    if sig != cache.signature || cache.texture.is_none() {
        if let Some(img) = linear::render_preview(state, 1600) {
            cache.size_px = linear::compute_canvas_size(state);
            let tex = upload(ctx, &img);
            cache.texture = Some(tex);
        } else {
            cache.texture = None;
            cache.size_px = (0, 0);
        }
        cache.signature = sig;
    }

    ui.horizontal(|ui| {
        ui.label(format!(
            "输出尺寸: {} × {} px",
            cache.size_px.0, cache.size_px.1
        ));
        ui.separator();
        ui.add(
            egui::Slider::new(&mut state.preview_zoom, 0.1..=2.0)
                .text("预览缩放"),
        );
    });
    ui.separator();

    let Some(tex) = &cache.texture else { return };

    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let size = tex.size_vec2() * state.preview_zoom;
            ui.add(
                egui::Image::new(tex)
                    .fit_to_exact_size(size)
                    .rounding(egui::Rounding::same(4.0)),
            );
        });
}

fn upload(ctx: &egui::Context, img: &RgbaImage) -> egui::TextureHandle {
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    ctx.load_texture("preview", color, egui::TextureOptions::LINEAR)
}

fn signature(state: &AppState) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    mode_tag(state.mode).hash(&mut h);
    align_tag(state.align).hash(&mut h);
    let c = state.border.color;
    c.r().hash(&mut h);
    c.g().hash(&mut h);
    c.b().hash(&mut h);
    c.a().hash(&mut h);
    (state.border.thickness.to_bits()).hash(&mut h);
    for it in &state.images {
        it.id.hash(&mut h);
        it.size_px.0.hash(&mut h);
        it.size_px.1.hash(&mut h);
    }
    h.finish()
}

fn mode_tag(m: Mode) -> u8 {
    match m {
        Mode::Vertical => 0,
        Mode::Horizontal => 1,
        Mode::Canvas => 2,
    }
}

fn align_tag(a: crate::model::Align) -> u8 {
    match a {
        crate::model::Align::StartOrTop => 0,
        crate::model::Align::Center => 1,
        crate::model::Align::EndOrBottom => 2,
    }
}
