# Modbus TCP kayıt haritaları (genel sürücü)
**Denetim:** 2026-12-29, ikinci okuma. 60000 bloğu M241 (2014 ve .07), M251 (.03) ve M262 (.00 ve .08) System Library kılavuzlarıyla; M221 satırları EIO0000003297.04 ile; DVP adres ve özel aygıtları ES2 kılavuzuyla; Fatek ve Weintek özel yazmaçları kendi belgeleriyle; ABB V2 hata kodları 2CDC125036 ile; M580 yanıt örnekleri EIO0000001578.07 ile karşılaştırıldı. Bütün örnek çerçevelerin uzunluğu, bayt sayısı ve onluk/onaltılık çiftleri betikle yeniden hesaplandı. LS XGK F0000 bitleri, Omron kartının eşlemesi ve AH500 SM/SR anlamları kendi kılavuzlarında yeniden bulundu. AS, AX ve DPA kaynaklı satırlar yeniden doğrulanmadı.
**Sürücü incelemesi:** 2026-12-29. M241, M221, DVP (ES2 ve eski kılavuz), Fatek ve Weintek tabloları yeniden açıldı ve kodla karşılaştırıldı. Değişenler: kimliği belirsiz cihazda `2` (4.1, 4.2), M1068 kaydı (4.3), D1142/D1143 (3.5), istasyon denetimi (3.6), Fatek dereceleri (4.5). M262 System Library o gün açılamadı (bağlantı 404); 60012 değerleri yalnız üreticinin yardım sayfasının arama özetinde görüldü.

Hedef: markaya göre yazmaç haritası kullanan, yalnız okuyan genel Modbus TCP sürücüsü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir.

İşaretler: **[Ü]** üretici belgesi okundu · **[K]** çalışan bir uygulamanın kaynak kodu ya da gerçek cihaz kaydı okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim ya da çıkarımım. Kaynak kısaltmaları (köşeli ayraçta) sondadır; sayfalar basılı numaradır.
Uyarı: belgeler PDF metninden okundu, şekiller görülmedi. **Adresler sıfır tabanlı protokol adresidir** (çerçevede giden sayı). 4x0001 yazımı 0, 0x0001 yazımı 0 demektir.

**Üç ana kural**
1. Aynı adres her markada başka anlama gelir. Örnek: 60012 adresindeki `2`, M221'de *durdu*, M241/M251/M262'de *çalışıyor* demektir. Bu yüzden harita **profil** ile seçilir; profil yoksa yalnız FC43/14 gönderilir, yazmaç denenmez.
2. Profil ya FC43 yanıtındaki ürün kodundan (Schneider) ya da kullanıcının katalogdan seçtiği modelden gelir. Yazmaç değerine bakıp marka tahmin edilmez.
3. Modbus hiçbir markada program okutmaz. `capture` her profilde `Unsupported`'dır.

## 1. Kapsam
| Profil | Aileler | Port, unit, bağlantı | Cihazda açılması gereken |
|---|---|---|---|
| `schneider-m2x1` | M241, M251, M262 | 502, **unit 255**. En çok 8 sunucu bağlantısı; sınır aşılınca **en eski bağlantı kapatılır**, hepsi meşgulse yenisi reddedilir [Ü M241P s.92-93; M251P s.78-79; M262P s.116] | Güvenlik ayarlarında "Modbus Server" açık olmalı. Varsayılan için belge kendisiyle çelişir (bölüm 9, madde 6). RUNNING, STOPPED ve EMPTY'de yanıtlar [Ü M241P s.98, M251P s.85, M262P s.123] |
| `schneider-m221` | M221 | 502, **unit 255**. En çok 8; dokuzuncu istemci gelince **en eski bağlantı kapatılır** (EcoStruxure Machine Expert - Basic bağlantısı dışında) [Ü M221P s.97] | "Modbus server enabled" varsayılan **kapalıdır**; %M ve %MW'yi açar [Ü M221P s.99-100] |
| `schneider-pac` | M580, M340, NOC birimleri | 502. M340: 32 sunucu bağlantısı [Ü M340E]. M340'ın birim numarası yoktur, ayarlanamaz [Ü FAQ220396]: herhangi bir değer geçerlidir. M580 için 255 denenir [B] | Erişim denetimi açıksa sunucunun IP'si listeye eklenmeli [Ü M340E] |
| `delta-dvp` | ES2/EX2, SS2, SA2, SX2, SE; eski ES/EX/SS, SA/SX/SC, EH/EH2/SV | Yerleşik Ethernet yalnız SE ve -E modellerinde; öbürlerinde EN01 ya da RS-485 geçidi. 502, unit = D1121 (varsayılan 1) [Ü DVP; Delta kataloğu] | SE'de IP süzgeci varsa izin. ES2-E: 16 sunucu bağlantısı, bağlantı başına 100 word [Ü katalog] |
| `delta-as` | AS200, AS300; DVP-ES3 aynı aygıt düzenini kullanır [Ü WT-AS] | 502, unit 1 [Ü WT-AS]. 32 sunucu [Ü katalog, AS3xx] | Yok. Port SR1093 ile değişmiş olabilir [T] |
| `delta-ah` | AH500, AH560 | 502, unit 1 [B] | Bilinmiyor |
| `weintek` | cMT, iE, eMT, XE | **8000 ya da 502**: belge ikisini de yazar (bölüm 9, madde 5). Unit 1–31, varsayılan 1. En çok 64 istemci [Ü WT-MB] | Projede "MODBUS Server", arayüz Ethernet. "TCP/IP Gateway" açıksa aşağıdaki adresler **geçersizdir** [Ü WT-MB] |
| `fatek-fbs` | FBs + CBE, CM25E, CM55E | 502, en çok 8 bağlantı, 10 IP'lik izin listesi [Ü FBS12]. Unit = istasyon no (R4055) [B] | Birim sunucu kipinde ve protokolü Modbus/TCP olmalı. CM25E/CM55E için Port 4 de Modbus yapılır; CBE kendisi yapar [Ü FBS12] |
| `user-map` | ABB AC500 V2/V3/eco, LS XGT/XGB, Omron CP1/CJ2M + seçenek kartı, Micro800, Delta AX | 502 | **Kullanıcı önce programına eşleme yazar** (bölüm 3.7) |

**Bağlantı davranışı.** Cihaz başına tek bağlantı aç, işi bitince kapat. **M221, M241, M251 ve M262'nin dördünde de fazladan bağlantı işletmenin SCADA ya da HMI bağlantısını düşürebilir** [Ü]: bağlantı reddedilir ya da hemen koparsa ısrar etme, uzun bekle. Dördü de kip değişiminde (RUNNING, STOPPED, HALT dışına çıkınca) bağlantıları kendi kapatır [Ü]: kopma tek başına arıza değildir, bir kez yeniden bağlan [B].

**Unit seçimi.** Mevcut sürücünün varsayılanı olan 1, Schneider için uygun değildir. M221'de ayrı bir eşleme tablosu tanımlıysa onun unit'i %IWM/%QWM'yi verir; başka her unit hata vermeden normal %MW'yi okutur [Ü M221P s.102-103]. M241 ailesinde "Modbus TCP Slave Device" 1–247 arasında başka bir alan açar [Ü M262P]. Sıra: kullanıcı seçeneği → 255 → 1 [B; 255 önerisi: MBTCP s.23].

## 2. Çerçeve
Bütün çok baytlı alanlar **büyük uçludur** [Ü MBAPP, MBTCP].

