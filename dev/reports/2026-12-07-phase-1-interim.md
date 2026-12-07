# Ekran ilerleme raporu — 2026-12-07 — Faz 1 ara

## Özet
Faz 1'in ilk dört adımı bitti: pencere testleri Linux'ta Xvfb ile yapılıyor, binary 25 → 15.7 MB,
temel katalogdaki 18 bileşenin hepsi çiziliyor, ajan açık pencereyi canlı güncelleyebiliyor.
Bulgu: pencere ana thread'de kalırken MCP isteklerini okuyucu thread'in karşılaması sorunsuz.

## Tamamlanan adımlar (bu rapor dönemi)
| Adım | Commit | Bir cümle |
| --- | --- | --- |
| 00-xvfb-window-tests | e573195 | Gerçek pencere testleri Xvfb altında, CI'da ayrı iş |
| 01-release-profile | fb59022 | strip + fat LTO + cgu 1; Rust 1.97.0 sabitlendi |
| 02-image | f597e2b | Image/Video/AudioPlayer, kapalı varsayılanlı dosya politikası |
| 03-live-updates | (bu push) | MCP open/update/wait, CLI `--follow`, ilerleme paneli örneği |

## Ölçümler
| Metrik | Değer | Önceki | Hedef |
| --- | --- | --- | --- |
| Test sayısı / durum (3 işletim sistemi) | 77 yeşil (yerel); CI bu push'ta | 59 | yeşil |
| Hazır örneklerden eksiksiz çizilen | 43/43 | 30/43 | hepsi |
| Desteklenen bileşen sayısı | 18/18 | 15 | 18 |
| İlk kare (Xvfb, yazılımsal GL, 4 CPU) | 77.8–135.1 ms (çalıştırmalar arası oynuyor) | 89.1 ms | ölçülecek |
| Gerçek masaüstünde ilk kare | ölçülmedi | — | ölçülecek |
| İkili boyutu (Linux, release) | 15.71 MB | 25.0 MB | ölçülecek |
| Pencere testleri (Xvfb) | 13/13 | 7/7 | hepsi |

## Yeni kararlar
- D-020: Faz 1'e devam (kullanıcı kararı).
- D-021: Linux gerçek pencere testleri Xvfb + xdotool ile, oturumda ve CI'da.
- D-022: Release profili; panic=abort ve opt-level s/z reddedildi (hata yakalama / %24+ yavaşlama).
- D-023: Görseller: data: URI her zaman, dosya yalnız `--allow-dir` içinden, ağ asla.
- D-024: Canlı pencere: tek pencere, tıklamalar `wait` için sıraya girer, stdin kapanınca pencere kapanır.

## Riskler ve açık konular
- macOS/Windows'ta canlı pencere elle denenmedi → Faz 1 sonunda sizden tek komutluk deneme.
- `jsonschema` (~3 MiB) a2ui-runtime'dan geliyor → boyut gerekirse upstream'e özellik bayrağı önerisi.
- Video/ses oynatma yok (yalnız kutu) → Faz 2'de ihtiyaç olursa.

## Sıradaki
- 04/05-dev-catalog (geliştirici bileşenleri), 06-express, 07-terminal-fallback
- Kullanıcıdan beklenen: yok
