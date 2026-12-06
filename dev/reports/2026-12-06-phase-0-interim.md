# Ekran ilerleme raporu — 2026-12-06 — Faz 0 ara

## Özet
Faz 0'ın 7 adımından 4'ü bitti: A2UI dosyası pencerede (ya da ekransız PNG olarak) gösteriliyor, tıklanan buton JSON olarak dönüyor.
En önemli bulgu: GPU'suz CPU çizimi üç işletim sisteminde aynı pikselleri veriyor; snapshot testleri bu yüzden güvenilir.

## Tamamlanan adımlar (bu rapor dönemi)
| Adım | Commit | Bir cümle |
| --- | --- | --- |
| 01-skeleton | 3a54c12 | Workspace, setup/check scriptleri, A2UI vendor, 3 OS CI |
| 02-runtime-spike | 0b0989c | Hazır `a2ui-runtime` crate'i benimsendi; 43/43 örnek yükleniyor |
| 03-render-basic | d9ccca6 | 8 bileşen egui ile çiziliyor; CPU rasterizer ile headless snapshot |
| 04-window-and-cli | 4e364df | `ekran show`: pencere, `--screenshot`, JSON sonuç ve çıkış kodları |

## Ölçümler
| Metrik | Değer | Önceki | Hedef |
| --- | --- | --- | --- |
| Test sayısı / durum (3 işletim sistemi) | 32 / yeşil | — | yeşil |
| Hazır örneklerden eksiksiz çizilen | 22/43 | — | hepsi |
| Desteklenen bileşen sayısı | 8 | — | 18 |
| Soğuk açılış (hangi makine) | ölçülmedi (pencere); `--screenshot` 52 ms, 4 vCPU bulut, tek ölçüm | — | ölçülecek |
| İkili boyutu | 24,5 MB (strip: 17,9 MB), release varsayılanları, Linux x86_64 | — | ölçülecek |

## Yeni kararlar
- D-009: Protokol durumu `a2ui-runtime` 0.4.0'dan; upstream `@checks` vb. için küçük uyum katmanı.
- D-010: Headless çizim kendi CPU rasterizer'ımızla (GPU yok, her OS'te aynı PNG).
- D-011: egui 0.38 sabit; ikonlar paketli emoji fontundan (59 ikonun hepsi).
- D-012: dev profilinde optimizasyon (testler 117 s → 10 s).
- D-013: Pencere eframe + OpenGL (glow); argümanlar std ile, clap yok.
- D-014: CLI JSON sözleşmesi ve çıkış kodları 0/1/2/3.

## Riskler ve açık konular
- İkili 18–25 MB, "küçük binary" hedefi için büyük → release profili (LTO, strip, opt-level) ayrı ölçümle denenmeli; Faz 1'de karar.
- Gerçek pencere hiç denenmedi (bulutta ekran yok) → 07-gate'te kullanıcı kendi makinesinde deneyecek.
- `a2ui-runtime` upstream'in gerisinde → crate güncellenince uyum katmanı kaldırılacak.
- CI'deki clippy yereldekinden yeni; bir kez main'i kırdı → Rust sürümünü sabitlemek düşünülmeli.

## Sıradaki
- 05-mcp-server (aynı `show` MCP aracı olarak), 06-inputs (TextField, CheckBox…), 07-gate (Faz 0 kapısı).
- Kullanıcıdan beklenen: şimdilik yok (07-gate'te bir komut).
