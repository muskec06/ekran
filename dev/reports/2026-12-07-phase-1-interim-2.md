# Ekran ilerleme raporu — 2026-12-07 — Faz 1 ara (2)

## Özet
Faz 1'in 7 adımı bitti; geriye sürüm (08) ve kapı (09) kaldı. Bu dönemde geliştirici kataloğu
(7 bileşen), A2UI Express ve terminal yedeği eklendi. En önemli bulgu: Express, sıkıştırılmış
JSON'dan %36–50 kısa ve çizimi piksel piksel aynı.

## Tamamlanan adımlar (bu rapor dönemi)
| Adım | Commit | Bir cümle |
| --- | --- | --- |
| 04-dev-catalog-a | a234dcc | Table, Code, Progress ve kalın yazı tipi |
| 05-dev-catalog-b | 3f9e868 | Diff, Log, Tree, Chart (çizim kütüphanesi olmadan) |
| 06-express | 7b1da0e | A2UI Express girdisi, `express` özelliği arkasında |
| 07-terminal-fallback | bu push | Ekran yoksa terminalde sorup aynı JSON'u döndürür |

## Ölçümler
| Metrik | Değer | Önceki | Hedef |
| --- | --- | --- | --- |
| Test sayısı / durum (3 işletim sistemi) | 100 yeşil (yerel); CI bu push'ta | 77 | yeşil |
| Hazır örneklerden eksiksiz çizilen | 43/43 | 43/43 | hepsi |
| Desteklenen bileşen sayısı | 18 temel + 7 geliştirici | 18 | 18 |
| İlk kare (Xvfb) | bu dönem ölçülmedi | 77.8–135.1 ms | ölçülecek |
| İkili boyutu (Linux, release) | 16.45 MB (express ile ölçülen 16.83 MB) | 15.71 MB | ölçülecek |
| Pencere testleri (Xvfb) / terminal (pty) | 13/13 / 9/9 | 13/13 / — | hepsi |
| Express kısalığı (karakter, 4 örnek) | toplam −%45 | — | — |

## Yeni kararlar
- D-025: Geliştirici kataloğu temel katalogdan türetilir; kalın yazı tipi Liberation Sans Bold (OFL).
- D-026: Express `a2ui-express =0.4.2` ile, varsayılan kapalı özellik.
- D-027: Terminal yedeği; MCP ekransız ortamda açık bir hata döner.

## Riskler ve açık konular
- Snapshot görselleri resim bütçesi yüzünden gözle bakılmadı → 09 kapısında kullanıcı bakabilir.
- Terminal içi resim (kitty/iTerm2) gerçek terminalde görülmedi; Windows konsolu denenmedi → CI/kullanıcı.
- Express'in upstream'deki token iddiası doğrulanmadı (tokenizer çalıştırılmadı).

## Sıradaki
- 08-release: sürüm ikilileri (3 işletim sistemi).
- 09-gate: Faz 1 kapısı; devam / yön değişikliği / dur kararı.
- Kullanıcıdan beklenen: şimdilik yok; 09'da karar.
