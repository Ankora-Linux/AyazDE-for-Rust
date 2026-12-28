# DESIGN.md: AyazDE for Rust tasarım yönü

AyazDE, Ankora Linux'un yerel Rust masaüstü ortamıdır. Gösteriş yerine gün boyu okunabilirlik ve düşük kaynak tüketimi hedeflenir.

## Palet

Tek vurgu rengi: `#2563eb`.

| Rol | Koyu | Açık |
| :--- | :--- | :--- |
| Zemin | `#13141b` | `#ffffff` |
| Panel | `#1b1c26` | `#f8fafc` |
| Yüzey | `#242533` | `#f1f5f9` |
| Metin | `#f5f6fa` / `#a3a6be` / `#9597b6` | `#0f172a` / `#475569` / `#5a687d` |

## İlkeler

- 4 px boşluk ızgarası (`4, 8, 12, 16, 20`).
- Parlama (glow) ve renkli emoji yok.
- Her düğme gerçek bir sistem eylemine bağlıdır.
- Sol dikey Kıyı rafı ve alt yatay görev çubuğu arasında tek tıkla geçiş.
