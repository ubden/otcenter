# OTCenter düğümü: ESP kartlarının MQTT üzerinden konuştuğu dil

Sürüm 1, 2026-12-29. Bu sözleşme bizimdir, bir üretici belgesi değildir. Dayanağı: `docs/arastirma/iot-baglanti.md`, `iot-pinler-saglik.md`, `iot-esp-derleme.md`. Gerçek kartta hiçbir şey denenmedi.

Düğüm, OTCenter kitaplığı ile derlenmiş bir programı çalıştıran ESP kartıdır. Başka yazılımlı kartlar (Tasmota, Shelly, ESPHome) kendi dillerini konuşur, bu sözleşmeye uymaz.

## 1. Kurallar

- MQTT 3.1.1 yeter. Her ileti UTF-8 JSON nesnesidir, `v` alanı 1'dir. Bilinmeyen alan yok sayılır, iki kez yazılmış olsa da.
- Biçimi bozuk ileti **atılır**: yanıt verilmez, hiçbir şey değişmez. Bozuk olan: nesne değil; `v` alanı yok veya 1 değil; gereken bir alan eksik veya başka türden; bilinen bir alan iki kez yazılmış (değeri aynı olsa da); `id` 1–32 onaltılık hane değil; nesneden sonra başka bir şey var.
- Sayılar tam sayıdır ve en çok 2^53 − 1 olabilir; daha büyüğünü her JSON okuyucusu doğru saklamaz. Yalnız pin değeri kesirli olabilir.
- SHA-256 değerleri (`elf`, `sha256`) 64 onaltılık hanedir, harfleri küçüktür. Büyük harfli yazım başka bir değer sayılır. `id` büyük harf de taşıyabilir, metin olarak karşılaştırılır.
- `<ad>` küçük harf, rakam ve `-` ile 1–32 karakterdir. OTCenter cihaza bu adı verir.
- Düğüm yalnız `otc/v1/<ad>/` altına yazar ve yalnız `otc/v1/<ad>/cmd/#` konusunu dinler. MQTT sunucusu bunu ayrıca zorlar.
- Her düğümün kullanıcı adı `<ad>`, parolası yalnız ona ait rastgele bir değerdir; konu hakları kullanıcı adına bağlanır. İstemci sertifikası tek başına kimlik sayılmaz: `mqtt5` 0.56 sertifikayı adla karşılaştırmaz, geçerli sertifikası olan bir düğüm başka bir düğümün adını kullanabilir (kaynak kodda okundu, denenmedi).
- Bir ileti en çok 8 KB; daha uzunu atılır. ESP8266 belleği yetmediği için 3 KB'dan uzununu atar, OTCenter'ın komutları bunun altında kalır. Bir düğüm en çok 64 pin bildirir.
- Zamanı OTCenter'ın saati belirler. Düğümün saati ek bilgidir.
- Düğüm temiz oturumla (clean session) bağlanır. Yoksa MQTT sunucusu, düğüm kopukken gelen komutları saklar ve sonra verir; geç gelen bir `cmd/restart` programı kimsenin beklemediği anda değiştirir.
- Emniyet işlevi bu yolla kurulmaz. Ağ kopsa da çalışması gereken mantık kartın içinde durur.

| Konu | Yazan | QoS | Kalıcı | Ne zaman |
|---|---|---|---|---|
| `status` | düğüm | 1 | evet | bağlanınca; kopunca vasiyet |
| `health` | düğüm | 1 | evet | dakikada bir |
| `pins` | düğüm | 0 | hayır | istenince canlı; dakikada bir tam rapor |
| `reply/<id>` | düğüm | 1 | hayır | geçerli her isteğe; yanıta yer yoksa istek yapılmaz |
| `cmd/pins` | OTCenter izleme | 1 | **asla** | biri baktığı sürece |
| `cmd/load`, `cmd/restart`, `cmd/confirm` | yalnız yükleme işi | 1 | **asla** | bakım izniyle |

## 2. İletiler

