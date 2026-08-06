use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct MimeTypeInfo {
    pub mime_type: String,
    pub extensions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DesktopEntry {
    pub id: String,
    pub name: String,
    #[allow(dead_code)]
    pub exec: String,
    #[allow(dead_code)]
    pub icon: String,
    pub supported_mime_types: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MimeManager {
    pub mime_types: Vec<MimeTypeInfo>,
    pub desktop_entries: Vec<DesktopEntry>,
    pub default_apps: HashMap<String, String>,
    mime_apps_path: Option<PathBuf>,
}

impl MimeManager {
    pub fn load() -> Self {
        let mime_types = load_mime_types();
        let desktop_entries = load_desktop_entries();
        let (default_apps, mime_apps_path) = load_mimeapps_list();
        Self {
            mime_types,
            desktop_entries,
            default_apps,
            mime_apps_path,
        }
    }

    pub fn set_default_app(&mut self, mime_type: &str, app_id: &str) {
        self.default_apps
            .insert(mime_type.to_string(), app_id.to_string());
    }

    pub fn get_default_app(&self, mime_type: &str) -> Option<&str> {
        self.default_apps.get(mime_type).map(|s| s.as_str())
    }

    pub fn save(&self) -> Result<(), String> {
        let path = self
            .mime_apps_path
            .as_ref()
            .map(|p| p.clone())
            .unwrap_or_else(|| {
                let home = dirs::home_dir().unwrap_or_default();
                home.join(".config/mimeapps.list")
            });

        let parent = path.parent().unwrap();
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {}", e))?;

        let mut content = String::from("[Default Applications]\n");
        let mut sorted: Vec<_> = self.default_apps.iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(b.0));
        for (mime, app) in &sorted {
            let app_id = format!("{}.desktop", app.strip_suffix(".desktop").unwrap_or(app));
            content.push_str(&format!("{}={};\n", mime, app_id));
        }

        content.push_str("\n[Added Associations]\n");
        for (mime, app) in &sorted {
            let app_id = format!("{}.desktop", app.strip_suffix(".desktop").unwrap_or(app));
            content.push_str(&format!("{}={};\n", mime, app_id));
        }

        fs::write(&path, content)
            .map_err(|e| format!("Failed to write {}: {}", path.display(), e))?;

        Ok(())
    }

    pub fn get_extensions_for_mime(&self, mime_type: &str) -> Vec<String> {
        self.mime_types
            .iter()
            .find(|m| m.mime_type == mime_type)
            .map(|m| m.extensions.clone())
            .unwrap_or_default()
    }

    pub fn get_filtered_app_indices(&self, query: &str) -> Vec<usize> {
        if query.is_empty() {
            return (0..self.desktop_entries.len()).collect();
        }
        let q = query.to_lowercase();
        self.desktop_entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                if e.name.to_lowercase().contains(&q) || e.id.to_lowercase().contains(&q) {
                    return true;
                }
                e.supported_mime_types.iter().any(|m| {
                    let exts = self.get_extensions_for_mime(m);
                    m.to_lowercase().contains(&q)
                        || exts.iter().any(|ext| ext.to_lowercase().contains(&q))
                })
            })
            .map(|(i, _)| i)
            .collect()
    }
}

