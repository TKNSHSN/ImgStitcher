use eframe::egui;

use crate::model::AppState;

pub fn show(state: &mut AppState, ui: &mut egui::Ui, _ctx: &egui::Context) {
    ui.horizontal(|ui| {
        ui.heading("图片列表");
        ui.label(format!("({})", state.images.len()));
    });
    ui.separator();

    ui.horizontal_wrapped(|ui| {
        if ui.button("按文件名自然排序").clicked() {
            crate::sort::natural_sort(&mut state.images);
            state.status = String::from("已按文件名自然排序");
        }
    });

    ui.add_space(4.0);

    let mut to_remove: Option<u64> = None;
    let mut to_move_up: Option<usize> = None;
    let mut to_move_down: Option<usize> = None;
    let mut to_select: Option<u64> = None;
    let mut scale_changes: Vec<(u64, f32)> = Vec::new();
    let mut reset_scale: Option<u64> = None;
    let selected_id = state.selected_id;

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let n = state.images.len();
            for (idx, item) in state.images.iter().enumerate() {
                let is_selected = Some(item.id) == selected_id;
                let frame = egui::Frame::default()
                    .inner_margin(egui::Margin::same(6.0))
                    .rounding(egui::Rounding::same(6.0))
                    .fill(if is_selected {
                        egui::Color32::from_rgb(40, 70, 110)
                    } else {
                        egui::Color32::TRANSPARENT
                    });
                frame.show(ui, |ui| {
                    let row = ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            let up = ui.add_enabled(idx > 0, egui::Button::new("▲").small());
                            if up.clicked() {
                                to_move_up = Some(idx);
                            }
                            let down = ui
                                .add_enabled(idx + 1 < n, egui::Button::new("▼").small());
                            if down.clicked() {
                                to_move_down = Some(idx);
                            }
                        });
                        if let Some(tex) = &item.thumb {
                            let max = 48.0;
                            let (w, h) = item.size_px;
                            let aspect = w as f32 / h.max(1) as f32;
                            let (tw, th) = if aspect >= 1.0 {
                                (max, max / aspect)
                            } else {
                                (max * aspect, max)
                            };
                            ui.add(
                                egui::Image::new(tex)
                                    .fit_to_exact_size(egui::vec2(tw, th))
                                    .rounding(egui::Rounding::same(4.0)),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(&item.name).strong());
                            let (ew, eh) = item.effective_size();
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} × {} → {:.0} × {:.0}",
                                    item.size_px.0,
                                    item.size_px.1,
                                    ew,
                                    eh
                                ))
                                .weak()
                                .small(),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "原图 {} × {} px",
                                    item.orig_size_px.0, item.orig_size_px.1
                                ))
                                .weak()
                                .small(),
                            );
                        });
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui.small_button("✖").clicked() {
                                    to_remove = Some(item.id);
                                }
                            },
                        );
                    });
                    if row.response.interact(egui::Sense::click()).clicked() {
                        to_select = Some(item.id);
                    }

                    if is_selected {
                        ui.horizontal(|ui| {
                            ui.label("等比缩放：");
                            let mut s = item.user_scale;
                            if ui
                                .add(egui::Slider::new(&mut s, 0.1..=3.0).suffix("×"))
                                .changed()
                            {
                                scale_changes.push((item.id, s));
                            }
                            if ui.small_button("重置").clicked() {
                                reset_scale = Some(item.id);
                            }
                        });
                    }
                });
                ui.add_space(2.0);
            }
        });

    if let Some(id) = to_select {
        state.selected_id = Some(id);
    }
    if let Some(id) = to_remove {
        state.images.retain(|i| i.id != id);
        if state.selected_id == Some(id) {
            state.selected_id = None;
        }
        state.status = String::from("已删除一张图片");
    }
    if let Some(i) = to_move_up {
        if i > 0 {
            state.images.swap(i, i - 1);
        }
    }
    if let Some(i) = to_move_down {
        if i + 1 < state.images.len() {
            state.images.swap(i, i + 1);
        }
    }
    for (id, s) in scale_changes {
        if let Some(it) = state.images.iter_mut().find(|i| i.id == id) {
            it.user_scale = s.clamp(0.05, 8.0);
        }
    }
    if let Some(id) = reset_scale {
        if let Some(it) = state.images.iter_mut().find(|i| i.id == id) {
            it.user_scale = 1.0;
        }
    }
}