**status**
```json
{"v":1,"online":true,"chip":"esp32s3","mac":"34:85:18:00:11:22","ip":"10.0.4.17","lib":"0.1.0",
 "project":"dolum-olcum","version":"1.4.0","elf":"<64 onaltılık>","slot":"ota_0","rev":2,"confirmed":true,"returned":false}
```
Vasiyet: `{"v":1,"online":false}`. `elf`, çalışan programın ELF SHA-256 değeridir ve programın parmak izidir. `confirmed: false` yeni programın kendini henüz onaylamadığını, `returned: true` son yüklemeden eski programa dönüldüğünü söyler. ESP8266'da `slot` yoktur. `rev` yonganın sürümüdür, program dosyasındaki gibi büyük × 100 + küçük yazılır (v0.2 → 2, v3.1 → 301); bilmeyen kart yazmaz.

**health**
```json
{"v":1,"up":86400,"heap":182000,"heap_min":141000,"block":110000,"rssi":-61,"reset":"power_on","crash":false}
```
`up` saniye, bellek bayt, `rssi` dBm. `reset`: `power_on`, `external`, `software`, `panic`, `int_wdt`, `task_wdt`, `wdt`, `deep_sleep`, `brownout`, `power_glitch`, `cpu_lockup`, `unknown`. Kart bir değeri veremiyorsa alanı yazmaz; 0 yazmaz.

**pins**
```json
{"v":1,"seq":418,"full":true,"pins":[
  {"a":"GPIO4","d":"in","v":1,"n":"Kapı"},
  {"a":"GPIO21","d":"other","f":"I2C SDA"},
  {"a":"GPIO34","d":"in","an":true,"v":1650,"u":"mV","n":"Basınç"},
  {"a":"GPIO25","d":"out","v":0,"n":"Vana"}]}
```
`a` adres (genişletici yongada `<yonga>.<n>`), `d` yön: `in`, `out`, `other`. `v` yoksa değer yoktur: giriş katı kapalı pin 0 değil, değersizdir. Yalnız çıkış olan pin için programın son yazdığı değer gönderilir. `full: false` olan ileti yalnız değişen pinleri taşır; `seq` atlarsa OTCenter tam rapor bekler.

**cmd/pins**
```json
{"v":1,"id":"7f3a","every_ms":1000,"for_s":20}
```
Düğüm `for_s` boyunca değişiklikleri, en çok `every_ms` aralıkla gönderir ve bir tam raporla başlar. `every_ms` 200–60000, `for_s` 1–60 olabilir. Bu sınırların dışındaki istek yanıtsız atılır. Süre dolunca susar; OTCenter bakan biri oldukça yeniler.

**reply/<id>**
```json
{"v":1,"id":"7f3a","state":"accepted"}
{"v":1,"id":"b21c","state":"refused","why":"signature"}
```
`state`: `accepted`, `fetching` (`done`, `size` ile), `ready`, `refused`, `failed`. `why`: `signature`, `device`, `chip`, `version`, `expired`, `replayed`, `size`, `space`, `hash`, `download`, `busy`, `load`, `storage`; anlamları 3. bölümdedir. Yanıtın hem konusu hem `id` alanı isteğinkidir; biri tutmayan yanıt sayılmaz.

## 3. Program yükleme

**cmd/load**
```json
{"v":1,"id":"b21c","job":"<iş metni>","sig":"<base64, ECDSA P-256 / SHA-256, DER>"}
```
İmza, `job` metninin baytları üzerinedir; metin yeniden düzenlenmez. İş metni:
```json
{"device":"dolum-1","mac":"34:85:18:00:11:22","chip":"esp32s3","project":"dolum-olcum","version":"1.5.0",
 "elf":"<64 hex>","size":1048576,"sha256":"<64 hex>","url":"https://10.0.1.5:8443/iot/v1/files/<tek kullanımlık>","until":1798600000,"n":42}
```

