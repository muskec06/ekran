# Ekran ilerleme raporu — 2026-12-07 — Faz 1 faz sonu

## Özet
Faz 1 kapısı geçti: otomatik kapı 3 işletim sisteminde yeşil, kullanıcı Windows'ta Claude Code'dan
canlı panel ve kod incelemesi penceresini açtı, seçimi ajana döndü. En önemli bulgu: ajan ilk
denemede protokolün dört ayrıntısında takılıyor; Faz 2'nin ilk adımı bu.

## Tamamlanan adımlar (bu rapor dönemi)
| Adım | Commit | Bir cümle |
| --- | --- | --- |
| 08-release | fd28adb | Etiketle 5 hedef derleniyor, Release'e konuyor, 4 makinede kuruluyor |
| 09-gate | bu push | Kapı betiği 3 işletim sisteminde yeşil; kullanıcı denemesi başarılı |

## Ölçümler
| Metrik | Değer | Önceki | Hedef |
| --- | --- | --- | --- |
| Test sayısı / durum (3 işletim sistemi) | 100 yeşil; CI 7/7 | 100 | yeşil |
| Faz 1 kapısı (otomatik) | Linux 10/10, macOS 10/10, Windows 9/9 (pty yok) | — | yeşil |
| Bileşen | 25/25 (18 temel + 7 geliştirici), 0 yer tutucu | 25 | 25 |
| Hazır örnekler | galeri 43/43, kendi örnek+fikstür 29/29 | 43/43 | hepsi |
| İlk kare (Xvfb) | 77.8–135.1 ms (adım 03; bu dönem ölçülmedi) | — | ölçülecek |
| İkili boyutu (Linux, release) | 16.45 MB; arşivler 5.7–7.3 MB | 16.30 MB | ölçülecek |
| Kurulum (CI, 4 makine + kullanıcı Windows) | başarılı | — | 3 işletim sistemi |

## Yeni kararlar
- D-028: GitHub Releases, `vX.Y.Z` etiketi, şimdilik imzasız ikililer (kullanıcı kararı).

## Kullanıcı denemesinden öğrenilenler
- `version` tam olarak "1.0" olmalı; ajan önce "v1.0" denedi.
- Bağlama `{"@path": …}`; `{"path": …}` reddediliyor, `"${/x}"` düz metin çıkıyor.
- Progress için geliştirici katalog kimliği gerekiyor; ajan bunu kendisi buldu.
- Text'te "h3" yok; başlıklar `## ` ile.  → Faz 2 / 01.

## Riskler ve açık konular
- macOS'ta gerçek pencere ve tarayıcıdan indirilen imzasız ikili denenmedi → Faz 2 / 07.
- Etiketleri bu oturum gönderemiyor (proxy 403); Remote Control klasörleri buluta açmıyor → kullanıcı.

## Sıradaki
- Faz 2: 01 ajan rehberliği, 02 ölçüm, 03 README, 04 kayıt, 05 karşılaştırma, 06 lisans, 07 v0.1.0, 08 kapı.
- Kullanıcıdan beklenen: devam / yön değişikliği / dur kararı.
