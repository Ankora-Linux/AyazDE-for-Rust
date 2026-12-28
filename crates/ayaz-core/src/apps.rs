use crate::security::parse_desktop_exec;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const TERMINAL_CANDIDATES: [&str; 6] = [
    "x-terminal-emulator",
    "foot",
    "xfce4-terminal",
    "lxterminal",
    "alacritty",
    "xterm",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub comment: String,
    pub category: String,
    pub exec: String,
    pub terminal: bool,
}

pub struct AppLauncher;

impl AppLauncher {
    pub fn discover() -> Vec<AppEntry> {
        let mut dirs_to_scan: Vec<PathBuf> = vec![
            PathBuf::from("/usr/share/applications"),
            PathBuf::from("/usr/local/share/applications"),
        ];
        if let Some(data_dir) = dirs::data_local_dir() {
            dirs_to_scan.push(data_dir.join("applications"));
        }

        let mut entries: BTreeMap<String, AppEntry> = BTreeMap::new();
        for dir in dirs_to_scan {
            let Ok(read_dir) = fs::read_dir(&dir) else {
                continue;
            };
            for item in read_dir.flatten() {
                let path = item.path();
                if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
                    continue;
                }
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Some(entry) = parse_desktop_file(&path, &content) {
                        entries.insert(entry.name.to_lowercase(), entry);
                    }
                }
            }
        }

        if entries.is_empty() {
            return default_fallback_apps();
        }
        entries.into_values().collect()
    }

    pub fn resolve_terminal_binary() -> Option<&'static str> {
        let path_var = std::env::var_os("PATH")?;
        for candidate in TERMINAL_CANDIDATES {
            for dir in std::env::split_paths(&path_var) {
                let full = dir.join(candidate);
                if is_executable_file(&full) {
                    return Some(candidate);
                }
            }
        }
        None
    }

    pub fn launch(entry: &AppEntry) -> Result<String, String> {
        let (program, args) = parse_desktop_exec(&entry.exec)?;
        let mut cmd = if entry.terminal {
            let term = Self::resolve_terminal_binary()
                .ok_or_else(|| "Uygun uçbirim uygulaması bulunamadı".to_string())?;
            let mut c = Command::new(term);
            c.arg("-e").arg(&program).args(&args);
            c
        } else {
            let mut c = Command::new(&program);
            c.args(&args);
            c
        };

        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        cmd.spawn()
            .map(|_| format!("{} başlatıldı", entry.name))
            .map_err(|e| format!("{} başlatılamadı ({program}): {e}", entry.name))
    }
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn parse_desktop_file(path: &Path, content: &str) -> Option<AppEntry> {
    let mut in_entry = false;
    let mut name = None;
    let mut name_tr = None;
    let mut comment = None;
    let mut comment_tr = None;
    let mut exec = None;
    let mut categories = None;
    let mut no_display = false;
    let mut hidden = false;
    let mut terminal = false;
    let mut entry_type = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "Type" => entry_type = Some(val.to_string()),
            "Name" => name = Some(val.to_string()),
            "Name[tr]" => name_tr = Some(val.to_string()),
            "Comment" => comment = Some(val.to_string()),
            "Comment[tr]" => comment_tr = Some(val.to_string()),
            "Exec" => exec = Some(val.to_string()),
            "Categories" => categories = Some(val.to_string()),
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            "Terminal" => terminal = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    if no_display || hidden || entry_type.as_deref() != Some("Application") {
        return None;
    }

    let final_name = name_tr.or(name)?;
    let final_exec = exec?;
    let category = map_primary_category(categories.as_deref().unwrap_or(""));
    let id = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string();

    Some(AppEntry {
        id,
        name: final_name,
        comment: comment_tr.or(comment).unwrap_or_default(),
        category: category.to_string(),
        exec: final_exec,
        terminal,
    })
}

fn map_primary_category(raw: &str) -> &'static str {
    let lower = raw.to_lowercase();
    if lower.contains("network") || lower.contains("webbrowser") {
        "İnternet"
    } else if lower.contains("development") {
        "Geliştirme"
    } else if lower.contains("office") {
        "Ofis"
    } else if lower.contains("audiovideo") || lower.contains("graphics") {
        "Medya"
    } else if lower.contains("system") || lower.contains("settings") {
        "Sistem"
    } else {
        "Araçlar"
    }
}

fn default_fallback_apps() -> Vec<AppEntry> {
    vec![
        AppEntry {
            id: "terminal".to_string(),
            name: "Uçbirim".to_string(),
            comment: "Sistem komut satırı".to_string(),
            category: "Sistem".to_string(),
            exec: "x-terminal-emulator".to_string(),
            terminal: false,
        },
        AppEntry {
            id: "firefox".to_string(),
            name: "Web Tarayıcı".to_string(),
            comment: "İnternet gezgini".to_string(),
            category: "İnternet".to_string(),
            exec: "xdg-open https://ankora-linux.github.io".to_string(),
            terminal: false,
        },
        AppEntry {
            id: "editor".to_string(),
            name: "Metin Düzenleyici".to_string(),
            comment: "Hafif kod ve not düzenleyici".to_string(),
            category: "Geliştirme".to_string(),
            exec: "nano".to_string(),
            terminal: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_parser_reads_turkish_fields() {
        let sample = "\
[Desktop Entry]
Type=Application
Name=Files
Name[tr]=Dosyalar
Comment=Browse files
Comment[tr]=Dosyalara göz at
Exec=thunar %F
Categories=System;FileManager;
";
        let entry = parse_desktop_file(Path::new("/usr/share/applications/thunar.desktop"), sample)
            .expect("valid desktop entry");
        assert_eq!(entry.name, "Dosyalar");
        assert_eq!(entry.comment, "Dosyalara göz at");
        assert_eq!(entry.category, "Sistem");
        assert_eq!(entry.exec, "thunar %F");
    }

    #[test]
    fn desktop_parser_skips_nodisplay() {
        let sample = "\
[Desktop Entry]
Type=Application
Name=Hidden Helper
Exec=helper
NoDisplay=true
";
        assert!(parse_desktop_file(Path::new("/usr/share/applications/h.desktop"), sample).is_none());
    }

    #[test]
    fn fallback_apps_are_populated() {
        let apps = default_fallback_apps();
        assert!(!apps.is_empty());
        assert!(apps.iter().all(|a| !a.name.is_empty() && !a.exec.is_empty()));
    }
}
