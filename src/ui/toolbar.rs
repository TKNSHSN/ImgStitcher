use eframe::egui;

use crate::model::{Align, AppState, Mode};

pub fn show(state: &mut AppState, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.horizontal_wrapped(|ui| {
        if ui.button("📂 导入图片").clicked() {
            let paths = crate::io::pick_files();
            if !paths.is_empty() {
                let loaded = crate::io::load_images(paths, state.quality_max_edge);
                for (path, img, size, orig) in loaded {
                    let id = state.alloc_id();
                    let name = crate::io::file_name_of(&path);
                    state.images.push(crate::model::ImageItem::new(
                        id, path, name, size, orig, img,
                    ));
                }
                crate::sort::natural_sort(&mut state.images);
                crate::io::ensure_thumbs(&mut state.images, ctx);
                state.status = format!(
                    "已加载 {} 张图片 · 预览品质 {} px",
                    state.images.len(),
                    state.quality_max_edge
                );
            }
        }

        if ui.button("🗑 清空").clicked() {
            state.images.clear();
            state.selected_id = None;
            state.status = String::from("已清空");
        }

        ui.separator();
        ui.label("模式：");
        for m in [Mode::Vertical, Mode::Horizontal, Mode::Canvas] {
            ui.selectable_value(&mut state.mode, m, m.label());
        }

        ui.separator();
        match state.mode {
            Mode::Vertical | Mode::Horizontal => {
                ui.label("对齐：");
                for a in [Align::StartOrTop, Align::Center, Align::EndOrBottom] {
                    ui.selectable_value(&mut state.align, a, a.label(state.mode));
                }
                ui.checkbox(&mut state.auto_resize, "自动调整大小")
                    .on_hover_text("上下拼接时所有图等宽；左右拼接时所有图等高（按最小边对齐，不放大）");
            }
            Mode::Canvas => {
                ui.checkbox(&mut state.canvas_snap, "吸附");
                ui.add(
                    egui::Slider::new(&mut state.canvas_snap_threshold, 0.0..=40.0)
                        .text("吸附阈值"),
                );
            }
        }

        ui.separator();
        ui.label("边框：");
        let mut color = state.border.color;
        if egui::color_picker::color_edit_button_srgba(
            ui,
            &mut color,
            egui::color_picker::Alpha::OnlyBlend,
        )
        .changed()
        {
            state.border.color = color;
        }
        ui.add(
            egui::DragValue::new(&mut state.border.thickness)
                .speed(0.5)
                .range(0.0..=200.0)
                .suffix(" px"),
        );

        ui.separator();
        ui.label("预览品质：");
        let mut q = state.quality_max_edge as i32;
        let resp = ui.add(
            egui::Slider::new(&mut q, 512..=4096)
                .suffix(" px")
                .step_by(64.0),
        );
        if resp.drag_stopped() || resp.lost_focus() {
            let new_q = q as u32;
            if new_q != state.quality_max_edge {
                state.quality_max_edge = new_q;
                let paths: Vec<_> = state.images.iter().map(|i| i.path.clone()).collect();
                let prev_meta: Vec<(u64, f32, egui::Pos2)> = state
                    .images
                    .iter()
                    .map(|i| (i.id, i.user_scale, i.canvas_pos))
                    .collect();
                state.images.clear();
                let loaded = crate::io::load_images(paths, state.quality_max_edge);
                for (idx, (path, img, size, orig)) in loaded.into_iter().enumerate() {
                    let (kept_id, user_scale, pos) = prev_meta
                        .get(idx)
                        .copied()
                        .unwrap_or((state.alloc_id(), 1.0, egui::pos2(40.0, 40.0)));
                    let name = crate::io::file_name_of(&path);
                    let mut it = crate::model::ImageItem::new(
                        kept_id, path, name, size, orig, img,
                    );
                    it.user_scale = user_scale;
                    it.canvas_pos = pos;
                    state.images.push(it);
                }
                crate::io::ensure_thumbs(&mut state.images, ctx);
                state.status = format!("已按 {} px 重新加载", state.quality_max_edge);
            }
        }

        ui.separator();
        if ui.button("💾 导出").clicked() {
            match crate::export::save_dialog(state) {
                Ok(Some(p)) => state.status = format!("已导出: {}（预览品质合成）", p.display()),
                Ok(None) => {}
                Err(e) => state.status = format!("导出失败: {}", e),
            }
        }
    });

    ui.label(
        egui::RichText::new(
            "提示：图片以「预览品质」加载并合成，导出文件即预览精度。如需更清晰，提高预览品质后重新加载。",
        )
        .small()
        .weak(),
    );
}
