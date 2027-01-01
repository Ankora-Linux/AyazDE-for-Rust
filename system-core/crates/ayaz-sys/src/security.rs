use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{SysError, SysResult};

pub const ALLOWED_KEYBOARDS: &[&str] = &["tr", "tr_f", "us", "de", "fr", "gb"];
pub const ALLOWED_LANGUAGES: &[&str] = &["tr_TR.UTF-8", "en_US.UTF-8"];

pub const CORE_PROTECTED_PACKAGES: &[&str] = &[
    "systemd",
    "systemd-sysv",
    "linux-image-amd64",
    "libc6",
    "base-files",
    "dpkg",
    "apt",
    "bash",
    "coreutils",
    "login",
    "passwd",
    "sudo",
    "xserver-xorg-core",
    "openbox",
    "lightdm",
    "network-manager",
    "ayaz-de-native",
];

pub fn validate_package_name(name: &str) -> SysResult<&str> {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 {
        return Err(SysError::InvalidInput(
            "Paket adı 1 ile 128 karakter arasında olmalı".to_string(),
        ));
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return Err(SysError::InvalidInput(
            "Paket adı küçük harf veya rakamla başlamalı".to_string(),
        ));
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'+' | b'.' | b'-'))
    {
        return Err(SysError::InvalidInput(
            "Paket adı yalnızca izinli ASCII karakterleri içermeli".to_string(),
        ));
    }
    Ok(name)
}

pub fn validate_unit_name(unit: &str) -> SysResult<&str> {
    let bytes = unit.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 || unit.contains("..") || unit.contains('/') {
        return Err(SysError::InvalidInput(
            "Geçersiz systemd birim adı".to_string(),
        ));
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'@' | b'.' | b'_' | b':' | b'-'))
    {
        return Err(SysError::InvalidInput(
            "Systemd birim adı izin dışı karakter içeriyor".to_string(),
        ));
    }
    Ok(unit)
}

pub fn validate_block_device(dev: &str) -> SysResult<&str> {
    let Some(name) = dev.strip_prefix("/dev/") else {
        return Err(SysError::InvalidInput(
            "Blok aygıtı /dev/ ile başlamalı".to_string(),
        ));
    };
    if name.is_empty() || name.contains('/') || name.contains("..") {
        return Err(SysError::InvalidInput("Geçersiz blok aygıtı yolu".to_string()));
    }
    let valid_sd = is_sd_or_vd(name, "sd") || is_sd_or_vd(name, "vd");
    let valid_nvme = is_nvme(name);
    let valid_mmc = is_mmc(name);
    if valid_sd || valid_nvme || valid_mmc {
        Ok(dev)
    } else {
        Err(SysError::InvalidInput(
            "Desteklenmeyen blok aygıtı adı".to_string(),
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
            "Yalnızca smb://, sftp:// ve ftp:// adreslerine izin verilir".to_string(),
        ));
    };
    if rest.is_empty() || rest.starts_with('/') {
        return Err(SysError::InvalidInput(
            "Ağ adresinde sunucu adı boş olamaz".to_string(),
        ));
    }
    if has_shell_metachar(trimmed) {
        return Err(SysError::InvalidInput(
            "Ağ adresi izin dışı karakter içeriyor".to_string(),
        ));
    }
    Ok(trimmed)
}

pub fn validate_http_url(url: &str) -> SysResult<&str> {
    let trimmed = url.trim();
    let rest = if let Some(r) = trimmed.strip_prefix("https://") {
        r
    } else if let Some(r) = trimmed.strip_prefix("http://") {
        r
    } else {
        return Err(SysError::InvalidInput(
            "Yalnızca http:// veya https:// adreslerine izin verilir".to_string(),
        ));
    };
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .trim();
    if host.is_empty() || has_shell_metachar(trimmed) {
        return Err(SysError::InvalidInput("Geçersiz web adresi".to_string()));
    }
    Ok(trimmed)
}

pub fn validate_loopback_url(url: &str) -> SysResult<(String, u16)> {
    let clean = validate_http_url(url)?;
    let without_scheme = clean
        .strip_prefix("http://")
        .or_else(|| clean.strip_prefix("https://"))
        .ok_or_else(|| SysError::InvalidInput("Geçersiz yerel adres".to_string()))?;
    let authority = without_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    if authority.contains('@') {
        return Err(SysError::PermissionDenied(
            "Yerel AI adresinde kullanıcı bilgisi kullanılamaz".to_string(),
        ));
    }
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let Some((h, after)) = rest.split_once(']') else {
            return Err(SysError::InvalidInput("Geçersiz IPv6 adresi".to_string()));
        };
        let p = after
            .strip_prefix(':')
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(11434);
        (h, p)
    } else if let Some((h, p_str)) = authority.split_once(':') {
        let p = p_str
            .parse::<u16>()
            .map_err(|_| SysError::InvalidInput("Geçersiz port numarası".to_string()))?;
        (h, p)
    } else {
        (authority, 11434)
    };

    if matches!(host, "127.0.0.1" | "localhost" | "::1") && port > 0 {
        Ok((host.to_string(), port))
    } else {
        Err(SysError::PermissionDenied(
            "Ollama bağlantısı yalnızca yerel geri dönüş adresine (127.0.0.1/localhost/[::1]) açıktır"
                .to_string(),
        ))
    }
}