- `id` imzanın dışındadır; eski bir işin yeniden gönderilmesini `n` engeller.
- `size` ve `sha256` indirilen dosyanın tamamınındır. `mac` ve `chip`, `status` içindeki gibi yazılır. Ad tek başına yetmez: aynı ad verilmiş bir yedek kart işi `mac` tutmadığı için reddeder.
- `elf`, yeni program çalışınca `status.elf` alanında görünecek değerdir. ESP32 ailesinde dosyanın içindeki ELF SHA-256 değeridir. ESP8266 dosyasında böyle bir değer yoktur; orada `elf`, `sha256` ile aynıdır ve kart `status.elf` alanında çalışan program dosyasının SHA-256 değerini bildirir. Bu değeri her açılışta flaştaki programdan hesaplar, işten saklamaz; yoksa hiç başlamamış bir program çalışıyor görünür. Arduino çekirdeği dosyanın 2. baytını (flaş kipi) yazarken yonganınkiyle değiştirir (`Updater.cpp` 3.1.2, kaynak kodda okundu); kart hesaplarken bu bayt için dosyadaki değeri kullanır.
- `until`, 1970'ten beri geçen saniyedir (UTC). `n` 1'den başlar ve bir cihaz için hiç yinelenmez.
- Sabitlenmiş sertifika, sunucunun gösterdiği sertifikanın bayt bayt kartta kayıtlı olanla aynı olması demektir. Adres yönlendirilmez ve bir kez kullanılır: yarıda kalan indirme için yeni iş gerekir.

**cmd/restart** ve **cmd/confirm** da imzalıdır. Yoksa şifresiz bir MQTT bağlantısında ağdaki biri, hazır bekleyen programı makinenin güvenli olmadığı bir anda başlatabilir veya denemedeki programı onaylayabilir.
```json
{"v":1,"id":"c03d","load":"b21c","sig":"<base64>"}
{"v":1,"id":"d10a","elf":"<64 hex>","sig":"<base64>"}
```
İmza aynı anahtarla ve aynı biçimdedir (ECDSA P-256 / SHA-256, DER, base64). İmzalanan metin iletide yazmaz; iki taraf onu kendisi kurar, araya birer boşluk koyar, sonuna bir şey eklemez:
```
otc1 restart <ad> <mac> <n>
otc1 confirm <ad> <mac> <n> <elf>
```

- `<ad>` ve `<mac>` kartınkidir. MAC adresi burada hep **küçük harflidir**, kart onu `status` içinde büyük harfle yazsa da.
- `<n>`, kartın kabul ettiği son işin numarasıdır; başında sıfır olmadan yazılır. Hazır bekleyen iş zaten budur. Kart bu numarayı kalıcı sakladığı için yeni program da onu bilir.
- Bu yüzden ağdan kaydedilen bir komut başka bir iş, başka bir kart veya öteki komut için geçmez. Aynı program ikinci kez yüklenirse `n` farklıdır, eski onay yine geçmez. İş metni `{` ile başladığı için iki metin de iş yerine geçemez.
- Düğüm önce ucuz denetimleri yapar, sonra imzaya bakar, ancak imza tutunca bir şey değiştirir. `cmd/restart`: `load` hazır olan iş mi (`load`), imza (`signature`), `until` (`expired`). `cmd/confirm`: `elf` çalışan program mı (`load`), iş inmiyor mu (`busy`), son numara okunabiliyor mu (`storage`), imza (`signature`).
- Zaten onaylı program da imzaya bakar ve aynı yanıtları verir: imza tutarsa `accepted`, tutmazsa `signature`.
- OTCenter üç imzayı işi hazırlarken birlikte atar. Anahtar yeniden başlatmadan sonra okunamazsa denemedeki program onaysız kalırdı. İmza ise ancak komutla birlikte ağa çıkar.

Adımlar:

