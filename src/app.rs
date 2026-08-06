use crate::mime_manager::MimeManager;
use eframe::egui::{self, Color32, Frame, Margin, Rect, RichText, ScrollArea, TextureHandle, Vec2};
use std::collections::{HashMap, HashSet};

#[derive(PartialEq)]
enum ViewMode {
    Simple,
    Advanced,
}

struct MimeGroup {
    name: &'static str,
    icon: &'static str,
    popular_types: &'static [&'static str],
}

static MIME_GROUPS: &[MimeGroup] = &[
    MimeGroup { name: "Images", icon: "image-x-generic", popular_types: &[
        "image/png", "image/jpeg", "image/gif", "image/webp", "image/svg+xml",
        "image/bmp", "image/tiff", "image/avif",
    ]},
    MimeGroup { name: "Audio", icon: "audio-x-generic", popular_types: &[
        "audio/mpeg", "audio/ogg", "audio/flac", "audio/wav", "audio/aac",
        "audio/webm", "audio/opus", "audio/x-m4a",
    ]},
    MimeGroup { name: "Video", icon: "video-x-generic", popular_types: &[
        "video/mp4", "video/webm", "video/x-matroska", "video/ogg",
        "video/avi", "video/mpeg", "video/quicktime",
    ]},
    MimeGroup { name: "Office", icon: "x-office-spreadsheet", popular_types: &[
        "application/pdf", "text/rtf",
        "application/msword", "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "application/vnd.ms-excel",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "application/vnd.ms-powerpoint",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "application/vnd.oasis.opendocument.text",
        "application/vnd.oasis.opendocument.spreadsheet",
        "application/vnd.oasis.opendocument.presentation",
        "application/vnd.oasis.opendocument.graphics",
        "application/vnd.oasis.opendocument.formula",
        "application/vnd.oasis.opendocument.database",
        "application/epub+zip", "application/x-mobipocket-ebook",
        "text/csv",
    ]},
    MimeGroup { name: "Archives", icon: "package-x-generic", popular_types: &[
        "application/zip", "application/x-tar", "application/gzip", "application/x-xz",
        "application/x-bzip2", "application/x-7z-compressed", "application/x-rar", "application/zstd",
    ]},
    MimeGroup { name: "Web", icon: "text-html", popular_types: &[
        "text/html", "application/xhtml+xml",
        "font/ttf", "font/otf", "font/woff", "font/woff2",
        "image/vnd.microsoft.icon", "image/x-icon",
        "application/manifest+json",
        "application/rss+xml", "application/atom+xml",
        "text/vtt",
    ]},
    MimeGroup { name: "Text & Code", icon: "text-x-generic", popular_types: &[
        "text/plain", "text/css",
        "text/javascript", "application/json", "text/xml", "application/xml",
        "text/x-python", "text/x-c", "text/x-rust", "text/x-sh",
    ]},
];

pub struct MimerApp {
    manager: MimeManager,
    search_query: String,
    filtered_indices: Vec<usize>,
    selected_index: Option<usize>,
    message: Option<String>,
    message_timer: f64,
    changed: bool,
    icon_cache: HashMap<String, TextureHandle>,
    icon_loaded: HashMap<String, bool>,
    mode: ViewMode,
    selected_group: Option<usize>,
}

impl Default for MimerApp {
    fn default() -> Self {
        Self::new()
    }
}

impl MimerApp {
    pub fn new() -> Self {
        let manager = MimeManager::load();
        let filtered_indices = (0..manager.desktop_entries.len()).collect();
        Self {
            manager,
            search_query: String::new(),
            filtered_indices,
            selected_index: None,
            message: None,
            message_timer: 0.0,
            changed: false,
            icon_cache: HashMap::new(),
            icon_loaded: HashMap::new(),
            mode: ViewMode::Simple,
            selected_group: None,
        }
    }

    fn set_message(&mut self, msg: String) {
        self.message = Some(msg);
        self.message_timer = 3.0;
    }

