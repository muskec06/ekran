# Faz 0 kapısı — kendi makinenizde yapılacaklar

Amaç: Ekran'ın gerçek bir pencerede açıldığını, tıklamanın geri döndüğünü ve
Claude Code'dan MCP ile çağrılabildiğini sizin makinenizde görmek.

## 1. İndirin (Rust gerekmez)
GitHub'da depo → **Actions** → **binaries** → en son yeşil çalıştırma →
**Artifacts** bölümünden işletim sisteminize uyan zip'i indirip açın:
`ekran-windows-x86_64`, `ekran-macos-arm64` (Apple Silicon) veya `ekran-linux-x86_64`.

- macOS: `chmod +x ekran && xattr -d com.apple.quarantine ekran`
- Linux: `chmod +x ekran`

## 2. Pencere testi (tek komut)
Açtığınız klasörde:

- macOS / Linux: `./ekran show examples/approve.json`
- Windows (PowerShell): `.\ekran.exe show examples\approve.json`

Pencere açılmalı; **Approve**'a tıklayın. Terminalde tek satır JSON çıkmalı
(`"action":"approve"`). Esc ile kapatırsanız `"closed":true` çıkar.

## 3. Claude Code'dan MCP ile
1. `claude mcp add ekran -- <klasörün tam yolu>/ekran mcp`
   (Windows: `...\ekran.exe mcp`)
2. Claude Code'u bu klasörde yeniden başlatın ve şunu yazın:
   *"Ekran'ın show aracıyla önce examples/table.json, sonra examples/approve.json
   içeriğini göster ve hangi butonlara bastığımı söyle."*
3. Her pencerede bir butona tıklayın.

## 4. Ölçüm (isteğe bağlı ama faydalı)
- macOS / Linux: `EKRAN_MEASURE_FIRST_FRAME=1 ./ekran show examples/approve.json`
- Windows: `$env:EKRAN_MEASURE_FIRST_FRAME=1; .\ekran.exe show examples\approve.json`

Pencere kendiliğinden kapanır ve `{"first_frame_ms": ...}` satırını yazar.

## Bana bildirin
- İşletim sistemi ve sürümü
- Pencere açıldı mı, öne geldi mi, yazılar net mi (bulanıklık / ölçek sorunu)?
- 2. adımdaki JSON satırı
- Claude Code'un iki pencereden aldığı sonuç
- `first_frame_ms` değeri
- Garip gelen her şey
