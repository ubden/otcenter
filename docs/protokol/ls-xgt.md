# LS ELECTRIC XGT FEnet (adanmış protokol, TCP 2004, UDP 2005)

Denetim: 2026-12-29, ikinci okuma. Başlık, 0054/0055, 00B0/00B1 yerleşimi, bayrak bitleri ve hata kodları FE ile, başlık ve dört örnek ayrıca EMTA ile; F adresleri ve bitleri FE Ek A, XGK, XBCH, XBCSU ile; XGI bayrak adları XGI ile; GLOFA bölümü GL ile; VK ve HL davranışı kaynak kodlarıyla; sürüm listesi CISA sayfasıyla karşılaştırıldı; bütün Length ve BCC değerleri yeniden hesaplandı. PDF metni kullanıldı, sayfa görüntüsü ve gerçek cihaz kullanılmadı.
Üçüncü okuma, 2026-12-29: FE bölüm 8 ve 10.4, EMTA bölüm 5, XGK, XGI, XBCH ve XBCSU bayrak listeleri yeniden açıldı; XEC ve XECSU ilk kez okundu. **Düzeltme:** XEC'in bayrak adresleri belgelidir ve XGK'nınkilerle aynıdır; önceki metin tersini söylüyordu.

Hedef: XGK, XGI, XGR ve XGB için yalnız okuyan sürücü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir.

