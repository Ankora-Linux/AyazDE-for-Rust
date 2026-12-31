use crate::security::{validate_device_name, validate_folder_name, validate_safe_path};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserPlace {
    pub label: &'static str,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size_bytes: u64,
}

impl FileEntry {
    pub fn size_label(&self) -> String {
        if self.is_dir {
            return "Klasör".to_string();
        }
        format_bytes(self.size_bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveInfo {
    pub name: String,
    pub label: String,
    pub size: String,
    pub fstype: String,
    pub transport: String,
    pub mountpoint: Option<String>,
}

pub struct FileManager;

impl FileManager {
    pub fn home_dir() -> PathBuf {
        dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
    }

    pub fn trash_dir() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| Self::home_dir().join(".local").join("share"))
            .join("Trash")
            .join("files")
    }

    pub fn quick_places() -> Vec<UserPlace> {
        let home = Self::home_dir();
        let mut places = vec![UserPlace {
            label: "Ana Dizin",
            path: home.clone(),
        }];
        let mut seen = HashSet::new();
        seen.insert(home.clone());

        let candidates: [(&'static str, &[&str]); 6] = [
            ("Masaüstü", &["Masaüstü", "Desktop"]),
            ("İndirilenler", &["İndirilenler", "Downloads"]),
            ("Belgeler", &["Belgeler", "Documents"]),
            ("Resimler", &["Resimler", "Pictures"]),
            ("Müzik", &["Müzik", "Music"]),
            ("Videolar", &["Videolar", "Videos"]),
        ];

        for (label, names) in candidates {
            for folder in names {
                let candidate = home.join(folder);
                if candidate.is_dir() && seen.insert(candidate.clone()) {
                    places.push(UserPlace {
                        label,
                        path: candidate,
                    });
                    break;
                }
            }
        }

        let trash = Self::trash_dir();
        if trash.is_dir() && seen.insert(trash.clone()) {
            places.push(UserPlace {
                label: "Çöp Kutusu",
                path: trash,
            });
        }

        places
    }

    pub fn breadcrumbs(path: &Path) -> Vec<(String, PathBuf)> {
        let mut crumbs = Vec::new();
        let mut acc = PathBuf::new();

        for comp in path.components() {
            match comp {
                Component::RootDir => {
                    acc.push("/");
                    crumbs.push(("/".to_string(), acc.clone()));
                }
                Component::Prefix(prefix) => {
                    acc.push(prefix.as_os_str());
                    crumbs.push((prefix.as_os_str().to_string_lossy().to_string(), acc.clone()));
                }
                Component::Normal(part) => {
                    acc.push(part);
                    crumbs.push((part.to_string_lossy().to_string(), acc.clone()));
                }
                Component::CurDir | Component::ParentDir => {}
            }
        }

        if crumbs.is_empty() {
            crumbs.push(("/".to_string(), PathBuf::from("/")));
        }
        crumbs
    }

    pub fn list_directory(path: &Path, show_hidden: bool) -> Result<Vec<FileEntry>, String> {
        let safe_path = validate_safe_path(path)?;
        let read_dir = fs::read_dir(&safe_path)
            .map_err(|e| format!("Dizin okunamadı ({}): {e}", safe_path.display()))?;

        let mut items = Vec::new();
        for entry in read_dir.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !show_hidden && name.starts_with('.') {
                continue;
            }
            let entry_path = entry.path();
            let meta = entry.metadata().ok();
            let is_dir = meta.as_ref().is_some_and(|m| m.is_dir());
            let size_bytes = if is_dir {
                0
            } else {
                meta.as_ref().map_or(0, |m| m.len())
            };
            items.push(FileEntry {
                name,
                path: entry_path,
                is_dir,
                size_bytes,
            });
        }

        items.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(items)
    }

    pub fn create_directory(parent: &Path, name: &str) -> Result<PathBuf, String> {
        let safe_parent = validate_safe_path(parent)?;
        let clean_name = validate_folder_name(name)?;
        let target = safe_parent.join(clean_name);
        if target.exists() {
            return Err(format!("'{clean_name}' zaten mevcut"));
        }
        fs::create_dir(&target)
            .map_err(|e| format!("Klasör oluşturulamadı ({clean_name}): {e}"))?;
        Ok(target)
    }

    pub fn write_text_file_atomic(path: &Path, content: &str) -> Result<String, String> {
        let safe_path = validate_safe_path(path)?;
        let Some(parent) = safe_path.parent() else {
            return Err("Üst dizin geçersiz".to_string());
        };
        if !parent.is_dir() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Üst dizin oluşturulamadı: {e}"))?;
        }
        let tmp_name = format!(
            ".{}.tmp.{}",
            safe_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("note"),
            std::process::id()
        );
        let tmp_path = parent.join(tmp_name);
        if let Err(err) = fs::write(&tmp_path, content) {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("Geçici dosya yazılamadı: {err}"));
        }
        if let Err(err) = fs::rename(&tmp_path, &safe_path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("Dosya kaydedilemedi: {err}"));
        }
        Ok(format!("Kaydedildi: {}", safe_path.display()))
    }

    pub fn open_path(path: &Path) -> Result<String, String> {
        let safe_path = validate_safe_path(path)?;
        Command::new("xdg-open")
            .arg(&safe_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| format!("Açıldı: {}", safe_path.display()))
            .map_err(|e| format!("Dosya açılamadı: {e}"))
    }

    pub fn list_removable_drives() -> Vec<DriveInfo> {
        let Ok(out) = Command::new("lsblk")
            .args([
                "-J",
                "-o",
                "NAME,LABEL,SIZE,FSTYPE,TRAN,RM,MOUNTPOINT,MOUNTPOINTS,TYPE",
            ])
            .output()
        else {
            return Vec::new();
        };
        if !out.status.success() {
            return Vec::new();
        }
        parse_lsblk_json(&String::from_utf8_lossy(&out.stdout))
    }

    pub fn mount_drive(device: &str) -> Result<String, String> {
        let dev = validate_device_name(device)?;
        let out = Command::new("udisksctl")
            .args(["mount", "-b", &format!("/dev/{dev}"), "--no-user-interaction"])
            .output()
            .map_err(|e| format!("udisksctl çalıştırılamadı: {e}"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }

    pub fn unmount_drive(device: &str) -> Result<String, String> {
        let dev = validate_device_name(device)?;
        let out = Command::new("udisksctl")
            .args([
                "unmount",
                "-b",
                &format!("/dev/{dev}"),
                "--no-user-interaction",
            ])
            .output()
            .map_err(|e| format!("udisksctl çalıştırılamadı: {e}"))?;
        if out.status.success() {
            Ok(format!("/dev/{dev} güvenle ayrıldı"))
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}

#[derive(Deserialize)]
struct LsblkRoot {
    blockdevices: Vec<LsblkNode>,
}

#[derive(Deserialize)]
struct LsblkNode {
    name: String,
    label: Option<String>,
    size: Option<String>,
    fstype: Option<String>,
    tran: Option<String>,
    rm: Option<serde_json::Value>,
    mountpoint: Option<String>,
    mountpoints: Option<Vec<Option<String>>>,
    #[serde(rename = "type")]
    dev_type: Option<String>,
    children: Option<Vec<LsblkNode>>,
}

pub fn parse_lsblk_json(raw: &str) -> Vec<DriveInfo> {
    let Ok(parsed) = serde_json::from_str::<LsblkRoot>(raw) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for dev in parsed.blockdevices {
        collect_removable(&dev, dev.tran.as_deref(), is_rm_truthy(&dev.rm), &mut result);
    }
    result
}

fn is_rm_truthy(val: &Option<serde_json::Value>) -> bool {
    match val {
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::Number(n)) => n.as_u64() == Some(1),
        Some(serde_json::Value::String(s)) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

fn collect_removable(
    node: &LsblkNode,
    inherited_tran: Option<&str>,
    inherited_rm: bool,
    out: &mut Vec<DriveInfo>,
) {
    let tran = node.tran.as_deref().or(inherited_tran).unwrap_or("");
    let rm = is_rm_truthy(&node.rm) || inherited_rm;
    let is_usb_or_mmc = matches!(tran, "usb" | "mmc");
    let is_part = node.dev_type.as_deref() == Some("part");
    let has_fs = node.fstype.as_deref().is_some_and(|f| !f.is_empty());

    if (rm || is_usb_or_mmc) && (is_part || (node.children.is_none() && has_fs)) {
        let mp = node
            .mountpoint
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                node.mountpoints.as_ref().and_then(|list| {
                    list.iter()
                        .flatten()
                        .find(|s| !s.trim().is_empty())
                        .cloned()
                })
            });
        out.push(DriveInfo {
            name: node.name.clone(),
            label: node
                .label
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| node.name.clone()),
            size: node.size.clone().unwrap_or_else(|| "-".to_string()),
            fstype: node.fstype.clone().unwrap_or_else(|| "-".to_string()),
            transport: if tran.is_empty() {
                "disk".to_string()
            } else {
                tran.to_string()
            },
            mountpoint: mp,
        });
    }

    if let Some(children) = &node.children {
        for child in children {
            collect_removable(child, Some(tran), rm, out);
        }
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsblk_parser_detects_usb_sata_with_rm_false() {
        let sample = r#"{
            "blockdevices": [
                {
                    "name": "sdb",
                    "tran": "usb",
                    "rm": false,
                    "type": "disk",
                    "children": [
                        {
                            "name": "sdb1",
                            "label": "ANKORA_USB",
                            "size": "32G",
                            "fstype": "exfat",
                            "rm": false,
                            "type": "part",
                            "mountpoints": ["/media/ankora/ANKORA_USB"]
                        }
                    ]
                }
            ]
        }"#;
        let drives = parse_lsblk_json(sample);
        assert_eq!(drives.len(), 1);
        assert_eq!(drives[0].name, "sdb1");
        assert_eq!(drives[0].label, "ANKORA_USB");
        assert_eq!(
            drives[0].mountpoint.as_deref(),
            Some("/media/ankora/ANKORA_USB")
        );
    }

    #[test]
    fn lsblk_parser_filters_empty_mountpoints() {
        let sample = r#"{
            "blockdevices": [
                {
                    "name": "sdc1",
                    "label": "FLASH",
                    "size": "16G",
                    "fstype": "vfat",
                    "tran": "usb",
                    "rm": true,
                    "type": "part",
                    "mountpoint": "   ",
                    "mountpoints": ["", null]
                }
            ]
        }"#;
        let drives = parse_lsblk_json(sample);
        assert_eq!(drives.len(), 1);
        assert_eq!(drives[0].mountpoint, None);
    }

    #[test]
    fn breadcrumbs_build_clickable_segments() {
        let crumbs = FileManager::breadcrumbs(Path::new("/home/ankora/Belgeler"));
        assert_eq!(crumbs.len(), 4);
        assert_eq!(crumbs[0], ("/".to_string(), PathBuf::from("/")));
        assert_eq!(crumbs[1], ("home".to_string(), PathBuf::from("/home")));
        assert_eq!(
            crumbs[2],
            ("ankora".to_string(), PathBuf::from("/home/ankora"))
        );
        assert_eq!(
            crumbs[3],
            (
                "Belgeler".to_string(),
                PathBuf::from("/home/ankora/Belgeler")
            )
        );
    }

    #[test]
    fn byte_formatter_handles_scales() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
    }
}