    fn load_icon(&mut self, ctx: &egui::Context, icon_name: &str) -> Option<TextureHandle> {
        if icon_name.is_empty() {
            return None;
        }
        if let Some(tex) = self.icon_cache.get(icon_name) {
            return Some(tex.clone());
        }
        if self.icon_loaded.get(icon_name).copied().unwrap_or(false) {
            return None;
        }
        self.icon_loaded.insert(icon_name.to_string(), true);

        let path = resolve_icon_path(icon_name)?;
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        let rgba = match ext {
            "svg" => render_svg_to_rgba(&path)?,
            _ => {
                let img = image::open(&path).ok()?;
                img.to_rgba8()
            }
        };
        let (w, h) = rgba.dimensions();
        if w == 0 || h == 0 {
            return None;
        }
        let pixels = rgba.into_raw();
        let tex = ctx.load_texture(
            icon_name,
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels),
            Default::default(),
        );
        self.icon_cache.insert(icon_name.to_string(), tex.clone());
        Some(tex)
    }

    fn draw_fallback_icon(painter: &egui::Painter, rect: Rect, letter: &str, size: f32) {
        painter.circle_filled(rect.center(), size / 2.0, Color32::from_rgb(50, 60, 80));
        let galley = painter.layout_no_wrap(
            letter.to_string(),
            egui::FontId::proportional(size * 0.6),
            Color32::from_rgb(180, 190, 210),
        );
        painter.galley(
            egui::pos2(
                rect.center().x - galley.size().x / 2.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            Color32::from_rgb(180, 190, 210),
        );
    }
}

fn render_svg_to_rgba(path: &std::path::Path) -> Option<image::RgbaImage> {
    let svg_data = std::fs::read_to_string(path).ok()?;
    let tree = usvg::Tree::from_str(&svg_data, &usvg::Options::default()).ok()?;
    let size = tree.size();
    let width = size.width().ceil() as u32;
    let height = size.height().ceil() as u32;
    if width == 0 || height == 0 {
        return None;
    }
    let mut pixmap = tiny_skia::Pixmap::new(width, height)?;
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
    let data = pixmap.data();
    let mut rgba = Vec::with_capacity(data.len());
    for pixel in data.chunks(4) {
        rgba.push(pixel[0]);
        rgba.push(pixel[1]);
        rgba.push(pixel[2]);
        rgba.push(pixel[3]);
    }
    image::RgbaImage::from_raw(width, height, rgba)
}

fn resolve_icon_path(icon_name: &str) -> Option<std::path::PathBuf> {
    if icon_name.is_empty() {
        return None;
    }
    let path = std::path::PathBuf::from(icon_name);
    if path.is_absolute() && path.exists() {
        return Some(path);
    }

    let theme_name = detect_icon_theme();
    let mut searched = std::collections::HashSet::new();
    resolve_in_theme(icon_name, &theme_name, &mut searched)
}

fn resolve_in_theme(
    icon_name: &str,
    theme: &str,
    searched: &mut std::collections::HashSet<String>,
) -> Option<std::path::PathBuf> {
    if !searched.insert(theme.to_string()) {
        return None;
    }

    let theme_dirs = icon_theme_dirs(theme);
    for theme_dir in &theme_dirs {
        if !theme_dir.exists() {
            continue;
        }
        let subdirs = icon_subdirs(theme_dir);
        for subdir in &subdirs {
            let dir = theme_dir.join(subdir);
            if !dir.exists() {
                continue;
            }
            for ext in &["png", "svg"] {
                let candidate = dir.join(format!("{}.{}", icon_name, ext));
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }
    }

    let inherited = read_inherited_themes(&theme_dirs);
    for parent in &inherited {
        if let Some(found) = resolve_in_theme(icon_name, parent, searched) {
            return Some(found);
        }
    }

    if theme != "hicolor" {
        if let Some(found) = resolve_in_theme(icon_name, "hicolor", searched) {
            return Some(found);
        }
    }

    None
}

fn detect_icon_theme() -> String {
    if let Ok(out) = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "icon-theme"])
        .output()
    {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let s = s.trim_matches('\'').to_string();
            if !s.is_empty() && s != "default" {
                return s;
            }
        }
    }

    for settings_path in &[
        dirs::home_dir()
            .map(|h| h.join(".config/gtk-3.0/settings.ini"))
            .as_ref()
            .map(|p| p.as_path()),
        dirs::home_dir()
            .map(|h| h.join(".config/gtk-4.0/settings.ini"))
            .as_ref()
            .map(|p| p.as_path()),
    ] {
        if let Some(p) = settings_path {
            if p.exists() {
                if let Ok(content) = std::fs::read_to_string(p) {
                    for line in content.lines() {
                        if let Some(val) = line.strip_prefix("gtk-icon-theme-name=") {
                            let val = val.trim();
                            if !val.is_empty() {
                                return val.to_string();
                            }
                        }
                    }
                }
            }
        }
    }

    "Adwaita".to_string()
}