### 2.1 MBAP başlığı (7 bayt) [Ü MBTCP s.5-6]
| Kayma | Uzunluk | Alan | İstek | Yanıt |
|---|---|---|---|---|
| 0 | 2 | Transaction id | sayaç | aynen döner |
| 2 | 2 | Protocol id | `0000` | `0000`, değilse Protocol hatası |
| 4 | 2 | Length | unit + PDU bayt sayısı | 2–254 arası [B: PDU en çok 253] |
| 6 | 1 | Unit id | bölüm 1 | aynen döner; doğrudan bağlı cihazda anlamı yoktur, uyuşmazlık hata sayılmaz [Ü MBTCP s.24] |

Yanıt transaction id ile eşlenir; eşleşmeyen yanıt atılır [Ü]. TCP yanıtı parçalı gelebilir: önce 7 bayt, sonra Length − 1 bayt oku.

### 2.2 Okuma istekleri [Ü MBAPP]
| FC | İstek PDU | Yanıt PDU | Üst sınır |
|---|---|---|---|
| 01 bobin | `01` adres(2) adet(2) | `01` bayt sayısı(1) veri; ilk bit = ilk baytın 0. biti | 2000 bit |
| 02 ayrık giriş | `02` … aynı | aynı | 2000 bit |
| 03 tutma yazmacı | `03` adres(2) adet(2) | `03` bayt sayısı(1) = 2 × adet, sonra word'ler | 125 word |
| 04 giriş yazmacı | `04` … aynı | aynı | 125 word |

Aileye göre daha küçük sınır kullan: DVP 100 word; ABB V2 100 word ve 255 bit [Ü ABB2; eski birim yazılımı]; Omron kartı 125 word ve 998 bit [Ü OMR s.4]. Bayt sayısı istenen adetle uyuşmazsa Protocol hatası.

### 2.3 FC43 / MEI 14, cihaz kimliği [Ü MBAPP s.43-46]
| Yön | Baytlar |
|---|---|
| İstek | `2B 0E` · kod (`01` temel, `02` düzenli, `03` genişletilmiş, `04` tek nesne) · nesne no |
| Yanıt | `2B 0E` · kod · uygunluk (`01`,`02`,`03`,`81`,`82`,`83`) · devamı var (`00`/`FF`) · sonraki nesne no · nesne sayısı · nesneler: no(1) uzunluk(1) ASCII |

- `00` üretici, `01` ürün kodu, `02` sürüm zorunludur. `03` adres, `04` ürün adı, `05` model adı, `06` uygulama adı isteğe bağlıdır; `80` ve üstü üreticiye özeldir.
- Devamı `FF` ise aynı istek "sonraki nesne no" ile yinelenir; en çok 8 tur [K mevcut sürücü]. Sonraki no büyümüyorsa dur [B].
- Cihaz istenenden düşük düzeydeyse kendi düzeyinde yanıtlar; bu hata değildir.
- Standardın kendi örnek yanıtında bir uzunluk baytı metinle uyuşmaz; bayt testi olarak kullanma.

### 2.4 İstisna yanıtı [Ü MBAPP s.48-49]
PDU = `FC | 80`, kod(1). FC43 için ilk bayt `AB`.

| Kod | Anlam | Sürücü |
|---|---|---|
| 01 | işlev yok | `Unsupported` (o işlev için) |
| 02 | adres yok | `Unsupported` (o alan için; öbür alanlar okunur) |
| 03 | değer yanlış ya da alan okumaya kapalı (ABB) | `Protocol`; ABB'de bölüm 7 |
| 04 | cihaz içi hata | `Protocol` |
| 05, 06 | sürüyor, meşgul | kısa bekleme, en çok 2 deneme [B] |
| 08 | bellek eşlik hatası | `Protocol` |
| 0A, 0B | geçit yolu yok, arkadaki cihaz susuyor | `Unreachable` |

Fatek ve Delta istisna yanıtları da `FC | 80` biçimindedir [Ü DVP s.4-8..4-11]. ABB V2 ek kodlar tanımlar: 10 uzunluk uyuşmuyor, 11 alan ile işlev uyuşmuyor, 12 fazla veri, 13 çift word'de tek sayı (ondalık) [Ü ABB2 böl. 11.5]. Weintek iç kodu 251–253'tür, ağdan gelmez [Ü WT-MB].

## 3. Kimlik
Her profilde önce FC43/14 denenir (kod `01`, nesne `00`). 01 istisnası, zaman aşımı ya da kopma "FC43 yok" demektir, arıza değildir.

### 3.1 FC43/14 desteği
| Aile | Destek | Nesneler |
|---|---|---|
| M241, M251, M262 | var, TCP [Ü M241P s.99,151; M251P s.85; M262P s.123] | `00` "Schneider Electric", `01` ürün (örnek TM241CE24T), `02` aa.bb.cc.dd |
| M580 CPU, NOC0301/0311/0321 | var [Ü M580H s.163-164; NOC s.220-222] | Belgedeki örnekler: BMEP584020 → `v02.10`; BMENOC0301 → `V02.04 build 0009`; BMENOC0321 → `V01.01 build 0004` |
| M340 CPU | **Ethernet'te de yanıtlar**: gerçek örnek `BMX P34 2020`, `v2.6`, unit 0, uygunluk `81` [T Shadowserver, 2022]. Belge yalnız seri hat için yazar [Ü M340S s.65-66]; Ethernet kılavuzunun tablosunda yok [Ü M340E s.345] | Üretici metni sonunda **iki boşlukla** gelir (uzunluk `14` hex): metinler kırpılır. Tekrarlanan boşluklu ürün adı (`BMX P34 2020`) olağandır |
| M340 raflı Ethernet modülü | yanıt **modülün** kimliğidir: `BMX NOE 0100`, `V2.30` [T Shadowserver] | Ürün kodu `BMX NOE`, `BMX NOC`, `BME NOC`, `BMENOC` ile başlıyorsa sonuç CPU'nun `order_code` ve `firmware` alanına **yazılmaz**, `extra`'ya konur |
| M221 | seri tabloda var; TCP için ayrı bir söz yok [Ü M221P s.136-137] | Denenir |
| Delta, Weintek, Fatek, LS, ABB, Micro800, Omron kartı | okunan işlev listelerinde yok [Ü] | Yanıt gelirse genel eşleme kullanılır |

Metinlerin sonundaki boşluk ve NUL her markada kırpılır. Alan eşlemesi: `00` → vendor, `01` → order_code, `02` → firmware, `04` ya da `05` → model, `06` → name.

### 3.2 `schneider-m2x1`: PLC_R ve ETH_R (FC03, unit 255)
%MW60000–60199 sabit yerdedir, salt okunur, yalnız ağdan erişilir; RUNNING ve STOPPED'da okunur. **Programda eşleme gerekmez** [Ü M241S s.12-17; M251S s.13-14; M262S s.17-19, 21; M241P s.22]. %MWn = protokol adresi n [B; M221 ve M241 belgeleri aynı sayıyı kullanır].

| Adres | hex | Tip | Alan | Kullanım |
|---|---|---|---|---|
| 60000 | EA60 | u16 | üretici no, `101A` = Schneider | **Denetim:** farklıysa bu haritayı bırak |
| 60001 | EA61 | u16 | ürün no | M262: 0816 L01, 0813 L10, 0810 L20, 0815 M05, 0814 M15, 0811 M25, 0812 M35 [Ü M262S s.17]. M241/M251 değerleri belgede yok |
| 60002 | EA62 | u32 | seri no | serial (sıra: 3.3) |
| 60004 | EA64 | 4 bayt | yazılım sürümü aa.bb.cc.dd | firmware; FC43 `02` ile karşılaştırılır |
| 60006 | EA66 | 4 bayt | boot sürümü | extra |
| 60008 | EA68 | u32 | donanım sürümü; yeni belgede "iç kullanım" | gösterme |
| 60010 | EA6A | u32 | yardımcı işlemci sürümü | extra |
| 60056 | EA98 | 6 bayt | MAC | extra |
| 60059 | EA9B | 16 bayt metin (STRING(15)) | ağdaki cihaz adı | name |

