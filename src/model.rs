use eframe::egui;
use image::DynamicImage;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone)]
pub struct ImageItem {
    pub id: u64,
    pub path: PathBuf,
    pub name: String,
    /// Pixel size of the preview-quality image actually held in memory.
    pub size_px: (u32, u32),
    /// Original pixel size of the source file (for user display only).
    pub orig_size_px: (u32, u32),
    /// Preview-quality cached image (already downsampled at load time).
    pub full: Option<Arc<DynamicImage>>,
    pub thumb: Option<egui::TextureHandle>,
    /// User-controlled scale (applied on top of preview size).
    pub user_scale: f32,
    // Canvas mode state
    pub canvas_pos: egui::Pos2,
}

impl ImageItem {
    pub fn new(
        id: u64,
        path: PathBuf,
        name: String,
        size_px: (u32, u32),
        orig_size_px: (u32, u32),
        full: Arc<DynamicImage>,
    ) -> Self {
        Self {
            id,
            path,
            name,
            size_px,
            orig_size_px,
            full: Some(full),
            thumb: None,
            user_scale: 1.0,
            canvas_pos: egui::pos2(40.0, 40.0),
        }
    }

    /// Effective size in image pixels (after user-controlled scale).
    pub fn effective_size(&self) -> (f32, f32) {
        (
            self.size_px.0 as f32 * self.user_scale,
            self.size_px.1 as f32 * self.user_scale,
        )
    }

    pub fn canvas_rect(&self) -> egui::Rect {
        let (w, h) = self.effective_size();
        egui::Rect::from_min_size(self.canvas_pos, egui::vec2(w, h))
    }

    pub fn estimated_bytes(&self) -> usize {
        let (w, h) = self.size_px;
        (w as usize) * (h as usize) * 4
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Vertical,
    Horizontal,
    Canvas,
}

impl Mode {
    pub fn label(&self) -> &'static str {
        match self {
            Mode::Vertical => "上下拼接",
            Mode::Horizontal => "左右拼接",
            Mode::Canvas => "画布模式",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    StartOrTop,
    Center,
    EndOrBottom,
}

impl Align {
    pub fn label(&self, mode: Mode) -> &'static str {
        match (mode, self) {
            (Mode::Vertical, Align::StartOrTop) => "靠左",
            (Mode::Vertical, Align::Center) => "居中",
            (Mode::Vertical, Align::EndOrBottom) => "靠右",
            (Mode::Horizontal, Align::StartOrTop) => "靠上",
            (Mode::Horizontal, Align::Center) => "居中",
            (Mode::Horizontal, Align::EndOrBottom) => "靠下",
            (Mode::Canvas, _) => "-",
        }
    }
}

#[derive(Clone, Copy)]
pub struct BorderStyle {
    pub color: egui::Color32,
    pub thickness: f32,
}

impl Default for BorderStyle {
    fn default() -> Self {
        Self {
            color: egui::Color32::TRANSPARENT,
            thickness: 0.0,
        }
    }
}

pub struct SnapGuide {
    pub from: egui::Pos2,
    pub to: egui::Pos2,
}

pub struct AppState {
    pub images: Vec<ImageItem>,
    pub mode: Mode,
    pub align: Align,
    pub border: BorderStyle,
    /// Auto-resize: equal width (Vertical) / equal height (Horizontal).
    pub auto_resize: bool,
    pub canvas_snap: bool,
    pub canvas_snap_threshold: f32,
    pub next_id: u64,
    pub status: String,
    pub preview_zoom: f32,
    pub selected_id: Option<u64>,
    pub dragging_canvas_id: Option<u64>,
    pub snap_guides: Vec<SnapGuide>,
    /// Preview-quality cap (max edge in px) used during decode.
    pub quality_max_edge: u32,
    /// Canvas viewport state.
    pub canvas_view_offset: egui::Vec2,
    pub canvas_view_zoom: f32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            images: Vec::new(),
            mode: Mode::Vertical,
            align: Align::Center,
            border: BorderStyle::default(),
            auto_resize: false,
            canvas_snap: true,
            canvas_snap_threshold: 12.0,
            next_id: 1,
            status: String::from("就绪 · 图片以预览品质加载"),
            preview_zoom: 1.0,
            selected_id: None,
            dragging_canvas_id: None,
            snap_guides: Vec::new(),
            quality_max_edge: 1600,
            canvas_view_offset: egui::vec2(20.0, 20.0),
            canvas_view_zoom: 0.5,
        }
    }
}

impl AppState {
    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn selected_index(&self) -> Option<usize> {
        let id = self.selected_id?;
        self.images.iter().position(|i| i.id == id)
    }

    pub fn total_bytes(&self) -> usize {
        self.images.iter().map(|i| i.estimated_bytes()).sum()
    }
}
