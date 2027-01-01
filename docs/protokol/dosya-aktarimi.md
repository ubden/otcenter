# Dosya veren cihazlar (FTP, FTPS, SFTP, HTTP ve PanelView için CIP)
**Denetim:** 2026-12-29, ikinci okuma. CIP iletileri, sınıf ve hizmet kodları, parça boyları, kayıt defteri anahtarları ve deneme tablosu PYMEU kaynak koduyla (`messages.py`, `transfer.py`, `registry.py`, `validation.py`, `helper.py`, `comms.py`, `util.py`) bayt bayt karşılaştırıldı, bölüm 4'teki dokuz örnek çözücüyle yeniden hesaplandı; FTP kodları RFC 959, 2428, 3659, 4217 ile; Schneider M241 s.24-26, 53, 62-69, 92-93, 98, 109-110, 183, M251 s.24, 62, 69, 78-79, 87, M262 iki baskı (05/2020 s.31, 85, 116, 155; 10/2019 s.31, 120, 157) ile; Omron W506 s.4-14, 10-3…10-14 ve W501 s.9-16…9-40, 9-71 ile; GOT s.10-258…10-275, WT32, WTPORT, DOP s.227-231, PVP7 s.17, 71, 93, 123, 148-151, 165-175, PB1, PB2, JM, SWEB, UCP, XPB'nin anılan sayfaları ile. En önemli düzeltmeler: `CurrentApp` çalışan değil **açılış** uygulamasıdır; Omron'da yedek değişkeninin yanında denetleyiciyi **sıfırlayan** iki komut değişkeni daha vardır (3.5); GOT 530 kodunu giriş dışı hatalar için de kullanır (2.1).
Hedef: cihazın kendi dosya sunucusundan yalnız okuyan sürücü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir.

İşaretler: **[Ü]** üretici belgesi ya da yayımlanmış standart okundu · **[K]** çalışan bir uygulamanın kaynak kodu okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim ya da çıkarımım.
Kısaltmalar (künyeler sonda; sayfalar basılı numaradır): **M241**, **M251**, **M262** Schneider programlama kılavuzları, **W506**, **W501**, **V127** Omron, **GOT** GT Designer3 kılavuzu, **WT32**, **WTPORT** Weintek, **PVP7** PanelView Plus 7, **PYMEU** açık kaynak PanelView aracı, **SWEB**, **SGEN**, **SGEÇ**, **UCP** Siemens, **DOP** Delta, **PB1**, **PB2** ABB PB610, **JM** JMobile, **XPB** LS XP-Builder, **RFC** FTP standartları.
Uyarı: belgeler PDF metninden okundu, şekiller görülmedi. FX5, Q/L/iQ-R ve GOT1000 FTP bilgisi `slmp.md` bölüm 3.6–3.8'dedir; burada yinelenmez.

## 1. Kapsam
**Kısa sonuç**

| Cihaz | Yol | Program ya da proje gelir mi | Sürücü |
|---|---|---|---|
| Schneider M241, M251, M262 | FTPS / FTP | Evet: derlenmiş uygulama; kaynak yalnız cihaza konmuşsa | Uygulanabilir |
| Omron NJ/NX | FTP | Yalnız **önceden üretilmiş** yedek dosyası | Uygulanabilir |
| Mitsubishi GOT2000 | FTP | Hayır; CSV, metin, resim | Uygulanabilir (veri) |
| Mitsubishi FX5 | FTP | Hayır | `slmp.md` 3.7 |
| Weintek | FTP | Hayır; geçmiş ve reçete | Uygulanabilir (veri) |
| Rockwell PanelView Plus | **CIP 44818** (FTP değil) | Evet: `.mer` çalışma dosyası | Açık kaynak örneği var; yan etkisi yüzünden varsayılan kapalı |
| Rockwell PanelView 5000 | yok | Hayır | `Unsupported` |
| Siemens Comfort, Unified | Comfort: HTTP; Unified: belgelenmiş sunucu yok | Hayır | `Unsupported` |
| Delta DOP-100 | FTP | Hayır; alarm, geçmiş, reçete | Uygulanabilir (veri) |
| ABB CP600 | FTP ya da örtük FTPS | Belirsiz | Yalnız dizin ve günlük |
| LS iXP, iXP2 | sunucu belgesi yok | Hayır | `Unsupported` |

**Bağlantı bilgisi** (ayrı işaret yoksa satırdaki bütün değerler o satırda anılan belgedendir [Ü])

