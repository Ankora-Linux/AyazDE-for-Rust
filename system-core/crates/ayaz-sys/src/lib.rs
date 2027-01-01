pub mod ai;
pub mod apps;
pub mod audio;
pub mod config;
pub mod display;
pub mod ecosystem;
pub mod error;
pub mod files;
pub mod installer;
pub mod memory;
pub mod network;
pub mod power;
pub mod security;
pub mod storage;
pub mod store;
pub mod systemd;
pub mod telemetry;
pub mod terminal;
pub mod updater;
pub mod wm;

use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub enum SystemEvent {
    TelemetryUpdated,
    DrivesChanged,
    DisplayChanged,
    ConfigChanged,
    NotificationsChanged,
}

#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<SystemEvent>,
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(64)
    }
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(8));
        Self { sender }
    }

    pub fn publish(&self, event: SystemEvent) {
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<SystemEvent> {
        self.sender.subscribe()
    }
}
