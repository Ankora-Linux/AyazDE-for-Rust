use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::config::FaceId;
use crate::error::{SysError, SysResult};
use crate::security::validate_x11_window_id;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ShelfEdge {
    Left,
    Bottom,
    Top,
    Right,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct StrutPartial(pub [u32; 12]);

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FaceMargins {
    pub top: u32,
    pub bottom: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeWindow {
    pub id: String,
    pub desktop: i32,
    pub pid: u32,
    pub wm_class: String,
    pub title: String,
}

pub fn face_margins(face: FaceId, panel_top: bool, taskbar_height: u16) -> FaceMargins {
    let tb = u32::from(taskbar_height.clamp(36, 60));
    match face {
        FaceId::Arduvaz => {
            let m = (tb + 16).max(58);
            if panel_top {
                FaceMargins { top: m, bottom: 0 }
            } else {
                FaceMargins { top: 0, bottom: m }
            }
        }
        FaceId::Bakir => FaceMargins { top: 0, bottom: 58 },
        FaceId::Bostan => FaceMargins {
            top: 28,
            bottom: 76,
        },
        FaceId::Civata => FaceMargins { top: 48, bottom: 8 },
        FaceId::Legacy => FaceMargins { top: 0, bottom: tb },
    }
}

pub fn compute_strut_partial(
    edge: ShelfEdge,
    thickness: u32,
    screen_w: u32,
    screen_h: u32,
) -> StrutPartial {
    let mut strut = [0u32; 12];
    match edge {
        ShelfEdge::Left => {
            strut[0] = thickness;
            strut[5] = screen_h;
        }
        ShelfEdge::Right => {
            strut[1] = thickness;
            strut[7] = screen_h;
        }
        ShelfEdge::Top => {
            strut[2] = thickness;
            strut[9] = screen_w;
        }
        ShelfEdge::Bottom => {
            strut[3] = thickness;
            strut[11] = screen_w;
        }
    }
    StrutPartial(strut)
}

pub fn parse_wmctrl_lx(raw: &str) -> Vec<NativeWindow> {
    let mut result = Vec::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            continue;
        }
        let id = parts[0];
        if validate_x11_window_id(id).is_err() {
            continue;
        }
        let desktop = parts[1].parse::<i32>().unwrap_or(0);
        let wm_class = parts[2].to_string();
        let title = if parts.len() >= 5 {
            parts[4..].join(" ")
        } else {
            parts[3].to_string()
        };
        result.push(NativeWindow {
            id: id.to_string(),
            desktop,
            pid: 0,
            wm_class,
            title,
        });
    }
    result
}

pub fn list_x11_windows() -> Vec<NativeWindow> {
    let Ok(out) = Command::new("wmctrl").arg("-lx").output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_wmctrl_lx(&String::from_utf8_lossy(&out.stdout))
}

pub fn activate_window(id: &str) -> SysResult<()> {
    validate_x11_window_id(id)?;
    let status = Command::new("wmctrl")
        .args(["-ia", id])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("wmctrl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(
            "Pencere öne getirilemedi".to_string(),
        ))
    }
}

pub fn close_window(id: &str) -> SysResult<()> {
    validate_x11_window_id(id)?;
    let status = Command::new("wmctrl")
        .args(["-ic", id])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("wmctrl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Pencere kapatılamadı".to_string()))
    }
}

pub fn set_workspace(ws_1based: u8) -> SysResult<()> {
    let idx = ws_1based.clamp(1, 4).saturating_sub(1).to_string();
    let status = Command::new("wmctrl")
        .args(["-s", &idx])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("wmctrl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(
            "Çalışma alanı değiştirilemedi".to_string(),
        ))
    }
}

pub fn show_desktop(enable: bool) -> SysResult<()> {
    let arg = if enable { "on" } else { "off" };
    let status = Command::new("wmctrl")
        .args(["-k", arg])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("wmctrl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(
            "Masaüstü görünümü değiştirilemedi".to_string(),
        ))
    }
}

pub fn snap_window(id: &str, mode: &str) -> SysResult<()> {
    validate_x11_window_id(id)?;
    let arg = match mode {
        "maximize" => "add,maximized_vert,maximized_horz",
        "restore" => "remove,maximized_vert,maximized_horz",
        "left" | "right" => "add,maximized_vert",
        _ => {
            return Err(SysError::InvalidInput(
                "Desteklenmeyen pencere yerleştirme modu".to_string(),
            ));
        }
    };
    let status = Command::new("wmctrl")
        .args(["-ir", id, "-b", arg])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("wmctrl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(
            "Pencere yerleştirilemedi".to_string(),
        ))
    }
}

pub fn is_compositor_running() -> bool {
    Command::new("pgrep")
        .args(["-x", "picom"])
        .output()
        .ok()
        .is_some_and(|o| o.status.success())
}