| Cihaz | Port | Varsayılan durum | Giriş | Aynı anda | Boşta kapanma |
|---|---|---|---|---|---|
| M241, M251 | 21, açık FTPS; düz FTP yalnız son yapılandırma parametresi 1106 = 0 ve yeniden başlatma sonrası [Ü M241 s.109-110, 183; M251 s.87] | FTP sunucusu etkin [Ü M241 s.98] | İlk kullanıcı üretilmeden giriş yok; sonra tanımlı hesap; kullanıcı hakları kapatılmışsa Anonymous [Ü M241 s.63; M251 s.62] | 4; fazlası en eski boştakini kapatır ya da reddedilir [Ü M241 s.92-93; M251 s.78-79] | belirtilmemiş |
| M262 (belge 05/2020) | 21, veri 20 [Ü M262]; FTPS okunan iki baskıda da geçmez. Machine Expert V2.2 yardımının arama özetine göre yeni yazılımda açık FTPS varsayılandır ve düz FTP yine 1106 = 0 ister [T; sayfa açılamadı] | etkin [Ü s.121] | varsayılan parola değiştirilmeden giriş yok; haklar kaldırılmışsa Anonymous [Ü s.85, 155] | 4 [Ü s.116; 10/2019 baskısı s.120] | belirtilmemiş |
| Omron NJ/NX | 21 (değişir), veri **her zaman 20** [Ü W506 böl. 4 ve 10] | **kapalı** | ad en çok 12, parola 8–32 karakter; varsayılan yok | 6 | belirtilmemiş |
| GOT2000 | 21 sabit, veri portu rastgele, PORT ve PASV [Ü GOT s.10-258] | **kapalı** | tek hesap; varsayılan ad `Admin` | GS404 ile 1–4; GT21, GS21: 1 | 1–60 dk, varsayılan 15; giriş 1 dk içinde |
| Weintek | 21, değişir [Ü WTPORT] | proje indirildikten sonra var [Ü WT32] | `uploadhis`, parola = HMI geçmiş yükleme parolası | belirtilmemiş | belirtilmemiş |
| Delta DOP-100 | 21, değişir | **kapalı**, "Enable FTP host function" | proje içinde serbest; anonim seçeneği var | 3 | 90 s [Ü DOP s.227-231] |
| ABB CP600, PB610 1.91 ve 2.00 | 21; pasif 16384–17407 [Ü PB1 s.279-280] | kullanıcı yönetimi kapalıyken belgelenmiş hesap `admin` | proje hesapları, izinli IP listesi | **1** | belirtilmemiş |
| JMobile 4.x tabanlı paneller | 990 örtük FTPS; pasif 18756–18759; 21 eski [Ü JM] | güvenlik yönetimi açık olmalı | aynı | **1** | ABB'nin yeni panellerine uygulanması [B] |
| PanelView Plus 7 A serisi (Windows CE) | 21, SFTP yok [Ü PVP7 s.17] | FTP açık, dizin `\Temp\`, anonim giriş açık [Ü s.148-151] | Windows CE hesapları | belirtilmemiş | 300 s |
| PanelView Plus 7 B serisi (Windows 10 IoT) | SFTP var, FTP yok [Ü s.17]; paslanmaz gövdeli C serisi de aynı | SFTP, dosya paylaşımı, VNC **kapalı**; açmak yönetici parolası ister [Ü s.174-175] | terminal yönetici parolası | belirtilmemiş | belirtilmemiş |

**Kural:** sürücü belgelenmiş varsayılan adı ya da parolayı **kendiliğinden denemez**; yalnız kullanıcının girdiği bilgiyle bağlanır. Anonim giriş de kullanıcı seçerse yapılır. Yanlış girişte yeniden deneme yoktur: Omron kısa sürede sık bağlanıp kopmada erişimi geçici olarak kısıtlayabilir; kılavuz 10 dakika beklemeyi söyler [Ü W506 s.10-6]. Bu yüzden her tur yeni bağlantı açmak da sakıncalıdır.

## 2. Çerçeve
### 2.1 FTP denetim kanalı [Ü RFC 959]
| Öğe | Biçim |
|---|---|
| İstek | komut (3–4 harf) + isteğe bağlı boşluk ve parametre + `0D 0A`; ASCII metin |
| Tek satır yanıt | üç rakam + `20` + metin + `0D 0A` |
| Çok satırlı yanıt | ilk satır `ddd-`; aynı kod ve boşlukla başlayan satıra kadar sürer |
| 227 yanıtı | altı sayı `h1,h2,h3,h4,p1,p2`; port = p1 × 256 + p2 |
| 229 yanıtı (EPSV) | parantez içinde üç dikey çizgi, port, bir dikey çizgi [Ü RFC 2428] |

- Kod sınıfı: 1xx başladı, 2xx oldu, 3xx devamını bekliyor, 4xx geçici ret, 5xx kalıcı ret. Metin üreticiye göre değişir; **karar koda göre** verilir; tek istisna Omron'un 530 yanıtıdır.
- 227 içindeki adres denetim kanalının adresinden farklıysa denetim kanalının adresi kullanılır (NAT ve yönlendirme saldırısına karşı) [B].
- **`TYPE I` zorunludur.** Omron ve GOT'ta varsayılan ASCII kiptir [Ü W506; GOT]; ikili dosya ASCII kipte bozulur.
- Dosya sonu uzunlukla değil veri bağlantısının kapanmasıyla anlaşılır. Aktarım ancak ikinci yanıt (226 ya da 250) gelince başarılıdır.
- **LIST biçimi standart değildir** ve okunan kılavuzların hiçbirinde liste örneği yoktur. Çözücü Unix `ls -l` ve MS-DOS biçimlerini tanımalı, tanımadığı satırı ham saklamalı, boy uydurmamalıdır.
- `SIZE` ve `MDTM` [RFC 3659] yalnız GOT'un hata tablosunda anılır [Ü GOT s.10-275]; öteki kılavuzlarda geçmez. `SIZE` `TYPE I`'dan sonra denenebilir, 500, 502 ya da 504 "yok" demektir. `MDTM` bazı sunucularda zaman **yazmak** için de kullanılır [B]; izin listesine alınmaz.
- Etkin kip (PORT) sunucudan bize bağlantı açar. Önce PASV; olmazsa ve kullanıcı izin verdiyse PORT. Omron belgesi veri portunu 20 diye sabitler ve örneği PORT'tur; **PASV desteği yazılı değildir**. GOT ve DOP iki kipi de destekler [Ü GOT s.10-258; DOP s.228]. `PORT` içinde yalnız kendi adresimiz verilir.

| Kod | Anlam | Sürücü sonucu |
|---|---|---|
| 220 | hazır; Omron ve GOT model metni verir | devam |
| 331, 230 | parola iste, giriş tamam | devam |
| 421 | GOT: oturum sınırı, süre aşımı ya da hizmet yok [Ü GOT s.10-275]. Süre aşımı oturum içinde de gelir | giriş öncesinde "session limit" metniyle `Precondition`: başka istemci bağlı; yoksa `Io` |
| 530, `230`'dan **önce** | giriş yok ya da yanlış; **Omron'da "busy" metniyle bağlantı sınırı** (karşılama yerine gelir) | metin sınırı söylüyorsa `Precondition`, yoksa `Auth` |
| 530, `230`'dan **sonra** | GOT'un hata tablosu 530'u dosya yok, izin yok, dosya açılamadı ve desteklenmeyen kip için de verir; aynı kılavuzun örneğinde ise dosya yok hatası 550'dir [Ü GOT s.10-266, 10-275] | parola hatası **sayılmaz**; 550 gibi işlenir |
| 550 | dosya yok **ya da izin yok**; ayrılamaz | `missing` listesine sunucu metniyle |
| 425, 426 | veri kanalı açılmadı, koptu | `Io` |
| 450, 451, 452 | şimdi olmaz: dosya meşgul, yerel hata [Ü RFC 959 §4.2]. İzin eksikliği **değildir** | programın klasöründe ve dosyalarında `Precondition`, `Protected` değil; öbür dosyalar `missing` listesine |
| 500, 501, 502, 504 | komut ya da seçenek yok (GOT: `NLST` seçeneklerine 501; `CWD` hedefi dizin değilse de 501) | seçeneksiz `LIST`'e geç |
| 221, istenmeden | GOT: komut okunamadı, sunucu kapatıyor [Ü GOT s.10-275]. 2xx olduğu için bir komutun olumlu yanıtı sanılmamalı | `Io` |

### 2.2 FTPS
| Tür | Akış |
|---|---|
| Açık (M241) | 220 → `AUTH TLS` → 234 → TLS → `PBSZ 0` → 200 → `PROT P` → 200 → `USER`… [Ü RFC 4217] |
| Örtük (JMobile, 990) | TCP bağlanır bağlanmaz TLS → 220 → `PBSZ 0` → `PROT P` → `USER`…; `AUTH TLS` **gönderilmez** [B]. RFC 4217 bu türü tanımlamaz |

Ad ve parola **yalnız TLS kurulduktan sonra** gönderilir. Sunucu `AUTH TLS`'i reddederse sessizce düz FTP'ye düşülmez; kullanıcıya sorulur. Sertifika kendinden imzalı olabilir: ilk bağlantıda parmak izi kaydedilir, değişirse uyarılır [B].

### 2.3 PanelView Plus: CIP iletileri [K PYMEU]
Zarf (EtherNet/IP, SendRRData, 44818) ve yol kodlaması `ethernet-ip.md`'dedir. Sayılar küçük uçludur. Yanıt başı: hizmet + `80`, `00`, genel durum, ek durum uzunluğu.

**Aktarım aç**: hizmet `08`, sınıf `04FF`, örnek 0

| Kayma | Uzunluk | İstek verisi |
|---|---|---|
| 0 | 1 | tür: **`00` terminalden oku**; `01` terminale yaz (yasak) |
| 1 | 1 | `00`; yazmada "üzerine yaz" bayrağı |
| 2 | 2 | parça boyu |
| 4 | n | dosya yolu, ASCII, sonunda `00`. Yazma isteğinde araya 4 baytlık dosya boyu girer; okuma isteğinde bu alan **yoktur** |

| Kayma | Uzunluk | Yanıt verisi |
|---|---|---|
| 0 | 2 | ileti örneği; 0 olmalı. Değilse yarım kalmış aktarım vardır |
| 2 | 2 | bilinmiyor; 0 beklenir |
| 4 | 2 | **aktarım örneği** |
| 6 | 2 | parça boyu; istenenle aynı olmalı |
| 8 | 4 | dosya boyu |

**Parça oku**: hizmet `53`, sınıf `04FF`, örnek = aktarım örneği; istek verisi parça no 4 bayt, 1'den başlar

| Kayma | Uzunluk | Yanıt verisi |
|---|---|---|
| 0 | 4 | bilinmiyor; 0 beklenir |
| 4 | 4 | parça no; **0 = dosya bitti** |
| 8 | 2 | parça boyu |
| 10 | n | veri; bitişte `FF FF` ve boy 2 |

**Aktarım kapat**: hizmet `09`, sınıf `04FF`, örnek = aktarım örneği, veri yok. Dosyayı değil aktarım kanalını siler.
**Kayıt defteri oku**: hizmet `51`, sınıf `04FE`, örnek 0; veri = anahtar yolu + `00`. Yanıt: sonuç 4 (0 iyi), bilinmiyor 4, değer metni.
- Örnek 255'i aşarsa yol 16 bitlik örnek parçası ister (`25 00` + 2 bayt) [B; CIP genel kuralı].
- Parça boyu: PYMEU doğrudan bağlantıda 1984, yönlendirmede 466'dan yol payını düşerek kullanır; denemelerinde 2000'e kadar olmuş, üstü olmamış [K `comms.py`]. Sürücü doğrudan bağlantıda 466 kullanır [B: yavaş ama paket sınırının altında]; yönlendirilmiş yolda 466 da büyük gelir, ilk sürüm yönlendirme desteklemez.

## 3. Bilgi toplama
### 3.1 Kimlik
| Cihaz | Dosya yolundan gelen kimlik | Asıl yol |
|---|---|---|
| M241, M251, M262 | `/sys/OS/Version.ini` (M251'de `version.ini`; M262'de yok) yazılım paketinin denetim dosyası [Ü M241 s.25; M251 s.24]; içerik düzeni bilinmiyor, ham saklanır | Modbus FC43, `modbus-haritalari.md` |
| Omron NJ/NX | 220 satırında CPU modeli (`NJ501-1500` gibi) [Ü W506 böl. 10]. Seri no ve sürüm yok | `ethernet-ip.md`, `fins.md` |
| GOT2000 | 220 satırında yalnız "GOT2000" [Ü GOT] | yok |
| PanelView Plus | `04FE` ile `…\RSLinxNG\CIP Identity\` altında `ProductName`, `ProductCode`, `MajorRevision`, `MinorRevision`, `SerialNumber`, `ProductType`, `Vendor`; `…\RSView Enterprise\MEVersion` [K] | CIP Identity (`ethernet-ip.md`) önce |
| Weintek, Delta, ABB | belgelenmiş alan yok; karşılama metni ham saklanır, model diye yorumlanmaz | — |

### 3.2 Sağlık
**FTP çalışma durumu vermez.** Bağlanabilmek yalnız "dosya sunucusu yanıt veriyor" demektir; `RunMode::Unknown` kalır. İşe yarayan ek bilgiler:
- M241 ve M251: `/usr/Syslog` içinde `PlcLog.txt`, `FwLog.txt`, `crashC1.txt`, `crashC2.txt`, `crashBoot.txt` [Ü M241 s.25-26; M251 s.24]. Çökme dosyalarının varlığı `Info` düzeyinde bildirilir; tarihi bilinmiyorsa arıza sayılmaz. İçerik Schneider desteği içindir, yorumlanmaz. M262'de `crash.txt` ve `LoggerFile_*.mel` [Ü M262 s.31].
- PanelView Plus, GOT, Weintek, Delta, ABB: yok, burada dur.
- Sunucuya en çok on dakikada bir girilir, arada ping atılır. Ping yanıt verirken sunucu iki kez üst üste hata verirse Omron on dakika [Ü W506 s.10-6], ötekiler bir dakika [B] rahat bırakılır.

### 3.3 Değişiklik izi
Hepsinde **`confidence` = `Hint`**; hiçbir üretici dosya tarihini ya da özetini program sağlaması diye tanımlamaz.

| Cihaz | Ucuz iz (her turda) | Güçlü iz (yedekte) | Neyi kaçırır |
|---|---|---|---|
| M241, M251, M262 | `/usr/App` listesindeki ad, boy, tarih; `Application.crc` içeriği (özet olarak, düzeni bilinmiyor) | `Application.app` SHA-256 | **Çalışan** program değil, **saklanan** açılış uygulamasıdır. Çevrimiçi değişiklik açılış uygulamasına kendiliğinden yazılmaz [Ü M241 s.39-41]; o durumda iz değişmez |
| Omron | yedek dosyasının tarihi ve boyu | yedeğin SHA-256'sı | Yalnız yeni yedek alındığını gösterir, program değişikliğini **göstermez**. Aynı programın iki yedeği eşit bayt verir mi bilinmiyor |
| PanelView Plus | `CurrentApp` değeri (**açılış** uygulamasının yolu). Dosya boyu ancak aktarım açılarak öğrenilir: her turda değil, yalnız yedekte | `.mer` SHA-256 | Elle yüklenmiş, açılışta başlamayan uygulama ve aynı adla değiştirilen dosya ucuz izde görünmez |
| GOT, Weintek, Delta, ABB | dosya listesi | dosya özeti | Yalnız veri değişimidir; proje değişikliği diye gösterilmez |

### 3.4 Program okuma: Schneider M241, M251, M262
Yollar [Ü M241 s.24-26; M251 s.24; M262 s.31]:

| Yol | Dosya | İçerik | Sınıf |
|---|---|---|---|
| `/usr/App` | `Application.app` | açılış uygulaması, derlenmiş ikili | CompiledApplication |
| | `Application.crc` | açılış uygulamasının eşi | CompiledApplication |
| | `Application.map` (M241, M251) | belgede açıklaması yok | CompiledApplication |
| | `Archive.prj` | **kaynak proje; yalnız kullanıcı cihaza koyduysa vardır** | EditableSource |
| | `settings.conf`, `OpcUASymbolConf.map` (M241, M251) | OPC UA ayarı ve simgeleri | Configuration |
| `/usr/Cfg` | `Machine.cfg` | son yapılandırma, düz metin | Configuration |
| | `CodesysLateConf.cfg` | başlatılacak uygulamanın adı, yönlendirme | Configuration |
| | `FirewallDefault.cmd` (M262) | güvenlik duvarı betiği | Configuration |
| `/usr/Rcp`, `/usr/Log` | kullanıcı adlandırır | reçete, veri günlüğü | Recipes, History |
| `/usr/Syslog` | 3.2'deki dosyalar | sistem günlüğü | History |

- `Archive.prj` yoksa `missing`'e "kaynak proje cihazda yok" yazılır. Derlenmiş uygulama düzenlenemez; Machine Expert onu düzenlemek için geri alamaz [Ü M241 s.24]. `.app` ile `.crc` **birlikte** saklanır, biri eksikse `restorable` = hayır. İkisi tamamsa bile geri yükleme denenmediği için kesin söz verilmez.
- `/usr/pki` (M262 sertifikaları) **okunmaz ve listelenmez**; anahtar içerebilir [B]. `/sys`, `/data` ve gizli `/usr/Fdr` da alınmaz; tek istisna `/sys/OS/Version.ini`. Gezinme derinliği 3; `/sd0` yalnız kullanıcı isterse [B].
- **Yan etki:** okuma dosyaları değiştirmez; bir FTP bağlantısı dolar (4'ten biri). Dolu sunucuda bağlanmak **başkasının boş duran oturumunu kapattırabilir** [Ü M241 s.92].
- **En iyi hesap:** FTP nesnesinde yalnız `VIEW` hakkı olan grup. Bu hak bağlanma, listeleme, dizin değiştirme ve dosya **indirmeyi** kapsar; yükleme ve silme `ADD_REMOVE`, yeniden adlandırma `MODIFY` ister [Ü M241 s.69; M251 s.69]. Hazır `Function FTP` grubu üç hakkı birden verir, bu iş için fazladır; yönetici yeni grup tanımlayabilir [Ü M241 s.64, 68]. Kurulum yardımında yalnız `VIEW` haklı hesap önerilmelidir.

### 3.5 Program okuma: Omron NJ/NX
FTP kökü `/`; SD kart `/MEMCARD1`. Kart yoksa ya da gücü kapalıysa bu dizin görünmez [Ü W506 s.10-14]. Kökteki `usr`, `bin`, `dev` sisteme aittir, girilmez.

| Dosya | Nerede | İçerik | Sınıf |
|---|---|---|---|
| `NJBackup.dat` (NJ) ya da `NXBackup.dat` (NX) | yedek dizini | denetleyicinin bütün veri grupları, ikili [Ü W501 s.9-71] | DeviceImage |
| `RestoreCommand.ini` | aynı | geri yüklemede hangi grupların işleneceği | DeviceImage |
| `AutoloadCommand.ini` | yedekle birlikte yazılır [Ü W501 s.9-16; V127]; açılışta yalnız `/autoload` içindeki etkindir [Ü W501 s.9-37] | açılışta aktarım ayarı | DeviceImage |

**Yedeği ne başlatır** [Ü W501 s.9-16…9-18] — bu dördü de cihazda dosya **yazar**, sürücü hiçbirini yapmaz:
1. Ön yüzdeki DIP anahtarları (1 kapalı, 2 kapalı, 3 açık, 4 kapalı) ve SD güç düğmesine 3 s basmak → kök dizin.
2. Sistem değişkeni `_Card1BkupCmd.ExecBkup` = TRUE; dizin `_Card1BkupCmd.DirName` içinde. Birim sürümü 1.03 ve sonrası.
3. Sysmac Studio, SD kart penceresi.
4. `BackupToMemoryCard` komutu, birim sürümü 1.08 ve sonrası, kullanıcı programından.

- `ExecBkup` **ağdan (CIP) yazılabilen bir değişkendir: göndermek yazmadır.** Ayrıca eski yedek üzerine yazılır, yazma hatasında eski dosyalar silinir [Ü W501 s.9-16]. Kullanıcıya öneri: programa zamanlanmış `BackupToMemoryCard` koymak.
- **TEHLİKELİ KOMŞULAR, asla yazılmaz:** `_Card1RestoreCmd.Exec` SD karttaki yedeği geri yükler, denetleyiciyi kendiliğinden **sıfırlar** ve PROGRAM kipinde bırakır [Ü W501 s.9-23]. `_Card1PrgTransferCmd.Exec` SD karttaki programı aktarır, **RUN'da da çalışır**, denetleyiciyi sıfırlar ve başlangıç kipi RUN ise makineyi RUN'a geçirir [Ü W501 s.9-39, 9-40]. `_Card1BkupCmd`, `_Card1RestoreCmd`, `_Card1RestoreCmdTarget…`, `_Card1PrgTransferCmd` ile başlayan bütün değişkenler (`ExecVefy` ve `CancelBkup` dahil) hiçbir sürücüde yazılmaz. Adları okunması gereken `_Card1BkupSta` ile neredeyse aynıdır: izin listesi önek değil **tam ad** denetler.
- Durum okuma: `_Card1BkupSta.Done/.Active/.Err` ve `_BackupBusy`; okunması `ethernet-ip.md` kurallarına bağlıdır. **Yedek sürerken dosya okunmaz**: cihaz iki erişimi kendiliğinden ayırmaz [Ü W506]. Bu değişkenler okunamıyorsa: LIST, 60 s bekle, LIST; ad, boy ve tarih aynıysa RETR; sonra bir kez daha LIST [B].
- Kılavuzun örnek ölçümlerinde yedek yaklaşık 30–120 s sürer ve 3–30 MB'dir [Ü W501 s.9-21]. **Yedeğin yaşı mutlaka gösterilir**; cihaz saati yanlış olabilir.
- Safety birimlerinin verisi yedeğe girmez [Ü W501]: `missing`'e yazılır.
- Bir Omron bilgi bankası yazısı dosyayı `Backup.dat` diye anar [T]; W501 ve V127 NJ/NX önekiyle yazar. Sürücü üç adı da arar.
- Dosya düzenlenebilir kaynak değildir; geri yükleme Omron araçlarıyla ya da DIP anahtarıyla yapılır.

### 3.6 Program okuma: PanelView Plus
**FTP yoluyla `.mer` alınamaz (varsayılan ayarda).** A serisinde FTP kökü `\Temp\`, `.mer` dosyaları ise başka dizindedir [Ü PVP7 s.93, 148-151]. B serisinde SFTP kapalı gelir ve hangi dizini açtığı yazılı değildir; `.mer`'lerin durduğu "ME Apps" klasörünü verip vermediği **bilinmiyor**. Ağ paylaşımı iki seride de kapalı gelir. Bu hizmetleri açmak yönetici parolası ister ve sürücünün işi değildir.

**CIP yolu** [K PYMEU; üretici belgesi yok]. FactoryTalk Transfer Utility'nin Ethernet üzerinden yaptığı işin [Ü PVP7 s.71] açık kaynak karşılığıdır:
1. Kimliği oku: üretici 1, ürün türü 24 (insan makine arabirimi) değilse dur. PYMEU ayrıca ürün kodunu ve `MEVersion`'ı kendi listesiyle karşılaştırır, listede yoksa çalışmaz [K]; sürücü de öyle yapmalıdır. Ürün kodu 107 terminal değil, Plus 7 B serisinin içindeki ağ anahtarıdır [K].
2. `04FE` ile `MEVersion` ve `…\RSViewME\Startup Options\CurrentApp` oku. `CurrentApp` **açılışta** başlatılacak uygulamanın tam yoludur; o an **çalışan** uygulama olduğu kanıtlı değildir. Açılış uygulaması tanımlı değilse ve 5.10'da okunamaz [K]. Aynı anahtarın altındaki `StartupOptionsConfig` ve `LoadCurrentApp` açılışta gerçekten başlatılıp başlatılmadığını gösterir (PYMEU `StartupOptionsConfig` = 1'i "uygulamayı başlat" sayar [K]).
3. Yol yalnız şu iki dizinden biri altındaysa ve `.mer` ile bitiyorsa sürdür: `\Application Data\Rockwell Software\RSViewME\Runtime\` ya da sürüm 5 ve öncesi `\Storage Card\Rockwell Software\RSViewME\Runtime\`.
4. `08` ile aç, `53` ile parçaları sırayla oku, boyu yanıttaki dosya boyuyla karşılaştır.
5. **Her durumda** `09` ile kapat; hata, iptal ve zaman aşımı dahil.

- **PYMEU'dan fark:** o, okumadan önce dosyanın varlığını `04FD` sınıfıyla sorar. Bu akış o adımı atlar, çünkü `04FD` yasaktır; atlamanın sonucu denenmemiştir [B]. Yol `CurrentApp`'ten geldiği için dosyanın var olması beklenir, ama kesin değildir: dosya silinmiş olabilir. `08` hata dönerse yeniden deneme yok.
- PYMEU'nun deneme tablosu: PanelView Plus 5.10, Plus 6 (6.0–12), Plus 7 A serisi (8–15), **B serisi (12, 14, 15): denenmiş**; dipnot yalnız yeniden başlatmanın çalışmayabileceğini söyler [K]. 13 sürümü tabloda yoktur, 3.10–5.00 denenmemiştir.
- Sonuç `HmiRuntime`: `.mer` çalışma dosyasıdır, `.apa` projesi değildir. İçinden kaynak geri alınabilmesi oluşturulurken verilen ayara bağlıdır [B]; sürücü dönüştürme yapmaz.
- Öteki `.mer` dosyalarının **listesi alınamaz**: PYMEU listeyi `04FD` işleviyle ürettirir ve bu işlem terminalde geçici dosya yazar. Yalnız açılış uygulaması okunur; `missing`'e "terminaldeki öteki uygulamalar listelenemedi; çalışan uygulama açılış uygulamasından farklı olabilir" yazılır.
- **Yan etkiler:** işlev çağrısı (`04FD`) ve **dosya aktarımı** (`08`, `53`) terminalde tanı penceresi açabilir [K belge metni]; kayıt defteri okuması bunların arasında sayılmaz. Yarım kalan aktarım örneği açık kalır ve PYMEU bu durumda yeniden başlatma önerir. Bu yüzden ilk sürümde **varsayılan kapalı**, kullanıcı cihaz başına açar, tezgâhta denenmeden üretimde önerilmez.
- **Çelişki, bilerek:** `ethernet-ip.md` 04FD–04FF sınıflarını tümüyle yasaklar. Bu akış uygulanırsa ayrı sürücü ve ayrı izin listesi olmalı; öteki listeye istisna eklenmemelidir.

**PanelView 5000:** View Designer yardımının arama özetine göre terminal yalnız FTP **istemcisidir** [T; sayfa açılamadı]; sunucu belgesi bulunamadı. `Unsupported`; yol View Designer ile kullanıcı yedeği.

### 3.7 HMI verisi: GOT2000, Weintek, Delta, ABB
| Cihaz | Yol | Dosyalar | Orada olmayan |
|---|---|---|---|
| GOT2000 [Ü GOT s.10-258…10-272] | sürücü harfi + dizin, örnek `A:/snapshot`; A, B, C, E, F, G, V modele göre; yol en çok 78 karakter | `.CSV`, Unicode `.TXT` (alarm, işlem, günlük, reçete), `.BMP`, `.JPG`, `.3GP` | proje; `.OUT`, `.FON`, `.INI`, `.PRF`. İkili `.G2*` yalnız GS400.b8 açıkken ve iki tür dışında |
| Weintek [Ü WT32 s.32-2…32-4] | `/datalog`, `/eventlog`, `/recipe` | geçmiş; `recipe.rcp`, `recipe_a.rcp` | proje dosyası belgede geçmez |
| Delta DOP-100 [Ü DOP s.227-231] | kök = USB bellek (varsayılan) ya da SD kart | alarm, geçmiş, reçete, işlem günlüğü; adlar yazılı değil | proje dosyası belgede geçmez |
| ABB CP600 [Ü PB1 s.116, 182, 279-280; PB2 s.175-176, 297] | çalışma dizini; USB ve SD yalnız ek dizin tanımlanırsa | `var/log/logger.txt`; gerisi listelenmemiş | proje dosyalarının listesi verilmemiş |

- Sınıf: reçete → Recipes; alarm, olay, günlük, resim, video → History. `restorable` = hayır; "HMI projesi" `missing`'e yazılır.
- **GOT:** giriş sonrası oturum **yazma kipindedir** [Ü s.10-267]. Sürücü girişten hemen sonra `gtrd` komutuyla okuma kipine geçer; ret gelirse oturumu kapatır. `gtrd` istemci tarafında `quote gtrd` diye yazılır, hatta çıkan satır `gtrd` + CR LF'dir [B: `quote`'un genel davranışı]. GS400.b8'i sürücü **açmaz** (yazmadır). `.G2*` dosyalarının GT Designer3 "yedek verisi" olarak kullanılabildiği yazılır, ama kastedilen günlük ve reçete ikili dosyalarıdır; proje yedeği diye sunulmaz.
- **GOT istemci sayısı çelişkili:** aynı kılavuz hem GS404 ile 1–4 istemci der (s.10-258, 10-275), hem bir GOT'a tek istemci bağlanabileceğini yazar (s.10-259, 10-271). Sürücü tek oturum açar.
- **Weintek:** dosya saatleri UTC+0'dır. Reçete belleği dakikada bir dosyaya yazılır, en son değişiklik eksik olabilir. "FTP client can modify USB/SD data" seçeneği açıksa hesap USB/SD'de silebilir: sürücünün izin listesi tek güvencedir. SD ya da USB çıkarılmadan önce FTP kesilmelidir.
- **Weintek proje yükleme portları** (20248; cMT'de 80/443) ayrı bir işlevdir [Ü WTPORT]; istek biçimi belgelenmemiştir, sürücü dokunmaz.
- **Delta:** şifreleme yok. Anonim hesap dosya **indiremez** ama yeniden adlandırabilir [Ü DOP]; bu yüzden anonim giriş işe yaramaz.
- **ABB, JMobile:** FTP yetkisi kullanıcı grubuna göre verilir ve "salt okuma" seçeneği vardır [Ü PB1 s.182; PB2 s.175; JM s.409-410]: kurulum yardımında salt okuma hesabı önerilir. Belgelenmiş varsayılan hesap güvenlik yönetimi kapalıyken geçerlidir, yazma da yapabilir.
- **ABB:** proje aktarımı HTTP komutlarıyla paneli aktarım kipine alır ve çalışan projeyi durdurur [Ü PB2 s.55, 107]: yasak. Kökteki dosyalar yalnız **listelenir**; içlerinden yalnız `logger.txt` alınır, ta ki bir cihazda kök içeriği görülene dek.

### 3.8 Siemens ve LS: neden durulur
- **Comfort Panel** web sunucusu (HTTP) dosya gezgini sayfası (`Browse.html`), durum sayfası (`StatusDetails.html`) ve başlangıç sayfası verir [Ü SWEB s.5-7]. Aynı sunucunun `Control.html` sayfası çalışma ortamını başlatıp durdurur ve reçete ile kullanıcı verisini içe aktarır; `Browse.html` cihaza **dosya yazabilir** de [Ü SWEB s.6-7]. Oturum açma ve indirme isteklerinin biçimi yayımlanmamıştır: istek uydurulmaz, sürücü durur. FTP ya da SFTP sunucusu okunan belgelerde yok.
- **Unified Comfort Panel:** web sunucusu Comfort'taki gibi değildir [Ü SGEÇ s.14]; kayıt ve reçeteleri uzaktan almak için hazır çözüm olmadığı, Edge uygulaması gerektiği yazılır [Ü SGEN s.6-7]. Kullanım kılavuzunda FTP/SFTP sunucusu geçmez; ağ sürücüsü istemci işlevidir [Ü UCP].
- İkisinde de tam yedek ProSave ya da TIA Portal ile alınır. Unified yedeğinden önce proje **kapatılır** [Ü UCP s.128]; panelin kendi menüsünden alınan yedek ise paneli başta ve sonda **yeniden başlatır** [Ü UCP s.107]. Sonuç `.brf` ile numaralı eşleridir: uzaktan başlatılmaz, dosya içe aktarılır.
- **LS iXP2/iXP:** belgelenen FTP işlevi **istemcidir** [Ü XPB s.4-455]. Bir dipnot iXP2/eXP2 üzerinde çalışan FTP sunucusundan söz eder, ama ayar, port, hesap ve dizin yoktur [Ü s.4-456]. Proje portu 2143 (XGT) ve 2144'ün [Ü s.2-190] iletileri yayımlanmamıştır. `Unsupported`.

### 3.9 Giriş ve çıkışlar
2026-12-29'da eklendi. **Sürücü hiçbir ailede giriş ve çıkış okumaz** (`Unsupported`, cihaza bağlanmadan).

FTP yalnız dosya taşır: komutları oturum, dizin ve dosya içindir, bir klemensin ya da değişkenin değerini soran komut yoktur [Ü RFC 959 böl. 4.1: https://www.rfc-editor.org/rfc/rfc959#section-4.1].

| Cihaz | Dosyalarda ne var | Anlık değer için |
|---|---|---|
| M241, M251, M262 | `/usr/Log` içindeki günlükler programın yazdığı eski değerlerdir | `modbus-haritalari.md`, "Giriş ve çıkışlar" |
| Omron NJ/NX | yedek ikilidir [Ü W501 s.9-71]; içinden değer okunmaz | `fins.md` bölüm 11, `ethernet-ip.md` bölüm 8 |
| GOT2000, Weintek, DOP-100 | geçmiş ve alarm dosyaları | panelin bağlı olduğu PLC'nin kendi sürücüsü |

Günlük dosyasındaki son satır şimdiki durum değildir; bu yüzden dosyalardan giriş ya da çıkış değeri üretilmez.

## 4. Örnek çerçeveler
FTP satırları metindir ve CR LF ile biter. CIP iletileri PYMEU düzenine göre **elle kuruldu**, uzunlukları betikle üretildi; gerçek kayıt değildir.

**Ham bayt örneği**, `USER otc-oku`: `55 53 45 52 20 6F 74 63 2D 6F 6B 75 0D 0A` (elle kuruldu)

**Omron oturumu** (yanıt kodları W506 böl. 10'daki örnekten; adlar ve sıra elle kuruldu)
```
S 220 NJ501-1500 FTP server ready.
C USER otc-oku        S 331 Password required for otc-oku.
C PASS ********       S 230 User otc-oku logged in.
C TYPE I              S 200 …
C CWD /MEMCARD1       S 250 CWD command successful.
C PASV                (ret gelirse ve izin varsa PORT)
C LIST                S 150 …  [veri bağlantısı]  S 226 …
C RETR NJBackup.dat   S 150 …  [veri bağlantısı]  S 226 …
C QUIT                S 221 …
```
Dolu sunucu: `530 FTP server busy, Goodbye.` [Ü W506]

**GOT2000 yanıtları** [Ü GOT s.10-265…10-275]: `220 GOT2000 FTP server ready.` · `331 Password required.` · `230 User logged in.` · `530 Not logged in.` · `421 Session limit reached, closing control connection` · `200 TYPE is now BINARY.` · `257 "A:/snapshot" is current directory.` · `550 snap0010.bmp:No such file or directory.` · `501 NLST: Options not supported`

**M241 açık FTPS** (RFC 4217 akışı, elle kuruldu; M241 yanıt metinleri bilinmiyor): `220` · `AUTH TLS` → `234` · TLS el sıkışması · `PBSZ 0` → `200` · `PROT P` → `200` · `USER` → `331` · `PASS` → `230` · `TYPE I` · `PASV` · `LIST /usr/App`

**PanelView Plus** (CIP iletisi, zarfsız; `51`, `08`, `53`, `09` istek, `D1`, `88`, `D3`, `89` yanıt)

| Ne | Bayt |
|---|---|
| `MEVersion` oku | `51 03 21 00 FE 04 24 00 48 4B 45 59 5F 4C 4F 43 41 4C 5F 4D 41 43 48 49 4E 45 5C 53 4F 46 54 57 41 52 45 5C 52 6F 63 6B 77 65 6C 6C 20 53 6F 66 74 77 61 72 65 5C 52 53 56 69 65 77 20 45 6E 74 65 72 70 72 69 73 65 5C 4D 45 56 65 72 73 69 6F 6E 00` |
| yanıt "11.00.25.230" (değer uydurma) | `D1 00 00 00 00 00 00 00 00 00 00 00 31 31 2E 30 30 2E 32 35 2E 32 33 30 00` |
| `DEMO.mer` okuma aç, 466 | `08 03 21 00 FF 04 24 00 00 00 D2 01 5C 41 70 70 6C 69 63 61 74 69 6F 6E 20 44 61 74 61 5C 52 6F 63 6B 77 65 6C 6C 20 53 6F 66 74 77 61 72 65 5C 52 53 56 69 65 77 4D 45 5C 52 75 6E 74 69 6D 65 5C 44 45 4D 4F 2E 6D 65 72 00` |
| yanıt: örnek 1, 1000 bayt | `88 00 00 00 00 00 00 00 01 00 D2 01 E8 03 00 00` |
| parça 1 oku | `53 03 21 00 FF 04 24 01 01 00 00 00` |
| yanıtın başı, 466 bayt veri izler | `D3 00 00 00 00 00 00 00 01 00 00 00 D2 01` |
| bitiş | `D3 00 00 00 00 00 00 00 00 00 00 00 02 00 FF FF` |
| kapat | `09 03 21 00 FF 04 24 01` |
| yanıt | `89 00 00 00` |

1000 baytlık dosya: parça 1 ve 2 466, parça 3 68 bayt, parça 4 isteğine bitiş yanıtı [B: PYMEU döngüsünden].

**Benzetici için:** yazma komutu ya da yasak CIP iletisi gelirse sınama düşmeli. Senaryolar: girişten önce 530, **girişten sonra 530** (GOT), 421, 550, dolu sunucu, yarıda kesilen veri kanalı (226 gelmez), okuma sırasında boyu değişen dosya, tanınmayan LIST satırı, `Archive.prj` yok, kart takılı değil, PanelView'da ileti örneği 0 değil.

## 5. İzinli komutlar
### 5.1 FTP
| İzinli | Koşul | Yan etki |
|---|---|---|
| `USER`, `PASS` | kullanıcının girdiği bilgi; tek deneme | oturum açar, bağlantı sayısından biri dolar; cihaz günlüğüne düşebilir [B] |
| `AUTH TLS`, `PBSZ 0`, `PROT P` | FTPS | yok |
| `TYPE I` | tek biçim | oturum ayarı |
| `PWD`, `CWD`, `CDUP` | izinli dizin listesi | oturum ayarı |
| `PASV`, `EPSV`; izinle `PORT` | | cihazda veri portu açar |
| `LIST`, `NLST` | seçeneksiz | yok; GOT klasör başına 500'den az dosya önerir |
| `RETR` | izinli yol ve uzantı | dosya okuma; cihaz kilidi belgelenmemiş. İşlemciyi yormamak için tek dosya, tek oturum |
| `SIZE`, `FEAT`, `SYST`, `NOOP` | isteğe bağlı; `SIZE` yalnız `TYPE I` sonrası | yok |
| `gtrd` | **yalnız GOT2000** | oturumu okuma kipine alır |
| `QUIT` | her çıkışta | oturumu kapatır |

**Yalnız onaylı geri yüklemede, M241/M251/M262'de:** `STOR` ve `DELE`. Bakım izninden türeyen bir `Goal` olmadan ikisi de gönderilmez; izinle bile yalnız 5.3'teki sekiz dosya adına, o klasöre girilmişken ve ikili kipte açılır. `Application.app` ile `Application.crc` hiçbir zaman silinmez, yalnız değiştirilir.

**Asla:** `STOU`, `APPE` (yazma) · `RMD`, `XRMD`, `RMDA` (silme) · `RNFR`, `RNTO`, `MKD`, `XMKD` · `SITE` ve alt komutları · `ALLO`, `REST`, `SMNT`, `REIN`, `ACCT` · `MDTM`, `MFMT`, `MFCT`, `MFF` (zaman ve öznitelik yazma) · `STRU`, `MODE` (gerek yok) · `CCC` (şifrelemeyi kapatır) · `gtwr`, `gtds` ve öteki GOT özel komutları · bu listede olmayan her metin. Denetim komut sözcüğüne göre, büyük/küçük harf ayırmadan ve satır **gönderilmeden önce** yapılır; tek yazmada tek satır olur.
- Sunucu tarafı neden önemsiz sayılamaz: M241'e FTP ile yazılan dosya sonraki açılışta etkin olur [Ü s.53]; Omron `rename` var olan dosyanın üzerine yazar [Ü W506 s.10-13]; GOT'ta yarım yazma eski dosyayı siler [Ü s.10-271] ve bazı dosyaların silinmesi paneli bozabilir [Ü s.10-271].
- Dosya adları cihazdan geldiği için güvenilmezdir: CR, LF ya da NUL içeren ad gönderilmez; `..` ve mutlak yol sunucudaki izinli dizinin ve yereldeki yedek klasörünün dışına çıkamaz.

### 5.2 PanelView Plus CIP
| İzinli | Denetlenecek koşul | Yan etki |
|---|---|---|
| `01`, sınıf 01, örnek 1 | `ethernet-ip.md` ile aynı | yok |
| `51`, sınıf 04FE, örnek 0 | anahtar sabit listede: `CIP Identity\*`, `MEVersion`, `CurrentApp`, `StartupOptionsConfig`, `LoadCurrentApp` | bilinen yok; PYMEU sessiz kipte de bunu kullanır [K] |
| `08`, sınıf 04FF, örnek 0 | **ilk veri baytı `00`**, ikincisi `00`, yol 3.6'daki iki dizinden birinde, `.mer`, `..` yok | aktarım örneği açar |
| `53`, sınıf 04FF | yalnız bizim açtığımız örnek | yok |
| `09`, sınıf 04FF | yalnız bizim açtığımız örnek; **örnek 0 asla** | aktarım örneğini kapatır |

**Asla:** `08` + ilk bayt `01` (terminale dosya yazma) · `52` (parça yazma) · `10` (öznitelik yazma; PYMEU terminale yazmadan önce örnek 1'e gönderir) · `0E` (04FF'de yalnız yazma akışında kullanılan hazır mı sorusu; anlamı bilinmiyor) · `05` ve `07` (sıfırla, durdur) · **sınıf 04FD, bütün hizmetler** (dosya silme, dizin açma, program çalıştırma ve sonlandırma, yeniden başlatma aynı kapıdan geçer) · 04FE'de `51` dışındaki her hizmet.
Okuma ile yazma arasında **tek veri baytı** vardır; engelleme sınaması hizmet koduyla yetinemez.

### 5.3 Geri yükleme: Schneider M241, M251, M262
Kaynak: M241 kılavuzu EIO0000003059.07 (12/2023) s.21-26, 50-53, 64-69. Kılavuz, açılış uygulaması dosyalarını FTP ile yüklemeyi bir indirme yolu olarak anlatır; dosyalar bir sonraki açılışa kadar etkisizdir. Kod: `ftp/restore.rs`, `SchneiderWriter`. **Simülatörde denendi, gerçek kontrolcüde denenmedi.**

| Sıra | Dosya | Sürümde yoksa |
|---|---|---|
| 1 | `/usr/Cfg/Machine.cfg`, `/usr/Cfg/CodesysLateConf.cfg` | cihazdaki kalır: kontrolcüye ulaşmayı sağlayan tek ayar olabilir |
| 2 | `/usr/App/settings.conf`, `OpcUASymbolConf.map`, `Application.map`, `Archive.prj` | cihazdaki silinir: başka bir uygulamaya aittir |
| 3 | `/usr/App/Application.app`, hemen ardından `Application.crc` | ikisi de yoksa ya da biri eksikse hiç başlanmaz |

- Hesapta FTP için `VIEW` ve `ADD_REMOVE` hakları gerekir. Yazma reddedilirse hiçbir şey değişmemiştir.
- Yazmadan önce bu dosyaların cihazdaki hâli okunur ve bellekte tutulur. Aynı olan dosya yazılmaz.
- Yazdıktan sonra bütün dosyalar yeniden okunur ve bayt bayt karşılaştırılır. Tutmazsa üç kez yeni oturumla denenir, sonra önceki dosyalar geri konur ve onlar da okunup karşılaştırılır.
- Önceki dosyalar da geri konamazsa sonuç "cihazda ne olduğu bilinmiyor" olur ve kontrolcünün yeniden başlatılmaması istenir: yarım bir `/usr/App` ancak bir sonraki açılışta ortaya çıkar.
- Yeniden başlatma kişiye bırakılır. O açılışta kalıcı değişkenler soğuk başlatmadaki gibi gider ve projedeki başlangıç kipi makineyi RUN'a geçirebilir.
- Güvenlik duvarı kuralları (`FirewallDefault.cmd`), reçeteler, günlükler ve kullanıcılar yazılmaz.
- **Gerçek cihazda görülmesi gerekenler:** `.app` ile `.crc` uyuşmazsa kontrolcünün ne yaptığı, dosyaların yazılma sırasının önemli olup olmadığı, M262'nin yeni yazılımındaki dosya yolları.

## 6. Korumalı cihaz
| Cihaz | Belirti | Sürücü sonucu |
|---|---|---|
| Her FTP sunucusu | girişten önce `530` (girişten sonrası: 2.1) | `Auth`; yeniden deneme yok |
| M241, M251, M262: ilk kullanıcı ya da parola belirlenmemiş | giriş hiç kabul edilmez [Ü M241 s.63; M251 s.62; M262 s.85] | `Auth`; ileti: "cihazda FTP kullanıcısı tanımlı olmayabilir" |
| M241, hak eksik | giriş olur, liste ya da `RETR` reddedilir; kod belgelenmemiş | dosya `missing`'e; hepsi reddedilirse `Protected` |
| M241, düz FTP denenmiş | TLS istendiğini bildiren kod belgelenmemiş | FTPS öner; ayarı gevşetmeyi (1106) **önerme** |
| Omron "program kaynağını aktarma" ve veri koruması [Ü W501 s.8-45…8-47] | FTP'de **görünmez**; yedek dosyası yine oluşur | yedeğin yanında "içindeki kaynak korumalı olabilir" notu |
| Omron "SD karta yedeği yasakla" ayarı [Ü W501 s.9-35] | FTP'de **görünmez**; ön yüz, sistem değişkeni ve Sysmac Studio yedeği çalışmaz, `BackupToMemoryCard` komutu yine çalışır. Sonuç: yedek dosyası yok ya da eski | `missing`'e; ayarı kapatmayı **önerme** |
| Omron paket süzgeci, FTP kapalı | bağlantı kurulmaz | `Unreachable`; ileti ayarı söyler |
| GOT2000 | `530`, `421`; SD kapağı ya da anahtarı kapalıyken okuma başarısız [Ü s.10-273] | `Auth`, `Precondition` |
| PanelView Plus B serisi | koruma belirtisi yazılmamış; PYMEU yalnız yeniden başlatmanın çalışmayabileceğini söyler [K] | `08` hata dönerse dur, yanıttaki durum kodunu sakla |
| PanelView `.mer` dosyasına konmuş koruma | aktarımda görünmez [B] | dosya olduğu gibi saklanır, açılmaz |
| ABB, JMobile | izinli IP listesi dışından bağlantı | `Unreachable` ya da `Auth`; belirtisi yazılmamış |

Sürücü hiçbir durumda parola tahmin etmez, belgelenmiş varsayılanı denemez, korumayı kaldıran ayarı önermez.

## 7. Emin olunmayanlar
1. **PanelView Plus CIP akışının tamamı** tek açık kaynak projeye dayanır; üretici belgesi ve gerçek kayıt yok. Yarım kalan aktarımın terminali ne kadar etkilediği, `04FD` adımını atlamanın sonucu ve `CurrentApp`'in çalışan uygulamayla aynı olup olmadığı bilinmiyor. Yanıtlardaki "bilinmiyor" alanlarının anlamı PYMEU'da da yazılı değildir.
2. **M262** yalnız 10/2019 ve 05/2020 baskılarından; yeni yazılımda FTPS'nin varsayılan olduğu yalnız Machine Expert V2.2 yardımının arama özetinden [T], dosya yollarının yeni yazılımda aynı kaldığı ise hiç doğrulanmadı. Sürücü önce `AUTH TLS` dener.
3. `Application.crc` düzeni ve hangi dosyayı kapsadığı yazılı değil; sürücü yorumlamaz.
4. M241 hak tablosu (s.69) sütun düzeniyle yeniden okundu: `VIEW` bağlanma, listeleme, dizin değiştirme ve indirmeyi kapsar. Yalnız `VIEW` haklı bir grubun `/usr/App` içini gerçekten görüp görmediği cihazda denenmedi.
5. Omron FTP sunucusunun `PASV` desteği ve bütün cihazlarda LIST satır biçimi bilinmiyor.
6. Omron yedek adı: iki kılavuzda önekli, bir bilgi bankası yazısında `Backup.dat`.
7. GOT2000 istemci sayısı kendi içinde çelişkili; dosya yok hatasının 530 mu 550 mi geldiği de öyle; `gtrd` satırının ham biçimi [B]; okunamayan iki ikili türden birinin uzantısı metin çıkarımında eksik kaldı.
8. PanelView Plus 7: A serisi varsayılanları s.123'teki tabloyla doğrulandı (FTP açık, dosya sunucusu ve VNC kapalı). Port tarama tablosu (21, 80, 139, 443, 44818 açık) yalnız bir satıcı sitesinden [T]. B serisinde SFTP'nin verdiği klasör yazılı değil; ilk sürümde olmadığı yazılan hizmetler ViewPoint ve VNC'dir, SFTP için böyle bir not yoktur [Ü s.174-175].
9. PanelView 5000 bilgisi yalnız arama özetinden. LS iXP2 FTP sunucusu tek dipnottan.
10. ABB CP600 FTP kökünün içeriği ve PB610'un yeni sürümlerinin FTPS'ye geçip geçmediği. JMobile pasif port aralığı iki yerde farklıdır: 18756–18759 (s.675) ve 18756–18760 (s.723).
11. Siemens port listeleri (80917729, 8970169) okunamadı. Panellerde dosya hizmeti olmadığı **kanıtlanmış değildir**; yalnız okunan belgelerde yoktur.
12. Weintek ve ABB'de boşta kapanma, Weintek'te aynı anda bağlantı sayısı.
13. Dosya okumanın denetleyici çevrim süresine etkisi hiçbir kılavuzda yazmaz; büyük dosyada (Omron yedeği 30 MB olabilir) önce tezgâhta ölçülmelidir.
14. Örtük FTPS akışı ve `gtrd` satırının ham biçimi yalnız genel bilgiden [B].

**Henüz yazılmaması gerekenler:** PanelView Plus CIP akışının tamamı (tezgâhta bir terminalde denenene kadar; yönlendirilmiş yol hiç) · PanelView'da `04FD` ya da `0E`/`10`/`52` kullanan her şey · Omron yedeğini uzaktan başlatmak ve `_Card1…Cmd` değişkenlerine dokunan her şey · GOT `.G2*` okuma ve GS400.b8 · GOT'ta `gtrd` kabul edilmeden dosya okuma · ABB kökünden `logger.txt` dışında dosya indirme · M262'de sabit dosya yolu varsayımı (önce listele, yoksa dur) · Weintek proje portları · Siemens Comfort web sayfaları · JMobile örtük FTPS, bir cihazda denenmeden.

## Kaynaklar
- **M241**: Schneider, *Modicon M241 Logic Controller Programming Guide*, EIO0000003059.07. https://jgautomatisatie.be/wp-content/uploads/2024/02/Schneider-Modicon_M241-Programming-Guide-EN-EIO0000003059-07.pdf
- **M251**: Schneider, *Modicon M251 Logic Controller Programming Guide*, EIO0000003089.11. https://download.se.com/files?p_Doc_Ref=EIO0000003089&p_enDocType=User+guide
- **M262**: Schneider, *Modicon M262 Programming Guide*, EIO0000003651.04, 05/2020, https://daxautomacao.com.br/wp-content/uploads/2020/09/M262-Guia-de-Programacao_compressed.pdf ; önceki baskı EIO0000003651.01, 10/2019: https://res.cloudinary.com/sonepar-fr/raw/upload/s--CdRvO83---/v1/documents/1887/TM262M35MESS8T_NOTICE_13.pdf
- **W506**: Omron, *NJ/NX Built-in EtherNet/IP Port User's Manual*, W506-E1-37. https://files.omron.eu/downloads/latest/manual/en/w506_nj_nx-series_cpu_unit_built-in_ethernet_ip_port_users_manual_en.pdf?v=3 · **W501**: Omron, *NJ/NX CPU Unit Software User's Manual*, W501-E1-49. https://files.omron.eu/downloads/latest/manual/en/w501_nj_nx-series_cpu_unit_software_users_manual_en.pdf · **V127**: Omron, *NJ/NX/NA Backup and Restore IAG Practices Guide*, V127-E1-05, s.2-5-1. https://files.omron.eu/downloads/latest/manual/en/v127_nj_nx_na-series_backup_and_restore_iag_practice_guide_en.pdf?v=2
- **GOT**: Mitsubishi, *GT Designer3 (GOT2000) Screen Design Manual*, SH(NA)-081220ENG-BC, böl. 10.16, s.10-256…10-275. https://dl.mitsubishielectric.com/dl/fa/document/manual/got/sh081220eng/sh081220engbc.pdf
- **WT32**: Weintek, *EasyBuilder Pro User Manual*, böl. 32, V6.10.01. https://www.rusavtomatika.com/upload_files/documents/weintek/EBPro/UserManual/eng/UserManual_separate_chapter/Chapter-32-FTP-Server-Application-UserManual-eng.pdf · **WTPORT**: FAQ 34, TCP port listesi. https://dl.weintek.com/public/Document/FAQ/FAQ_34_TCP_Port_List_eng.pdf
- **PVP7**: Rockwell, *PanelView Plus 7 Performance Terminals User Manual*, 2711P-UM008I-EN-P, 02/2022. https://kirby-assets.roccommerce.net/files/_kirby/5/7/5/3160680.pdf · Port tablosu [T]: https://servodynamics.com.vn/tcp-and-udp-ports-used-by-panelview-plus-6-and-panelview-plus-7-terminals/
- **PYMEU**: aawilliams85/pymeu, MIT. https://github.com/aawilliams85/pymeu (yalnız davranış okundu, kod alınmadı)
- **SWEB**, **SGEN**: Siemens, kayıt no 109476153, web sunucusu belgesi V1.0 05/2015 ve genel belge V3.0 09/2021. https://cache.industry.siemens.com/dl/files/153/109476153/att_848919/v1/109476153_Remote_Panels_Webserver_DOKU_en.pdf · https://cache.industry.siemens.com/dl/files/153/109476153/att_1082669/v4/109476153_Remote_Panels_General_V17_DOC_en.pdf · **SGEÇ**: Siemens, kayıt no 109768002, Comfort'tan Unified'a geçiş, V1.0 07/2020. https://www.gothightech.com/resources/pdf/Manual%20-%20Switching%20from%20Comfort%20Panels%20to%20Unified%20Comfort%20Panels.pdf · **UCP**: Siemens, *Unified Comfort Panels Operating Instructions*, A5E46641217-AA, 03/2020. https://cache.industry.siemens.com/dl/files/257/109773257/att_1019074/v1/hmi_unified_comfort_panels_operating_instructions_enUS_en-US.pdf
- **DOP**: Delta, *DOP-100 New Functions Operating Instruction Manual*, 11/2017. https://www.deltronic.ru/content/files/DOP-100_New_Functions_Operating_Instruction_Manual-20171101.pdf
- **PB1**: ABB, PB610 V1.91, 3ADR059001M0206, 2015-03-10. https://library.e.abb.com/public/14db91ea9daf49949714bd31d1d05bd5/3ADR059001M0206.pdf · **PB2**: PB610-B Rev 2.00, 3ADR059056M0201, 2015-11-13. https://library.e.abb.com/public/5feefbf93843477e8dcc8b33720614b2/3ADR059056M0201_PB610-B_Panel_Builder_600_EN.pdf · **JM**: Exor, *JMobile Studio User Manual* v407-SP1, 2026-10-12, s.289, 409-410, 674-675. https://doc.exorint.net/jmobile/v4.07/pdf/JMobile_Studio_en.pdf · **XPB**: LS Electric, *XP-Builder User Manual* 3.50. https://eamentablo.com/wp-content/uploads/2022/06/XP-Builder-User-Manual_eng.pdf
- **RFC**: 959, 2428, 3659, 4217. https://www.rfc-editor.org
