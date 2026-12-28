use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::security::validate_network_uri;

const MAX_QUICK_LOOK_BYTES: u64 = 64 * 1024;
const MAX_SEARCH_RESULTS: usize = 40;
const MAX_SEARCH_DEPTH: usize = 4;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XdgDirs {
    pub home: PathBuf,
    pub desktop: PathBuf,
    pub documents: PathBuf,
    pub downloads: PathBuf,
    pub pictures: PathBuf,
    pub music: PathBuf,
    pub videos: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size_bytes: u64,
    pub modified_epoch: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrashEntry {
    pub name: String,
    pub original_path: String,
    pub stored_path: PathBuf,
    pub info_path: PathBuf,
}

pub fn xdg_user_dirs() -> XdgDirs {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    XdgDirs {
        desktop: dirs::desktop_dir().unwrap_or_else(|| home.join("Desktop")),
        documents: dirs::document_dir().unwrap_or_else(|| home.join("Documents")),
        downloads: dirs::download_dir().unwrap_or_else(|| home.join("Downloads")),
        pictures: dirs::picture_dir().unwrap_or_else(|| home.join("Pictures")),
        music: dirs::audio_dir().unwrap_or_else(|| home.join("Music")),
        videos: dirs::video_dir().unwrap_or_else(|| home.join("Videos")),
        home,
    }
}

pub fn list_directory(dir: &Path, show_hidden: bool) -> SysResult<Vec<FileEntry>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !show_hidden && name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let sym_meta = fs::symlink_metadata(&path)?;
        let is_symlink = sym_meta.file_type().is_symlink();
        let meta = fs::metadata(&path).unwrap_or(sym_meta);
        let modified_epoch = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        entries.push(FileEntry {
            name,
            path,
            is_dir: meta.is_dir(),
            is_symlink,
            size_bytes: meta.len(),
            modified_epoch,
        });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

pub fn create_directory(parent: &Path, name: &str) -> SysResult<PathBuf> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return Err(SysError::InvalidInput("Geçersiz klasör adı".to_string()));
    }
    let full = parent.join(trimmed);
    fs::create_dir(&full)?;
    Ok(full)
}

pub fn quick_look_text(path: &Path) -> SysResult<String> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        return Err(SysError::PermissionDenied(
            "Sembolik bağ dosyaları önizlenmez".to_string(),
        ));
    }
    if meta.is_dir() {
        return Err(SysError::InvalidInput("Klasör önizlenemez".to_string()));
    }
    if meta.len() > MAX_QUICK_LOOK_BYTES {
        return Err(SysError::InvalidInput(
            "Dosya önizleme sınırını (64 KB) aşıyor".to_string(),
        ));
    }
    let bytes = fs::read(path)?;
    if bytes.contains(&0) {
        return Err(SysError::InvalidInput(
            "İkili dosya metin olarak gösterilemez".to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

pub fn spotlight_search(root: &Path, query: &str) -> Vec<FileEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    walk_search(root, &q, 0, &mut hits);
    hits
}

fn walk_search(dir: &Path, q: &str, depth: usize, out: &mut Vec<FileEntry>) {
    if depth > MAX_SEARCH_DEPTH || out.len() >= MAX_SEARCH_RESULTS {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= MAX_SEARCH_RESULTS {
            break;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(sym_meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if sym_meta.file_type().is_symlink() {
            continue;
        }
        if name.to_lowercase().contains(q) {
            out.push(FileEntry {
                name,
                path: path.clone(),
                is_dir: sym_meta.is_dir(),
                is_symlink: false,
                size_bytes: sym_meta.len(),
                modified_epoch: 0,
            });
        }
        if sym_meta.is_dir() {
            walk_search(&path, q, depth + 1, out);
        }
    }
}

pub fn move_to_trash(target: &Path) -> SysResult<PathBuf> {
    let data_home = dirs::data_dir().ok_or_else(|| {
        SysError::NotSupported("Kullanıcı veri dizini belirlenemedi".to_string())
    })?;
    let trash_files = data_home.join("Trash").join("files");
    let trash_info = data_home.join("Trash").join("info");
    fs::create_dir_all(&trash_files)?;
    fs::create_dir_all(&trash_info)?;

    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| SysError::InvalidInput("Geçersiz dosya adı".to_string()))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut dest_name = file_name.to_string();
    let mut dest_path = trash_files.join(&dest_name);
    if dest_path.exists() {
        dest_name = format!("{file_name}.{stamp}");
        dest_path = trash_files.join(&dest_name);
    }

    let info_path = trash_info.join(format!("{dest_name}.trashinfo"));
    let info_body = format!(
        "[Trash Info]\nPath={}\nDeletionDate=1970-01-01T00:00:00\n",
        target.to_string_lossy()
    );
    fs::write(&info_path, info_body)?;
    if let Err(err) = fs::rename(target, &dest_path) {
        let _ = fs::remove_file(&info_path);
        return Err(SysError::Io(err));
    }
    Ok(dest_path)
}

pub fn list_trash() -> Vec<TrashEntry> {
    let Some(data_home) = dirs::data_dir() else {
        return Vec::new();
    };
    let trash_files = data_home.join("Trash").join("files");
    let trash_info = data_home.join("Trash").join("info");
    let Ok(entries) = fs::read_dir(&trash_files) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let stored_path = entry.path();
        let info_path = trash_info.join(format!("{name}.trashinfo"));
        let original_path = fs::read_to_string(&info_path)
            .ok()
            .and_then(|raw| raw.lines().find_map(|l| l.strip_prefix("Path=")).map(ToString::to_string))
            .unwrap_or_default();
        items.push(TrashEntry {
            name,
            original_path,
            stored_path,
            info_path,
        });
    }
    items
}

pub fn restore_trash_item(entry: &TrashEntry) -> SysResult<()> {
    if entry.original_path.is_empty() {
        return Err(SysError::InvalidInput(
            "Özgün konum kaydı bulunamadı".to_string(),
        ));
    }
    let dest = Path::new(&entry.original_path);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(&entry.stored_path, dest)?;
    let _ = fs::remove_file(&entry.info_path);
    Ok(())
}

pub fn empty_trash() -> SysResult<usize> {
    let items = list_trash();
    let count = items.len();
    for it in items {
        if it.stored_path.is_dir() {
            let _ = fs::remove_dir_all(&it.stored_path);
        } else {
            let _ = fs::remove_file(&it.stored_path);
        }
        let _ = fs::remove_file(&it.info_path);
    }
    Ok(count)
}

pub fn open_path_or_uri(target: &str) -> SysResult<()> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err(SysError::InvalidInput("Açılacak yol boş".to_string()));
    }
    if trimmed.contains("://") {
        let uri = validate_network_uri(trimmed)?;
        spawn_open(&["open", "--", uri], uri)
    } else {
        let path = Path::new(trimmed);
        if !path.exists() {
            return Err(SysError::InvalidInput(
                "Dosya veya klasör bulunamadı".to_string(),
            ));
        }
        spawn_open(&["open", "--", trimmed], trimmed)
    }
}

fn spawn_open(gio_args: &[&str], fallback_arg: &str) -> SysResult<()> {
    if Command::new("gio").args(gio_args).spawn().is_ok() {
        return Ok(());
    }
    Command::new("xdg-open")
        .arg(fallback_arg)
        .spawn()
        .map(|_| ())
        .map_err(|e| SysError::CommandFailed(format!("Dosya açılamadı: {e}")))
}
