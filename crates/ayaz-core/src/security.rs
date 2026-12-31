use std::path::{Component, Path, PathBuf};

/// Validates a systemd unit name against an explicit allowlist.
pub fn validate_unit_name(name: &str) -> Result<&str, String> {
    if name.is_empty() || name.len() > 128 {
        return Err("Servis adı boş veya çok uzun".to_string());
    }
    if name.starts_with('-') || name.contains("..") || name.contains('/') {
        return Err("Geçersiz servis adı biçimi".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '@' | ':'))
    {
        return Err("Servis adında izin verilmeyen karakter var".to_string());
    }
    Ok(name)
}

/// Validates a single folder name (no path traversal, slashes, NUL or option prefix).
pub fn validate_folder_name(name: &str) -> Result<&str, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 96 {
        return Err("Klasör adı boş veya çok uzun".to_string());
    }
    if trimmed == "." || trimmed == ".." || trimmed.starts_with('-') {
        return Err("Geçersiz klasör adı".to_string());
    }
    if trimmed
        .chars()
        .any(|c| matches!(c, '/' | '\\' | '\0' | '\n' | '\r'))
    {
        return Err("Klasör adında yasaklı karakter var".to_string());
    }
    Ok(trimmed)
}

/// Validates a Debian package name against Debian policy syntax.
pub fn validate_package_name(name: &str) -> Result<&str, String> {
    if name.is_empty() || name.len() > 64 {
        return Err("Paket adı boş veya çok uzun".to_string());
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or(' ');
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return Err("Paket adı küçük harf veya rakamla başlamalıdır".to_string());
    }
    if !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '+' | '.' | '-')) {
        return Err("Paket adında izin verilmeyen karakter var".to_string());
    }
    Ok(name)
}

