# AyazDE for Rust

Ankora Linux'un masaüstü ortamı AyazDE'nin web katmanından (Tauri, WebKitGTK, HTML, CSS, JavaScript) ayrılıp saf Rust ile yeniden yazılmış sürümüdür.

## Mimari

Proje iki Cargo paketine ayrılmıştır:

- `crates/ayaz-core`: Önbellekli sistem telemetrisi (`/proc/stat`, `/proc/meminfo`, `/proc/uptime`, `/proc/self/status`, 30 sn aralıklı `df`), XDG `.desktop` tarama ve yedek uçbirim çözümleme, tıklanabilir dosya yolu parçaları ve `lsblk`/`udisksctl` USB yönetimi, `xrandr` çoklu monitör kontrolü, boşluk toleranslı `systemctl` ayrıştırıcısı ve atomik (`0600`) ayar kaydı.
- `crates/ayaz-shell`: `DESIGN.md` Koyu ve Açık Kıyı temaları, 25 monokrom SVG ikon (`1.8 px` çizgi), sol `56 px` veya alt `52 px` Kıyı rafı, klavye kısayolları, yıkıcı güç işlemi onayı, canlı dosya/servis filtreleri ve 920 px uyumlu düzen içeren `iced 0.13` (`tiny-skia` + `svg` + `fira-sans`) kabuğu.

## Güvenlik ve Doğrulama

- Dış komutlarda kabuk yorumlayıcı kullanılmaz; çağrılar doğrudan argüman dizisiyle yürütülür.
- `security.rs`, servis adlarını, blok aygıtlarını, ekran çıkışlarını, çözünürlükleri, göreli `-` başlayan yolları ve `.desktop` parametrelerindeki denetim baytlarını doğrular.
- Birim testleri `ayaz-core` ayrıştırıcılarını, WCAG AA kontrast oranlarını (`>= 4.5:1`), `Esc` öncelik zincirini, güç onayını, filtreleri ve SVG ikon sözleşmesini denetler.
- GitHub Actions CI akışı her değişiklikte `clippy -D warnings`, birim testleri, `ldd` sıfır WebKitGTK kontrolü, üç farklı görünümde canlı Xvfb ekran görüntüsü (`ayaz-shell-xvfb-screenshots`) ve `gitleaks` taraması çalıştırır.

## Derleme ve Çalıştırma (Debian 13 / Ubuntu 24.04)

```bash
sudo apt-get install -y libxkbcommon-dev libxkbcommon-x11-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libfontconfig1-dev libexpat1-dev
cargo test --workspace
cargo build --release --workspace
./target/release/ayaz-shell --smoke-test
./target/release/ayaz-shell
```

Önizleme ve test bayrakları: `--view launcher|files|monitor|settings`, `--theme dark|light`, `--shelf left|bottom`, `--quick-settings`, `--exit-after-ms <ms>`.

Donanım hızlandırmalı (`wgpu`) derleme için:

```bash
cargo build --release -p ayaz-shell --features gpu
```