### 3.3 Bayt ve word sırası (`schneider-m2x1`)
Belgeler DWORD ve bayt dizilerinin yazmaca nasıl yerleştiğini **yazmıyor**. Beklenen düzen CODESYS'in küçük uçlu belleğidir: u32'de düşük word önce; bayt dizisinde `[0]` ilk word'ün **düşük** baytı [B]. Güvenli yol:
1. FC43 `02` metnini oku (örnek 05.01.12.06).
2. 60004–60005'i iki düzende çöz. Yalnız küçük uçlu çözüm metinle aynıysa düzen doğrulanmıştır; seri no, MAC ve ad bu düzenle çözülür.
3. Gömülü Modbus sunucusu yalnız **tek word** için tutarlılık garanti eder [Ü M241P s.99, M251P]. u32, metin ve imza alanları iki kez okunur; iki okuma aynı değilse değer kullanılmaz.
4. Düzen denetiminde ikisi de uymuyorsa ya da aa = bb ve cc = dd ise `serial` boş kalır, ham hex `extra` içine yazılır.

### 3.4 `schneider-m221`
FC43 yanıtı dışında ağdan okunan kimlik yok. Sürüm (%SW14–%SW16) için %MW karşılığı gösterilmiyor [Ü M221P s.176-181]; kullanıcı isterse kendi %MW'sine kopyalar.

### 3.5 `delta-dvp` (FC03)
| Adres | hex | Aygıt | Anlam |
|---|---|---|---|
| 5097 | 13E9 | D1001 | yazılım sürümü; biçimi belgede yok, **ham hex** göster. Gerçek kayıt: DVP14SS211R → `8840` [K DPA] |
| 5098 | 13EA | D1002 | program kapasitesi, adım: SS2 7920; ES2/EX2/SA2/SX2 15872; EH 15872; SA 7920; ES 3792 [Ü DVP s.2-39 ve 2-56; DVPA s.2-52]. EH3/SV2 30000 [T] |
| 5217 | 1461 | D1121 | istasyon no |
| 5236 | 1474 | D1140 | sağdaki birim sayısı |
| 5238, 5239 | 1476, 1477 | D1142, D1143 | **genişleme birimlerindeki** X ve Y nokta sayısı; ana birimin noktaları içinde değildir [Ü DVP; DVPA s.2-95] |
| 5241 | 1479 | D1145 | soldaki birim sayısı (SA2/SX2) |

**Model kodu, seri no ve ad yazmacı yoktur** [Ü]. Model kullanıcı seçiminden gelir; D1002 yalnız tutarlılık denetimidir.
Adres kuralı: S = `0000`+n · X = `0400`+n ve Y = `0500`+n (n sekizlikten çevrilir) · T = `0600`+n · M0–1535 = `0800`+n · M1536–4095 = `B000`+(n−1536) · C0–199 = `0E00`+n · D0–4095 = `1000`+n · D4096–11999 = `9000`+(n−4096) [Ü DVP s.4-11, 4-12; DVPA s.2-123; K ozelsalih, kufayeka]. EH3/SV2 için tablo okunamadı: aynı taban **varsayımdır**.

### 3.6 `delta-as`, `delta-ah`, `weintek`, `fatek-fbs`
- **AS:** model ya da sürüm yazmacı doğrulanamadı → kimlik kullanıcı seçiminden. Aday tablo [T, arama özeti; hex ve ondalık sütunlar birbirini tutuyor]: M `0000`, SM `4000`, S `5000`, D `0000`, SR `C000`, X `6000`, Y `A000` (bit), T `E000`, C `F000`, HC `FC00`.
- **AH500:** SR440–442 MAC (yüksek bayt önce), SR443–451 seri no (ASCII, **düşük bayt önce**) [Ü AHP], ama **Modbus tabanı okunan belgede yok**. AS tabanını AH'ye uygulama. Kimlik uygulanamaz.

**Weintek** (FC03; LWn = adres n, LBn = bobin n; üst sınır 9998) [Ü WT-MB, WT-SR s.22-7..22-12]

| Adres | hex | Tip | Anlam | cMT |
|---|---|---|---|---|
| 9026–9028 | 2342 | 3 × u16 | işletim sistemi yıl, ay, gün → firmware | evet |
| 9054 | 235E | u32 | model kimliği; değer tablosu yayımlanmamış → ham `extra` | evet |
| 9100 | 238C | 14 word metin | proje adı → name | evet |
| 9116, 9118 | 239C, 239E | u32 | proje boyu, bayt ve KB | evet |
| 9120 | 23A0 | u32 | EasyBuilder Pro sürümü | evet |
| 9122–9124 | 23A2 | 3 × u16 | derleme yıl, ay, gün | evet |
| 9135–9140 | 23AF | 6 × u16 | MAC; cMT'de yalnız 9135–9138 | kısmen |

HMI adı (LW-10884, 16 word) ve proje sağlaması (LW-12752, 16 word) Modbus aralığının **dışındadır**: kullanıcı makro ile boş bir düşük LW'ye kopyalamalıdır. u32 sırası belgede yok; düşük word önce varsayılır ve 9116 ÷ 1024 ≈ 9118 ile sınanır [B]. Tanımsız yazmaçlar için "0 döndür" seçeneği olabilir: **0 "bilinmiyor" sayılır**.

**Fatek FBs** (FC03; Rn = adres n) [Ü FBSR, FBS13 s.13-48..13-51]

| Adres | hex | Anlam |
|---|---|---|
| 4167 | 1047 | model. Düşük bayt: 0→10, 1→14, 2→20, 3→24, 4→32, 5→40, 6→60 nokta, 7→44MN. Yüksek bayt: 0 MA, 1 MC, 2 MN, 3 MU. Örnek `0104` = FBs-32MC |
| 4055 | 0FD7 | istasyon no |
| 3968 | 0F80 | `A55A` ise kullanıcı haritayı değiştirmiştir: **bu tablo geçersiz**, yalnız `Reachable` |

Seri no, ad ve işletim sistemi sürümü yazmacı yoktur. 3968 her oturumda ilk okunur; özel haritada bu adres de yanlış olabilir, o yüzden 4167'nin geçerli bir kod vermesi ayrıca aranır [B]. Model kodları küçük sayılardır, başka cihazlarda da rastlanır (`0000` hem FBs-10MA'dır hem de tanımsız yazmaçların olağan değeri). Bu yüzden 4055'in düşük baytı her zaman 0'dan farklı olmalıdır: istasyon no 1–254'tür [Ü FBS13].

