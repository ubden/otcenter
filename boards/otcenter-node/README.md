# OTCenter düğümü

ESP32 veya ESP8266 kartında çalışan Arduino kitaplığı. Kart OTCenter'da görünür: pinleri canlı okunur, sağlığı izlenir, ağdan yeni program yüklenir. Konuştuğu dil: [`docs/protokol/otc-dugumu.md`](../../docs/protokol/otc-dugumu.md).

*Short English part below.*

> **Durum: gerçek kartta hiç denenmedi.** Kitaplık daha Arduino çekirdeğiyle derlenmedi de. Karar veren bölüm (`src/otc`) bilgisayarda sınandı. Yongaya bağlanan bölüm (`src/esp32`, `src/esp8266`) çekirdeklerin kaynak kodu okunarak yazıldı ve onların yerine geçen sahte başlıklarla derlenip sınandı; bu, sözdizimini ve çağrı sırasını gösterir, kartta çalıştığını göstermez. İlk denemeyi makineye bağlı olmayan bir kartla yapın.

## Ne yapar, ne yapmaz?

Yapar:

- Pinlerin değerini, kartın belleğini, Wi-Fi sinyalini ve son açılış nedenini bildirir.
- OTCenter'ın imzaladığı programı indirir, denetler, boş program bölümüne yazar.
- ESP32 ailesinde yeni programı üç dakika denemeye alır; onaylanmazsa eskisine döner.
- Wi-Fi'ye ve MQTT sunucusuna yeniden bağlanır. Programınız bu sırada çalışmayı sürdürür.

Yapmaz:

- **Emniyet sağlamaz.** Acil durdurma ve koruma bu bağlantıya veya bu programa değil, donanıma kurulur.
- Dışarıdan pin yazdırmaz. Böyle bir komut yoktur; çıkışları yalnız sizin programınız yazar.
- Ağdan ayar almaz. Ad, parola ve anahtarlar programla birlikte yüklenir.
- eFuse, başlatıcı (bootloader) ve bölüm tablosu yazmaz; güvenli açılışı veya flaş şifrelemeyi açmaz.
- Parolaları gizlemez. Parolalar program dosyasının içinde açık durur; dosyayı veya kartı alan okuyabilir.

## Gerekenler

| | ESP32 ailesi | ESP8266 |
|---|---|---|
| Arduino çekirdeği | 3.3.x; başkasında derleme durur | 3.1.2 |
| Yonga | Wi-Fi'si olanlar: ESP32, S2, S3, C3, C5, C6. Tasarımda ESP32, S3 ve C3 göz önünde tutuldu | ESP8266 |
| Flaş bölümü | İki program bölümü (OTA) olan bir düzen | Dosya alanı (FS) olan bir düzen |
| Ağ | IPv4. `.local` adları çalışmaz | IPv4. `.local` adları çalışmaz |

Ağdan yükleme için ayrıca: OTCenter'da ağ erişimi açık olmalı, kart bir saat sunucusuna (NTP) ulaşmalı. Saat bilinmeden kart hiçbir yüklemeyi kabul etmez.

## Kurulum, Arduino IDE ile

1. Kitaplığı OTCenter'dan indirin: cihazın sayfasında **Program geçmişi > Kartın tanıması gerekenler > Kart kitaplığını indir**. Sonra Arduino IDE'de **Taslak > Kitaplık ekle > .ZIP kitaplığı ekle** ile bu dosyayı seçin. Kaynak kodu elinizdeyse `boards/otcenter-node` klasörünü Arduino'nun `libraries` klasörüne kopyalamak da olur (Windows'ta genellikle `Belgeler\Arduino\libraries`).
2. **Dosya > Örnekler > OTCenterNode > Basic** örneğini açın ve kendi klasörünüze kaydedin.
3. Ayar dosyasını alın: cihazı OTCenter'a ekleyin, sayfasındaki **Program geçmişi** sekmesinde **Kartın tanıması gerekenler** altından **Ayar dosyasını indir** düğmesine basın. Dosyayı `otcenter_config.h` adıyla kaydettiğiniz programın yanına koyun ve *DOLDURUN* yazan yerleri doldurun; bunlar her zaman Wi-Fi bilgileri ile kartın MQTT parolasıdır. OTCenter olmadan `src/otcenter_config.example.h` dosyasını aynı adla kopyalayıp elle doldurabilirsiniz.
4. **Araçlar** menüsünde kartınızı seçin, sonra:
   - ESP32 ailesi: **Partition Scheme** olarak iki program bölümü olan bir düzen seçin. 4 MB flaşta *Minimal SPIFFS (1.9MB APP with OTA/128KB SPIFFS)* en geniş yeri verir; *Default 4MB with spiffs* de olur (1,2 MB). Adında *No OTA* veya *Huge APP* geçenlerde ikinci bölüm yoktur.
   - ESP32-S3 ve C3, USB ucu doğrudan yongaya bağlıysa: **USB CDC On Boot: Enabled**; yoksa seri ekran boş kalır.
   - ESP8266: **Flash Size** olarak FS'si olan bir düzen, örneğin *4MB (FS:1MB OTA:~1019KB)*. Aşağıdaki "ESP8266" bölümünü de okuyun.
