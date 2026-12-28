# AyazDE for Rust (system-core)

WebKitGTK, Tauri ve JavaScript çalışma zamanı olmadan, tamamen saf Rust ve `iced 0.13.1` (`tiny-skia`) ile geliştirilen Ankora Linux masaüstü çekirdeği ve sistem katmanıdır.

## Bileşenler

- `crates/ayaz-sys`: `systemd`, `xrandr`, `wmctrl`, `lsblk`/`udisksctl`, XDG uygulama tarama, dosya yönetimi, Çöp Kutusu, bellek izleme (`malloc_trim`), ses/parlaklık, yerel Ollama denetimi ve girdi doğrulama modülleri.
- `crates/ayaz-native-shell`: `ayaz-de-native` masaüstü kabuğu. Koyu ve açık `DESIGN.md` temaları, sol 56 px veya alt 52 px raf düzeni ve 7 çalışma ekranı (`Uygulamalar`, `Dosyalar`, `Ayarlar`, `Sistem Izleyici`, `Magaza`, `Terminal`, `Tanilama`).
- `crates/ayaz-ctl-rs`: `ayaz-sys-ctl` komut satırı aracı (`telemetry`, `services`, `displays`, `storage`, `windows`, `apps`, `doctor`, `memory-trim`, `verify-session`).
- `os/`: Debian 13 + `systemd` + Openbox oturum dosyaları, kullanıcı servisi (`MemoryHigh=128M`, `MemoryMax=256M`), Calamares kurulum sonrası betiği ve WebKit bağımlılıksız `.deb` paketleme betiği.

## Derleme ve doğrulama

```bash
cd system-core
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D clippy::correctness -D clippy::suspicious -D warnings
cargo build --release --workspace
./target/release/ayaz-de-native --smoke-test
ICED_BACKEND=tiny-skia ./target/release/ayaz-de-native
./os/packaging/build-deb-native.sh
```
