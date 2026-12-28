pub mod apps;
pub mod config;
pub mod display;
pub mod files;
pub mod hardware;
pub mod security;
pub mod system;
pub mod telemetry;

pub use apps::{AppEntry, AppLauncher};
pub use config::{
    clamp_ram_budget, AyazConfig, FaceId, KeyboardLayout, ShelfEdge, ThemeMode, ThemePreset,
    WallpaperId,
};
pub use display::{DisplayManager, MonitorInfo};
pub use files::{DriveInfo, FileEntry, FileManager, UserPlace};
pub use hardware::{
    AudioController, BatteryStatus, BluetoothStatus, BrightnessController, NetworkStatus,
    OllamaStatus, PackageStore, SafeTerminal, StoreCatalogItem,
};
pub use system::{PowerAction, ServiceInfo, SystemController};
pub use telemetry::{MemoryStats, ProcessInfo, SystemTelemetry, TelemetryCollector};