fn icon_theme_dirs(theme: &str) -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(format!(".local/share/icons/{}", theme)));
        dirs.push(home.join(format!(".icons/{}", theme)));
    }
    dirs.push(std::path::PathBuf::from(format!(
        "/usr/share/icons/{}",
        theme
    )));
    dirs
}

fn read_inherited_themes(theme_dirs: &[std::path::PathBuf]) -> Vec<String> {
    for dir in theme_dirs {
        let index = dir.join("index.theme");
        if index.exists() {
            if let Ok(content) = std::fs::read_to_string(&index) {
                let mut in_icon_theme = false;
                for line in content.lines() {
                    let line = line.trim();
                    if line.starts_with('[') {
                        in_icon_theme = line == "[Icon Theme]";
                        continue;
                    }
                    if !in_icon_theme || line.starts_with('#') || line.is_empty() {
                        continue;
                    }
                    if let Some(val) = line.strip_prefix("Inherits=") {
                        return val
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                    }
                }
            }
        }
    }
    Vec::new()
}

fn icon_subdirs(theme_dir: &std::path::Path) -> Vec<String> {
    let mut subdirs = Vec::new();

    let sizes = ["scalable", "48x48", "64x64", "32x32", "24x24", "22x22", "16x16"];
    let categories = ["apps", "categories", "places", "mimetypes", "devices"];

    for size in &sizes {
        for cat in &categories {
            subdirs.push(format!("{}/{}", size, cat));
        }
    }

    let index = theme_dir.join("index.theme");
    if index.exists() {
        if let Ok(content) = std::fs::read_to_string(&index) {
            let mut in_icon_theme = false;
            for line in content.lines() {
                let line = line.trim();
                if line.starts_with('[') {
                    in_icon_theme = line == "[Icon Theme]";
                    continue;
                }
                if !in_icon_theme || line.starts_with('#') || line.is_empty() {
                    continue;
                }
                if let Some(val) = line.strip_prefix("Directories=") {
                    let extra: Vec<String> = val
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    subdirs.extend(extra);
                    break;
                }
            }
        }
    }

    subdirs.sort();
    subdirs.dedup();
    subdirs
}

impl eframe::App for MimerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.message_timer > 0.0 {
            self.message_timer -= ui.ctx().input(|i| i.unstable_dt) as f64;
            if self.message_timer <= 0.0 {
                self.message = None;
            }
        }

        egui::Panel::top("top_bar").show_inside(ui, |ui| {
            Frame::default()
                .fill(Color32::from_rgb(18, 18, 22))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Mimer").size(20.0).strong());
                        ui.label(
                            RichText::new("MIME Type Manager")
                                .size(14.0)
                                .color(Color32::from_rgb(140, 140, 160)),
                        );

                        ui.add_space(16.0);

                        let simple_btn = egui::Button::new(RichText::new("Simple").size(12.0))
                            .fill(if self.mode == ViewMode::Simple { Color32::from_rgb(40, 60, 90) } else { Color32::from_rgb(25, 25, 32) })
                            .corner_radius(4)
                            .min_size(Vec2::new(60.0, 22.0));
                        if ui.add(simple_btn).clicked() {
                            self.mode = ViewMode::Simple;
                        }

                        let advanced_btn = egui::Button::new(RichText::new("Advanced").size(12.0))
                            .fill(if self.mode == ViewMode::Advanced { Color32::from_rgb(40, 60, 90) } else { Color32::from_rgb(25, 25, 32) })
                            .corner_radius(4)
                            .min_size(Vec2::new(70.0, 22.0));
                        if ui.add(advanced_btn).clicked() {
                            self.mode = ViewMode::Advanced;
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(ref msg) = self.message {
                                Frame::default()
                                    .fill(Color32::from_rgb(40, 40, 20))
                                    .corner_radius(4)
                                    .inner_margin(Margin::symmetric(8, 4))
                                    .show(ui, |ui| {
                                        ui.colored_label(Color32::from_rgb(220, 200, 80), msg);
                                    });
                            }

                            if self.changed {
                                let resp = ui.add(
                                    egui::Button::new(
                                        RichText::new("Save Changes")
                                            .size(14.0)
                                            .color(Color32::from_rgb(180, 255, 180)),
                                    )
                                    .fill(Color32::from_rgb(0, 80, 30))
                                    .corner_radius(5)
                                    .min_size(Vec2::new(100.0, 30.0)),
                                );
                                if resp.clicked() {
                                    match self.manager.save() {
                                        Ok(()) => {
                                            self.set_message("Settings saved.".into());
                                            self.changed = false;
                                        }
                                        Err(e) => {
                                            self.set_message(format!("Error: {}", e));
                                        }
                                    }
                                }
                            }
                        });
                    });
                });
        });

        match self.mode {
            ViewMode::Simple => self.draw_simple_mode(ui),
            ViewMode::Advanced => self.draw_advanced_mode(ui),
        }
    }
}

