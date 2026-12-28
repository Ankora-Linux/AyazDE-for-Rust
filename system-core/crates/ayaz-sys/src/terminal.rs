use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::security::sanitize_desktop_exec;

pub const MAX_OUTPUT_BYTES: usize = 128 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub truncated: bool,
    pub next_cwd: PathBuf,
}

pub fn run_command_in_dir(cwd: &Path, raw_cmd: &str) -> SysResult<CommandOutput> {
    let trimmed = raw_cmd.trim();
    if trimmed.is_empty() {
        return Err(SysError::InvalidInput("Boş komut çalıştırılamaz".to_string()));
    }
    let argv = sanitize_desktop_exec(trimmed)?;
    let Some((program, args)) = argv.split_first() else {
        return Err(SysError::InvalidInput("Komut ayrıştırılamadı".to_string()));
    };

    if program == "cd" {
        let target = args
            .first()
            .map(PathBuf::from)
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| cwd.to_path_buf());
        let resolved = if target.is_absolute() {
            target
        } else {
            cwd.join(target)
        };
        let canonical = resolved
            .canonicalize()
            .map_err(|e| SysError::InvalidInput(format!("Dizin bulunamadı: {e}")))?;
        return Ok(CommandOutput {
            exit_code: 0,
            stdout: canonical.to_string_lossy().to_string(),
            stderr: String::new(),
            truncated: false,
            next_cwd: canonical,
        });
    }

    let output = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| SysError::CommandFailed(format!("{program} çalıştırılamadı: {e}")))?;

    let (stdout, out_trunc) = truncate_utf8(&output.stdout, MAX_OUTPUT_BYTES);
    let (stderr, err_trunc) = truncate_utf8(&output.stderr, MAX_OUTPUT_BYTES);
    Ok(CommandOutput {
        exit_code: output.status.code().unwrap_or(-1),
        stdout,
        stderr,
        truncated: out_trunc || err_trunc,
        next_cwd: cwd.to_path_buf(),
    })
}

fn truncate_utf8(bytes: &[u8], limit: usize) -> (String, bool) {
    if bytes.len() <= limit {
        return (String::from_utf8_lossy(bytes).to_string(), false);
    }
    let slice = &bytes[..limit];
    (String::from_utf8_lossy(slice).to_string(), true)
}
