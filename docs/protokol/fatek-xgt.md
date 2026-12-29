# FATEK (FB, FBs, B1 ASCII protokolü ve M serisi ikili protokolü, port 500)

Denetim: 2026-12-29, ikinci okuma. ASCII çerçeve, komutlar, sınırlar, hata kodları ve 53 yerleşimi EK1 ve FACON ile; R/M numaraları ve bitleri R/M ile, R4049 kodları ayrıca DON ile; port, kip ve bağlantı sayısı ETH, CBEH, CBES ile; ikili çerçeve ve komutlar M-BIN ile; M yazmaçları M-REG sayfasının ham metniyle karşılaştırıldı; bütün LRC ve CRC değerleri yeniden hesaplandı. Gerçek cihaz kullanılmadı. B1 sürücü listesi, FBs-W2C ve parola istemi sayfası yeniden açılmadı.

Sürücü incelemesi: 2026-12-29. EK1, M-BIN, R/M, DON3, ETH ve M-REG yeniden açıldı ve kodla karşılaştırıldı. Eklenenler: acil durdurmada kip (4.1), sistem sağlaması bitleri (4.3), B1'in sürüm hanesi (3.1), yinelenen yanıt (2.1).

Hedef: FATEK PLC'leri yalnız okuyan sürücü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir. Sürücü (`fatek`) ve benzeticisi 2026-12-29'da yazıldı; benzeticiye karşı sınanan kimlik, sağlık ve G/Ç okuma `simulated` sayılır.

Bu dosyanın adında "xgt" geçse de içerik yalnız FATEK'tir. LS ELECTRIC XGT notu ayrıdır: `ls-xgt.md`.

İşaretler: **[Ü]** üretici belgesi okundu · **[Ü-ö]** üreticinin web sayfası bir özetleme aracıyla okundu, özgün tablo görülmedi · **[K]** çalışan bir uygulamanın kaynak kodu okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim ya da çıkarımım.
Kısaltmalar (künyeler sonda): **EK1** FBs iletişim protokolü, **FACON** eski FB/FBE/FBN protokolü, **R/M** FBs özel röle ve yazmaç listesi, **DON** FBs donanım, **ETH** CM25E/CM55E/CBE Ethernet kılavuzu, **CBEH** Ethernet modülü kılavuzu, **M-BIN** M serisi ikili protokolü, **M-REG** M serisi yazmaç sayfaları, **JF** = jfatek (Java, Apache-2.0).
EK1 s.6, 17, 18 ve FACON s.17 sayfa görüntüsü olarak da görüldü; öbür tablolar PDF metninden çıkarıldı.

## 1. Kapsam
| Aile | Protokol | Bu projeye yarayan kısım |
|---|---|---|
| FBs (MA, MC, MN), OS V4.x | FATEK ASCII [Ü EK1] | Kimlik ve sağlık |
| B1, B1z | Bir HMI kılavuzu FB, FBs, B1, B1z için aynı sürücüyü listeler [T]; FATEK'in B1 protokol belgesi okunmadı | FBs gibi **denenir**, ailesi "FBs/B1" gösterilir |
| FB, FBE, FBN, OS V3.x | FATEK ASCII [Ü FACON] | Kimlik ve sağlık; özel yazmaç numaraları FBs ile aynı mı **bilinmiyor** |
| M serisi (MA, MQ, ME, MS, MU) | FATEK **ikili** protokolü [Ü M-BIN] | Sağlık; kimlik kısmi |

**Taşıma, FB/FBs/B1.** PLC'de yerleşik Ethernet yoktur; CBE, CBEH, CBES, CM25E ya da CM55E modülü seri FATEK iletisini TCP ya da UDP yükü olarak **olduğu gibi** taşır, ek başlık koymaz [Ü ETH s.12-21; K JF].
- FATEK sunucusu varsayılan port **500**, TCP ve UDP. Değiştirilebilir. CBEH'de hizmet başına iki port vardır: biri sabit varsayılan, öbürü değiştirilebilir [Ü CBEH s.19]. CBE/CM25E/CM55E'de ikinci port yalnız **UDP** kipi için anlatılır [Ü ETH s.20]: port değiştirilmişse TCP'de 500'ün açık kaldığı varsayılamaz.
- Modbus TCP 502 ayrı hizmettir, bu notun dışındadır.
- Eşzamanlı TCP bağlantısı: CBE/CM25E/CM55E **8** [Ü ETH s.3], CBES 8 [Ü CBES veri sayfası], CBEH için sayı bulunamadı, FBs-W2C için 4 [T].
- Modül iletileri sıraya alır ve PLC'ye birer birer verir; PLC'yi varsayılan 300 ms bekler [Ü ETH].
- Bir modülün arkasında RS485 ile birden çok PLC olabilir; ayrım istasyon numarasıyladır [Ü ETH].

**Taşıma, M serisi.** Yerleşik Ethernet, 16 bağlantı [Ü M donanım; tablo bunu Modbus/kullanıcı tanımlı hizmetin yanında yazar, FATEK sunucusunun payı belirtilmez]. İkili protokol USB (Type C), COM1, COM2 ve TCP/IP üzerinden çalışır [Ü M-BIN sayfası]. Programlama yazılımı TCP ya da UDP seçtirir [Ü]. **Varsayılan TCP portu hiçbir belgede bulunamadı**; 500 varsayılamaz. Kullanıcı portu elle girer.

