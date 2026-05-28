use eframe::egui::{self, Pos2, Rect, Vec2};

use crate::model::ImageItem;

#[derive(Clone, Copy)]
pub struct SnapResult {
    pub delta: Vec2,
    pub guide_x: Option<f32>,
    pub guide_y: Option<f32>,
}

/// Compute snap offset for a dragged rect against a list of static rects.
///
/// Strategy:
/// 1. Resolve overlap first: if `dragging` overlaps another rect, push it out
///    along the smallest axis so the two no longer overlap (avoid "重合").
/// 2. Then, within `threshold` px, snap edges / centers to nearby rect edges /
///    centers (avoid "间距大").
pub fn compute_snap(dragging: Rect, others: &[Rect], threshold: f32) -> SnapResult {
    let mut dx = 0.0_f32;
    let mut dy = 0.0_f32;

    // --- 1) Push out of overlap ---
    for o in others {
        let inter = dragging.intersect(*o);
        if inter.width() > 0.0 && inter.height() > 0.0 {
            // smallest axis push-out
            let push_right = o.right() - dragging.left();
            let push_left = dragging.right() - o.left();
            let push_down = o.bottom() - dragging.top();
            let push_up = dragging.bottom() - o.top();
            let (px, dir_x) = if push_left < push_right {
                (push_left, -1.0)
            } else {
                (push_right, 1.0)
            };
            let (py, dir_y) = if push_up < push_down {
                (push_up, -1.0)
            } else {
                (push_down, 1.0)
            };
            if px < py {
                dx += dir_x * px;
            } else {
                dy += dir_y * py;
            }
        }
    }

    // The candidate rect after overlap resolution.
    let candidate = dragging.translate(Vec2::new(dx, dy));

    // --- 2) Edge / center snapping within threshold ---
    let mut best_dx: Option<f32> = None;
    let mut best_dy: Option<f32> = None;
    let mut guide_x: Option<f32> = None;
    let mut guide_y: Option<f32> = None;

    let drag_xs = [candidate.left(), candidate.center().x, candidate.right()];
    let drag_ys = [candidate.top(), candidate.center().y, candidate.bottom()];

    for o in others {
        let other_xs = [o.left(), o.center().x, o.right()];
        let other_ys = [o.top(), o.center().y, o.bottom()];

        for dx_src in drag_xs.iter() {
            for ox in other_xs.iter() {
                let d = ox - dx_src;
                if d.abs() <= threshold {
                    if best_dx.map_or(true, |b: f32| d.abs() < b.abs()) {
                        best_dx = Some(d);
                        guide_x = Some(*ox);
                    }
                }
            }
        }
        for dy_src in drag_ys.iter() {
            for oy in other_ys.iter() {
                let d = oy - dy_src;
                if d.abs() <= threshold {
                    if best_dy.map_or(true, |b: f32| d.abs() < b.abs()) {
                        best_dy = Some(d);
                        guide_y = Some(*oy);
                    }
                }
            }
        }
    }

    if let Some(d) = best_dx {
        dx += d;
    }
    if let Some(d) = best_dy {
        dy += d;
    }

    SnapResult {
        delta: Vec2::new(dx, dy),
        guide_x,
        guide_y,
    }
}

pub fn bounding_box(items: &[ImageItem]) -> Option<Rect> {
    if items.is_empty() {
        return None;
    }
    let mut min = Pos2::new(f32::INFINITY, f32::INFINITY);
    let mut max = Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    for it in items {
        let r = it.canvas_rect();
        min.x = min.x.min(r.left());
        min.y = min.y.min(r.top());
        max.x = max.x.max(r.right());
        max.y = max.y.max(r.bottom());
    }
    Some(Rect::from_min_max(min, max))
}