pub fn validate_username(name: &str) -> SysResult<&str> {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 32 {
        return Err(SysError::InvalidInput(
            "Kullanıcı adı 1 ile 32 karakter arasında olmalı".to_string(),
        ));
    }
    if !(bytes[0].is_ascii_lowercase() || bytes[0] == b'_') {
        return Err(SysError::InvalidInput(
            "Kullanıcı adı küçük harf veya alt çizgiyle başlamalı".to_string(),
        ));
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
    {
        return Err(SysError::InvalidInput(
            "Kullanıcı adı yalnızca izinli ASCII karakterleri içermeli".to_string(),
        ));
    }
    Ok(name)
}

pub fn validate_kill_pid(pid: u32) -> SysResult<u32> {
    if pid <= 1 {
        return Err(SysError::PermissionDenied(
            "Sistem çekirdek süreci (PID <= 1) sonlandırılamaz".to_string(),
        ));
    }
    if pid == std::process::id() {
        return Err(SysError::PermissionDenied(
            "Masaüstü kabuğunun kendi süreci buradan sonlandırılamaz".to_string(),
        ));
    }
    Ok(pid)
}

pub fn sanitize_desktop_exec(exec: &str) -> SysResult<Vec<String>> {
    if exec.contains('\0') || exec.contains('\n') || exec.contains('\r') {
        return Err(SysError::InvalidInput(
            "Çalıştırma komutu kontrol karakteri içeremez".to_string(),
        ));
    }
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
            ';' | '|' | '&' | '`' | '$' | '<' | '>' => {
                return Err(SysError::InvalidInput(
                    "Çalıştırma komutunda kabuk metakarakterine izin verilmez".to_string(),
                ));
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    let cleaned: Vec<String> = tokens
        .into_iter()
        .filter(|tok| {
            !matches!(
                tok.as_str(),
                "%f" | "%F"
                    | "%u"
                    | "%U"
                    | "%i"
                    | "%c"
                    | "%k"
                    | "%d"
                    | "%D"
                    | "%n"
                    | "%N"
                    | "%v"
                    | "%m"
            )
        })
        .collect();
    if cleaned.is_empty() {
        return Err(SysError::InvalidInput("Uygulama komutu boş".to_string()));
    }
    Ok(cleaned)
}

pub fn validate_x11_window_id(id: &str) -> SysResult<&str> {
    let Some(hex) = id.strip_prefix("0x") else {
        return Err(SysError::InvalidInput(
            "Pencere kimliği 0x ile başlamalı".to_string(),
        ));
    };
    if hex.is_empty() || hex.len() > 16 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(SysError::InvalidInput(
            "Geçersiz onaltılık pencere kimliği".to_string(),
        ));
    }
    Ok(id)
}

pub fn validate_timezone(tz: &str) -> SysResult<&str> {
    if tz.is_empty() || tz.len() > 64 || tz.contains("..") || tz.starts_with('/') {
        return Err(SysError::InvalidInput("Geçersiz saat dilimi".to_string()));
    }
    if !tz
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'-' | b'+'))
    {
        return Err(SysError::InvalidInput(
            "Saat dilimi izin dışı karakter içeriyor".to_string(),
        ));
    }
    Ok(tz)
}

pub fn validate_keyboard(layout: &str) -> SysResult<&str> {
    if ALLOWED_KEYBOARDS.contains(&layout) {
        Ok(layout)
    } else {
        Err(SysError::InvalidInput(
            "Desteklenmeyen klavye düzeni".to_string(),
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
            SysError::NotSupported("Kullanıcı çalışma dizini belirlenemedi".to_string())
        })?;
    let target = base.join("ayaz");
    ensure_private_dir_at(&target)
}

pub fn ensure_private_dir_at(target: &Path) -> SysResult<PathBuf> {
    if let Ok(meta) = fs::symlink_metadata(target) {
        if meta.file_type().is_symlink() {
            return Err(SysError::PermissionDenied(
                "Sembolik bağ olan çalışma dizini reddedildi".to_string(),
            ));
        }
        if !meta.is_dir() {
            return Err(SysError::PermissionDenied(
                "Çalışma dizini yolu gerçek bir klasör değil".to_string(),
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
            "Çalışma dizini doğrulaması başarısız".to_string(),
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

fn has_shell_metachar(value: &str) -> bool {
    value.chars().any(|c| {
        c.is_whitespace()
            || c.is_control()
            || matches!(
                c,
                ';' | '|' | '&' | '`' | '$' | '(' | ')' | '<' | '>' | '"' | '\''
            )
    })
}
