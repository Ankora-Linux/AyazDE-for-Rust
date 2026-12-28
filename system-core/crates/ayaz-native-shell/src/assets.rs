use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ayaz_sys::config::{FaceId, ThemeMode};
use iced::widget::{image, svg};
use iced::{ContentFit, Length};

pub const SVG_LOGO: &[u8] = include_bytes!("../assets/icons/ankora-logo.svg");
pub const SVG_STORE: &[u8] = include_bytes!("../assets/icons/ankora-store.svg");

pub const SVG_BRAVE: &[u8] = include_bytes!("../assets/icons/linux/brave.svg");
pub const SVG_FILES: &[u8] = include_bytes!("../assets/icons/linux/files.svg");
pub const SVG_FOLDER: &[u8] = include_bytes!("../assets/icons/linux/folder.svg");
pub const SVG_GAMING: &[u8] = include_bytes!("../assets/icons/linux/gaming-hub.svg");
pub const SVG_INSTALLER: &[u8] = include_bytes!("../assets/icons/linux/installer.svg");
pub const SVG_NOTES: &[u8] = include_bytes!("../assets/icons/linux/notes.svg");
pub const SVG_PHONE: &[u8] = include_bytes!("../assets/icons/linux/phone-connect.svg");
pub const SVG_SCREENSHOT: &[u8] = include_bytes!("../assets/icons/linux/screenshot.svg");
pub const SVG_SETTINGS: &[u8] = include_bytes!("../assets/icons/linux/settings.svg");
pub const SVG_TASKMGR: &[u8] = include_bytes!("../assets/icons/linux/taskmgr.svg");
pub const SVG_TERMINAL: &[u8] = include_bytes!("../assets/icons/linux/terminal.svg");
pub const SVG_TRASH: &[u8] = include_bytes!("../assets/icons/linux/trash.svg");
pub const SVG_UPDATER: &[u8] = include_bytes!("../assets/icons/linux/updater.svg");
pub const SVG_WEBAPP: &[u8] = include_bytes!("../assets/icons/linux/webapp-store.svg");

pub const WP_ARDUVAZ_DARK: &[u8] = include_bytes!("../assets/wallpapers/wallpaper-arduvaz.svg");
pub const WP_ARDUVAZ_LIGHT: &[u8] =
    include_bytes!("../assets/wallpapers/wallpaper-arduvaz-acik.svg");
pub const WP_BAKIR: &[u8] = include_bytes!("../assets/wallpapers/wallpaper-bakir.svg");
pub const WP_BOSTAN: &[u8] = include_bytes!("../assets/wallpapers/wallpaper-bostan.svg");
pub const WP_CIVATA: &[u8] = include_bytes!("../assets/wallpapers/wallpaper-civata.svg");
pub const WP_LEGACY: &[u8] = include_bytes!("../assets/wallpapers/wallpaper-legacy.svg");

#[derive(Debug, Default)]
pub struct AssetStore {
    search_dirs: Vec<PathBuf>,
    wallpapers: HashMap<String, image::Handle>,
    logo_png: Option<image::Handle>,
    store_png: Option<image::Handle>,
}

impl AssetStore {
    pub fn new(custom_dir: Option<&Path>) -> Self {
        let mut search_dirs = Vec::new();
        if let Some(dir) = custom_dir {
            search_dirs.push(dir.to_path_buf());
        }
        search_dirs.push(PathBuf::from("assets"));
        search_dirs.push(PathBuf::from("assets/runtime"));
        search_dirs.push(PathBuf::from("/usr/share/ayaz-rust/assets"));
        search_dirs.push(PathBuf::from("/usr/share/ankora/assets"));
        if let Some(data_dir) = dirs::data_dir() {
            search_dirs.push(data_dir.join("ayaz-de").join("assets"));
        }

        let mut store = Self {
            search_dirs,
            wallpapers: HashMap::new(),
            logo_png: None,
            store_png: None,
        };
        store.logo_png = store
            .find_file(&["logo.png", "icons/logo.png"])
            .map(image::Handle::from_path);
        store.store_png = store
            .find_file(&["ankora-store.png", "icons/linux/ankora-store.png"])
            .map(image::Handle::from_path);
        store
    }

    pub fn ensure_wallpaper(&mut self, file_name: &str) {
        if file_name.is_empty() || self.wallpapers.contains_key(file_name) {
            return;
        }
        let rel_sub = format!("wallpapers/{file_name}");
        if let Some(path) = self.find_file(&[&rel_sub, file_name]) {
            self.wallpapers
                .insert(file_name.to_string(), image::Handle::from_path(path));
        }
    }

    pub fn wallpaper_handle(&self, file_name: &str) -> Option<&image::Handle> {
        self.wallpapers.get(file_name)
    }

    pub fn logo_handle(&self) -> Option<&image::Handle> {
        self.logo_png.as_ref()
    }

    pub fn store_handle(&self) -> Option<&image::Handle> {
        self.store_png.as_ref()
    }

    fn find_file(&self, candidates: &[&str]) -> Option<PathBuf> {
        for base in &self.search_dirs {
            for rel in candidates {
                let p = base.join(rel);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }
}

pub fn wallpaper_svg_for(face: FaceId, theme: ThemeMode) -> &'static [u8] {
    match (face, theme) {
        (FaceId::Arduvaz, ThemeMode::Dark) => WP_ARDUVAZ_DARK,
        (FaceId::Arduvaz, ThemeMode::Light) => WP_ARDUVAZ_LIGHT,
        (FaceId::Bakir, _) => WP_BAKIR,
        (FaceId::Bostan, _) => WP_BOSTAN,
        (FaceId::Civata, _) => WP_CIVATA,
        (FaceId::Legacy, _) => WP_LEGACY,
    }
}

pub fn logo_widget<'a>(assets: &AssetStore, size: f32) -> iced::Element<'a, crate::state::Message> {
    if let Some(handle) = assets.logo_handle() {
        image(handle.clone())
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .content_fit(ContentFit::Contain)
            .into()
    } else {
        svg_raw(SVG_LOGO, size)
    }
}

pub fn store_icon_widget<'a>(
    assets: &AssetStore,
    size: f32,
) -> iced::Element<'a, crate::state::Message> {
    if let Some(handle) = assets.store_handle() {
        image(handle.clone())
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .content_fit(ContentFit::Contain)
            .into()
    } else {
        svg_raw(SVG_STORE, size)
    }
}

pub fn svg_raw<'a>(bytes: &'static [u8], size: f32) -> iced::Element<'a, crate::state::Message> {
    svg(svg::Handle::from_memory(bytes))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .content_fit(ContentFit::Contain)
        .into()
}
