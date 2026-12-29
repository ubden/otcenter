# EtherNet/IP, CIP ve PCCC (Rockwell Logix, Micro800, SLC 500, MicroLogix, PLC-5)

Denetim: 2026-12-29, ikinci okuma. Kapsülleme, CIP durum ve hizmet kodları, PCCC komut adları Wireshark ve pycomm3 kaynağıyla; 0xAC, 4C, etiket ve şablon düzeni PM020 ile; Logix durum bitleri RM003 s.182 ile; PCCC komut tablosu, STS, 06/03 baytları, A2 ve 0F/01 düzeni DF1 ile; S dosyaları SLC, ML14, PLC5 (iki OCR kopyası) ile; MicroLogix tehlikesi makalenin metniyle karşılaştırıldı; bölüm 4'ün bütün uzunlukları yeniden hesaplandı. Yeniden açılmayanlar: ODVA kayıtları, Micro850 kaydı, pymeu, forum yazısı. Gerçek cihaz kullanılmadı.
Sürücü denetimi: 2026-12-29. DF1 (06/03, A2, 0F/01, STS), SLC, ML14, RM003, EIP ve MicroLogix makalesi yeniden açıldı; düzeltilen yerler: 2.4 (2103), 2.5 (D2), 3.1 (AEN), 3.4, 3.6 ve 3.9 (ana hata varken kip), 7.8.

Hedef: Rockwell denetleyicileri için yalnız okuyan sürücü (`cip`) ile benzeticisi; ayrıca başka markaların List Identity ile tanınması. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir.

İşaretler: **[Ü]** üretici belgesi okundu · **[K]** çalışan bir uygulamanın kaynak kodu okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim, çıkarımım ya da tasarım önerim.
Kısaltmalar (künyeler sonda): **PM020** veri erişimi · **PM015** bilgi ve durum · **PM014** hatalar · **PM012** iletiler · **RM003** Logix genel komutlar · **EIP** açık ileti kılavuzu (2001) · **DF1** 1770-6.5.16 · **SLC** 1747-RM001G · **ML14** 1766-RM001F · **PLC5** 1785-7.1 · **UM005** Micro820.
Sayılar aksi yazılmadıkça onaltılıktır; "ondalık" ve dosya adresleri (S:57, N7:0) ondalıktır. CIP ve PCCC alanları **küçük uç önce** gider; tek istisna List Identity içindeki soket adresidir (büyük uç önce).

## 1. Kapsam
| Aile | Kimlik | Çalışma kipi | Değişiklik izi | Program okuma |
|---|---|---|---|---|
| ControlLogix, CompactLogix, GuardLogix | 0x01, arka panel yoluyla | 0x01 durum sözcüğü | 0xAC (ipucu); AuditValue yalnız etiket kopyasıyla | **mantık okunamaz**; etiket ve UDT listesi okunur |
| Micro800 | 0x01, doğrudan | 0x01 öznitelik 8 (tek kaynak) | **yok** | **yok** |
| SLC 5/03, 5/04, 5/05 | PCCC 06/03 | S:1 | RPC basamağı varsa kesin; yoksa program ID (ipucu) | uygulanamaz (3.10) |
| MicroLogix, SLC 5/01, 5/02 | PCCC 06/03 | S:1 | program ID (ipucu); RPC, MicroLogix 1400'de var | uygulanamaz |
| PLC-5 Enhanced, Ethernet | PCCC 06/03 | 06/03 bayt 1 | **S:57 program sağlama toplamı**, düzenleme zamanı | kapsam dışı (3.10) |
| PanelView Plus, Omron NJ/NX, Schneider M580 | List Identity, 0x01 | **yok** | **yok** | **yok** |

**Kapı ve taşıma**
- TCP ve UDP 44818 (AF12) [Ü EIP s.20-23; K Wireshark]. UDP 2222 G/Ç trafiğidir, dokunulmaz [K Wireshark]. CIP Security kapısı 2221'dir [K Wireshark]; bu sürücü TLS konuşmaz.
- List Identity oturumsuzdur, TCP'den de UDP'den de sorulur; pycomm3 taramayı UDP yayını ile yapar [K]. Tarama yayını yalnız kullanıcı isterse yapılmalıdır [B].
- **SLC 5/05 ve PLC-5E'de EtherNet/IP en az şu bellenimle gelir:** SLC 5/05 Seri A OS501 FRN5, Seri B ve C hepsi; PLC-5E Seri C Rev N.1, D Rev E.1, E Rev D.1; 1785-ENET Seri B Rev A [Ü EIP s.6]. Eskiler Rockwell'in önceki CSP protokolünü konuşur (TCP 2222 [B]); bu not CSP'yi kapsamaz → `Unsupported`. RS-232, DH+, DH-485, ControlNet de dışarıdadır.
- MicroLogix 1000, 1200, 1500 Ethernet'e 1761-NET-ENI ile çıkar [Ü EIP]; 1100 ve 1400'de Ethernet yerleşiktir [B]. SLC 500'de yerleşik Ethernet yalnız 5/05'tedir; ötekiler ancak böyle bir geçitle görünür [B].

**Bağlantı sayısı (ondalık).** CompactLogix 5370 ve ControlLogix 5570: 10 bağlantısız ileti tamponu, en çok 40; dolunca iletiler başarısız olur [Ü PM012 s.14-16]. Micro820: toplam 24; en çok 24 sunucu, 16 istemci [Ü UM005 s.47-49]. Micro850: 16 sunucu [T]. Diğerleri okunamadı; sayı varsayılmaz.
Öneri [B]: cihaz başına **tek TCP oturumu, aynı anda tek istek**, bağlantısız ileti (UCMM), okuma aralığı en az 1 s, iş bitince UnRegisterSession. Forward Open kullanılmaz; böylece denetleyicide CIP bağlantısı tutulmaz.

**Cihazda açılması gerekenler**
- Logix: standart ayarda ek izin gerekmez [B]. 5580'de ön Ethernet kapısı kapatılabilir; güvenilir yuva ayarı başka yuvadan gelen erişimi kısıtlar [T]. CIP Security zorunluysa düz 44818 işe yaramayabilir.
- MicroLogix 1400: "Disable EtherNet/IP Incoming Connection" kapalı olmalı; durumu ES dosyasında görünür [Ü ML14 s.59].
- SLC 5/05, PLC-5E: IP adresi ve yukarıdaki bellenim yeterlidir [Ü EIP].

## 2. Çerçeve
### 2.1 Kapsülleme başlığı (24 bayt ondalık, istek ve yanıt aynı)
Dayanak: [Ü EIP s.20-23, 30-36 kayıtları; K Wireshark `packet-enip.c`].

| Ofset | Uzunluk | Alan | Değer |
|---|---|---|---|
| 0 | 2 | Komut | aşağıdaki liste |
| 2 | 2 | Uzunluk | başlıktan **sonraki** bayt sayısı |
| 4 | 4 | Oturum | RegisterSession yanıtından; ondan önce 0 |
| 8 | 4 | Durum | istekte 0 |
| 12 | 8 | Gönderen bağlamı | yanıtta aynen döner; istekle eşlemede kullanılır. ListIdentity isteğinde ilk 2 baytı en uzun yanıt gecikmesidir [K Wireshark] |
| 20 | 4 | Seçenekler | 0 |

(Ofset ve uzunluklar ondalıktır.) Komutlar [K]: 0000 NOP · 0004 ListServices · **0063 ListIdentity** · 0064 ListInterfaces · **0065 RegisterSession** · **0066 UnRegisterSession** · **006F SendRRData** · 0070 SendUnitData · 00C8 StartDTLS.
Durum [K Wireshark, pycomm3]: 0000 tamam · 0001 geçersiz komut · 0002 bellek yok · 0003 veri hatalı · 0064 oturum geçersiz · 0065 uzunluk hatalı · 0069 sürüm desteklenmiyor · 006A bu kapıda CIP hizmetine izin yok.
RegisterSession verisi `01 00 00 00` (sürüm 1, seçenek 0); yanıtın oturum alanı sonraki isteklere yazılır [K]. 0064 gelirse oturum bir kez yenilenir [B].