1. Düğüm önce `busy` ve `storage` durumlarına bakar, sonra sırayla denetler: imza, kendi adı ve MAC adresi, yongası, `until`, `n` (son kabul edilenden büyük olmalı), boyut. Biri tutmazsa `refused`. Hepsi tutarsa `n` değerini kalıcı belleğe yazar ve `accepted` der; indirme sonradan başarısız olsa da o `n` bir daha geçmez.
2. Dosyayı sabitlenmiş sertifikayla HTTPS üzerinden boş bölüme indirir. İndirirken saniyede en çok bir, on saniyede en az bir `fetching` yazar; `done` ve `size` bayttır. Dosyanın başındaki yonga ve yonga sürümü karta uymuyorsa, uzunluk veya SHA-256 tutmuyorsa `failed`, hepsi tutuyorsa `ready` der. Bu ana kadar çalışan program da açılış bölümü de değişmez.
3. **cmd/restart** gelince, `load` hazır olan işse, imza tutuyorsa ve `until` geçmediyse `accepted` der. Sonra sırayla: çıkışları programın güvenli saydığı duruma alır, açılış bölümünü **ancak şimdi** değiştirir, `status` konusuna `{"v":1,"online":false}` yazar ve yeniden başlar. Güvenli durum önce gelir, çünkü açılış bölümünü değiştirmek saniyeler sürebilir. Yeni açılışa kadar başka `status` yazmaz. Açılış bölümü değiştirilemezse eski program açılır; OTCenter bunu `elf` değerinden görür.
4. Yeni program onaysız açılır. Düğüm önce `cmd/#` konusuna abone olur, sonra `status` yazar. `status` iletisinde yeni `elf` görülünce OTCenter **cmd/confirm** gönderir; `elf` çalışan programınsa ve imza tutuyorsa düğüm kendini onaylar, `accepted` der ve `status` iletisini `confirmed: true` ile yeniden yazar. Onayı flaşa yazamazsa `storage` ile reddeder ve denemede kalır. OTCenter onayı görene kadar komutu yineler; `busy` yanıtı da yinelemeyi durdurmaz.
5. Açılıştan sonra üç dakikada onay gelmezse, ağa hiç bağlanamamış olsa bile, düğüm yeniden başlar ve eski programa döner: `returned: true`. Bu değer bir sonraki yüklemeye kadar kalır. Onaysız program elektrik kesilince de eskisine döner.

| `why` | Yanıt | Anlamı |
|---|---|---|
| `signature` | `refused` | imza tutmuyor, iş metni okunamıyor (alanı eksik, iki kez yazılmış veya bozuk) veya kartta anahtar yok |
| `device` | `refused` | iş başka bir kart için: ad veya MAC adresi farklı |
| `chip` | `refused`, `failed` | iş veya dosya başka bir yonga için |
| `version` | `failed` | dosya bu yonga sürümü için derlenmemiş |
| `expired` | `refused` | `until` geçti veya kart saati henüz bilmiyor |
| `replayed` | `refused` | `n` son kabul edilenden büyük değil |
| `size` | `refused`, `failed` | `size` 0 veya gelen dosyanın uzunluğu farklı |
| `space` | `refused` | program boş bölüme sığmıyor |
| `hash` | `failed` | gelen dosyanın SHA-256 değeri farklı |
| `download` | `failed` | dosya alınamadı: ağ, sertifika, adres veya 60 saniye süren duraklama; ya da `until` indirme bitmeden geçti |
| `busy` | `refused` | başka bir iş iniyor, çalışan program henüz onaylanmadı veya kart boşa giden bir imza denetiminden sonra dinleniyor |
| `load` | `refused` | `cmd/restart` hazır olmayan bir işi, `cmd/confirm` çalışmayan bir programı gösteriyor |
| `storage` | `refused`, `failed` | kart flaşını okuyamıyor veya yazamıyor |

