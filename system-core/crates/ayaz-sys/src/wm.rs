use std::process::Command;

use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeWindow {
    pub id: String,
    pub desktop: i32,
    pub pid: u32,
    pub wm_class: String,
    pub title: String,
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
        .map_err(|e| SysError::CommandFailed(format!("wmctrl calistirilamadi: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Pencere one getirilemedi".to_string()))
    }
}

pub fn close_window(id: &str) -> SysResult<()> {
    validate_x11_window_id(id)?;
    let status = Command::new("wmctrl")
        .args(["-ic", id])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("wmctrl calistirilamadi: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Pencere kapatilamadi".to_string()))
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
                "Desteklenmeyen pencere yerlestirme modu".to_string(),
            ));
        }
    };
    let status = Command::new("wmctrl")
        .args(["-ir", id, "-b", arg])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("wmctrl calistirilamadi: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Pencere yerlestirilemedi".to_string()))
    }
}
