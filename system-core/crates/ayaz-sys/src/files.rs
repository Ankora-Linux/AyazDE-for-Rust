use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::security::validate_network_uri;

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
        return Err(SysError::InvalidInput("Gecersiz klasor adi".to_string()));
    }
    let full = parent.join(trimmed);
    fs::create_dir(&full)?;
    Ok(full)
}

pub fn move_to_trash(target: &Path) -> SysResult<PathBuf> {
    let data_home = dirs::data_dir().ok_or_else(|| {
        SysError::NotSupported("Kullanici veri dizini belirlenemedi".to_string())
    })?;
    let trash_files = data_home.join("Trash").join("files");
    let trash_info = data_home.join("Trash").join("info");
    fs::create_dir_all(&trash_files)?;
    fs::create_dir_all(&trash_info)?;

    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| SysError::InvalidInput("Gecersiz dosya adi".to_string()))?;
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

pub fn open_path_or_uri(target: &str) -> SysResult<()> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err(SysError::InvalidInput("Acilacak yol bos".to_string()));
    }
    if trimmed.contains("://") {
        let uri = validate_network_uri(trimmed)?;
        spawn_open(&["open", "--", uri], uri)
    } else {
        let path = Path::new(trimmed);
        if !path.exists() {
            return Err(SysError::InvalidInput("Dosya veya klasor bulunamadi".to_string()));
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
        .map_err(|e| SysError::CommandFailed(format!("Dosya acilamadi: {e}")))
}
