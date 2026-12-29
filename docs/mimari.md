# Mimari

Tek çalıştırılabilir dosya: Rust sunucu, içine gömülü React arayüzü.

```
tarayıcı ── /api/v1 (JSON) + /api/v1/live (WebSocket) ── otc-server
                                                          ├─ otc-store    SQLite, parola kasası, dosya deposu, git
mühendislik bilgisayarı                                   ├─ otc-formats  proje dosyalarını okur, karşılaştırır
  otc-bridge ── /api/v1/bridge (yalnızca TLS) ────────────┤
                                                          ├─ otc-drivers  s7, slmp, fins, fatek, xgt, modbus, mqtt …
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
| `crates/otc-card` | Hafıza kartını bit bit kopyalayan ve geri yazan ayrı program (`otcenter-card`) |
| `crates/otc-server` | HTTP API, oturumlar, izleme döngüsü, demo |
| `library` | Model tanımları (JSON). Kural: [library/README.md](../library/README.md) |
| `web` | Arayüz. Çizimler `web/src/drawings` altında |

## Kararlar

**Okuma ve yazma ayrı.** `Driver` yalnızca okuyabilir ve her sürücü göndereceği komutları bir izin listesinden geçirir (`DriverError::Blocked`). Cihaza yazan kod ayrı bir arayüz olan `Writer` üzerinden, bakım izni (`MaintenancePermit`) ile çalışır.

**Sürücü durum yorumlamaz.** Bulguları ve çalışma modunu verir, sonucu `HealthReport::assess` çıkarır. Böylece bütün markalar aynı ölçüyle değerlendirilir. Durdurulmuş bir PLC uyarıdır, arıza değildir; bilerek durdurulmuş olabilir.

**Özgün dosya kutsaldır.** Alınan her dosya bayt bayt SHA-256 deposunda durur (`<yedek klasörü>/objects`), geri yükleme yalnızca oradan yapılır. Cihaz başına bir git deposu (`<yedek klasörü>/history`) dosya listesini ve okunabilir metni tutar. Git geçmişi şifreli değildir.

**Bir cihazın iki geçmişi vardır.** `device` cihazın içinden alınanı, `project` mühendislik dosyalarını izler. "Dosya değişti" ile "mantık değişti" ayrı bilgidir; ikincisi yalnızca dosya okunabiliyorsa söylenir.

**Okunamayan program da izlenir.** Bazı cihazlar programını ağdan vermez, ama değiştiğini gösteren bir değer verir (`Driver::fingerprint`). Sunucu bu değeri saklar ve belirli aralıklarla karşılaştırır (`schedule.rs`, `notice`). Değer programa bağlıysa (`Confidence::Exact`) olay "başka bir program yüklendi" der, yalnızca ipucuysa "değişmiş olabilir". Kayıtlı sürüm o andan sonra güncel sayılmaz; yeni bir sürüm eklenince ya da bir mühendis cihazdakinin o sürüm olduğunu bildirince uyarı kapanır. İlk bakış yalnızca başlangıç değerini alır: daha önce yapılmış bir değişikliği kimse göremez.

**Makineyi OTCenter durdurmaz.** Yedeği yalnızca STOP'ta veren cihaz (`requires_stop`) zamanlanmış yedeğe girmez. Yedeği kullanıcı başlatır, CPU'yu kendisi durdurur; arayüz bunu sorar ve o anki kipi gösterir.

**Köprüye sunucu değil, bilgisayarın sahibi izin verir.** Köprü yalnızca o bilgisayarda `otcenter-bridge allow` ile izin verilmiş klasörleri okur, sunucu başka bir yol istese de reddeder. Sunucuyu eşleme kodundaki sertifika parmak iziyle tanır.

**Şifresiz bağlantı yalnızca aynı bilgisayardan.** 8470 portu yalnızca 127.0.0.1 üzerindedir. Ağa açmak yönetici ayarıdır, ayrı bir portta ve TLS ile çalışır.

**Panelin parolası tarayıcıya gitmez.** VNC oturumunu sunucu açar, tarayıcı yalnızca resmi alır. İzleyenin gönderdiği tuş, fare ve pano komutlarını sunucu atar; tarayıcıdaki izleme ayarı güvenlik için yeterli sayılmaz. Kontrol için operatör yetkisi ve gerekçe gerekir, aynı anda tek kişi kontrol eder.

**VNC kendiliğinden yoklanmaz.** Bazı paneller tek bağlantı kabul eder; düzenli yoklama sahadaki kullanıcının yerini alırdı. Paneller `ping` ile izlenir, VNC yalnızca kullanıcı bağlanınca veya denetleyince açılır. Panelin kabul ettiği bağlantı sayısı dolunca yeni gelen sırada bekler.

**Giriş ve çıkışlar yalnızca biri baktığında okunur.** PLC klemensi, Raspberry başlığı ve ESP pini aynı modeli kullanır (`IoPoint`). Sunucu bir cihazı kaç pencere bakarsa baksın iki saniyede en çok bir kez sorar, yanıt vermeyen cihazı on, bağlantıyı reddeden cihazı otuz saniye rahat bırakır (`pins.rs`). Değer yoksa 0 değil "değer yok" denir. Adresler önce cihazın `io` ayarından, yoksa modelin fabrika adreslerinden (`Model.io`) gelir. Ekran bir emniyet göstergesi değildir ve bunu söyler.

**Kart çizimi ile pin tablosu aynı veridir.** Kart modellerinde `Model.pins` her kontağın adını, adresini ve milimetre olarak yerini taşır; çizim de canlı görünüm de bundan üretilir. Bu yüzden ekranda yanan pin, kartta parmakla gösterilebilen pindir.

**MQTT cihazına sorulmaz, dinlenir.** ESP kartları kendi durumunu yayınlar; sürücü yalnızca `cmd/pins` gönderebilir (sözleşme: [otc-dugumu.md](protokol/otc-dugumu.md)). Sunucu (broker) yanıt vermezse bu, kartların arızası değildir: rapor `Contact::WayLost` der, cihaz başına alarm yerine tek `way.lost` olayı yazılır.

**Karta program yükleme, cihazı değiştiren tek yoldur.** Sürücüden ayrı bir tip (`mqtt::load::Loader`) kendi izin listesiyle yalnızca `cmd/load`, `cmd/restart` ve `cmd/confirm` gönderir ve her adımda `MaintenancePermit` ister. Kapılar `otc-server/src/load.rs` içindedir: yazılan ad, makinenin güvenli olduğu onayı, geçmişte bulunan çalışan program ve ilk görüşmede kaydedilen MAC adresi. Zorlama seçeneği yoktur. İşi sunucunun kasadaki anahtarı imzalar. Dosya yalnızca TLS portundan, bir kez ve birkaç dakika geçerli bir adresten verilir; adres hiçbir kayda yazılmaz. Kart "hazır" diyene kadar hiçbir şey değişmez. Yeniden başlatma komutundan önce iş veritabanına yazılır, böylece yarıda kalan sunucu sonradan "bilinmiyor" diyebilir. Yükleme ancak kart yeni programı çalıştırdığını ve onayladığını bildirince tamamdır. Şimdilik yalnızca simülatörde denendi.

**Kapalı VNC ayrı bir sonuçtur.** Bağlantı kurulamazsa ağ, port, el sıkışma ve parola sırayla ayrılır (`ScreenFinding`) ve modelin açma adımları (`screen.setup`) gösterilir. Adımı bulunamayan model bunu açıkça söyler.

**Kanıt etiketi kodla gelir.** Kütüphane dosyası bir yeteneği en çok "belgeli" yapabilir. "Simülatörde denendi" etiketini sürücü verir. "Sahada doğrulandı" için gerçek cihaz kaydı gerekir.

**Kartı ayrı bir program yazar.** Ham disk erişimi yönetici hakkı ister; bu hak bütün sunucuya verilmez. `otcenter-card` yalnızca listeler, kopyalar ve geri yazar, hiçbir şeyi biçimlendirmez. Windows'un, sayfa dosyasının veya programın bulunduğu diskler ile USB ya da kart yuvasında olmayan her disk reddedilir. Yazmadan önce imaj denetlenir, kartın o anki içeriği saklanır; kartın başı en son yazılır ki yarıda kalan bir kart sağlam görünmesin. Sonunda bütün kart geri okunur.

**Kart imajı git'e girmez.** Gigabaytlarca yer tuttuğu için `<yedek klasörü>/images/<cihaz>/<imaj>.img` olarak durur; yanındaki JSON dosyası sayesinde OTCenter olmadan da kullanılabilir. İmaj, onu yapan işin kimliğini taşır; yarıda kalan işin artığı böyle ayırt edilir. Aynı anda tek kart işlenir. Kopyalama durdurulabilir. Karta yazma başladıktan sonra iş, sunucu kapansa da sonuna kadar gider, çünkü yarım yazılmış kart daha kötüdür. Karta yazarken cihaza bir şey gönderilmez; bu yüzden `MaintenancePermit` yerine `cards.rs` içindeki denetimler geçerlidir.

**Tipler tek yerde.** Arayüzün kullandığı tipler Rust'tan üretilir (`web/src/api/types`). Rust tarafı değişince `cargo test` bu dosyaları yeniler.

**Yerleşim birimi milimetredir.** Tuvalde bir birim, cihazın bir milimetresidir; bu yüzden cihazlar birbirine göre gerçek oranda görünür. Bir cihaz hem kendi bölümünün hem de üst bölümlerin çiziminde ayrı ayrı yer alabilir.

**Çizim veridir.** Her aile için elle yazılmış bir SVG şablonu vardır, model farkı ölçü, port ve klemens sayısından gelir. Işıklar canlı durumu gösterir; giriş/çıkış ışıkları yalnızca o an okunmuş bir değerle yakılabilir, okunmuyorsa sönük kalır.

**Renk yalnızca sorun içindir.** Normal çalışan fabrika gri görünür. Her durumun rengi yanında ayrı bir şekli vardır.

**Sürücü seçeneğini kendisi tarif eder.** `OptionSpec.ask` alanın türünü (yazı, çok satır, anahtar, seçim), `only_with` hangi seçenek açıkken anlamlı olduğunu söyler. Form bunları olduğu gibi çizer; yeni sürücü için arayüzde kod yazılmaz.

**Bir serinin birden çok bağlantısı olabilir.** Kütüphane her seri için bir sürücü önerir (`driver`). Projede ya da kartta ayrıca ayar isteyen yollar `other_drivers` altında, ne zaman seçileceğiyle birlikte durur; form ikisini de gösterir. Fabrika klemens adresleri önerilen sürücünün yazımıyladır: başka sürücü bunları kabul etmezse hata değil, "adres girilmedi" denir (`pins.rs`).

**Program ikinci bir bağlantıdan gelebilir.** Schneider M241 durumunu Modbus ile gösterir, programını FTPS ile verir; Omron NJ/NX'te yedek FTP'dedir. Cihazın `program` alanı (`ProgramWay`) bu ikinci yolu kendi portu, seçenekleri, kullanıcısı ve şifreli saklanan parolasıyla tutar. Yedek, program karşılaştırması ve zamanlayıcı `App::program_endpoint` üzerinden gider; sağlık, kimlik ve klemensler hep birinci bağlantıdandır. İkinci yol birincisiz olamaz, çünkü cihazın yanıt verdiği yalnızca birincisinden bilinir.

**Kayıtlı parola yalnızca girildiği adrese gider.** Bağlantı denemesi ve kart araması `device_id` ile kasadaki parolayı kullanabilir; adres, port veya kullanıcı değiştiyse parola yeniden istenir (`tests/brokers.rs`).

## Doğrulama

| Komut | Neyi denetler |
|---|---|
| `cargo test` | Protokol, veri katmanı ve gerçek HTTP üzerinden sunucu |
| `node library/check.mjs` | Kütüphane kuralları |
| `pnpm check` (`web` içinde) | Biçim, lint, tipler |
| `node scripts/sheet.mjs siemens` (`web` içinde) | Çizimleri `target/sheets` altına resim olarak döker |

Simülatörler kendi varsayımlarımızı tekrar eder. Testlerin geçmesi, kodun gerçek bir cihazda çalışacağını kanıtlamaz.
