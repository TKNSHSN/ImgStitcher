use eframe::egui;

use crate::model::{AppState, Mode};
use crate::ui;

pub struct MyApp {
    pub state: AppState,
    pub preview_cache: ui::preview::PreviewCache,
}

impl MyApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            state: AppState::default(),
            preview_cache: ui::preview::PreviewCache::default(),
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<_> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            let loaded = crate::io::load_images(dropped, self.state.quality_max_edge);
            for (path, img, size, orig) in loaded {
                let id = self.state.alloc_id();
                let name = crate::io::file_name_of(&path);
                self.state.images.push(crate::model::ImageItem::new(
                    id, path, name, size, orig, img,
                ));
            }
            crate::sort::natural_sort(&mut self.state.images);
            crate::io::ensure_thumbs(&mut self.state.images, ctx);
            self.state.status = format!(
                "已加载 {} 张图片 · 预览品质 {} px",
                self.state.images.len(),
                self.state.quality_max_edge
            );
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_files(ctx);
        crate::io::ensure_thumbs(&mut self.state.images, ctx);

        egui::TopBottomPanel::top("toolbar")
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui::toolbar::show(&mut self.state, ui, ctx);
                ui.add_space(4.0);
            });

        egui::TopBottomPanel::bottom("status")
            .resizable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&self.state.status).small().weak());
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!(
                            "图片: {}  · 内存约 {} MB · 预览品质 {} px",
                            self.state.images.len(),
                            self.state.total_bytes() / (1024 * 1024),
                            self.state.quality_max_edge,
                        ))
                        .small()
                        .weak(),
                    );
                    if self.state.selected_id.is_some() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new("已选中 1 张图片")
                                .small()
                                .color(egui::Color32::from_rgb(120, 200, 255)),
                        );
                    }
                });
            });

        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(280.0)
            .width_range(220.0..=420.0)
            .show(ctx, |ui| {
                ui::sidebar::show(&mut self.state, ui, ctx);
            });

        egui::CentralPanel::default().show(ctx, |ui| match self.state.mode {
            Mode::Vertical | Mode::Horizontal => {
                ui::preview::show(&mut self.state, &mut self.preview_cache, ui, ctx);
            }
            Mode::Canvas => {
                ui::canvas_view::show(&mut self.state, ui);
            }
        });
    }
}
