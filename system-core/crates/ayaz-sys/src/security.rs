use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{SysError, SysResult};

pub const ALLOWED_KEYBOARDS: &[&str] = &["tr", "tr_f", "us", "de", "fr", "gb"];
pub const ALLOWED_LANGUAGES: &[&str] = &["tr_TR.UTF-8", "en_US.UTF-8"];

pub const CORE_PROTECTED_PACKAGES: &[&str] = &[
    "systemd",
    "systemd-sysv",
    "sysvinit-core",
    "ayaz-de",
    "ayaz-de-native",
    "ayaz-de-rust",
    "openbox",
    "lightdm",
    "libc6",
    "apt",
    "dpkg",
    "bash",
    "coreutils",
    "xserver-xorg-core",
];

pub fn validate_package_name(name: &str) -> SysResult<&str> {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 {
        return Err(SysError::InvalidInput(
            "Paket adi 1 ile 128 karakter arasinda olmali".to_string(),
        ));
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return Err(SysError::InvalidInput(
            "Paket adi kucuk harf veya rakamla baslamali".to_string(),
        ));
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'+' | b'.' | b'-'))
    {
        return Err(SysError::InvalidInput(
            "Paket adi yalniz izinli ASCII karakterleri icermeli".to_string(),
        ));
    }
    Ok(name)
}

pub fn validate_unit_name(unit: &str) -> SysResult<&str> {
    let bytes = unit.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 || unit.contains("..") || unit.contains('/') {
        return Err(SysError::InvalidInput(
            "Gecersiz systemd birim adi".to_string(),
        ));
    }
    if !bytes.iter().all(|b| {
        b.is_ascii_alphanumeric() || matches!(b, b'@' | b'.' | b'_' | b':' | b'-')
    }) {
        return Err(SysError::InvalidInput(
            "Systemd birim adi izin disi karakter iceriyor".to_string(),
        ));
    }
    Ok(unit)
}

pub fn validate_block_device(dev: &str) -> SysResult<&str> {
    let Some(name) = dev.strip_prefix("/dev/") else {
        return Err(SysError::InvalidInput(
            "Blok aygiti /dev/ ile baslamali".to_string(),
        ));
    };
    if name.is_empty() || name.contains('/') || name.contains("..") {
        return Err(SysError::InvalidInput("Gecersiz blok aygiti yolu".to_string()));
    }
    let valid_sd = is_sd_or_vd(name, "sd") || is_sd_or_vd(name, "vd");
    let valid_nvme = is_nvme(name);
    let valid_mmc = is_mmc(name);
    if valid_sd || valid_nvme || valid_mmc {
        Ok(dev)
    } else {
        Err(SysError::InvalidInput(
            "Desteklenmeyen blok aygiti adi".to_string(),
        ))
    }
}

fn is_sd_or_vd(name: &str, prefix: &str) -> bool {
    let Some(rest) = name.strip_prefix(prefix) else {
        return false;
    };
    let mut chars = rest.chars();
    let Some(letter) = chars.next() else {
        return false;
    };
    letter.is_ascii_lowercase() && chars.all(|c| c.is_ascii_digit())
}

fn is_nvme(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("nvme") else {
        return false;
    };
    let Some((ctrl, after_n)) = rest.split_once('n') else {
        return false;
    };
    if ctrl.is_empty() || !ctrl.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    match after_n.split_once('p') {
        Some((ns, part)) => {
            !ns.is_empty()
                && !part.is_empty()
                && ns.bytes().all(|b| b.is_ascii_digit())
                && part.bytes().all(|b| b.is_ascii_digit())
        }
        None => !after_n.is_empty() && after_n.bytes().all(|b| b.is_ascii_digit()),
    }
}

fn is_mmc(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("mmcblk") else {
        return false;
    };
    match rest.split_once('p') {
        Some((idx, part)) => {
            !idx.is_empty()
                && !part.is_empty()
                && idx.bytes().all(|b| b.is_ascii_digit())
                && part.bytes().all(|b| b.is_ascii_digit())
        }
        None => !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()),
    }
}

