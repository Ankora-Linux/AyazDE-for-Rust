use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{SysError, SysResult};
use crate::security::validate_block_device;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockDevice {
    pub name: String,
    pub dev_path: String,
    pub label: String,
    pub fstype: String,
    pub size: String,
    pub mountpoint: Option<String>,
    pub removable: bool,
    pub transport: String,
    pub drive_kind: String,
}

pub fn classify_drive_kind(
    name: &str,
    transport: &str,
    removable: bool,
    rotational: bool,
) -> String {
    if name.starts_with("sr") {
        return "optical".to_string();
    }
    if transport.eq_ignore_ascii_case("usb") || (removable && !name.starts_with("mmcblk")) {
        return "usb".to_string();
    }
    if name.starts_with("mmcblk") {
        return "sdcard".to_string();
    }
    if name.starts_with("nvme") {
        return "nvme".to_string();
    }
    if rotational {
        "hdd".to_string()
    } else {
        "ssd".to_string()
    }
}

pub fn parse_lsblk_json(raw: &str) -> SysResult<Vec<BlockDevice>> {
    let root: Value = serde_json::from_str(raw)
        .map_err(|e| SysError::CommandFailed(format!("lsblk JSON ayrıştırılamadı: {e}")))?;
    let mut devices = Vec::new();
    if let Some(arr) = root.get("blockdevices").and_then(Value::as_array) {
        for item in arr {
            collect_lsblk_node(item, &mut devices);
        }
    }
    Ok(devices)
}

fn collect_lsblk_node(node: &Value, out: &mut Vec<BlockDevice>) {
    let name = node
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if !name.is_empty() && !name.starts_with("loop") && !name.starts_with("zram") {
        let dev_path = format!("/dev/{name}");
        let label = node
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let fstype = node
            .get("fstype")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let size = node
            .get("size")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mountpoint = node
            .get("mountpoint")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);
        let removable = value_as_bool(node.get("rm"));
        let rotational = value_as_bool(node.get("rota"));
        let transport = node
            .get("tran")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let drive_kind = classify_drive_kind(&name, &transport, removable, rotational);
        if validate_block_device(&dev_path).is_ok() {
            out.push(BlockDevice {
                name,
                dev_path,
                label,
                fstype,
                size,
                mountpoint,
                removable,
                transport,
                drive_kind,
            });
        }
    }
    if let Some(children) = node.get("children").and_then(Value::as_array) {
        for child in children {
            collect_lsblk_node(child, out);
        }
    }
}

fn value_as_bool(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_u64().unwrap_or(0) != 0,
        Some(Value::String(s)) => matches!(s.as_str(), "1" | "true"),
        _ => false,
    }
}

pub fn list_storage_devices() -> Vec<BlockDevice> {
    let Ok(out) = Command::new("lsblk")
        .args(["-J", "-o", "NAME,LABEL,FSTYPE,SIZE,MOUNTPOINT,RM,ROTA,TRAN"])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_lsblk_json(&String::from_utf8_lossy(&out.stdout)).unwrap_or_default()
}

pub fn mount_device(dev_path: &str) -> SysResult<()> {
    validate_block_device(dev_path)?;
    run_udisksctl(&["mount", "-b", dev_path, "--no-user-interaction"])
}

pub fn unmount_device(dev_path: &str) -> SysResult<()> {
    validate_block_device(dev_path)?;
    run_udisksctl(&["unmount", "-b", dev_path, "--no-user-interaction"])
}

pub fn eject_device(dev_path: &str) -> SysResult<()> {
    validate_block_device(dev_path)?;
    let _ = run_udisksctl(&["unmount", "-b", dev_path, "--no-user-interaction"]);
    run_udisksctl(&["power-off", "-b", dev_path, "--no-user-interaction"])
}

fn run_udisksctl(args: &[&str]) -> SysResult<()> {
    let out = Command::new("udisksctl")
        .args(args)
        .output()
        .map_err(|e| SysError::CommandFailed(format!("udisksctl çalıştırılamadı: {e}")))?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(SysError::CommandFailed(if stderr.is_empty() {
            "udisksctl işlemi reddetti".to_string()
        } else {
            stderr
        }))
    }
}
