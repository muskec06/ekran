# Ekran ilerleme raporu — 2026-12-07 — Faz 0 faz sonu

## Özet
Faz 0 hedefi sağlandı: Windows'ta Claude Code MCP ile tabloyu ve onay kartını gerçek pencerede gösterdi, seçimleriniz bağlamıyla döndü; ekransız testler ve gate 3 OS'te yeşil.

## Tamamlanan adımlar (bu rapor dönemi)
| Adım | Commit | Bir cümle |
| --- | --- | --- |
| 05-mcp-server | b45645b | `ekran mcp`: show, screenshot, close araçları |
| 06a-inputs | 9f94aab | TextField, CheckBox, ChoicePicker, Slider, DateTimeInput; bağlama ve doğrulama |
| 06b-tabs-modal | 5fbc94b | Tabs ve Modal |
| 07-gate | bu commit | Örnekler, gate/ölçüm scriptleri, indirilebilir ikililer, sizin onayınız |

## Ölçümler
| Metrik | Değer | Önceki | Hedef |
| --- | --- | --- | --- |
| Test sayısı / durum (3 işletim sistemi) | 59 / yeşil; gate 12/12 | 32 | yeşil |
| Hazır örneklerden eksiksiz çizilen | 30/43 (kalan 13: Image) | 22/43 | hepsi |
| Desteklenen bileşen sayısı | 15 | 8 | 18 |
| Soğuk açılış (hangi makine) | pencere: ölçülmedi; ekransız PNG 48,6 ms (4 vCPU bulut, 5 ölçüm ortancası) | 52 ms | ölçülecek |
| İkili boyutu | 25,0 MB (strip 18,3 MB), Linux x86_64, release varsayılanları | 24,5 MB | küçültülecek |

## Gerçek pencere (sizin makineniz, Windows)
- CLI: `ekran.exe show examples/approve.json` → `"action":"approve"` ve doğru bağlam.
- MCP: table → `rerun_failed {"count":3}`, approve → `reject {"migration": ...}`.
- Pencerenin öne gelmesi, yazı netliği ve `first_frame_ms`: bildirilmedi → Faz 1'de tekrar sorulacak.

## Yeni kararlar
- D-015/016 MCP döngüsü ve ana thread; D-017 doğrulama/Enter; D-018 Modal tetikleyicisi.
- D-019: Faz 0 kapısı geçti (sizin Windows onayınızla).

## Riskler ve açık konular
- İkili 18–25 MB: "küçük binary" iddiası için fazla → Faz 1/01'de release profili ölçülerek küçültülecek.
- Kalın font yok (başlıklar kalın görünmüyor) → Faz 1/04'te bir font eklemek ölçülecek.
- `a2ui-runtime` upstream'in gerisinde (uyum katmanı) → crate güncellenince kaldırılacak.
- macOS ve Linux'ta gerçek pencere denenmedi → sizde bu sistemler varsa Faz 1 kapısında.

## Sıradaki (Faz 1 — "Useful", 9 adım, önerilen)
- 01 release profili, 02 Image, 03 canlı güncelleme, 04–05 geliştirici kataloğu, 06 Express, 07 terminal yedeği, 08 sürüm + kurulum, 09 kapı.
- Kullanıcıdan beklenen: **devam / yön değiştir / dur** kararı.
