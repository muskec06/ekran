# Ekran ilerleme raporu — 2026-12-08 — Faz 2 ara

## Özet
Faz 2'nin ilk dört adımı ve macOS pencere testleri bitti. En önemli bulgu: README'deki her
sayının bir ölçüm dosyası var ve komutları otomatik denetleniyor.

## Tamamlanan adımlar (bu rapor dönemi)
| Adım | Commit | Bir cümle |
| --- | --- | --- |
| 00-macos-window-ci | 06d243a | macOS makinesinde gerçek pencere testleri 13/13 |
| 01-agent-guidance | eba1d54 | Ajanın takıldığı 4 nokta için kurallar ve hata ipuçları |
| 02-measure | 3a8f901 | Yayınlanan sürüm 4 makinede ölçüldü |
| 03-readme | 3c455da | README ve dokümanlar baştan; komutları çalıştıran kontrol |
| 04-recording | bu push | Linux'ta gerçek pencereyle 7.6 sn'lik kayıt (GIF 79 KB) |

## Ölçümler
| Metrik | Değer | Önceki | Hedef |
| --- | --- | --- | --- |
| Test sayısı / durum (3 işletim sistemi) | 105 yeşil; CI 3 OS + Xvfb + macOS pencere | 100 | yeşil |
| Pencere testleri | Linux 13/13, macOS 13/13 | Linux 13/13 | hepsi |
| İkili / arşiv (4 makine) | 12.1–16.5 MB / 5.7–7.3 MB | 16.45 MB (Linux) | ölçülecek |
| PNG çizimi (süreç başı-son) | 55–112 ms | 41 ms (yerel) | ölçülecek |
| İlk pencere karesi | Xvfb 86–97 ms, macOS VM 406 ms, Windows ölçülmedi | 78–135 ms | ölçülecek |
| MCP açıklama maliyeti | +1166 karakter / oturum (token ölçülmedi) | — | düşük |
| README komut kontrolü | 5 çalışır, 17 atlanır, 0 hata | — | 0 hata |

## Yeni kararlar
- D-029: Faz 2'ye devam; macOS gerçek pencere CI'da.
- D-030: Ajan kuralları sunucu talimatında; bilinen hatalara ipucu, `${/x}` için uyarı.
- D-031: binaries.yml kaldırıldı; README [SCREEN] kontrolü temiz CI kurulumlarıyla karşılandı.
- D-032: README kaydı Linux'ta betikle; sahnede ajan değil kabuk betiği var, alt yazı bunu söylüyor.

## Riskler ve açık konular
- Kayıtta Claude Code yok → LAUNCH "ajan sorar" maddesi için ileride gerçek bir ajan kaydı gerekebilir.
- Windows gerçek masaüstü açılış süresi ölçülmedi; CI Windows'ta pencere kare bildirmiyor.
- GIF ve görüntüler kullanıcı tarafından görülmeli (resim bütçesi nedeniyle bakmadım).

## Sıradaki
- 05 karşılaştırma, 06 lisans/topluluk (isim kontrolü size sorulacak), 07 v0.1.0, 08 kapı.
- Kullanıcıdan beklenen: demo GIF'e bir göz atmak.
