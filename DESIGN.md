# DESIGN.md: AyazDE for Rust tasarım yönü

> Design Read: masaüstü işletim sistemi kabuğu, günlük Ankora Linux kullanıcıları için; orijinal web tabanlı AyazDE ile birebir aynı 6 yüz, 8 tema, fotoğraf duvar kâğıdı ve simge dili. Dial: **ENERGY 2 / RHYTHM 2 / MOTION 1**.

AyazDE for Rust, WebKitGTK, Tauri ve JavaScript olmadan saf Rust (`iced 0.13` + `tiny-skia`) ile çalışan masaüstü ortamıdır.

## 6 Arayüz Yüzü (Faces)

1. **Kıyı (`5`, varsayılan):** Sol `56 px` dikey raf veya alt `52 px` yatay çubuk. Üstte dairesel Ankora Başlat düğmesi, ortada gerçek ikonlu uygulamalar ve `3 px` aktif göstergesi, altta ChromeOS durum yığını (medya, bildirim `16/16/6/6`, takvim günü, iki satırlı saat ve Wi-Fi/pil `8/8/20/20`).
2. **Arduvaz (`default`):** Alt ortada yüzen `999 px` hap ve sağ altta yüzen durum kapsülü.
3. **Bakır (`2`):** Sıcak grafit yüzeyler, `12 px` köşeli alt ikili yüzen kapsül ve mat bakır vurgu.
4. **Bostan (`3`):** Üstte `32 px` menü çubuğu (etkin pencere, `Uygulamalar`, `Dosyalar`, `Ayarlar`, ortalanmış tarih/saat) ve altta ortalanmış yüzen dock.
5. **Cıvata (`8`):** Üstte `34 px` 3 modüllü teknik Waybar şeridi (`1..4` çalışma alanı düğmeleri, pencere sekmeleri, ortalanmış saat) ve `1.5 px` keskin siyah kenarlık.
6. **Klasik 4.7 (`legacy`):** Tam genişlik `44 px` alt görev çubuğu.

## 8 Tema Paketi (WCAG AA >= 4.5:1)

- `Kıyı Koyu` (`#12141a` / `#2563eb`) ve `Kıyı Açık` (`#f2f5f9` / `#2563eb`)
- `Arduvaz Koyu` (`#1c1c1e` / `#0369a1`) ve `Arduvaz Açık` (`#eae7df` / `#b4411b`)
- `Bakır` (`#201f1e` / `#a94b14`)
- `Bostan` (`#eef1e2` / `#2f6126`)
- `Cıvata` (`#f6f5ef` / `#1d4ed8`)
- `Klasik 4.7` (`#13141b` / `#2563eb`)

Her tema paketi `bg`, `panel` ve `surface` yüzeyleri ile düğme dolguları üzerinde `>= 4.5:1` kontrast oranını birim testlerle doğrular.

## Görsel Varlıklar ve İkonlar

- 6 orijinal fotoğraf duvar kâğıdı (`wallpaper-arduvaz.jpg`, `wallpaper-arduvaz-acik.jpg`, `wallpaper-bakir.jpg`, `wallpaper-bostan.jpg`, `wallpaper-civata.jpg`, `wallpaper-kobalt.jpg`), `build.rs` ile gömülü veya `/usr/share/ankora/wallpapers/` üzerinden okunur.
- 16 orijinal Papirus/Ankora Linux SVG ikonu + `logo.png` ve `ankora-store.png`.
- 58 monokrom `1.8 px` çizgi kalınlığında kabuk SVG ikonu (`viewBox="0 0 24 24"`, sıfır emoji).
- Tipografi: `Fira Sans` arayüz metinleri, monospace ise sayısal telemetri, saat, yol, servis ve uçbirim çıktıları.

## Kabuk Katmanları ve Pencereler

- Masaüstü simgeleri (sol sütun) ve 3 masaüstü widget'ı (Saat, Hava Durumu, Bellek; sağ sütun `236 px`).
- Çoklu pencere yöneticisi (`Normal`, `LeftHalf`, `RightHalf`, `Maximized`, küçültme, 4 çalışma alanı).
- Açılır paneller: Başlat Menüsü (9 kategori, 2 sütunlu kartlar, 4 hızlı araç, profil + güç onayı), Hızlı Ayarlar (7 kutucuk, ses/parlaklık sürgüleri), Bildirim Merkezi, Takvim (gerçek `chrono` ay ızgarası), Komut Merkezi, Pencere Değiştirici, AI Mini Balon, Snap Layouts, Sağ Tık Menüsü ve Kilit Ekranı.
- Dahili pencereler: Dosyalar, Sistem Ayarları (16 sekme), Ankora Karşılayıcı (5 adım), Görev Yöneticisi, Yazılım Mağazası, Güvenli Uçbirim, Not Defteri, Hesap Makinesi, Ankora AI, Güncelleyici, Oyun Merkezi, Web Mağazası, Telefon Bağlantısı ve Sistem Rehberi.
