# AyazDE for Rust

Ankora Linux'un masaüstü ortamı AyazDE'nin web katmanından (Tauri, WebKitGTK, HTML, CSS, JavaScript) tamamen ayrılıp saf Rust ile yeniden yazılmış sürümüdür.

## Neden Saf Rust?

Web tabanlı masaüstü kabukları boşta bile 180-250 MB bellek tüketir. `AyazDE-for-Rust`, arayüzü `iced 0.13` (`tiny-skia` yazılım çizici + isteğe bağlı `gpu` özelliğiyle `wgpu`) üstünde doğrudan derleyip çalıştırır; WebKitGTK veya tarayıcı motoru taşımaz.

## Mimari

Proje iki bağımsız Cargo paketine bölünmüştür:

- `crates/ayaz-core`: Sistem telemetrisi (`/proc/stat`, `/proc/meminfo`, `/proc/uptime`, `df`), XDG `.desktop` uygulama tarama ve güvenli başlatma, dosya yöneticisi ile `lsblk`/`udisksctl` USB yönetimi, `xrandr` çoklu monitör yönetimi, `systemctl`/`loginctl` entegrasyonu ve kalıcı kullanıcı ayarları.
- `crates/ayaz-shell`: `DESIGN.md` paletiyle (Koyu ve Açık Kıyı teması, tek vurgu `#2563eb`, 4 px ızgara) yazılmış yerel masaüstü kabuğu. Sol dikey raf (64 px) ile alt yatay görev çubuğu (56 px) arasında canlı geçiş, Başlatıcı, Dosyalar, Sistem/RAM İzleyici, Ayarlar ve Hızlı Ayarlar çekmecesi içerir.

## Güvenlik İlkeleri

- Dış komutlarda `sh -c` kullanılmaz; her çağrı `std::process::Command::new` ile doğrudan parametre dizisi üzerinden yürütülür.
- `security.rs` içinde systemd servis adları, blok aygıt adları (`/dev/sd*`, `nvme*`, `mmcblk*`), ekran çıkışları, çözünürlükler ve `.desktop` yürütme alanları sıkı izin listesiyle doğrulanır.

## Derleme ve Çalıştırma (Debian 13 / Ubuntu 24.04)

```bash
sudo apt-get install -y libxkbcommon-dev libxkbcommon-x11-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libfontconfig1-dev
cargo test --workspace
cargo build --release --workspace
./target/release/ayaz-shell --smoke-test
./target/release/ayaz-shell
```

Donanım hızlandırmalı (`wgpu`) derleme için:

```bash
cargo build --release -p ayaz-shell --features gpu
```
