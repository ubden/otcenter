# Siemens Web API (JSON-RPC, HTTPS)

**Denetim:** 2026-12-29, ikinci okuma. Yöntem adları, sürüm tablosu, istek ve yanıt alanları, hata kodları, bilet ve yedek kuralları M26 s.21-24, 31, 45-49, 97-108, 131-168, 208-212, 223-255, 281-286, 299-353 ile; eski kurallar M23 s.97-99, 176-177, 206-207, 230-231 ile; TLS sürümleri İletişim kılavuzu s.66 ile; NET (hata kodları, çalışma kipleri, yedek ve bilet kodu, test dizgeleri) ve PY (yedek aracı) kaynak kodlarıyla karşılaştırıldı. 24 JSON örneğinin hepsi ayrıştırıldı ve bayt sayıları yeniden hesaplandı. M26'daki bütün yöntem adları izinli ve yasak listelerle tek tek eşleştirildi. TIA ve S7-1200 web sayfaları yine özet aracıyla okundu.

Hedef: S7-1500 ailesi ve S7-1200 G2 için okuma ve yedek alma sürücüsü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir.

İşaretler: **[Ü]** üretici belgesi okundu · **[K]** çalışan bir uygulamanın kaynak kodu okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim ya da çıkarımım.
Kısaltmalar: **M26** = Web server işlev kılavuzu 11/2026, **M23** = aynı kılavuz 11/2023, **NET** / **PY** = Siemens'in .NET ve Python istemcileri (künyeler sonda).
Uyarı: M26 ve M23 PDF metninden okundu. `docs.tia.siemens.cloud` sayfaları ile GitHub dosyaları özet çıkaran bir okuma aracıyla okundu; oradan gelen dizgeler birebir kopya sayılmasın.