### 2.2 ListIdentity yanıtının verisi
| Ofset (0 = başlıktan sonra) | Uzunluk | Alan |
|---|---|---|
| 0 | 2 | öğe sayısı (1; okuyucu daha çoğuna hazır olmalı) |
| 2 | 2, 2 | öğe türü `0C 00` (başka tür atlanır), öğe uzunluğu |
| 6 | 2 | kapsülleme sürümü (1) |
| 8 | 16 | soket adresi, **büyük uç önce**: aile 2, kapı 2, IP 4, sıfır 8 |
| 24 | 2, 2, 2, 1, 1 | üretici, aygıt türü, ürün kodu, sürüm büyük, küçük |
| 32 | 2, 4 | durum sözcüğü, seri numarası |
| 38 | 1 + n | ad: uzunluk baytı + ASCII |
| 39+n | 1 | durum (State) |

[K Wireshark, nmap, cpppo; gerçek kayıtla uyuşuyor]. IP alanı cihazın kendi bildirdiği adrestir; NAT arkasında soketin uzak adresi esas alınır [B].

### 2.3 SendRRData verisi (istek ve yanıt)
| Ofset | Uzunluk | Alan | Değer |
|---|---|---|---|
| 0 | 4 | arabirim | 0 (CIP) |
| 4 | 2 | zaman aşımı, s | istekte ör. 5; yanıtta 0 |
| 6 | 2 | öğe sayısı | 2 |
| 8 | 4 | boş adres öğesi | `00 00 00 00` |
| 12 | 2 | veri öğesi türü | `B2 00` |
| 14 | 2 | CIP iletisinin uzunluğu | |
| 16 | n | CIP iletisi | |

[Ü EIP s.21-23; K]. Denetim: başlık uzunluğu = 16 + n.

### 2.4 CIP istek ve yanıt
| Yön | Düzen |
|---|---|
| İstek | hizmet 1 · yol uzunluğu 1 (**sözcük**) · yol · veri |
| Yanıt | hizmet\|80 1 · 00 · genel durum 1 · ek durum uzunluğu 1 (**sözcük**) · ek durum · veri |

[Ü PM020 s.15-16]. Yol parçaları: `20 cc` sınıf, `21 00 cc cc` 16 bitlik sınıf, `24 ii` örnek, `25 00 ii ii` 16 bitlik örnek, `30 aa` öznitelik, `91 len ad [00 dolgu]` etiket adı [Ü PM020; 16 bitlik sınıf K].

**Genel durum** [K Wireshark, pycomm3; 04, 05, 06, 10, 13, 26, FF ayrıca Ü PM020] ve önerilen karşılık [B]:

| Kod | Anlam | `DriverError` |
|---|---|---|
| 00 | tamam | — |
| 01 | bağlantı hatası; ek 0204 yanıt yok, 0311 kapı yok, 0312 bağ adresi yok | `Unreachable` (yuva boş ya da yanlış) |
| 02 | kaynak yok | sonra yeniden dene |
| 04, 05 | yol hatalı, hedef yok (0xAC'de 05 = indirme sürüyor) | `Unsupported`; 0xAC'de `Precondition` |
| 06 | veri sığmadı, devamı var | hata değil, sayfalama |
| 08, 14, 16 | hizmet, öznitelik, nesne yok | `Unsupported` |
| 0A | 03 isteğinde en az bir öznitelik okunamadı; her kaydın kendi durumu vardır | durumu 0 olan kayıtlar kullanılır, 0xAC izi eksikse üretilmez |
| 0F | ayrıcalık yok | `Protected` |
| 10 | aygıt durumu uygun değil | 0xAC'de `Protected` (bölüm 6); başka yerde `Precondition` |
| 13, 15, 20, 26 | veri az, çok, parametre, yol boyu | `Protocol` |
| 1E, 1F | içteki hizmet hatalı; bağlantı ya da üreticiye özel hata | `Protocol`; ek durum ham gösterilir |
| FF | genel; ek 2100 ayrıcalık, 2101 anahtar konumu, 2102 parola, 2103 parola verilmemiş, 2105 sınır dışı (4C'de etiket istenenden kısa), 2108 yükleme/indirme kipi [Ü RM003 s.155; K pycomm3] | 2100, 2102, 2103 `Protected`; ötekiler `Precondition` ya da `Protocol` |

### 2.5 Arka panelden yönlendirme (Unconnected Send)
Hizmet 52, sınıf 06, örnek 01 [K pycomm3; Ü EIP s.22, 34]:

| Yön | Düzen |
|---|---|
| İstek | `52 02 20 06 24 01` · vuruş `0A 05` · iç uzunluk 2 (dolgu sayılmaz) · iç CIP iletisi [uzunluk tekse `00`] · yön uzunluğu 1 (**sözcük**) · `00` · yön; arka panelde yuva N için `01 NN` |
| Yanıt | aşağıdaki üç biçimden biri |

- Süre = 2^(ilk baytın düşük yarısı) ms × ikinci bayt; `0A 05` = 5,1 s [K Wireshark, pycomm3].
- CompactLogix'te denetleyici yuva 0'dır [K pycomm3 varsayılanı]. ControlLogix'te yuva kullanıcıdan alınır (`Endpoint.options["slot"]`). GuardLogix 5570'te güvenlik ortağı ayrı yuvadadır; yön ana denetleyiciye verilir [B].
- **Üç yanıt biçimi de kabul edilmelidir:** (a) doğrudan iç hizmetin yanıtı (`81 …`) [Ü EIP s.36]; (b) aynı düzende ama hizmet baytı `D2` [Ü EIP s.23 PCCC için iki kodu da sayar; Micro850'de görülmüş T, ama o kitaplık bağlantısız istekleri 52 ile sarar (K st-ethernet-ip `write_cip`); 52'siz istekte D2 görülmedi, kabul edilmez]; (c) `D2 00 00 00` ardından gömülü `81 00 …` [K libplctag]. Ayırma [B]: yanıtın verisi `iç hizmet+80, 00` ile başlıyorsa (c)'dir; Identity'de veri üretici numarasıyla (`01 00`) başladığı için karışmaz.
- Yönlendirme hatasında D2 yanıtının sonunda kalan yolun uzunluğunu veren 1 bayt daha bulunabilir [K Wireshark].
- **Micro800, SLC 5/05, PLC-5E, MicroLogix: yön yok, Unconnected Send yok;** ileti doğrudan gönderilir [K pycomm3; Ü EIP s.35].

### 2.6 PCCC, CIP içinde (hizmet 4B, sınıf 67)
| Yön | Düzen |
|---|---|
| İstek | `4B 02 20 67 24 01` · `07` · üretici 2 · seri 4 · **CMD 1 · STS 00 · TNS 2 · FNC 1 · veri** |
| Yanıt | `CB 00 dd ee` [ek durum] · `07` · üretici 2 · seri 4 · **CMD\|40 · STS 1 · TNS 2 · veri** (STS = F0 ise TNS'ten sonra EXT STS 1) |

[Ü EIP s.11-23, 30-33; K pycomm3, libplctag]. `07` istek sahibi kimliğinin uzunluğudur, kendini de sayar. Kimlik yanıtta aynen döner [Ü kayıt]. pycomm3 `09 10` ve `09 10 19 71` yazar [K]; cihazın bu alanı denetlediğine dair kaynak yok. TNS her istekte artırılır, yanıtta denetlenir. Yanıt verisi en çok 244 bayttır (ondalık) [Ü DF1].

**STS** [Ü DF1 s.8-2, 8-3]: 10 geçersiz komut ya da biçim · 20 ana makine sorunu · 30 uzak düğüm yok · 40 donanım hatası · 50 adresleme sorunu ya da korumalı basamak · **60 komut koruması izin vermiyor** · 70 işlemci Program kipinde · 80 uyum dosyası yok · 90 tamponlayamıyor · B0 indirme sorunu · F0 EXT STS'ye bak.
**EXT STS (CMD 0F)** [Ü DF1 s.8-4]: 01 geçersiz değer · 02, 03 adres düzeyi az, çok · 04 simge yok · 06 adres kullanılamaz · 07 boy yanlış · 08 istek sürerken durum değişti (sonra yinele) · 09, 0A çok büyük · **0B erişim reddi** · 0C kaynak yok · 0E yürütülemiyor · **10 erişim yok** · 11 tür hatalı · 12 parametre · 13 silinmiş alan · 17 tür uyuşmuyor · **1A, 1B dosya ya da program başka düğümün** · **1E öğe koruması** · 1F geçici sorun.

**Tehlike.** Bir üniversite çalışması, MicroLogix 1100'de (Seri B FRN 14) yalnızca *okuma* olan 0F/A2'nin **yanlış dosya türü koduyla** gönderilmesinin ana hata (0008) doğurduğunu gösterdi: dosya no 02–08 ile tür 47 ya da 48. Cihaz yanıt vermez olur; enerjiyi kesip vermek **ve** hatayı RSLogix ile silmek gerekir [makale, ICSS'17; ICSA-17-138-03]. Deneyde önce Forward Open ile bağlantı kurulmuştu; bağlantısız istekte güvenli olduğu sonucu çıkarılamaz. DF1 kılavuzu da listede olmayan tür değerlerinin kullanılmamasını ister [Ü DF1 s.7-17]. Bu yüzden dosya numarası ile tür **çift olarak sabittir**; sürücü tür denemez, dosya taramaz.

## 3. İşlevler
### 3.1 Sıra
1. TCP 44818, ListIdentity (oturumsuz). Üretici ve türe göre aile seçilir. 2. RegisterSession. 3. Kimlik ve durum. 4. Kullanıcı istediyse değişiklik izi. 5. UnRegisterSession.

Aile seçimi [K pycomm3 ad öneki; geri kalanı B]: üretici 1 ve ad `2080` ile başlıyorsa Micro800; `1747-L` SLC 5/05; `1785-L` PLC-5E; `1761`–`1766` MicroLogix; tür 0E ve `1756-L`, `1769-L`, `5069-L` Logix; tür 0C (iletişim modülü) ise ControlLogix'e giden kapıdır, yuva gerekir; adında `-AEN` geçen (AENT, AENTR) uzak G/Ç bağdaştırıcısının arkasında denetleyici yoktur, yalnız kimliği verilir. Tanınmayan ad: yalnız kimlik verilir, PCCC **denenmez**.

### 3.2 Kimlik: Identity nesnesi (01)
`01 02 20 01 24 01` (Get_Attributes_All) → üretici 2, tür 2, ürün kodu 2, sürüm 1+1, durum 2, seri 4, ad (uzunluk 1 + ASCII); ardında başka alan olabilir ya da olmayabilir [K; Ü EIP kaydı addan sonra biter]. Ad alanından sonrası yok sayılır.
- Tek öznitelik: `0E 03 20 01 24 01 30 aa`. 1 üretici, 2 tür, 3 kod, 4 sürüm, 5 durum, 6 seri, 7 ad, 8 State [K Wireshark].
- Seri numarası 8 haneli onaltılık gösterilir [K pycomm3]. `order_code` adın ilk boşluğa kadarki parçasıdır, seri harfi `/A` ile birlikte gelebilir [B]. `hardware` ayrı alan olarak **yoktur**.
- Logix ürün kodları (ondalık): 5550 = 3, 5553 = 50, 5555 = 51, 5561 = 54, 5562 = 55, 5563 = 56, CompactLogix 5320 = 43, 5330 = 44, 5335E = 65, SoftLogix 5860 = 15 [Ü RM003 s.181, 2008]. Yenileri okunmadı; model addan alınır.

### 3.3 Kimlik: proje adı (Logix)
Sınıf 64, örnek 1, hizmet 01 → 2 baytlık uzunluk + ASCII [K pycomm3; Rockwell bilgi tabanı kaydına dayandığını yazar]. pycomm3 bunu **bağlantılı** iletiyle sorar; bağlantısız çalıştığı doğrulanmadı. Hata gelirse `name` boş bırakılır. Micro800'de yoktur [K].

### 3.4 Sağlık: Logix durum sözcüğü
Kaynak: [Ü RM003 s.182, CONTROLLERDEVICE nesnesinin Status özniteliği]; pycomm3 aynı bitleri Identity durum sözcüğünde okur [K].

| Bit | Değer (o alanın değeri) | Anlam | Karşılık [B] |
|---|---|---|---|
| 7–4 | 6 | Run | kipe bak |
| 7–4 | 7 | Program | `Program` |
| 7–4 | 5 | Hatalı (faulted) | `Fault`, kip `Unknown` |
| 7–4 | 4; 1 | Flash bozuk; Flash güncelleniyor | `Fault`; `Warning` |
| 7–4 | başka | Rockwell'de ayrılmış | `Unknown` |
| 11–8 | bit 8, 9 | küçük hata: düzelebilir, düzelemez | `Warning` |
| 11–8 | bit 10, 11 | ana hata: düzelebilir, düzelemez | `Fault` |
| 13–12 | 1, 2, 3 | anahtar RUN, PROG, REM | — |
| 15–14 | 1, 2 | kip değişiyor; Run içinde hata ayıklama | `Info` |

- Kip: Run + anahtar RUN → `Run`; Run + anahtar REM → `Monitor` (REMOTE RUN); Program → `Program`. Bit 10 ya da 11 (ana hata) varken Run yazsa da "çalışıyor" denmez → `Unknown` [B]. Örnekler: 1060 RUN, 3060 REMOTE RUN, 3160 REMOTE RUN ve küçük hata, 2070 PROG, 3070 REMOTE PROG [K pycomm3]. Tam değerle karşılaştırılmaz, bit maskelenir; pycomm3 tam bayt karşılaştırdığı için başka hata bitlerinde anahtarı bulamaz.
- **List Identity içindeki durum kullanılmaz.** Bir 1769-L24ER kaydında tür 0E olduğu halde durum 0030'dur [K cpppo; denetleyicinin o andaki kipi bilinmiyor]; 1769-L32E'nin Ethernet kapısı da 0030 verir [K nmap örneği]. Bit 7–4 = 3 yukarıdaki tabloda ayrılmıştır, genel CIP'te "G/Ç bağlantısı yok" demektir. Kip yalnız **arka panel yoluyla** okunan 0x01'den çıkar.
- Bu tablo yalnız **üretici 1 ve tür 0E, Micro800 değil** ise uygulanır. Genel CIP'te bit 7–4 başka şey demektir: 0 bilinmiyor, 1 bellenim güncelleme, 2 hatalı G/Ç bağlantısı, 3 bağlantı yok, 4 ayar belleği bozuk, 5 ana hata, 6 en az bir bağlantı Run, 7 hepsi boşta [K Wireshark]. Öbür cihazlarda yalnız bit 8–11 yorumlanır.

### 3.5 Sağlık: Logix hata ayrıntısı
- **0x73 (ana hata):** `01 02 20 73 24 01` çağrısı pylogix belgesinde bağlantısız örnek olarak var; yanıtın CIP verisinde ondalık 20 ve 22. baytlardan 2'şer bayt okuyup "major" ve "minor" der [K, tek kaynak]. Hata kaydı (zaman 8 bayt, Tür 2, Kod 2, bilgi 32 [Ü PM014 s.20-21]) verinin 12. baytından başlıyorsa bunlar **Tür** ve **Kod**'dur [B]. İlk 12 bayt açıklanmıyor. **Uygulanmaz.** **0x74 (küçük hata):** hiçbir kaynak bulunamadı, **uygulanmaz.**
- FAULTLOG ve MajorFaultRecord yalnız program içinden GSV ile belgelenmiştir [Ü RM003 s.187, PM014]. Ayrıntı isteniyorsa tesis bunları bir etikete kopyalar, sürücü etiketi okur (3.7). Aksi halde tanı "ana hata var, kodu Studio 5000 gösterir" der.

### 3.6 Sağlık: Micro800
Durum sözcüğü Run ve Program'da aynı kalır (0034). Kip, **öznitelik 8 (State)** içindedir: 3 Run, 2 Program [T, bir Micro850 2080-L50E-24QBB, bellenim 23 üzerinde denenmiş]. İstek `0E 03 20 01 24 01 30 08`, yönsüz. 4 ve 5 genel CIP'te düzelebilir ve düzelemez ana hatadır [K Wireshark]; Micro800'de denenmemiştir. Başka değer → `Unknown`; State 3 ile birlikte bit 10 ya da 11 varsa yine `Unknown` [B]. Anahtar konumu bildirilmez.

### 3.7 Değişiklik izi: Logix
**(a) 0xAC sorgusu** [Ü PM020 s.53-56]. İç ileti `03 03 20 AC 25 00 01 00` + `05 00` + `01 00 02 00 03 00 04 00 0A 00`. Yanıt: adet 2, sonra her öznitelik için no 2, durum 2, değer (1 ve 2: 2 bayt; 3, 4, 10: 4 bayt).
- Kılavuzun yanıt örneğinde adet `02 00` basılıdır, ardından **beş** kayıt gelir. Çözücü adede göre değil veri bitene kadar okumalı, no bilinmiyorsa durmalıdır. Gerçek değerin `05 00` olması beklenir [B].
- Amaç etiket ve şablon listesinin tazelenmesidir; yanlış alarm olabilir [Ü]. Yalnız mantık değişikliğini kaçırabilir. Güven: **`Hint`**. İz, beş değerin tamamıdır; "program sağlama toplamı" denmez.
- Forum yorumu [T]: 1 düzenleme sayacı (indirmede baştan başlar), 3 ve 4 indirme zamanları, 10 ACD oluşturma zamanı. Belgesiz 8 numara sorulmaz.
- 05 = indirme sürüyor; 10 = CPU kilitli [Ü].

**(b) AuditValue** [Ü PM015 s.47-50]. v20 ve üstünde 64 bitlik değer; indirmede ve izlenen her olayda değişir. SoftLogix 5860 ve Emulate'te yok. Hangi olayların izlendiği `ChangesToDetect` maskesindedir, başlangıçta hepsi açıktır; **uzaktan kip değişimi, anahtar ve ana hata da sayılır**. Bu yüzden değişmesi program değişti demek değildir; değişmemesi güçlü "değişiklik yok" kanıtıdır. Güven: **`Hint`**.
- CIP'te sayısal hizmet, sınıf ve öznitelik numarası PM015 ve PM012'de **verilmiyor**; doğrudan sorgu uygulanmaz.
- Yol: tesis GSV ile değeri bir `DINT[2]` etiketine kopyalar, adını OTCenter'a yazar; sürücü Read Tag ile okur.

**Read Tag** [Ü PM020 s.18]: `4C` · yol · öğe sayısı 2 → `CC 00 00 00` · tür 2 (C4 00 = DINT, C5 00 = LINT, C3 00 = INT) · değer. Etiket adını yalnız kullanıcı verir.

### 3.8 Değişiklik izi ve sağlık: SLC 500 ve MicroLogix
**Tanı durumu 06/03** [Ü DF1 s.7-6, 10-3 – 10-6]. FNC'den sonra veri yok. Yanıt verisi (bayt no ondalık, 1'den):

| Bayt | İçerik |
|---|---|
| 1 | kip/durum; 5/03 ve 5/04'te bit 6 deneme düzenlemesi, bit 7 işlemcide düzenleme var |
| 2, 3 | `EE` (değilse bu tablo uygulanmaz); arabirim: 1F, 20 DH-485, 31 DH+, 34 DF1 tam, 36 DF1 yarım |
| 4 | işlemci: 1A sabit SLC, 18 5/01, 25 5/02, 49 5/03, 5B 5/04, 58 MicroLogix 1000 |
| 5 | bit 0–4 bellenim sürümü − 1; bit 5–7 seri (0 = A) |
| 6–16 | ad, ASCII (ör. `5/03`) |
| 17–18 | ana hata sözcüğü (S:6) |
| 19–20 | S:1 sözcüğü, düşük bayt önce |
| 21–22, 23 | program ID; RAM, KB |
| 24 | bit 0 dizin dosyası bozuk; bit 2–7 programı tutan düğüm (3F = yok) |

SLC 5/05 ve MicroLogix 1100–1500 bu 1996 kılavuzunda **yok**; pycomm3 6–16. baytları onlarda da ad olarak okur [K]. Kısa yanıtta yalnız var olan alanlar çözülür.

**Durum dosyası S2, 0F/A2** [Ü DF1 s.7-17]: `A2 · bayt sayısı · 02 · 84 · öğe · 00`. Dosya ya da öğe numarası 255 ve üstüyse o alan `FF` + 2 bayt olur [Ü]. Bir okumada en çok 82 bayt (ondalık; 5/01, 5/02 sınırı) [Ü]. S:0–S:15 için boy 20, öğe 0. S:57–S:66 için boy 14, öğe 39; yalnız işlemci 5/03 ve üstü ya da MicroLogix 1400 ise istenir [B].

| Adres | Anlam [Ü SLC ek B; ML14 s.503-525] |
|---|---|
| S:1/0–4 (ondalık) | 0, 16 indirme · 1 uzak Program · 17 Program · 3, 27 askıda (SUS) · 6 uzak Run · 30 Run · 7, 8, 9 uzak Test |
| S:1/5, /6 | zorlama etkin; zorlama kurulu |
| **S:1/13** | ana hata, işlemci durdu |
| **S:1/14** | gelecekte erişim engeli (OEM kilidi) |
| S:5/0, /2, /3, /8, /9 | taşma; denetim yazmacı hatası; hata altprogramı sırasında ana hata; bellek modülünden yükleme; modül parolası uyuşmuyor |
| **S:5/11** | pil zayıf (SLC 5/02 ve üstü, ML1400) |
| S:6 | ana hata kodu; onaltılık gösterilir. Doğrulananlar: 0016 başlangıç koruması, 0020 tarama sonunda küçük hata biti, 0022 bekçi süresi, 0034 negatif zamanlayıcı |
| S:22 | en uzun tarama (SLC'de 5/03 ve üstü); S:23 ortalama (yalnız SLC), S:35 son tarama (ML1400). Ayrı okuma ister; birim aileye göre değişir, ham gösterilir |
| S:57–S:62 | işletim sistemi katalog, seri, FRN; işlemci katalog, seri, sürüm |

Kip karşılığı [B]: 30 → `Run`; 6 → `Monitor`; 1, 17 → `Program`; 3, 27 → `Pause`; 0, 16 → `Program` ve "indirme" tanısı; Test → `Unknown` ve `Info`. S:1/13 → `Fault`; S:5/11, S:1/5 → `Warning`; S:1/6 → `Info`.

**İz.** Durum dosyasında program sağlama toplamı **yoktur**. `RPC` komutu, veri değerleri dışındaki tüm merdiven görüntüsünün 16 bitlik toplamını bir N dosyasına yazar ve her düzenlemede değişir [Ü SLC s.7-23, 5/03–5/05, RSLogix 500 v7.10+; ML14 s.201-202]. Komutun kaynağı **işlemci belleği (Proc-Mem)** seçilmiş olmalıdır; Mem-Mod seçilirse bellek modülündeki programın toplamı gelir [Ü SLC s.7-23, ML14 s.201]. Tesis bu basamağı koyup adresi verirse `0F/A2`, tür `89`, boy 2 ile okunur: **`Exact`**. Verilmezse bayt 21–22 (program ID): `Hint`; nasıl üretildiği belgede açıklanmıyor.

**Okunabilen veri tabloları** (bilgi için; sürücü yalnız S2 ve verilen N adresini okur) [Ü DF1 s.7-17]: 84 S, 85 B, 86 T, 87 C, 88 R, 89 N, 8A F, 8B O (yuvaya göre), 8C I, 8D ST, 8E A, 8F BCD; 80–83 ayrılmış. pycomm3 ise O ve I için 82 ve 83 kullanır, kendi notunda 8B/8C'den emin olmadığını yazar [K]. **Kaynaklar uyuşmuyor**; O ve I okunmaz.

### 3.9 PLC-5 (Enhanced ve Ethernet)
**06/03** [Ü DF1 s.10-22, 10-23; L11B–L80E], yanıt verisi (ondalık, 1'den):

| Bayt | İçerik |
|---|---|
| 1 | bit 0–2 kip: 0 Program, 2 Run, 4 uzak Program, 5 uzak Test, 6 uzak Run (1, 3, 7 kullanılmaz → `Unknown`); bit 3 **ana hata**; bit 4 indirme; bit 6 deneme düzenlemesi; bit 7: bu tabloda yanlışlıkla bit 6 ile aynı metin basılı, "işlemcide düzenleme" anlamı PLC-5/15 tablosundan (s.10-20) alındı |
| 2 | `EB`: düşük yarı B = PLC-5, yüksek yarı E = 3. bayta bak |
| 3 | tür: 15 L40B, 22 LT4 (PLC-5/10; Enhanced değildir, S:57 yoktur), 23 L60B, 28 L40L, 29 L60L, 31 L11B, 32 L20B, 33 L30B, 4A L20E, 4B L40E, 55 L80B, 59 L80E |
| 4–16 | 4–7 bellek boyu, 8 sürüm ve seri, 12–13 veri dosyası sayısı, 14–15 dosya sayısı (belgede "data type files" basılı; program dosyası olduğu yorumdur [B]), 16 zorlamalar |
| **17**, 18 | bellek koruması: 0 dışı = korumalı; 0 dışı = RAM bozuk |
| **24–35** | son düzenleme zamanı: saniye, dakika, saat, gün, ay, yıl; ikişer bayt |

PLC-5/12, /15, /25 düzeni daha kısadır (s.10-20, 10-21); 3. bayt tabloda yoksa yalnız bayt 1 kullanılır. Bayt 1'de bit 3 varken Run ya da uzak Run yazsa da kip `Unknown` olur: ana hata silinmeden program sürmez [Ü PLC5; eşleme B].

**S dosyası, 0F/01 sözcük aralığı okuma** [Ü DF1 s.7-34; adres s.13-11, 13-12; K libplctag]: `01` · paket ofseti 2 · toplam sözcük 2 · adres · bayt sayısı 1 (çift). Yanıt ham sözcüklerdir.
Mantıksal ikili adres: maske baytı (bit 0 = düzey 1 …), sonra yalnız işaretli düzeyler; 255 ve üstü `FF` + 2 bayt. S:57 = `06 02 39` (düzey 2 dosya 2, düzey 3 öğe 57). Belgedeki örnekler: N7:30 `07 00 07 1E`, B3:300 `06 03 FF 2C 01`.

| Adres | Anlam [Ü PLC5 s.1-14 – 1-28] |
|---|---|
| S:1 | bit 0 açılışta RAM toplamı bozuk, 1 Run, 2 Test, 3 Prog, 5 indirme, 6 deneme düzenlemesi, 7 anahtar REMOTE, 8 zorlama etkin, 9 zorlama var, 11 çevrimiçi programlama, **13 program toplamı hesaplandı** |
| S:2/15 | 1 = bellek korumasız |
| S:8, S:9; S:10/0 | son ve en uzun tarama, ms; pil zayıf |
| S:11 | ana hata bitleri: 0 bozuk program, 1 bozuk adres, 2 programlama, 3 SFC, 4 derleme, 5 başlangıç koruması, 6 çevre birimi, 7 kullanıcı, 8 bekçi, 9 yanlış ayar, 10 donanım, 11–14 eksik MCP/PII/STI/hata dosyası, 15 merdiven dışı dosya |
| S:12, S:13, S:14 | hata kodu, program dosyası, basamak |
| **S:57** | kullanıcı programının sağlama toplamı |

**İz:** S:57 üretici tarafından program sağlama toplamı diye adlandırılır → **`Exact`** adayı; sahada doğrulanana dek `Hint`, yalnız S:1/13 = 1 iken geçerli [B; bölüm 7, madde 7]. Kapsamı ve algoritması açıklanmıyor. Klasik PLC-5'te durum dosyası daha kısadır, S:57 yoktur. Düzenleme zamanı (bayt 24–35) ikinci parça olarak `Hint`. (`library/rockwell.json` PLC-5 için iz "yok" diyor; bu bilgiyle gözden geçirilmeli.)

### 3.10 Program okuma
**Üretici yazılımı olmadan okunamayanlar** (hiçbiri için açık, belgelenmiş bir yol bulunamadı):
- **Logix** (Studio 5000 gerekir): rutinler (LD, ST, FBD, SFC), açıklamalar, G/Ç ayarı, güvenlik görevi, `.ACD`.
- **Micro800** (Connected Components Workbench): projenin tamamı. **SLC 500, MicroLogix** (RSLogix 500) ve **PLC-5** (RSLogix 5): merdiven, simge, açıklama, geri yüklenebilir yedek.
- **PanelView Plus** (FactoryTalk View ME): `.APA`, `.MER`.

**Sınırlar**
- **Logix:** `capture` yalnız **etiket ve UDT dökümü** verebilir; `restorable = false`, yukarıdakiler `missing` listesine yazılır. İkinci aşama işidir:
  - Etiketler: `55 03 20 6B 25 00 ii ii 02 00 01 00 02 00`; örnek 0'dan başlar. Kayıt: örnek no 4, ad uzunluğu 2, ad, tür 2. Durum 06 ise son örnek no + 1 ile sürdürülür, 00 bitiştir [Ü PM020 s.40-44].
  - Tür: bit 15 yapı, bit 12 sistem (atlanır), bit 13–14 boyut, bit 0–11 tür kodu ya da şablon no [Ü s.44-45]. Dış erişimi "None" olan etiketler listede **görünmez** [Ü s.42].
  - Şablon: `03 03 20 6C 25 00 ii ii 04 00 04 00 05 00 02 00 01 00`, sonra `4C 03 20 6C 25 00 ii ii` + ofset 4 + boy 2 [Ü s.46-50]. Boy kılavuzda (öznitelik 4 × 4) − 23, pycomm3'te − 21; sonraki ofset kılavuzda "alınan + 1", pycomm3'te "alınan" [K]. **Kaynaklar uyuşmuyor**; tek yanıta sığmayan şablon sahada sınanmadan güvenilmez.
  - Program kapsamındaki etiketler ayrı yol ister (`Program:Ad`); bu nota alınmadı.
- **SLC, MicroLogix:** DF1 bölüm 12 yüklemeyi 0F/81 (dosya aç), A7, 0F/82 (kapat) ile anlatır ama merdiven dosyalarının türleri ve A7'nin değişkenleri eksiktir. Belgeden **uygulanamaz**; ayrıca açılan dosya başkasını kilitler.
- **PLC-5:** yükleme 0F/53 ile işlemciyi yükleme kipine alır, başkalarını dışarıda bırakır [Ü DF1 s.12-3 – 12-5]. Salt okur sürücünün **dışındadır**. Üretici, görüntünün yalnız aynı tür, seri ve sürüme uyduğunu yazar.
- **PanelView Plus:** pymeu dosya aktarabiliyor [K], ancak kullandığı nesneler yazma ve işlev çalıştırma da içerir. Kapsam dışı.

### 3.11 Başka markalar ve operatör panelleri: List Identity
| Cihaz | Üretici | Tür | Not |
|---|---|---|---|
| PanelView Plus 6, 7 | 1 | 18 (HMI) | [K pymeu; T ODVA 1724]. Kip bilgisi yok |
| Omron NJ501 | 47 (2F) | 0C (iletişim) | [T ODVA 1099]. PLC türü 0E değildir; kip için FINS ya da CIP'in Omron yolu gerekir, bu notta yok |
| Schneider M580 | 243 (F3) | 0E (PLC) | [T ODVA 1569]. Durum bitlerine Rockwell tablosu **uygulanmaz** |
| Diğer kodlar | 5 Reliance, 46 ABB, 1596 Weintek (ondalık) | — | [K Wireshark, nmap] |

(Üretici numaraları ondalıktır.) Hepsinde yalnız `identify` verilir; `health` en çok `Reachable`, bit 10 ya da 11 varsa `Fault` [B]. NX için ayrı kayıt görülmedi.

## 4. Örnek çerçeveler
"Kayıt" gerçek trafikten, "elle kuruldu" bu not için hesaplandı; uzunluk alanları betikle denetlendi. Elle kurulanlardaki oturum 1b'deki kayıttan, ad ve seri 2b'den alındı. **Elle kurulanlar gerçek cihaz kanıtı değildir.**

| No | Ne | Çerçeve | Kaynak |
|---|---|---|---|
| 1a | RegisterSession | `65 00 04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 00 00 00` | kayıt, cpppo [K] |
| 1b | yanıt, oturum 11021E01 | `65 00 04 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 00 00 00` | aynı |
| 2a | ListIdentity | `63 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00` | kayıt, cpppo [K] |
| 2b | 1769-L24ER, 27.11, durum 0030, seri C01E335E, State 3 | `63 00 45 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 00 0C 00 3F 00 01 00 00 02 AF 12 0A A1 01 03 00 00 00 00 00 00 00 00 01 00 0E 00 95 00 1B 0B 30 00 5E 33 1E C0 1D 31 37 36 39 2D 4C 32 34 45 52 2D 51 42 31 42 2F 41 20 4C 4F 47 49 58 35 33 32 34 45 52 03` | aynı |
| 3a | Identity, doğrudan (SLC 5/05) | `6F 00 16 00 00 01 02 00 00 00 00 00 00 00 00 01 00 06 00 36 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 06 00 01 02 20 01 24 01` | kayıt, EIP s.35 [Ü] |
| 3b | 1747-L551 A/F, tür 0E, kod 19 ondalık, 1.6, durum 0060, seri BC1D3200 | `6F 00 3B 00 00 01 02 00 00 00 00 00 00 00 00 01 00 06 00 36 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 2B 00 81 00 00 00 01 00 0E 00 13 00 01 06 60 00 00 32 1D BC 18 31 37 34 37 2D 4C 35 35 31 20 41 2F 46 20 2D 20 44 43 20 32 2E 31 39 20` | kayıt, EIP s.36 [Ü] |
| 4a | Identity, arka panel yuva 0 | `6F 00 24 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 00 02 00 00 00 00 00 B2 00 14 00 52 02 20 06 24 01 0A 05 06 00 01 02 20 01 24 01 01 00 01 00` | elle kuruldu |
| 4b | durum 3160: REMOTE RUN, küçük hata | `6F 00 40 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 30 00 81 00 00 00 01 00 0E 00 95 00 1B 0B 60 31 5E 33 1E C0 1D 31 37 36 39 2D 4C 32 34 45 52 2D 51 42 31 42 2F 41 20 4C 4F 47 49 58 35 33 32 34 45 52` | elle kuruldu |
| 5a | Micro800 State | `6F 00 18 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 00 02 00 00 00 00 00 B2 00 08 00 0E 03 20 01 24 01 30 08` | elle kuruldu |
| 5b | 3 = Run | `6F 00 15 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 05 00 8E 00 00 00 03` | elle kuruldu |
| 6a | 0xAC, yuva 0 | `6F 00 32 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 00 02 00 00 00 00 00 B2 00 22 00 52 02 20 06 24 01 0A 05 14 00 03 03 20 AC 25 00 01 00 05 00 01 00 02 00 03 00 04 00 0A 00 01 00 01 00` | iç ileti PM020 s.55; tamamı elle kuruldu |
| 6b | değerler | `6F 00 3A 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 2A 00 83 00 00 00 05 00 01 00 00 00 05 00 02 00 00 00 01 00 03 00 00 00 03 B2 80 C5 04 00 00 00 03 B2 80 C5 0A 00 00 00 F8 DE 47 B8` | veri PM020 s.55, **adet 02 yerine 05 yazıldı**; elle kuruldu |
| 6c | CPU kilitli | `6F 00 14 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 04 00 83 00 10 00` | elle kuruldu |
| 7a | Read Tag `OTC_Audit`, 2 DINT, yuva 0 | `6F 00 2E 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 00 02 00 00 00 00 00 B2 00 1E 00 52 02 20 06 24 01 0A 05 10 00 4C 06 91 09 4F 54 43 5F 41 75 64 69 74 00 02 00 01 00 01 00` | elle kuruldu |
| 7b | değer | `6F 00 1E 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 0E 00 CC 00 00 00 C4 00 11 22 33 44 55 66 77 08` | elle kuruldu |
| 8a | PCCC 06/03 | `6F 00 22 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 00 02 00 00 00 00 00 B2 00 12 00 4B 02 20 67 24 01 07 09 10 09 10 19 71 06 00 01 00 03` | elle kuruldu |
| 8b | 5/03, seri A FRN 3, uzak Run, program ID 1234, 16 KB, sahibi yok | `6F 00 37 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 27 00 CB 00 00 00 07 09 10 09 10 19 71 46 00 01 00 00 EE 34 49 02 35 2F 30 33 20 20 20 20 20 20 20 00 00 06 00 34 12 10 FC` | elle kuruldu |
| 9a | S:0–S:15 (SLC, MicroLogix) | `6F 00 27 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 00 02 00 00 00 00 00 B2 00 17 00 4B 02 20 67 24 01 07 09 10 09 10 19 71 0F 00 02 00 A2 20 02 84 00 00` | elle kuruldu |
| 9b | S:1 = 0006 uzak Run, S:5 = 0800 pil zayıf | `6F 00 3F 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 2F 00 CB 00 00 00 07 09 10 09 10 19 71 4F 00 02 00 00 00 06 00 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00` | elle kuruldu |
| 9c | erişim reddi (F0, 0B) | `6F 00 20 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 10 00 CB 00 00 00 07 09 10 09 10 19 71 4F F0 02 00 0B` | elle kuruldu |
| 10a | PLC-5 S:57 | `6F 00 2A 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 00 02 00 00 00 00 00 B2 00 1A 00 4B 02 20 67 24 01 07 09 10 09 10 19 71 0F 00 03 00 01 00 00 01 00 06 02 39 02` | elle kuruldu |
| 10b | toplam 1234 | `6F 00 21 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 11 00 CB 00 00 00 07 09 10 09 10 19 71 4F 00 03 00 34 12` | elle kuruldu |
| 11 | UnRegisterSession (yanıtı beklenmez [B]) | `66 00 00 00 01 1E 02 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00` | elle kuruldu |

**Yalnız çözücü sınaması için gerçek PCCC kaydı** (Logix → PLC-5E, N7:0'dan 10 sözcük, 0F/68 tür denetimli okuma; sürücü bu komutu göndermez) [Ü EIP s.32-33]:
- İstek `6F 00 2F 00 00 03 02 00 00 00 00 00 00 00 00 01 00 28 1E 4D 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 B2 00 1F 00 4B 02 20 67 24 01 07 01 00 F2 0C 02 00 0F 00 4C 09 68 00 00 0A 00 00 24 4E 37 3A 30 00 0A 00`
- Yanıtın CIP bölümü (27 onaltılık bayt) `CB 00 00 00 07 01 00 F2 0C 02 00 4F 00 4C 09 99 09 15 42 55 55 AA AA 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00`

**Başka bir ağa yönlendirilmiş gerçek Unconnected Send'in CIP bölümü** [Ü EIP s.34]: `52 02 20 06 24 01 07 E9 06 00 01 02 20 01 24 01 0A 00 01 04 12 0F 31 33 30 2E 31 35 31 2E 31 33 32 2E 31 32 35 00`. Yanıtı `D2` değil `81` ile başlar.

## 5. İzinli komutlar
Denetim **hizmet ve sınıf/yol ve parametre** düzeyinde yapılır; 52'nin içindeki ileti ayrıca aynı listeden geçirilir. Listede olmayan her şey `Blocked`. Hizmet koduna tek başına bakmak yetmez: 4E sınıf 06'da bağlantı kapatır, etikette **yazar**; 52 sınıf 06'da yönlendirir, etikette parçalı okur.

| İzinli | Koşul | Yan etki |
|---|---|---|
| Kapsülleme 0063 | veri boş | yok |
| Kapsülleme 0065, 0066 | `01 00 00 00`; boş | bir TCP oturumu tutar; 0066 bırakır |
| Kapsülleme 006F | içi aşağıdakilerden biri | denetleyicide bir bağlantısız ileti tamponunu yanıta dek kullanır |
| 52, sınıf 06 örnek 1 | yön yalnız `01 NN`; iç ileti listede ve **kendisi 52 değil** (iç içe yönlendirme yok) | aynı; dosya, bağlantı bırakmaz |
| 01 ve 0E, sınıf 01 örnek 1 | 01'de veri boş; 0E'de yalnız öznitelik 8 | yok |
| 03, sınıf AC örnek 1 | öznitelikler tam `01 02 03 04 0A` | yok |
| 4C, yol `91 …` | yalnız kullanıcının verdiği etiket, en çok 2 öğe | yok |
| 4B, sınıf 67: 06/03 | veri yok | yok |
| 4B: 0F/A2 | yalnız ailesi `1747-L` ya da MicroLogix olarak tanınmış cihaza; yalnız `02 84` (S2), boy ≤ 52; ya da kullanıcının verdiği N dosyası + `89`, boy 2 | yok; **başka tür baytı yasak** (2.6 Tehlike) |
| 4B: 0F/01 | yalnız ailesi `1785-L` olarak tanınmış cihaza; adres yalnız `06 02 ee` (S dosyası), ofset 0, boy çift ve ≤ 52 | yok |

"Yan etki yok" yazanlarda belge yan etkiden söz etmiyor; ölçülmüş değildir [B].

**İlk sürümde kapalı, ayrı kararla açılır:** 55 sınıf 6B ile 03 ve 4C sınıf 6C (etiket dökümü, çok sayıda istek) · 01 sınıf 64 (proje adı, bağlantısız çalışması doğrulanmadı) · 0A sınıf 02 (toplu istek; içine yazma saklanabilir) · 54, 5B, 5C, 5E, 4E sınıf 06 ve kapsülleme 0070 (bağlantı kaynağı tutar) · 01 sınıf 73, 03 sınıf 8B, 72, 304 (tek kaynak ya da gerek yok).

| Asla gönderilmeyecek komşular | Ne yapar |
|---|---|
| CIP **4D, 53, 4E (etiket)** | etikete yazar, parçalı yazar, bit değiştirir. 4C ile 4D arası tek bittir |
| CIP **02, 04, 10** | öznitelik yazar (0xAC'deki 03'ün komşusu 04'tür) |
| CIP **05, 06, 07** | sıfırlar, başlatır, durdurur. 0x73'e gönderilince hatayı sildiği anlatılır [T] |
| CIP **08, 09** | nesne oluşturur, siler |
| CIP **0D, 15, 16** | bekleyen ayarları uygular; kayıtlı ayarı geri yükler; ayarı kalıcı belleğe yazar [K Wireshark, pycomm3] |
| CIP **19, 1A, 1B** | dizi üyesini yazar, ekler, siler [K] |
| Sınıf **37 (dosya nesnesi)**, hangi hizmet olursa olsun | 4B yükleme, 4C indirme, 4D ve 4E parçalı okuma ve yazma, 4F ve 50 aktarım, 51 dosyayı siler [K pycomm3]. **4C ve 4D burada etiket hizmeti değildir** |
| Sınıf **A1** ve belgesiz üretici sınıfları | bellenim güncelleme bu yoldan yapılır [B]; yalnız izin listesindeki sınıflara gidilir |
| 04 sınıf 304 | tampon sayısını değiştirir [Ü PM012] |
| Sınıf **04FD, 04FE, 04FF** (PanelView), hangi hizmet olursa olsun | dosya aktarımı, kayıt defteri, işlev çalıştırma [K pymeu] |
| PCCC **0F/00, 02, 03, 08, 18, 26, 67, 79, A9, AA, AB, AF** | veri tablosuna ya da belleğe yazar. 0F/00 ile 0F/01, AA ile A2 arası **tek bittir** |
| PCCC **0F/3A, 80, 07, 0A** | işlemci kipini değiştirir; durdurur; yeniden başlatır |
| PCCC **0F/57**; 05, 06, 50, 52, 53, 55 | belleği sıfırlar; indirme ve yükleme oturumu açar, kapatır |
| PCCC **0F/41, 88**; 11, 12, 5E, 81, 82, 8F | zorlamaları kaldırır; komut listesi çalıştırır; düzenleme hakkı, uyum dosyası, dosya açma, kapı ayarı |
| PCCC CMD **00, 02, 05, 08**; CMD **07** | korumalı ya da korumasız yazma; çıkışları kapatır, açar, indirme kipine alır |
| PCCC **06/02, 04, 05, 06, 07, 08, 0A** | iletişim ayarını ve veri tablosu boyunu değiştirir, sayaç sıfırlar |

PCCC adları [Ü DF1 s.7-2, 7-3; K Wireshark]. 06/03'ün komşuları 02 ve 04 ayar yazar; FNC baytı sabit yazılmalı, hesaplanmamalıdır.

## 6. Korumalı cihaz
| Durum | Belirti | Karşılık ve kaynak |
|---|---|---|
| Logix, CPU Lock (parolalı) | 0xAC isteğine genel durum **10** | `Protected`; kimlik ve sağlık okunmaya devam eder [Ü PM020 s.56; ikinci yarı B] |
| Logix, etikette dış erişim "None" | etiket listede görünmez; okunursa hata | "etiket yok ya da dışarıya kapalı" [Ü PM020 s.42] |
| Logix, ayrıcalık ya da parola | genel durum 0F; FF ek 2100, 2102 | `Protected` [K] |
| CIP Security | düz 44818'de bağlantı reddi ya da kapsülleme durumu 006A | `Protected`, metin "CIP Security olabilir" [B] |
| SLC, MicroLogix OEM kilidi | S:1/14 = 1, 06/03 bayt 20 bit 6 | `Info` tanısı; durum yine okunur, programlama yazılımı eş proje ister [Ü SLC, ML14 s.509] |
| SLC, MicroLogix, PLC-5 erişim reddi | STS 60; EXT 0B, 10, 1E | `Protected` [Ü DF1] |
| Başka programlayıcı çalışıyor | EXT 1A, 1B; 06/03 bayt 24 sahibi ≠ 3F | `Precondition`, "mühendis bağlı" [Ü DF1] |
| PLC-5 bellek koruması | 06/03 bayt 17 ≠ 0; S:2/15 = 0 | `Info` tanısı [Ü DF1, PLC5] |
| Micro800 parolası | CCW yükleme ve indirmesi engellenir [Ü UM005 s.65]; CIP yanıtı **bilinmiyor** | hata kodu ne gelirse o gösterilir |

Sürücü parola sormaz, denemez; `Protected` gelen isteği aynı turda yinelemez. Anahtarın RUN'da olması koruma değildir, okumayı engellemez [B].

## 7. Emin olunmayanlar
1. **0xAC yanıt adedi:** PM020 D baskısının iki kopyasında da `02 00`, kayıt sayısı 5. Daha yeni baskı (J) açılamadı.
2. **0x73 çözümü** tek kaynaktan; Tür/Kod yorumu benim çıkarımım. **0x74** için kaynak yok. İkisi de kapalı.
3. **AuditValue'nun CIP adresi** okunan belgelerde yok. Aklımda sayılar var ama kaynaksız; bilerek yazılmadı.
4. **Durum sözcüğü, yeni denetleyiciler:** RM003 2008 tarihlidir ve GSV için yazılmıştır. 5370, 5380, 5480, 5570, 5580, 5590'da Identity özniteliği 5'in aynı bitleri taşıdığı pycomm3'e dayanır [K].
5. **Micro800 State = kip** tek bir Micro850'de denenmiş [T]; Micro820, 830, 870 ve öbür bellenimler bilinmiyor. D2 ile dönen yanıtın (b) mi (c) mi olduğu da net değil.
6. **SLC 5/05 ve MicroLogix 1100, 1200, 1400, 1500'ün 06/03 yanıtı** üretici belgesinden okunmadı; 24 baytlık düzen 5/03 ve 5/04'ündür. 1100, 1200, 1500 durum dosyası kılavuzları okunmadı; bunlarda S:1 ve S:5 çözümü ML1400'den ödünçtür ve `unverified` kalır.
7. **S:57 (PLC-5)** tek satırlık bir tanıma dayanır; metin OCR'dır. S:12'nin 11 numaralı kodu "kullanıcı programı toplamı hatalı" dediği için işlemcinin bu toplamı kendi denetiminde kullandığı düşünülebilir [B]. Hesabın veri tablolarını içerip içermediği yazmıyor; içeriyorsa çalışırken değişir ve `Exact` olamaz. Sahada iki okuma karşılaştırılmadan `Hint` gösterilmesi daha güvenlidir.
8. **PCCC'nin bağlantısız çalışması:** PLC-5E için gerçek kayıt var [Ü]; SLC 5/05 ve MicroLogix'te pycomm3 bağlantılı ileti kullanır [K]. 1761-NET-ENI için EIP s.6 "SLC 5/05 ile aynı hizmetleri kullanmaz" der ve nasıl erişileceğini yazmaz [Ü]. Bağlantısız istek reddedilirse Forward Open gerekir; sürücü o zaman kimliği yine verir, durumu `Unsupported` der.
9. **SLC 5/05 Identity durumu 0060** (kayıt 3b): Rockwell tablosuna göre "Run" gibi okunur, ama bu cihaz için dayanak yok. SLC kipi yalnız S:1'den alınır.
10. **Proje adı (0x64)** bağlantısız ve yeni bellenimlerde denenmedi. İstek sahibi kimliğine ne yazılacağı da açık: pycomm3 değerleri çalışan bir uygulamadan alındı, bize atanmış numara değildir.
11. **Omron, Schneider, PanelView** satırları ürün kayıt sayfaları ve arama özetlerinden; gerçek List Identity kaydı görülmedi. Omron W506 kılavuzu açılamadı.
12. CIP Security, güvenilir yuva ve ön kapı bilgisi arama özetidir [T]; 006A'nın ne zaman döndüğü bilinmiyor. Logix kapısı, SLC 5/05, PLC-5E ve MicroLogix bağlantı sayıları bulunamadı.
13. DF1, PLC5 metinleri OCR'dan okundu; bit ve bayt numaraları komşu satıra kaymış olabilir. PM015'in olay tablosunda sütunlar kaydığı için `ChangesToDetect` bit numaraları yazılmadı.
14. PLC-5 Enhanced tablosunda 55 kodu (L80B) yanında "PLC-5/25" basılıdır; L80B, PLC-5/80 olmalıdır, model adı bu koddan üretilmesin. 14–15. baytların anlamı kesin değildir.
15. `DriverError`, önem ve kip eşlemesi, okuma aralığı ve zaman aşımları tasarım önerisidir [B].

## 8. Giriş ve çıkışlar
2026-12-29'da eklendi; gerçek cihazda denenmedi. **Sürücü hiçbir ailede giriş ve çıkış okumaz** (`Unsupported`, cihaza bağlanmadan). Aşağısı adresleri ve nedenini kaydeder.

| Aile | Adres yazımı | Sayma | Kaynak |
|---|---|---|---|
| SLC 500 | `I:e.s/b`, `O:e.s/b`: yuva, word, bit. Örnek `O:3/15`, `I:7/8`, `I:2.1/3`; `I:0/23` ile `I:0.1/7` aynı yerdir | yuva **ondalık** 0–30, 0 = sabit denetleyicinin kendi klemensleri; bit **ondalık** 0–15 = klemens no; word yalnız 16 noktadan çok varsa yazılır | [Ü SLC s.1-2, E-8] |
| MicroLogix 1400 | aynı | yuva 0 = yerleşik G/Ç, 1–7 = genişleme; bit **ondalık** 0–15 | [Ü ML14 s.11-12] |
| MicroLogix 1000, 1100, 1200, 1500 | aynı sayılır | okunmadı | [B] |
| PLC-5 | `I:bbg/kk`, `O:bbg/kk`: raf, grup, klemens. Örnek `I:001/07`, `O:074/10` | hepsi **sekizlik**: raf 00–27, grup 0–7, klemens 00–07 ve 10–17 | [Ü PLC5, G/Ç görüntüsü adresleme] |
| Logix | etiket; modülün projedeki adına ve türüne bağlı | projeden bilinir | [B] |
| Micro800 | `_IO_…` ile başlayan proje değişkenleri | projeden bilinir | [B] |

**Neden okunmuyor**
- **SLC 500, MicroLogix:** değerler O0 ve I1 dosyalarındadır, ama 0F/A2'nin tür baytında kaynaklar uyuşmuyor. DF1 s.7-17 yuvaya göre çıkış için `8B`, giriş için `8C` yazar ve `80`–`83`'ü ayrılmış sayar; pycomm3 `82` ve `83` gönderir (3.8). Aynı sayfa listede olmayan türlerin öngörülemez sonuç vereceğini söyler; yanlış tür bir MicroLogix 1100'ü durdurmuştur (2.6). Bölüm 5 bu yüzden başka tür baytını yasaklar.
- **PLC-5:** 0F/01 tür baytı istemez, O0 ve I1 dosyaları bu yolla okunabilir görünüyor [B]. Bölüm 5 adresi S dosyasıyla sınırladığı için kapalıdır.
- **Logix, Micro800:** klemensin adresi yoktur; hangi etiketin hangi klemens olduğu ağdan kanıtlanamaz.

**Açmak için gerekenler (ayrı karar):** 8B ve 8C'nin bir SLC 5/05'te ve bir MicroLogix'te, makineye bağlı olmayan bir masada denenmesi; ardından bölüm 5'e dosya ve tür çiftlerinin (`00 8B`, `01 8C`) eklenmesi.

**Zorlama.** MicroLogix 1400'de zorlanan giriş, giriş dosyasındaki değeri değiştirir; zorlanan çıkış ise çıkış dosyasını **değiştirmez**, klemens dosyadan farklı olur [Ü ML14 s.12]. Okuma açılırsa bu yazılmalıdır. Zorlamanın etkin olduğu bugün de bildirilir: S:1/5 (SLC, MicroLogix) ve S:1/8 (PLC-5).

## Kaynaklar
Üretici (Rockwell Automation; kurumun kendi sitesi 403 verdiği için herkese açık kopyalar okundu):
- PM020: Logix5000 Data Access, 1756-PM020D-EN-P, 06/2016, https://silo.tips/download/logix5000-data-access
- PM015: Logix 5000 Controllers Information and Status, 1756-PM015O-EN-P, 11/2022, https://us03-imgcdn.ymcart.com/43978/2023/03/01/6/4/64e4c94b9b7b138a.pdf (I baskısı, 02/2018: https://www.readkong.com/page/logix-5000-controllers-information-and-status-1852484)
- PM014: Major, Minor, and I/O Faults, 1756-PM014N-EN-P, 03/2022, https://docs.mrosupply.com/product_documents/57/26/5726225/1756-pm014_-en-p_mIvRCvw.pdf
- PM012: Logix 5000 Controllers Messages, 1756-PM012J-EN-P, 03/2022, https://docs.mrosupply.com/product_documents/57/24/5724906/1756-pm012_-en-p_wUB0w8b.pdf
- RM003: Logix5000 Controllers General Instructions, 1756-RM003K-EN-P, 07/2008, https://www.artisantg.com/info/AB_Logix5000_Controllers_General_Instructions.pdf
- EIP: Communicating with RA Products Using EtherNet/IP Explicit Messaging, Rev 1.2, 07.06.2001, https://scadahacker.com/library/Documents/ICS_Protocols/Rockwell%20-%20Communicating%20with%20RA%20Products%20Using%20EtherNetIP%20Explicit%20Messaging.pdf
- DF1: DF1 Protocol and Command Set, 1770-6.5.16, 10/1996, https://archive.org/details/manualzilla-id-5651863 (OCR)
- SLC: SLC 500 Instruction Set, 1747-RM001G-EN-P, 11/2008, https://www.learncontrolsystems.com/SLC%20500%20Instruction%20Set%20-%201747-rm001_-en-p.pdf
- ML14: MicroLogix 1400 Instruction Set, 1766-RM001F-EN-P, 05/2014, https://media.distributordatasolutions.com/allenbradleyCSV-site/2017q2/779fb8820835a06e887f47b7893e2d1adf3e884e.pdf
- PLC5: PLC-5 Quick Reference, 1785-7.1, 05/1999, https://archive.org/details/manualzilla-id-7433213 (OCR)
- UM005: Micro820 User Manual, 2080-UM005G-EN-E, 12/2023, https://www.otomasyonavm.com/p-pdf/p-allen-2/plc/micro800/2080-um005g.pdf
- ODVA ürün kayıtları: https://marketplace.odva.org/products/ altında 1099 (NJ501), 1569 (BMEP58/BMEH58), 1724 (PanelView Plus 7)

Kaynak kodu (davranış anlatıldı, kod alınmadı):
- pycomm3 1.2.16, MIT, https://github.com/ottowayi/pycomm3 (`logix_driver.py`, `slc_driver.py`, `cip/status_info.py`)
- pylogix, Apache-2.0, https://github.com/dmroeder/pylogix (`docs/Documentation.md`) ; libplctag, MPL-2.0 ya da LGPL-2+, https://github.com/libplctag/libplctag
- Wireshark, GPL-2.0+, https://github.com/wireshark/wireshark (`packet-enip.c`, `packet-cip.c`)
- cpppo, GPL-3.0+ ya da ticari, https://github.com/pjkundert/cpppo (`server/enip_test.py`, gerçek kayıtlar)
- pymeu, MIT, https://github.com/aawilliams85/pymeu ; nmap `enip-info.nse`, Nmap lisansı, https://github.com/nmap/nmap/blob/master/scripts/enip-info.nse
- Tacliad, Nguyen, Gondree, "DoS Exploitation of Allen-Bradley's Legacy Protocol through Fuzz Testing", ICSS 2017, https://www.gondree.com/pdfs/tacliad_icss_17.pdf
- 0xAC öznitelikleri: https://forum.inductiveautomation.com/t/logix-driver-detect-edits-in-the-plc/40601
- Micro850 State: https://github.com/blanpa/node-red-contrib-cip-suite/issues/32 ve /pull/33 (lisans görülmedi)
