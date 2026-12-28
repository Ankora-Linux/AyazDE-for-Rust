# AyazDE for Rust

Ankora Linux'un WebKitGTK, Tauri ve JavaScript olmadan saf Rust (`iced 0.13` + `tiny-skia`) ile yeniden yazılmış yerel masaüstü ortamı. Orijinal web tabanlı AyazDE'nin 6 arayüz yüzünü, 8 temasını, gerçek duvar kâğıtlarını, Papirus/Ankora ikonlarını, masaüstü widget'larını ve çoklu pencere kabuğunu birebir taşır.

## Öne Çıkanlar

- **6 yüz:** Kıyı (sol `56 px` / alt `52 px`), Arduvaz, Bakır, Bostan, Cıvata (Waybar) ve Klasik 4.7.
- **8 tema paketi:** Tüm temalarda `bg`, `panel`, `surface` ve düğme dolgularında WCAG AA (`>= 4.5:1`) kontrast testi geçer.
- **Gerçek görsel varlıklar:** 6 fotoğraf duvar kâğıdı, `logo.png`, `ankora-store.png`, 16 Papirus/Ankora SVG ikonu ve 58 monokrom `1.8 px` çizgi kabuk ikonu.
- **Masaüstü katmanları:** Sol sütun masaüstü simgeleri, sağ sütun 3 widget (Saat, Hava Durumu, Bellek), Dinamik Ada ve Kilit Ekranı.
- **Açılır paneller:** Başlat Menüsü (9 kategori), Hızlı Ayarlar (7 kutucuk + ses/parlaklık sürgüleri), Bildirim Merkezi, Takvim, Komut Merkezi, Pencere Değiştirici ve Snap Layouts.
- **Güvenlik:** `0 unsafe`, `0 sh -c`, izin listeli `systemd`/disk/ekran/klasör/paket doğrulayıcıları, kabuksuz güvenli uçbirim ve atomik ayar/dosya yazımı.

## Derleme ve Çalıştırma

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release --workspace
./target/release/ayaz-shell --smoke-test
./target/release/ayaz-shell --face 5 --theme kiyi-dark --shelf left
```

GPU hızlandırması için:

```bash
cargo build --release -p ayaz-shell --features gpu
```

## Önizleme CLI Bayrakları

- `--face <5|default|2|3|8|legacy>`
- `--theme <kiyi-dark|kiyi-light|arduvaz-dark|arduvaz-light|bakir|bostan|civata|classic-dark>`
- `--shelf <left|bottom>`
- `--open <files|settings|welcome|taskmgr|store|terminal|notepad|calc|ai>`
- `--settings-pane <appearance|display|panel|about|services|...>`
- `--overlay <start|quick-settings|notifications|calendar|command|ai-mini>`
- `--lock`, `--dynamic-island`, `--exit-after-ms <ms>`

## Kısayollar

- `Ctrl + Boşluk`: Başlat menüsü
- `Alt + Boşluk` veya `Ctrl + K`: Komut Merkezi
- `Alt + Tab`: Pencere Değiştirici
- `Ctrl + 1..4`: Çalışma alanları
- `Ctrl + Q`: Hızlı Ayarlar
- `Ctrl + T`: Koyu / açık tema
- `Ctrl + L`: Oturumu kilitle
- `Ctrl + R`: Sistem verilerini yenile
- `Alt + Yukarı`: Dosyalarda üst dizin
- `Esc`: Güç onayı, panel veya durum şeridini kapatır