- `storage` üç yerde söylenir. (1) Son işin numarası okunamıyorsa kart hiçbir işi ve hiçbir onayı kabul etmez: hangi numaranın geçtiğini bilemez, 0 varsaymaz. (2) Yeni numara yazılamıyorsa iş reddedilir ve hiçbir şey değişmez. (3) Program boş bölüme yazılamıyorsa veya yazılan doğrulanamıyorsa indirme `failed` olur; `n` harcanmıştır. Numarası okunamayan ama denemede olan program onaylanamaz ve üç dakika sonra eskisine döner; böyle bir program sonraki yüklemeyi de alamazdı.
- İmza denetimi ESP8266'da bir saniyeye yaklaşabilir. Bir denetim hiçbir şey başlatmadıysa kart, o sürenin on katı kadar yeni denetim yapmaz ve `busy` der; bu üç komut için ortaktır. Doğru imzalı bir onayın yinelenmesi de buna girer, çünkü kaydedilen onay sonraki işe kadar geçerli kalır. Komut yağdıran biri yüklemeyi geciktirebilir, ama kartın zamanının en çok onda birini alır; bir denetim sürerken programın döngüsü bekler. Bu sırada `busy` ile reddedilen bir `cmd/restart` geçerliliğini yitirmez: iş `until` anına kadar hazır durur ve komutu kaydeden biri onu yeniden gönderebilir.
- Kart yanıtlayamayacağı komutu yapmaz: çok sık komut gelince giden yanıtlara yer kalmaz ve kart komutu sessizce atar. Bu yüzden sessizlik "yapmadı" demek değildir, "bilinmiyor" demektir; OTCenter da böyle sayar.
- `busy` imzadan önce de söylenebilir ve `n` değerini harcamaz. Hazır bekleyen iş kartı kapatmaz: kabul edilen yeni iş onun yerini alır, eskisinin `cmd/restart` komutu `load` ile reddedilir. Hazır iş, `until` geçince veya kart başka bir nedenle yeniden başlayınca düşer.
- QoS 1 bir iletiyi iki kez getirebilir. Süren veya hazır bekleyen işin `id` değerini taşıyan `cmd/load` yeni iş sayılmaz; düğüm o iş için son yanıtını yineler.
- "Yüklendi" yalnız `status.elf` yeni programa eşit **ve** `confirmed: true` olunca denir.
- ESP8266: 4. ve 5. adım yoktur, eski programa dönüş yoktur. `confirmed` her zaman `true` olur, `cmd/confirm` gönderilmez; yeni `elf` görülünce yükleme bitmiştir. Yine de gelen bir `cmd/confirm`, zaten onaylı bir programdaki gibi yanıtlanır. Arayüz dönüş olmadığını yüklemeden önce söyler.
- OTCenter bir TLS kaydına başlığıyla en çok 4096 bayt koyar; şifreleme buna en çok 24 bayt ekler. ESP8266 bir kaydı bütün olarak bellekte tutmak zorundadır, 16 KB'lık olağan kayıt ona sığmaz.
- ESP8266 dosyası iki programdan oluşur: başta 4 KB'lık başlatıcı, 0x1000'de asıl program; 0x1010'da dosyanın uzunluğu, 0x1014'te bütün dosyanın CRC değeri durur (`tools/elf2bin.py` 3.1.2). Arduino çekirdeği yüklerken bunları denetlemez. Bu yüzden OTCenter denetler; CRC değeri olmayan veya tutmayan ya da arkasında başka bayt (örneğin imza) bulunan dosyayı göndermez. Kart, çalışan programın uzunluğunu da 0x1010'dan okur.
- Yonga numarası yetmez: ESP32-P4'ün iki ayrı kitaplığı aynı numarayı taşır. Program dosyasının en düşük ve en yüksek yonga sürümü de denetlenir: `rev` bildiren kart için OTCenter göndermeden önce, her kart için düğüm indirirken.
- Arduino çekirdeği yeni programı açılışta kendisi onaylar. Kitaplık bunu `extern "C" bool verifyRollbackLater() { return true; }` ile kapatmalıdır; `extern "C"` olmadan geri dönüş çalışmaz.
- Asılı kalan bir program ancak donanım bekçisi (watchdog) kartı yeniden başlatırsa eskisine döner; düğüm onu açar.
- ESP32 ailesinde bu yolla bootloader, bölüm tablosu ve eFuse değişmez. ESP8266 dosyası başlatıcıyı da içerir.
- `url` MQTT üzerinden gider. MQTT bağlantısı şifresizse ağı dinleyen biri dosyayı karttan önce alabilir; o zaman yükleme `download` ile biter, karta başka bir dosya giremez. Aynı kişi komutları kesebilir veya geciktirebilir, ama imzalayamaz. Yolda alıkoyduğu bir `cmd/restart` iletisini, iş hazır beklerken `until` anına kadar sonradan verebilir; bunu ancak TLS önler. Kartın iletileri (`status`, `reply/<id>`) imzasızdır: böyle bir ağda OTCenter'a yanlış sonuç da gösterebilir. Dosyada parola varsa MQTT bağlantısı da TLS olmalıdır.

