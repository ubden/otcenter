# OTCenter düğümü: ESP kartlarının MQTT üzerinden konuştuğu dil

Sürüm 1, 2026-12-29. Bu sözleşme bizimdir, bir üretici belgesi değildir. Dayanağı: `docs/arastirma/iot-baglanti.md`, `iot-pinler-saglik.md`, `iot-esp-derleme.md`. Gerçek kartta hiçbir şey denenmedi.

Düğüm, OTCenter kitaplığı ile derlenmiş bir programı çalıştıran ESP kartıdır. Başka yazılımlı kartlar (Tasmota, Shelly, ESPHome) kendi dillerini konuşur, bu sözleşmeye uymaz.

## 1. Kurallar

- MQTT 3.1.1 yeter. Her ileti UTF-8 JSON nesnesidir, `v` alanı 1'dir. Bilinmeyen alan yok sayılır, bilinmeyen `v` olan ileti atılır.
- `<ad>` küçük harf, rakam ve `-` ile 1–32 karakterdir. OTCenter cihaza bu adı verir.
- Düğüm yalnız `otc/v1/<ad>/` altına yazar ve yalnız `otc/v1/<ad>/cmd/#` konusunu dinler. MQTT sunucusu bunu ayrıca zorlar.
- Her düğümün kullanıcı adı `<ad>`, parolası yalnız ona ait rastgele bir değerdir; konu hakları kullanıcı adına bağlanır. İstemci sertifikası tek başına kimlik sayılmaz: `mqtt5` 0.56 sertifikayı adla karşılaştırmaz, geçerli sertifikası olan bir düğüm başka bir düğümün adını kullanabilir (kaynak kodda okundu, denenmedi).
- Bir ileti en çok 8 KB. Bir düğüm en çok 64 pin bildirir.
- Zamanı OTCenter'ın saati belirler. Düğümün saati ek bilgidir.
- Düğüm temiz oturumla (clean session) bağlanır. Yoksa MQTT sunucusu, düğüm kopukken gelen komutları saklar ve sonra verir; geç gelen bir `cmd/restart` programı kimsenin beklemediği anda değiştirir.
- Emniyet işlevi bu yolla kurulmaz. Ağ kopsa da çalışması gereken mantık kartın içinde durur.

| Konu | Yazan | QoS | Kalıcı | Ne zaman |
|---|---|---|---|---|
| `status` | düğüm | 1 | evet | bağlanınca; kopunca vasiyet |
| `health` | düğüm | 1 | evet | dakikada bir |
| `pins` | düğüm | 0 | hayır | istenince canlı; dakikada bir tam rapor |
| `reply/<id>` | düğüm | 1 | hayır | her isteğe |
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
Düğüm `for_s` boyunca değişiklikleri, en çok `every_ms` aralıkla gönderir ve bir tam raporla başlar. `every_ms` en az 200, `for_s` en çok 60 kabul edilir. Süre dolunca susar; OTCenter bakan biri oldukça yeniler.

**reply/<id>**
```json
{"v":1,"id":"7f3a","state":"accepted"}
{"v":1,"id":"b21c","state":"refused","why":"signature"}
```
`state`: `accepted`, `fetching` (`done`, `size` ile), `ready`, `refused`, `failed`. `why`: `signature`, `device`, `chip`, `version`, `expired`, `replayed`, `size`, `space`, `hash`, `download`, `busy`, `load`; anlamları 3. bölümdedir. Yanıtın hem konusu hem `id` alanı isteğinkidir; biri tutmayan yanıt sayılmaz.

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

- `id` her komutta 1–32 onaltılık hanedir. İmzanın dışındadır; eski bir işin yeniden gönderilmesini `n` engeller.
- `size` ve `sha256` indirilen dosyanın tamamınındır. `mac` ve `chip`, `status` içindeki gibi yazılır. Ad tek başına yetmez: aynı ad verilmiş bir yedek kart işi `mac` tutmadığı için reddeder.
- `elf`, yeni program çalışınca `status.elf` alanında görünecek değerdir. ESP32 ailesinde dosyanın içindeki ELF SHA-256 değeridir. ESP8266 dosyasında böyle bir değer yoktur; orada `elf`, `sha256` ile aynıdır ve kart `status.elf` alanında çalışan program dosyasının SHA-256 değerini bildirir. Bu değeri her açılışta flaştaki programdan hesaplar, işten saklamaz; yoksa hiç başlamamış bir program çalışıyor görünür. Arduino çekirdeği dosyanın 2. baytını (flaş kipi) yazarken yonganınkiyle değiştirir (`Updater.cpp` 3.1.2, kaynak kodda okundu); kart hesaplarken bu bayt için dosyadaki değeri kullanır.
- `until`, 1970'ten beri geçen saniyedir (UTC). `n` 1'den başlar ve bir cihaz için hiç yinelenmez.
- Sabitlenmiş sertifika, sunucunun gösterdiği sertifikanın bayt bayt kartta kayıtlı olanla aynı olması demektir. Adres yönlendirilmez ve bir kez kullanılır: yarıda kalan indirme için yeni iş gerekir.