**Cihazda açılması gerekenler.** FBs: modül "server" kipinde olmalı; "standard client" kipinde dış erişim kapalıdır [Ü ETH]. "Virtual server" kipinde yalnız istasyon 255 yanıtlar; bu PLC değil, modülün kendi R0–R1999 alanıdır [Ü ETH s.10], kimlik ve sağlık için kullanılmaz. Yetkili IP listesi (10 grup) açıksa sunucunun IP'si eklenmelidir [Ü ETH, CBEH]. İstasyon numarası bilinmelidir (fabrika 1) [Ü EK1]. M: **kullanıcı tanımlı** FATEK ikili sunucu portu R35481'de durur [Ü M-REG]; tanımlanmamışken geçerli olan port yazmaz. Sürücü bunları değiştiremez, kullanıcıya söyler.

**Seri hat.** Varsayılan 9600, 7 veri biti, çift eşlik, 1 dur biti [Ü FBs bölüm 12]. Port 0 yalnız FATEK konuşur; port 1–4 Modbus'a çevrilmiş olabilir [Ü]. İlk sürüm yalnız Ethernet.

**Aile seçimi.** Sürücü aileyi kullanıcıdan alır, `series` seçeneği: `fbs`, `b1` (ikisi de ASCII) ya da `m` (ikili). Boşsa ASCII konuşur ve ailesi "FBs/B1" gösterilir; FBs model adı yalnız `fbs` seçilince verilir. Yanlış protokolü sırayla deneyerek bulmak yalnız tek bir 40 isteğiyle yapılabilir; cihazın yabancı çerçeveye tepkisi belgede yoktur [B].

## 2. Çerçeve
### 2.1 FB, FBs, B1: ASCII [Ü EK1 s.1-1..1-3]
| Sıra | Uzunluk (bayt) | İstek | Yanıt |
|---|---|---|---|
| 1 | 1 | STX = `02` | `02` |
| 2 | 2 | İstasyon, iki onaltılık karakter `01`–`FE`. `00` yayındır, **yasak** | aynen döner |
| 3 | 2 | Komut, iki karakter | aynen döner |
| 4 | 0–500 | Veri, ASCII | **1 karakter hata kodu**, ardından yalnız hata `0` ise veri |
| 5 | 2 | LRC, iki onaltılık karakter | LRC |
| 6 | 1 | ETX = `03` | `03` |

- **LRC** = STX dahil, LRC'den önceki bütün baytların toplamının alt 8 biti. EK1'deki yedi komutun (40, 41, 44, 46, 48, 4E, 53) örnekleriyle elle doğrulandı.
- Onaltılık harfler büyüktür. Yazmaç değeri 4 karakter, yüksek hane önce; 32 bitlik değer 8 karakter.
- Uzunluk alanı yoktur: TCP akışında `02`'den `03`'e kadar oku. En uzun yanıt yaklaşık 509 bayttır.
- **Yanıt eşleme:** sıra numarası yoktur. LRC, istasyon ve komut tutmalı; aynı anda tek istek. Zaman aşımından sonra bağlantıyı kapat, yoksa geç gelen yanıt sonraki isteğe karışır [B]. JF aynı denetimleri yapar: STX, ETX, en az 8 bayt, LRC, istasyon, komut [K].
- **Yanıt adresi tekrarlamaz:** aynı adette iki 44 isteğinin (ör. önce X, sonra Y) yanıtları birbirinden ayırt edilemez. İstekten önce bağlantıda bekleyen bayt varsa sürücü hata verir ve bağlantıyı kapatır. İstek gittikten sonra gelen yinelenmiş bir yanıt yine de fark edilemez; protokolde bunu gösteren bir alan yoktur.
- **İstisna:** 4E yanıtı isteğin aynısıdır, hata karakteri yoktur [Ü].
- Zaman aşımı: modülün 300 ms beklemesinden uzun olmalı; öneri 3 sn, en çok 2 yineleme [B]. JF 5 sn kullanır [K].

### 2.2 Hata kodları, ASCII [Ü EK1; `3` yalnız FACON]
| Kod | Anlamı | Sürücü |
|---|---|---|
| `0` | hata yok | devam |
| `2` | geçersiz değer | `Io` |
| `3` | yazılamaz (ROM paketi) | hiç görülmemeli |
| `4` | biçim hatalı ya da komut yürütülemiyor | `Unsupported` |
| `5`, `6`, `7` | RUN olamaz: program sağlaması / program kimliği PLC kimliğiyle uyuşmuyor / söz dizimi | yalnız 41'e yanıttır, okumada beklenmez |
| `9` | RUN olamaz: desteklenmeyen işlev | `Unsupported` |
| `A` | geçersiz adres | `Unsupported` (o adres için) |

