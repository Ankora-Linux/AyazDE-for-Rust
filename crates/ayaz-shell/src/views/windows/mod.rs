pub mod calc;
pub mod extras;
pub mod files;
pub mod notepad;
pub mod settings;
pub mod store;
pub mod taskmgr;
pub mod terminal;
pub mod welcome;

use crate::state::{AyazShell, Message, WindowId};
use crate::theme::AyazPalette;
use iced::Element;

pub fn render_window_body<'a>(
    state: &'a AyazShell,
    id: WindowId,
    palette: AyazPalette,
) -> Element<'a, Message> {
    match id {
        WindowId::Files => files::view(state, palette),
        WindowId::Settings => settings::view(state, palette),
        WindowId::Welcome => welcome::view(state, palette),
        WindowId::TaskMgr => taskmgr::view(state, palette),
        WindowId::Store => store::view(state, palette),
        WindowId::Terminal => terminal::view(state, palette),
        WindowId::Notepad => notepad::view(state, palette),
        WindowId::Calculator => calc::view(state, palette),
        WindowId::Ai => extras::ai_view(state, palette),
        WindowId::Updater => extras::updater_view(state, palette),
        WindowId::GamingHub => extras::gaming_hub_view(state, palette),
        WindowId::WebAppStore => extras::webapp_store_view(state, palette),
        WindowId::PhoneConnect => extras::phone_connect_view(state, palette),
        WindowId::Guide => extras::guide_view(state, palette),
    }
}