İşaretler: **[Ü]** üretici belgesi okundu · **[K]** çalışan bir uygulamanın kaynak kodu okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim ya da çıkarımım.
Kısaltmalar (künyeler sonda): **FE** XGT FEnet kılavuzu V2.21, **EMTA** XGB FEnet modülü (XBL-EMTA) kılavuzu, **XGK**, **XGI** CPU kılavuzları, **XBCH**, **XBCSU**, **XEC** ve **XECSU** XGB ana birim kılavuzları, **GL** GLOFA Ethernet kılavuzu, **VK** = VagabondK.Protocols (C#, LGPL-2.1), **HL** = ls-xgt-plc-tools (Python, MIT; gerçek PLC'de denendiğine dair bir ifade yok).
Tablolar PDF metninden çıkarıldı, sayfa görüntüsü görülmedi. FE'nin daha yeni bir sürümü (V3.62, 2025-05) var; okunamadı.

## 1. Kapsam
| Aile | CPU Info | Bu protokolde ne var |
|---|---|---|
| XGK (CPUA, E, S, H, U, SN, HN, UN) | `A0` | Okuma + **durum isteği 00B0** [Ü FE] |
| XGI (CPUE, S, H, U …) | `A4` | Aynı [Ü FE]; bayrak **adresleri** belgede yok |
| XGR (yedekli) | `A8` | Aynı [Ü FE]; ana/yedek biti başlıkta |
| XGB, MASTER-K dilli: XBC, XBM | `B0`, ama aşağıdaki uyarı | Okuma [Ü EMTA]; 00B0 bu ailede **belgelenmemiş** |
| XGB, IEC dilli: XEC | `B4` | Okuma [Ü EMTA]; 00B0 belgelenmemiş; bayrak adresleri XGK ile aynı [Ü XEC, XECSU] |
| GLOFA-GM, MASTER-K (eski) | — | Başka şirket kimliği ve başka durum yerleşimi [Ü GL]; bölüm 2.6 |

**Uyarı, aile tanıma.** EMTA kendi içinde çelişir: başlık tablosu XGB için `B0`/`B4` der, ama yanıt tablosunda ve iki yanıt örneğinde CPU Info `A0`'dır [Ü EMTA s.5-3, 5-6..5-8]. Yani `A0` yanıtı "bu bir XGK" demek **değildir**. Aileyi kullanıcı seçer; 00B0 yalnız kullanıcı XGK, XGI ya da XGR seçtiyse gönderilir. Bayt 12 seçimle uyuşmazsa yalnız kip bildirilir; bayrak, sayaç ve giriş/çıkış değeri gösterilmez.

**Taşıma.** TCP **2004** ve UDP **2005**; Modbus TCP 502 ayrı sürücüdür [Ü FE]. Başlık ikisinde de aynıdır. İlk sürüm TCP.

**Bağlantı sayısı.**
- XGK/XGI/XGR, XGL-EFMT(B) vb.: "dedicated connections" ayarı kadar. OS V6.0'a kadar 1–16, varsayılan 3; daha yenide sunucu portu başına en çok 64 [Ü FE s.5-8..5-13, 8-2].
- XGB XBL-EMTA: sunucu için en çok 4 kanal, çerçeve en çok 512 bayt [Ü EMTA bölüm 2, s.5-1]; aynı kılavuzun s.5-6 tablosu Length için üst sınırı `0100` yazar (256 olabilir). XGB'de tek okumada en çok 128 bayt iste [B]. XEC-U yerleşik FEnet: 16 kanal [T].
- Boşta kalan bağlantıyı modül "receive waiting time" sonunda kapatır [Ü FE]. Sürücü bunu hata saymaz, yeniden bağlanır.

**Cihazda açılması gerekenler.** Modül IP ayarı yapılmış ve indirilmiş olmalı; sürücü "XGT server" (hiçbir şey seçilmediyse varsayılan budur) [Ü FE s.8-1]. Host table açıksa sunucunun IP'si eklenmelidir, yoksa reddedilir [Ü yardım LP311]. XGB'de EMTA için CPU sürümü: modüler ≥ V1.4, kompakt ≥ V1.0 [Ü EMTA]. Modbus seçilmiş modülde bu protokol yanıt vermez. Sürücü bunları açamaz, kullanıcıya söyler.

**XGR.** "One IP Solution" açıkken ana taban IP'yi, yedek taban IP+1'i alır [Ü FE]. Yedeği izlemek için ikinci adres ayrıca eklenir.

## 2. Çerçeve
Bütün 16 ve 32 bit sayılar **küçük uçlu**: `0054` telde `54 00` [Ü FE, EMTA örnekleri].

### 2.1 Başlık, 20 bayt [Ü FE s.8-2; EMTA s.5-3]
| Kayma | Uzunluk | Alan | İstekte | Yanıtta |
|---|---|---|---|---|
| 0 | 8 | Şirket kimliği "LSIS-XGT" | `4C 53 49 53 2D 58 47 54` | aynı |
| 8 | 2 | ayrılmış | `00 00` | `00 00` |
| 10 | 2 | PLC Info | `00 00` | bölüm 2.2 |
| 12 | 1 | CPU Info | `A0` (aşağıdaki not) | aile kodu |
| 13 | 1 | Çerçeve kaynağı | `33` | `11` |
| 14 | 2 | Invoke ID | sayaç | aynen döner |
| 16 | 2 | Length: 20. bayttan sonrakilerin sayısı | | |
| 18 | 1 | FEnet konumu | `00` | bit 0–3 yuva, bit 4–7 taban |
| 19 | 1 | BCC | 0–18 arası baytların toplamının alt 8 biti | aynı kural ya da `00` |

- **CPU Info, istekte:** EMTA örnekleri ve HL `A0`, VK `00` gönderir. İkisi de işleyen kod ve belgede geçtiği için `A0` seçildi; cihazın bunu denetleyip denetlemediği belgede yok.
- **BCC:** FE hem "ayrılmış, 00" hem "başlık bayt toplamı" der. EMTA'nın dört örneği toplam kuralıyla elle doğrulandı. VK toplamı gönderir, yanıtta 0 gelirse kabul eder; HL hep 0 gönderir. **Karar:** doğru toplamı gönder; yanıtta doğru toplamı ya da `00`'ı kabul et, başkasını reddet.
- **Yanıt eşleme** [K VK]: şirket kimliği, kaynak = `11`, invoke ID, Length, komut kodu ve veri türü tutmalı. TCP'de önce 20 bayt, sonra Length kadar oku. Üst sınır koy: 1500 bayt [B].
- Zaman aşımı: VK 1 sn; öneri 3 sn, bağlantı başına tek istek [B].

### 2.2 PLC Info, yanıtta [Ü FE s.8-2]
| Bit | Anlam |
|---|---|
| 0–5 | CPU türü: `01` XGK-CPUH ya da XGR-CPUH, `02` XGK-CPUS, `05` XGI-CPUU. Öbürleri belgede yok |
| 6 | 0 = ana ya da tek, 1 = yedek |
| 7 | 1 = CPU hatası |
| 8–12 | `1` RUN, `2` STOP, `4` ERROR, `8` DEBUG. Alan beş bittir, beşincisinin (bit 12) anlamı yazılmamış: 1 gelirse kip bilinmiyor sayılır |
| 13–15 | ayrılmış |

Telde alt bayt öndedir: `01 01` → CPU türü 1, RUN. `81 06` → CPU türü 1, hata biti, STOP+ERROR. Bu alan **her** yanıtta gelir; durum isteği olmayan ailelerde de kip buradan okunur.
EMTA örneklerinde bu alan `11 01` (tür 17, RUN) ve `02 08` (tür 2, DEBUG) olarak basılıdır; 17 türünün karşılığı yazılmamıştır.

### 2.3 Okuma: 0054 / 0055 [Ü FE s.8-6..8-10; EMTA s.5-5..5-8]
| Kayma (gövdede) | Uzunluk | İstek | Yanıt, başarılı | Yanıt, hata |
|---|---|---|---|---|
| 0 | 2 | `54 00` | `55 00` | `55 00` |
| 2 | 2 | veri türü | aynı | aynı |
| 4 | 2 | `00 00` | değerlendirme (örnekte `08 01`) | değerlendirme |
| 6 | 2 | blok sayısı | hata durumu `00 00` | `FF FF` |
| 8 | 2… | bloklar | blok sayısı | hata kodu, 1 ya da 2 bayt |
| 10 | … | | blok başına: uzunluk (2) + veri | |

- Veri türü: `00` bit, `01` bayt, `02` sözcük, `03` çift sözcük, `04` uzun sözcük, `14` (hex) **sürekli**.
- Tek tek okuma: en çok 16 blok; blok = ad uzunluğu (2) + ASCII ad.
- Sürekli okuma: tam 1 blok, yalnız **bayt** türü değişken (`%FB…`, `%MB…`), adın ardından bayt sayısı (2). En çok 1400 bayt; XGB'de çerçeve 512 baytı aşmamalı. Sürücü sınırı: 256 bayt [B].
- **Ad:** `%` + alan harfi + tür harfi (X, B, W, D, L) + onluk sayı; en çok 16 karakter. Bayt adresi = sözcük × 2: F44 → `%FB88`.
- **Bit okuma yasak.** EMTA s.5-5 bit adresini onluk toplam bit sırası olarak anlatır (sözcük × 16 + bit), VK ise onaltılık son haneyi ayrı bir seçenek yapar [K]; yanlış yorum başka bir biti okutur. Bitler sözcükten çıkarılır.
- F alanı boyu: XGK F0–F2047, yeni CPU'larda (UN, HN, SN) F0–F4095; XGI/XGR %FW0–2047; XBM-S F0–F255; XBC-H F0–F1023; XEC-H %FW0–1023 [Ü].

### 2.4 Durum: 00B0 / 00B1 [Ü FE s.8-15..8-19; HL aynı yerleşimi çözer]
İstek gövdesi 6 bayt: `B0 00 00 00 00 00`. Yanıt gövdesi 36 bayt:

| Kayma | Uzunluk | Alan |
|---|---|---|
| 0 | 2 | `B1 00` |
| 2 | 4 | veri türü ve ayrılmış, değerlendirme |
| 6 | 2 | hata durumu, 0 = olağan |
| 8 | 2 | ayrılmış |
| 10 | 2 | veri boyu = `18 00` (24) |
| 12 | 4 | yuva bilgisi: bit 16–19 modülün yuvası, 20–23 tabanı; 0–15 uzak bağlantı |
| 16 | 2 | `_CPU_TYPE` |
| 18 | 2 | `_PADT_CNF`: XG5000 bağlı mı; bitleri XGT için belgelenmemiş |
| 20 | 4 | `_SYS_STATE` |
| 24 | 4 | `_CNF_ER` ağır hatalar |
| 28 | 4 | `_CNF_WAR` uyarılar |
| 32 | 2 | `_VER_NUM`: hXXYY → xx.yy |
| 34 | 2 | ayrılmış |

Veri boyu 24 değilse çözme, `Unsupported` de.

### 2.5 Hata kodları
FE s.10-12 tablosu [Ü]:

| Kod | Anlam | Sürücü |
|---|---|---|
| 0001 | 16'dan çok blok | `Io` (kendi hatamız) |
| 0002 | veri türü X, B, W, D, L dışında | `Io` |
| 0003 | alan desteklenmiyor | `Unsupported` |
| 0004 | alan sınırı aşıldı | `Unsupported` (o adres) |
| 0005, 0006 | 1400 bayt sınırı aşıldı | `Io` |
| 0075, 0076, 0077, 0078 | şirket kimliği, uzunluk, BCC, komut kodu yanlış | 0078 → `Unsupported`, öbürleri `Io` |

**Kaynaklar çelişiyor:**
- Hata durumu FE'nin biçim tablosunda `FFFF`, s.10-12'de "`FFFF` ya da `00FF`". Sıfır olmayan her değer hatadır.
- Hata kodu FE'nin NAK çiziminde (s.8-8, 8-10) 1 bayt; yanıt tablosunda (s.8-7) 2 bayt ve "alt bayt hata kodudur"; s.10-12'de 2 bayt. VK 2, HL 1 bayt okur. Kalan uzunluğa göre ikisini de kabul et.
- VK 76'yı hem uzunluk hem BCC, 77'yi komut sayar; HL'nin tablosu bütünüyle başkadır. FE'nin kendi örneği tabloda olmayan `21` kodunu basar.
- Sonuç: metne çevrilen kodun yanında **ham kod her zaman gösterilir**. EMTA'da XGT hata tablosu yoktur.

### 2.6 GLOFA ve MASTER-K [Ü GL bölüm 10]
Aynı portlar, aynı 20 bayt düzeni; şirket kimliği 10 bayt "LGIS-GLOFA" (`4C 47 49 53 2D 47 4C 4F 46 41`), bayt 12 = `00`. **Yalnız kullanıcı bu aileyi seçerse** kullanılır. EMTA'ya göre XGB modülü iki şirket kimliğine de yanıt verir [Ü EMTA s.5-6]: "LGIS-GLOFA"ya yanıt gelmesi cihazın GLOFA olduğunu göstermez.
- PLC Info bit 0–5: 0 GM1, 1 GM2, 2 GM3, 3 GM4, 4 GM5, 8 GM3 uzak, 9 GM4 uzak. Bit 13–15 Enet modülünün yuvası (XGT'de ayrılmıştır): kipi okurken maskele. Bit 8–12 **farklıdır**: `2` STOP, `4` RUN, `8` PAUSE, `10` DEBUG (onaltılık; belge taban yazmaz, dizi 2-4-8-10 böyle okundu).
- Durum yanıtı XGT'den iki yerde ayrılır: hata durumundan sonra ayrılmış alan **yoktur** (veri boyu gövdenin 8. baytında, veri 10. baytta başlar, gövde 30 bayt) ve veri boyu `14 00` (20 bayt) olur. Veri: 0 ayrılmış(4), 4 `_CPU_TYPE`(1), 5 `_VER_NUM`(1; `31` = V3.1), 6 `_SYS_STATE`(2), 8 `_PADT_CNF`(1), 9 `_DOMAIN_ST`(1), 10 `_CNF_ER`(2), 12 `_CNF_WAR`(2), 14 yuva(2), 16 ayrılmış(4).
- `_CPU_TYPE` (onaltılık): 00–04 GM1–GM5, 05 GM3 uzak, 06 GM4 uzak, 07 SRU, 10 GMR, 22 GK3, 23 GK4, 24 GK5, 25 GK3 uzak, 26 GK4 uzak (GK = MASTER-K; "uzak", belgedeki FSM ekinin yorumudur).
- `_SYS_STATE`: 0 yerel denetim, 1 STOP, 2 RUN, 3 PAUSE, 4 DEBUG, 9 STOP işlevi, 10/11 zorlanmış giriş/çıkış, 12 ESTOP, 14 izleniyor, 15 uzak kip. Sıra XGT'den farklıdır, aynı çözücü kullanılamaz. `_CNF_ER`: 0 CPU, 1 modül türü, 2 modül söküldü, 3 sigorta, 4 G/Ç, 5 özel/haberleşme modülü, 6 dış cihaz, 8 tarama bekçisi, 9 kod, 10 yığın, 11 program. `_CNF_WAR`: 0 saat, 1 yedek, 3 olağandışı kapanma, 4 görev, 5 pil.

## 3. Kimlik
| Alan | Kaynak | Not |
|---|---|---|
| `vendor` | sabit "LS ELECTRIC" | |
| Aile | kullanıcı seçimi; CPU Info (bayt 12) yalnız ipucu | XGK, XGI, XGR, XGB (XBC/XBM), XGB (XEC); `A0` XGB'den de gelebilir (bölüm 1) |
| `model` | `_CPU_TYPE` | `A001` XGK-CPUH, `A002` XGK-CPUS **[Ü]**. `A003` CPUA, `A004` CPUE, `A005` CPUU, `A006` CPUHN, `A007` CPUSN, `A008` CPUUN **yalnız [K HL]**: "olası" diye göster |
| `firmware` | `_VER_NUM` | `0350` → "3.50"; hanelerin onluk mu onaltılık mı olduğu yazılmamış |
| Yama | F178 `_OS_VER_PATCH` | yalnız XGK, OS ≥ V3.50; ham göster |
| `serial`, `name`, `hardware` | yok | boş kalır |

XGI, XGR ve XGB için `_CPU_TYPE` kodları bulunamadı (FE yalnız XGK'da bit 15'in 1, XGI'de 0 olduğunu yazar; `A005` = XGK-CPUU ile PLC Info'daki `05` = XGI-CPUU karıştırılmamalı): aile adı + ham kod gösterilir. XGB'de (XEC dahil) F44 `_CPU_TYPE`, F45 `_CPU_VER`, F46–47 `_OS_VER`, F48–49 `_OS_DATE` okunur [Ü XBCH, XBCSU, XEC, XECSU]; **biçimleri hiçbir kılavuzda yok**, `extra` içinde ham onaltılık olarak dur.
CISA uyarısı ICSA-22-228-02 düzeltilen sürümleri verir (XGK V3.50, XGI V3.20, XGR V1.80, XBMS V3.00, XBCH V1.90, XECH V1.30); sürüm biçimi doğrulanmadan otomatik karşılaştırma yapma.

## 4. Sağlık
**Yol.** XGK, XGI, XGR: önce 00B0. XGB: 00B0 gönderilmez; `%FB0`'dan 12 bayt okunur (F0–F5: `_SYS_STATE`, `_CNF_ER`, `_CNF_WAR`). XEC'te adresler aynıdır: `%FD0` `_SYS_STATE`, `%FD1` `_CNF_ER`, `%FD2` `_CNF_WAR`, `%FW44` `_CPU_TYPE`, `%FW50`–`%FW52` tarama, `%FD70`–`%FD73` (F140–F147) sayaçlar [Ü XEC Ek 1, XECSU Ek 1]. XGI ve XGR'de F okuması **yalnız doğrulama tutarsa** kullanılır: `%FW0`–`%FW1` ile durum yanıtındaki `_SYS_STATE`'in kip bitleri, `%FW44` ile `_CPU_TYPE` eşit olmalı [B tasarım].

### 4.1 `_SYS_STATE` (F0–F1) [Ü FE s.8-16; XGK App.1; XGB alt kümesi XBCH, XBCSU]
| Bit | tr | en |
|---|---|---|
| 0, 1, 2, 3 | RUN, STOP, ERROR, DEBUG | RUN, STOP, ERROR, DEBUG |
| 4 / 6 | Yerel denetim / Uzak kip | Local control / Remote mode |
| 5 | Modbus kipi (yalnız XGK, XGI, XGR) | Modbus mode |
| 8 | Çalışırken değişiklik indiriliyor | Online edit downloading |
| 9 | Çalışırken değişiklik işleniyor | Online edit processing |
| 10 | Çalışırken değişiklik tamamlandı | Online edit done |
| 11 | **çelişkili**: FE ve XGK `_RUN_EDIT_END` "olağan bitti", XGI, XEC ve XECSU `_RUN_EDIT_NG` "olağandışı bitti" | gösterme |
| 12–15 | Kip değişti: anahtar, yerel XG5000, uzak XG5000, haberleşme | Mode changed by key, local, remote, comm |
| 16, 17 | Zorlanmış giriş, zorlanmış çıkış (Warning) | Forced input, forced output |
| 18, 19 | G/Ç atlama, hata maskesi (Warning) | I/O skip, error mask |
| 20 | Dışarıdan izleniyor | Being monitored |
| 21, 22 | STOP işleviyle durdu, ESTOP ile durdu (Fault) | Stopped by STOP function, by ESTOP |
| 23, 24, 28–31 | derleme, başlatma görevi, seçili program ve derleme kodu | gösterme; tanı değildir |

`RunMode`: ERROR → `Stop` + Fault tanısı; RUN → `Run`; STOP → `Stop`; DEBUG → `Program`; hiçbiri → `Unknown` [eşleme B]. Aynı yanıtın başlığındaki kip (PLC Info) boş değilse ve bununla çelişiyorsa sonuç yine `Unknown`'dır: yanlış bir RUN, bilinmeyenden daha kötüdür [B tasarım].

### 4.2 `_CNF_ER` (F2–F3), hepsi Fault [Ü]
| Bit | tr | en |
|---|---|---|
| 0 | CPU arızası | CPU error |
| 1 | Modül türü uyuşmuyor | Module type mismatch |
| 2 | Modül söküldü | Module detached |
| 3 | Sigorta attı | Fuse blown |
| 4 | G/Ç modülü okuma/yazma hatası | I/O module read/write error |
| 5 | Özel ya da haberleşme modülü arabirim hatası | Special/comm module interface error |
| 6 | Dış cihazda ağır hata | External device heavy fault |
| 8, 9, 10, 11 | Temel, G/Ç, özel modül, haberleşme parametre hatası | Basic, I/O, special, comm parameter error |
| 12 | Program hatası | Program error |
| 13 | Program kodu hatası | Program code error |
| 14 | Sistem bekçisi aştı | System watchdog |
| 15 | Taban güç hatası | Base power error |
| 16 | Tarama bekçisi aştı | Scan watchdog |

Yalnız yeni XGK kılavuzunda: 7 yürütme alanı aşıldı, 17 taban bilgisi, 18 zamanlayıcı dizini, 19 derleme, 20 işlem hatası. XGB listesinde 0, 3, 7 ve 15 yoktur. Listede olmayan bit gelirse "bilinmeyen bit n" yaz.

### 4.3 `_CNF_WAR` (F4–F5), hepsi Warning [Ü]
0 saat verisi hatalı (RTC data error) · 1 veri yedeği hatalı (Data backup error) · 2 sıcak başlatma olanaksız (Hot restart impossible) · 3 olağandışı kapanma (Abnormal shutdown) · 4 görev çakışması (Task collision) · 5 pil zayıf (Battery low) · 6 dış cihazda hafif hata (External light fault) · 7 günlük belleği dolu (Log memory full, Info) · 8–19 yüksek hızlı bağlantı 1–12 (High-speed link) · 20–27 P2P 1–8 · 28 sabit çevrim (Fixed cycle) · 31 EtherNet/IP etiket bilgisi hatası (EtherNet/IP tag info error; yalnız yeni XGK kılavuzunda).
XBC ve XBM listesinde 1, 3, 6, 8, 9, 20–22, 28 vardır (E tipinde 8, 9, 21, 22 kullanılmaz) [Ü XBCH, XBCSU]. **Pil biti bu listede yoktur**; 0 gelmesi "pil sağlam" demek değildir. XEC listesinde ayrıca 0, 2, 4 ve **5 (pil)** vardır, 7 yoktur [Ü XEC, XECSU].

### 4.4 Ölçümler, F alanı [Ü XGK App.1; XBCH; XBCSU]
| Adres | İçerik | Aile |
|---|---|---|
| F50, F51, F52 | en uzun, en kısa, anlık tarama; birim 0,1 ms | XGK, XGB (XEC dahil) |
| F53–F56 | saat, BCD: ay/yıl, saat/gün, saniye/dakika, yüzyıl/gün adı (yüksek bayt / düşük bayt); gün adı 0 = pazar | XGK, XBC-S, XBC-E (son ikisi saat seçeneği ister). **XBC-H'de sıra belirsiz**, aşağıya bak |
| F90, F91, F92, F93, F94 | ilk hatalı yuva: tür, sökülme, sigorta, G/Ç, arabirim | XGK, XGB; F92 (sigorta) yalnız XGK |
| F140–141 | güç kesilme sayısı | XGK, XBC-H, XBC-S; **XBC E tipinde yok**. XECSU aynı listeyi S ve E tipleri için ayrım yapmadan verir |
| F142–143, F144–145 | hata sayısı, kip değişim sayısı | aynı; E tipinde yok |
| F146–147 | sistem geçmişi sayısı | hepsi |

Saat örnekleri kılavuzlar arasında **tutarsız**. XGK (`0599` = 05. ay, yıl 99; `1512` = saat 15, ayın 12'si; `4142` = 41 sn, 42 dk) ve XBCSU (`0710` = 07. ay, yıl 10; `1729` = saat 17, ayın 29'u) yüksek baytta ay, saat, saniye verir. XBCH s.6-26 aynı yazmaçları tersine okur (`0709` = yıl 07, 9. ay; `1214` = ayın 12'si, saat 14; `2040` = 20 dk, 40 sn), oysa kendi bayrak listesi yine "ay/yıl, saat/gün" der. XBC-H saati gerçek cihazda görülmeden gösterilmez.

## 5. Değişiklik izi
Okunan hiçbir kılavuzda program sağlaması, CRC ya da indirme tarihi veren bir bayrak yoktur. `Exact` **yok**.
- `Hint`: F146–147 `_SYS_HIS_CNT`. Sistem geçmişi XG5000 işlemlerini ve anahtar değişimlerini yazar [Ü XGK 6.6.4]. Program değişmeden de artar; XG5000'den silinince başa döner. Azalma da "değişti" sayılır.
- Yardımcı `parts`: F144–145 kip değişimi (XG5000 ile indirme çoğu kez STOP gerektirir [B]).
- Bit 8–10 (çalışırken değişiklik) yalnız anlık olay olarak kaydedilir, ize katılmaz.
- XGI, XGR: F okuması doğrulanmadıysa `Unsupported`.

## 6. Program okuma
**Yok.** FE, EMTA ve GL adanmış protokolde program okuyan bir komut belgelemez. GL aynı hizmetin program indirip yükleyebildiğini söyler, ama komutlarını vermez [Ü]. XG5000 ayrı ve belgesiz bir hizmet kullanır (XGB'de TCP 2002 [Ü EMTA]). Sonuç: `Unsupported`; yakalama yalnız durum yanıtı ve F dökümünü verir, `missing` = program, parametreler, veri bellekleri, `restorable` = false.

## 7. Korumalı cihaz
- XG5000'de proje, program ve **PLC parolası** vardır; sonuncusu XG5000 ile bağlanmak için istenir [Ü yardım LP310]. "Program Upload Prohibit" seçeneği PLC'den açmayı ve okumayı engeller, XG5000 bunu bir iletiyle bildirir [Ü XBCSU 6.12].
- Bunların 0054 ya da 00B0 yanıtını etkilediğini, bir hata kodu ya da bayrakla göründüğünü söyleyen **belge yoktur**. Sürücü "koruma yok" dememeli, "bilinmiyor" demelidir.
- Host table reddi: bağlantı kurulamaz ya da kapanır. Bu `Io` hatasıdır; ipucu metni host table'ı anmalıdır.

## 8. Örnek çerçeveler
`>` istek, `<` yanıt. Başlık 20 bayt, `|` sonrası gövde. Hepsinde BCC ve Length hesapla denetlendi.

**1. %MW0 tek tek okuma** [Ü EMTA s.5-7]
```
> 4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 00 00 0E 00 00 3C | 54 00 02 00 00 00 01 00 04 00 25 4D 57 30
< 4C 53 49 53 2D 58 47 54 00 00 11 01 A0 11 00 00 0E 00 03 2F | 55 00 02 00 08 01 00 00 01 00 02 00 00 00
```
**2. %MB0'dan 2 bayt, sürekli okuma** [Ü EMTA s.5-8; yanıtın Length alanı belgede bozuk basılı, BCC'den `0E 00` bulundu]
```
> 4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 00 01 10 00 00 3F | 54 00 14 00 00 00 01 00 04 00 25 4D 42 30 02 00
< 4C 53 49 53 2D 58 47 54 00 00 02 08 A0 11 00 01 0E 00 01 26 | 55 00 14 00 00 00 00 00 01 00 02 00 00 00
```
**3. Durum** (elle kuruldu; XGK-CPUH, RUN, pil uyarısı, V3.50)
```
> 4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 01 00 06 00 00 35 | B0 00 00 00 00 00
< 4C 53 49 53 2D 58 47 54 00 00 01 01 A0 11 01 00 24 00 00 33 | B1 00 00 00 00 00 00 00 00 00 18 00 00 00 00 00 01 A0 00 00 01 00 00 00 00 00 00 00 20 00 00 00 50 03 00 00
```
**4. Durum yanıtı, hata** (elle kuruldu; STOP + ERROR, modül türü uyuşmuyor)
```
< 4C 53 49 53 2D 58 47 54 00 00 81 06 A0 11 01 00 24 00 00 B8 | B1 00 00 00 00 00 00 00 00 00 18 00 00 00 00 00 01 A0 00 00 06 00 00 00 02 00 00 00 00 00 00 00 50 03 00 00
```
**5. XGB, F0–F5** (elle kuruldu; RUN, hata yok)
```
> 4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 02 00 10 00 00 40 | 54 00 14 00 00 00 01 00 04 00 25 46 42 30 0C 00
< 4C 53 49 53 2D 58 47 54 00 00 00 01 B0 11 02 00 18 00 00 37 | 55 00 14 00 00 00 00 00 01 00 0C 00 01 00 00 00 00 00 00 00 00 00 00 00
```
**6. F44–F56 (26 bayt) ve F140–F147 (16 bayt) istekleri** (elle kuruldu)
```
> 4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 03 00 11 00 00 42 | 54 00 14 00 00 00 01 00 05 00 25 46 42 38 38 1A 00
> 4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 04 00 12 00 00 44 | 54 00 14 00 00 00 01 00 06 00 25 46 42 32 38 30 10 00
```
**7. Hata yanıtı, kod 0004; 1 baytlık ve 2 baytlık biçim** (elle kuruldu, benzetici ikisini de üretmeli)
```
< 4C 53 49 53 2D 58 47 54 00 00 00 01 B0 11 04 00 09 00 00 2A | 55 00 14 00 00 00 FF FF 04
< 4C 53 49 53 2D 58 47 54 00 00 00 01 B0 11 04 00 0A 00 00 2B | 55 00 14 00 00 00 FF FF 04 00
```
**8. GLOFA durum** (elle kuruldu; GM4, V3.1, RUN)
```
> 4C 47 49 53 2D 47 4C 4F 46 41 00 00 00 33 01 00 06 00 00 FF | B0 00 00 00 00 00
< 4C 47 49 53 2D 47 4C 4F 46 41 03 04 00 11 01 00 1E 00 00 FC | B1 00 00 00 00 00 00 00 14 00 00 00 00 00 03 31 04 00 00 00 00 00 00 00 00 00 00 00 00 00
```

## 9. İzinli komutlar
Denetim komut **ve** parametre üzerinde yapılır; liste dışındaki her şey `Blocked`.

| Komut | İzinli parametre | Aile | Yan etki |
|---|---|---|---|
| `00B0` | gövde tam `B0 00 00 00 00 00` | kullanıcının seçtiği XGK, XGI, XGR, GLOFA; CPU Info'ya bakıp gönderme | yok |
| `0054` | veri türü yalnız `14`, tek blok, ad yalnız `%FB` + sayı; F0–F199 içinde (bayt 0–399), en çok 256 bayt, XGB'de 128 | hepsi | yok |
| `0054` | aynı biçim, ad `%PB` + sayı; çift bayttan başlar, çift sayıda bayt, en çok 256 (XGB 128); XGK P0–P4095, XGB P0–P1023 | XGK, XGB (XBC/XBM); yalnız giriş/çıkış okuması | yok |
| `0054` | aynı biçim, ad `%IB` ya da `%QB` + `taban.yuva.0`, tam 8 bayt; taban 0–127 (XEC 0–15), yuva 0–15 | XGI, XGR, XEC; yalnız giriş/çıkış okuması | yok |

İki komut da oturum, tutamaç ya da kilit açmaz [Ü FE: protokolde böyle bir adım yok]. Tüketilen tek kaynak bir TCP kanalıdır; varsayılan ayarda toplam 3, EMTA'da 4 kanal vardır ve HMI'lar aynı havuzu kullanır. **Cihaz başına bir bağlantı**, her yoklamadan sonra kapat; bağlantı reddedilirse sık yineleme yapma.

**Asla gönderilmeyecekler**
| Kod | İşi |
|---|---|
| `0058` | değişken **yazma** (yanıtı 0059) [Ü]; `0054` ile iki bit farklıdır, gönderilecek kod sabit değerle karşılaştırılmalı |
| öbür bütün kodlar | GL s.10-3, RUN/STOP/PAUSE ile program indirme ve yüklemenin **aynı 2004/2005 hizmetinden** yapılabildiğini söyler ama kodları vermez; hata listesindeki 121 bunu "Domain/PI" hizmeti diye doğrular [Ü GL s.A-6]. Bilinmeyen tek bir kod makineyi durdurabilir ya da programı silebilir; kod taraması ve benzeri deneme **hiçbir koşulda** yapılmaz |

- F200 ve üstü okunmaz. Okumak zararsızdır; sınır, yanlış yazmaya karşı ikinci duvardır, çünkü bu bölge yazılınca makineyi etkiler [Ü XGK Ek 1; XBCH 6.7 ve Ek 1; XBCSU Ek 1; FE s.5-29, 5-30]:
  - XGK F1024 bit 0 saat yazma, bit 1 tarama değerlerini sıfırlama, **bit 2 `_CHK_ANC_ERR`: CPU'yu hataya geçirir ve bütün çıkışları kapatır**, bit 3 dış uyarı; F1026–F1027 dış hata kodları; **F1030–F1031 yüksek hızlı bağlantıları açıp kapatır**; F1034–F1037 saat.
  - XGB F200 bit 0–3 aynı işler (bit 2 çıkışları kapatır); F202, F203, F210–F213.
  - XGI `%FX16480`–`%FX16535`, XGR `%FX31520`–`%FX31575`: yüksek hızlı bağlantı ve P2P'yi açma/kapama isteği.
- P, I ve Q yalnız giriş/çıkış okuması için okunur (bölüm 11). M, K, D gibi veri alanları okunmaz; gerekmez.
- Portlar 2002 (XG5000) ve 2006 (yüksek hızlı bağlantı) hiç açılmaz.

## 10. Emin olunmayanlar
1. `%FW` bayrak adreslerinin XGI ve XGR'de XGK ile aynı olduğu (XEC için belgelidir, bölüm 4; XEC-U'nun ayrı kılavuzu okunamadı). XGI kılavuzu bayrakları **adressiz** listeler. FE s.5-29 bunun **her bayrak için doğru olmadığını** gösterir: bağlantı durumu XGK'da F960, XGI'de `%FX15840` (F990), XGR'de `%FX19040` (F1190). F0–F199 için karşı kanıt yok, doğrulayan da yok. Karşılaştırma tutmadan kullanma.
2. `_CPU_TYPE` A003–A008 kodları: tek, sınanmamış bir kod kaynağı. XGI, XGR, XGB kodları hiç yok.
3. `_CPU_TYPE` bit 15: FE aynı satırda hem "XGK/XGI" hem "ana/yedek" der. Yedeklik için PLC Info bit 6 kullanılır.
4. 00B0'ın XGB'de yanıt verip vermediği. EMTA yalnız 54 ve 58'i anlatır. XGB'nin gerçekte `B0`/`B4` mü `A0` mı döndürdüğü de belirsizdir (bölüm 1'deki uyarı).
5. Hata kodunun genişliği ve 75–78'in anlamı (bölüm 2.5).
6. `_VER_NUM`, `_OS_VER`, `_CPU_VER`, `_OS_DATE` biçimleri. Örneklerdeki "V3.50" kurgudur.
7. `_RUN_EDIT_END` (bit 11) anlamı.
8. İstekte CPU Info ve BCC'nin cihazca denetlenip denetlenmediği.
9. PLC Info'da `01`, `02`, `05` dışındaki CPU türleri; EMTA örneğindeki `11`.
10. PLC parolasının 0054 ve 00B0 yanıtlarını etkilemediği varsayımı.
11. `_PADT_CNF` bitleri. GLOFA'da bit 0 yerel, bit 1 uzak bağlantıdır; XGT'de yazılmamış.
12. UDP 2005'in davranışı: okunan kodların ikisi de TCP üzerinden incelendi.
13. XEC-U'nun 16 kanalı yalnız arama özetidir; bu denetimde yeniden aranmadı.
14. XBC-H'nin saat yazmaçlarında bayt sırası (bölüm 4.4).
15. EMTA'nın Length üst sınırı (256 mı 512 mi).
16. `RunMode` eşlemesi, zaman aşımları, 256 bayt sınırı ve F doğrulama yöntemi kendi önerimdir.
17. GLOFA bölümü tek ve eski bir kılavuza dayanır; sürücünün ilk sürümünde kapalı kalmalıdır.
18. `%IB0.0.0` biçimindeki adın sürekli okumada kabul edildiği (bölüm 11). Bu protokol için bu adla bir örnek bulunamadı.

## 11. Giriş ve çıkışlar
Kılavuzlar 2026-12-29 tarihinde PDF metninden okundu; gerçek cihazda denenmedi.

**Adresler**
| Aile | Yazım | Sayma | Sınır |
|---|---|---|---|
| XGK | `P0000F` | dört hane **onluk** sözcük + bir hane **onaltılık** bit; `P0009F`'den sonra `P00100` gelir | P0–P2047, yeni CPU'larda (UN, HN, SN) P0–P4095 [Ü XGK 2.3, 6.11] |
| XGB: XBC, XBM | `P000F` | üç hane onluk sözcük + onaltılık bit | P0–P1023 [Ü XBCH 6.8; XBCSU 6.8]; XBM-S'te daha kısa |
| XGI, XGR | `%IX0.8.0`, `%QX0.8.0` | taban.yuva.nokta, hepsi **onluk** | taban 0–127, yuva 0–15, nokta 0–63 [Ü XGI 2.3, 6.11; FE Ek A] |
| XGB: XEC | `%IX0.0.0`, `%QX0.0.0` | aynı; yuva 0 ana birimdir | taban 0–15 [Ü XEC 6.8] |

- Her yuvaya, takılı modül ne olursa olsun, 64 nokta ayrılır (XGK'da sabit atamada; değişken atama da seçilebilir) [Ü]. XGK'da ikinci taban `P00640` ile başlar.
- XGK ve XGB'de giriş ile çıkış **aynı P alanındadır**; hangisi olduğunu takılı modül belirler, protokol söylemez. XBC-H ana biriminde girişler P0000–P001F, çıkışlar P0020–P003F; XBC-S/SU'da girişler P0000–P003F, çıkışlar P0040–P007F [Ü]. Model bilinmediği için sürücü P noktalarında yön belirtmez.
- `%PX16` gibi yazım kabul edilmez: orada sayı onluk toplam bit sırasıdır, `P0016` ile karışır (bölüm 2.3).

**Telde.** Bit okunmaz; bütün sözcükler okunur, bitler sürücüde ayrılır.
- P: `%PB` + sözcük × 2. P, sürekli okumayı destekleyen alanlar arasında sayılır [Ü FE s.8-9].
- I ve Q: her yuva için tek istek, `%IB<taban>.<yuva>.0`, 8 bayt. **Bu ad çıkarımdır [B]**; dayanakları şunlardır:
  - FE'nin sürekli okuma için verdiği alan listesinde (s.8-9) I ve Q **yoktur**; liste yalnız XGK alanlarını sayar. `%IB` ve `%QB` aynı kılavuzda yalnız sürekli *yazma* yanıtında geçer (s.8-14) [Ü].
  - Bu protokol için I ve Q'yu aygıt türü olarak sayan bir belge vardır, ama örneği yoktur [Ü EMTA s.5-5].
  - Aynı kılavuzun hata tablosu hizmet verilen alanları "XGI : I, Q, M.." diye sayar [Ü FE s.10-12]. Alanın okunabildiği böylece belgelidir; adın yazımı değil.
  - Seri protokolün kılavuzu sürekli okumada I ve Q için bayt türünü sayar [Ü CX s.7-10].
  - Noktalı adres `%IW0.0.0` olarak basılıdır [Ü CX s.7-4; XEC 6.8; FE Ek A]; nokta, sürekli okuma adında izinli karakterdir [Ü FE s.8-9].
  - Yuvanın ilk baytı seçildi, çünkü son sayının nasıl sayıldığı bu baytı değiştirmez. PLC adı tanımazsa hata kodu döner; sürücü başka bir yazım denemez.
- Yanıtın CPU Info baytı seçilen aileye uymuyorsa değerler gösterilmez, `Unsupported` döner.

**Ne görülür.** Okunan, CPU'nun giriş/çıkış görüntüsüdür; tarama sonunda yenilenir.
- **Zorlama.** Zorlanmış giriş görüntüyü değiştirir. Zorlanmış çıkış **değiştirmez**: değer yalnız modüle gider, görüntüde programın sonucu kalır [Ü XGK 6.4.2; XGI 6.4.2; XBCH 6.5.2]. Klemensteki durum bu yüzden farklı olabilir.
- Protokol yalnız "zorlama açık" der (`_SYS_STATE` bit 16, 17), hangi nokta olduğunu söylemez. Sürücü `forced` alanını boş bırakır.

## Kaynaklar
- **FE** XGT FEnet I/F Module User's Manual V2.21, 2017.09: https://www.ls-electric.com/upload/customer/download/dbc9c02d-a85b-4708-8fd7-400d81f040c7/User%20Manual_XGT%20FEnet_V2.21.pdf (bölüm 5, 8, 10; Ek A)
- **EMTA** XGB FEnet I/F Module XBL-EMTA, 2026.03: https://cdn.automationdirect.com/static/manuals/lselectric/xblemtausermanual.pdf (bölüm 2, 5)
- **XGK** XGK CPU Module V2.4, 2024.6: https://hungvietautomation.com/images/img/files/LS/4.%20PLC/xgt-series-manual.pdf (6.6, 14.5, Ek 1)
- **XGI** XGI CPU Module V1.8, 2014.07: https://baoanjsc.com.vn/TaiLieu/main-extension-base-ls-XGB-series-MANUAL-6539.pdf (Ek 1, 3)
- **XBCH** XGB Main unit XBM-S, XBC-H V2.2, 2023.06: https://baa.vn/document/xbc-and-xec-h-series-ls-plc-loai-hieu-suat-cao-6756-manual.pdf (Ek 1)
- **XBCSU** XBC Standard/Economic V2.0, 2022.09: https://dalroad.com/wp-content/uploads/2015/05/XBC-DR20SU_T24_Manual_V2.0_202209_EN.pdf (6.12–6.14, Ek 1)
- **GL** Ethernet I/F Module GLOFA-GM, LG Industrial Systems: https://sol.ls-electric.com/uploads/document/17004629990000/GM_MK_Enet_080325_.pdf (bölüm 10, Ek A3)
- **XEC** XGB Main unit XEC V2.0, 2022.09: https://www.dalroad.com/wp-content/uploads/2015/05/XEC-DN32H_T9_Manual_V2.0_202209_EN.pdf (H tipleri; 6.8, Ek 1.1)
- **XECSU** XGB Main unit XEC Standard/Economic V1.7, 2022.09: https://dalroad.com/product/ls-xbc-xec-plc/xec-dr20su_t24_manual_v1-7_202209_en (SU ve E tipleri; Ek 1)
- **CX** XGB Cnet modülü XBL-C21A/C41A: https://cdn.automationdirect.com/static/manuals/lselectric/xblcx1ausermanual.pdf (s.7-4, 7-10; seri protokol, değişken adları aynı)
- Yardım sayfaları: https://cdn.automationdirect.com/static/helpfiles/ls_plc/content/C_ProcedureTopics/LP310.htm (parola) ve …/LP311.htm (host table)
- CISA ICSA-22-228-02: https://cisa.gov/ics/advisories/icsa-22-228-02
- **VK** https://github.com/Vagabond-K/VagabondK.Protocols (LGPL-2.1) · **HL** https://github.com/hl5nrh-web/ls-xgt-plc-tools (MIT). Yalnız davranışları okundu, kod alınmadı.