### 2.3 Okuma komutları, ASCII [Ü EK1]
| Komut | İstek verisi | Yanıt verisi | Sınır |
|---|---|---|---|
| 40 | yok | STATUS1, 2, 3 (2'şer karakter) | — |
| 53 | yok | STATUS1…64 (128 karakter) | — |
| 44 | N (2 karakter), ilk adres (5) | nokta başına 1 karakter `0`/`1` | 1–256; N=`00` → 256 |
| 46 | N (2 karakter), ilk adres (6 ya da 7) | yazmaç başına 4 (ya da 8) karakter | 1–64 sözcük; 32 bitte 1–32 |
| 48 | N (2 karakter), N adres art arda | isteğin sırasıyla değerler | toplam 64 sözcük |
| 4E | 0–256 karakter | aynısı | — |

Adres biçimi: ayrık 5 karakter (`M1912`), 16 bit yazmaç 6 karakter (`R04049`, `D00000`), 32 bit 7 karakter (`DR00012`). `WM` gibi ayrıktan sözcüğe adresler 8'in katı olmalı.

### 2.4 M serisi: ikili [Ü M-BIN v0.2, 2024-07-05]
| Kayma | Uzunluk | Alan |
|---|---|---|
| 0 | 1 | `51` istek, `52` yanıt |
| 1 | 1 | `10` sabit |
| 2 | 2 | Yük uzunluğu, **yüksek bayt önce** |
| 4 | n | Yük: istasyon, komut, (yanıtta 1 bayt hata), veri |
| 4+n | 2 | CRC-16/Modbus, uzunluk + yük üzerinden, **düşük bayt önce** |
| 6+n | 2 | `55 AA` |

- Yükteki sayılar ve adresler yüksek bayt önce. Adres = tür harfleri (ASCII: R=`52`, D=`44`, M=`4D`, DR=`44 52`) + 2 bayt numara.
- 46 isteği: istasyon, `46`, adet, tür, numara. Yanıtta yazmaç başına 2 bayt (32 bitte 4).
- 43 ve 44 yanıtında nokta başına 1 bayt. 48'de öğeye göre 1, 2 ya da 4 bayt.
- Hata kodları ASCII ile aynı anlamda, ikili değerle: `00 02 04 05 06 07 09 0A`.
- Yayın istasyonu `00` yasak. TCP'de önce 4 bayt oku, sonra uzunluk + 4 bayt daha.
- **Belgenin yanıt örneklerinde baskı hatası var:** 40, 43, 44 ve 46 yanıtlarının CRC sütununda ikinci CRC baytı ile ilk bitiş baytı yazılı (ör. `D5 55`; doğrusu `77 D5`). 40, 43, 44, 46, 48, 4E istekleri ile 48 ve 4E yanıtları hesapla tutuyor; bayt sırası (düşük bayt önce) bu sekiz örnekten kesindir. Belge metni bunu "High byte + Low byte" diye anlatır, örneklere uyulmalıdır. Doğru yanıtlar bölüm 5'te.

## 3. Kimlik
### 3.1 FB, FBs, B1: komut 53 [Ü EK1 s.1-17, 1-18; FACON]
| STATUS | Anlamı |
|---|---|
| 1 | 40'ın STATUS1'i ile aynı bitler (bölüm 4.1) |
| 2 | FBs ana birim türü: `00` MA, `01` MC; öbür değerler ayrılmış |
| 3 | Ana birimin nokta sayısı. FBs: `00`=10, `01`=14, `02`=20, sonrası belgede "…". FBE: `01`=20, `02`=28, `03`=40 |
| 4 | OS sürümü: `40` = V4.0x, `41` = V4.1x; FB ailesinde `30` = V3.0, `31` = V3.1 |
| 5–6 | Program belleği (sözcük), yüksek bayt önce |
| 7–28 | Çift bayt: DI, DO, AI, AO, M, S, L, R, D, zamanlayıcı, sayıcı adetleri |
| 29–64 | ayrılmış |

- `firmware` = "V4.0x" gibi, son hane bilinmediğini gösterecek biçimde. STATUS4'ün üst hanesi 3 ise aile FB, 4 ve üstü ise FBs/B1 [B]. B1'in STATUS4 değeri belgelenmemiştir: kullanıcı `b1` seçmişse aile B1 kalır, başka bir hane de FB sayılmaz. 4'ün altında özel yazmaçlar okunmaz.
- STATUS3 = 3 ve üstü için FBs'te R4167 kullanılır.

**R4167, FBs modeli** [Ü R/M s.2-18]. Alt bayt: 0=10, 1=14, 2=20, 3=24, 4=32, 5=40, 6=60 nokta, 7=44 (yalnız MN). Üst bayt: 0 MA, 1 MC, 2 MN. Örnek `0102` → "FBs-20MC". Çıkış türü (röle, transistör) ve besleme okunamaz; tam sipariş kodu üretme.
**R4157** PLC OS sürümü [Ü]; biçimi belgede yok, ham onaltılık `extra` olarak göster.
`serial`, `name`, `hardware`: protokolde yok. Boş kalır. B1'in R4167 değerleri bilinmiyor; FBs tablosuyla ad üretme, ham değeri göster.

### 3.2 M serisi [Ü M-REG]
| Yazmaç | Onaltılık | İçerik |
|---|---|---|
| R35363 | 8A23 | istasyon numarası |
| R35364 | 8A24 | OS ana sürümü |
| R35365 | 8A25 | OS ara sürüm + yama; bayt bölünmesi belgede yok, ham göster |
| R35366 | 8A26 | model kodu; M kodları bulunamadı, ham göster |
| R35484–R35486 | 8A9C | MAC adresi |

53 komutu M belgesinde yalnız adıyla geçer, yerleşimi yoktur [Ü M-BIN]: **M'ye 53 gönderme**.

## 4. Sağlık
### 4.1 Komut 40 [Ü EK1 s.1-6; FACON; M-BIN; K JF]
| Bit | FB/FBs | M | Ağırlık | tr | en |
|---|---|---|---|---|---|
| 0 | 1=RUN, 0=STOP | aynı | — | kip | mode |
| 1 | pil zayıf (EK1'de yalnız 53 için yazılı; FACON'da 40 için de) | pil zayıf | Warning | Pil zayıf | Battery low |
| 2 | program sağlama hatası | aynı | Fault | Program sağlaması bozuk | Program checksum error |
| 3 | bellek paketi kullanılıyor | SD kart takılı | Info | Bellek kartı takılı | Memory card in use |
| 4 | WDT zaman aşımı | aynı | Fault | Bekçi zamanlayıcı aştı | Watchdog timeout |
| 5 | kimlik (ID) ayarlı | **çelişkili**, bölüm 9 | Info | Kimlik (ID) ayarlı | An ID is set |
| 6 | acil durdurma | aynı | Fault | Acil durdurma etkin | Emergency stop active |
| 7 | ayrılmış | ayrılmış | — | — | — |

STATUS2: FACON'da kapasite kodu (`FF` FB 8K, `53` FBE 8K, `54` FBE 13K, `55` FBN 8K, `56` FBN 13K); FBs'te ayrılmış. STATUS3 ayrılmış.
`RunMode`: bit0=1 → `Run`, 0 → `Stop`. Başka kip yoktur.
**Acil durdurma:** M1912 (M'de M9120) PLC'yi durdurur ama STOP kipine geçirmez [Ü R/M s.2-3; M-REG "PLC Stop"]. RUN biti bu durumda programın çalıştığını kanıtlamaz: STATUS1 bit 6, R4139 bit 7, M1912 ya da CPU_STATUS bit 7 kuruluysa kip `Unknown`, sonuç Fault olur ve tarama süresi gösterilmez. Bit 0 = 0 ise kip yine `Stop`tur.

### 4.2 FBs özel yazmaçları [Ü R/M s.2-3..2-18; DON s.H8-3]
Tek 48 isteğiyle okunur: R4049, R4136, R4137, R4138, R4139, R4157, R4167 (bölüm 5, örnek 4).

| R4049 | tr | en | Ağırlık |
|---|---|---|---|
| A55A | RUN'a zorlanmış | Forced to RUN | Info |
| 0 | Olağan durma (belge "normal stop" der) | Normal stop | — |
| 1 | CPU'nun desteklemediği işlev var | Unsupported function in program | Fault |
| 2 | PLC kimliği program kimliğiyle uyuşmuyor | PLC ID does not match program ID | Fault |
| 3 | Program sağlama hatası | Program checksum error | Fault |
| 4 | Sistem yığını hatası | System stack error | Fault |
| 5 | Bekçi zamanlayıcı hatası | Watchdog error | Fault |
| 6 | Anında G/Ç CPU sınırını aşıyor | Immediate I/O over CPU limit | Fault |
| 7 | Söz dizimi hatası | Syntax error | Fault |
| 8 | Çok fazla genişleme modülü | Too many expansion modules | Fault |
| 9 | Çok fazla genişleme noktası | Too many expansion points | Fault |
| 10 | Sistem flash CRC hatası | System flash CRC error | Fault |

R4049 bir **durma nedeni** yazmacıdır: olağan RUN sırasında ne gösterdiği yazmaz; kip buradan değil 40'tan okunur.
R4139 bitleri: 0 RUN; 2 program sağlaması (Fault); 3 ROM paketi var; 4 bekçi (Fault); 5 MA; 6 kimlik koruması; 7 acil durdurma (Fault); 8 anında G/Ç sınır dışı (Fault); 9 yığın (Fault); 10 ASIC arızası (Fault); 11 işlev desteklenmiyor (Fault); 13 haberleşme kartı; 14 takvim; 15 MC. 1 ve 12 ayrılmış (M-REG'in FBs sütunu 12'yi "ROM paketi içeriği hatalı" diye verir; ham göster, tanı üretme).
Röleler (44 ile): M1926 0 STOP, 1 RUN. **M1912 = 1:** çıkışların hepsi kapalıdır ve PLC durdurulmuştur, ama STOP kipine **geçmez**; 40 yine RUN gösterebilir (Fault "Acil durdurma etkin"). **M1913 = 1:** dış çıkışlar kapalı, iç Y durumları değişmez (Warning "Dış çıkışlar kapatılmış" / "External outputs disabled"). M1930 genişleme birimi yok ya da G/Ç sınırı aşıldı, M1931 anında G/Ç ana birimde değil, M1933 yığın hatası (Fault). M1954 saat takılı mı; değerlerinin yönü yazmaz, R4139 bit14'ü kullan. M1927–M1929 ve M1932 kullanılmaz [Ü R/M s.2-3, 2-4].
Ölçümler: R4136 anlık, R4137 en uzun, R4138 en kısa tarama süresi (ms). R4057 açılış sayacı. Saat: R4128 sn, R4129 dk, R4130 saat, R4131 gün, R4132 ay, R4133 yıl; R4139 bit14 = 0 ise saat yoktur.
FB/FBE/FBN'de bu yazmaçlar doğrulanmadı: orada yalnız 40 ve 53 kullan.

### 4.3 M serisi özel yazmaçları [Ü M-REG]
46 ile R35360'tan 7 yazmaç okunur.
- **R35360** (8A20) hata bitleri: 0 genişleme modülü algılama, 1 modül yapılandırma dosyası, 2 modül sayısı projeden farklı, 3 G/Ç noktası fazla, 4 geçersiz bellek kartı, 5 kart işlem hatası, 6 PLC kimliği ≠ program kimliği, 7 hareket kuyruğu, 8 hareket taşması, 9 hareket acil durdurma, 10 deneme çalıştırmasında güç kesilmesi. Hepsi Fault; 4, 5 ve 10 Warning [ağırlıklar B].
- **R35361** alt, **R35362** üst sözcük = CPU_STATUS: 0 RUN, 2 **sistem** sağlaması hatası (program sağlaması 40'ın bit 2'sindedir), 3 kart hazır, 4 bekçi nedeniyle yeniden başlama, 6 kimlik koruması, 7 acil durdurma, 8 modül fazla, 9 yığın, 11 uygulama CPU'yu aşıyor, 15 sistem hizmeti hatası, 16 PLC kimliği ayarlı, 17 program kimliği ayarlı, **18 ana program parolası, 19 altprogram parolası, 20 yükleme (upload) parolası, 21 indirme (download) parolası**, 25–29 sistem sağlaması hataları. Sayfanın hata tablosu 25–29'u (R35362 / `3E00`) ayrı bir hata olarak verir ve iki hata ışığını da yaktığını yazar; bit 2 kurulu olmasa da Fault'tur.
  Alt/üst sözcük sırası, tek tek verilen maskelerle 32 bitlik listenin karşılaştırılmasından doğrulandı. **Okuma tuzağı:** sayfa R35360 için bit listesi vermez, yalnız maske tablosu verir ve orada ad maskeden **önce** gelir; bir satır kaydırılırsa bütün bitler yanlış olur. Sıra, dört R35361 maskesinin (0010, 0100, 0800, 8000) CPU_STATUS bitleri 4, 8, 11, 15 ile tutmasından kesinleşti.
- R35368 güç kesilme sayacı; R35370, R35371, R35372 anlık, en uzun, en kısa tarama; R35312–R35317 saat; R35689–R35754 hata dökümü (yerleşimi yok, okuma).

## 5. Örnek çerçeveler
`>` istek, `<` yanıt. ASCII örneklerde önce okunur biçim, sonra baytlar.

**1. Komut 40, FBs** [Ü EK1 s.1-6; RUN, ROM paketi, kimlik ayarlı]
```
> 01 40 C7                 02 30 31 34 30 43 37 03
< 01 40 0 29 00 00 22      02 30 31 34 30 30 32 39 30 30 30 30 32 32 03
```
**2. Komut 53, FBs-20MC, V4.0x, 32K** İstek [Ü EK1 s.1-18]. Yanıt: ilk 28 durum baytı aynı sayfanın okunur satırından, kalan 36 sıfır ve LRC **elle kuruldu**
```
> 01 53 CB                 02 30 31 35 33 43 42 03
< 01 53 0 21 01 02 40 8000 0100 0100 0064 0064 07D2 03E8 0000 1F88 1000 0100 0100 [36 x 00] 8A
  02 30 31 35 33 30 32 31 30 31 30 32 34 30 38 30 30 30 30 31 30 30 30 31 30 30 30 30 36 34 30 30
  36 34 30 37 44 32 30 33 45 38 30 30 30 30 31 46 38 38 31 30 30 30 30 31 30 30 30 31 30 30
  [72 x 30] 38 41 03
```
**3. Komut 46, R12'den 3 yazmaç** [Ü EK1; LRC elle doğrulandı]
```
> 01 46 03 R00012 75       02 30 31 34 36 30 33 52 30 30 30 31 32 37 35 03
< 01 46 0 10A5 7FC4 0001 89
  02 30 31 34 36 30 31 30 41 35 37 46 43 34 30 30 30 31 38 39 03
```
**4. Komut 48, sağlık ve model** (elle kuruldu; FBs-20MC, RUN, hata yok)
```
> 01 48 07 R04049 R04136 R04137 R04138 R04139 R04157 R04167 76
  02 30 31 34 38 30 37 52 30 34 30 34 39 52 30 34 31 33 36 52 30 34 31 33 37 52 30 34 31 33 38
  52 30 34 31 33 39 52 30 34 31 35 37 52 30 34 31 36 37 37 36 03
< 01 48 0 0000 0032 0041 002D C001 0043 0102 7D
  02 30 31 34 38 30 30 30 30 30 30 30 33 32 30 30 34 31 30 30 32 44 43 30 30 31 30 30 34 33 30 31
  30 32 37 44 03
```
**5. Hata yanıtı, geçersiz adres** (elle kuruldu)
```
< 01 46 A 0E               02 30 31 34 36 41 30 45 03
```
**6. M serisi, komut 40** İstek [Ü M-BIN]. Yanıt içeriği [Ü M-BIN], CRC'si elle düzeltildi (belgede `D5 55` basılı)
```
> 51 10 00 02 01 40 A1 84 55 AA
< 52 10 00 06 01 40 00 01 00 00 77 D5 55 AA
```
**7. M serisi, R35360'tan 7 yazmaç** (elle kuruldu; RUN, saat hazır, istasyon 1)
```
> 51 10 00 06 01 46 07 52 8A 20 68 08 55 AA
< 52 10 00 11 01 46 00 00 00 40 01 00 00 00 01 00 01 00 00 00 00 BA 1C 55 AA
```
**8. M serisi, geçersiz adres** (elle kuruldu)
```
< 52 10 00 03 01 46 0A C7 E3 55 AA
```

## 6. Değişiklik izi ve program okuma
**Değişiklik izi.** FBs ve B1'de program sağlaması ya da değişiklik sayacı veren belgelenmiş bir yazmaç yoktur; yalnız "sağlama bozuk" biti vardır. 53'teki program belleği toplam kapasitedir, program değişince değişmez [B]. Sonuç: **`Unsupported`**.
M'de R35687–R35688 (8B67) "online editing CRC" adıyla geçer, başka açıklama yoktur [Ü]. Kullanılırsa yalnız `Hint` olur ve gerçek cihazda sınanmadan açılmaz. Kesin (`Exact`) iz hiçbir ailede yoktur.

**Program okuma.**
- **FBs, B1:** EK1 program okuyan bir komut içermez. Burada dur: `Unsupported`.
- **M:** M-BIN'de program okuma komutu yoktur. Bellek kartındaki yedek de protokolden okunamaz. `Unsupported`.
- **FB, FBE, FBN (OS V3.x):** FACON s.17'de **4F** belgelidir: istek verisi 4 karakter sayfa numarası, yanıt 1 karakter + 64 sözcük (256 karakter). Sayfa 0 başlıktır (`46` 'F', model, bayt 4–5 program boyu); sayfa sayısı 8K'da 129, 13K'da 207.
  **İlk sürümde kullanılmaz:** belge, parolalı bir PLC'nin 4F'ye nasıl yanıt verdiğini yazmaz ve bu ailede parolanın varlığını gösteren bir bit yoktur. Sürücü korumalı bir programı farkında olmadan okuyabilir. Gerçek cihazda parolalı halin reddedildiği görülmeden açılmamalıdır.

Yakalama yapılırsa yalnız kimlik ve özel yazmaç dökümü verilebilir: `missing` = program, veri bellekleri, sistem ayarları; `restorable` = false.

## 7. İzinli komutlar
Denetim komut **ve** parametre üzerinde yapılır; liste dışındaki her şey `Blocked`.

| Aile | Komut | İzinli parametre | Yan etki |
|---|---|---|---|
| ASCII | 40 | veri yok | yok |
| ASCII | 53 | veri yok | yok |
| ASCII | 46, 48 | yalnız R4019, R4025–R4028, R4049, R4057, R4128–R4139, R4157, R4167 | yok |
| ASCII | 44 | yalnız M1912, M1913, M1924–M1933, M1954 | yok |
| ASCII | 4E | en çok 16 karakter, yalnız bağlantı sınaması | yok |
| ASCII | 44 | yalnız okumak için X0–X255, Y0–Y255 (bölüm 10) | yok |
| İkili (M) | 40 | veri yok | yok |
| İkili (M) | 46 | yalnız R35312–R35318, R35360–R35372, R35484–R35486, R35687–R35688 | yok |
| İkili (M) | 44 | yalnız okumak için X0–X1023, Y0–Y1023 (bölüm 10) | yok |

Sürücü bu listenin tamamını kullanmaz, gönderebildiği daha dardır. ASCII: 40, 53, bölüm 5 örnek 4'teki 48 isteği (yalnız o yedi yazmaç, o sırayla), 44 ile `02M1912` (M1912 ve M1913) ve X/Y. M: 40, 46 ile R35360'tan 13 yazmaç ve 44 ile X/Y. ASCII'de 46 ve 4E, M'de 48 ve 4E `Blocked` döner.

Bu komutların hiçbiri oturum, dosya tutamacı ya da kilit açmaz; protokolde böyle bir kavram yoktur [Ü EK1, M-BIN]. Tek kaynak tüketimi TCP bağlantısıdır (CBE'de 8'den biri): cihaz başına bir bağlantı aç, iş bitince kapat. UDP bağlantı tüketmez.

**Asla gönderilmeyecek komşular** [Ü EK1, FACON, M-BIN]
| Komut | İşi |
|---|---|
| 41 | RUN / STOP |
| 42 | tek noktayı kilitle, serbest bırak, kur, sıfırla |
| 45, 47, 49 | nokta, yazmaç, karışık **yazma** |
| 50 | program **yazma** (FACON) |
| 4F | program okuma: bölüm 6'daki nedenle kapalı |
| 43 | okuma komutudur ama gereksizdir; listede yok (kilitli noktaları gösterirdi, bölüm 10) |

- İstasyon `00` (yayın) her komutta yasak: yanıt gelmez, bütün PLC'leri etkiler. İstasyon `FF` (255), numarası bilinmeyen PLC'ye bağlanmak için programlama yazılımının iç protokolünde kullanılır [Ü bölüm 12 s.12-17]; Ethernet modülünün sanal sunucusu da 255'tir. Sürücü kullanmaz.
- Belgelerde adı geçmeyen kodlar (`4A`–`4D`, `51`, `52`, `54` ve üstü; M'de ayrıca `4F`, `50`, `53`) **denenmez**: işlevleri bilinmiyor.
- Yazılması tehlikeli olan yerler (yazma zaten yasak, benzetici sınaması için) [Ü R/M; M-REG]:
  - FBs: M1912 (makineyi durdurur), M1913 (dış çıkışları kapatır), M1914–M1917 (röle ve yazmaçları siler), M1952/M1953 ile R4128–R4134 (saat), M2001 (kilitli noktalar), **R4049** (`A55A` CPU'yu RUN'a zorlar), R4052 (ROM paketine yazma), R4055 (üst bayt `55` ise istasyon numarasını değiştirir), R4040–R4048, R4050, R4146–R4149, R4155, R4156, R4158–R4161 (port ve haberleşme ayarı), R4150 (açılış gecikmesi). Bu yazmaçlardan 4049 ve saat okunur, asla yazılmaz.
  - M: M9120 (PLC'yi durdurur), M9121 (dış çıkışları kapatır), M9122, M9123–M9126 (siler), M9162–M9165 (Modbus, COM, ağ ayarını yeniden yükler, DHCP açar), M9179/M9180 ile R35312–R35318 (saat), R35363 (istasyon numarası), R35367, R35373, R35480 (bellek paketi ve deneme çalıştırması komutu), R35481/R35482 (portlar).

## 8. Korumalı cihaz
- **FBs, B1, FB:** protokolde parola bitini ya da "korumalı" hata kodunu gösteren bir belge bulunamadı. R4019 yalnız parola deneme sayısıdır [Ü], parola var demek değildir. STATUS1 bit5 ve R4139 bit6 **kimlik eşlemesidir** (kopyaya karşı), yükleme parolası değildir. Sürücü "koruma yok" **dememeli**, "bilinmiyor" demelidir.
- FATEK yazılımı, güvenliği açık bir PLC'ye bağlanırken parola sorar [T]. Bu ayrı bir iletişimdir; sürücü bunu yapmaz.
- **M:** R35362 bit 2–5 (CPU_STATUS 18–21) parolaların varlığını bildirir. Bit 20 ya da 18/19 bir ise program isteyen her işlem `Protected` döner ve arayüz bunu gösterir. Kimlik ve sağlık yine okunur.
- Modülün IP listesi dışından gelen istek: tepki belgede yok; bağlantı reddi ya da sessizlik beklenir [B]. Bu `Io` hatasıdır, `Protected` değildir; ipucu metni IP listesini anmalıdır.

## 9. Emin olunmayanlar
1. M serisinin ikili protokol için varsayılan portu. Belgede yalnız "R35481" var.
2. M yazmaçları üretici sayfasının ham metninden okundu, tablo görüntüsü görülmedi; R35360 bitleri gerçek cihazda tek tek görülmedi. M'nin 40 yanıtında bit 1 pil derken CPU_STATUS bit 1'i ayrılmış sayar: pil için yalnız 40 kullanılır.
   M'de **veri parolası** ayrı bir korumadır [Ü M güvenlik s.13-5]; bunu gösteren bir bit yoktur, 46'nın korunan veride ne döndürdüğü yazmaz.
3. M'de 40'ın bit 5'i: belgenin bir tablosu "kimlik ayarlı", öbürü "kimlik varsayılan" der. Gösterme.
4. 53'te AI/AO alanı: örnekte 64 kanal `0064` basılı, oysa onaltılık karşılığı `0040`. DI/DO alanı onaltılıktır. AI/AO'yu gösterme.
5. 53'ün belge örneğinde onaltılık satır okunur satırla uyuşmuyor (eski bir örnekten kalmış). Yukarıda okunur satır kullanıldı. 44'ün örneğinde de aynı tür baskı hatası var.
6. 53'ün ve 4F'nin çiziminde hata karakteri kutusunda yanlışlıkla "Checksum" yazar; 40'ta aynı kutu "Error code"dur. Hata karakteri olarak yorumlandı.
7. 53 örneğinde kimlik biti (`21`) kurulu, metin ise belirsiz.
8. STATUS1 bit 1'in FBs'te 40 yanıtında da pil olduğu: EK1'in 40 tablosunda bu bit atlanmıştır.
9. B1 ve B1z'nin aynı komutları ve özel yazmaçları verdiği. Dayanak bir HMI sürücü listesi [T].
10. FB/FBE/FBN'de R4049, R4139 gibi yazmaçların varlığı.
11. FBs'in V4.x sürümünün 4F'yi kabul edip etmediği.
12. R4157'nin biçimi, R35365'in bayt bölünmesi, R35366'nın kodları.
13. Aile tahmini (STATUS4 üst hanesi 3 ya da 4) kendi çıkarımımdır.
14. Zaman aşımı, yineleme ve "hata sonrası bağlantıyı kapat" kuralları kendi önerimdir.
15. Bölüm 4.2'deki M1912/M1913 tanıları belgeden türetildi; M1912 etkinken 40'ın RUN mu STOP mu gösterdiği gerçek cihazda görülmedi. STATUS1 bit 6 ile M1912'nin aynı şeyi gösterip göstermediği yazmaz. Bu yüzden herhangi biri yeterli sayılır ve kip `Unknown` olur.
16. JF'nin davranışı kaynak dosyalarından okundu; JF yalnız 40'ı belgeler, 53 içermeyebilir.
17. M'de X ve Y aralığı ile birim başına nokta sayısı üreticinin web sayfasından, özetleme aracıyla okundu [Ü-ö]. Küçük bir CPU'nun kendi sınırının üstündeki adrese `A` mı, 0 mı döndürdüğü yazmaz.
18. M'de R35370–R35372'nin birimi ayrıca yazılmaz; sayfadaki ±1 ms hata payından ms olduğu çıkarıldı [B]. FBs'te R4136–R4138 için de belge yalnız bu hata payını yazar.
19. M'de dış çıkışların kapatıldığı (M9121) okunmaz, çünkü izin listesinde M röleleri yoktur. Sürücünün açıklaması bunu söyler.

## 10. Giriş ve çıkışlar
2026-12-29'da eklendi; gerçek cihazda denenmedi.

**Adres yazımı.** Girişler **X**, çıkışlar **Y**'dir ve sayım **onluktur**: X9'dan sonra X10 gelir. FBs klemenslerinde X8, X9, X10 art arda basılıdır [Ü DON3 s.H3-1]. İkili protokolün örneği de bunu gösterir: X50 telde `00 32` olarak gider [Ü M-BIN 2.5.5].

| Aile | Girişler | Çıkışlar | Kaynak |
|---|---|---|---|
| FBs | X0–X255 | Y0–Y255 | [Ü DON3 bölüm 3.1.1] |
| FB, FBE, FBN | X0–X255 | Y0–Y255 | [Ü EK1 s.1-3]; daha küçük modelde olmayan adres `A` döndürebilir |
| B1 | FBs gibi denenir | FBs gibi denenir | [B] |
| M | X0–X1023 | Y0–Y1023 | [Ü-ö M-GÇ]; MA1I4 gibi büyük CPU'larda 1024 nokta, öbürlerinde 512 ya da 256 [Ü-ö M donanım] |

- **Genişleme modülleri.** Ana birimin üstündeki numara gerçek adrestir. Modülün üstündeki numara 1'den başlar ve yalnız sırayı gösterir; gerçek adres, önceki birimlerin nokta sayısı eklenerek bulunur [Ü DON3 s.H3-1, H3-2]. FBS-40M'de ana birim X0–X23 ve Y0–Y15'tir, ilk modülün 1 numaralı girişi X24 olur.
- **Komut:** 44, nokta başına bir karakter (M'de bir bayt), bir istekte en çok 256 nokta [Ü EK1 s.1-10; M-BIN 2.5.5]. Daha uzun aralık birkaç istekte okunur. 0 ve 1 dışında bir değer hata sayılır.
- Değerler PLC belleğindendir (`ProcessImage`), klemensin kendisi ölçülmez. M1913 = 1 iken dış çıkışlar kapalıdır ama Y0–Y255 programdaki değerini gösterir [Ü R/M s.2-3]: Y'nin 1 olması klemenste gerilim olduğunu kanıtlamaz.
- **Kilitli (zorlanmış) noktalar.** 43 komutu bir noktanın "Disable" durumunu okur [Ü EK1 s.1-9], ama izin listesinde değildir (bölüm 7). `forced` bu yüzden boş kalır; bu "zorlanmış nokta yok" demek değildir.
- Okunmayanlar: analog değerler (FBs'te R3840–R3903 giriş, R3904–R3967 çıkış [Ü R/M]).

Örnek, X50–X55 (X51, X53, X54 açık). ASCII karşılığı EK1 s.1-10'da basılıdır; oradaki bayt satırlarında LRC'nin son hanesi yanlıştır (`4D`, `1D`), okunur satırlar doğrudur.
```
> 01 44 06 X0050 4E        02 30 31 34 34 30 36 58 30 30 35 30 34 45 03
< 01 44 0 010110 1E        02 30 31 34 34 30 30 31 30 31 31 30 31 45 03
> 51 10 00 06 01 44 06 58 00 32 D7 5B 55 AA                # CRC elle hesaplandı
< 52 10 00 09 01 44 00 00 01 00 01 01 00 B3 08 55 AA       # CRC elle hesaplandı
```

## Kaynaklar
- **EK1** FBs-Series PLC Kullanım Kılavuzu, Appendix 1 "FATEK Communication Protocol": https://www.esea.cz/support/fatek/FBs_Manual/Manual_2/Appendix1.pdf
- **FACON** Facon PLC Communication Protocol, Ver 1.1, 2001-03-16: https://www.esea.cz/support/fatek/facon-protocol.pdf
- **R/M** FBs Instruction, Chapter 2: https://www.esea.cz/support/fatek/FBs_Manual/Manual_1/instruction/Chapter_2.pdf
- **DON** FBs Hardware, Chapter 8: https://www.esea.cz/support/fatek/FBs_Manual/Manual_1/hardware/Chapter_8.pdf
- **DON3** FBs Hardware, Chapter 3 (G/Ç numaraları): https://www.esea.cz/support/fatek/FBs_Manual/Manual_1/hardware/Chapter_3.pdf
- **M-GÇ** M serisi aygıt aralıkları: https://resource.fatek.com/index.php/2026/11/17/mplc-m10-en-01/ ; birim başına nokta sayısı "M donanım" sayfasında: https://resource.fatek.com/index.php/2026/11/17/mplc-m01-en-06/
- FBs Manual 2, Chapter 12: https://www.esea.cz/support/fatek/FBs_Manual/Manual_2/Chapter_12.pdf
- **ETH** FBs-CM25E/CM55E/CBE Ethernet kılavuzu V2.1, 2004-07-01: https://www.esea.cz/support/fatek/Ethermet%20Module/fbs-ether-enu.pdf
- **CBEH** FBs-CBEH kullanım kılavuzu: https://www.esea.cz/support/fatek/FBs_CBEH/FBs_CBEH_UM_EN.pdf
- CBES veri sayfası V1.0: https://logicbus.com.mx/pdf/29/FBs-CBES_Datasheet.pdf
- **M-BIN** M PLC Binary Communication Protocol, v0.2, 2024-07-05: https://api.multiprojekt.pl/media/08_M_PLC_Binary_Communication_Protocol_User_Manual.pdf ve https://resource.fatek.com/index.php/2026/11/17/mplc-m08-en-01/
- **M-REG** FATEK Resource Hub: https://resource.fatek.com/index.php/2026/11/17/mplc-m10-en-02/ ve …/mplc-m03-en-16/ ; donanım …/mplc-m01-en-06/ (bu denetimde açıldı) ; güvenlik …/mplc-m04-en-13/ ; bağlantı …/mplc-m04-en-11/ ; FBs seri hat …/fbs-hw-en-012/
- **JF** jfatek, Apache-2.0: https://github.com/s4u/jfatek
- [T] B1 sürücü listesi: https://maplesystems.com/support-center/controller-connection-guides/fatek-fb-fbs-b1-b1z-series-ebpro/ (yalnız arama özetinden) · parola istemi: https://industrialmonitordirect.com/blogs/knowledgebase/fatek-fbs-60ma-program-upload-security-error-resolution
