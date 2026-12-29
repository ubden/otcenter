# Mimari

Tek çalıştırılabilir dosya: Rust sunucu, içine gömülü React arayüzü.

```
tarayıcı ── /api/v1 (JSON) + /api/v1/live (WebSocket) ── otc-server
                                                          ├─ otc-store    SQLite, parola kasası, dosya deposu, git
mühendislik bilgisayarı                                   ├─ otc-formats  proje dosyalarını okur, karşılaştırır
  otc-bridge ── /api/v1/bridge (yalnızca TLS) ────────────┤
                                                          ├─ otc-drivers  s7, modbus, ping, tcp
                                                          ├─ otc-vnc      panel ekranları için ağ geçidi
                                                          └─ otc-sim      demo fabrikanın sanal cihazları
```

| Klasör | Görev |
|---|---|
| `crates/otc-core` | Cihaz, yetenek, kanıt etiketi, sağlık raporu ve sürücü arayüzü |
| `crates/otc-drivers` | Protokol istemcileri. Yalnızca okur |
| `crates/otc-sim` | Aynı protokollerin sunucu tarafı, testler ve demo için |
| `crates/otc-store` | Kalıcı veri. SQL yalnızca burada yazılır |
| `crates/otc-formats` | Üretici dosyalarını tanır ve okunabilir metne, ladder’a çevirir |
| `crates/otc-vnc` | Panele bağlanır, oturum açar, tarayıcıdan gelen komutları süzer, oturumu kaydeder |
| `crates/otc-bridge` | Mühendislik bilgisayarındaki proje klasörlerini sunucuya ileten program |
| `crates/otc-server` | HTTP API, oturumlar, izleme döngüsü, demo |
| `library` | Model tanımları (JSON). Kural: [library/README.md](../library/README.md) |
| `web` | Arayüz. Çizimler `web/src/drawings` altında |

## Kararlar

**Okuma ve yazma ayrı.** `Driver` yalnızca okuyabilir ve her sürücü göndereceği komutları bir izin listesinden geçirir (`DriverError::Blocked`). Cihaza yazan kod ayrı bir arayüz olan `Writer` üzerinden, bakım izni (`MaintenancePermit`) ile çalışır.

**Sürücü durum yorumlamaz.** Bulguları ve çalışma modunu verir, sonucu `HealthReport::assess` çıkarır. Böylece bütün markalar aynı ölçüyle değerlendirilir. Durdurulmuş bir PLC uyarıdır, arıza değildir; bilerek durdurulmuş olabilir.

**Özgün dosya kutsaldır.** Alınan her dosya bayt bayt SHA-256 deposunda durur (`<yedek klasörü>/objects`), geri yükleme yalnızca oradan yapılır. Cihaz başına bir git deposu (`<yedek klasörü>/history`) dosya listesini ve okunabilir metni tutar. Git geçmişi şifreli değildir.

**Bir cihazın iki geçmişi vardır.** `device` cihazın içinden alınanı, `project` mühendislik dosyalarını izler. "Dosya değişti" ile "mantık değişti" ayrı bilgidir; ikincisi yalnızca dosya okunabiliyorsa söylenir.

**Köprüye sunucu değil, bilgisayarın sahibi izin verir.** Köprü yalnızca o bilgisayarda `otcenter-bridge allow` ile izin verilmiş klasörleri okur, sunucu başka bir yol istese de reddeder. Sunucuyu eşleme kodundaki sertifika parmak iziyle tanır.

**Şifresiz bağlantı yalnızca aynı bilgisayardan.** 8470 portu yalnızca 127.0.0.1 üzerindedir. Ağa açmak yönetici ayarıdır, ayrı bir portta ve TLS ile çalışır.

**Panelin parolası tarayıcıya gitmez.** VNC oturumunu sunucu açar, tarayıcı yalnızca resmi alır. İzleyenin gönderdiği tuş, fare ve pano komutlarını sunucu atar; tarayıcıdaki izleme ayarı güvenlik için yeterli sayılmaz. Kontrol için operatör yetkisi ve gerekçe gerekir, aynı anda tek kişi kontrol eder.

**VNC kendiliğinden yoklanmaz.** Bazı paneller tek bağlantı kabul eder; düzenli yoklama sahadaki kullanıcının yerini alırdı. Paneller `ping` ile izlenir, VNC yalnızca kullanıcı bağlanınca veya denetleyince açılır. Panelin kabul ettiği bağlantı sayısı dolunca yeni gelen sırada bekler.

**Kapalı VNC ayrı bir sonuçtur.** Bağlantı kurulamazsa ağ, port, el sıkışma ve parola sırayla ayrılır (`ScreenFinding`) ve modelin açma adımları (`screen.setup`) gösterilir. Adımı bulunamayan model bunu açıkça söyler.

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