5. İlk yüklemeyi **kabloyla** yapın. Bölüm düzeni ve başlatıcı yalnız kabloyla yazılır; ağdan yükleme onları değiştiremez.
6. Seri ekranı 115200 hızında açın. Bir şey yanlışsa `node.problem()` nedeni söyler.

## Kurulum, arduino-cli ile

Klasör yolu örnektir. `Basic` yerine kendi programınızın klasörünü yazın.

```
arduino-cli compile --fqbn esp32:esp32:esp32:PartitionScheme=min_spiffs --library C:\OTCenter\boards\otcenter-node Basic
arduino-cli compile --fqbn esp32:esp32:esp32s3:PartitionScheme=min_spiffs,CDCOnBoot=cdc --library C:\OTCenter\boards\otcenter-node Basic
arduino-cli compile --fqbn esp32:esp32:esp32c3:PartitionScheme=min_spiffs,CDCOnBoot=cdc --library C:\OTCenter\boards\otcenter-node Basic
arduino-cli compile --fqbn esp8266:esp8266:generic:eesz=4M1M,mmu=4816H --library C:\OTCenter\boards\otcenter-node Basic
```

Kabloyla yükleme için aynı `--fqbn` ile `arduino-cli upload -p <port> --fqbn ... Basic`. `--output-dir <klasör>` derlenen `.bin` dosyasını verir. ESP32'de OTCenter'a uygulama dosyası gider (`Basic.ino.bin`); adında `merged`, `bootloader` veya `partitions` geçen dosyalar değil.

## Program nasıl yazılır?

```cpp
OtcNode node;

void setup() {
  pinMode(25, OUTPUT);
  node.input(4, "Kapı");
  node.analog(34, "Basınç");
  node.output(25, "Vana");
  node.used(21, "I2C SDA");
  node.safeState([] { node.write(25, false); });
  node.joinWifi(OTC_WIFI_NAME, OTC_WIFI_PASSWORD);
  configTime(0, 0, OTC_TIME_SERVER);
  node.begin(otcenterConfig());
}

void loop() {
  node.loop();
  // Makinenin kendi mantığı burada. Beklemeyin: delay() yerine millis() kullanın.
}
```

Örnekler: [`Basic`](examples/Basic/Basic.ino) üç pin; [`Machine`](examples/Machine/Machine.ino) ağ gidince de çalışan küçük bir makine; [`Esp8266`](examples/Esp8266/Esp8266.ino) röle kartı; [`Dolum`](examples/Dolum/Dolum.ino) ayar dosyası olmadan yazılmış kısa örnek.

- Pini program kurar (`pinMode`), kitaplık yalnız bildirir ve yönünü değiştirmez.
- Çıkışı `node.write()` ile yazın. OTCenter son yazılan değeri gösterir; `digitalWrite()` ile yazılanı göremez.
- Girişi kapalı bir pinin seviyesi bilinemez; ESP32'de böyle bir pin değersiz görünür.
- Analog pinler: ESP32 ailesinde yalnız birinci çeviriciye (ADC1) bağlı olanlar değer verir, çünkü ikincisini Wi-Fi kullanır. Klasik ESP32'de bunlar GPIO32-39'dur. Birim mV. ESP8266'da yalnız A0 vardır; değer çeviricinin adımıdır (0-1023).
- Genişletici yonganın pini veya kendi ölçümünüz: `node.external("mcp1.3", otc::Direction::Out, "Lamba")`, sonra `node.tell("mcp1.3", 1)`.
- `safeState`, OTCenter'ın istediği yeniden başlatmadan ve denemenin sonundaki dönüşten önce çağrılır. Çıkışları makine için güvenli duruma alır ve beklemez. **Elektrik kesilince, program çökünce veya bekçi kartı yeniden başlatınca çağrılmaz**; o durumlar için donanım gerekir.
- `node.isOnline()` MQTT bağlantısını, `node.hasNetwork()` ağ adresini söyler. `node.onConnection(...)` bağlantı gelip gidince çağrılır.
- `node.joinWifi()` parolayı flaşa ayrıca yazmaz. `WiFi.begin()` kullanırsanız yeniden bağlanmak size kalır.
- Kitaplık donanım bekçisini 30 saniyeye kurar. `node.loop()` o kadar süre çağrılmazsa kart yeniden başlar.

