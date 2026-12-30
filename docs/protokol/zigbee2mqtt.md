# Zigbee cihazları: Zigbee2MQTT üzerinden, yalnız okuyarak

Hedef: Zigbee2MQTT kurulumunu ve arkasındaki Zigbee cihazlarını var olan MQTT bölümüyle okuyan sürücü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda, gerçek kurulumda ve gerçek MQTT sunucusunda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir, `simulated` için `otc-sim` sınaması gerekir.

Okunan sürüm: **Zigbee2MQTT 2.14.4** (2026-12-01, `11eb3b11`), içinde **zigbee-herdsman 11.3.0** ve zigbee-herdsman-converters 26.139.0. Eski sürüm farkları 1.42.0, 2.0.0 ve 2.4.0 kaynağından. Zigbee2MQTT GPL-3.0'dır: yalnız davranışı okundu, kod alınmadı.

İşaretler: **[Ü]** Zigbee2MQTT'nin ya da anılan ürünün belgesi · **[K]** kaynak kod okundu, çalıştırılmadı · **[T]** topluluk · **[B]** kaynaksız bilgi ya da çıkarım · **Karar** OTCenter'ın kendi seçimi, üretici kuralı değil.
Kısaltmalar: **Z2M** Zigbee2MQTT, **ZH** zigbee-herdsman, `<t>` ana konu (`mqtt.base_topic`, varsayılan `zigbee2mqtt`), `<ad>` cihazın görünen adı (`friendly_name`), koordinatör = Zigbee çubuğu.
Örneklerdeki adres ve değerler uydurmadır.

## 1. Kapsam

| Soru | Kısa yanıt |
|---|---|
| Sürücü ne gönderir | Tek ileti: `<t>/bridge/request/backup`. Yalnız yedek alınırken |
| Ne dinler | `bridge/state`, `bridge/info`, `bridge/devices`, `bridge/health`, seçilen cihazların `<ad>` ve `<ad>/availability` konusu |
| Program okunur mu | Zigbee cihazında program yoktur; yedek, kurulumun `data` klasörüdür |
| Yedek ağı durdurur mu | Kaynak koda göre hayır; ölçülmedi (6.3) |
| Yedek her çubukta tam mı | **Hayır.** Çubuk desteklemiyorsa Z2M yine "ok" der, eksik olduğunu söylemez (6.3) |
| Yedek gizli mi | **Evet.** Ağ anahtarı ve parolalar açık yazılıdır (8) |
| Geri yükleme | OTCenter yapmaz, yalnız yol gösterir (7) |
| Az konuşan cihaz bozuk mu | Kanıt olmadan söylenmez (4) |

İki sürücü düşünülür: kurulumun kendisi (`zigbee2mqtt`) ve arkasındaki tek cihaz (`zigbee-device`). Zigbee cihazının IP adresi yoktur.

## 2. Konular

### 2.1 Kalıcılık ve sıklık

| Konu | Kalıcı | QoS | Ne zaman |
|---|---|---|---|
| `bridge/state` | evet | 1 | bağlanınca, düzgün kapanınca, kopunca vasiyet [K mqtt.ts] |
| `bridge/info` | evet [K; belge söylemez] | 0 | başlangıç ve her ayar, ad, cihaz, eşleştirme değişikliği |
| `bridge/devices` | evet [Ü][K] | 0 | başlangıç; katılma, ayrılma, tanıma (interview), duyuru, ad, silme, raporlama değişikliği |
| `bridge/groups` | evet | 0 | başlangıç; grup değişikliği |
| `bridge/health` | evet | 1 | `health.interval` dakikada bir, varsayılan 10; **ilki bir tam aralık sonra** [K health.ts]. 2.5.0'dan beri vardır, 2.4.0'da yoktur [K] |
| `bridge/event` | hayır | 0 | `device_joined`, `device_interview`, `device_leave`, `device_announce` [Ü] |
| `bridge/logging` | hayır | 0 | `debug` dışındaki her günlük satırı [Ü][K] |
| `bridge/response/…` | hayır | 0 | bir isteğe yanıt |
| `<ad>` | **varsayılan hayır** | 0 | cihaz veri gönderince; ayrıca Z2M açılırken saklı durum bir kez [Ü][K] |
| `<ad>/availability` | evet | 1 | yalnız erişilebilirlik açıksa ve değişince [Ü][K] |
| `bridge/definitions`, `bridge/converters`, `bridge/extensions` | evet | 0 | başlangıç ve değişiklik. **Hiç abone olunmaz**: ilki çok büyüktür, öteki ikisi program kodu taşır [K] |

Sonuçları:

- Bağlandıktan sonra bir cihazın değeri saatlerce gelmeyebilir. Bu "değer henüz yok" demektir, 0 ya da arıza değildir. Cihazın (ya da `device_options` ile hepsinin) `retain: true` ayarı bunu değiştirir [Ü].
- `mqtt.force_disable_retain: true` bütün kalıcı bayrakları kapatır [Ü][K]. O zaman bağlanınca hiçbir köprü konusu gelmez. Bazı bulut MQTT hizmetleri de kalıcı ileti saklamaz. Sonuç: "liste gelmedi", "cihaz yok" değil.
- Z2M her bağlanıştan 2 saniye sonra kalıcı iletilerini yeniden yazar; `bridge/info` daha önce sunucudan geri gelirse yazmaz [K mqtt.ts]. `retain: true` olan cihazların değerleri de bunların arasındadır. Aynı ileti bir daha gelebilir; olay sayılmaz, cihazın konuştuğunu göstermez ve `last_seen` taşımıyorsa duran bir uyarıyı bitirmez (4.3).
- **`<ad>` iletisi cihazın konuştuğunu kanıtlamaz.** Z2M açılırken saklı durumu yayınlar (`cache_state_send_on_startup`), `optimistic` açıkken de komuttan sonra cihazdan yanıt beklemeden durum yazar [Ü][K]. Kanıt sırası 4.3'tedir.

### 2.2 İki yazım biçimi

