use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::compose::canvas;
use crate::model::{AppState, SnapGuide};

pub fn show(state: &mut AppState, ui: &mut egui::Ui) {
    if state.images.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.heading("画布为空");
            ui.label("导入图片后，可在此自由摆放。");
        });
        return;
    }

    // Selected image scale slider (top of canvas area)
    if let Some(idx) = state.selected_index() {
        ui.horizontal(|ui| {
            ui.label("已选中：");
            ui.label(
                egui::RichText::new(&state.images[idx].name).strong(),
            );
            ui.separator();
            let mut s = state.images[idx].user_scale;
            if ui
                .add(egui::Slider::new(&mut s, 0.1..=3.0).text("等比缩放").suffix("×"))
                .changed()
            {
                state.images[idx].user_scale = s.clamp(0.05, 8.0);
            }
            if ui.small_button("重置").clicked() {
                state.images[idx].user_scale = 1.0;
            }
            ui.separator();
            ui.label(
                egui::RichText::new(format!(
                    "视图缩放 {:.0}%  ·  Ctrl+滚轮缩放 · Shift+滚轮横向滚动",
                    state.canvas_view_zoom * 100.0
                ))
                .small()
                .weak(),
            );
        });
        ui.separator();
    } else {
        ui.label(
            egui::RichText::new(
                "点击图片选中后可单独调整大小 · 滚轮上下滚动 · Shift+滚轮左右 · Ctrl+滚轮缩放",
            )
            .small()
            .weak(),
        );
        ui.separator();
    }

    let available = ui.available_size();
    let (response, painter) = ui.allocate_painter(available, Sense::click_and_drag());
    let origin = response.rect.min;
    let viewport = response.rect;

    // Background
    painter.rect_filled(
        viewport,
        egui::Rounding::same(6.0),
        Color32::from_gray(28),
    );

    state.snap_guides.clear();

    // Handle wheel input for scrolling / zooming.
    let hovered = response.hovered();
    let (scroll_delta, zoom_delta, modifiers, pointer_pos) = ui.input(|i| {
        (
            i.smooth_scroll_delta,
            i.zoom_delta(),
            i.modifiers,
            i.pointer.hover_pos(),
        )
    });
    if hovered {
        if modifiers.ctrl || modifiers.command {
            // Ctrl+wheel zoom; anchor at pointer.
            let factor = if scroll_delta.y.abs() > 0.0 {
                (scroll_delta.y * 0.005).exp()
            } else {
                zoom_delta
            };
            if (factor - 1.0).abs() > 1e-4 {
                let old_zoom = state.canvas_view_zoom;
                let new_zoom = (old_zoom * factor).clamp(0.05, 8.0);
                let anchor = pointer_pos.unwrap_or(viewport.center());
                // World point under pointer should stay fixed:
                // world = (anchor - origin - offset) / zoom
                // After zoom change: new_offset = anchor - origin - world * new_zoom
                let anchor_rel = anchor - origin;
                let world = (anchor_rel - state.canvas_view_offset) / old_zoom;
                state.canvas_view_offset = anchor_rel - world * new_zoom;
                state.canvas_view_zoom = new_zoom;
            }
        } else if modifiers.shift {
            // Horizontal scroll.
            state.canvas_view_offset.x +=
                if scroll_delta.x.abs() > 0.0 { scroll_delta.x } else { scroll_delta.y };
        } else {
            // Default scroll: both axes.
            state.canvas_view_offset += scroll_delta;
        }
    }

    // Middle-button or space+drag pan.
    let space_held = ui.input(|i| i.key_down(egui::Key::Space));
    let middle_drag = response.dragged_by(egui::PointerButton::Middle);
    if middle_drag || (space_held && response.dragged()) {
        state.canvas_view_offset += response.drag_delta();
    }

    let view_scale = state.canvas_view_zoom;
    let view_offset = state.canvas_view_offset;

    // Pick / drag image with left button.
    let left_pressed = response.drag_started_by(egui::PointerButton::Primary)
        || (response.clicked_by(egui::PointerButton::Primary));
    if left_pressed && !space_held {
        if let Some(pos) = response.interact_pointer_pos() {
            let mut hit: Option<u64> = None;
            for it in state.images.iter().rev() {
                let r = world_to_screen(it.canvas_rect(), origin, view_offset, view_scale);
                if r.contains(pos) {
                    hit = Some(it.id);
                    break;
                }
            }
            state.selected_id = hit;
            state.dragging_canvas_id = if response.drag_started_by(egui::PointerButton::Primary) {
                hit
            } else {
                None
            };
        }
    }
    if response.drag_stopped() {
        state.dragging_canvas_id = None;
    }

    if let Some(drag_id) = state.dragging_canvas_id {
        if !middle_drag && !space_held {
            let delta_screen = response.drag_delta();
            let delta_world = delta_screen / view_scale;

            if let Some(idx) = state.images.iter().position(|i| i.id == drag_id) {
                state.images[idx].canvas_pos += delta_world;
            }

            if state.canvas_snap {
                let (dragging_rect, others) = {
                    let idx = state
                        .images
                        .iter()
                        .position(|i| i.id == drag_id)
                        .unwrap();
                    let dragging_rect = state.images[idx].canvas_rect();
                    let others: Vec<Rect> = state
                        .images
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| *j != idx)
                        .map(|(_, it)| it.canvas_rect())
                        .collect();
                    (dragging_rect, others)
                };
                let snap = canvas::compute_snap(
                    dragging_rect,
                    &others,
                    state.canvas_snap_threshold / view_scale,
                );
                if let Some(idx) = state.images.iter().position(|i| i.id == drag_id) {
                    state.images[idx].canvas_pos += snap.delta;
                }
                if let Some(x) = snap.guide_x {
                    let sx = origin.x + view_offset.x + x * view_scale;
                    state.snap_guides.push(SnapGuide {
                        from: egui::pos2(sx, viewport.top()),
                        to: egui::pos2(sx, viewport.bottom()),
                    });
                }
                if let Some(y) = snap.guide_y {
                    let sy = origin.y + view_offset.y + y * view_scale;
                    state.snap_guides.push(SnapGuide {
                        from: egui::pos2(viewport.left(), sy),
                        to: egui::pos2(viewport.right(), sy),
                    });
                }
            }
        }
    }

    // Clip drawing to the viewport.
    let clip = painter.clip_rect();
    let painter = painter.with_clip_rect(viewport.intersect(clip));

    // Draw images
    let n = state.images.len();
    for i in 0..n {
        let it = &state.images[i];
        if let Some(tex) = &it.thumb {
            let r = world_to_screen(it.canvas_rect(), origin, view_offset, view_scale);
            painter.image(
                tex.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            let stroke = if Some(it.id) == state.selected_id {
                Stroke::new(2.5, Color32::from_rgb(80, 180, 255))
            } else if Some(it.id) == state.dragging_canvas_id {
                Stroke::new(2.0, Color32::from_rgb(80, 180, 255))
            } else {
                Stroke::new(1.0, Color32::from_gray(80))
            };
            painter.rect_stroke(r, egui::Rounding::same(2.0), stroke);
        }
    }

    // Snap guides
    for g in &state.snap_guides {
        painter.line_segment(
            [g.from, g.to],
            Stroke::new(1.0, Color32::from_rgb(80, 180, 255)),
        );
    }

    // Scrollbars
    if let Some(bbox) = canvas::bounding_box(&state.images) {
        let world_min = bbox.min;
        let world_max = bbox.max;
        let view_world_min = -view_offset / view_scale;
        let view_world_max = view_world_min + viewport.size() / view_scale;

        let total_min_x = world_min.x.min(view_world_min.x);
        let total_max_x = world_max.x.max(view_world_max.x);
        let total_min_y = world_min.y.min(view_world_min.y);
        let total_max_y = world_max.y.max(view_world_max.y);

        // Horizontal
        let total_w = (total_max_x - total_min_x).max(1.0);
        let frac_w_start = (view_world_min.x - total_min_x) / total_w;
        let frac_w_end = (view_world_max.x - total_min_x) / total_w;
        let bar_h = 8.0;
        let track_h = Rect::from_min_max(
            egui::pos2(viewport.left() + 4.0, viewport.bottom() - bar_h - 4.0),
            egui::pos2(viewport.right() - 12.0, viewport.bottom() - 4.0),
        );
        painter.rect_filled(track_h, egui::Rounding::same(4.0), Color32::from_gray(40));
        let thumb_h = Rect::from_min_max(
            egui::pos2(
                track_h.left() + track_h.width() * frac_w_start.clamp(0.0, 1.0),
                track_h.top(),
            ),
            egui::pos2(
                track_h.left() + track_h.width() * frac_w_end.clamp(0.0, 1.0),
                track_h.bottom(),
            ),
        );
        painter.rect_filled(thumb_h, egui::Rounding::same(4.0), Color32::from_gray(90));

        // Vertical
        let total_h_w = (total_max_y - total_min_y).max(1.0);
        let frac_h_start = (view_world_min.y - total_min_y) / total_h_w;
        let frac_h_end = (view_world_max.y - total_min_y) / total_h_w;
        let track_v = Rect::from_min_max(
            egui::pos2(viewport.right() - bar_h - 4.0, viewport.top() + 4.0),
            egui::pos2(viewport.right() - 4.0, viewport.bottom() - 12.0),
        );
        painter.rect_filled(track_v, egui::Rounding::same(4.0), Color32::from_gray(40));
        let thumb_v = Rect::from_min_max(
            egui::pos2(
                track_v.left(),
                track_v.top() + track_v.height() * frac_h_start.clamp(0.0, 1.0),
            ),
            egui::pos2(
                track_v.right(),
                track_v.top() + track_v.height() * frac_h_end.clamp(0.0, 1.0),
            ),
        );
        painter.rect_filled(thumb_v, egui::Rounding::same(4.0), Color32::from_gray(90));
    }
}

fn world_to_screen(world: Rect, origin: Pos2, offset: Vec2, scale: f32) -> Rect {
    let min = origin + offset + Vec2::new(world.left() * scale, world.top() * scale);
    let size = Vec2::new(world.width() * scale, world.height() * scale);
    Rect::from_min_size(min, size)
}
