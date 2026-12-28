# DESIGN.md: AyazDE for Rust tasarım yönü

> Design Read: sistem arayüzü, düzenli masaüstü kullanıcıları için; sakin ama canlı Kıyı görsel dili. Dial: **ENERGY 2 / RHYTHM 2 / MOTION 1**.

AyazDE, Ankora Linux'un yerel Rust masaüstü ortamıdır. Gösteriş yerine gün boyu okunabilirlik, klavye erişilebilirliği ve düşük kaynak tüketimi hedeflenir.

## Palet (WCAG AA doğrulamalı, >= 4.5:1)

Tek vurgu rengi: `#2563eb` (hover `#1d4ed8`). Her metin ve durum rengi üç yüzeyde de (`bg`, `panel`, `surface`) en az `4.5:1` kontrast sağlar ve birim testlerle denetlenir.

| Rol | Koyu (Kıyı) | Açık (Kıyı) |
| :--- | :--- | :--- |
| Zemin (`bg`) | `#13141b` | `#ffffff` |
| Panel (`panel`) | `#1b1c26` | `#f8fafc` |
| Yüzey (`surface`) | `#242533` | `#f1f5f9` |
| Yüzey hover | `#2d2f40` | `#e2e8f0` |
| Metin (birincil / ikincil / soluk) | `#f5f6fa` / `#a3a6be` / `#9597b6` | `#0f172a` / `#475569` / `#5a687d` |
| Başarı / Uyarı / Hata | `#4ade80` / `#f59e0b` / `#f87171` | `#166534` / `#9a3412` / `#b91c1c` |
| Yıkıcı onay dolgusu | `#dc2626` | `#b91c1c` |

## Yerleşim ve İmza Ayrıntı

- 4 px boşluk ızgarası (`4, 8, 12, 16, 20, 24`).
- İç içe köşe yarıçapları: rozet ve tuş başlığı `6 px`, düğme ve satır `8 px`, giriş ve raf düğmesi `10 px`, kart `12 px`.
- Kıyı rafı: sol dikey modda `56 px`, alt yatay modda `52 px`.
- İmza ayrıntı: etkin sekmenin yanında `3 px` mavi vurgu çubuğu.
- 920 px altında tek sütunlu sıkışık düzene geçer.
- Parlama (glow), çok renkli degrade ve renkli emoji yok.

## İkonlar ve Tipografi

- 25 adet monokrom SVG ikon (`viewBox="0 0 24 24"`, `stroke-width="1.8"`, `currentColor`).
- Arayüz metinleri `Fira Sans`, sayısal veriler, dosya yolları ve servis adları monospace.

## Klavye Kısayolları

- `Ctrl+1..4`: Başlatıcı, Dosyalar, Sistem ve Bellek, Ayarlar
- `Ctrl+K`: Başlatıcı aramasına odaklan (`Enter` ilk eşleşmeyi açar)
- `Ctrl+Q`: Hızlı Ayarlar çekmecesi
- `Ctrl+T`: Koyu / açık tema değişimi
- `Ctrl+R`: Sistem ve ekran verilerini yenile
- `Alt+Yukarı`: Dosyalarda üst dizine çık
- `Esc`: Önce güç onayını, sonra Hızlı Ayarları, bildirim şeridini veya etkin filtreyi kapatır
