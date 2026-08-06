mod app;
mod icon;
mod mime_manager;

use eframe::egui::{Color32, CornerRadius};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 650.0])
            .with_title("Mimer - MIME Type Manager")
            .with_icon(icon::make_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Mimer",
        options,
        Box::new(|cc| {
            let mut style = (*cc.egui_ctx.global_style()).clone();
            style.visuals = egui::Visuals {
                dark_mode: true,
                override_text_color: Some(Color32::from_rgb(200, 205, 220)),
                faint_bg_color: Color32::from_rgb(18, 18, 24),
                extreme_bg_color: Color32::from_rgb(10, 10, 14),
                code_bg_color: Color32::from_rgb(22, 22, 30),
                warn_fg_color: Color32::from_rgb(255, 180, 60),
                error_fg_color: Color32::from_rgb(240, 80, 80),
                hyperlink_color: Color32::from_rgb(100, 170, 255),
                selection: egui::style::Selection {
                    bg_fill: Color32::from_rgb(40, 70, 110),
                    stroke: egui::Stroke::new(1.0, Color32::from_rgb(60, 120, 200)),
                },
                widgets: egui::style::Widgets {
                    noninteractive: egui::style::WidgetVisuals {
                        bg_fill: Color32::from_rgb(22, 22, 30),
                        weak_bg_fill: Color32::from_rgb(28, 28, 36),
                        bg_stroke: egui::Stroke::new(1.0, Color32::from_rgb(40, 40, 50)),
                        corner_radius: CornerRadius::same(4),
                        fg_stroke: egui::Stroke::new(1.0, Color32::from_rgb(180, 185, 200)),
                        expansion: 0.0,
                    },
                    inactive: egui::style::WidgetVisuals {
                        bg_fill: Color32::from_rgb(28, 28, 36),
                        weak_bg_fill: Color32::from_rgb(35, 35, 45),
                        bg_stroke: egui::Stroke::new(1.0, Color32::from_rgb(45, 45, 55)),
                        corner_radius: CornerRadius::same(5),
                        fg_stroke: egui::Stroke::new(1.5, Color32::from_rgb(190, 195, 210)),
                        expansion: 0.0,
                    },
                    hovered: egui::style::WidgetVisuals {
                        bg_fill: Color32::from_rgb(35, 40, 55),
                        weak_bg_fill: Color32::from_rgb(40, 45, 60),
                        bg_stroke: egui::Stroke::new(1.0, Color32::from_rgb(60, 100, 160)),
                        corner_radius: CornerRadius::same(5),
                        fg_stroke: egui::Stroke::new(2.0, Color32::from_rgb(220, 225, 240)),
                        expansion: 1.0,
                    },
                    active: egui::style::WidgetVisuals {
                        bg_fill: Color32::from_rgb(40, 50, 70),
                        weak_bg_fill: Color32::from_rgb(45, 55, 75),
                        bg_stroke: egui::Stroke::new(1.0, Color32::from_rgb(80, 130, 200)),
                        corner_radius: CornerRadius::same(5),
                        fg_stroke: egui::Stroke::new(2.0, Color32::from_rgb(230, 235, 250)),
                        expansion: 1.0,
                    },
                    open: egui::style::WidgetVisuals {
                        bg_fill: Color32::from_rgb(35, 45, 60),
                        weak_bg_fill: Color32::from_rgb(40, 50, 65),
                        bg_stroke: egui::Stroke::new(1.0, Color32::from_rgb(60, 100, 160)),
                        corner_radius: CornerRadius::same(5),
                        fg_stroke: egui::Stroke::new(2.0, Color32::from_rgb(210, 215, 230)),
                        expansion: 0.0,
                    },
                },
                ..Default::default()
            };
            style.spacing.item_spacing = egui::vec2(6.0, 4.0);
            style.spacing.button_padding = egui::vec2(8.0, 4.0);
            style.spacing.indent = 12.0;
            style.interaction.selectable_labels = false;
            cc.egui_ctx.set_global_style(style);
            Ok(Box::<app::MimerApp>::default())
        }),
    )
}
