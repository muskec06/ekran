# README kaydı — kullanıcı adımları (Faz 2 / 04)

Amaç: README'nin en üstünde ≤10 saniyelik gerçek bir kayıt: ajan sorar → Ekran penceresi
açılır → siz tıklarsınız → ajan devam eder.

## Hazırlık (Windows)
1. Claude Code'u Ekran kurulu olan bilgisayarınızda, `C:\DATA\CODE\ekran` klasöründe yerel
   oturumla açın (`/mcp` içinde `ekran` "connected" olmalı).
2. Terminal penceresini ekranın sol yarısına alın; Ekran penceresi sağda açılacak.
   Yazı boyutunu biraz büyütün (Ctrl + tekerlek), arka planda bildirim olmasın.

## Kayıt
1. Ekran Alıntısı Aracı: **Win + Shift + R** → kaydedilecek alanı seçin (terminal + Ekran
   penceresinin açılacağı yer) → **Başlat**.
2. Claude Code'a şunu yazın:
   > Ekran ile bana production veritabanındaki göç için bir onay kartı göster (veritabanı,
   > etkilenen satır sayısı, Onayla / Reddet). Onaylarsam "Göç başlatıldı" yaz, reddedersem dur.
3. Pencere açılınca 1–2 saniye bekleyip **Onayla**'ya tıklayın; Claude'un cevabını görünce
   kaydı durdurun. Toplam uzunluk önemli değil, ben 10 saniyeye kırparım.
4. Kayıt `Videolar\Ekran Kayıtları` klasörüne .mp4 olarak düşer.

## Gönderme
- Dosyayı bu sohbete sürükleyip bırakın. Olmazsa: GitHub'da yeni bir issue açıp videoyu
  açıklama alanına sürükleyin (göndermeden de olur), oluşan linki bana yazın.
- Sonra ben: `bash scripts/recording_to_gif.sh <video> <başlangıç> <uzunluk>` ile WebP/GIF
  üretip README'ye koyarım (bütçe 2 MB, ölçüm results/ altında).