### 3.7 Önce programda eşleme isteyenler (`user-map`)
| Marka | Ulaşılan alan | Sabit kimlik ya da durum |
|---|---|---|
| ABB AC500 V2 | Yalnız %M. %MW0.n = n (0–32767); %MW1.n = 32768 + n. Bir okuma 32767/32768 sınırını geçemez. Bit = bayt × 8 + bit [Ü ABB2 s.166-171] | yok |
| ABB AC500 V3, eco | "Modbus TCP Server" ETH altına elle eklenir; %MWn = n. PM5012 0–2047, PM5032/5052 0–8191, PM5072/5082 0–32767. Bayt sırası **ayardır** [Ü ABB3, ABBH] | yok |
| LS XGT, XGB FEnet | Sürücü "Modbus TCP/IP server" yapılır; DI, DO, AI, AO taban adreslerini kullanıcı yazar (FC02, 01, 04, 03) [Ü LSF s.5-10, 8-20; LSB s.5-8]. XGK durum bayrağı F0000: bit 0 RUN, 1 STOP, 2 ERROR, 3 DEBUG [Ü XGK] | yok; F alanının taban olabileceği yazmıyor |
| Omron CP1L, CP1H, CJ2M-CPU3x + CP1W-MODTCP61 | D1000–1199 = 0–199; CIO 1000.00–1199.15 = bobin 0–3199. 2 istemci; 30 sn sessizlikte kapanır; unit belirtilmemiş [Ü OMR s.3-5] | yok. Aynı kart FINS de konuşur: **FINS sürücüsünü kullan** |
| Omron CP2E, CJ2 | CP2E veri sayfası yalnız seri Modbus sayar [Ü P145]; W472 metninde Modbus geçmez [Ü] | TCP yok → `Unsupported` |
| Micro800 | CCW'de eşleme tablosu; CCW 12'den beri sunucu varsayılan **kapalı**. Geniş tiplerde yüksek word önce; metin yok [Ü MIC s.47-49, 103-106]. Unit bulunamadı | yok |
| Delta AX | CODESYS tabanlı; MW 0, QW 256 kayması [T VTS]. Belge okunamadı | bilinmiyor |
| M580, M340 | %MW = FC03, %M = FC01 [Ü]; %S ve %SW için erişim belgesi bulunamadı | kimlik FC43'ten, durum kullanıcıdan |

**Tuzak:** kullanıcı programının kopyaladığı "çalışıyor" biti, PLC durunca son değerinde **donar**. Bu yüzden durum tek başına alınmaz; program her çevrimde artan bir sayaç da yazmalıdır. Önerilen blok (tutma yazmacı, taban ayarlanır) [B, bizim tanımımız]: +0 `4F54`, +1 düzen sürümü `0001`, +2 sayaç, +3 kip (1 dur, 2 çalış), +4 hata kodu, +5 ve +6 program sürümü. İmza uymuyorsa blok yok sayılır; sayaç iki okumada (en az 2 sn ara) değişmiyorsa kip `Stop`.

## 4. Sağlık
Profil yoksa ya da durum alanı yoksa: yanıt geldiyse `Reachable`, kip `Unknown`. İstisna yanıtı da "ulaşılıyor" kanıtıdır.