| Sürüm | `bridge/state`, `<ad>/availability` |
|---|---|
| 1.x, varsayılan (`advanced.legacy_availability_payload: true`) | düz metin `online` / `offline` [K 1.42.0] |
| 1.x, ayar kapalı | `{"state":"online"}` |
| 2.0.0 ve sonrası | her zaman `{"state":"online"}` / `{"state":"offline"}` [Ü][T #24198] |

Okuyucu ikisini de kabul eder; başka her şey "okunamadı"dır, "offline" değildir.

2.0.0 ile kalkanlar: `permit_join_timeout` (yerine `permit_join_end`), süresiz eşleştirme, eski `bridge/config/…` ve `bridge/log` konuları [T #24198]. `interview_state` 2.3.0 ile geldi; daha eskide yalnız `interviewing` ve `interview_completed` vardır [T #27163].

### 2.3 Durum iletisi

```json
{"battery":87,"contact":true,"linkquality":112,"temperature":21.4,"voltage":2985,"last_seen":"2026-12-29T13:20:00.000Z"}
```

- `cache_state` (varsayılan açık) ile her ileti bilinen bütün değerleri taşır; kapalıysa yalnız gelenleri [Ü]. Sürücü değerleri özellik özellik birleştirir ve her birinin duyulma zamanını ayrı tutar.
- `advanced.output`: `json` (varsayılan), `attribute` (`<ad>/<özellik>` konuları), `attribute_and_json` [Ü]. **Karar:** `attribute` desteklenmez; ayar `bridge/info` içinden okunur ve nedeni söylenir.
- `mqtt.include_device_information` açıksa `device` adlı bir nesne eklenir [Ü]; değer değildir. `filtered_attributes`, `debounce`, `throttle` değerleri gizleyebilir ya da geciktirebilir [Ü].
- **Boş ileti** değer değil silmedir: ad değişince ya da cihaz silinince Z2M eski `<ad>` konusuna boş kalıcı ileti yazar [K bridge.ts]. Erişilebilirlik açıksa ad değişince eski `<ad>/availability` konusunu da boşaltır, silmede boşaltmaz [K availability.ts].

### 2.4 Ana konu ve adlar

- Ana konu kurulumdan kuruluma değişir. Belge izin verilen biçimi yazmaz; `/` içerebileceği varsayılır [B].
- **Arama:** `+/bridge/state` yalnız tek düzeyli ana konuyu bulur. Çok düzeyli ana konu elle girilir. `…/bridge/state` yazan başka yazılım olabilir; bu yüzden ancak `<t>/bridge/info` içinde metin `version` ve nesne `coordinator` görülünce "Zigbee2MQTT" denir. **Karar.**
- **Aynı cihaz iki ana konunun arkasında görünebilir:** ana konu değişmişse eskisinin kalıcı iletileri sunucuda durur; sunucuya yazabilen biri de listeyi kendi konusuna kopyalayabilir. Hangisinin doğru olduğu iletiden anlaşılmaz. **Karar:** ikisi de ana konusuyla birlikte gösterilir, kişi seçer. Başında ya da sonunda boşluk, içinde görünmeyen karakter olan ana konu kabul edilmez; başka bir konuya benzetilmiş olabilir.
- Z2M'in ad kuralı [K utils.ts]: boş olamaz; `/` ile başlayıp bitemez; denetim karakteri, `+` ve `#` olamaz; `/` ve rakamla bitemez. Belgeye göre `/left` gibi uç nokta adıyla da bitmez [Ü].
- **`/`, boşluk ve ASCII dışı harf serbesttir**: `salon/priz 2`, `Kapı_Sensörü`. Var olan `permit.rs` içindeki `is_level()` boşluğu ve `/` işaretini reddeder; bu adlar için ayrı denetim gerekir.
- Varsayılan ad IEEE adresidir. Koordinatörün adı her zaman `Coordinator`'dır [K].
- **Köprü konusuna benzeyen ad yasak değildir** [K]. `bridge/info` adlı bir cihaz köprü bilgisinin üstüne yazar; `mutfak/availability` adlı bir cihaz `mutfak` cihazının erişilebilirliğiyle çakışır. **Karar:** `bridge` ya da `bridge/…` adlı cihaza abone olunmaz, nedeni söylenir. Köprü iletileri biçimiyle de denetlenir: `info` nesne ve `version` metni, `devices` dizi, erişilebilirlik yalnız iki kabul edilen biçim.
- Adlar dışarıdan gelir. Sürücü abone olmadan önce yukarıdaki kuralı kendisi uygular; `+` ya da `#` taşıyan ad aboneliği genişletir.
- **Kimlik IEEE adresidir, ad değildir.** Ad her seferinde `bridge/devices` içinden bulunur. Ad değişince eski konu bırakılır, yenisine geçilir; cihaz kaybolmaz.

### 2.5 Büyüklük

| Konu | Boy |
|---|---|
| `bridge/info` | yalnız ayar şeması 48,5 KB [K]; ileti her zaman 8 KB'ın çok üstünde |
| `bridge/devices` | arayüzün örnek verisinde yaklaşık 19 cihaz 178 KB, girintili yazımla [K]. Sıkışık yazımda cihaz başına 4–6 KB tahmin edilir [B] |
| 1 MiB sınırı | yaklaşık 150–250 cihazda aşılabilir [B]. Belge büyük ağlarda paket sınırının aşıldığını yazar [Ü sorun giderme] |

Var olan koda etkisi 11. bölümdedir: bugünkü sınırlarla bu iki konu okunamaz.

## 3. Kimlik

### 3.1 Kurulum: `bridge/info`

```json
{"version":"2.14.4","commit":"11eb3b11",
 "zigbee_herdsman":{"version":"11.3.0"},"zigbee_herdsman_converters":{"version":"26.139.0"},
 "os":{"version":"Linux - 6.12","node_version":"v24.1.0","cpus":"ARM (x4)","memory_mb":3906},
 "mqtt":{"version":4,"server":"mqtt://localhost:1883"},
 "coordinator":{"ieee_address":"0x00124b0012345678","type":"zStack3x0",
   "meta":{"transportrev":2,"product":1,"majorrel":2,"minorrel":7,"maintrel":1,"revision":"20210319"}},
 "network":{"channel":11,"pan_id":6754,"extended_pan_id":"0x00124b0012345678"},
 "log_level":"info","permit_join":false,"restart_required":false,
 "config":{"availability":{"enabled":false},"advanced":{"last_seen":"disable","output":"json"}},
 "config_schema":{}}
```

| Alan | Tür | Not |
|---|---|---|
| `version`, `commit` | metin | `commit` bilinmiyorsa `unknown` olabilir [K] |
| `coordinator.ieee_address` | metin `0x` + 16 onaltılık | kurulumun asıl kimliği |
| `coordinator.type` | metin | `zStack3x0` gibi; `EmberZNet`; `ConBee/RaspBee`, `ConBee2/RaspBee2`, `ConBee3` [K ZH] |
| `coordinator.meta` | nesne, **çubuğa göre değişir** | Z-Stack: sayılar ve `revision`. Ember: `ezsp`, `major`, `minor`, `patch`, `build`, `revision` ("7.4.0 [GA]" gibi) [K ZH] |
| `network.channel`, `network.pan_id` | sayı | |
| `network.extended_pan_id` | metin; belge örneğinde dizi [Ü] | ikisi de kabul edilir |
| `permit_join` | evet/hayır | |
| `permit_join_end` | sayı, milisaniye (1970'ten beri) | Z2M bilgisayarının saatiyle [K ZH controller.ts]; eşleştirme kapalıyken yoktur |
| `restart_required` | evet/hayır | |
| `config` | nesne | ayarların tamamı, üç sır çıkarılmış |

**Karar, alan eşlemesi:** `model` "Zigbee2MQTT", `firmware` = `version`, `serial` = koordinatör IEEE adresi; `extra` içinde koordinatör türü, `meta.revision` (metin ya da sayı olabilir), kanal, PAN. Üretici alanı boş kalır.

### 3.2 `bridge/info` içindeki sırlar

- **Z2M'in yayından önce çıkardığı üç alan** [K, 2.0.0 ve 2.14.4 aynı]: `advanced.network_key`, `mqtt.password`, `frontend.auth_token`.
- **Yerinde kalan ve gizli olabilecek alanlar** [K][B]: `mqtt.user`; içine ad ve parola yazılmış `mqtt.server`; bilinmeyen eklenti ayarları. Sertifika **yolları** görünür, içerikleri görünmez.
- Üst düzeydeki `mqtt.server` da aynı adresi taşır. Adres gösterilmeden önce `://` ile `@` arası çıkarılır; `?` işaretinden sonrası da gizlenir, çünkü orada bir anahtar durabilir.
- Varsayılan ağ anahtarı herkesçe bilinir (belgede yazılıdır) [Ü]. Anahtar gizlendiği için OTCenter bir kurulumun varsayılanı kullanıp kullanmadığını **bu konudan söyleyemez**; söylemeye çalışmaz.

### 3.3 Cihaz: `bridge/devices` öğesi

```json
{"ieee_address":"0x00158d0001020304","type":"EndDevice","network_address":21034,
 "friendly_name":"kapı/pano 1","description":"Kompresör odası","supported":true,"disabled":false,
 "manufacturer":"LUMI","model_id":"lumi.sensor_magnet.aq2","power_source":"Battery",
 "software_build_id":"3000-0001","date_code":"20161128",
 "interview_state":"SUCCESSFUL","interviewing":false,"interview_completed":true,
 "definition":{"source":"native","vendor":"Aqara","model":"MCCGQ11LM",
   "description":"Door and window sensor","supports_ota":false,"options":[],
   "exposes":[{"type":"binary","name":"contact","label":"Contact","property":"contact","access":1,"value_on":false,"value_off":true}]},
 "endpoints":{"1":{"bindings":[],"configured_reportings":[],"scenes":[],"clusters":{"input":["genBasic"],"output":[]}}}}
```

| Alan | Değerler ve tuzak |
|---|---|
| `type` | `Coordinator`, `Router`, `EndDevice`, `GreenPower`, `Unknown` [K]. **Koordinatör de listededir**; cihaz sayısına katılmaz |
| `network_address` | sayı; yeniden katılınca değişir, kimlik değildir |
| `supported` | tanım yoksa ya da Z2M'in kendi ürettiği tanımsa `false` [K]. Koordinatörde belge ile kod çelişir: bakılmaz |
| `definition` | desteklenmeyen cihazda boş (`null`) olabilir. `vendor` ve `model` buradan; `manufacturer` ve `model_id` cihazın kendi sözüdür |
| `power_source` | `Battery`, `Mains (single phase)`, `Mains (3 phase)`, `DC Source`, `Emergency mains …`, `Unknown`; yok olabilir [K] |
| `software_build_id`, `date_code` | yok olabilir |
| `interview_state` | `PENDING`, `IN_PROGRESS`, `SUCCESSFUL`, `FAILED` [K, 2.3.0+]; yoksa eski iki alana bakılır |
| `disabled` | cihaz yok sayılmaz: iletileri yine yayınlanır, yalnız yoklanmaz ve ayarlanmaz [K] |

- Bu listede **`last_seen` yoktur** [K].
- `definition.source` değeri `native`, `external` ya da `generated` olabilir [K].

**Karar, alan eşlemesi:** `vendor` = `definition.vendor`, yoksa `manufacturer`; `order_code` = `definition.model`; `model` = `definition.description`, yoksa `model_id`; `serial` = IEEE; `firmware` = `software_build_id`; `name` = `friendly_name`; `extra` içinde tür, ağ adresi, besleme, `date_code`. Yok olan alan boş kalır.

### 3.4 Değişiklik izi

**Karar:** parmak izi, 8. bölümdeki sırsız metnin özetidir: sürüm, koordinatör türü ve yazılımı, sırsız ayarlar, IEEE'ye göre sıralı cihaz listesi (IEEE, ad, üretici, model, yazılım, `disabled`). Ağ adresi, tanıma durumu, eşleştirme, `restart_required`, sayaçlar ve son görülme **girmez**; yoksa her gün "değişti" denir. Güven düzeyi `Confidence::Hint`.

## 4. Sağlık

### 4.1 Kurulum

| Bulgu | Düzey | Dayanak |
|---|---|---|
| Kendi MQTT bağlantımız yok | bilinmiyor; cihaz başına alarm yok, tek alarm | var olan `trouble.rs` |
| `bridge/state` `offline` | bağlantı yok | vasiyet ya da düzgün kapanış; ikisi ayırt edilemez [K] |
| `bridge/state` hiç gelmedi | bilinmiyor | kalıcılık kapalı, yetki yok ya da ana konu yanlış olabilir |
| `restart_required: true` | bilgi | "ayar değişti, yeniden başlatılınca geçerli" |
| `permit_join: true` | bilgi; beş dakikadan uzun açıksa uyarı | 2.x bir açışta en çok 254 saniye izin verir [K ZH]; 1.x sürekli açık kalabilir |
| Z2M'in `offline` dediği cihazlar | uyarı, **her cihaz için ayrı kod** (`zigbee.unreachable.<ieee>`): biri dönerken öbürü gizli kalmasın | yalnız erişilebilirlik açıksa; hakkında ileti gelmeyen cihaz "bakılamadı" sayılır, uyarısı kalkmaz |
| `interview_state` `FAILED`, ya da bir saatten uzun `PENDING` / `IN_PROGRESS` | uyarı, her cihaz için ayrı kod | süre dolana kadar aynı kodla bilgi: OTCenter yeniden bağlanınca saat baştan başlar, ama takılmış tanıma bitmiş olmaz |
| `supported: false` cihaz (koordinatör hariç) | bilgi, tek bulgu | |
| `bridge/health.mqtt.queued` sürekli artıyor | bilgi | [B] |

Eşikler bizim kararımızdır, üretici sınırı değildir. Süreler OTCenter'ın saatiyle, ilk **canlı** görülmeden başlar; `permit_join_end` bizim saatimizle karşılaştırılmaz.

**Kalıcı "online" bugünü kanıtlamaz.** MQTT sunucusu vasiyeti yazamadan kapandıysa eski `online` yıllarca durabilir [B]. **Karar:** kurulum ancak abonelikten **sonra** canlı bir ileti gelirse "çalışıyor" sayılır. En güvenilir işaret `bridge/health`'tir: `config.health.interval` × 2 + 1 dakika içinde gelmeli. Gelmedikçe metin "Zigbee2MQTT çevrimiçi yazmış, ama şu anda canlı ileti duyulmuyor" olur. 2.5.0'dan eski sürümde bu konu yoktur; orada herhangi bir canlı ileti sayılır, yokluğu bulgu değildir. Bir cihazın canlı iletisi de kurulumun çalıştığını gösterir.

Kurulum canlı değilken **cihaz için de hüküm verilmez**: sunucudaki `last_seen` cihazın sabah konuştuğunu söyler, kurulumun öğlen durduğunu söylemez. Süre aşılmışsa giriş ve çıkış değerleri de gösterilmez.

```json
{"response_time":1798550400000,"os":{"load_average":[0.1,0.2,0.2],"memory_used_mb":812.4,"memory_percent":20.9},
 "process":{"uptime_sec":86412,"memory_used_mb":148.2,"memory_percent":3.8},
 "mqtt":{"connected":true,"queued":0,"received":120,"published":5230},
 "devices":{"0x00158d0001020304":{"messages":96,"messages_per_sec":0.0011,"leave_count":0,"network_address_changes":0}}}
```
`response_time` milisaniyedir. Windows'ta `load_average` hep sıfırdır; ölçü olarak gösterilmez [K].

### 4.2 Erişilebilirlik

- **Varsayılan kapalıdır** (`availability.enabled: false`) [Ü][K].
- Etkin cihaz (pille beslenmeyen yönlendirici ya da besleme türü pil dışı bilinen cihaz): 10 dakika sessizlikten sonra Z2M kendisi yoklar, yanıt yoksa `offline`. Edilgen cihaz (pilli ya da bilinmeyen): hiç yoklanmaz, **1500 dakika (25 saat)** sessizlikten sonra `offline` [Ü][K].
- Cihaz başına `availability: true`, `false` ya da `{"timeout": …}` genel ayarı ezer [Ü]. Yeri: `bridge/info` içinde `config.devices["<ieee>"].availability`; yoksa `config.device_options.availability` (kod sayar, ayar şemasında yazmaz); o da yoksa `config.availability.enabled` [K]. 1.x'te `enabled` yoktur: `availability` evet ya da dolu bir nesneyse açıktır [K 1.42.0]. 1.x'in `advanced.availability_timeout` ayarına bakılmaz; yalnız o varsa erişilebilirlik kapalı sayılır.
- Koordinatöre ve `disabled` cihazlara yazılmaz [K].
- Üç tuzak [K]: köprü kapanınca cihazların erişilebilirlik konuları **değişmez**; ayar sonradan kapatılırsa eski kalıcı ileti **kalır**; cihaz silinince de kalır (ad değişince temizlenir, 2.3). Bu yüzden konuya yalnız köprü çevrimiçiyken, ayar o cihaz için açıkken ve ad `bridge/devices` içinde varken bakılır.

### 4.3 Tek cihaz: ne zaman ne denir

Cihazın konuştuğunu gösteren kanıtlar, güçlüden zayıfa:

1. Erişilebilirlik açık, köprü canlı: `online` / `offline` Z2M'in kararıdır.
2. `last_seen`: `advanced.last_seen` açıksa durum iletisindedir. Varsayılan `disable`; `ISO_8601` ve `ISO_8601_local` metin, `epoch` milisaniye sayısıdır [Ü]. Z2M bilgisayarının saatiyledir.
3. `bridge/health.devices["<ieee>"].messages` iki rapor arasında **arttı** ve `process.uptime_sec` geri gitmedi: cihaz bu arada konuştu. Sayaç "son görülme" değişince artar [K eventBus.ts]. Kaydın var olması yetmez: adres değişikliği ya da ayrılma da 0 iletili kayıt açar [K]. `health.reset_on_check` açıksa sayaç her raporda sıfırlanır; o zaman 0'dan büyük olması yeter [K].
4. Canlı `<ad>` iletisi: yalnız "değer şu anda duyuldu" der (2.1). Köprü `online` olduktan sonraki ilk dakikada gelenler saklı durum sayılır. Z2M bizden hemen önce başlamışsa bunu göremeyiz; bu yüzden aboneliğimizin ilk dakikası da böyle sayılır. **Karar.**

| Durum | Düzey | Metin |
|---|---|---|
| MQTT ya da köprü yok | `Contact::WayLost` | "Yol kapalı, cihazın durumu bilinmiyor" |
| Erişilebilirlik `offline` | bağlantı yok | "Zigbee2MQTT cihaza ulaşamıyor" |
| `water_leak`, `smoke`, `gas` ya da `carbon_monoxide` doğru | uyarı | "Sensör su algıladı" ve değerin yaşı. Değer bu bağlantıda henüz gelmediyse "bilinmiyor" denir ve eski uyarı durur. "Yok" değeri yalnız sunucuda saklı iletiden ya da Z2M'in açılış dakikasından geliyorsa ve iletide geçerli `last_seen` yoksa cihazın durumu öyle gösterilir, ama duran uyarı bitmez: değer uyarıdan eski olabilir. **Karar.** |
| Erişilebilirlik kapalı, köprü canlı, kanıt 2–4 var | iyi ya da değersiz | son duyulma ve yaşı |
| Köprü `online` yazmış ama canlı değil (4.1) | bilinmiyor (`Contact::Kept`) | yalnız son duyulma |
| Erişilebilirlik kapalı, hiç kanıt yok | bilinmiyor (`Contact::Kept`) | "Listede var, henüz duyulmadı" |
| Pilli cihaz 25 saatten az sessiz | **bulgu yok** | yalnız yaş |
| 25 saatten uzun sessiz ve kanıt 2 ya da 3 ile **kanıtlı** | bilgi | "… saattir duyulmadı"; "bozuk" denmez |
| Yalnız `<ad>` konusu sessiz | bulgu yok | veri taşımayan iletiler `last_seen` kapalıyken yayınlanmaz [K]; sessizlik kanıt değildir |
| `battery_low: true`, ya da `battery` %10 ve altı | uyarı | değerin yaşıyla; bitmesi için su uyarısındaki kural geçerlidir |
| Tanıma `FAILED`, `supported: false` | uyarı, bilgi | |
| `disabled: true` | bilgi | sağlık hükmü yok |
| Listeden kayboldu | uyarı | "Zigbee2MQTT bu cihazı artık listelemiyor" |

- 25 saat, Z2M'in kendi edilgen sınırıdır. Karşılaştırma: Home Assistant ZHA pilli cihazda 6, şebekelide 2 saat kullanır [Ü ZHA]. Üretici çoğu sensör için sınır yazmaz; kapı sensörü yalnız kapı oynayınca konuşabilir.
- `linkquality` 0–255'tir ve yalnız koordinatöre gelen **son** sıçramayı ölçer; ölçek çubuğa göre değişir. Belge uzman olmayana bakmamasını önerir [Ü SSS]. **Karar:** ölçü olarak gösterilir, alarm üretmez.
- Ölçüler: `battery` %, `voltage` (birim `exposes` içinden; pilli cihazda çoğu kez mV), `linkquality`, öteki sayısal değerler.
- `update.state` (`available`, `updating` …) yalnız bilgidir. Güncelleme başlatılmaz ve sorulmaz.

## 5. Değerler: `exposes`

Tür bilgisi `definition.exposes` dizisindedir [Ü].

| Tür | Alanlar |
|---|---|
| `binary` | `value_on`, `value_off`, isteğe bağlı `value_toggle`; değerler evet/hayır **ya da metin** |
| `numeric` | `unit`, `value_min`, `value_max`, `value_step`, `presets`; hepsi isteğe bağlı |
| `enum` | `values` |
| `text` | — |
| `composite` | `features`: alt alanlar; değer nesnedir |
| `list` | `item_type`, `length_min`, `length_max`; değer dizidir |
| `light`, `switch`, `fan`, `cover`, `lock`, `climate` | adları yoktur, `features` taşırlar; yukarıdaki türler içindedir |

- Ortak alanlar: `name`, `label`, `property`, `access`, `description`, `endpoint`, `category` (`config`, `diagnostic`). **Değer `property` ile bulunur**, `name` ile değil.
- `access` bitleri: **1** durum iletisinde yayınlanır, **2** `set` ile yazılabilir, **4** `get` ile okunabilir [Ü]. Sürücü yalnız bit 1 olanı gösterir.
- Uç nokta varsa `property` = `<name>_<uç>`: `state_left`, `state_right`, `state_l1`, `state_l2` [Ü][K].

```json
[{"type":"switch","endpoint":"l1","features":[{"type":"binary","name":"state","label":"State","endpoint":"l1","property":"state_l1","access":7,"value_on":"ON","value_off":"OFF","value_toggle":"TOGGLE"}]},
 {"type":"numeric","name":"power","label":"Power","property":"power","access":1,"unit":"W"},
 {"type":"enum","name":"action","label":"Action","property":"action","access":1,"values":["single","double"],"category":"diagnostic"}]
```

**Canlı görünümde nokta olabilecekler**

| Kaynak | Yön | Anlam |
|---|---|---|
| `contact` | giriş | **`true` = kapalı**, `false` = açık. `value_on` burada `false`'tur [K] |
| `occupancy`, `presence` | giriş | `true` = algılandı |
| `water_leak`, `smoke`, `gas`, `carbon_monoxide` | giriş | `true` = alarm |
| `vibration`, `tamper` | giriş | `true` = algılandı |
| `switch` ve `light` içindeki `state`, `state_<uç>` | çıkış | metin `ON` / `OFF` |

**Karar:**

- Adres Z2M'in `property` adıdır (`contact`, `state_l1`); yön, bit 2 varsa çıkış, yoksa giriş.
- Değer JSON evet/hayır ise **olduğu gibi** alınır; metinse `value_on` / `value_off` ile karşılaştırılır. Bütün değerleri `value_on` ile karşılaştırmak `contact`'ı ters çevirir. Yanında anlam yazar: "true = kapalı".
- `null`, eksik ya da tanımsız metin "değer yok"tur; kapalı ya da 0 değildir.
- `category: config` olan `binary` (çocuk kilidi, LED) nokta değildir.
- `action` bir olaydır, durum değildir; nokta olmaz. `cover`, `lock`, `fan`, `climate`, `composite` ve `list` ilk sürümde nokta olmaz.
- Çıkış değeri, `optimistic` yüzünden cihazın onayı olmayabilir. "Zigbee2MQTT'nin bildirdiği" denir.
- Zigbee emniyet için kullanılmaz. Su ya da duman bilgisi yalnız izlemedir.

## 6. İstekler

### 6.1 Tek izin

| Alan | Değer |
|---|---|
| Konu | `<t>/bridge/request/backup` |
| İçerik | tam olarak `{"transaction":"<id>"}`; `<id>` 1–32 küçük onaltılık |
| QoS | 0: QoS 1 aynı isteği iki kez getirebilir, iki yedek üretir. **Karar** |
| Kalıcı bayrağı | **asla**. Z2M gelen iletide kalıcı bayrağına bakmaz [K mqtt.ts]; sunucuda kalan bir istek her bağlanışta yeniden çalışır |
| Ne zaman | yalnız kişinin ya da yedek planının başlattığı yedek işinde; izleme, arama ve sağlık turunda hiç |

Belge yedek isteğinin içeriği için "boş olmalı" der; aynı sayfa her isteğe `transaction` eklenebildiğini ve yanıta aynen konduğunu yazar [Ü]. Kod içeriğe bakmaz, `transaction`'ı yansıtır [K]. Kimliksiz istek, başkasının aynı anda aldığı yedeği bizimki sanmaya açıktır; bu yüzden kimlik gönderilir. Reddeden bir sürüm görülürse not değiştirilir, ikinci biçim kendiliğinden denenmez.

Genel yazma izni yoktur: listedeki tek satır dışında her konu, içerik ve bayrak `Blocked` verir. **Sınama, 6.2'deki her anahtarı, `/set`, `/get`, kalıcı bayraklı yedek isteğini, fazladan alanlı içeriği ve başka ana konuyu dener**; hiçbiri hatta çıkmaz.

### 6.2 2.14.4 sürümünün bütün istekleri

Konu `<t>/bridge/request/<anahtar>`; yanıt `<t>/bridge/response/<anahtar>`: `{"data":{},"status":"ok"}` ya da `"status":"error"` ile `error` metni [Ü]. API türlerinde 42 anahtar vardır; kod bir de eski adı tanır: `device/configure_reporting` [K]. Anahtar küçük harfe çevrilir: `BACKUP` da çalışır, izin denetimi yazıma güvenmez. Bilinmeyen anahtar yanıtsız kalır [K].

| Anahtar | Karar | Neden |
|---|---|---|
| `backup` | **izinli** | 6.1, 6.3 |
| `health_check` | gerekmez, gönderilmez | radyo trafiği yok, zararsız; ama her zaman `{"healthy":true}` yanıtlar [K]. `bridge/health` daha çok şey söyler |
| `coordinator_check` | yasak | radyo yok, ama seri hattan yeni koordinatör yedeği ister; belge yalnız Texas Instruments için verir [Ü]. Ember yedeğinde cihaz listesi boş olduğundan yanıltıcı olabilir [K][B] |
| `networkmap` | yasak | koordinatöre ve **her yönlendiriciye** sayfa sayfa komşu tablosu sorusu; `routes` ile yönlendirme tablosu da. Aralarda bekler, bir kez yineler [K]. Ağ o sırada ağırlaşır, 10 saniye–2 dakika sürer [Ü] |
| `restart` | yasak | köprüyü yeniden başlatır |
| `permit_join` | yasak | ağı yeni cihazlara açar |
| `install_code/add` | yasak | katılma anahtarı ekler |
| `options` | yasak | her ayarı değiştirir |
| `action` | yasak | tanımlı herhangi bir eylemi çalıştırır |
| `extension/save`, `extension/remove`, `converter/save`, `converter/remove` | yasak | Z2M bilgisayarında **program kodu** yazar, çalıştırır ya da siler |
| `device/remove` | yasak | cihazı ağdan çıkarır |
| `device/rename`, `device/options` | yasak | ayar yazar |
| `device/interview`, `device/configure` | yasak | cihazla konuşur; `configure` cihaza yazar |
| `device/bind`, `device/unbind`, `device/binds/clear` | yasak | cihazdaki bağları değiştirir |
| `device/reporting/configure`, `device/configure_reporting` | yasak | cihazın raporlama ayarını değiştirir |
| `device/reporting/read` | yasak | okumadır, ama her soru radyo trafiğidir; pil tüketir |
| `device/generate_external_definition` | yasak | tanım metni üretir; bize gerekmez, cihaza soru gönderip göndermediği doğrulanmadı |
| `device/ota_update/check`, `…/check/downgrade` | yasak | cihaza radyodan sorar, internete çıkar |
| `device/ota_update/update`, `…/update/downgrade`, `…/update/abort` | yasak | yazılım yükler ya da yüklemeyi keser |
| `device/ota_update/schedule`, `…/schedule/downgrade`, `device/ota_update/unschedule` | yasak | yükleme planını değiştirir |
| `group/add`, `group/remove`, `group/rename`, `group/options` | yasak | ayar yazar |
| `group/members/add`, `group/members/remove`, `group/members/remove_all` | yasak | cihazın grup tablosunu değiştirir |
| `touchlink/scan` | yasak | tarama boyunca ağ kullanılamaz [Ü] |
| `touchlink/identify` | yasak | cihazı yakıp söndürür |
| `touchlink/factory_reset` | yasak | hedefsizse bulduğu **ilk cihazı sıfırlar** [K] |

Köprü dışında yazanlar: `<ad>/set`, `<ad>/set/<özellik>`, `<ad>/<uç>/set` ve hepsinin `get` karşılıkları [Ü][K]. `set` yasaktır.

**`<ad>/get`: sürücü hiç göndermez.** Her soru radyo trafiğidir; uyuyan cihazı uyandırmaz, istek boşa gider; hata MQTT'ye değil yalnız günlüğe yazılır [K], yani yanıtsızlık bir şey söylemez. Yayınlanan değer zaten dinlenir. Bir kişi değeri tazelemek isterse bunu Z2M arayüzünde yapar.

### 6.3 `backup` yakından

**İstek:** `{"transaction":"7f3a9c"}`

**Yanıt**, `<t>/bridge/response/backup`, QoS 0, kalıcı değil:
```json
{"data":{"zip":"UEsDBBQAAAAIAA=="},"status":"ok","transaction":"7f3a9c"}
{"data":{},"status":"error","error":"…","transaction":"7f3a9c"}
```

**Z2M sırayla ne yapar** [K bridge.ts, ZH controller.ts]

1. Cihaz listesini `database.db` dosyasına yazar.
2. Çubuk destekliyorsa seri hattan taze koordinatör yedeği okur ve `coordinator_backup.json` dosyasını yeniler.
3. `data` klasörünü okur. `log/` ve `ota/` ile simgesel bağları atlar (belge yalnız `log` der; 2.0.0 yalnız `log` atlar).
4. ZIP yapar, base64 ile tek MQTT iletisinde gönderir.

Yani istek Z2M bilgisayarında **bu iki dosyayı yazar**. Koordinatöre bir şey yazmaz. Z2M aynı dosyaları istek olmadan da yazar: koordinatör yedeğini günde bir ve kapanırken, listeyi beş dakikada bir [K ZH]. Aynı anda iki isteğe karşı kilit görülmedi; sürücü kurulum başına tek yedek işi yürütür.

**Çubuk desteği**

| Tür | Koordinatör yedeği | Yedek alınırken ağ |
|---|---|---|
| `zstack` (TI CC2652, CC1352 …) | evet [Ü][K] | yalnız okuma komutları; durdurma görülmedi [K] |
| `ember` (Silicon Labs) | evet; ağ anahtarı ve sayacı içinde, **cihaz listesi boş** [K] | komut kuyruğunda öteki işlerle birlikte yürür [K] |
| `ezsp` (kullanımdan kalkıyor) | **çelişki:** SSS desteklenmez der [Ü], kodda vardır [K]. Eksik sayılır | — |
| `deconz` (ConBee, RaspBee) | **çelişki:** SSS desteklenmez der [Ü], 11.3.0 kodu destekler ve bellekteki değerlerden dosya yazar [K]. Eksik sayılır | — |
| `zboss`, `zigate` | hayır [Ü][K] | — |
| `zoh` | hayır; durumunu `data` içindeki `zoh.save` dosyasında tutar [K] | — |

Ağın çalışmayı sürdürdüğü kaynak koddan çıkarılmıştır, gerçek ağda ölçülmedi. Metin "Zigbee2MQTT'nin durdurulması gerekmez" der, "etkisi yoktur" demez.

**ZIP içinde ne var** (kuruluma göre değişir)

| Dosya | İçerik |
|---|---|
| `configuration.yaml` | ayarlar, **ağ anahtarı**, MQTT parolası |
| `secret.yaml` ya da başka `.yaml` | ayarın `!dosya anahtar` ile gösterdiği sırlar [K settings.ts] |
| `devices.yaml`, `groups.yaml` | ayrı tutuluyorsa adlar ve seçenekler |
| `database.db` | satır başına bir JSON nesnesi [K ZH]; SQLite değildir |
| `coordinator_backup.json` | ağ anahtarı, sayaçlar, bağlantı anahtarları; **açık onaltılık metin** [K ZH] |
| `state.json` | son durumlar |
| `database.db.backup`, eski ayar kopyaları, eklentiler, dönüştürücüler, simgeler, `stack_config.json`, `zoh.save` | varsa |

İçinde **olmayanlar:** çubuğun yazılımı, `data` dışındaki sertifikalar, `ZIGBEE2MQTT_CONFIG_…` ortam değişkenleriyle verilen ayarlar, Home Assistant eklentisinin kendi ayar sayfası [K][T]. `missing` bunları sayar.

**Büyüklük ve bağlantı.** Belge sınır vermez. İki tehlike vardır:

- OTCenter'ın ortak bağlantısı 1 MiB üstü iletide kopar ve o sunucudaki **bütün cihazlar** düşer.
- Mosquitto 2.1 `max_packet_size` varsayılanı 2.000.000 bayttır; daha büyük paket gönderenin bağlantısı kesilir [Ü Mosquitto]. Gönderen burada **Z2M'in kendisidir** [B]. Z2M sonra yeniden bağlanır, ama yedek gelmez.

**Karar, yedek işinin kuralları**

1. Ayrı bağlantı (`node/load/link.rs` gibi), paket sınırı 32 MiB, yalnız `bridge/state` ve `bridge/response/backup` aboneliği. İş bitince kapanır.
2. Köprü `online` değilse istek gönderilmez.
3. Tek istek, 120 saniye bekleme, **kendiliğinden yineleme yok**.
4. Beklerken köprü `offline` olursa iş hemen biter: "yanıt MQTT sunucusunun izin verdiğinden büyük olabilir".
5. Kalıcı bayraklı, `transaction` değeri tutmayan ya da biçimi bozuk yanıt sayılmaz.
6. Base64 tam çözülmeli; ZIP dizini okunmalı, her girişin CRC'si tutmalı; `configuration.yaml` ve `database.db` bulunmalı. Biri olmazsa hiçbir şey saklanmaz. Açılmış toplam boy sınırlıdır; diske bir şey açılmaz.
7. `coordinator_backup.json` bellekte okunur: `metadata.format`, `metadata.internal.date` ve `coordinator_ieee`. Dosya yoksa, tarihi bir günden eskiyse ya da adresi `bridge/info` ile tutmuyorsa koordinatör yedeği **yok** sayılır. Bu denetim gereklidir: desteklemeyen çubukta klasörde **eski çubuğun dosyası** kalmış olabilir ve Z2M bunu söylemez [K][B]. Adresi Z-Stack okunduğu gibi, Ember bayt sırası ters yazar [K ZH]; ikisi de kabul edilir.
8. İki yedek hiçbir zaman bayt bayt aynı olmaz: tarih her seferinde yazılır [K ZH], sayaçlar ilerler. Değişiklik ZIP özetiyle değil 3.4'teki parmak iziyle anlaşılır.

| Görülen | Sonuç |
|---|---|
| Tam ZIP, taze koordinatör yedeği, tür `zstack` ya da `ember` | yedek tam; `restorable` ancak bu durumda doğru |
| Tam ZIP, koordinatör yedeği yok ya da eski | saklanır; `missing`: "Koordinatör yedeklenemedi. Çubuk bozulursa cihazların yeniden eşleştirilmesi gerekebilir" |
| `status: error` | hata; Z2M metni temizlenip kısaltılarak gösterilir |
| 120 saniyede yanıt yok | hata: "yanıt yok; Zigbee2MQTT durmuş ya da yazma yetkisi eksik olabilir". Mosquitto yetkisiz isteği sessizce atar (9), nedenler ayırt edilemez |

**Gizlilik.** Yanıt, ağ anahtarını `<t>/#` okuyabilen **herkese** gösterir. MQTT bağlantısı TLS değilse ağı dinleyen de görür. **Karar:** ilk yedekten önce kullanıcıya söylenir; TLS yoksa sonuçta uyarı durur. Planlı yedek bilinçli açılır.

## 7. Bozulan çubuk: kişiye yol gösterme

OTCenter burada hiçbir şey yazmaz, ZIP'i verir ve adımları gösterir.

| Değişim | Yeniden eşleştirme |
|---|---|
| Aynı tür: `zstack` → `zstack`, `ember` → `ember` | gerekmez [Ü SSS] |
| CC2530 / CC2531 (Z-Stack 1.2) → yeni Z-Stack 3 çubuğu | **bütün cihazlar** [Ü SSS] |
| Başka tür | **bütün cihazlar** [Ü SSS]. `zstack` ile `ember` arasında geçiş bazen eşleştirmesiz çalışır, sonuç değişir, resmî destek yoktur [Ü SSS][T #26716] |
| Ağ anahtarı ya da PAN değişti | bütün cihazlar [Ü SSS] |
| Kanal değişti | bazıları gerekebilir [Ü SSS] |

**Aynı tür çubukla** [Ü SSS; açıklamalar K ZH]

1. Eski çubuk hâlâ okunuyorsa önce son bir yedek alın.
2. Z2M'i güncel sürüme geçirin, sonra durdurun.
3. Yeni çubuğa uygun yazılımı yükleyin. Eski çubuğun IEEE adresini yenisine kopyalayın; adres kurulumun kimliğinde ve `database.db` dosyasının ilk satırındadır. Bazı Silicon Labs çubuklarında bu **bir kez yapılır ve geri alınmaz**. Ember geri yüklemesi adresi kendisi yazmaz ve uyarmaz [K]; Z-Stack yazar [K].
4. ZIP'i boş bir `data` klasörüne açın. `configuration.yaml`, `database.db` ve `coordinator_backup.json` birlikte olmalı.
5. `serial.port` değerini yeni çubuğa göre düzeltin; gerekirse `adapter` ve `baudrate`.
6. Z2M'i başlatın. Yeni çubuk boşsa ve yedek ayarlarla uyuşuyorsa ağ çubuğa geri yazılır [K].
7. Cihazlar susuyorsa birkaç yönlendiricinin elektriğini kısa süre kesin [Ü].
8. **Eski çubuğu bir daha takmayın:** aynı adresli iki koordinatör ağı bozar [B].

**Başka tür çubukla** [Ü SSS]: Z2M'i durdurun; `coordinator_backup.json` ve `database.db` dosyalarını kaldırın (kopyası yedekte durur); ayarı yeni çubuğa göre yazın; başlatın; şebekeli cihazları kapatıp sırayla, önce yönlendiriciler olmak üzere [B] yeniden eşleştirin. Adlar `configuration.yaml` içinde IEEE adresine bağlı durduğu için geri gelir [B].

**Yalnız bilgisayar bozulduysa:** çubuk ağı kendi içinde taşır. `data` klasörünün tamamını yeni bilgisayara koyun [Ü SSS] ve `serial.port` değerini düzeltin.

**En büyük tuzak** [K ZH]: `configuration.yaml` içindeki PAN, genişletilmiş PAN, kanal ya da anahtar eski ağa uymuyorsa ve uyan yedek de yoksa Z2M **yeni bir ağ kurar** ve cihaz listesini boşaltır (kopyası `database.db.backup` kalır). Bu yüzden boş ayarla "bir deneyelim" başlatması yapılmaz; önce dosyalar yerine konur.

2.14.4'ün ilk kurulum sayfası yedek ZIP'ini kabul eder ve var olan dosyaların üzerine denetlemeden yazar [K onboarding.ts]. Belge bunu anlatmaz. Kılavuzda önerilmez; adı geçerse yalnız boş kurulum için geçer.

## 8. Sırlar ve okunur geçmiş

Git geçmişi şifreli değildir. Asıl ZIP bayt bayt saklanır; çünkü geri yükleme sırlara muhtaçtır. Okunur metne bunların hiçbiri girmez:

| Yer | Sır |
|---|---|
| `configuration.yaml` ve her kopyası | `advanced.network_key`, `mqtt.user`, `mqtt.password`, `frontend.auth_token`, `mqtt.server` içindeki ad ve parola |
| `secret.yaml` ve `!dosya anahtar` ile gösterilen her dosya | aynı beş ayarın değerleri; dosyanın adı serbesttir [K] |
| `coordinator_backup.json` | `network_key.key`, `stack_specific` içindeki `tclk_seed` / `hashed_tclk`, cihazların `link_key.key` değerleri |
| `database.db`, `database.db.backup` | Green Power cihazlarının `gpSecurityKey` değeri [K] |
| `zoh.save` | ağ durumu; içeriği okunmadı, sır sayılır |
| `state.json` | kilitlerin PIN kodları bulunabilir [B] |
| eklenti ve dönüştürücü dosyaları, `data` içine konmuş TLS anahtarları | ne varsa |

**Karar:** metin ZIP'ten **üretilmez**. `bridge/info` ve `bridge/devices` içinden kurulur; Z2M üç sırrı orada zaten çıkarmıştır (3.2). Üstüne:

- `mqtt.user` çıkarılır, `mqtt.server` içindeki ad ve parola silinir;
- adında `key`, `passw`, `passphrase`, `pwd`, `token`, `secret`, `pin`, `auth` ya da `credential` geçen, ya da adı `pass` ile biten her alanın **değeri** "gizli" yazılır (`passlist` sır değildir); alan adı kalır ki değişikliğin yeri görülsün. Dosya yolu olan `mqtt.key` de böylece gizlenir, sakıncası yoktur;
- `config_schema` ve 3.4'te sayılan oynak alanlar yazılmaz;
- cihaz listesi IEEE'ye göre sıralı, cihaz başına bir satırdır.

Yedeğin tek yerde birleşmesi için ZIP'in sınıfı `SecurityMetadata`, metnin sınıfı `Configuration` olur.

**ZIP'i ve dosyalarını `otc-formats` tanır** (`zigbee.rs`): "sır taşır, içeriği gösterilmez". Tanıma ada değil içeriğe bakar: ZIP içinde `configuration.yaml` ile `database.db` birlikte; JSON içinde `zigpy/open-coordinator-backup`. Kullanıcı ZIP'i elle de yükleyebilir; aynı tanıma onu da korur. Tanıma olmadan `database.db` Siemens veri bloğu kaynağı sanılır ve içindeki `gpSecurityKey` okunur metne çıkar. Sınama, her sır için ayrı bir işaret metni koyar ve hiçbirinin metinde, parmak izinde, hatada ve günlükte çıkmadığını gösterir.

## 9. MQTT hesabı

Mosquitto için örnek. Ana konu `zigbee2mqtt`, adlar `/` içermiyor:

```
user otcenter
topic read zigbee2mqtt/bridge/state
topic read zigbee2mqtt/bridge/info
topic read zigbee2mqtt/bridge/devices
topic read zigbee2mqtt/bridge/health
topic read zigbee2mqtt/+
topic read zigbee2mqtt/+/availability
# Yalnız yedek için:
topic write zigbee2mqtt/bridge/request/backup
topic read zigbee2mqtt/bridge/response/backup
```

Adlar `/` içeriyorsa okuma satırları tek tek yazılır (`topic read zigbee2mqtt/salon/priz 2`) ya da geniş izin verilip gereksizler kapatılır:

```
topic read zigbee2mqtt/#
topic deny zigbee2mqtt/bridge/converters
topic deny zigbee2mqtt/bridge/extensions
topic deny zigbee2mqtt/bridge/definitions
topic deny zigbee2mqtt/bridge/logging
```

- Boşluk içeren konuda erişim sözcüğü zorunludur; `deny` önce değerlendirilir [Ü mosquitto.conf][K acl_check.c 2.1.4]. 2.1 ile `acl_file` ayarı eskimiş sayılır, yerine acl-file eklentisi gelir; satır biçimi aynıdır [Ü].
- `write zigbee2mqtt/#` **verilmez**: `…/set` ile her cihazı açıp kapatmaya, `converter/save` ile kod çalıştırmaya yeter.
- Yedek istenmiyorsa son iki satır yazılmaz; geri kalan her şey çalışır.
- **`bridge/response/backup` konusunu yalnız Z2M ile OTCenter okuyabilmelidir.** `zigbee2mqtt/#` okuyan öteki hesaplara `topic deny zigbee2mqtt/bridge/response/backup` eklenir.
- Mosquitto yetkisiz **aboneliği kabul eder**, yalnız iletiyi vermez [K acl_check.c 2.1.4]. Yani "ileti yok" ile "yetki yok" ayırt edilemez; sürücü ikisini birlikte söyler. Aboneliği reddeden sunucuda var olan `Protected` sonucu geçerlidir.

## 10. Öteki yollar

| Yol | Durum | Neden |
|---|---|---|
| **ZHA** (Home Assistant) | sonra | MQTT'ye yazmaz; ağ yedeği ve çubuk taşıma Home Assistant içindedir [Ü ZHA]. Okumak için geniş yetkili bir Home Assistant anahtarı gerekir [B] |
| **deCONZ** | sonra | REST arayüzü; anahtar, geçidin 60 saniye açılması ve bir `POST` ile alınır [Ü]. Yalnız okuyan anahtar türü belgede görülmedi |
| **Tasmota Zigbee köprüsü** | sonra, dinleyerek | `tele/<konu>/SENSOR` içinde `ZbReceived` [Ü Tasmota]; var olan Tasmota bölümüne eklenebilir. `ZbConfig` ağ anahtarını yanıtta gösterir [Ü]: gönderilmez |
| **Üretici bulutları** | hayır | hesap ve internet ister; yerel ve belgeli okuma yolu değildir [B] |
| **Bir sunucuda iki Z2M** | evet | farklı `base_topic`, farklı kanal, birer çubuk [Ü SSS]. Kurulum kimliği MQTT sunucusu + ana konudur, koordinatör IEEE adresiyle denetlenir. Aynı cihaz adı iki kurulumda olabilir |
| **Home Assistant duyurusu** | yetmez | Z2M'de varsayılan kapalıdır [K]; var olan arama bugün Z2M'i yalnız böyle görür. Aynı cihaz iki yoldan bulunursa IEEE ile birleştirilir |

## 11. Var olan MQTT koduna uyum

Tablo, sürücü yazılmadan önceki kodu anlatır; sağdaki sütun yapıldı.

| O gün | Zigbee için gereken |
|---|---|
| `hub.rs` `MAX_PAYLOAD` 8 KB; büyüğü boş saklanır | `bridge/info`, `bridge/devices` ve `bridge/health` için ayrı, daha büyük sınır. İleti gelince küçük özete indirilir, ham metin bellekte tutulmaz |
| `settings.rs` `MAX_PACKET` 1 MiB; aşan ileti ortak bağlantıyı keser | büyük cihaz listesi öteki cihazları düşürmemeli. Öneri: Zigbee köprü konuları için aynı sunucuya ikinci bir bağlantı, sınırı 16 MiB |
| `permit.rs` `is_level()` boşluk ve `/` kabul etmez | 2.4'teki ad kuralı ayrı işlev olur |
| `permit.rs` duyuru listesi | `+/bridge/state`; kurulum onaylanınca o ana konunun tam yazılmış köprü konuları. `<t>/#` ve `<t>/bridge/#` **asla** |
| `Subject` süzgeçleri kayıtta sabittir | ad değişince cihazın konusu değişir; yeniden kayıt gerekir |
| `MAX_TOPIC` 256 | uzun ad sınırı aşarsa cihaz "adı çok uzun" der, kırpılmaz |
| `trouble.rs`, `Contact::WayLost` | aynen; köprü `offline` ise de `WayLost`, metni ayrı |

Seçenekler: kurulumda ana konu; cihazda ana konu ve IEEE adresi. Arama bunları doldurur, kişi yazmaz.
Dışarıdan gelen her sayı ve metin sınırlıdır: cihaz sayısı, `exposes` derinliği, metin boyu. Sunucuya yazabilen biri her şeyi duyurabilir; duyuru yalnız **öneridir**, cihazı kişi ekler.

**Benzetici için.** Kurulum bu nottan yazılır, sürücüden değil. Senaryolar: 2.x ve 1.x yazımı · başka ana konu · adında boşluk, `/`, Türkçe harf olan cihaz · `bridge/info` adlı cihaz · erişilebilirlik açık, kapalı, sonradan kapatılmış (eski kalıcı ileti duruyor) · köprü vasiyeti · eski kalıcı `online` ve hiç canlı ileti yok · açılışta saklı durum yayını · `messages` sayacı duran, artan, sıfırlanan rapor · `bridge/health` hiç yok (eski sürüm) · yarım tanıma · tanımsız cihaz (`definition: null`) · ad değişimi ve boş ileti · 1 MiB üstü cihaz listesi · ters `contact` · iki kanallı röle · yedek: tam, koordinatör dosyası yok, dosyası eski, başka çubuğun dosyası, `error`, geç yanıt, yanlış `transaction`, kalıcı bayraklı sahte yanıt, yarım base64, kesik ZIP, sınırı aşan yanıt, yanıt beklerken köprünün kopması. İzinli istek dışında bir şey gelirse sınama düşer.

## 12. Emin olunmayanlar

1. Hiçbir şey gerçek kurulumda denenmedi. İletilerin biçimi belgeden ve kaynak koddan bilinir.
2. Yedeğin gerçek boyu ve süresi; 32 MiB ve 120 saniye bizim tahminimizdir.
3. Yedek okunurken ağda gecikme olup olmadığı.
4. Büyük yedekte Mosquitto'nun Z2M'i gerçekten koparıp koparmadığı: belgeden çıkarıldı.
5. `bridge/devices` boyunun gerçek ağdaki değeri.
6. `deconz` ve `ezsp` yedeği: belge ile kod çelişir. Geri yüklemesi denenmedi.
7. Ember yedeğindeki ters bayt sırası yalnız kaynakta okundu; gerçek bir dosyada görülmedi.
8. `state.json`, `zoh.save` ve ayar kopyalarının uygulamada hangi sırları taşıdığı.
9. `bridge/health.devices` içinde koordinatörün yer alıp almadığı; cihaz saymak için kullanılmaz.
10. `health.interval` için şema en az 1 der, üst sınır koymaz [K]; sürücü bir günden uzununu bir gün sayar.
11. 1.x için yalnız 1.42.0'ın yazım ayarı okundu; öteki alanları denetlenmedi. 1.x'te yedek sürücüsü denenmiş sayılmaz.
12. Home Assistant, deCONZ ve bulut satırlarının [B] işaretli bölümleri.

## Kaynaklar

- **Belge**, https://www.zigbee2mqtt.io : `/guide/usage/mqtt_topics_and_messages.html` · `/guide/usage/exposes.html` · `/guide/usage/health.html` · `/guide/usage/touchlink.html` · `/guide/usage/ota_updates.html` · `/guide/usage/troubleshooting.html` · `/guide/configuration/mqtt.html` · `/guide/configuration/device-availability.html` · `/guide/configuration/all-settings.html` · `/guide/configuration/devices-groups.html` · `/guide/configuration/frontend.html` · `/guide/configuration/zigbee-network.html` · `/guide/configuration/adapter-settings.html` · `/guide/adapters/` (zstack, emberznet, deconz) · `/guide/adapters/flashing/copy_ieee_addr.html` · `/guide/faq/` (**SSS**)
- **Z2M kaynağı**, https://github.com/Koenkk/zigbee2mqtt/tree/2.14.4 : `lib/mqtt.ts`, `lib/eventBus.ts`, `lib/extension/{bridge,availability,health,networkMap,otaUpdate,bind,groups,configure}.ts`, `lib/util/{settings,utils,onboarding}.ts`, `lib/types/api.ts`, `lib/util/settings.schema.json`; ayrıca 1.42.0, 2.0.0 ve 2.4.0 etiketleri. Tartışma #24198 (2.0.0 değişiklikleri), #26716 (Z-Stack'ten Ember'e geçiş), istek #27163, #33206
- **ZH kaynağı**, https://github.com/Koenkk/zigbee-herdsman/tree/v11.3.0 : `src/controller/{controller,database}.ts`, `src/utils/backup.ts`, `src/adapter/{z-stack,ember,ezsp,deconz,zboss,zigate,zoh}/`
- **Örnek veri** (boylar için): Z2M arayüzü windfront 2.15.5
- **Mosquitto**: https://mosquitto.org/man/mosquitto-conf-5.html · `plugins/acl-file/acl_check.c`, 2.1.4
- **Ötekiler**: Home Assistant ZHA https://www.home-assistant.io/integrations/zha/ · Tasmota https://tasmota.github.io/docs/Zigbee/ · deCONZ https://dresden-elektronik.github.io/deconz-rest-doc/

## Henüz yazılmaması gerekenler

- `backup` dışındaki her istek; `<ad>/set` ve `<ad>/get`. Cihaz açıp kapatma istenirse ayrı izin, ayrı bağlantı ve ayrı bir karar ister.
- Eşleştirme, ad değiştirme, cihaz silme, yazılım güncelleme, ağ haritası düğmesi: Z2M arayüzünde yapılır.
- Geri yüklemeyi OTCenter'ın yapması: ZIP'i sunucuya yazmak, ilk kurulum sayfasına göndermek, çubuğa dokunmak.
- Yedeğin ortak MQTT bağlantısından istenmesi ya da başarısız olunca kendiliğinden yinelenmesi.
- 8. bölümdeki tanıma ve sır sınaması geçmeden ZIP'in geçmişe konması.
- "Yedek tam" ya da "cihazlar yeniden eşleştirilmeden geri gelir" sözü: taze `coordinator_backup.json` görülmeden hiç; görülse de gerçek çubukla denenene kadar "belgeye göre" kaydıyla.
- Sessizlikten ya da `linkquality` değerinden "cihaz bozuk" hükmü.
- `deconz`, `ezsp`, `zboss`, `zigate` ve `zoh` için geri yükleme adımları.
- Z2M web arayüzüne (8080) bağlanma, `<t>/#` aboneliği, `bridge/logging` okuma.
- ZHA, deCONZ ve Tasmota Zigbee köprüsü sürücüleri.