OTCenter'ın uyduğu kurallar:

- Göndermeden hemen önce `status` iletisini yeniden okur. Kart bağlı değilse, programı onaysızsa, MAC adresi, yongası veya çalışan programı izin verilirken görülenden farklıysa ya da yeni program zaten çalışıyorsa hiçbir şey göndermez.
- `cmd/load` için 15 saniye yanıt, indirirken 60 saniye ilerleme bekler. `ready` diyen kart dosyayı sunucudan hiç almamışsa durur.
- `cmd/restart` için gelen `busy` yanıtında aynı komutu 15 saniye boyunca yineler. Başka bir ret yanıtına ancak kart ondan sonraki 3 saniyede `accepted` demez ve gitmezse inanır; yanıtı başkası da yazmış olabilir.
- Kart `cmd/restart` için hiç `accepted` demediyse ve `until` geçmediyse, eski programı çalışıyor görünse de "değişmedi" demez: yeni programın kaç dakika daha başlayabileceğini ve kartın beslemesini kesmenin onu düşürdüğünü söyler.
- `cmd/restart` gittikten sonra bağlantı kopsa da altı dakika izler ve gerekirse yeniden bağlanır; çünkü onay bekleyen bir kart olabilir. Bu sürede yeni program onaylanmazsa sonucu başarı saymaz: eski program çalışıyorsa bunu, hiçbir şey duyulmuyorsa bilmediğini söyler.

## 4. İzin listeleri

İki ayrı liste vardır; biri ötekinin iletisini gönderemez.

**İzleme sürücüsü.** Yayınlayabileceği tek kendi konumuz `otc/v1/<ad>/cmd/pins`, kalıcı bayrağı kapalı. Sınama, listenin dışındaki her konunun ve her kalıcı iletinin `Blocked` verdiğini gösterir.

**Yükleme işi.** Yalnız açıldığı tek kartın `cmd/load`, `cmd/restart` ve `cmd/confirm` konularına, 3. bölümdeki biçimde, imzasıyla, QoS 1 ile ve kalıcı bayrağı kapalı yazar; o kartın yalnız `status` ve `reply/+` konularını dinler. İşin `device` alanı o kartın adı, `mac` alanı izin verilirken görülen kartın adresi olmalıdır. Gönderen her işlev `MaintenancePermit` ister ve yalnız açıldığı izni kabul eder. İzlemeden ayrı bir bağlantı kullanır.

Düğüm, kalıcı bayrağıyla gelen `cmd` iletilerini atar: MQTT sunucusunda kalmış bir komut, her bağlanışta karta yeniden verilir.

## 5. Sağlık kararı

| Bulgu | Düzey |
|---|---|
| `online: false` ya da üç dakikadır hiç ileti yok | bağlantı yok |
| Sunucuyla kendi bağlantımız koptu | bilinmiyor; cihaz başına alarm yok, tek alarm |
| `reset`: `panic`, `int_wdt`, `task_wdt`, `wdt`, `brownout`, `power_glitch`, `cpu_lockup` ve `up` bir saatten kısa | uyarı |
| `heap_min` 20 KB altında (ESP8266'da 6 KB) | uyarı |
| `rssi` −80 dBm altında | uyarı |
| `returned: true` | uyarı: "yeni program tutunamadı, eskisi çalışıyor" |
| `confirmed: false` üç dakikadan uzun | uyarı |

Eşikler bizim kararımızdır, üretici sınırı değildir. MQTT sunucusunda saklı `health` iletisi duran bir uyarıyı bitirmez: ne zaman yazıldığı bilinmez. Kart zaten bir dakika içinde yenisini yazar.

## 6. Henüz yazılmaması gerekenler

- Gömülü sunucu için sınama: A düğümü B'nin adıyla bağlanmayı ve B'nin konularına yazmayı dener, ikisi de reddedilir.
- Katılma anahtarı, düğüm sertifikası ve gömülü sunucu: kimlik düzeni kurulmadan 1883 açılmaz.
- Pine değer yazma. İstenirse ayrı bir izin ve ayrı bir konu ister.