### 4.1 `schneider-m2x1` (FC03, unit 255) [Ü M241S s.15-16, 45-48; M251S s.13-14, 39-42; M262S s.17-18, 42-46]
Üç ayrı istek: 60000/16 word, 60016/4 word, 60024/3 word (M251'de 60025/2, çünkü 60024 yoktur). 60027 tabloda yoktur; aralığı boşluktan böl.

| Adres | hex | Değer → sonuç |
|---|---|---|
| 60012 kip | EA6C | 0 uygulama yok → `Stop` + Warning · 1 → `Stop` · 2 → `Run`, ama yalnız aile biliniyorsa (aşağıda) · 4 HALT → `Stop` + **Fault** · 8 kesme noktası → `Pause` + Warning · başka → `Unknown` |
| 60013 boot uygulaması | EA6D | `FFFF` aynı · 0 yok → Warning · 1 yazılıyor → Info · 2 bellektekinden farklı → Warning (elektrik kesilince eski program döner [B]) |
| 60014 son durma nedeni | EA6E | 0 bilinmiyor, 1 donanım bekçisi, 2 sıfırlama, 3 istisna, 4 kullanıcı, 5 program, 6 uygulama silme, 7 hata ayıklama, 0A ağ isteği, 0B giriş, 0C anahtar, 0D kalıcı değişken uyuşmazlığı, 0E boot uyuşmazlığı, 0F güç kesintisi. Kip `Run` değilse Info |
| 60015 son uygulama hatası | EA6F | 0 yok; değilse kip HALT iken **Fault**, öbür durumda geçmiş kaydıdır → Info |
| 60016 (4 word) sistem hatası | EA70 | **Ters mantık: 0 olan bit hatadır**, hepsi `FFFF` = sorun yok → bit başına Warning |
| 60020 (4 word) | EA74 | yalnız 60024 = 3 iken: 0 olan bit, kısa devre görülen çıkış grubu. Bit–grup eşlemesi baskılar arasında farklıdır (2014: 0 ve 1 PTO blokları; yeni: 0–4 çıkış grupları): hangi grup olduğu yazılmaz, ham değer gösterilir. M251'de yok |
| 60024 yerleşik G/Ç, 60025 TM3 | EA78, EA79 | `FFFF` iyi · 1 hazırlanmadı → Info · 2 ayar hatası, 3 kısa devre, 4 besleme → Warning. M251'de 60024 yok |
| 60026 saat pili | EA7A | 0–100 %; 0 → Warning "pili değiştir". **M262'de geçersiz** [Ü M262S s.18] |

**`2` için aile koşulu:** `101A` yalnız üreticiyi söyler, `2` ise M221'de *durdu* demektir. FC43 ürün kodu ya da yayımlanmış bir M262 ürün numarası (60001) yoksa kip `Unknown` + Info olur. Üç ailenin üçü de FC43'ü TCP'de yanıtlar (3.1).

60015 kodları (hex): 0010 görev bekçisi · 0011 sistem bekçisi · 0012 G/Ç ayarı · 0018 tanımsız işlev · 0025 görev ayarı · 0026 hedef uyuşmuyor (M262) · 0050 geçersiz komut · 0051 bellek ihlali · 0102 tamsayı sıfıra bölme · 0105 işlemci aşırı yük · 0152 gerçel sıfıra bölme · 4E20 çok fazla olay · 4E21 sürüm uyuşmuyor · FFFF bilinmiyor.

60016 bitleri:

| Bit | M241 | M251 | M262 | en |
|---|---|---|---|---|
| 0 | hızlı G/Ç | – | hızlı G/Ç | Expert I/O error |
| 1 | TM3 | TM3 | G/Ç yolu | I/O bus error |
| 2, 3 | Ethernet 1, 2 | aynı | aynı | Ethernet interface error |
| 4, 5 | seri 1, 2 | – | seri 1, 2 (aşırı akım) | Serial line error |
| 6 | CAN | CAN | CAN | CAN error |
| 7, 8 | kartuş 1, 2 | – | – | Cartridge error |
| 9 | TM4 | TM4 | haberleşme yolu | Communication bus error |
| 10 | SD kart | aynı | aynı | SD card error |
| 11, 12, 13 (12 ve 13 yalnız yeni baskıda; 2014 baskısı 11'de biter) | güvenlik duvarı, DHCP, OPC UA | aynı | aynı | Firewall, DHCP, OPC UA server error |
| 14–26 | – | – | haberleşme yolu 14, 15 · halka 16 · enkoder 17, 18 · TMSES4 19–21 · adres 22 · NTP 23 · Syslog 24 · birincil ve ikincil NTP sunucusu 25, 26 (yalnız NTP istemcisi ayarlıysa) | M262 only |

Word sırası belgede yok: düşük word 60016 varsayılır [B]. Denetim: tanımsız üst bitler 1 olmalıdır; 60019 ≠ `FFFF` ise bitlere ad verme; her bit kendi yazmacı ve numarasıyla ayrı kayıt olur (`%MW60016.1`). Ham değer koda girmez, çünkü ikinci bir hata onu değiştirir ve ilki bitmiş görünür.

### 4.2 `schneider-m221` (FC03, unit 255) [Ü M221P s.176]
60012 (`EA6C`), u16: 0 uygulama yok → `Stop` + Warning · **2 → `Stop`** · **3 → `Run`** · 4 HALT → `Stop` + Fault · 5 güçsüz → `Unknown`. Başka hiçbir %SW ya da %S ağdan görünmez. 60000–60011 bu profilde okunmaz: M221 belgesi orada bir şey tanımlamıyor.
Bu profilin denetim değeri yoktur. FC43 ürün kodunu verirse ya da 01 istisnası gelirse (M241, M251, M262 bu işlevi bilir) `2` = `Stop`'tur. FC43 **yanıtsız** kalırsa ya da ürün kodu yoksa cihaz susan bir M241 olabilir: `2` için kip `Unknown` + Info.

### 4.3 `delta-dvp` [Ü DVP s.2-12, 2-39, 2-70]
| İstek | Alan | Sonuç |
|---|---|---|
| FC01 `0BE8`, 10 bit | M1000–M1009 | M1000 (bit 0): 1 → `Run`, 0 → `Stop`. M1004 söz dizimi hatası → Fault. M1008 bekçi → Fault. M1009 24 V düşük → Warning |
| FC01 `0C28`, 5 bit | M1064–M1068 | işlenen, söz dizimi, döngü hatası → Fault; M1067 yürütme hatası → Warning; yalnız M1068 → Warning "daha önce hata vermiş" |
| FC01 `0C33`, 1 bit | M1075 | flash yazma hatası → Fault |
| FC03 `13EC`, 1 | D1004 | söz dizimi hata kodu, 0 = yok |
| FC03 `13F2`, 3 | D1010–D1012 | çevrim süresi şimdi, en az, en çok; 0,1 ms |
| FC03 `142B`, 2 | D1067, D1068 | hata kodu ve adımı: `0E18` BCD çevirme, `0E19` sıfıra bölme, `0E1A` aygıt aralık dışı, `0E1B` negatif karekök, `0E1C` FROM/TO |

Eski SA/EH ailesinde D1010–D1012 ve M1000 aynı yerdedir [Ü DVPA]. M1067 ve D1067, STOP'tan RUN'a geçişte silinir; **M1068 ve D1068 birisi silene kadar kalır** ve D1068 ilk hatanın adımını tutar [Ü DVP; DVPA]. Yalnız M1068 kuruluysa hata geçmiştedir: D1067'nin `0000` değeri kod diye gösterilmez.

### 4.4 `weintek`
9025 (`2341`) işlemci yükü % · 9072, 9074, 9076 (`2370`, `2372`, `2374`; u32) panel, SD, USB1 boş alanı KB · bobin 9035–9038 (`234B`’den 4 bit) HMI, SD, USB1, USB2 yeri az → Warning. Depolama kayıtları yalnız SD yuvası ya da iki USB'si olan modellerde vardır [Ü WT-SR]: 0 boş alan **uyarı üretmez**, uyarı yalnız bobinden gelir. HMI'da RUN/STOP yoktur, kip `Unknown`, koşul `Reachable`. Saat 9017–9022 (sn, dk, saat, gün, ay, yıl). 9008 pil gerilimi (f32, yalnız eMT; 2,8 V altı) ilk sürümde okunmaz.

### 4.5 `fatek-fbs` (FC03) [Ü FBSR s.3-5..3-20]
**4139 (`102B`):** bit 0 = 1 → `Run`, 0 → `Stop`. Fault: 2 ladder sağlaması, 4 bekçi, 9 yığın, 10 donanım (ASIC), 11 desteklenmeyen işlev, 7 acil duruş, 8 anlık G/Ç aralık dışı (son ikisi `fatek-xgt.md` ile aynı derece). Bit 7 kuruluyken RUN biti programın çalıştığını kanıtlamaz: kip `Unknown`, çevrim süresi gösterilmez. Info: 3 bellek paketi takılı, 6 kimlik koruması. 5 ve 15 ana birim türü, 13 ve 14 kart ve saat bilgisidir, sorun değildir.
**4049 (`0FD1`)** duruş nedeni, kip `Stop` iken: 0 olağan · 1 desteklenmeyen işlev · 2 PLC kimliği programınkiyle uyuşmuyor · 3 ladder sağlaması · 4 yığın · 5 bekçi · 6 anlık G/Ç · 7 söz dizimi · 8 fazla birim · 9 fazla nokta · 10 sistem flash CRC. 0 dışı → Fault.
**4136–4138 (`1028`)** çevrim süresi önceki, en çok, en az. Birim açıkça yazmıyor (hata "< ±1 ms"): ms varsay [B]. **4128–4134 (`1020`)** sn, dk, saat, gün, ay, yıl, haftanın günü.

### 4.6 `delta-as`, `delta-ah`, `schneider-pac`
- **AS/AH anlamları** [Ü AHP; AS için T]: SM0 işlem hatası, SM8 bekçi, SM9 sistem hatası, SM10 G/Ç yolu hatası, SM215 çalışıyor, SR0 hata kodu, SR40–161 hata günlüğü, SR411/412 çevrim süresi (ms + µs). AS aday adresleri: SM0 `4000`, SM215 `40D7`, SR0 `C000`, SR40 `C028` [T + hesap]. AS kılavuzunun B.1 eki okunana kadar **uygulanmaz**; sonuç `Reachable`.
- **M580:** unit 100'deki tanı alanı (FC03; temel ağ 0/39, port 502 554/114, kimlik 2001/24) [Ü M580H s.162] alan düzeni verilmediği için kullanılmaz. Sağlık `Reachable`.

## 5. Değişiklik izi
| Profil | İstek | Değer | Güven |
|---|---|---|---|
| `schneider-m221` | FC03 60028 (`EA7C`), **7 word** | 7 word'ün hex dizisi | `Exact`: üretici imzayı "bütün sağlamaların toplamı" diye tanımlar, ayar ya da program değişince değişir [Ü M221P s.181]. 16 bitlik toplamdır, çakışma olasıdır; parça olarak 60012 eklenmez |
| `schneider-m2x1` | FC03 60028, **8 word** | 16 baytın ham hex dizisi | `Hint`: "derlemede yazılımın ürettiği uygulama imzası" [Ü]. Sağlama olduğu söylenmiyor; aynı kaynağın yeniden derlenmesi imzayı değiştirebilir [B] |
| `weintek` | 9116/2, 9120/2, 9122/3 | boyut, araç sürümü, derleme günü | `Hint`: aynı gün aynı boyda derleme kaçar |
| `weintek` + makro | kullanıcının kopyaladığı LW-12752, 16 word | proje sağlaması [Ü WT-SR] | `Exact`, yalnız kullanıcı adresi verirse |
| `delta-dvp` | FC03 `13EA`, 2 word | D1002, D1003 | `Hint`: "program belleğinin toplamı" [Ü]. Boş program değeri −15873 ya da −7920; bu yalın 16 bit toplam gibi duruyor, yer değiştiren komutu yakalamaz [B] |
| `delta-as`, `delta-ah` | SR227–SR308 indirme günlüğü (4 word'lük kayıtlar; 1 program, 2 ayar, 3 birim tablosu) [Ü AHP] | – | Adres kanıtlanana kadar `Unsupported` |
| `fatek-fbs`, `schneider-pac`, `user-map` | – | – | `Unsupported`. Fatek R4139 bit 2 yalnız sağlama **hatasını** gösterir |

İmza bütünüyle `0000` ya da `FFFF` ise değer yok sayılır. Kip "uygulama yok" iken iz üretilmez.

## 6. Program okuma
Yok. Okunan hiçbir belgede Modbus işlev kodu ile program dosyası veren bir yol tanımlı değil; `capture` = `Unsupported`, açıklama: "Bu cihazın programı Modbus ile okunamaz; üreticinin yazılımı ya da SD kart yedeği gerekir" / "The program cannot be read over Modbus; use the vendor software or an SD card backup".
- Delta DVP'de belgesiz özel kodlarla (0x64, 0x67) program okuyan bir açık kaynak proje var [K DPA]. Cihazın durumunu değiştirdiği için **kullanılmaz**.
- Schneider UMAS (FC 0x5A) ayrı bir protokoldür, bu sürücüye girmez.

## Giriş ve çıkışlar
2026-12-29'da eklendi; gerçek cihazda denenmedi. Yalnız adresi belgede yazan aileler okunur.

| Profil | Girişler | Çıkışlar | Sayım | Kaynak |
|---|---|---|---|---|
| `delta-dvp` | X0–X377 = `0400`–`04FF`, **yalnız FC02** | Y0–Y377 = `0500`–`05FF`, FC01 | **sekizlik**: Y7'den sonra Y10 | [Ü DVP s.4-11, 4-13, 4-14]; ikinci baskı s.4-15: https://www.strategysrl.eu/wp-content/uploads/2024/09/DELTA_PLC_DVP-Manual_EN.pdf |
| `fatek-fbs` | X0–X255 = bobin 1000–1255 (kılavuz yazımı 001001–001256), FC01 | Y0–Y255 = bobin 0–255 (000001–000256), FC01 | **onluk**: X9'dan sonra X10 | [Ü FBS13 s.13-48, 13-49]: https://www.esea.cz/support/fatek/FBs_Manual/Manual_2/Chapter_13.pdf |
| `schneider-m2x1` | – | – | – | FC01 %Q'yu, FC02 %I'yı okur [Ü M241P s.98], ama hangi adresin hangi klemens olduğu yazmıyor → `Unsupported` |
| `schneider-m221` | – | – | – | Ağdan yalnız %M ve %MW görünür [Ü M221P s.99-100] → `Unsupported` |
| `weintek` | – | – | – | Panelin kendi giriş ve çıkışı yoktur → `Unsupported` |

- **DVP girişleri:** kılavuz FC01 için "Input point X is not included" der; X yalnız FC02 ile okunur. Sürücü FC02'yi yalnız `0400`–`04FF` için gönderir.
- İki ailede de bir istekte en çok 255 nokta okunur [Ü DVP s.4-13; FBS13 s.13-47, orada PLC istemciyken geçerli sınır olarak yazar]; daha uzun aralık bölünür. Aralık, bölüm 3'teki denetim değeri doğrulanmadan okunmaz.
- Değerler PLC belleğindendir (`ProcessImage`). Zorlanmış (forced) nokta bilgisi okunan belgelerde yok: `forced` boş kalır.
- Fatek kullanıcısı haritayı değiştirmişse (R3968 = `A55A`) bobin adresleri de geçersizdir.

## 7. Korumalı cihaz
Modbus TCP'de parola ya da oturum yoktur; sürücü parola sormaz, göndermez.

| Belirti | Olası neden | Sürücü |
|---|---|---|
| TCP bağlantısı reddedilir ya da hemen kapanır | sunucu kapalı (M221, Micro800), IP izin listesi (M340, DVP-SE, Fatek, LS) | `Unreachable`; açıklamada iki neden de yazılır |
| Bağlantı var, yanıt yok | sunucu kapalı: M241 kapalıyken istekleri yok sayar [Ü M251P, M262P]; yanlış unit | Timeout; bir kez öbür unit denenir |
| ABB V2 istisna 03 | okumaya kapatılmış %M alanı; belgedeki örnek tam budur [Ü ABB2 böl. 11.5]. Aynı kod "değer izin verilen aralık dışında" anlamına da gelir | Adres ve adet sınır içindeyse `Protected`; değilse `Protocol` |
| Fatek R4139 bit 6 = 1; R4049 = 2 | kimlik koruması var; program bu PLC'ye ait değil | Info "programda kimlik koruması var"; ikincisi Fault |
| DVP M1069 (`0C2D`) = 1 | program parolalı [K DPA, tek kaynak] | gösterilmez, bölüm 9 |
| Weintek bobin 9033 (`2349`) = 1 | panelden proje geri okuma kapatılmış [Ü WT-SR] | Info "proje geri okuma kapalı"; değer yalnız okunur |
| M221 %SW7 bit 8 | uygulama korumalı; Modbus'tan görünmez [Ü M221P] | – |

## 8. Örnek çerçeveler ve izinli komutlar
### 8.1 Örnekler
`>` istek, `<` yanıt. Uzunluklar ve adresler hesapla denetlendi. **Elle kuruldu** olanlar gerçek cihaz yanıtı değildir.
```
# FC03; PDU MBAPP s.15 örneği (yazmaç 108-110), MBAP elle kuruldu
> 000b00000006ff03006b0003
< 000b00000009ff0306022b00000064
# FC43/14, M241; nesne değerleri M241P s.151 ve proje örneği, elle kuruldu
> 000100000005ff2b0e0100
< 000100000035ff2b0e010100000300125363686e656964657220456c656374726963010a544d3234314345323454020b30352e30312e31322e3036
# FC43/14, M580; değerler M580H s.164, elle kuruldu
> 000100000005ff2b0e0100
< 000100000030ff2b0e010100000300125363686e656964657220456c656374726963010a424d455035383430323002067630322e3130
# FC43/14 iki parça halinde (devamı FF, sonraki nesne 02), elle kuruldu
> 000200000005ff2b0e0100
< 00020000002cff2b0e0101ff020200125363686e656964657220456c656374726963010e544d3236324c32304d4553453854
> 000300000005ff2b0e0102
< 000300000015ff2b0e0101000001020b30352e30312e31322e3036
# FC43 desteklenmiyor (istisna 01), elle kuruldu
> 000100000005012b0e0100
< 00010000000301ab01
# M262, 60000'den 16 word: 101A, 0810 (TM262L20), seri 123456, sürüm 05.01.12.06, RUN, boot aynı,
# son duruş kullanıcı, hata yok. Bayt sırası bölüm 3.3 varsayımıyla; elle kuruldu
> 000400000006ff03ea600010
< 000400000023ff0320101a0810e24000010105060c0000000000000000000000000002ffff00040000
# M241, 60016'dan 4 word: bit 1 = 0, TM3 hatası; elle kuruldu
> 000500000006ff03ea700004
< 00050000000bff0308fffdffffffffffff
# M241 uygulama imzası, 8 word; elle kuruldu
> 000600000006ff03ea7c0008
< 000600000013ff031011112222333344445555666677778888
# M221 kip 3 = RUNNING; elle kuruldu
> 000700000006ff03ea6c0001
< 000700000005ff03020003
# M221 imza, 7 word (91F3 değeri M221P s.181 örneği); elle kuruldu
> 000800000006ff03ea7c0007
< 000800000011ff030e91f3000000000000000000000000
# DVP D1001-D1003: 8840 ve 7920 gerçek kayıttan [K DPA], -7920 boş program değeri; çerçeve elle kuruldu
> 000900000006010313e90003
< 00090000000901030688401ef0e110
# DVP M1000 = 0, STOP; gerçek kayıttaki değer [K DPA], çerçeve elle kuruldu
> 000a0000000601010be80001
< 000a0000000401010100
# DVP geçersiz adres; RTU örneği DVP s.4-8..4-11 (01 01 04 00 00 10 3C F6 -> 01 81 02 C1 91), CRC atıldı
> 000b00000006010104000010
< 000b00000003018102
# Fatek R4139 = 0001, RUN; elle kuruldu
> 000c000000060103102b0001
< 000c000000050103020001
# Fatek R4167 = 0104, FBs-32MC; elle kuruldu
> 000d00000006010310470001
< 000d000000050103020104
# Weintek 9025'ten 4 word: yük %17, sistem 2024-05-14; elle kuruldu
> 000e00000006010323410004
< 000e0000000b010308001107e80005000e
# Omron kartı D1050-D1053; PDU OMR s.13 örneği, MBAP elle kuruldu
> 000f00000006010300320004
< 000f0000000b0103081234567890abcdef
```
Benzetici ayrıca şunları üretmeli: parçalı TCP yanıtı, yanlış transaction id'li eski yanıt, istisna 02, 06 ve 0B, unit 255 dışında susan M241, 60012 = 2 dönen hem M221 hem M241, R3968 = `A55A` olan Fatek, dokuzuncu bağlantıda en eskiyi kapatan sunucu, donmuş sayaçlı `user-map`.

### 8.2 İzinli komutlar
Denetim işlev kodu **ve** biçim üzerinde yapılır.

| Kod | Koşul | Yan etki |
|---|---|---|
| 01, 03 | adres ve adet profil tablosunda | yok (standart okuma [Ü MBAPP]) |
| 02 | `delta-dvp` için `0400`–`04FF` (X girişleri); `user-map` (LS, ABB) | yok |
| 04 | yalnız `user-map` (LS, ABB) | yok |
| 2B | ikinci bayt `0E`, kod `01`–`04` | yok |

Her istek cihazın haberleşme payını ve bir bağlantısını kullanır; M580 istekleri çevrim başına sınırla sıraya koyar [Ü M580H]. Blokları birleştir, en sık 1 sn'de bir oku [B].

**Asla gönderilmeyecek işlevler** (listede olmayan her kod da engellidir): 05, 06, 0F, 10 yazma · 15 dosya kaydı yazma · 16 maskeli yazma · **17 (ondalık 23) okur gibi görünür ama yazar** · 08 tanı (M340'ta 08/0A, M580'de "Clear" alt kodları sayaç siler [Ü M340S s.65, M580H s.163]) · 07, 0B, 0C, 11 (standartta yalnız seri hat) · 14, 18 · 2B'nin `0D` alt türü (CANopen) · 5A UMAS · 64, 67 Delta özel.

**Bu adreslere yazmanın sonucu** (yazma zaten yasak; engel yalnız `otc-sim` benzeticisine karşı test edilir, gerçek cihazda denenmez):
- DVP: M1072 `0C30` RUN/STOP · M1031–M1034 `0C07`–`0C0A` bellek silme ve çıkış kapatma.
- Fatek: R4049 `0FD1` = A55A PLC'yi zorla RUN yapar · M1912 `0F48` acil duruş · M1913 `0F49` çıkışlar kapalı · M1914–M1917 `0F4A`–`0F4D` bellek silme.
- Delta DVP: M1035 `0C0B` X7 girişini RUN/STOP anahtarı yapar (kalıcı).
- Weintek: LB-9047 (`2357`) paneli yeniden başlatır, LB-9048 (`2358`) onun kilidini açar, LB-9033 (`2349`) proje geri okumasını açar/kapatır [Ü WT-SR].
- Schneider: %MW62000–62199 komut alanıdır (PLC_W, ETH_W; kontrolörü durdurma ve sıfırlama komutu buradadır) [Ü M241P s.22]; **okunmaz da**. %MW62200–63999 yeniden yerleştirme tablosunun **yazılabilir** yarısıdır, programın kendi değişkenlerine yazar [Ü M241P s.22]. M241, M251 ve M262'de %MW0–59999 da programın çalışan verisidir.
- Delta AS/AH: SM22–24 günlükleri siler, SM204 ve SM205 bellek siler, SM206 çıkışları kapatır, SM215 (R/W) [Ü AHP; AS için T].

## 9. Emin olunmayanlar
1. `schneider-m2x1` bayt ve word sırası (3.3, 4.1). Belgede yok; seri no ve bit tablosu bu varsayıma dayanır, denetim adımı şart. [B]
2. %MW60000'in protokol adresinin tam 60000 olduğu. Belge sütunu "Modbus Address" der ve 60000 yazar, ama bir çerçeve örneği vermez. 60000 = `101A` denetimi bunu yakalar.
3. M221 imzasında 7 word'ün %SW94/%SW95 ile ilişkisi; belge yalnız aralığı ve bir örnek değer verir. M241 düzeni 8 word'dür (60035 dahil).
4. M221'in FC43'ü TCP'de yanıtladığı; yalnız seri tabloda yazıyor. M340 için ağdan alınmış gerçek örnek var (3.1), ama kaynağı üretici belgesi değil, internet tarama raporudur. Hangi M340 modelinde CPU'nun, hangisinde ağ modülünün yanıtladığı bilinmiyor; 02 numaralı UMAS yanıtıyla karşılaştırılır.
5. Weintek portu: aynı belgede ayar tablosu 502, metin "HMI portu ile aynı, varsayılan 8000" der. Bir dağıtıcı notu cMT için 502 der [T]. Seçenek kullanıcıya açık olmalı; önce 8000 denenir, bağlantı kurulamazsa 502.
6. M241 ve M251'de Modbus sunucusunun varsayılanı: aynı paragraf hem "etkin değil" hem "ayarsız destekler" der. M262 belgesi yalnız ikincisini söyler.
7. DVP D1003'ün hangi değişikliği kaçırdığı; toplamın yöntemi yazmıyor. ES2 kılavuzu varsayılanı 15872 (artı), eski kılavuz −15873 verir. [B]
8. DVP EH3/SV2: taban adresler ve D1002 = 30000 yalnız arama özetinden. [T]
9. DVP D1001 biçimi: tek gerçek kayıt `8840`; sürüme çevirme kuralı yok.
10. AS bütün taban adresleri tek arama özetinden [T]; SM/SR anlamları AH kılavuzuna benzetildi. AH500'ün Modbus tabanı ve AX'in haritası hiç bulunamadı. AH'de SR413–414 ile SR415–416'nın ikisine de "en çok" yazılmış; hangisinin en az olduğu belirsiz.
11. DVP M1069'un parola göstergesi olduğu: tek açık kaynak proje. [K]
12. Weintek u32 sırası ve metinlerin bayt sırası; belge yazmıyor. Ad önce düşük bayt önce çözülür, yazdırılamayan karakter çıkarsa ters denenir. [B]
13. Fatek çevrim süresinin birimi, Ethernet biriminin beklediği unit ve R3968'in özel haritada nereden okunacağı. [B]
14. M580 ve M340'ta %S/%SW'nin Modbus ile okunup okunamadığı. Yalnız bir forum iddiası bulundu (yalnız %M/%MW). [T]
15. Micro800: unit ve sistem değişkenlerinin eşlenip eşlenemediği. Bağlantı sayısı çözüldü: Micro820 için 16 istemci, 24 sunucu [Ü MIC s.48]; öbür Micro800 modelleri için bakılmadı.
16. LS: taban adresin F alanı olabileceği ve F0044 sonrasındaki bayrak numaraları (tablolar kaymış).
17. ABB V3'te FC43'ün olmadığı: işlev listesinde geçmiyor, ama "yok" diye de yazmıyor. PM56xx %M boyutları karışık okundu, tabloya alınmadı.
18. CP2E için bir blog yerleşik Modbus TCP'den söz ediyor [T]; Omron veri sayfası bunu desteklemiyor. W614 okunamadı.
19. 4.1, 4.3 ve 4.5'teki Info/Warning/Fault dereceleri bizim seçimimizdir; üreticiler derece vermez. [B]
20. M241/M251/M262'de "hepsi meşgulse yeni bağlantı reddedilir" ile "en eskisi kapatılır" ayrımının hangi zaman ölçeğinde işlediği yazmıyor: tek bir ek bağlantının SCADA'yı düşürmeyeceği **varsayılamaz**.

**Henüz yazılmaması gerekenler:** `delta-as`, `delta-ah` ve AX yazmaçları · M580 unit 100 tanı alanı · `schneider-m2x1` seri no ve 60016 bit çözümü, sürüm karşılaştırması (3.3) geçmeden · DVP M1069'dan `Protected` üretmek · EH3/SV2 için `delta-dvp` haritası.

## Kaynaklar
- **MBAPP** Modbus Application Protocol V1.1b3 (26.04.2012): https://www.modbus.org/file/secure/modbusprotocolspecification.pdf
- **MBTCP** Modbus Messaging on TCP/IP Implementation Guide V1.0b (24.10.2006): https://millenia.cars.aps.anl.gov/software/epics/Modbus_Messaging_Implementation_Guide_V1_0b.pdf
- **M241S** M241 PLCSystem Library Guide EIO0000003065.07 (04/2026): https://media.distributordatasolutions.com/228/schneider_synd_us_xlsx/944f88d7a982d97396fc161705784531ce1cf4c9.pdf ; 2014 baskısı EIO0000001438.02 aynı adresleri verir
- **M251S** M251 PLCSystem Library Guide EIO0000003095.03, M251 User Guide EIO0000004273.02 içinde: https://images.vanegmond.nl/b0f8dc02-c353-402c-91bc-d052e33f0097/1122338
- **M262S** M262 System Library Guide EIO0000003667.08 (10/2025): https://rexel-cdn.com/products/fc803f0dbc1811285cbfe4e7ebafec9efa7b371c.pdf (sonraki denemede 404)
- **M241P** M241 Programming Guide EIO0000003059.07 (12/2023): https://jgautomatisatie.be/wp-content/uploads/2024/02/Schneider-Modicon_M241-Programming-Guide-EN-EIO0000003059-07.pdf
- **M251P** M251 Programming Guide EIO0000003089.11: https://download.se.com/files?p_Doc_Ref=EIO0000003089&p_enDocType=User+guide
- **M262P** M262 Programming Guide EIO0000003651 (05/2020): https://daxautomacao.com.br/wp-content/uploads/2020/09/M262-Guia-de-Programacao_compressed.pdf
- **M221P** M221 Programming Guide EIO0000003297.04 (09/2025): https://download.se.com/doc/EIO0000003297/M221-Programming-Guide-EN-EIO0000003297-04.pdf
- **M580H** M580 Hardware Reference EIO0000001578.07 (09/2017): https://media.distributordatasolutions.com/schneider/2018q1/7e128e4c5c7469edc9009a7fc11276861de9f2ac.pdf
- **NOC** BMENOC0321 Installation and Configuration NVE24232.04 (12/2018): https://rexel-cdn.com/Products/4B7EA1AE-A33E-4709-8462-330B17DEC98C/4B7EA1AE-A33E-4709-8462-330B17DEC98C.pdf
- **M340S** M340 Serial Link 35012430.14 (12/2018): https://fra-connect.mo.cloudinary.net/PRODUCT/DOCUMENT/1887/BMXP342020_NOTICE_12.pdf · **M340E** M340 for Ethernet 31007131.17 (10/2019): https://media.distributordatasolutions.com/schneider2/2021q1/documents/1cc5ad5b22977f6727e3c49ee62e5bf890f45295.pdf
- **DVP** DVP-ES2/EX2/SS2/SA2/SX2/SE Operation Manual, Programming: https://archive.org/details/manualsonline-id-dcc780e2-02d8-4d73-ad47-dca17d60a0c3 · **DVPA** DVP-PLC Application Manual: https://cdn.novusautomation.com/downloads/manual%20-%20plc%20application%20-%20english.pdf
- **DPA** ufukefekaya-tr/delta-plc-agent (MIT; DVP14SS211R kaydı, RS-485): https://github.com/ufukefekaya-tr/delta-plc-agent . Adres tabanlarını doğrulayan öbür depolar: ozelsalih/deltamodbuslib, kufayeka/node-red-contrib-modbus-delta-plc. Yalnız okundu, kod alınmadı
- **AHP** AH500 Programming Manual: https://archive.org/details/manuals-plus-ah500-programming-manual-18cbc8c1 ; ikinci kopya https://ametex.ru/upload/iblock/20b/20b934c54a799c6f314bc0706f899484.pdf
- **WT-AS** Weintek, Delta AS300/DVP-ES3 Modbus TCP/IP bağlantı kılavuzu: https://dl.weintek.com/public/PLC_Connect_Guide/DELTA_AS300_DVP_ES3_MODBUS_TCP_IP.pdf · **WT-MB** MODBUS Server: https://dl.weintek.com/public/PLC_Connect_Guide/MODBUS_Server_COM_Ethernet.pdf · **WT-SR** EBPro bölüm 22, V6.10.01: https://dl.weintek.com/public/EBPro/UserManual/eng/UserManual_separate_chapter/Chapter-22-System-Registers-UserManual-eng.pdf
- **FBS12, FBS13** FBs kılavuzu bölüm 12 ve 13: https://www.esea.cz/support/fatek/FBs_Manual/Manual_2/Chapter_12.pdf , `Chapter_13.pdf` · **FBSR** özel röle ve yazmaçlar: https://www.esea.cz/support/fatek/doc/FBs-Manual_Web_English/FBs-Special-Relay-Register-List-EN.pdf
- **FAQ220396** Schneider Electric SSS FAQ000220396, M340 Modbus birim numarası (se.com) · **Shadowserver** Accessible Modbus raporu, örnek satırlar 2022-02-17: https://www.shadowserver.org/hp-rewrite/beb13b3f29740c6f27c875c8205201bb
- **ABB2** 2CDC125036M0202 (08.2007): https://library.e.abb.com/public/da3758f8723d53a3c1257c210040dd65/2CDC125036M0202.pdf · **ABB3** 3ADR010980 rev. 3 ve 3ADR010810 (library.e.abb.com) · **ABBH** https://help.plc.abb.com/modbus_tcp_addresses_for_pm50xx.html
- **LSF** XGT FEnet V2.30 ve **LSB** XGB FEnet V1.5 (ls-electric.com) · **XGK** XGK CPU kılavuzu, ek 1
- **OMR** CP1W-MODTCP61 Application and Setup Guide rev. 2.00a (29.07.2011): https://www.tecnical.cat/PDF/OMRON/PLCs/CP1/CP1W_MODTCP61_Modbus_TCP.pdf · **P145** CP2E veri sayfası: https://files.omron.eu/downloads/latest/datasheet/en/p145_cp2e_datasheet_en.pdf
- **MIC** Micro820 User Manual 2080-UM005G-EN-E (12/2023), Rockwell Literature Library
- **VTS** VTScada Delta adresleme sayfası [T]: https://www.vtscada.com/help/Content/D_Tags/D_DeltaAddressing.htm · AS adres tablosu özeti [T]: https://deltronics.ru/images/manual/AS300_AS200_Modbus_table.pdf (açılmadı)