/// Validates a Linux block device name (e.g. sdb1, nvme0n1p2, mmcblk0p1).
pub fn validate_device_name(name: &str) -> Result<&str, String> {
    if name.is_empty() || name.len() > 32 {
        return Err("Aygıt adı boş veya çok uzun".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    {
        return Err("Aygıt adında izin verilmeyen karakter var".to_string());
    }
    let allowed_prefix = name.starts_with("sd")
        || name.starts_with("nvme")
        || name.starts_with("mmcblk")
        || name.starts_with("vd")
        || name.starts_with("sr");
    if !allowed_prefix {
        return Err("Yalnızca standart blok aygıt adları kabul edilir".to_string());
    }
    Ok(name)
}

/// Validates an X11/Wayland display output identifier (e.g. eDP-1, HDMI-A-1, DP-2).
pub fn validate_display_output(output: &str) -> Result<&str, String> {
    if output.is_empty() || output.len() > 32 || output.starts_with('-') {
        return Err("Geçersiz ekran çıkışı adı".to_string());
    }
    if !output
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    {
        return Err("Ekran çıkışında izin verilmeyen karakter var".to_string());
    }
    Ok(output)
}

/// Validates a display resolution mode string (e.g. 1920x1080).
pub fn validate_display_mode(mode: &str) -> Result<&str, String> {
    let Some((w, h)) = mode.split_once('x') else {
        return Err("Çözünürlük WxH biçiminde olmalıdır".to_string());
    };
    let width: u32 = w
        .parse()
        .map_err(|_| "Geçersiz çözünürlük genişliği".to_string())?;
    let height: u32 = h
        .parse()
        .map_err(|_| "Geçersiz çözünürlük yüksekliği".to_string())?;
    if !(320..=7680).contains(&width) || !(200..=4320).contains(&height) {
        return Err("Çözünürlük desteklenen aralık dışında".to_string());
    }
    Ok(mode)
}

/// Safely normalizes and validates a filesystem path without shell interpretation.
pub fn validate_safe_path(path: &Path) -> Result<PathBuf, String> {
    let raw = path.to_string_lossy();
    if raw.is_empty() || raw.contains('\0') {
        return Err("Geçersiz dosya yolu".to_string());
    }
    if !path.is_absolute() && raw.starts_with('-') {
        return Err("Seçenek gibi başlayan göreli dosya yolu reddedildi".to_string());
    }
    if path.exists() {
        path.canonicalize()
            .map_err(|e| format!("Yol çözümlenemedi: {e}"))
    } else {
        let mut normalized = PathBuf::new();
        for comp in path.components() {
            match comp {
                Component::ParentDir => {
                    normalized.pop();
                }
                Component::CurDir => {}
                other => normalized.push(other.as_os_str()),
            }
        }
        if !normalized.is_absolute() && normalized.to_string_lossy().starts_with('-') {
            return Err("Seçenek gibi başlayan dosya yolu reddedildi".to_string());
        }
        Ok(normalized)
    }
}

/// Parses a .desktop Exec= value into program + args, stripping freedesktop field codes
/// and rejecting shell metacharacters or control bytes.
pub fn parse_desktop_exec(exec: &str) -> Result<(String, Vec<String>), String> {
    let trimmed = exec.trim();
    if trimmed.is_empty() {
        return Err("Boş yürütme komutu".to_string());
    }
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;

    for ch in trimmed.chars() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            c if c.is_whitespace() && !in_single && !in_double => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    if in_single || in_double {
        return Err("Kapanmamış tırnak içeren yürütme komutu".to_string());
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

    let Some((prog, args)) = cleaned.split_first() else {
        return Err("Çalıştırılacak ikili bulunamadı".to_string());
    };

    if prog.starts_with('-')
        || prog
            .chars()
            .any(|c| matches!(c, ';' | '|' | '&' | '$' | '`' | '\n' | '\r' | '\0'))
    {
        return Err("Güvenli olmayan program adı reddedildi".to_string());
    }

    for arg in args {
        if arg.chars().any(|c| matches!(c, '\0' | '\n' | '\r')) {
            return Err("Komut parametresinde denetim karakteri reddedildi".to_string());
        }
    }

    Ok((prog.clone(), args.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_name_allowlist_works() {
        assert!(validate_unit_name("NetworkManager.service").is_ok());
        assert!(validate_unit_name("getty@tty1.service").is_ok());
        assert!(validate_unit_name("-rf").is_err());
        assert!(validate_unit_name("foo;rm -rf /").is_err());
        assert!(validate_unit_name("../etc/passwd").is_err());
    }

    #[test]
    fn folder_and_package_validators_work() {
        assert_eq!(validate_folder_name("  Projeler  ").unwrap(), "Projeler");
        assert!(validate_folder_name(".").is_err());
        assert!(validate_folder_name("..").is_err());
        assert!(validate_folder_name("a/b").is_err());
        assert!(validate_folder_name("-rf").is_err());
        assert!(validate_folder_name("").is_err());

        assert!(validate_package_name("firefox-esr").is_ok());
        assert!(validate_package_name("libstdc++6").is_ok());
        assert!(validate_package_name("UPPER").is_err());
        assert!(validate_package_name("-flag").is_err());
        assert!(validate_package_name("pkg;id").is_err());
    }

    #[test]
    fn device_name_validation_works() {
        assert!(validate_device_name("sdb1").is_ok());
        assert!(validate_device_name("nvme0n1p2").is_ok());
        assert!(validate_device_name("mmcblk0p1").is_ok());
        assert!(validate_device_name("/dev/sdb1").is_err());
        assert!(validate_device_name("sda1;reboot").is_err());
        assert!(validate_device_name("loop0").is_err());
    }

    #[test]
    fn display_validators_work() {
        assert!(validate_display_output("eDP-1").is_ok());
        assert!(validate_display_output("HDMI-A-1").is_ok());
        assert!(validate_display_output("--output").is_err());
        assert!(validate_display_mode("1920x1080").is_ok());
        assert!(validate_display_mode("99999x99999").is_err());
        assert!(validate_display_mode("1920").is_err());
    }

    #[test]
    fn safe_path_rejects_option_injection_and_nul() {
        assert!(validate_safe_path(Path::new("-rf")).is_err());
        assert!(validate_safe_path(Path::new("--help")).is_err());
        assert!(validate_safe_path(Path::new("file\0name")).is_err());
        assert!(validate_safe_path(Path::new("")).is_err());
        assert!(validate_safe_path(Path::new("/tmp/ayaz-nonexistent-check")).is_ok());
    }

    #[test]
    fn desktop_exec_parser_strips_field_codes_and_blocks_injection() {
        let (prog, args) = parse_desktop_exec("firefox --new-window %U").unwrap();
        assert_eq!(prog, "firefox");
        assert_eq!(args, vec!["--new-window"]);

        assert!(parse_desktop_exec("sh;rm -rf /").is_err());
        assert!(parse_desktop_exec("\"unterminated").is_err());
        assert!(parse_desktop_exec("echo \"line1\nline2\"").is_err());
        assert!(parse_desktop_exec("echo \"bad\0arg\"").is_err());
    }
}
