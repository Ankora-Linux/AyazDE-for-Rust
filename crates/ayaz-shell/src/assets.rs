use ayaz_core::WallpaperId;
use iced::widget::{image, svg};
use iced::{ContentFit, Length};
use std::path::PathBuf;

pub const SVG_APPS: &[u8] = include_bytes!("../assets/icons/linux/apps.svg");
pub const SVG_BRAVE: &[u8] = include_bytes!("../assets/icons/linux/brave.svg");
#[cfg(test)]
pub const SVG_BROWSER: &[u8] = include_bytes!("../assets/icons/linux/browser.svg");
pub const SVG_FILES: &[u8] = include_bytes!("../assets/icons/linux/files.svg");
pub const SVG_FOLDER: &[u8] = include_bytes!("../assets/icons/linux/folder.svg");
pub const SVG_GAMING_HUB: &[u8] = include_bytes!("../assets/icons/linux/gaming-hub.svg");
#[cfg(test)]
pub const SVG_INSTALLER: &[u8] = include_bytes!("../assets/icons/linux/installer.svg");
pub const SVG_NOTES: &[u8] = include_bytes!("../assets/icons/linux/notes.svg");
pub const SVG_PHONE_CONNECT: &[u8] = include_bytes!("../assets/icons/linux/phone-connect.svg");
#[cfg(test)]
pub const SVG_SCREENSHOT: &[u8] = include_bytes!("../assets/icons/linux/screenshot.svg");
pub const SVG_SETTINGS: &[u8] = include_bytes!("../assets/icons/linux/settings.svg");
pub const SVG_TASKMGR: &[u8] = include_bytes!("../assets/icons/linux/taskmgr.svg");
pub const SVG_TERMINAL: &[u8] = include_bytes!("../assets/icons/linux/terminal.svg");
pub const SVG_TRASH: &[u8] = include_bytes!("../assets/icons/linux/trash.svg");
pub const SVG_UPDATER: &[u8] = include_bytes!("../assets/icons/linux/updater.svg");
pub const SVG_WEBAPP_STORE: &[u8] = include_bytes!("../assets/icons/linux/webapp-store.svg");

#[cfg(test)]
pub const ALL_APP_SVGS: [(&str, &[u8]); 16] = [
    ("apps", SVG_APPS),
    ("brave", SVG_BRAVE),
    ("browser", SVG_BROWSER),
    ("files", SVG_FILES),
    ("folder", SVG_FOLDER),
    ("gaming-hub", SVG_GAMING_HUB),
    ("installer", SVG_INSTALLER),
    ("notes", SVG_NOTES),
    ("phone-connect", SVG_PHONE_CONNECT),
    ("screenshot", SVG_SCREENSHOT),
    ("settings", SVG_SETTINGS),
    ("taskmgr", SVG_TASKMGR),
    ("terminal", SVG_TERMINAL),
    ("trash", SVG_TRASH),
    ("updater", SVG_UPDATER),
    ("webapp-store", SVG_WEBAPP_STORE),
];

const LOGO_PNG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/logo.png"));
const STORE_PNG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ankora-store.png"));

const WP_ARDUVAZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper-arduvaz.jpg"));
const WP_ARDUVAZ_ACIK: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper-arduvaz-acik.jpg"));
const WP_BAKIR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper-bakir.jpg"));
const WP_BOSTAN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper-bostan.jpg"));
const WP_CIVATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper-civata.jpg"));
const WP_KOBALT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper-kobalt.jpg"));

pub fn app_svg<'a>(bytes: &'static [u8], size: f32) -> svg::Svg<'a> {
    svg(svg::Handle::from_memory(bytes))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .content_fit(ContentFit::Contain)
}

pub fn logo_handle() -> image::Handle {
    image::Handle::from_bytes(LOGO_PNG.to_vec())
}

pub fn store_icon_handle() -> image::Handle {
    image::Handle::from_bytes(STORE_PNG.to_vec())
}

pub fn logo_img<'a>(handle: &image::Handle, size: f32) -> image::Image<image::Handle> {
    image(handle.clone())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .content_fit(ContentFit::Contain)
}

pub fn store_img<'a>(handle: &image::Handle, size: f32) -> image::Image<image::Handle> {
    image(handle.clone())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .content_fit(ContentFit::Contain)
}

pub fn wallpaper_handle(id: WallpaperId) -> image::Handle {
    let sys_path = PathBuf::from("/usr/share/ankora/wallpapers").join(id.filename());
    if sys_path.is_file() {
        return image::Handle::from_path(sys_path);
    }
    let bytes: &'static [u8] = match id {
        WallpaperId::Arduvaz => WP_ARDUVAZ,
        WallpaperId::ArduvazAcik => WP_ARDUVAZ_ACIK,
        WallpaperId::Bakir => WP_BAKIR,
        WallpaperId::Bostan => WP_BOSTAN,
        WallpaperId::Civata => WP_CIVATA,
        WallpaperId::Kobalt => WP_KOBALT,
    };
    image::Handle::from_bytes(bytes.to_vec())
}
