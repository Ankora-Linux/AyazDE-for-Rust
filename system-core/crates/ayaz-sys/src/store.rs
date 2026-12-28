use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::security::{is_core_protected_package, validate_package_name};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoreCatalogItem {
    pub pkg_name: String,
    pub display_name: String,
    pub category: String,
    pub summary: String,
}

pub fn curated_catalog() -> Vec<StoreCatalogItem> {
    vec![
        item(
            "firefox-esr",
            "Firefox ESR",
            "Internet",
            "Debian 13 uzun sureli destek web tarayicisi",
        ),
        item(
            "libreoffice",
            "LibreOffice",
            "Ofis",
            "Metin belgesi, tablo ve sunum paketi",
        ),
        item(
            "vlc",
            "VLC",
            "Medya",
            "Video ve ses oynatici",
        ),
        item(
            "gimp",
            "GIMP",
            "Tasarim",
            "Raster gorsel duzenleyici",
        ),
        item(
            "inkscape",
            "Inkscape",
            "Tasarim",
            "Vektorel cizim ve SVG araci",
        ),
        item(
            "geany",
            "Geany",
            "Gelistirme",
            "Hafif metin ve kod duzenleyici",
        ),
        item(
            "gparted",
            "GParted",
            "Sistem",
            "Disk bolumleme araci",
        ),
        item(
            "obs-studio",
            "OBS Studio",
            "Medya",
            "Ekran kayit ve yayin araci",
        ),
        item(
            "kdenlive",
            "Kdenlive",
            "Medya",
            "Video kurgu uygulamasi",
        ),
        item(
            "scratch",
            "Scratch",
            "Egitim",
            "Blok tabanli programlama ortami",
        ),
        item(
            "gcompris-qt",
            "GCompris",
            "Egitim",
            "Okul ve ogrenci etkinlik paketi",
        ),
        item(
            "tuxmath",
            "TuxMath",
            "Egitim",
            "Matematik alistirma oyunu",
        ),
        item(
            "stellarium",
            "Stellarium",
            "Egitim",
            "Gokyuzu ve astronomi simulasyonu",
        ),
        item(
            "btop",
            "btop",
            "Sistem",
            "Terminal tabanli kaynak izleyici",
        ),
        item(
            "timeshift",
            "Timeshift",
            "Sistem",
            "Sistem anlik goruntu ve geri yukleme araci",
        ),
    ]
}

fn item(pkg_name: &str, display_name: &str, category: &str, summary: &str) -> StoreCatalogItem {
    StoreCatalogItem {
        pkg_name: pkg_name.to_string(),
        display_name: display_name.to_string(),
        category: category.to_string(),
        summary: summary.to_string(),
    }
}

pub fn filter_catalog(query: &str, category: &str) -> Vec<StoreCatalogItem> {
    let q = query.trim().to_lowercase();
    let cat = category.trim();
    curated_catalog()
        .into_iter()
        .filter(|it| {
            let cat_ok = cat.is_empty() || cat == "Tumu" || it.category.eq_ignore_ascii_case(cat);
            let q_ok = q.is_empty()
                || it.display_name.to_lowercase().contains(&q)
                || it.pkg_name.to_lowercase().contains(&q)
                || it.summary.to_lowercase().contains(&q);
            cat_ok && q_ok
        })
        .collect()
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
                    "Cekirdek sistem paketi kaldirilamaz: {pkg}"
                )));
            }
            Ok(vec![
                "apt-get".to_string(),
                "remove".to_string(),
                "-y".to_string(),
                pkg.to_string(),
            ])
        }
        _ => Err(SysError::InvalidInput("Desteklenmeyen paket eylemi".to_string())),
    }
}