## 1. Kapsam
| Aile | Web API başlangıcı | Bu projeye yarayan kısım |
|---|---|---|
| S7-1500, ET 200SP, ET 200pro (standart, T, F), Drive Controller, Software Controller | V2.8 [Ü M26 s.131-136] | Sürüme göre aşağıdaki tablo. Yedek yöntemi Software Controller'da yok [Ü M26 s.135] |
| S7-1500R/H | V3.1 [Ü M26 s.132-136] | Çalışma kipi V4.0, yedek V4.2 |
| S7-1500V (sanal) | Belge "V3.1/V4.0" yazar, ayrımı açıklamaz [Ü M26] | Sağlık var, yedek yöntemi yok [Ü M26 s.135] |
| S7-1200 G2 | V1.0 [Ü M26] | Sağlık V1.0, kimlik ve yedek V4.1 |
| S7-1200 birinci nesil | V4.5 [T; NET README uyum tablosu V4.5'ten başlar] | Yalnız ping, oturum, değişken okuma ve syslog. **Kimlik, çalışma kipi, bilet ve yedek yok** [Ü S7-1200 V20 sayfası] |
| S7-1200 V4.4 ve öncesi, S7-300/400 | yok [B; okunan belgelerde geçmiyor] | Bu sürücü burada durur; S7 iletişimi sürücüsü kullanılır |

Yöntemlerin en düşük yazılım sürümü [Ü M26 s.132-136; V2.8–V3.1 değerleri M23 s.154-157 ile uyumlu]:

| Yöntem | S7-1500 | R/H | 1200 G2 |
|---|---|---|---|
| Api.Login, Logout, GetPermissions, Browse, Version | 2.8 | 3.1 | 1.0 |
| Api.Ping | 2.8 | 4.1 | 1.0 |
| Api.BrowseTickets, CloseTicket | 2.9 | 3.1 | 1.0 |
| Plc.ReadOperatingMode | 2.9 | 4.0 | 1.0 |
| Plc.ReadSystemTime | 3.0 | 4.1 | 1.0 |
| **Plc.CreateBackup** | **3.0** | **4.2** | **4.1** (dipnot: bölüm 7) |
| Api.GetQuantityStructures, GetAuthenticationMode | 3.1 | 3.1 | 1.0 |
| Plc.ReadModeSelectorState | 3.1 | 4.0 | 1.0 |
| Project.ReadLanguages, DiagnosticBuffer.Browse, Alarms.Browse | 3.1 | 4.1 | 1.0 |
| Failsafe.ReadParameters (yalnız F-CPU) | 3.1 | 4.0 | 1.0 |
| Plc.ReadCpuType, ReadStationName, ReadModuleName | 4.0 | 4.0 | 4.1 |
| Modules.ReadIdentificationMaintenance, ReadLeds; Project.ReadInformation; Plc.ReadMemoryInformation, ReadRuntimeInformation | 4.1 | 4.1 | 4.1 |
| Modules.Browse, ReadStatus; Plc.ReadLoadMemoryInformation | 4.1 | 4.2 | 4.1 |
| `checksums` alanı (Project.ReadInformation içinde) | 4.2 | 4.2 | 4.2 |

**Projede ayarlı sürüm de belirleyicidir:** kullanıcı yönetimi ve sistem sayfaları CPU'nun değil, STEP 7 projesinin sürümüne göre davranır [Ü M26 s.22, 147]; yöntem kümesinin de böyle daraldığı tahmindir [B]. Bu yüzden sürücü sürüme değil `Api.Browse` yanıtına bakar: listede olmayan yöntem çağrılmaz, `Unsupported` döner.

**Taşıma.** Yalnız HTTPS, TCP 443; HTTP üzerinden Web API yok [Ü M26 s.21-27]. TLS: S7-1500 V2.0–V2.8 yalnız 1.2; V2.9'dan ve G2 V1.0'dan başlayarak 1.2 ve 1.3 [Ü İletişim kılavuzu 11/2026, bölüm 6.6, s.66]. IPv6 V4.2'den beri; yedek alma IPv6 ile olur, geri yükleme olmaz [Ü M26 s.107].

**Cihazda açılması gerekenler** [Ü M26 s.21-50]: (1) CPU özelliklerinde web sunucusu etkin (varsayılan kapalı); (2) kullanılacak PROFINET arabirimi için web erişimi etkin; (3) yetkili kullanıcı: V3.0'a kadar "Web server > User management", V3.1'den itibaren "Security settings > Users and roles". Bunlar donanım yapılandırmasıdır; yüklenmesi STOP gerektirir. Sürücü bunları açamaz, kullanıcıya söyler.

**Bağlantı ve oturum.** Web sunucusu için iki bağlantı ayrılmıştır, fazlası reddedilebilir [Ü M26 s.22]. Eşzamanlı istek sınırı `Api.GetQuantityStructures` ile okunur (örnek değer 4). Öneri [B]: cihaz başına bir bağlantı, yedek sırasında en çok iki.
Oturum sınırı [Ü M26 s.143]: 1510–1513: 50; 1514–1516: 100; 1517/1518/1516T: 200; G2: 30; S7-1200 birinci nesil: 50 [Ü].

## 2. Çerçeve
İkili çerçeve ve bayt sırası yoktur; gövde UTF-8 JSON'dur.

### 2.1 JSON-RPC isteği
| Alan | Değer | Kaynak |
|---|---|---|
| İstek satırı | `POST /api/jsonrpc HTTP/1.1` | [Ü M26 s.137, 139] |
| `Content-Type` | `application/json` | [Ü] |
| `X-Auth-Token` | Api.Login'den gelen 28 karakterlik belirteç; oturum gerektirmeyen yöntemlerde boş bırakılabilir | [Ü M26 s.144-146] |
| `jsonrpc` | `"2.0"` | [Ü] |
| `method` | Büyük-küçük harf dahil tam ad | [Ü] |
| `id` | Sayı ya da dizge; **her zaman gönder** | [Ü] sayı, [K] dizge |
| `params` | Nesne; parametre yoksa alanı yazma | [Ü örnekler] |

- Gövde sınırı: V3.0'a kadar 64 KB, V3.1'den itibaren 128 KB [Ü M26 s.137]. `Content-Length` değerini gerçek bayt sayısından hesapla: kılavuzun oturum açma örneğindeki 92 yanlıştır, yazdığı gövde 103 bayttır (hesaplandı).
- `id` yoksa yanıt gelmez; sorgu yöntemleri hiçbir şey yapmaz, komut yöntemleri yine çalışır [Ü M26 s.137].
- Toplu istek: JSON dizisi; sırayla işlenir, her öğe kendi `result` ya da `error` alanını taşır [Ü M26 s.137, 142]. Tek öğelik dizi de geçerlidir ve yanıt dizi olur.
- Keep-Alive bu uçta V4.1'den beri var; öncesinde her istek yeni bağlantı açar [Ü M26]. İstemci iki durumu da kabul etmeli.

### 2.2 JSON-RPC yanıtı
| Alan | Kural |
|---|---|
| HTTP durumu | 200 beklenir; NET yalnız 200 ve 201'i başarı sayar [K]. Bilinen diğer kodlar: 400, 401, 403, 404, 408, 500, 502, 503, 504 [Ü M26 s.31, web sayfaları için] |
| Uzunluk | Örnek yanıt `Transfer-Encoding: chunked` [Ü M26 s.139]; `Content-Length` olduğunu varsayma |
| `id` | İstektekiyle aynı; toplu yanıtta eşleştirme `id` ile yapılır |
| `result` | Yönteme göre dizge, sayı, mantıksal, dizi ya da nesne |
| `error.code`, `error.message` | Karar yalnız sayısal koda göre verilir; metin değişebilir [Ü M26 s.137-138] |

Alan sırası serbesttir, yeni alanlar eklenebilir: bilinmeyen alan hata değildir [Ü M26 s.137]. Zamanlar ISO 8601, UTC, kesir 9 haneye kadar; `date_created` saat dilimi farkı taşıyabilir (`-05:00`) [Ü M26 s.167]. Sağlama değerleri onaltılık **dizgedir**, sayıya çevrilmez.

### 2.3 Bilet ucu (yedeğin indirilmesi)
| Alan | Değer | Kaynak |
|---|---|---|
| İstek | `GET /api/ticket?id=<bilet>`; indirmede V3.0'dan beri GET, öncesinde yalnız POST | [Ü M26 s.162-163] |
| `X-Auth-Token` | V3.0'dan beri gerekmez | [Ü M26 s.162] |
| Yanıt | 200 ve dosya gövdesi | [Ü M26 s.162] |
| `Content-Disposition` | `filename`; V4.0'dan beri ayrıca `filename*=UTF-8''…` | [Ü M26 s.163] |

Bilet tek kullanımlıktır; ikinci kez istenmez, yeni bilet alınır. Oturum başına en çok 4 bilet, türe göre ek sınır vardır [Ü M26 s.161-162]. NET indirmeyi boş gövdeli POST ile, PY GET ile yapar [K]. **Sürücü yalnız GET kullanmalı:** aynı uca POST, geri yüklemenin yükleme yoludur. Yedek yöntemi zaten V3.0'dan önce olmadığından GET her zaman vardır. İki istemci de bileti adrese kodlamadan yazar (`+` ve `=` olduğu gibi kalır) [K]; sürücü de öyle yapar.

### 2.4 Hata kodları
Kaynak: M26'daki yöntem tabloları ve NET `ApiErrorCode.cs`; fark varsa yazıldı.

| Kod | Anlam | Sürücü sonucu (öneri [B]) |
|---|---|---|
| 1 | İç hata | Bir kez yinele, sonra hata |
| 2 | Yetki yok ya da belirteç geçersiz | Bir kez yeniden oturum aç; yine 2 ise `Protected` |
| 3 | Sistem meşgul | Bekle, yinele |
| 4 | Oturum ya da bilet kaynağı kalmadı | `Precondition`; sık yineleme |
| 6 / 105 | Oturum kipi desteklenmiyor / merkezi kullanıcı sunucusuna (UMC) ulaşılamıyor | Yapılandırma ya da altyapı hatası |
| 7 | Ortak CPU'ya (R/H) erişilemiyor | Uyarı |
| 100 | Oturum açma başarısız ya da deneme koruması etkin | **Yineleme**; bölüm 6 |
| 101 | Belirteç zaten oturumlu | Önce Api.Logout |
| 102 | Parola süresi dolmuş | Kullanıcıya bildir; sürücü değiştirmez |
| 400 | Bilet yok ya da bu oturuma ait değil | Bileti kapanmış say |
| 1000 / 1001 | Yedekleme / geri yükleme sürüyor | `Precondition` |
| 1004 | CPU STOP'ta değil; V4.1'e kadar | `Precondition`: STOP gerekir |
| 1006 | Kip uygun değil; V4.2'den itibaren. Yalnız M26'da var, NET listesinde yok | `Precondition` |
| 1100–1103 | hwid geçersiz / I&M dizini geçersiz / okunamıyor / desteklenmiyor | Alanı boş bırak |
| -32600, -32602, -32700 | Geçersiz istek / parametre / JSON | Sürücü hatası |
| -32601 | Yöntem yok; yalnız NET'te [K] | `Unsupported` |

## 3. İşlevler
### 3.0 Oturum
1. `Api.Browse` (yetkisiz): yöntem kümesi. `Api.Ping` (yetkisiz): CPU kimliği; CPU her yeniden başladığında değişir, yani yeniden başlamayı ele verir [Ü M26 s.159].
2. `Api.Login`: `user`, `password`; `mode` yazılmazsa `local` sayılır; UMC kullanıcısı dışında alanı gönderme [B]. V3.1'den itibaren `Api.GetAuthenticationMode` geçerli kipleri verir (`static`, `local`, `umc`, `disabled`) [Ü M26 s.145, 154]. **`disabled` = erişim denetimi kapalı: `Anonymous` CPU'da tam yetkilidir** [Ü M26 s.49, 154]; o cihazda yazmayı engelleyen tek şey bizim izin listemizdir. Kullanıcıya güvenlik uyarısı olarak gösterilir. Parolasız kullanıcı adı V3.0'a kadar `Everybody`, sonra `Anonymous`; parola `""` [Ü M26 s.146-147].
3. `Api.GetPermissions`: yetki adları. Gerekenler: `read_diagnostics` (sağlık, kimlik, sağlama), `backup_plc` (yedek) [Ü M26 s.149-150]. Kullanıcıya **yalnız bu iki yetkisi olan ayrı bir hesap** önerilir; `change_operating_mode`, `restore_plc`, `write_value`, `write_file`, `update_firmware` görülürse "hesap gereğinden yetkili" uyarısı verilir [B].
4. Oturum 120 sn çağrısız kalınca kapanır [Ü M26 s.142]; belirteç bölümü 2–2,5 dk der [Ü M26 s.146]. 120 sn'yi esas al. Süreyi **yalnız belirteçle** yapılan çağrı uzatır; belirteçsiz ping uzatmaz.
5. İş bitince `Api.Logout`; her durumda `true` döner [Ü M26 s.149].

**Kayıt kirliliği:** V3.0'a kadar her başarılı ve başarısız oturum açma tanı arabelleğine yazılır; V3.1'den itibaren syslog arabelleğine [Ü M26 s.144]. Her yoklamada oturum açmak eski CPU'da gerçek arıza kayıtlarını arabellekten dışarı iter [B]. Bu yüzden V3.0 ve öncesinde oturum açık tutulmalı ya da yoklama seyrek olmalı.

**Sertifika:** Varsayılan olarak STEP 7'nin ürettiği kendinden imzalı sertifika; proje CA'sı ile imzalı da olabilir [Ü M26 s.24-40]. Doğrulamayı kapatma. Öneri [B]: ilk bağlantıda SHA-256 parmak izini operatöre göster ve sabitle, değişirse dur. Sertifika proje değişmeden de yenilenebilir (V3.0/V3.1'den beri GDS ile) [Ü M26], değişiklik tek başına saldırı kanıtı değildir. `Api.GetCertificateUrl` CA sertifikasının göreli yolunu, yoksa boş dizge verir [Ü M26 s.159]; bu yol aynı bağlantıdan geldiği için güven kaynağı değildir [B].

### 3.1 Kimlik
| Sürüm | Okunabilen | Yöntem |
|---|---|---|
| V4.1+ (G2 V4.1+) | Sipariş no, seri no, donanım ve yazılım sürümü | `Modules.ReadIdentificationMaintenance` `{"hwid":49,"number":0,"type":"actual"}` [Ü M26 s.333-336] |
| V4.0+ (G2 V4.1+) | Ürün adı, sipariş no, istasyon ve modül adı | `Plc.ReadCpuType`, `ReadStationName`, `ReadModuleName`; yetki istemez [Ü M26 s.303-304] |
| S7-1500 V2.8–V3.1, G2 V1.0, S7-1200 birinci nesil | **Kimlik yöntemi yok** | Burada dur; alanları boş bırak |

- CPU'nun hwid değeri 49'dur; LED yöntemleri R/H dışındaki CPU'larda yalnız bu değeri kabul eder [Ü M26 s.341-342]. R/H'de `plc_1` **her zaman** 65149, `plc_2` 65349 [Ü M26 s.348]. V4.1'den itibaren yine de doğrula, iki adımda: `Modules.Browse` parametresiz çağrılınca yalnız kök düğümler gelir ve CPU aralarında **yoktur**; `subtype` = `central_device` olan düğümün hwid değeriyle (örnekte 32) `{"hwid":32,"mode":"children"}` çağrılır, `children` içinde `subtype` = `cpu` aranır [Ü M26 s.316-320].
- **R/H'de `redundancy_id` (1 ya da 2) isteyen yöntemler:** `Plc.ReadOperatingMode`, `ReadModeSelectorState`, `ReadModuleName`, `ReadLoadMemoryInformation`. Öbür CPU'larda alan hiç gönderilmez, yoksa -32602 [Ü M26 s.223-227, 304-305]. V3.1'de `ReadOperatingMode` için bu alan belgede yoktu [Ü M23 s.206].
- Yazılım sürümü `software_revision`: tablo ve NET testleri `type, major, minor, patch`; aynı kılavuzun örneği `functional/bugfix/internal` adlarını kullanır. İkisini de kabul et. Dizgelerin sonunda boşluk olabilir; kırp [K].
- Sürüm okunamıyorsa yöntem kümesinden **alt sınır** çıkar (tablodan çıkarım): `Modules.UpdateFirmware` varsa en az V4.2; `Plc.ReadCpuType` varsa V4.0; `Alarms.Browse` varsa V3.1; `Plc.CreateBackup` varsa V3.0; `Api.BrowseTickets` varsa V2.9 (S7-1500 standart/F sütunu). `Identity.firmware` alanına yazma, `extra` içinde "en az" olarak ver.

### 3.2 Sağlık
| Yöntem | Yanıt | Not |
|---|---|---|
| `Plc.ReadOperatingMode` | Tek dizge | `read_diagnostics`; R/H'de `redundancy_id` (3.1) [Ü M26 s.223-224] |
| `Plc.ReadModeSelectorState` | `mode_selector`: `run`, `stop`, `no_switch`, `unknown` | [Ü M26 s.226] |
| `Plc.ReadSystemTime` | `timestamp` (UTC) | Yetki istemez; saat farkı ölçütü [Ü M26 s.227] |
| `Modules.ReadStatus` | `status.own`, `status.subordinate` (isteğe bağlı), `messages[].text` | `hwid` zorunlu; `language` verilmezse metin gelmez. `own`: `good`, `deactivated`, `maintenance_required`, `maintenance_demanded`, `error`, `not_reachable`, `unknown`, `io_not_available`. **`own` = `good` CPU'nun çalıştığını göstermez**: kılavuz örneğinde CPU STOP'tayken de `good` [Ü M26 s.337-339] |
| `Modules.ReadLeds` | `leds[]`: `type`, `status`, `colors`, `period` | `status`: `off`, `on`, `flashing`, `unknown`; LED sönükse `colors` ve `period` yok [Ü M26 s.342-344] |
| `DiagnosticBuffer.Browse` | `entries[]`, `last_modified`, `count_current`, `count_max` | `language` zorunlu; `count` varsayılan 50, 0 = yalnız durum [Ü M26 s.249-252] |
| `Alarms.Browse` | `entries[]`, `last_modified`, `count_current`, `count_max` | `language` zorunlu; `count` varsayılan **50**: `count_current` daha büyükse liste eksiktir, `count` yükseltilir (örnekte `count_max` 5000). `status` = `outgoing` olan kayıt bitmiş ama onay bekleyen alarmdır, **etkin sayılmaz** [Ü M26 s.237-241] |
| `Project.ReadLanguages` | `languages[].language`, V4.0'dan beri `active` | Dil listesi boş olabilir. V4.0'dan beri etkin olmayan diller de gelir: yalnız `active: true` olanı kullan ya da `{"mode":"active"}` gönder [Ü M26 s.234-236] |
| `Plc.ReadMemoryInformation`, `ReadLoadMemoryInformation`, `ReadRuntimeInformation` | Boş/toplam bayt, kart yaşlanması, çevrim süresi | Alanların çoğu isteğe bağlı [Ü M26 s.305-312] |

`RunMode` eşlemesi: `run`, `run_redundant`, `run_syncup` → Run; `stop`, `stop_self_init`, `stop_fwupdate` → Stop; `startup` → Startup; `hold` → Pause; `syncup`, `remote_unknown`, `unknown` ve tanınmayan her değer → Unknown, ham dizge `extra`ya. V3.1'e kadar yalnız `stop`, `startup`, `run`, `hold`, `unknown` belgeli [Ü M23 s.206]; `stop_fwupdate` yalnız NET'te [K].

Tanı ve alarm kayıtlarında **önem derecesi alanı yoktur**; `Fault` uydurma. Öneri [B]: tanı arabelleği kaydı Info, etkin (`incoming`) alarm Warning, `own` = `error` Fault, `maintenance_required` ve `maintenance_demanded` Warning. Ucuz yoklama: `count: 0` ile `last_modified` oku, değiştiyse kayıtları iste. Dil geçersizse metin yerine sayısal kimlik gelir; `event.textlist_id` ve `text_id` her zaman saklanmalı. Etkin alarmın kodu `alarm.` ve okunduğu gibi `alarm_number`'dır; numara metnin başında da yazar (`Alarm 37: …`). Alarm listesi okunamazsa ya da eksikse görünmeyen alarm bitmiş sayılmaz: `alarm.` ile başlayan bütün kodlar açık kalır. Sürücü bunun için bir şey aklında tutmaz, bu yüzden OTCenter yeniden başladığında da geçerlidir. `own` tek sözcüktür: `error` bakım gereğini gizler, `not_reachable` ya da `unknown` da hatanın bittiğini göstermez.
V2.8'de sağlık yöntemi yok (yalnız erişilebilirlik); S7-1200 birinci nesilde de yok: burada dur.

### 3.3 Değişiklik izi
| Durum | İz | Güven |
|---|---|---|
| V4.2+ | `Project.ReadInformation` → `checksums.plc_program_standard_blocks` ve `checksums.text_lists`; yüklenen blokların ve metin listelerinin TIA Portal'da hesaplanan 64 bit sağlaması, TIA'daki CPU özellikleriyle aynı [Ü M26 s.313] | Exact, **yalnız standart bloklar ve metin listeleri için** |
| F-CPU, V3.1+ | `Failsafe.ReadParameters` `{"hwid":49}` → `parameters.collective_signature` (8 onaltılık hane), `parameters.last_f_program_modification` [Ü M26 s.301-302]. **Güvenlik kipi etkin değilse `parameters` hiç gelmez**: boş iz üretme, `Unsupported` dön | Exact, yalnız F programı için |
| S7-1500 ve G2 V4.1 ve öncesi, S7-1200 birinci nesil | Standart program için belgelenmiş sağlama **yok** | `Unsupported` (F-CPU'da üstteki F izi yine okunur) |

- F blokları standart sağlamanın dışındadır [Ü M26 s.313]; F-CPU'da iki iz `parts` içinde birlikte tutulur, yoksa F değişikliği görünmez. V4.1'den önce `Modules.Browse` olmadığından F-CPU için 49 doğrudan kullanılır (3.1); 1100 dönerse dur.
- V4.2+ F-CPU'da güvenlik kipi kapalıysa yalnız standart sağlamalar kalır. İzin `method` metni F programının kapsanmadığını söyler; iki farklı yöntemin izi birbiriyle karşılaştırılmaz.
- Donanım yapılandırmasının kapsandığı yazmıyor. Arayüzde "program değişmedi" yerine "program bloklarının sağlaması değişmedi" denmeli.
- `checksums` yoksa (V4.1, NET testindeki bir yanıtta da yok [K]) boş iz üretme, `Unsupported` dön.
- `PlcProgram.Browse` (`{"mode":"children","type":["code_blocks"]}`, `read_value`) yalnız blok adı, numarası ve türünü verir [Ü M26 s.208-212]: tarih ve sağlama yok, blok içeriği değişse de aynı kalır. İz olarak kullanma.
- Yedek dosyasının özeti de iz değildir: kalıcı veriler ve zaman bilgisi değiştikçe değişir [B].

### 3.4 Program okuma (yedek)
Kaynak program bu yolla okunamaz. Alınan şey, düzenlenemeyen [Ü M23 s.99] ve geri yüklemede imzası denetlenen [Ü M26 s.285] bir **cihaz görüntüsüdür** (`DeviceImage`). Yüklemeden geri okuma için Web API yöntemi yoktur.

**Gereken kip:**

| Cihaz | Kip | Kaynak |
|---|---|---|
| S7-1500 V3.0–V4.1 | STOP; değilse 1004 | [Ü M26 s.282, M23 s.230] |
| S7-1500 V4.2+ | STOP ya da RUN | [Ü M26 s.282; TIA V21.1 yenilikler sayfası doğrular] |
| R/H V4.2+ | STOP ya da RUN-Solo; RUN-Redundant'ta olmaz | [Ü M26 s.104, 282] |
| S7-1200 G2 V4.1 | STOP | [Ü M26 s.282] |
| S7-1200 G2 V4.2+ | M26 ayrım yapmadan RUN'a izin verir; TIA V21.1 sayfası RUN yedeğini yalnız S7-1500 için sayar | **Açık**; `requires_stop: None` |
| S7-1200 birinci nesil | Web API'de yok. Web *sayfası* "Online backup" STOP ister [Ü] | Otomatik yedek yok, operatöre yönerge ver |

**Çalışan CPU'ya etkisi.** Web API CPU'yu kendiliğinden durdurmaz; uygun kipte değilse hata döner [Ü M26 s.282]. Bilet STOP'ta alındıysa CPU RUN'a geçemez [Ü M26 s.282]; M23'teki adım sırasına göre RUN, bilet **kapatıldıktan sonra** verilir [Ü M23 s.230]. RUN'da alınan yedeğin çevrim süresine etkisi ve kalıcı verinin tutarlılığı belgelerde yok.

**Sıra** [Ü M26 s.282]:
1. `Plc.ReadOperatingMode` ve `Api.GetPermissions` ile ön denetim. CPU RUN'daysa yalnızca S7-1500 (sipariş numarası 6ES75…) V4.2 ve sonrasında ve bağlantı ayarında `backup_in_run` açıksa sürdür, değilse dur. **Sürücü kipi asla değiştirmez.** Takvim yalnızca RUN'daki CPU'yu yedekler: STOP'ta alınan bilet CPU'yu orada tutar ve başında kimse yoktur.
2. CPU STOP'taysa operatöre yedek süresince RUN'a geçilemeyeceğini söyle, onay al.
3. `Plc.CreateBackup` (parametresiz) → bilet dizgesi. Ardından `Plc.ReadOperatingMode` bir kez daha okunur: anahtar 1. adımdan sonra çevrildiyse V4.2+ yedeği RUN'da başlatmış olur. Kip ilk okunanla aynı değilse indirme yapılmaz, bilet kapatılır.
4. `GET /api/ticket?id=…` → gövdeyi geçici dosyaya akıt, SHA-256 hesapla. 3 sn'lik istek süresi burada kullanılmaz; hareketsizlik süresi kullan.
5. İndirme sürerken ayrı bağlantıdan yaklaşık 60 sn'de bir belirteçle `Api.BrowseTickets` çağır: hem ilerleme hem oturumu canlı tutma. Makine bu sırada durduğu için bir saatten uzun süren indirme bırakılır [B].
6. `Api.BrowseTickets` `{"id":…}` → `state` `completed` olmalı; `created`, `active`, `failed` başarı değildir [K; Ü M26 s.166]. Yanıttaki ilk bilet alınmaz, **kendi biletimizin kimliği** aranır (PY aracı ilk bileti alır [K]). `data.bytes_processed` varsa alınan bayt sayısıyla karşılaştır. Dosya eldeyken gelen 1 ya da 3 yanıtı yedeği düşürmez, yeniden sorulur.
7. **Her durumda** (hata, iptal, kapanma) `Api.CloseTicket`. Yalnız `true` [Ü M26 s.168] ya da 400 kapandı demektir. 3 dönerse kısa bekleyip yinele [K]. Kapatılamazsa operatörü uyar: CPU RUN'a geçemiyor olabilir.

**Dosyanın içinde** [Ü M23 s.98-99]: yükleme belleği kartının tüm içeriği (yapılandırma, program, reçeteler, DataLog'lar, diğer dosyalar), kalıcı DB alanları, bellek bitleri, sayaç ve zamanlayıcılar, ön panel ayarları, dinamik IP bilgisi, çalışma saati sayaçları, kalıcı eksen algılayıcı verisi.
**İçinde değil:** tanı arabelleği, saat [Ü M23 s.98-99]; gizli PLC yapılandırma verisini koruyan parola [Ü TIA V20 "Creating a backup of a device"]; düzenlenebilir proje. `missing` listesine bunlar yazılır.
Dosya adı UTC zaman, modül adı, proje adı ve F-CPU'da F imzasını taşır [Ü M26 s.282]; örnek uzantı `.s7pbkp` [Ü M23 s.99]. Başlıktan gelen adı dosya yolu olarak kullanma [B].
Uyum: web sunucusundan alınan yedek STEP 7 ile geri yüklenemez [Ü M23 s.97]. `restorable` açıklamasında "yalnız web sunucusu yoluyla" denmeli.

### 3.5 Giriş ve çıkışlar
**Sürücü okumaz; `read_io` `Unsupported` döner.** Nedeni adresleme:

- `PlcProgram.Read` (`read_value` yetkisi; istek `{"var":"\"MotorSpeed\""}`, `mode` `simple` ya da `raw`) yalnız **projedeki adı** alır. Kılavuz iki biçim sayar: etiket tablosundaki ad ve veri bloğundaki ad [Ü M26 s.207, 214-215]. `%I0.0` ya da `%IW64` gibi mutlak adres belgelenmemiştir; denenmesi önerilmez.
- Bir adın hangi klemense ait olduğunu yalnız `PlcProgram.Browse` söyler: etiketlerde `area` (`I`, `Q`, `M` …) ve `address` (belgedeki örnek `%MW43`) alanı vardır [Ü M26 s.208-211]. Bu yöntem 5. bölümde bilerek engellidir. Ad kullanıcıya sorulup okunsaydı, okunanın gerçekten giriş ya da çıkış olduğu denetlenemezdi.
- Etikette "Accessible from HMI/OPC UA/Web API" seçili olmalıdır [Ü M26 s.208]; seçili olmayanlar görünmez, liste eksik kalabilir.
- Web API'nin zorlanmış (force) değerleri bildirdiğine dair bir şey bulunamadı.

İleride istenirse yol [B]: `PlcProgram.Browse` `{"mode":"children","type":["tags"]}`, yalnız `area` = `I` ya da `Q` olanlar, sonra aynı adlarla toplu `PlcProgram.Read`. Bunun için önce 5. bölümdeki karar değişmeli ve hesaba `read_value` yetkisi verilmelidir; bu yetki veri bloklarını da okutur. Bugün klemens durumu S7 iletişimi sürücüsüyle okunur.

Kaynak: M26, bölüm 7.9, https://support.industry.siemens.com/cs/attachments/109977246/s71500_webserver_function_manual_en-US_en-US.pdf

## 4. Örnek çerçeveler
`→` istek, `←` yanıt gövdesi. "Zarf elle kuruldu": `result` içeriği kaynaktan, `jsonrpc`/`id` sarmalı benden.

```
# Oturum açma — [Ü M26 s.139-140]; PDF satır sonunda bölünen dizgeler birleştirildi
→ [{"jsonrpc":"2.0","method":"Api.Login","params":{"user":"User1","password":"SecurePassword"},"id":999}]
← [{"jsonrpc":"2.0","id":999,"result":{"token":"Sy8pe3VNv86rTMldzFBsYzmw12Lg"}}]
# Yöntem listesi, V2.8 — [Ü M23 s.176-177]; istek birebir (gövde 48 bayt), yanıtın zarfı elle kuruldu
→ [{"jsonrpc":"2.0","method":"Api.Browse","id":1}]
← [{"jsonrpc":"2.0","id":1,"result":[{"name":"Api.Browse"},{"name":"Api.GetCertificateUrl"},{"name":"Api.GetPermissions"},{"name":"Api.Login"},{"name":"Api.Logout"},{"name":"Api.Ping"},{"name":"Api.Version"},{"name":"PlcProgram.Browse"},{"name":"PlcProgram.Read"},{"name":"PlcProgram.Write"}]}]
# Ping — yanıt [Ü M26 s.140], istek elle kuruldu
→ {"jsonrpc":"2.0","method":"Api.Ping","id":1}
← {"jsonrpc":"2.0","id":1,"result":"ZWlmbnJwZmplb3Nwd2l1Y3N3dWE="}
# Çalışma kipi — yanıt [K NET ResponseStrings], istek elle kuruldu
→ {"jsonrpc":"2.0","method":"Plc.ReadOperatingMode","id":"i9zb7voq"}
← {"jsonrpc":"2.0","id":"i9zb7voq","result":"run"}
# Kimlik (I&M0) — parametre [Ü M26 s.334], sonuç [K NET ResponseStrings]; istek zarfı elle kuruldu
→ {"jsonrpc":"2.0","method":"Modules.ReadIdentificationMaintenance","params":{"hwid":49,"number":0,"type":"actual"},"id":5}
← {"jsonrpc":"2.0","id":5,"result":{"data":{"manufacturer_id":42,"order_number":"6ES7 518-3AT10-0AB0 ","serial_number":"10S C-521E1fFj24","hardware_revision":0,"software_revision":{"type":"V","major":4,"minor":1,"patch":0},"revision_counter":0,"profile_id":0,"profile_specific_type":0,"im_version":{"major":1,"minor":1},"im_supported":14}}}
# Sağlama, V4.2 — sonuç [Ü M26 s.313-314]; zarf elle kuruldu
→ {"jsonrpc":"2.0","method":"Project.ReadInformation","id":6}
← {"jsonrpc":"2.0","id":6,"result":{"project_name":"Project1_V18","versions":[{"source":"tia_portal","version":"V18 SP1"}],"checksums":{"plc_program_standard_blocks":"832D8F54E2493502","text_lists":"BCF2E5BD213F876D"}}}
# Tanı arabelleği, yalnız durum — sonuç [Ü M26 s.251]; zarf elle kuruldu
→ {"jsonrpc":"2.0","method":"DiagnosticBuffer.Browse","params":{"language":"en-US","count":0},"id":7}
← {"jsonrpc":"2.0","id":7,"result":{"last_modified":"2012-04-23T18:25:43.514678521Z","count_current":1234,"count_max":3200}}
# Yedek — bilet dizgesi [Ü M26 s.281], bilet yanıtının biçimi [Ü M26 s.167]; değerler ve zarflar elle kuruldu
→ {"jsonrpc":"2.0","method":"Plc.CreateBackup","id":8}
← {"jsonrpc":"2.0","id":8,"result":"NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0"}
→ GET /api/ticket?id=NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0 HTTP/1.1
← HTTP/1.1 200 OK  (Content-Disposition: attachment; filename="…"  + dosya gövdesi)
→ {"jsonrpc":"2.0","method":"Api.BrowseTickets","params":{"id":"NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0"},"id":9}
← {"jsonrpc":"2.0","id":9,"result":{"max_tickets":4,"tickets":[{"id":"NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0","date_created":"2026-01-15T08:00:00Z","provider":"Plc.CreateBackup","state":"completed","data":{"bytes_processed":1048576}}]}}
→ {"jsonrpc":"2.0","method":"Api.CloseTicket","params":{"id":"NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0"},"id":10}
← {"jsonrpc":"2.0","id":10,"result":true}
# Hatalar — ilk ikisi [K NET ResponseStrings]; son ikisi elle kuruldu (kod ve metin M26 s.282)
← {"jsonrpc":"2.0","id":"j8higif","error":{"code":2,"message":"Permission denied"}}
← {"jsonrpc":"2.0","id":"a36jhe04","error":{"code":100,"message":"Login Failed"}}
← {"jsonrpc":"2.0","id":8,"error":{"code":1004,"message":"PLC not in STOP"}}
← {"jsonrpc":"2.0","id":8,"error":{"code":1006,"message":"Wrong operating mode"}}
```

## 5. İzinli komutlar
Denetim, gövde gönderilmeden önce ve **toplu isteğin her öğesi için** tam ad eşitliğiyle yapılır; önek karşılaştırması yapılmaz (`Plc.Read…` ile `Plc.Request…` yan yanadır).

| İzinli | Yan etki |
|---|---|
| Api.Browse, Api.Version, Api.Ping, Api.GetCertificateUrl, Api.GetAuthenticationMode, Api.GetQuantityStructures | Yok; belirteç verilirse oturum süresini uzatır |
| Api.Login | Oturum kaynağı tutar; güvenlik kaydı yazar (3.0). Yanlış parola deneme korumasını tetikleyebilir |
| Api.GetPermissions | Oturum süresini uzatır |
| (izin listesine **alınmadı**) Api.GetSessionInfo, Api.GetPasswordPolicy, Plc.ReadTimeSettings, Failsafe.ReadRuntimeGroups, Modules.ReadParameters, Communication.Read…, Technology.…, Redundancy.ReadSyncupProgress | Belgeye göre yalnız okur, ama sürücü kullanmaz: engelli kalır |
| Api.Logout | Yalnız kendi oturumunu kapatır |
| Plc.ReadOperatingMode, ReadModeSelectorState, ReadSystemTime, ReadCpuType, ReadStationName, ReadModuleName, ReadLoadMemoryInformation, ReadMemoryInformation, ReadRuntimeInformation | Yok |
| Project.ReadLanguages, Project.ReadInformation, Failsafe.ReadParameters | Yok |
| Modules.Browse, ReadIdentificationMaintenance, ReadStatus, ReadLeds | Yok |
| DiagnosticBuffer.Browse, Alarms.Browse | Yok; 3 (meşgul) dönebilir |
| Redundancy.ReadSystemInformation, ReadSystemState | Yok (yalnız R/H) |
| **Plc.CreateBackup** | **Etkisiz değil:** bilet açar; CPU STOP'taysa RUN'a geçişi engeller. İzleme döngüsünde değil, yalnız açık yedek işinde |
| `GET /api/ticket?id=` | Bileti harcar. Yalnız bu işin `Plc.CreateBackup` çağrısından gelen bilet için |
| Api.BrowseTickets | Yok; oturum süresini uzatır |
| Api.CloseTicket | Yalnız kendi biletini siler; başka biletin kimliğiyle çağrılmaz |

**Asla gönderilmez** (engel testi bunların her birini denemeli):

| Komşu | Etki |
|---|---|
| Plc.RequestChangeOperatingMode, Redundancy.RequestChangeSystemState | CPU'yu ya da R/H sistemini durdurur, başlatır |
| Plc.RestoreBackup | Yükleme belleğini siler ve üzerine yazar |
| `POST /api/ticket` | Yükleme yolu |
| Modules.UpdateFirmware, Modules.FlashLeds | Yazılım günceller / LED yakıp söndürür |
| PlcProgram.Write, Plc.SetSystemTime, Plc.SetTimeSettings | Değişken yazar / saati değiştirir |
| Files.Create, Rename, Delete, CreateDirectory, DeleteDirectory | Karttaki dosyaları değiştirir |
| DataLogs.DownloadAndClear | İndirir **ve siler** |
| Alarms.Acknowledge, Api.ChangePassword | Alarm onaylar / parola değiştirir |
| WebApp.* ve WebServer.* içindeki Create, Delete, Rename, Set, Change yöntemleri | Web içeriğini ve ayarlarını değiştirir |

Listede olmayan her ad da engellenir. Bilerek dışarıda bırakılanlar: Files.Browse/Download, Syslog.Browse, Modules.DownloadServiceData (tüm kullanıcılar için tek bilet), PlcProgram.Browse/Read/DownloadProfilingData.
Ayrıca `/api/jsonrpc` ve `/api/ticket` dışında hiçbir yol istenmez. **Eski "Online backup" web sayfası çalışan CPU'yu bir onaydan sonra STOP'a alır ve sonra kendiliğinden RUN'a döndürmez** [Ü M23 s.98]; S7-1200 birinci nesilde de aynı soru gelir [Ü S7-1200 "Online backup" sayfası]. Operatöre verilen yönergede bu açıkça yazılmalı.
**PY'nin yedek aracı örnek alınmasın:** `--force` ile çalıştırılınca CPU'nun kipine bakmadan `Plc.RequestChangeOperatingMode` ile STOP gönderir [K].

## 6. Korumalı cihaz
| Belirti | Anlam | Bildirim |
|---|---|---|
| 443 kapalı ya da zaman aşımı | Web sunucusu kapalı, arabirimde izin yok ya da ağ engeli | Erişilemiyor; `Protected` **değil** |
| `Api.Login` → 100 | Ad/parola yanlış, kullanıcı etkin değil ya da deneme koruması etkin; ayırt edilemez [Ü M26 s.149] | `Protected`; otomatik yineleme yok, kimlik bilgisi değişene kadar bekle |
| `Api.Login` → 2 ya da HTTP 401/403 | Belgede yok; oturum açma reddi sayılır [B] | 100 gibi: `Protected`, otomatik yineleme yok |
| `Api.Login` → 102 | Parola süresi dolmuş | `Protected`; değiştirmek operatörün işi |
| `has_no_permissions: true` | Kullanıcının web yetkisi yok [Ü M26 s.147] | `Protected` |
| Yöntem → 2, yeni oturumda da 2 | Yetki eksik | `Protected`; eksik yetkinin adını yaz (`backup_plc`, `read_diagnostics`) |

`Api.Browse` yetkiye göre süzülmez [Ü M23 s.177]: yöntemin listede olması iznin olduğu anlamına gelmez. Know-how korumasının Web API'de nasıl göründüğü okunan sayfalarda yok; yedek dosyası zaten açılmaz ve sürücü içeriğini yorumlamaz. Parola, koruma ya da kilit aşma yolu aranmaz.

## 7. Emin olunmayanlar
1. **G2 V4.2'de RUN'da yedek:** M26 genel ifadeyle izin veriyor, TIA V21.1 sayfası yalnız S7-1500 ailesi için yazıyor. Cihazda doğrulanmalı.
2. **G2 V4.1 dipnotu:** M26 s.135, yedek yöntemlerinin "birinci nesil" 1216/1217 CPU'larında desteklenmediğini söyler. M26 s.22 G2 1216/1217'yi V4.0 ile, 1212/1214'ü V4.1 ile başlattığından ilk G2 1216/1217 sürümü (V4.0) kastediliyor olabilir [B]. `Api.Browse` sonucuna bak.
3. **RUN yedeğinin yükü ve tutarlılığı** hiçbir belgede yok. "Çalışmayı etkilemez" denmemeli.
4. **Açık kalan bilet:** Sürücü çökerse STOP'taki CPU'nun RUN kilidi ne zaman kalkar? Oturum bitince ya da `Api.Logout` ile biletin de silindiği belgede yazmaz; biletin ömrü de bulunamadı. Benzetici kötü durumu alır: bilet, kapatılana kadar kalır.
5. **Süresi dolmuş belirteç** için kod 2 döndüğü NET'teki açıklamadan [K]; HTTP 401 de olabilir. Tekil isteklerde JSON-RPC hatasının HTTP 200 ile geldiği varsayımdır [B].
6. **-32601** yalnız NET'te geçer. Eski sürümün bilinmeyen yönteme yanıtı kılavuzda yok; bu yüzden önce `Api.Browse`.
7. `Api.GetQuantityStructures` alan adları: tablo `webapi_max_…`, kılavuz örneği `max_` olmadan. NET testi `max_` biçimini kullanır. İkisini de kabul et.
8. `bytes_processed` alanının yedek biletinde de dolduğu genel nottan çıkarıldı; yedeğe özgü alan adları belgede yok.
9. **Birinci nesil S7-1200:** başlangıç sürümü V4.5 yalnız NET uyum tablosundan ve üçüncü taraf özetinden. Yöntem kümesi tek sayfadan.
10. Sağlamanın yorum ya da yalnız başlangıç değeri değişikliğine tepkisi bilinmiyor. Donanım yapılandırması değişikliğini göstermediği varsayılmalı.
11. Yedek içeriği listesi M23'ten (V3.1 dönemi); M26 yeni web sayfasında bu listeyi yinelemiyor. V4.x'te değişmiş olabilir.
12. CM/CP üzerinden yedek: M23 s.97 eski web sayfası için olmaz der, M26 kısıtı yalnız geri yükleme için yazar. CPU'nun kendi arabirimini kullan.
13. Sürüm tablosunun R/H sütunu PDF metninde yer yer kaymış; Api.Ping ve Communication.* satırları kesin değil.
14. CPU erişim düzeyinin ("tam koruma" gibi) Web API yetkilerine etkisi M26'da açıklanmıyor.
15. `Failsafe.ReadParameters` tablosu imzayı "4 sayılık bayt dizisi" diye anlatır, bütün örnekler 8 haneli onaltılık dizgedir. Dizge bekle, başka tür gelirse ham sakla.
16. `Alarms.Browse` içindeki `last_modified` hem "son değişiklik" hem "son okumadan beri" diye anlatılmış; yoklama ölçütü olarak tek başına kullanma.
17. R/H'de yedek: M26 s.282 "RUN-Solo" der, s.104 web sayfası için yalnız "RUN" yazar.

**Yazıldı, simülatörde denendi:** Plc.RestoreBackup (Ek A), yalnız `Writer` tarafında · S7-1500 V4.2'de RUN yedeği, başta kapalı bir ayarla; ayarın açıklaması çevrim süresine etkinin bilinmediğini söyler.
**Henüz yazılmaması gerekenler:** Modules.UpdateFirmware · R/H'de yedek alma · S7-1200 G2 V4.2'de RUN'da yedek (cihaz görülene kadar STOP şartı aranır) · `disabled` kipinde kendiliğinden `Anonymous` oturumu · sürümün yöntem kümesinden tahmin edilip `Identity.firmware` alanına yazılması.

## Ek A. Plc.RestoreBackup — yalnız yazma modülü
**İzleme sürücüsünde bulunmaz.** Kod `siemens_web/restore.rs` dosyasında, `SiemensWebWriter` içindedir; onaysız ve bakım izni olmadan çalışmaz.

Koşullar [Ü M26 s.283-286]: CPU STOP'ta; `restore_plc` yetkisi, F-CPU'da ayrıca `failsafe_admin`; CPU'nun **kendi IPv4 arabirimi** (CM/CP, sanal CP, IPv6 ve R/H sistem IP'si olmaz). `password` parametresi her zaman zorunludur: oturumu açan kullanıcının parolası, parolasız kullanıcıda `""`.
Ek hata kodları: 5 kart yazmaya karşı korumalı; 1003 bu arabirimden olmaz; 1004 STOP'ta değil; 1005 kimlik doğrulanamadı.

| Adım | Ne olur | CPU | Silinen |
|---|---|---|---|
| 1 | Önce mevcut durumun yedeği alınır [öneri Ü M23 s.97] | — | — |
| 2 | Login → `Plc.RestoreBackup` → bilet (`waiting`) | STOP | — |
| 3 | `POST /api/ticket?id=` ile dosya; CPU önce başlığı ve imzayı denetler (`ongoing`) | STOP | — |
| 3a | Geçersizse `failed_invalid` (M23'te `failed`) | STOP | Hiçbir şey |
| 4 | Geçerliyse 3 sn sonra yeniden başlar (`rebooting_format`) | **1. yeniden başlama** | **Yükleme belleği biçimlendirilir: program ve yapılandırma gider** |
| 5 | Web sunucusu kısıtlı kipte açılır; `Api.Ping` ile beklenir | Programsız | — |
| 6 | Yeniden Login (**aynı** kullanıcı, `mode` `local` ya da yok) → ikinci bilet → dosya baştan yüklenir | Programsız | — |
| 7 | 3 sn sonra yeniden başlar (`rebooting`) | **2. yeniden başlama** | Proje etkinleşir |
| 8 | Yedekteki projenin kullanıcılarıyla yeni Login; doğrulama | Kip ayrıca denetlenir | — |

- Geri dönüşü olmayan nokta 4. adımdır. 4 ile 7 arasında kesilirse CPU programsız kalır; işlem son kullanıcıyla yeniden başlatılabilir ya da TIA Portal'dan yükleme yapılır [Ü M26 s.107, 286].
- Diğer hata durumları: `failed_failsafe`, `failed_wrong_interface`, `failed` [Ü M26 s.285]. JSON alan adı `restore_state` yalnız NET kodunda görülür [K]; kılavuzda ad yok.
- Mutlak kodlayıcılı eksenlerde geri yüklemeden sonra konum gerçek konumla uyuşmaz; yeniden referanslama gerekir [Ü M23 s.99].
- Bilet durumu saniyede bir okunur. Yeniden başlarken Login ve BrowseTickets yanıt vermez [Ü M26 s.285]. NET kısıtlı kipi `Api.Browse` içinde `Plc.CreateBackup` olmamasından anlar, yeniden başlama için 3 dk bekler [K].
- Yedekteki proje başka IP, sertifika ya da kapalı web sunucusu içerebilir; sonrasında cihaza ulaşılamayabilir [Ü S7-1200 "Online backup" sayfası; S7-1500 için çıkarım].
- **Kodun kararları:** CPU'yu ne STOP'a ne RUN'a alır; F-CPU ve R/H sistemine yazmaz. İkinci yarı üç kez denenir. Yarıda kalan iş, CPU `Plc.RestoreBackup` sunup `Plc.CreateBackup` sunmuyorsa "programsız bekliyor" sayılır; sağlık denetimi bunu arıza olarak gösterir ve yeni geri yükleme kaldığı yerden sürer. İlk yeniden başlamadan sonra başka bir sertifika görülürse parola gönderilmez, iş durur ve sertifikanın SHA-256 değeri kullanıcıya gösterilir.
- **Doğrulama:** Her yedek dosyası farklı olduğu için dosya yeniden okunmaz (yeniden okumak CPU'yu STOP'ta tutardı). Sürümle birlikte saklanan program sağlamaları (V4.2 ve sonrası) geri yüklemeden sonraki sağlamalarla karşılaştırılır. Daha eski yazılımda sonuç "karşılaştırılamadı" olarak kalır.
- **Gerçek CPU'da görülmesi gerekenler:** kısıtlı kipte hangi sertifikanın sunulduğu, ikinci yeniden başlamadan sonra CPU'nun hangi kipte kaldığı, büyük projede yeniden başlamanın kaç dakika sürdüğü.
- PY'nin komut satırı geri yükleme aracı dosyayı yazma kipinde açar ve yedeği siler; `--force` ile CPU'ya STOP gönderir [K]; örnek alınmasın.

## Kaynaklar
- **M26** — Siemens, *Web server*, Function Manual, 11/2026, A5E53797648-AC: https://support.industry.siemens.com/cs/attachments/109977246/s71500_webserver_function_manual_en-US_en-US.pdf
- **M23** — Siemens, *S7-1500 Web server*, Function Manual, 11/2023, A5E03484625-AK: https://support.industry.siemens.com/cs/attachments/59193560/s71500_webserver_function_manual_en-US_en-US.pdf
- Siemens, *Communication*, Function Manual, 11/2026, A5E03735815-AP: https://support.industry.siemens.com/cs/attachments/59192925/s71500_communication_function_manual_en-US_en-US.pdf
- S7-1200 V20, Web API: https://docs.tia.siemens.cloud/r/simatic_s7_1200_manual_collection_enus_20/web-server/user-defined-web-pages/web-api
- S7-1200 V20, Online backup: https://docs.tia.siemens.cloud/r/simatic_s7_1200_manual_collection_enus_20/web-server/standard-web-pages/online-backup
- TIA V20, Creating a backup of a device: https://docs.tia.siemens.cloud/r/en-us/v20/creating-a-backup-of-an-s7-cpu/backing-up-s7-1200-and-s7-1500-cpus-s7-1200-s7-1500-s7-1500t/creating-a-backup-of-a-device-s7-1200-s7-1500
- TIA V21.1, SIMATIC controllers (yenilikler): https://docs.tia.siemens.cloud/r/en-us/v21.1/what-s-new-in-tia-portal/what-s-new-in-tia-portal-v21.1/simatic-controllers
- **NET** — https://github.com/siemens/simatic-s7-webserver-api (MIT, Siemens AG): README, `docs/`, `ApiErrorCode.cs`, `ApiPlcOperatingMode.cs`, `ApiBackupHandler.cs`, `ApiTicketHandler.cs`, `ResponseStrings.cs`
- **PY** — https://github.com/siemens/python-simatic-s7-webserver-api (LICENSE.md var, metni okunmadı): `plc.py`, `ticket.py`, `cli/backuprestore.py`
- V4.5 özeti [T]: https://devicebase.net/en/siemens-s7-1200/updates/cpu-firmware-improvements-and-new-features/166