1. Düğüm sırayla denetler: imza, kendi adı ve MAC adresi, yongası, `until`, `n` (son kabul edilenden büyük olmalı), boyut. Biri tutmazsa `refused`. Hepsi tutarsa `n` değerini kalıcı belleğe yazar ve `accepted` der; indirme sonradan başarısız olsa da o `n` bir daha geçmez.
2. Dosyayı sabitlenmiş sertifikayla HTTPS üzerinden boş bölüme indirir. İndirirken saniyede en çok bir, on saniyede en az bir `fetching` yazar; `done` ve `size` bayttır. Dosyanın başındaki yonga ve yonga sürümü karta uymuyorsa, uzunluk veya SHA-256 tutmuyorsa `failed`, hepsi tutuyorsa `ready` der. Bu ana kadar çalışan program da açılış bölümü de değişmez.
3. **cmd/restart** `{"v":1,"id":"c03d","load":"b21c"}` gelince, `load` hazır olan işse ve `until` geçmediyse `accepted` der; açılış bölümünü ancak şimdi değiştirir, çıkışları programın güvenli saydığı duruma alır, `status` konusuna `{"v":1,"online":false}` yazar ve yeniden başlar. Yeni açılışa kadar başka `status` yazmaz.
4. Yeni program onaysız açılır. Düğüm önce `cmd/#` konusuna abone olur, sonra `status` yazar. `status` iletisinde yeni `elf` görülünce OTCenter `cmd/confirm` `{"v":1,"id":"…","elf":"<64 hex>"}` gönderir; `elf` çalışan programınsa düğüm `accepted` der, ancak o zaman kendini onaylar ve `status` iletisini `confirmed: true` ile yeniden yazar. Zaten onaylı program da `accepted` der, çünkü OTCenter onayı görene kadar komutu yineler.
5. Açılıştan sonra üç dakikada onay gelmezse, ağa hiç bağlanamamış olsa bile, düğüm yeniden başlar ve eski programa döner: `returned: true`. Bu değer bir sonraki yüklemeye kadar kalır. Onaysız program elektrik kesilince de eskisine döner.

| `why` | Yanıt | Anlamı |
|---|---|---|
| `signature` | `refused` | imza tutmuyor, iş metni okunamıyor veya kartta anahtar yok |
| `device` | `refused` | iş başka bir kart için: ad veya MAC adresi farklı |
| `chip` | `refused`, `failed` | iş veya dosya başka bir yonga için |
| `version` | `failed` | dosya bu yonga sürümü için derlenmemiş |
| `expired` | `refused` | `until` geçti veya kart saati henüz bilmiyor |
| `replayed` | `refused` | `n` son kabul edilenden büyük değil |
| `size` | `refused`, `failed` | `size` 0 veya gelen dosyanın uzunluğu farklı |
| `space` | `refused` | program boş bölüme sığmıyor |
| `hash` | `failed` | gelen dosyanın SHA-256 değeri farklı |
| `download` | `failed` | dosya alınamadı: ağ, sertifika, adres veya 60 saniye süren duraklama |
| `busy` | `refused` | başka bir iş iniyor veya çalışan program henüz onaylanmadı |
| `load` | `refused` | `cmd/restart` hazır olmayan bir işi, `cmd/confirm` çalışmayan bir programı gösteriyor |

