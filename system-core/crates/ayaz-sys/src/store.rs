use std::collections::HashSet;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::security::{is_core_protected_package, validate_package_name};

pub const STORE_CATEGORIES: &[(&str, &str)] = &[
    ("featured", "Öne Çıkanlar"),
    ("all", "Tümü"),
    ("school", "Eğitim"),
    ("dev", "Geliştirme"),
    ("media", "Çoklu Ortam"),
    ("graphics", "Grafik"),
    ("net", "İnternet"),
    ("office", "Ofis"),
    ("util", "Araçlar"),
    ("sys", "Sistem"),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoreCatalogItem {
    pub pkg_name: String,
    pub display_name: String,
    pub category_id: String,
    pub category: String,
    pub source: String,
    pub summary: String,
    pub featured: bool,
}

pub fn curated_catalog() -> Vec<StoreCatalogItem> {
    vec![
        item("firefox-esr", "Firefox ESR", "net", "İnternet", "Debian APT", "Uzun süreli destekli web tarayıcısı", true),
        item("libreoffice", "LibreOffice", "office", "Ofis", "Debian APT", "Metin belgesi, hesap tablosu ve sunum paketi", true),
        item("vlc", "VLC Oynatıcı", "media", "Çoklu Ortam", "Debian APT", "Açık kaynak video ve ses oynatıcı", true),
        item("gimp", "GIMP", "graphics", "Grafik", "Debian APT", "Görsel işleme ve düzenleme aracı", true),
        item("inkscape", "Inkscape", "graphics", "Grafik", "Debian APT", "Vektörel çizim ve SVG editörü", false),
        item("geany", "Geany", "dev", "Geliştirme", "Debian APT", "Hafif kod ve metin düzenleyici", true),
        item("podman", "Podman", "dev", "Geliştirme", "Debian APT", "systemd uyumlu köksüz konteyner motoru", false),
        item("build-essential", "Build Essential", "dev", "Geliştirme", "Debian APT", "GCC, G++ ve temel derleme araçları", false),
        item("obs-studio", "OBS Studio", "media", "Çoklu Ortam", "Debian APT", "Ekran kaydı ve canlı yayın yazılımı", false),
        item("kdenlive", "Kdenlive", "media", "Çoklu Ortam", "Debian APT", "Çok kanallı video kurgu aracı", false),
        item("gparted", "GParted", "sys", "Sistem", "Debian APT", "Disk bölümleme ve biçimlendirme aracı", false),
        item("btop", "btop", "sys", "Sistem", "Debian APT", "Uçbirim tabanlı sistem kaynak izleyici", false),
        item("timeshift", "Timeshift", "sys", "Sistem", "Debian APT", "Sistem anlık görüntü ve geri yükleme", true),
        item("gnome-boxes", "GNOME Boxes", "sys", "Sistem", "Debian APT", "Sade sanal makine yöneticisi", false),
        item("scratch", "Scratch", "school", "Eğitim", "Debian APT", "Blok tabanlı programlama ortamı", true),
        item("gcompris-qt", "GCompris", "school", "Eğitim", "Debian APT", "Okul ve öğrenci etkinlik seti", false),
        item("stellarium", "Stellarium", "school", "Eğitim", "Debian APT", "Gökyüzü ve astronomi benzetimi", false),
        item("thunderbird", "Thunderbird", "net", "İnternet", "Debian APT", "E-posta ve takvim istemcisi", false),
        item("htop", "htop", "util", "Araçlar", "Debian APT", "Hafif süreç izleme aracı", false),
        item("7zip", "7-Zip", "util", "Araçlar", "Debian APT", "Yüksek sıkıştırmalı arşiv aracı", false),
    ]
}

fn item(
    pkg_name: &str,
    display_name: &str,
    category_id: &str,
    category: &str,
    source: &str,
    summary: &str,
    featured: bool,
) -> StoreCatalogItem {
    StoreCatalogItem {
        pkg_name: pkg_name.to_string(),
        display_name: display_name.to_string(),
        category_id: category_id.to_string(),
        category: category.to_string(),
        source: source.to_string(),
        summary: summary.to_string(),
        featured,
    }
}

pub fn filter_catalog(query: &str, category_id: &str) -> Vec<StoreCatalogItem> {
    let q = query.trim().to_lowercase();
    let cat = category_id.trim().to_lowercase();
    curated_catalog()
        .into_iter()
        .filter(|it| {
            let cat_ok = cat.is_empty()
                || cat == "all"
                || cat == "tumu"
                || (cat == "featured" && it.featured)
                || it.category_id.eq_ignore_ascii_case(&cat)
                || it.category.eq_ignore_ascii_case(&cat);
            let q_ok = q.is_empty()
                || it.display_name.to_lowercase().contains(&q)
                || it.pkg_name.to_lowercase().contains(&q)
                || it.summary.to_lowercase().contains(&q);
            cat_ok && q_ok
        })
        .collect()
}

pub fn installed_packages_set() -> HashSet<String> {
    let Ok(out) = Command::new("dpkg-query")
        .args(["-W", "-f=${Package}\t${db:Status-Abbrev}\n"])
        .output()
    else {
        return HashSet::new();
    };
    if !out.status.success() {
        return HashSet::new();
    }
    let mut set = HashSet::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if let Some((pkg, status)) = line.split_once('\t') {
            if status.starts_with("ii") {
                set.insert(pkg.trim().to_string());
            }
        }
    }
    set
}

pub fn is_package_installed(pkg: &str) -> bool {
    if validate_package_name(pkg).is_err() {
        return false;
    }
    let Ok(out) = Command::new("dpkg-query")
        .args(["-W", "-f=${Status}", pkg])
        .output()
    else {
        return false;
    };
    out.status.success()
        && String::from_utf8_lossy(&out.stdout)
            .trim()
            .eq("install ok installed")
}

pub fn build_pkg_action_args(action: &str, pkg: &str) -> SysResult<Vec<String>> {
    validate_package_name(pkg)?;
    match action {
        "install" => Ok(vec![
            "apt-get".to_string(),
            "install".to_string(),
            "-y".to_string(),
            "--no-install-recommends".to_string(),
            pkg.to_string(),
        ]),
        "remove" => {
            if is_core_protected_package(pkg) {
                return Err(SysError::PermissionDenied(format!(
                    "Çekirdek sistem paketi kaldırılamaz: {pkg}"
                )));
            }
            Ok(vec![
                "apt-get".to_string(),
                "remove".to_string(),
                "-y".to_string(),
                pkg.to_string(),
            ])
        }
        _ => Err(SysError::InvalidInput(
            "Desteklenmeyen paket eylemi".to_string(),
        )),
    }
}

pub fn run_pkg_action(action: &str, pkg: &str) -> SysResult<String> {
    let args = build_pkg_action_args(action, pkg)?;
    let status = Command::new("pkexec")
        .args(&args)
        .status()
        .map_err(|e| SysError::CommandFailed(format!("pkexec çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(format!("{pkg} için {action} işlemi tamamlandı"))
    } else {
        Err(SysError::CommandFailed(format!(
            "{pkg} işlemi hata koduyla döndü: {:?}",
            status.code()
        )))
    }
}
