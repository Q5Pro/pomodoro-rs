# 🍅 pomodoro-rs

Terminalde çalışan basit bir Pomodoro odaklanma zamanlayıcısı, Rust ile
yazılmış. Odaklanma/kısa mola/uzun mola döngüsünü otomatik yönetir,
canlı ilerleme çubuğu ve geri sayım gösterir.

## Özellikler

- ⏱️ Canlı geri sayım ve görsel ilerleme çubuğu
- 🔄 Odaklanma → Kısa Mola → ... → (her 4 oturumda) Uzun Mola döngüsünü
  otomatik yönetme
- 🔔 Her oturum bitince terminal zil sesi (isteğe bağlı kapatılabilir)
- 🎯 Belirli sayıda oturumdan sonra otomatik durma
- ⚙️ Tüm süreler özelleştirilebilir
- 🪶 Sıfır harici bağımlılık — sadece Rust standart kütüphanesi

## Kurulum

```bash
cargo build --release
# Derlenen ikili dosya: target/release/pomodoro-rs
```

## Kullanım

```bash
# Varsayılan: 25dk odaklanma, 5dk kısa mola, 15dk uzun mola, sınırsız döngü
pomodoro-rs

# Özel süreler
pomodoro-rs --focus 50 --short-break 10 --long-break 20

# 4 odaklanma oturumu sonra otomatik dur
pomodoro-rs --sessions 4

# Sessiz mod (terminal zil sesi olmadan)
pomodoro-rs --no-sound
```

| Parametre | Açıklama | Varsayılan |
|---|---|---|
| `--focus <dk>` | Odaklanma süresi (dakika) | 25 |
| `--short-break <dk>` | Kısa mola süresi | 5 |
| `--long-break <dk>` | Uzun mola süresi | 15 |
| `--sessions <N>` | Bu kadar oturumdan sonra dur | sınırsız |
| `--no-sound` | Terminal zil sesini kapat | açık |

## Örnek çıktı

```
🍅 Pomodoro Zamanlayıcı
Odaklanma: 25dk | Kısa mola: 5dk | Uzun mola: 15dk (4 oturumda bir)

🍅 ODAKLANMA
Süre: 25 dakika — Durdurmak için Ctrl+C

[███████████████░░░░░░░░░░░░░░]  12:34  kaldı: 12:34
```

İlerleme çubuğu ve geri sayım her saniye aynı satırda güncellenir
(terminal kaydırma yapmaz).

## Pomodoro tekniği nedir?

25 dakikalık odaklanma blokları ile kısa molaları birleştiren bir zaman
yönetimi yöntemidir: 4 odaklanma döngüsünden sonra daha uzun bir mola
verilir. Bu döngü, zihinsel yorgunluğu azaltırken üretkenliği korumaya
yardımcı olur.

## Lisans

MIT


---

> Made in [discord.gg/codeshare](https://discord.gg/codeshare) · [astra-dev.com.tr](https://astra-dev.com.tr)