## Bir çağrı ne kadar sürer?

Bu süreler tasarım sınırıdır, kartta ölçülmedi.

| Çağrı | En çok |
|---|---|
| `input`, `output`, `write`, `tell` | 1 ms altı |
| `joinWifi` | 1 s (radyonun açılması) |
| `begin` | 200 ms; ESP8266'da 3 s (programın özetini hesaplar) |
| `loop`, her zamanki | 2 ms |
| `loop`, TLS bağlantısı kurulurken | birkaç çağrı, her biri saniyenin onda birkaçı; ESP8266'da birkaç saniye, toplam 15 s |
| `loop`, program inerken | 100 ms |
| `loop`, imza denetimi (yükleme, yeniden başlatma, onay) ve indirmenin sonu | 2 s, her biri için bir kez |
| `loop`, yeniden başlatmadan önceki son çağrı | 5 s; geri dönmez |

TLS bağlantısı yalnız açılışta değil, **her kopmadan sonra** yeniden kurulur. ESP8266'da makinenin mantığı bu saniyelerde durur. Buna dayanamayan bir makinede ESP32 kullanın veya mantığı kesmeyle (interrupt) çalıştırın.

## Program yükleme

Derlenen `.bin` dosyasını OTCenter'da cihazın **Program geçmişi** sekmesine **Dosya ekle** ile koyun; kabloyla yüklediğiniz ilk programı da ekleyin, yoksa ona dönecek dosya olmaz. Sonra yeni sürümde **Karta yükle** düğmesine basın. Mühendis yetkisi gerekir.

Kart, imzası OTCenter'ın anahtarıyla tutmayan hiçbir programı almaz; anahtar verilmemişse hiç almaz. Yeniden başlatma ve onay komutları da imzalıdır ve yalnız bir kart ile bir iş için geçer. Dosyayı yalnız belirtilen sertifikayı gösteren sunucudan indirir. İşin süresi (`until`) dolduğunda dosya hâlâ inmemişse kart indirmeyi bırakır.

Bir imza denetimi boşa gittiyse kart, o denetimin sürdüğü zamanın on katı kadar yeni denetim yapmaz ve `busy` der (tasarıma göre birkaç saniye). Böylece sahte komut yağdıran biri kartın zamanının en çok onda birini alır (bir denetim sürerken `loop()` bekler), ama o sürdükçe gerçek yüklemeyi geciktirebilir.

ESP32 ailesinde yeni program önce denemeye alınır. Üç dakikada OTCenter'dan onay gelmezse kart eskisine döner. `setup()` içinde takılan bir program da en geç 190 saniyede geri alınır. Bunun için kart, bu kitaplığın çekirdeğiyle gelen başlatıcıyla **kabloyla** bir kez yüklenmiş olmalıdır.

Yeni programda da `OTC_LOAD_KEY` ve `OTC_LOAD_CERTIFICATE` dolu olmalıdır; boşsa bir sonraki yükleme kablo ister. ESP32'de ayarlar yanlışsa kart OTCenter'a bağlanamaz, onay alamaz ve eskisine döner. ESP8266'da dönüş yoktur.

**ESP8266'da yeniden başlatma anında elektrik kesilmemelidir.** Başlatıcı yeni programı eskisinin üzerine o anda kopyalar. Kopya yarıda kalırsa ne eski ne yeni program vardır ve kart ancak kabloyla kurtulur. ESP32 ailesinde böyle bir an yoktur; program zaten kendi bölümündedir.