impl MimerApp {
    fn draw_simple_mode(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("simple_groups")
            .resizable(true)
            .default_size(200.0)
            .show_inside(ui, |ui| {
                let ctx = ui.ctx().clone();
                Frame::default()
                    .inner_margin(Margin::symmetric(8, 8))
                    .show(ui, |ui| {
                        ui.label(RichText::new("File Type Groups").size(13.0).strong());
                    });
                ui.separator();
                ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        for (idx, group) in MIME_GROUPS.iter().enumerate() {
                            let selected = self.selected_group == Some(idx);
                            let inner = Frame::default()
                                .fill(if selected {
                                    Color32::from_rgb(35, 45, 60)
                                } else {
                                    Color32::from_rgb(22, 22, 28)
                                })
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    if selected {
                                        Color32::from_rgb(60, 100, 160)
                                    } else {
                                        Color32::from_rgb(35, 35, 42)
                                    },
                                ))
                                .corner_radius(5)
                                .inner_margin(Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let icon_size = Vec2::new(24.0, 24.0);
                                        let icon = self.load_icon(&ctx, group.icon);
                                        if let Some(tex) = icon {
                                            ui.add(egui::Image::new(&tex).fit_to_exact_size(icon_size));
                                        } else {
                                            let (p_rect, painter) = ui.allocate_painter(
                                                icon_size,
                                                egui::Sense::hover(),
                                            );
                                            let letter = group.name.chars().next().map(|c| c.to_string()).unwrap_or_default();
                                            MimerApp::draw_fallback_icon(&painter, p_rect.rect, &letter, 24.0);
                                        }
                                        ui.add_space(6.0);
                                        ui.label(RichText::new(group.name).size(13.0).strong());
                                    });
                                });
                            let id = ui.id().with("group").with(idx);
                            let response = ui.interact(inner.response.rect, id, egui::Sense::click());
                            if response.clicked() {
                                self.selected_group = Some(idx);
                            }
                            ui.add_space(2.0);
                        }
                    });
            });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            let ctx = ui.ctx().clone();
            if let Some(g_idx) = self.selected_group {
                if g_idx >= MIME_GROUPS.len() {
                    return;
                }
                let group = &MIME_GROUPS[g_idx];

                let mime_data: Vec<(String, Vec<String>, Option<String>, Option<String>)> = group.popular_types.iter().map(|mime| {
                    let exts = self.manager.get_extensions_for_mime(mime);
                    let default_id = self.manager.get_default_app(mime).map(|s| s.to_string());
                    let default_name = default_id.as_ref()
                        .and_then(|id| self.manager.desktop_entries.iter().find(|e| e.id == *id))
                        .map(|e| e.name.clone());
                    (mime.to_string(), exts, default_id, default_name)
                }).collect();

                let group_name = group.name;
                let group_icon = group.icon;

                let all_apps: Vec<(String, String)> = {
                    let mut apps = Vec::new();
                    let mut seen = HashSet::new();
                    for mime in group.popular_types {
                        for entry in &self.manager.desktop_entries {
                            if entry.supported_mime_types.iter().any(|s| s == *mime) && seen.insert(entry.id.clone()) {
                                apps.push((entry.id.clone(), entry.name.clone()));
                            }
                        }
                    }
                    apps.sort_by(|a, b| a.1.cmp(&b.1));
                    apps
                };

                let all_default_same = {
                    let first = mime_data.first().and_then(|d| d.2.as_deref());
                    first.is_some() && mime_data.iter().all(|d| d.2.as_deref() == first)
                };

                ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let icon = self.load_icon(&ctx, group_icon);
                        if let Some(tex) = icon {
                            ui.add(egui::Image::new(&tex).fit_to_exact_size(Vec2::new(36.0, 36.0)));
                            ui.add_space(8.0);
                        }
                        ui.label(RichText::new(group_name).size(20.0).strong());
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("{} types", mime_data.len()))
                                .size(13.0)
                                .color(Color32::from_rgb(120, 120, 150)),
                        );
                    });
                    ui.add_space(8.0);

                    Frame::default()
                        .fill(Color32::from_rgb(28, 28, 36))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(45, 45, 55)))
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Default app for all types:").size(13.0).strong());
                                ui.add_space(8.0);

                                if all_apps.is_empty() {
                                    ui.colored_label(Color32::from_rgb(120, 120, 140), "No compatible apps found");
                                } else {
                                    let current_name = if all_default_same {
                                        mime_data.first().and_then(|d| d.3.as_deref()).unwrap_or("—")
                                    } else {
                                        "Multiple"
                                    };
                                    let sel = all_apps.iter().position(|(sid, _)| {
                                        all_default_same && mime_data.first().and_then(|d| d.2.as_deref()) == Some(sid)
                                    });
                                    egui::ComboBox::from_id_salt("group_app_selector")
                                        .selected_text(current_name)
                                        .width(220.0)
                                        .show_ui(ui, |ui| {
                                            for (i, (sid, sname)) in all_apps.iter().enumerate() {
                                                if ui.selectable_label(sel == Some(i), sname).clicked() {
                                                    for (mime, _, _, _) in &mime_data {
                                                        self.manager.set_default_app(mime, sid);
                                                    }
                                                    let _ = self.manager.save();
                                                }
                                            }
                                        });
                                }
                            });
                        });

                    ui.add_space(12.0);

                    for (mime, exts, default_app_id, default_name) in &mime_data {
                        let border_color = if default_app_id.is_some() {
                            Color32::from_rgb(0, 100, 40)
                        } else {
                            Color32::from_rgb(40, 40, 50)
                        };

                        Frame::default()
                            .fill(Color32::from_rgb(22, 22, 28))
                            .stroke(egui::Stroke::new(1.0, border_color))
                            .corner_radius(5)
                            .inner_margin(Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(mime)
                                                .size(12.0)
                                                .color(if default_app_id.is_some() {
                                                    Color32::from_rgb(100, 220, 140)
                                                } else {
                                                    Color32::from_rgb(170, 170, 210)
                                                })
                                                .strong(),
                                        );
                                        if !exts.is_empty() {
                                            ui.label(
                                                RichText::new(exts.join("  "))
                                                    .size(10.0)
                                                    .color(Color32::from_rgb(120, 120, 150)),
                                            );
                                        }
                                    });
                                    if let Some(name) = default_name {
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.colored_label(Color32::from_rgb(60, 180, 90), format!("← {}", name));
                                        });
                                    }
                                });
                            });
                        ui.add_space(3.0);
                    }
                });
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(120.0);
                    ui.label(
                        RichText::new("Select a file type group")
                            .size(22.0)
                            .color(Color32::from_rgb(100, 100, 130)),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Choose a group from the sidebar to manage its MIME type defaults.")
                            .size(13.0)
                            .color(Color32::from_rgb(90, 90, 110)),
                    );
                });
            }
        });
    }

    fn draw_advanced_mode(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("app_list")
            .resizable(true)
            .default_size(280.0)
            .show_inside(ui, |ui| {
                let ctx = ui.ctx().clone();
                Frame::default()
                    .inner_margin(Margin::symmetric(8, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Applications").size(13.0).strong());
                            let total = self.manager.desktop_entries.len();
                            let shown = self.filtered_indices.len();
                            ui.label(
                                RichText::new(if shown == total {
                                    format!("{}", total)
                                } else {
                                    format!("{}/{}", shown, total)
                                })
                                .size(11.0)
                                .color(Color32::from_rgb(120, 120, 140)),
                            );
                        });
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search_query)
                                .hint_text("Search apps, types, extensions...")
                                .desired_width(f32::INFINITY)
                                .margin(Margin::symmetric(6, 4)),
                        );
                    });

                ui.separator();

                let new_filtered = self.manager.get_filtered_app_indices(&self.search_query);
                if new_filtered != self.filtered_indices {
                    self.filtered_indices = new_filtered;
                    if let Some(sel) = self.selected_index {
                        if !self.filtered_indices.contains(&sel) {
                            self.selected_index = None;
                        }
                    }
                }

                ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        for &idx in &self.filtered_indices.clone() {
                            if idx >= self.manager.desktop_entries.len() {
                                continue;
                            }
                            let app_name = self.manager.desktop_entries[idx].name.clone();
                            let app_icon = self.manager.desktop_entries[idx].icon.clone();
                            let mime_count = self.manager.desktop_entries[idx]
                                .supported_mime_types
                                .len();
                            let selected = self.selected_index == Some(idx);

                            let first_letter = app_name
                                .chars()
                                .next()
                                .map(|c| c.to_string())
                                .unwrap_or_default();

                            let id = ui.id().with("app").with(idx);
                            let inner = Frame::default()
                                .fill(if selected {
                                    Color32::from_rgb(35, 45, 60)
                                } else {
                                    Color32::from_rgb(22, 22, 28)
                                })
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    if selected {
                                        Color32::from_rgb(60, 100, 160)
                                    } else {
                                        Color32::from_rgb(35, 35, 42)
                                    },
                                ))
                                .corner_radius(5)
                                .inner_margin(Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let icon_size = Vec2::new(28.0, 28.0);
                                        let icon =
                                            self.load_icon(&ctx, &app_icon);
                                        if let Some(tex) = icon {
                                            ui.add(
                                                egui::Image::new(&tex)
                                                    .fit_to_exact_size(icon_size),
                                            );
                                        } else {
                                            let (p_rect, painter) = ui.allocate_painter(
                                                icon_size,
                                                egui::Sense::hover(),
                                            );
                                            MimerApp::draw_fallback_icon(
                                                &painter,
                                                p_rect.rect,
                                                &first_letter,
                                                28.0,
                                            );
                                        }
                                        ui.add_space(6.0);
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(&app_name).size(13.0).strong(),
                                            );
                                            if mime_count > 0 {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} type{}",
                                                        mime_count,
                                                        if mime_count == 1 { "" } else { "s" }
                                                    ))
                                                    .size(10.0)
                                                    .color(Color32::from_rgb(120, 120, 140)),
                                                );
                                            }
                                        });
                                    });
                                });

                            let response =
                                ui.interact(inner.response.rect, id, egui::Sense::click());
                            if response.clicked() {
                                self.selected_index = Some(idx);
                            }
                            ui.add_space(2.0);
                        }

                        if self.filtered_indices.is_empty() {
                            ui.add_space(20.0);
                            ui.vertical_centered(|ui| {
                                ui.colored_label(
                                    Color32::from_rgb(100, 100, 120),
                                    "No matching applications",
                                );
                            });
                        }
                    });
            });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            let ctx = ui.ctx().clone();
            if let Some(idx) = self.selected_index {
                if idx >= self.manager.desktop_entries.len() {
                    return;
                }
                let app = self.manager.desktop_entries[idx].clone();
                let app_id = app.id.clone();
                let app_name = app.name.clone();
                let app_icon = app.icon.clone();

                ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let icon = self.load_icon(&ctx, &app_icon);
                        if let Some(tex) = icon {
                            ui.add(
                                egui::Image::new(&tex).fit_to_exact_size(Vec2::new(48.0, 48.0)),
                            );
                            ui.add_space(10.0);
                        } else {
                            let first_letter = app_name
                                .chars()
                                .next()
                                .map(|c| c.to_string())
                                .unwrap_or_default();
                            let (p_rect, painter) =
                                ui.allocate_painter(Vec2::new(48.0, 48.0), egui::Sense::hover());
                            MimerApp::draw_fallback_icon(&painter, p_rect.rect, &first_letter, 48.0);
                            ui.add_space(10.0);
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&app_name).size(22.0).strong());
                            ui.label(
                                RichText::new(&app_id)
                                    .size(12.0)
                                    .color(Color32::from_rgb(120, 120, 150)),
                            );
                        });
                    });
                    ui.add_space(12.0);

                    let supported = app.supported_mime_types.clone();
                    if supported.is_empty() {
                        Frame::default()
                            .fill(Color32::from_rgb(30, 28, 24))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(60, 55, 40)))
                            .corner_radius(6)
                            .inner_margin(Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.colored_label(
                                    Color32::from_rgb(180, 160, 120),
                                    "This app does not advertise MIME support.",
                                );
                            });
                    } else {
                        ui.label(
                            RichText::new(format!(
                                "Supported MIME Types ({})",
                                supported.len()
                            ))
                            .size(15.0)
                            .strong(),
                        );
                        ui.add_space(6.0);

                        for mime in &supported {
                            let exts = self.manager.get_extensions_for_mime(mime);
                            let is_default = self
                                .manager
                                .get_default_app(mime)
                                .map(|d| d == app_id)
                                .unwrap_or(false);

                            let border_color = if is_default {
                                Color32::from_rgb(0, 140, 50)
                            } else {
                                Color32::from_rgb(50, 50, 60)
                            };

                            Frame::default()
                                .fill(if is_default {
                                    Color32::from_rgb(18, 40, 25)
                                } else {
                                    Color32::from_rgb(25, 25, 32)
                                })
                                .stroke(egui::Stroke::new(1.0, border_color))
                                .corner_radius(6)
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                let mime_color = if is_default {
                                                    Color32::from_rgb(100, 220, 140)
                                                } else {
                                                    Color32::from_rgb(180, 180, 220)
                                                };
                                                ui.label(
                                                    RichText::new(mime)
                                                        .size(13.0)
                                                        .color(mime_color)
                                                        .strong(),
                                                );
                                                if is_default {
                                                    ui.add_space(6.0);
                                                    Frame::default()
                                                        .fill(Color32::from_rgb(0, 60, 20))
                                                        .stroke(egui::Stroke::new(
                                                            1.0,
                                                            Color32::from_rgb(0, 130, 50),
                                                        ))
                                                        .corner_radius(3)
                                                        .inner_margin(Margin::symmetric(5, 1))
                                                        .show(ui, |ui| {
                                                            ui.colored_label(
                                                                Color32::from_rgb(80, 220, 120),
                                                                "default",
                                                            );
                                                        });
                                                }
                                            });
                                            if !exts.is_empty() {
                                                ui.add_space(2.0);
                                                ui.label(
                                                    RichText::new(exts.join("  "))
                                                        .size(11.0)
                                                        .color(Color32::from_rgb(
                                                            140, 140, 170,
                                                        )),
                                                );
                                            }
                                        });
                                    });

                                    if !is_default {
                                        ui.add_space(4.0);
                                        let btn = ui.add(
                                            egui::Button::new(
                                                RichText::new("Set as default")
                                                    .size(12.0)
                                                    .color(Color32::from_rgb(160, 200, 255)),
                                            )
                                            .fill(Color32::from_rgb(30, 50, 80))
                                            .corner_radius(4)
                                            .min_size(Vec2::new(120.0, 24.0)),
                                        );
                                        if btn.clicked() {
                                            self.manager.set_default_app(mime, &app_id);
                                            self.changed = true;
                                        }
                                    }
                                });

                            ui.add_space(4.0);
                        }
                    }

                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(8.0);

                    ui.label(RichText::new("Associate with any MIME type").size(15.0).strong());
                    ui.label(
                        RichText::new(
                            "Search for a MIME type to set this app as its default handler.",
                        )
                        .size(12.0)
                        .color(Color32::from_rgb(130, 130, 150)),
                    );
                    ui.add_space(4.0);

                    let mut mime_search = String::new();
                    ui.add(
                        egui::TextEdit::singleline(&mut mime_search)
                            .hint_text("Type MIME type or extension...")
                            .desired_width(350.0)
                            .margin(Margin::symmetric(6, 4)),
                    );

                    if !mime_search.is_empty() {
                        ui.add_space(4.0);
                        let q = mime_search.to_lowercase();
                        let matching: Vec<_> = self
                            .manager
                            .mime_types
                            .iter()
                            .filter(|m| {
                                m.mime_type.to_lowercase().contains(&q)
                                    || m.extensions
                                        .iter()
                                        .any(|e| e.to_lowercase().contains(&q))
                            })
                            .take(30)
                            .map(|m| m.mime_type.clone())
                            .collect();

                        for mt in &matching {
                            let is_default = self
                                .manager
                                .get_default_app(mt)
                                .map(|d| d == app_id)
                                .unwrap_or(false);

                            let exts = self.manager.get_extensions_for_mime(mt);

                            Frame::default()
                                .fill(if is_default {
                                    Color32::from_rgb(18, 40, 25)
                                } else {
                                    Color32::from_rgb(25, 25, 32)
                                })
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    if is_default {
                                        Color32::from_rgb(0, 140, 50)
                                    } else {
                                        Color32::from_rgb(45, 45, 55)
                                    },
                                ))
                                .corner_radius(5)
                                .inner_margin(Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(mt)
                                                        .size(13.0)
                                                        .color(if is_default {
                                                            Color32::from_rgb(100, 220, 140)
                                                        } else {
                                                            Color32::from_rgb(180, 180, 220)
                                                        }),
                                                );
                                                if is_default {
                                                    ui.add_space(4.0);
                                                    Frame::default()
                                                        .fill(Color32::from_rgb(0, 50, 15))
                                                        .corner_radius(3)
                                                        .inner_margin(Margin::symmetric(4, 1))
                                                        .show(ui, |ui| {
                                                            ui.colored_label(
                                                                Color32::from_rgb(60, 200, 100),
                                                                "already default",
                                                            );
                                                        });
                                                }
                                            });
                                            if !exts.is_empty() {
                                                ui.label(
                                                    RichText::new(exts.join(", "))
                                                        .size(11.0)
                                                        .color(Color32::from_rgb(
                                                            130, 130, 160,
                                                        )),
                                                );
                                            }
                                        });

                                        if !is_default {
                                            ui.with_layout(
                                                egui::Layout::right_to_left(
                                                    egui::Align::Center,
                                                ),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                RichText::new("Set default")
                                                                    .size(11.0)
                                                                    .color(Color32::from_rgb(
                                                                        160, 200, 255,
                                                                    )),
                                                            )
                                                            .fill(Color32::from_rgb(30, 50, 80))
                                                            .corner_radius(4)
                                                            .min_size(Vec2::new(80.0, 22.0)),
                                                        )
                                                        .clicked()
                                                    {
                                                        self.manager
                                                            .set_default_app(mt, &app_id);
                                                        self.changed = true;
                                                    }
                                                },
                                            );
                                        }
                                    });
                                });

                            ui.add_space(2.0);
                        }
                    }
                });
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(120.0);
                    ui.label(
                        RichText::new("Select an application")
                            .size(22.0)
                            .color(Color32::from_rgb(100, 100, 130)),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "Choose an app from the sidebar to manage its MIME type associations.",
                        )
                        .size(13.0)
                        .color(Color32::from_rgb(90, 90, 110)),
                    );
                    ui.add_space(6.0);
                    let total_apps = self.manager.desktop_entries.len();
                    let total_mimes = self.manager.mime_types.len();
                    Frame::default()
                        .fill(Color32::from_rgb(25, 25, 32))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(45, 45, 55)))
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(
                                    Color32::from_rgb(140, 140, 170),
                                    format!("{} applications loaded", total_apps),
                                );
                                ui.separator();
                                ui.colored_label(
                                    Color32::from_rgb(140, 140, 170),
                                    format!("{} MIME types", total_mimes),
                                );
                            });
                        });
                });
            }
        });
    }
}