pub fn validate_network_uri(uri: &str) -> SysResult<&str> {
    let trimmed = uri.trim();
    let rest = if let Some(r) = trimmed.strip_prefix("smb://") {
        r
    } else if let Some(r) = trimmed.strip_prefix("sftp://") {
        r
    } else if let Some(r) = trimmed.strip_prefix("ftp://") {
        r
    } else {
        return Err(SysError::InvalidInput(
            "Yalniz smb://, sftp:// ve ftp:// adreslerine izin verilir".to_string(),
        ));
    };
    if rest.is_empty() || rest.starts_with('/') {
        return Err(SysError::InvalidInput(
            "Ag adresinde sunucu adi bos olamaz".to_string(),
        ));
    }
    let bad = trimmed.chars().any(|c| {
        c.is_whitespace()
            || c.is_control()
            || matches!(c, ';' | '|' | '&' | '`' | '$' | '(' | ')' | '<' | '>' | '"' | '\'')
    });
    if bad {
        return Err(SysError::InvalidInput(
            "Ag adresi izin disi karakter iceriyor".to_string(),
        ));
    }
    Ok(trimmed)
}

pub fn validate_x11_window_id(id: &str) -> SysResult<&str> {
    let Some(hex) = id.strip_prefix("0x") else {
        return Err(SysError::InvalidInput(
            "Pencere kimligi 0x ile baslamali".to_string(),
        ));
    };
    if hex.is_empty() || hex.len() > 16 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(SysError::InvalidInput(
            "Gecersiz onaltilik pencere kimligi".to_string(),
        ));
    }
    Ok(id)
}

pub fn validate_timezone(tz: &str) -> SysResult<&str> {
    if tz.is_empty() || tz.len() > 64 || tz.contains("..") || tz.starts_with('/') {
        return Err(SysError::InvalidInput("Gecersiz saat dilimi".to_string()));
    }
    if !tz
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'-' | b'+'))
    {
        return Err(SysError::InvalidInput(
            "Saat dilimi izin disi karakter iceriyor".to_string(),
        ));
    }
    Ok(tz)
}

pub fn validate_keyboard(layout: &str) -> SysResult<&str> {
    if ALLOWED_KEYBOARDS.contains(&layout) {
        Ok(layout)
    } else {
        Err(SysError::InvalidInput(
            "Desteklenmeyen klavye duzeni".to_string(),
        ))
    }
}

pub fn validate_language(lang: &str) -> SysResult<&str> {
    if ALLOWED_LANGUAGES.contains(&lang) {
        Ok(lang)
    } else {
        Err(SysError::InvalidInput("Desteklenmeyen dil kodu".to_string()))
    }
}

pub fn is_core_protected_package(pkg: &str) -> bool {
    CORE_PROTECTED_PACKAGES.contains(&pkg)
}

pub fn ensure_private_runtime_dir() -> SysResult<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| dirs::config_dir().map(|d| d.join("ayaz-de").join("runtime")))
        .ok_or_else(|| {
            SysError::NotSupported("Kullanici calisma dizini belirlenemedi".to_string())
        })?;
    let target = base.join("ayaz");
    ensure_private_dir_at(&target)
}

pub fn ensure_private_dir_at(target: &Path) -> SysResult<PathBuf> {
    if let Ok(meta) = fs::symlink_metadata(target) {
        if meta.file_type().is_symlink() {
            return Err(SysError::PermissionDenied(
                "Sembolik bag olan calisma dizini reddedildi".to_string(),
            ));
        }
        if !meta.is_dir() {
            return Err(SysError::PermissionDenied(
                "Calisma dizini yolu gercek bir klasor degil".to_string(),
            ));
        }
    } else {
        fs::create_dir_all(target)?;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o700);
        fs::set_permissions(target, perms)?;
    }

    let final_meta = fs::symlink_metadata(target)?;
    if final_meta.file_type().is_symlink() || !final_meta.is_dir() {
        return Err(SysError::PermissionDenied(
            "Calisma dizini dogrulamasi basarisiz".to_string(),
        ));
    }
    Ok(target.to_path_buf())
}

pub fn hash_lock_pin(pin: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b":");
    hasher.update(pin.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

pub fn verify_lock_pin(pin: &str, salt: &str, expected_hex: &str) -> bool {
    let computed = hash_lock_pin(pin, salt);
    let a = computed.as_bytes();
    let b = expected_hex.trim().to_ascii_lowercase();
    let b_bytes = b.as_bytes();
    if a.len() != b_bytes.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b_bytes.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