- `busy` imzadan önce de söylenebilir ve `n` değerini harcamaz. Hazır bekleyen iş kartı kapatmaz: kabul edilen yeni iş onun yerini alır, eskisinin `cmd/restart` komutu `load` ile reddedilir. Hazır iş, `until` geçince veya kart başka bir nedenle yeniden başlayınca düşer.
- QoS 1 bir iletiyi iki kez getirebilir. Süren veya hazır bekleyen işin `id` değerini taşıyan `cmd/load` yeni iş sayılmaz; düğüm o iş için son yanıtını yineler.
- "Yüklendi" yalnız `status.elf` yeni programa eşit **ve** `confirmed: true` olunca denir.
- ESP8266: 4. ve 5. adım yoktur, eski programa dönüş yoktur. `confirmed` her zaman `true` olur, `cmd/confirm` gönderilmez; yeni `elf` görülünce yükleme bitmiştir. Arayüz dönüş olmadığını yüklemeden önce söyler.
- ESP8266 dosyası iki programdan oluşur: başta 4 KB'lık başlatıcı, 0x1000'de asıl program; 0x1010'da dosyanın uzunluğu, 0x1014'te bütün dosyanın CRC değeri durur (`tools/elf2bin.py` 3.1.2). Arduino çekirdeği yüklerken bunları denetlemez. Bu yüzden OTCenter denetler; CRC değeri olmayan veya tutmayan dosyayı göndermez.
- Yonga numarası yetmez: ESP32-P4'ün iki ayrı kitaplığı aynı numarayı taşır. Program dosyasının en düşük ve en yüksek yonga sürümü de denetlenir: `rev` bildiren kart için OTCenter göndermeden önce, her kart için düğüm indirirken.
- Arduino çekirdeği yeni programı açılışta kendisi onaylar. Kitaplık bunu `extern "C" bool verifyRollbackLater() { return true; }` ile kapatmalıdır; `extern "C"` olmadan geri dönüş çalışmaz.
- Asılı kalan bir program ancak donanım bekçisi (watchdog) kartı yeniden başlatırsa eskisine döner; düğüm onu açar.
- Bu yolla bootloader, bölüm tablosu ve eFuse değişmez.
- `url` MQTT üzerinden gider. MQTT bağlantısı şifresizse ağı dinleyen biri dosyayı karttan önce alabilir; o zaman yükleme `download` ile biter, karta başka bir dosya giremez. Dosyada parola varsa MQTT bağlantısı da TLS olmalıdır.

OTCenter'ın uyduğu kurallar:

- Göndermeden hemen önce `status` iletisini yeniden okur. Kart bağlı değilse, programı onaysızsa, MAC adresi, yongası veya çalışan programı izin verilirken görülenden farklıysa ya da yeni program zaten çalışıyorsa hiçbir şey göndermez.
- `cmd/load` için 15 saniye yanıt, indirirken 60 saniye ilerleme bekler. `ready` diyen kart dosyayı sunucudan hiç almamışsa durur.
- `cmd/restart` gittikten sonra bağlantı kopsa da altı dakika izler ve gerekirse yeniden bağlanır; çünkü onay bekleyen bir kart olabilir. Bu sürede yeni program onaylanmazsa sonucu başarı saymaz: eski program çalışıyorsa bunu, hiçbir şey duyulmuyorsa bilmediğini söyler.

## 4. İzin listeleri

İki ayrı liste vardır; biri ötekinin iletisini gönderemez.

**İzleme sürücüsü.** Yayınlayabileceği tek kendi konumuz `otc/v1/<ad>/cmd/pins`, kalıcı bayrağı kapalı. Sınama, listenin dışındaki her konunun ve her kalıcı iletinin `Blocked` verdiğini gösterir.

**Yükleme işi.** Yalnız açıldığı tek kartın `cmd/load`, `cmd/restart` ve `cmd/confirm` konularına, 3. bölümdeki biçimde, QoS 1 ile ve kalıcı bayrağı kapalı yazar; o kartın yalnız `status` ve `reply/+` konularını dinler. İşin `device` alanı o kartın adı, `mac` alanı izin verilirken görülen kartın adresi olmalıdır. Gönderen her işlev `MaintenancePermit` ister ve yalnız açıldığı izni kabul eder. İzlemeden ayrı bir bağlantı kullanır.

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

Eşikler bizim kararımızdır, üretici sınırı değildir.

## 6. Henüz yazılmaması gerekenler

- Gömülü sunucu için sınama: A düğümü B'nin adıyla bağlanmayı ve B'nin konularına yazmayı dener, ikisi de reddedilir.
- Katılma anahtarı, düğüm sertifikası ve gömülü sunucu: kimlik düzeni kurulmadan 1883 açılmaz.
- Pine değer yazma. İstenirse ayrı bir izin ve ayrı bir konu ister.
