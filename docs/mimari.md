# Mimari

Tek çalıştırılabilir dosya: Rust sunucu, içine gömülü React arayüzü.

```
tarayıcı ── /api/v1 (JSON) + /api/v1/live (WebSocket) ── otc-server
                                                          ├─ otc-store    SQLite, parola kasası, denetim kaydı
                                                          ├─ otc-drivers  s7, modbus, tcp
                                                          └─ otc-sim      demo fabrikanın sanal cihazları
```

| Klasör | Görev |
|---|---|
| `crates/otc-core` | Cihaz, yetenek, kanıt etiketi, sağlık raporu ve sürücü arayüzü |
| `crates/otc-drivers` | Protokol istemcileri. Yalnızca okur |
| `crates/otc-sim` | Aynı protokollerin sunucu tarafı, testler ve demo için |
| `crates/otc-store` | Kalıcı veri. SQL yalnızca burada yazılır |
| `crates/otc-server` | HTTP API, oturumlar, izleme döngüsü, demo |
| `library` | Model tanımları (JSON). Kural: [library/README.md](../library/README.md) |
| `web` | Arayüz. Çizimler `web/src/drawings` altında |

## Kararlar

**Okuma ve yazma ayrı.** `Driver` yalnızca okuyabilir ve her sürücü göndereceği komutları bir izin listesinden geçirir (`DriverError::Blocked`). Cihaza yazan kod ayrı bir arayüz olan `Writer` üzerinden, bakım izni (`MaintenancePermit`) ile çalışır.

**Sürücü durum yorumlamaz.** Bulguları ve çalışma modunu verir, sonucu `HealthReport::assess` çıkarır. Böylece bütün markalar aynı ölçüyle değerlendirilir. Durdurulmuş bir PLC uyarıdır, arıza değildir; bilerek durdurulmuş olabilir.

**Kanıt etiketi kodla gelir.** Kütüphane dosyası bir yeteneği en çok "belgeli" yapabilir. "Simülatörde denendi" etiketini sürücü verir. "Sahada doğrulandı" için gerçek cihaz kaydı gerekir.

**Tipler tek yerde.** Arayüzün kullandığı tipler Rust'tan üretilir (`web/src/api/types`). Rust tarafı değişince `cargo test` bu dosyaları yeniler.

**Yerleşim birimi milimetredir.** Tuvalde bir birim, cihazın bir milimetresidir; bu yüzden cihazlar birbirine göre gerçek oranda görünür. Bir cihaz hem kendi bölümünün hem de üst bölümlerin çiziminde ayrı ayrı yer alabilir.

**Çizim veridir.** Her aile için elle yazılmış bir SVG şablonu vardır, model farkı ölçü, port ve klemens sayısından gelir. Işıklar canlı durumu gösterir; giriş/çıkış ışıkları hiçbir zaman yakılmaz çünkü o bilgi okunmaz.

**Renk yalnızca sorun içindir.** Normal çalışan fabrika gri görünür. Her durumun rengi yanında ayrı bir şekli vardır.

## Doğrulama

| Komut | Neyi denetler |
|---|---|
| `cargo test` | Protokol, veri katmanı ve gerçek HTTP üzerinden sunucu |
| `node library/check.mjs` | Kütüphane kuralları |
| `pnpm check` (`web` içinde) | Biçim, lint, tipler |
| `node scripts/sheet.mjs siemens` (`web` içinde) | Çizimleri `target/sheets` altına resim olarak döker |

Simülatörler kendi varsayımlarımızı tekrar eder. Testlerin geçmesi, kodun gerçek bir cihazda çalışacağını kanıtlamaz.
