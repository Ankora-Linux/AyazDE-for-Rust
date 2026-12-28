use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DesktopApp {
    pub id: String,
    pub name: String,
    pub comment: String,
    pub exec: String,
    pub icon: String,
    pub categories: Vec<String>,
    pub terminal: bool,
}

pub fn parse_desktop_file(id: &str, content: &str) -> Option<DesktopApp> {
    let mut in_entry = false;
    let mut name = None;
    let mut name_tr = None;
    let mut comment = String::new();
    let mut comment_tr = None;
    let mut exec = None;
    let mut icon = String::new();
    let mut categories = Vec::new();
    let mut terminal = false;
    let mut hidden = false;
    let mut no_display = false;
    let mut app_type = String::new();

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
            "Type" => app_type = val.to_string(),
            "Name" => name = Some(val.to_string()),
            "Name[tr]" => name_tr = Some(val.to_string()),
            "Comment" => comment = val.to_string(),
            "Comment[tr]" => comment_tr = Some(val.to_string()),
            "Exec" => exec = Some(val.to_string()),
            "Icon" => icon = val.to_string(),
            "Categories" => {
                categories = val
                    .split(';')
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_string())
                    .collect();
            }
            "Terminal" => terminal = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    if hidden || no_display || (!app_type.is_empty() && app_type != "Application") {
        return None;
    }
    let final_name = name_tr.or(name)?;
    let final_exec = exec?;
    if final_name.is_empty() || final_exec.is_empty() {
        return None;
    }
    Some(DesktopApp {
        id: id.to_string(),
        name: final_name,
        comment: comment_tr.unwrap_or(comment),
        exec: final_exec,
        icon,
        categories,
        terminal,
    })
}

pub fn strip_exec_field_codes(exec: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escape = false;

    for ch in exec.chars() {
        if escape {
            current.push(ch);
            escape = false;
            continue;
        }
        if ch == '\\' && quote != Some('\'') {
            escape = true;
            continue;
        }
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else {
                current.push(ch);
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
        .into_iter()
        .filter(|tok| {
            !matches!(
                tok.as_str(),
                "%f" | "%F" | "%u" | "%U" | "%i" | "%c" | "%k" | "%d" | "%D" | "%n" | "%N" | "%v"
                    | "%m"
            )
        })
        .collect()
}

pub fn scan_xdg_applications() -> Vec<DesktopApp> {
    let mut map: BTreeMap<String, DesktopApp> = BTreeMap::new();
    let mut dirs = vec![PathBuf::from("/usr/share/applications")];
    if let Some(data_dir) = dirs::data_dir() {
        dirs.push(data_dir.join("applications"));
    }
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            if let Some(app) = parse_desktop_file(stem, &content) {
                map.insert(app.name.to_lowercase() + ":" + stem, app);
            }
        }
    }
    map.into_values().collect()
}

pub fn launch_app_detached(exec: &str) -> SysResult<()> {
    let argv = strip_exec_field_codes(exec);
    let Some((program, args)) = argv.split_first() else {
        return Err(SysError::InvalidInput("Uygulama komutu bos".to_string()));
    };
    if program.contains('\0') {
        return Err(SysError::InvalidInput("Gecersiz program adi".to_string()));
    }
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env_remove("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS");
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| SysError::CommandFailed(format!("{program} baslatilamadi: {e}")))
}