Son işin numarası kartın belleğinde durur ki eski bir iş tekrar yüklenemesin. Bütün flaşı silerek yüklemek (**Erase All Flash Before Sketch Upload**, ESP8266'da **Erase Flash: All Flash Contents**) bu belleği de siler; o zaman eski işlerden yalnız süreleri korur.

Kart bu numarayı okuyamazsa veya flaşına yazamazsa yükleme `storage` nedeniyle biter. Numarası okunamayan kart onay da kabul etmez; denemedeki program üç dakika sonra eskisine döner.

## Ağdaki bir saldırgana karşı

- Kendi programını yükleyemez: iş imzalıdır, dosyanın özeti işin içindedir. Bunun için OTCenter'ın anahtarı gerekir.
- Hazır bekleyen programı başlatamaz, denemedeki programı onaylayamaz: bu komutlar da imzalıdır. Ağdan kaydettiği bir komut başka bir iş, başka bir kart veya aynı programın sonraki yüklemesi için geçmez.
- MQTT bağlantısı **şifresizse** (1883) parolayı okur, kart adına yanlış pin ve sağlık bilgisi gönderir, komutları ve onayı durdurabilir; onaysız kalan program eskisine döner. Yolda alıkoyduğu veya kartın meşgul olduğu için reddettiği bir yeniden başlatma komutunu, işin süresi dolana kadar sonradan verebilir; OTCenter bunu yüklemenin sonunda söyler. Program dosyasını karttan önce indirebilir ve içindeki parolaları okuyabilir. Üretimde `OTC_BROKER_CERTIFICATE` değerini doldurun ve 8883 kullanın.
- NTP iletileri imzasızdır. Saati değiştiren biri yüklemeleri engelleyebilir veya süresi dolmuş, ama hiç kullanılmamış bir işi yeniden geçerli yapabilir. Numarası kullanılmış bir işi geçerli yapamaz.
- Bağlantıyı kesebilir. Kart bu sırada kendi mantığını çalıştırır.
- Bir kart tek bir anahtar tanır. İki OTCenter aynı kartı izleyebilir, ama yalnız anahtarı kartta olan yükleyebilir.

## Bellek

Sayılar 32 bitlik bir derlemeden ve çekirdeklerin kaynak kodundan hesaplandı; kartta ölçülmedi.

| | ESP32 ailesi | ESP8266 |
|---|---|---|
| Kitaplığın kendisi | 27 KB | 14 KB |
| En uzun ileti | 8 KB | 3 KB |
| En çok pin | 64 | 32 |
| MQTT bağlantısı, TLS ile | mbedTLS ayırır | yaklaşık 10 KB + 6 KB ikinci yığın |
| Program indirme | mbedTLS ayırır | yaklaşık 10 KB + 4 KB yazma arabelleği; ikinci yığın ortaktır |

### ESP8266

ESP8266'da **ağdan yükleme büyük programlarda belleğe sığmayabilir.** Kart bir TLS kaydını bütün olarak tutmak zorundadır; OTCenter bu yüzden kayıtlarını 4 KB ile sınırlar. İndirme toplam 20 KB'a yakın boş bellek ister, en büyük tek parça 6 KB'lık ikinci yığındır (şifreli MQTT bağlantısı açıkken 10 KB daha); kitaplık ayrıca Wi-Fi için 6 KB'ı boş bırakır. Yetmezse kart bağlantıyı açmaz, çalışmayı sürdürür, yükleme başarısız biter ve `node.problem()` belleği söyler.

Ne yapılabilir?

- **Tools > MMU** altında *16KB cache + 48KB IRAM and 2nd Heap (shared)* seçin. Kitaplık 4,4 KB'lık alıcı arabelleğini önce orada dener; o bellekte ne kadar yer kaldığı programa göre değişir.
- Kendi programınızın belleğini azaltın: `ESP.getFreeHeap()` değerini `node.begin()` sonrasında yazdırın.
- MQTT sunucusu 4 KB'dan büyük TLS kayıtları göndermemelidir. Uzun sertifika zinciri bunu aşabilir. Daha büyük bir kayıt gelirse bağlantı kapanır ve `node.problem()` bunu ve ilgili ayarın adını söyler.

Ayrıca:

- Dosya alanı şarttır: son işin numarası orada durur. Alan boşsa kitaplık biçimlendirir; içinde başka bir şey varsa dokunmaz ve yükleme almaz. O durumda bir kez **Erase Flash: All Flash Contents** ile kabloyla yükleyin.
- Kabloyla yüklemeden sonra kartı bir kez elle sıfırlayın (RST veya elektrik). Çekirdek, bunu yapmayan kartta ağdan yüklemeyi reddeder.
- Program dosyası boş alana sığmalıdır. 1 MB flaşta bu yaklaşık 470 KB'dır; şifreli bağlantısı olan bir program buna sığmayabilir.

İleri ayarlar bütün derleme için verilir (`<program>.ino.globals.h`): `OTC_MESSAGE_LIMIT` (3072-8192), `OTC_LINK_RECORD` (varsayılan 4096), `OTC_DOWNLOAD_RECORD` (varsayılan 4096). Sonuncusunu küçültmeyin: OTCenter 4 KB'lık kayıtlar gönderir ve daha küçük değerde her indirme başarısız olur.

## Lisans

Kitaplık, bu deponun lisansını taşır: **AGPL-3.0** (`LICENSE`). Proje sahibi kitaplık için başka bir karar verene kadar böyledir.

Bunun sizin için anlamı: kitaplık programınızın içine derlenir. Ortaya çıkan programı başkasına verirseniz (örneğin kartı bir makinenin içinde satarsanız) AGPL, bütün programın kaynak kodunu aynı koşullarla vermenizi ister. Programı yalnız kendi tesisinizde kullanıyorsanız dağıtım sayılmayabilir. Kapalı bir üründe kullanmadan önce proje sahibine ve bir hukukçuya sorun; bu bölüm hukuki görüş değildir.

## Klasörler

- `src/OtcNode.h`: programın eklediği tek başlık.
- `src/otc`: Arduino başlığı içermeyen, sınanan bölüm. Yongadan ne istediği `src/otc/board.h` dosyasındadır.
- `src/esp32`, `src/esp8266`, `src/chip`: yongaya bağlanan bölüm.
- `extras/test`: bilgisayardaki sınamalar, çekirdeklerin yerine geçen sahte başlıklar (`fake`) ve `host_board`, yani bu bilgisayarda çalışan bir kart.

```
powershell -File extras/test/build.ps1 -Out <depo dışında bir klasör> [-Asan] [-HostBoard] [-Seed <sayı>]
```

Visual Studio 2022 Build Tools ister, başka bir şey indirmez. `-Asan` bellek hatalarını arar, `-Seed` rastgele girdileri değiştirir.

## English

An Arduino library for ESP32 and ESP8266 boards. It reports pins and health to OTCenter over MQTT and loads signed programs over HTTPS. On the ESP32 family a program that is not confirmed within three minutes gives way to the old one; an ESP8266 has no way back. The protocol is described in `docs/protokol/otc-dugumu.md`.

**Status: never run on a real board, and not yet compiled with an Arduino core.** The portable part (`src/otc`) is tested on a computer. The chip part was written from the source code of the cores (ESP32 core 3.3.x, ESP8266 core 3.1.2) and is compiled and tested against stand-ins for their headers only.

It is no safety device, and nobody can set a pin from outside: there is no such command. Nothing here writes eFuses, the bootloader or the partition table.

To use it: download the library from the page of the board in OTCenter (*Download the board library*) and add it with *Sketch > Include Library > Add .ZIP Library*, or copy this folder into your Arduino `libraries` folder. Then open the example *Basic* and save it. Add the board in OTCenter and take the settings file from its page (*Program history*, *What the board has to know*, *Download settings file*). Put it next to the sketch as `otcenter_config.h` and fill in the places marked *FILL IN*: always the Wi-Fi details and the MQTT password of the board. Without OTCenter, copy `src/otcenter_config.example.h` under that name and fill it in by hand. Choose a partition scheme with two program slots (ESP32) or a flash size with a file system (ESP8266), and load the first time by cable. The commands for arduino-cli stand above.

Without encryption (port 1883) anybody in the network can read the password, forge the reports of the board, hold back commands, deliver a restart late or repeat one that the board was too busy for (while the job is still valid) and fetch the program file before the board does. Nobody can load a program of their own, start one that is ready or confirm one on trial: all three commands are signed with the key of OTCenter, for one board and one job. For production, set the certificate of the broker and use 8883. On an ESP8266 a power cut in the seconds after the restart, while the bootloader copies the new program, leaves neither program; only the cable helps then.

On an ESP8266 a download needs close to 20 KB of free memory, and 10 KB more while MQTT is encrypted; 6 KB have to stay free for the Wi-Fi. OTCenter keeps its TLS records at 4 KB for that. A large sketch may not have so much; the load then fails cleanly and the program runs on. All times and memory figures here are calculated, not measured.

Licence: AGPL-3.0, like the rest of the project, until the owner decides otherwise. The library becomes part of your firmware, so passing that firmware on to others obliges you to offer its whole source code under the same terms.