fn load_mime_types() -> Vec<MimeTypeInfo> {
    let mime_dirs = get_mime_dirs();
    let mut mime_map: HashMap<String, Vec<String>> = HashMap::new();

    for dir in &mime_dirs {
        if !dir.exists() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let type_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    if let Ok(files) = fs::read_dir(&path) {
                        for file_entry in files.flatten() {
                            let file_path = file_entry.path();
                            if file_path.extension().and_then(|s| s.to_str()) == Some("xml") {
                                if let Some(stem) = file_path.file_stem() {
                                    let mime_full = format!("{}/{}", type_name, stem.to_string_lossy());
                                    mime_map.entry(mime_full).or_default();
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let globs_file = mime_dirs.iter().find_map(|d| {
        let p = d.join("globs");
        if p.exists() {
            Some(p)
        } else {
            None
        }
    });

    if let Some(globs_path) = globs_file {
        if let Ok(content) = fs::read_to_string(&globs_path) {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((rest, pattern)) = line.rsplit_once(':') {
                    if let Some((_, mime)) = rest.split_once(':') {
                        if let Some(ext) = pattern.strip_prefix("*.") {
                            mime_map
                                .entry(mime.to_string())
                                .or_default()
                                .push(format!(".{}", ext));
                        }
                    }
                }
            }
        }
    }

    let mut result: Vec<MimeTypeInfo> = mime_map
        .into_iter()
        .map(|(mime_type, mut extensions)| {
            extensions.sort();
            extensions.dedup();
            MimeTypeInfo {
                mime_type,
                extensions,
            }
        })
        .collect();
    result.sort_by(|a, b| a.mime_type.cmp(&b.mime_type));
    result
}

fn load_desktop_entries() -> Vec<DesktopEntry> {
    let app_dirs = get_app_dirs();
    let mut entries = Vec::new();
    let mut seen_ids = HashSet::new();

    for dir in &app_dirs {
        if !dir.exists() {
            continue;
        }
        if let Ok(read_dir) = fs::read_dir(dir) {
            for entry in read_dir.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
                    continue;
                }
                let id = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if !seen_ids.insert(id.clone()) {
                    continue;
                }
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Some(desktop) = parse_desktop_file(&id, &content) {
                        entries.push(desktop);
                    }
                }
            }
        }
    }

    entries.sort_by(|a, b| a.name.cmp(&b.name));
    entries
}

fn parse_desktop_file(id: &str, content: &str) -> Option<DesktopEntry> {
    let mut in_desktop_entry = false;
    let mut name = String::new();
    let mut exec = String::new();
    let mut icon = String::new();
    let mut mime_types_str = String::new();
    let mut no_display = false;

    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = value.trim();
            match key {
                "Name" if name.is_empty() => name = value.to_string(),
                "Exec" if exec.is_empty() => exec = value.to_string(),
                "Icon" if icon.is_empty() => icon = value.to_string(),
                "MimeType" if mime_types_str.is_empty() => mime_types_str = value.to_string(),
                "NoDisplay" => no_display = value == "true",
                "Type" if value != "Application" => return None,
                _ => {}
            }
        }
    }

    if no_display || name.is_empty() {
        return None;
    }

    let supported_mime_types: Vec<String> = mime_types_str
        .split(';')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    Some(DesktopEntry {
        id: id.to_string(),
        name,
        exec,
        icon,
        supported_mime_types,
    })
}

fn load_mimeapps_list() -> (HashMap<String, String>, Option<PathBuf>) {
    let path = get_mimeapps_path();
    let mut defaults = HashMap::new();

    if let Some(ref path) = path {
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                let mut in_default_apps = false;
                for line in content.lines() {
                    let line = line.trim();
                    if line.starts_with('[') {
                        in_default_apps = line == "[Default Applications]"
                            || line == "[Default Applications";
                        continue;
                    }
                    if !in_default_apps || line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                        if let Some((mime, apps)) = line.split_once('=') {
                            let mime = mime.trim().to_string();
                            let first_app = apps.split(';').next().unwrap_or("").trim().to_string();
                            let app = first_app.strip_suffix(".desktop").unwrap_or(&first_app).to_string();
                            if !app.is_empty() {
                                defaults.insert(mime, app);
                            }
                        }
                }
            }
        }
    }

    (defaults, path)
}

fn get_mime_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    dirs.push(PathBuf::from("/usr/share/mime"));
    dirs.push(PathBuf::from("/usr/local/share/mime"));
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".local/share/mime"));
    }
    dirs
}

fn get_app_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    dirs.push(PathBuf::from("/usr/share/applications"));
    dirs.push(PathBuf::from("/usr/local/share/applications"));
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".local/share/applications"));
    }
    dirs
}

fn get_mimeapps_path() -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    let config_home = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    Some(config_home.join("mimeapps.list"))
}
