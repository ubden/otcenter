# Omron FINS (UDP ve TCP, port 9600)
**Denetim:** 2026-12-29, ikinci okuma. Çerçeve, başlık, FINS/TCP kodları W421 ile; komut düzenleri, bitiş kodları, bit tabloları, okuma koruması tablosu ve alan adresleri W342-E1-18 ile; A90–A99 ve A310–A311 W339 ve W394 ile; NJ/NX davranışı W518 ve W596 tablolarıyla; yasak kod adları Wireshark `packet-omron-fins.c` ile karşılaştırıldı. Örnek çerçevelerin uzunlukları yeniden hesaplandı; altı gerçek çerçeve yeniden okunan PCAP ile bayt bayt aynı. W472, P150, CP1L kataloğu ve LF yeniden açılmadı.

Hedef: CS, CJ, CP ve NJ/NX için yalnız okuyan sürücü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir.

İşaretler: **[Ü]** üretici belgesi okundu · **[K]** çalışan bir uygulamanın kaynak kodu ya da gerçek cihaz kaydı okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim ya da çıkarımım.
Kısaltmalar (künyeler sonda; sayfalar basılı numaradır): **W342** komut başvurusu, **W421** Ethernet birimleri, **W339** CS kullanım, **W394** CS/CJ programlama, **W518** NJ FINS, **W596** NX FINS, **P178** CJ3M geçiş, **P150** CP2E geçiş, **PCAP** = CP1L-EL20DR-D cihazından alınmış ağ kaydı, **LF** = libfins.
Uyarı: belgeler PDF metninden okundu, şekiller görülmedi. Bit tabloları metin sırasından çıkarıldı ve LF ya da W339 ile karşılaştırıldı.

## 1. Kapsam
| Aile | Taşıma | Bu projeye yarayan kısım |
|---|---|---|
| CS1, CJ1, CJ2 (Ethernet ya da EtherNet/IP birimi/portu) | UDP ve TCP, 16 TCP bağlantısı, ileti en çok 2012 bayt [Ü W421 s.163-190; CJ2 için W472] | Hepsi: kimlik, sağlık, program, parametre, dosya |
| CJ3M (yerleşik port) | UDP ve TCP, 16 bağlantı [Ü P178 s.5; tablo metni karışık çıktı] | CJ2 gibi varsayılır [B]. Model metni `CJ2X-CPU…` gelir, `CJ3M-CPU…` diye okunmalı [Ü P178 s.9] |
| CP1L-EL/EM (yerleşik port) | UDP ve TCP, 9600, ileti en çok **1016 bayt** [Ü CP1L kataloğu s.14]. TCP bağlantı sayısı çelişkili: bölüm 10, madde 5 | Hepsi [B: W342 CP serisini kapsar, ama komut başına CP istisnası vermez] |
| CP1L/CP1H + CP1W-CIF41 | UDP ve TCP, 2 TCP bağlantısı, 1016 bayt [Ü aynı katalog]. Yalnız sunucu, keep-alive yok [Ü P150 s.19] | CP1L-EL/EM gibi |
| CP2E-N (yerleşik port) | UDP ve TCP, 9600 (değiştirilebilir), ileti en çok **1016 bayt**, 3 kullanıcı + 1 CX-Programmer bağlantısı; sunucuyken istemci IP listesi konabilir [Ü P145] | Kimlik ve sağlık denenir; 0306/0201/220x desteği **bilinmiyor** |
| NJ501-1xxx, NJ301-1xxx | Birim sürümü 1.01 ve üstü [Ü W518 s.1-3, 1-4] | Kısıtlı kimlik ve kip. **Program ve parametre yok**: 0306 `0401` döner, ama **0201 normal bitiş kodu (`0000`) döner ve yine de kullanılamaz** [Ü W518 s.2-2]. Model NJ ise 0201 hiç gönderilmez |
| NX701-xx20 (≥1.16), NX502-1xxx (≥1.60), NX102-xxxx | Yalnız yerleşik EtherNet/IP **port 2**; UDP ve TCP, 16 bağlantı, 2012 bayt [Ü W596 s.1-2..1-5] | Yalnız 0501, 0601, 0701 (0101 de var, bu projede gerekmez). Omron bu işlevi yeni tasarımlar için önermiyor [Ü W596 s.1-2] |
| NX701-xx00 | FINS yok [Ü W596] | `Unsupported` |
| NX1P2 | W596 listesinde yok [Ü]; Ethernet üzerinden FINS **bilinmiyor** | Yanıt gelmezse `Unsupported` |

**Cihazda açılması gerekenler.** CS/CJ/CP: birimin IP ayarı yeterli; istenirse FINS/TCP sunucusuna istemci IP listesi konmuştur [Ü W421 7-4]. NX: Sysmac Studio FINS Settings içinde "Use"; Packet Filter açıksa FINS'e izin verilmeli, yoksa istemci yalnız zaman aşımı görür [Ü W596 s.2-2..2-10]. Port numarası değiştirilebilir. Sürücü bunları açamaz, kullanıcıya söyler.

**UDP mi TCP mi.** Varsayılan UDP: bağlantı tüketmez. CP1L-EL/EM'de TCP yanıtı 536 baytı aşınca ikiye bölünür ve yaklaşık 200 ms gecikir; Omron büyük okumalar için UDP önerir [Ü Omron bilgi bankası, 2012]. TCP yalnız UDP kapalıysa ya da kullanıcı isterse. Cihaz başına bir bağlantı ve aynı anda bir istek [B].

**Yönlendirme.** İlk sürüm yalnız doğrudan bağlı CPU ile konuşur: DNA=00, DA2=00. Birden çok haberleşme birimi olan CS/CJ'de yönlendirme tablosu gerekebilir [Ü W596 A-2..A-4].

## 2. Çerçeve
Çok baytlı bütün sayılar **büyük uçlu** (yüksek bayt önce) [Ü W342; K PCAP].

### 2.1 FINS başlığı, istek ve yanıt [Ü W342 s.33-34; W421 s.162-163]
| Kayma | Ad | İstekte | Yanıtta |
|---|---|---|---|
| 0 | ICF | `80` (bit7=1, bit6=0 komut, bit0=0 yanıt iste) | `C0` (bit6=1). Bit 1–5 değerlendirilmez |
| 1 | RSV | `00` | `00` |
| 2 | GCT | `02` | değerlendirilmez |
| 3 | DNA hedef ağ | `00` yerel | isteğin SNA'sı |
| 4 | DA1 hedef düğüm | PLC düğümü ya da `00`. **`FF` yayın yasak** | isteğin SA1'i |
| 5 | DA2 hedef birim | `00` CPU | isteğin SA2'si |
| 6 | SNA kaynak ağ | `00` | isteğin DNA'sı |
| 7 | SA1 kaynak düğüm | UDP: kendi IP'nin son sekizlisi. TCP: komut 1 ile gelen istemci düğümü | isteğin DA1'i |
| 8 | SA2 kaynak birim | `00` | isteğin DA2'si |
| 9 | SID | sayaç | aynen döner |
| 10–11 | MRC, SRC | komut kodu | aynı kod |
| 12… | veri | parametreler | 12 = MRES, 13 = SRES, 14… yanıt verisi |

- En kısa istek 12, en kısa yanıt 14 bayt.
- Düğüm adresi varsayılan olarak IP'nin son sekizlisidir [Ü W421; W518 s.4-2].
- **`0000` tek başına veri var demek değildir.** NJ, desteklemediği 0105, 0201–0203, 0920 ve 2101–2103 için de normal kod döner [Ü W518 s.2-2..2-5]. Her yanıtta beklenen uzunluğu, 0201 ve 0306'da ayrıca geri dönen alan kodu, başlangıç ve sayıyı istekle karşılaştır; uymuyorsa Io.
- **Yanıt eşleme:** SID + MRC/SRC + (UDP'de) kaynak IP ve port. Adres alanlarını birebir isteme: gerçek kayıtta DA1=`00` gönderilmiş, yanıt SA1=`C8` ile gelmiştir; TCP'de SA1=`00` gönderilmiş, yanıt DA1=`FB` ile gelmiştir [K PCAP].
- Zaman aşımı 2 sn, sonra yeniden gönderme [Ü W421 örneği]. Her denemede yeni SID, en çok 3 deneme [B].

### 2.2 FINS/UDP [Ü W421 s.163-170]
Datagram = çıplak FINS çerçevesi. Uzunluk alanı yoktur. İstemci portu serbesttir; ancak birim "IP address table" yöntemindeyse ve istemci tablodaysa yanıt birimin kendi FINS/UDP port numarasına gider, o durumda yerel port da 9600 olmalıdır.

### 2.3 FINS/TCP başlığı [Ü W421 s.171-190; K PCAP]
| Kayma | Uzunluk | Alan |
|---|---|---|
| 0 | 4 | `46 49 4E 53` ("FINS") |
| 4 | 4 | Length: **kayma 8'den başlayarak** kalan bayt sayısı (= 8 + gövde) |
| 8 | 4 | Command |
| 12 | 4 | Error code |
| 16 | … | gövde |

| Command | Yön | Length | Gövde |
|---|---|---|---|
| 0 | istemci → PLC | `0C` | istemci düğümü (4 bayt), 0 = otomatik ver |
| 1 | PLC → istemci | `10` | istemci düğümü (4), PLC düğümü (4) |
| 2 | iki yön | `14`–`7E4` hex | FINS çerçevesi |
| 3 | PLC → istemci | `08` | yok; hata bildirimi, ardından bağlantı kapanır |
| 6 | PLC → istemci | `08` | yok; bağlantı yoklaması. Oku ve at, **sürücü hiç göndermez** |

Hata kodları: 0 yok · 1 başlık "FINS" değil · 2 çok uzun · 3 komut desteklenmiyor · 20 bütün bağlantılar dolu · 21 düğüm zaten bağlı · 22 izin verilmeyen IP · 23 istemci düğümü aralık dışı · 24 istemci ve sunucu düğümü aynı · 25 dağıtılacak düğüm kalmadı (sayılar hex).

Sıra: TCP bağlan → komut 0 (yalnız **bir kez**; ikincisi hata 3 ve kapanma getirir) → komut 1 → komut 2 trafiği. Otomatik düğümler varsayılan 239–254'tür. TCP bir akıştır: Length'e göre böl, 2020'den büyük Length'i reddet. Bağlantıyı düzgün kapat; çöken istemcinin bağlantısı keep-alive süresince (varsayılan 120 dk) dolu kalabilir.

### 2.4 Bitiş kodu (MRES, SRES) [Ü W342 s.155-162; K LF aynı maskeleri kullanır]
| Bit | Anlam |
|---|---|
| MRES bit7 | Yönlendirme (relay) hatası. Bitiş kodundan sonra 2 bayt daha gelir: hatanın ağı, hatanın düğümü |
| MRES bit6–0 | Ana kod |
| SRES bit7 | CPU'da ölümcül hata var |
| SRES bit6 | CPU'da ölümcül olmayan hata var |
| SRES bit5–0 | Alt kod |

**Kural:** başarı sınaması `(MRES & 7F) == 0 && (SRES & 3F) == 0`. Pili bitmiş bir CPU'da her başarılı yanıt `0040` olur; ham `0000` karşılaştırması onu hata sanır. NJ'de 0202 ve 0501 kodlarında relay biti ve ek iki bayt gelmez [Ü W518 s.3-5]; öbür kodlar için belge bir şey söylemez, o yüzden ek baytlar yalnız MRES bit7 = 1 ise beklenir.

| Maskeli kod | Anlam | Sürücü sonucu |
|---|---|---|
| 0000 | tamam | |
| 0001, 01xx, 02xx, 03xx, 05xx | iptal; yerel düğüm; hedef düğüm (0204 meşgul, 0205 zaman aşımı); denetleyici; yönlendirme tablosu | Io; 0204'te bekle ve yeniden dene |
| 0401, 0402 | tanımsız komut / model ya da sürüm desteklemiyor | **Unsupported** |
| 10xx | uzunluk, sayı ya da biçim hatası | Io (sürücü hatası, günlüğe tam çerçeve) |
| 1101, 1103, 1104, 1108, 110B, 110C | alan kodu; başlangıç ya da bitiş aralık dışı; fazla öğe istendi (0201); yanıt çok uzun; parametre | Io. 0201, 2102 ve 2140 **komutlarında** 1103/1104/1108 "istenen kadar yok" demektir (bölüm 4–6) |
| **2002** | okunamaz: program alanı korumalı | **Protected** |
| 2003–2007 | tablo, veri, program, dosya yok; veri uyuşmuyor | Unsupported (ilgili parça için) |
| 21xx | yazılamaz | Bu sürücüde oluşamaz; oluşursa Io |
| 2201–2208 | bu kipte yürütülemez | Precondition |
| 2301, 2302, 2303 | dosya aygıtı, bellek, saat yok | ilgili parça yok |
| 2401 | veri bağlantı tablosu yok ya da hatalı | Bu sürücüde beklenmez; Io |
| **2604** | belirtilen alan korumalı | **Protected** |
| 2605 | düğüm zaten 5 komut yürütüyor | bekle ve yeniden dene |
| 3001 | erişim hakkı başka cihazda | Precondition |
| 25xx, 4001 | birim hatası; iptal edildi | Io |
| öbür bütün kodlar | tabloda yok | Io, ham kod günlüğe |

## 3. Kimlik
### 3.1 0501 CPU UNIT DATA READ [Ü W342 s.190-193; K PCAP]
İstek verisi: **her zaman tek bayt `00`**. Yanıt o zaman bitiş kodu dahil 94 bayttır; gerçek kayıtla doğrulandı. Parametresiz tam yanıtın boyunda kaynaklar ayrılıyor (161 [Ü W342, Wireshark], 160 [K LF]); o biçim kullanılmaz.

| Kayma (bitiş kodundan) | Uzunluk | Alan |
|---|---|---|
| 0 | 2 | bitiş kodu |
| 2 | 20 | model, ASCII. Boşluk **ve** NUL ile dolabilir; ikisini de kırp |
| 22 | 20 | iç sürüm, ASCII. Gerçek kayıtta `01.00` + 5 NUL + `01.06` + NUL'lar: iki ayrı metin |
| 42 | 40 | sistem alanı: 42 DIP anahtarları, 43 en büyük EM banka numarası, gerisi ayrılmış |
| 82 | 2 | program alanı, K word. **Kullanılabilir azami alan**, dolu kısım değil |
| 84 | 1 | IOM boyutu, hep `17` hex |
| 85 | 2 | DM word sayısı. W342 "hep 32768" der, gerçek CP1L 10768 döndürdü: sabit sayma |
| 87 | 4 | 87 zamanlayıcı/sayıcı ×1024 (hep `08`), 88 dosya belleği olmayan EM banka sayısı, 89–90 kullanılmaz |
| 91 | 1 | bellek kartı: `00` yok, `04` flash |
| 92 | 2 | kart boyutu, KB |

Kimlik alanları: **vendor** `Omron` (sabit). **model** ve **order_code**: kırpılmış model metni; alt çizgili örnek de görülmüştür (`CS1G_CPU44H` [K Nmap örnek çıktısı]), ham metni `extra` içine koy. **firmware**: ilk sürüm metni; bunun birim sürümü olduğu NX için [Ü W596 s.2-3], CS/CJ/CP için [B]; ikinci metin `extra.internal_version_2`. **serial, hardware, name: FINS'te yok**, `None`.

### 3.2 Üretim partisi (isteğe bağlı) [Ü W394 s.276-277]
A310–A311 altı basamaklı üretim partisini tutar: A311 = `00yy`, A310 = `mmdd`. Komut 0101, alan `B3`, adres `0136`, 2 word (0136 = 310; adresleme [Ü W342 s.163-168]). Yalnız CS1-H ≥4.1, CS1D ve belirtilen CJ1-H modellerinde [Ü]; CJ2'de de işlev var [Ü W472], adres teyitsiz. **Seri numarası değildir**: aynı gün üretilenlerde aynıdır. `extra.lot` içine yaz; 0000 ya da BCD dışıysa yazma.

### 3.3 0502 CONNECTION DATA READ [Ü W342 s.193-194]
İstek: birim adresi (1), adet (1, `01`–`19` hex). Yanıt: bitiş kodu, adet baytı (bit7 = son birim dahil), sonra 21'er bayt: birim adresi + 20 bayt model. Adresler: `00` CPU, `10`–`1F` CPU bus birimi, `20`–`7F` özel G/Ç, `E1` iç kart. Sıradaki istek son adres + 1 ile başlar. Sonuç `extra` içinde raf dökümüdür; temel G/Ç birimleri görünmez [B].

### 3.4 NJ ve NX
- 0501: model, IOM, DM ve EM gerçek; DIP 0, program alanı `14` hex, zamanlayıcı `08`, kart türü `04` **kart olmasa da** sabit [Ü W518 s.2-3]. NX'te yalnız model ve CPU birimi sürümü gerçektir; DIP 0, program alanı `14`, zamanlayıcı `08`, kart türü `04` sabittir [Ü W596 s.2-3]. Sabit alanları gösterme.
- 0502: yerleşik portu `FA`, model `NJ-EIP21` olarak verir [Ü W518 s.2-3]. NX'te yok.
- Model metninin NJ/NX'teki tam yazımı okunan belgelerde örneklenmiyor.
- **EtherNet/IP:** kimlik için FINS'ten iyi yol ListIdentity'dir (kapsülleme komutu `0063`, port 44818 [K aphytcomm]); üretici numarası 47, cihaz türü `0C` [T ODVA ürün listesi]. Ürün adı, revizyon ve seri numarası standart Identity nesnesinden gelir [B]; NJ/NX'e ait gerçek yanıt görülmedi. Bu iş EtherNet/IP sürücüsünündür, burada durulur. Durum ve değişkenler yalnız CIP ile okunur [Ü W518 s.1-2].

## 4. Sağlık
### 4.1 0601 CPU UNIT STATUS READ [Ü W342 s.194-196]
İstek verisi yok. Yanıt 28 bayt:

| Kayma | Uzunluk | Alan |
|---|---|---|
| 0 | 2 | bitiş kodu |
| 2 | 1 | durum: bit0 program yürüyor, bit1 flash'a yazıyor, bit2 pil var, bit7 beklemede. Bit 3–6 tanımsız, maskele |
| 3 | 1 | kip: `00` PROGRAM, `02` MONITOR, `04` RUN |
| 4 | 2 | ölümcül hatalar |
| 6 | 2 | ölümcül olmayan hatalar |
| 8 | 2 | MSG bayrakları (0–7, ikinci baytta) |
| 10 | 2 | en ağır hatanın kodu, `0000` yok |
| 12 | 16 | FAL/FALS iletisi, yoksa 16 boşluk |

Bit1 ve bit2 yalnız CS1-H, CJ1-H, CJ1M, CP1H, NSJ ve CS1D'de geçerlidir [Ü]; pil uyarısını bit2'den değil, aşağıdaki bit 4'ten üret.

RunMode [B, alanlardan türetildi]: bit0=1 ve kip `04` → Run; bit0=1 ve `02` → Monitor; bit0=0 ve `00` → Program; bit0=1 ama kip `00` çelişkidir → Unknown, çünkü çalışan makineye durdu denmez; kip `02`/`04` ama bit0=0 → Stop (hata durdurmuş; bit7=1 ise beklemede); başka değer → Unknown.

Ölümcül hatalar, Severity **Fault** (word olarak; A401 ile aynı dizilim [Ü W339 s.433-441; K LF]):

| Bit | Kod | tr | en |
|---|---|---|---|
| 15 | 80F1 | Bellek hatası | Memory error |
| 14 | 80C0–80C7, 80CF | G/Ç veri yolu hatası | I/O bus error |
| 13 | 80E9, 80EA | Birim numarası ya da raf çakışması | Duplicate unit or rack number |
| 12 | 82F0 | İç kartta ölümcül hata | Fatal inner board error |
| 11 | 80E1 | Çok fazla G/Ç noktası | Too many I/O points |
| 10 | 80E0 | G/Ç ayarı hatası | I/O setting error |
| 9 | 80F0 | Program hatası | Program error |
| 8 | 809F | Çevrim süresi aşıldı | Cycle time exceeded |
| 6 | C101–C2FF | Program FALS ile durdurdu (no = kod − C100) | Stopped by FALS in the program |

Ölümcül olmayan hatalar, Severity **Warning** (A402 ile aynı dizilim):

| Bit | Kod | tr | en |
|---|---|---|---|
| 15 | 4101–42FF | Program FAL bildirdi (no = kod − 4100) | FAL raised by the program |
| 14 | 0003, 0010, 0011, 0600–060F | Yedekli çalışma hatası | Duplex error |
| 13 | 008B | Kesme görevi hatası | Interrupt task error |
| 12 | 009A | Temel G/Ç birimi hatası | Basic I/O unit error |
| 10 | 009B | PLC ayarı hatası | PLC setup error |
| 9 | 00E7 | G/Ç tablosu gerçek donanımla uyuşmuyor | I/O verification error |
| 8 | 02F0 | İç kart hatası | Inner board error |
| 7 | 0200–020F | CPU bus birimi hatası (son iki hane birim no) | CPU bus unit error |
| 6 | 0300–035F | Özel G/Ç birimi hatası | Special I/O unit error |
| 5 | 00A0, 00A1 | SYSMAC BUS hatası | SYSMAC BUS error |
| 4 | 00F7 | Pil zayıf ya da yok | Battery low or missing |
| 3 | 0400–040F | CPU bus birimi ayarı hatası | CPU bus unit setting error |
| 2 | 0500–055F | Özel G/Ç birimi ayarı hatası | Special I/O unit setting error |
| 0 | — | Diğer ölümcül olmayan hata | Other non-fatal error |

Bit 11 ve 1 ayrılmıştır. Bit ile hata kodunu eşleştirmem [B]; kodların kendisi [Ü W342 s.207-208], yalnız `80CF` W339 s.539'dan (W342 onu saymaz; CJ2'de ayrıca `80CE` vardır). Ek kodlar: 008A yerleşik analog G/Ç, 00D1/00D2 seçenek kartı, 00F1 flash bellek. Hata kodu yalnız **en ağır** olana aittir; öbür bitleri de ayrı ayrı bildir. Daha ağır bir hata gelince öncekinin kodu kaybolur ama biti açık kalır: bit açıkken ona ait kodların hiçbiri bitmiş sayılmaz [B].

**NJ:** kip ve yürüme durumu gerçek; MONITOR yoktur. İki hata word'ü yalnız `0000` ya da `0001` olur: ölümcül = major fault, öbürü = partial ya da minor fault. Bit tablosunu uygulama; "major fault" / "partial or minor fault" diye tek kayıt üret; ikisi de `0001` olduğundan koda sınıfı eklenir (`0001.major`, `0001.minor`). Pil, flash, ileti ve hata kodu hep 0'dır [Ü W518 s.2-4]. **NX** aynı davranır [Ü W596 s.2-3, 2-4].

### 4.2 0620 CYCLE TIME READ [Ü W342 s.196-197]
İstek verisi **yalnız `01`**. `00` istatistiği sıfırlar, yani yazmadır; izin listesi parametreyi de sınamalıdır. Yanıt 14 bayt: bitiş kodu, ortalama (4), en büyük (4), en küçük (4); birim 0,1 ms; ortalama son 8 çevrimdir. PROGRAM kipinde yürütülemez: 0601'de kip `00` ise hiç gönderme. NJ'de gerçek çevrim değil, birincil görev süresi gelir [Ü W518 s.2-4]; o adla göster. NX'te yok.

### 4.3 0701 CLOCK READ [Ü W342 s.197-198]
Yanıt 9 bayt: bitiş kodu, yıl (2 hane), ay, gün, saat, dakika, saniye (BCD), haftanın günü (`00` pazar). Ölçüm: PLC saati ile sunucu saati farkı. Saat dilimi bilgisi yoktur.

### 4.4 2102 ERROR LOG READ [Ü W342 s.208-210]
İstek: başlangıç kaydı (2, ilk `0000`), adet (2). Yanıt: bitiş kodu, azami kayıt (2, hep 20), saklanan (2), okunan (2), sonra 10'ar bayt: hata kodu 1 (2), hata kodu 2 (2), **dakika, saniye, gün, saat, yıl, ay** (BCD).
- Önce adet 1 ile saklanan sayıyı öğren, sonra tam o kadar iste. Fazla istenirse kayıtlar gelir ama bitiş kodu adres aralığı hatası olur. Başlangıç saklanandan büyükse yalnız bitiş kodu gelir.
- **NJ'de kullanılmaz:** W518 s.2-5 bunu desteklenmez sayar ama bitiş kodu normaldir (`0000`). Boş ya da normal yanıtı "hata yok" diye gösterme; model NJ/NX ise gönderme.

## 5. Değişiklik izi
FINS'te üreticinin tanımladığı bir **program sağlaması okunan belgelerde yoktur. Bu yüzden hiçbir yöntem `Exact` olamaz**; hepsi `Hint`.

| Yöntem | Komut | Neyi yakalar | Aileler |
|---|---|---|---|
| Tarih (ucuz, her turda) | 0101, alan `B3`, adres `005A`, 10 word (A90–A99) | Kullanıcı programının ve parametrelerin son yazılma zamanı | CS1-H, CJ1-H, CJ1M, CS1D [Ü W339 s.442; W394 s.276]. CS1G/H-CPU (-V1) ve CJ1G-CPU eski modellerde **yok** [Ü W394 s.276]. CP1L, CP1H [T]. CJ2 [B] |
| Blok özeti (pahalı, seyrek) | 0306 ve 0201'in tamamı, SHA-256 | İçerik farkı; `parts` = program ve dört parametre alanı | 0306'yı destekleyenler |
| Yazma kaydı (yan bilgi) | 2140 | Ağdan son yazan düğüm, komut ve zaman | CS/CJ/CP; NJ/NX listelerinde yok |

A90–A99 düzeni (BCD, her word'de yüksek bayt / düşük bayt) [Ü W339 s.442]: A90 dakika/saniye · A91 gün/saat · A92 yıl/ay · A93 —/haftanın günü (`00` pazar) · A94–A97 parametreler için aynısı · A98 kullanma · A99 bit 0 UM okuma koruması, bit 1 görev okuma koruması, bit 2 korumalı programa yazma yasağı, bit 3 `.OBJ` yedeği yasağı [Ü W339 s.35-36].
Değer dizgisi: `A90..A93|A94..A97` ham hex. BCD geçersizse ya da hepsi 0 ise bu yöntem yok sayılır. Tarih PLC saatine bağlıdır: saat yanlışsa sıra bozulur, ama değerin değişmesi yine ipucudur [B]. Çevrimiçi düzenlemenin tarihi değiştirip değiştirmediği okunan bölümde yazmıyor.

**2140** [Ü W342 s.210-212]: istek 2102 gibi. Kayıt 12 bayt: ağ, düğüm, birim, kullanılmaz, komut kodu (2), dakika, saniye, gün, saat, yıl, ay (BCD). En çok 20 kayıt; düğüm başına bir kayıt, yenisi eskisinin yerine geçer. Başlangıç saklanandan büyükse 1103; az kayıt varsa normal kod. Yalnız **FINS yazma komutlarını** ve ağdan gelenleri gösterir. Boş kayıt "kimse değiştirmedi" demek değildir.

NJ/NX: FINS ile değişiklik izi yok; `Unsupported`.

## 6. Program okuma
Sıra: 0501 → 0601 → A90–A99 → 0306 döngüsü → dört 0201 döngüsü → A90–A99 yeniden. İki tarih farklıysa yedek tutarsızdır: at ve `Precondition` döndür [B]. RUN'da çalışır, kip değiştirilmez.

### 6.1 0306 PROGRAM AREA READ [Ü W342 s.185-186; K LF, omron_fins]
- İstek: `FFFF`, başlangıç **bayt** adresi (4, dördün katı), bayt sayısı (2, dördün katı, en çok 992 = `03E0`, bit15 = 0).
- Yanıt: bitiş kodu, `FFFF`, başlangıç (4), sayı (2), veri (kayma 10'dan). Sayının bit15'i = program alanının son adresi bu blokta; bit 0–14 = gelen bayt. W342 alana "beginning word" der, ama açıklaması göreli adres ve dördün katı ister; omron_fins adresi okuduğu bayt kadar artırır [K].
- Yanıttaki program no (`FFFF`), başlangıç ve sayı istekle aynı olmalıdır; değilse blok atılır.
- Döngü: `adres += gelen bayt`, bit15 gelene kadar. Kesin üst sınır: 0501'deki program alanı × 2048 bayt + bir blok [B: K word = 2048 bayt]. Sınır aşılır ve bit15 gelmezse, ya da 0 bayt gelirse → Io, **eksik blok saklanmaz**.
- Bit15 kullanılan programın mı, yoksa ayrılmış alanın mı sonunda gelir, belge netleştirmiyor. Bu yüzden boyutu 0501 ile karşılaştırıp eksik ilan etme; yalnız bit15'e güven.
- 992 baytlık yanıt 1014 baytlık FINS çerçevesidir; CP1L'in 1016 sınırına sığar.
- Artifact: `program.bin`, sınıf CompiledApplication, blokların ham birleşimi. Bu bir `.OBJ` dosyası **değildir**: `.OBJ` = adım × 4 + 48 bayt [Ü W394 s.146 dolayı] ve 48 baytlık başlığın içeriği bilinmiyor.

### 6.2 0201 PARAMETER AREA READ [Ü W342 s.181-182]
İstek: alan (2), başlangıç word'ü (2), word sayısı (2, bit15 = 0, en çok 498 = `01F2`). Yanıt: bitiş kodu, alan, başlangıç, sayı (bit15 = alanın son word'ü dahil), veri (kayma 8'den, yüksek bayt önce).

| Alan | İçerik | Word | Artifact |
|---|---|---|---|
| `8010` | PLC Setup | 512 | `plc-setup.bin` |
| `8012` | Kayıtlı G/Ç tablosu | 1280 | `io-table.bin` |
| `8013` | Yönlendirme tabloları | 512 | `routing.bin` |
| `8002` | CPU bus birimi ayarları | 5184 | `cpu-bus-setup.bin` |
| `8000` | Hepsi, `0000`–`1F3F` | 8000 | tek dosya istenirse |

Sınıf Configuration. **NJ/NX'te gönderilmez** (NJ `0000` döner ama komut kullanılamaz); veri uzunluğu ≠ sayı × 2 ise alan saklanmaz. 498 word'lük yanıt tam 1016 bayttır ve CP sınırına oturur. Sayıyı kalan word'e göre kes: 498'den fazlası veriyi 1108, alan dışına taşan istek 1104 ile getirir. Alan **bütünüyle** okunmalıdır; yalnız yönlendirme alanı istisnadır [Ü W342 s.182]. Dört alanın toplamı 7488 word'dür; `8000` içindeki kalan 512 word açıklanmıyor.

### 6.3 Dosya belleği: 2201 ve 2202 (isteğe bağlı)
- **2201** [Ü W342 s.212-215]: disk (2: `8000` kart, `8001` EM), başlangıç (2), adet (2, `0001`–`0014` hex; ikisi de 0 = yalnız disk bilgisi), yol uzunluğu (2, en çok 65; kök için 0 ve yol yok), yol (`\` ile başlar). Yanıt: disk bilgisi 26 bayt (etiket 12, tarih 4, toplam 4, boş 4, dosya sayısı 2), okunan sayı (2, bit15 = son dosya dahil), 22'şer bayt kayıt: ad 12, tarih 4, boyut 4, öznitelik 2 (bit0 salt okunur, 1 gizli, 2 sistem, 3 etiket, 4 dizin, 5 arşiv). Tarih bitleri: 31–25 yıl + 1980, 24–21 ay, 20–16 gün, 15–11 saat, 10–5 dakika, 4–0 saniye / 2. Kayıt boyu Wireshark'ta 20'dir; o eski W227 belgesine dayanır, **22 kullan** [Ü W342, K LF].
- **2202** [Ü W342 s.215-216]: disk (2), ad (12), konum (4), uzunluk (2), yol uzunluğu (2), yol. Yanıt: bitiş kodu, dosya boyutu (4), konum (4), uzunluk (2, bit15 = dosyanın sonu; **maskele**), veri (kayma 12'den). Blok 992 bayt [B: 1016 sınırına sığar].
- Dosya adı 12 bayttır: 8 ad + `2E` + 3 uzantı, boşluk (`20`) ile dolar; uzantı yoksa nokta da `20` olur [Ü W342 s.168-169].
- `.OBJ` program, `.STD` parametre dosyasıdır [Ü W394 s.140]. Kartta **zaten varsa** olduğu gibi alınır; CPU'daki programla aynı olduğu iddia edilmez. Kart yoksa 2301/2302 beklenir. PLC'ye dosya yazdırılmaz (220B, 220C yasak).
- NJ'de 2201/2202 yalnız SD kart (`8000`) için çalışır, EM dosya belleği yoktur [Ü W518 s.2-5]; proje yedeği sayılmaz. NX'te yok.

### 6.4 `missing` ve `restorable`
Eksikler (metin olarak bildir): sembol adları, açıklamalar ve düzenlenebilir CX-Programmer projesi; DM/HR/EM değerleri; özel G/Ç birimlerinin DM'deki ayarları [B]; EtherNet/IP veri bağlantıları ve birimlerin kendi belleği [B]; bağlı ekranlar.
`restorable`: **false**. Üretici ters yöndeki komutları (0202, 0307) tanımlar, ama bu ham okumanın tek başına cihazı geri getirdiği denenmedi ve eksikler listesi boş değil.
NJ/NX: program yolu yok → `Unsupported`; Sysmac Studio ya da SD kart yedeği gerekir [B].

## 7. Korumalı cihaz
| Durum | Belirti | Sürücü |
|---|---|---|
| UM okuma koruması (parola) | A99 bit0 = 1. 0306 "Disabled" [Ü W342 s.153]. Beklenen kod **2002**, ikinci aday **2604**; W342 0306 için kodu adıyla yazmıyor | `Protected`. A99'un belgeli olduğu ailelerde (bölüm 5) bit0 = 1 ise 0306'yı gönderme; CP, CJ2 ve CJ3M'de kararı 0306'nın kodu verir |
| "Karta kaydetme ve PLC'den aktarma yasak" ayarı | A99 bit3; 0306 yürütülemez [Ü W342 s.186] | `Protected` |
| Görev okuma koruması | A99 bit1 | 0306'nın sonucu belgede yok. Gönderilir; 2002/2604 → `Protected`, başarı → korumayı yedeğin notuna yaz. İçerik çözülmeye çalışılmaz |
| Parametre alanı | Tabloda UM okuma koruması 0201'i **engellemez** [Ü W342 s.153]. `docs/arastirma` notundaki aksi izlenim buna göre düzeltilmeli | Komut izinlidir, ama program korumalıysa sürücü yedeği bütünüyle `Protected` ile bitirir: programsız dosyalar yedek sanılmasın |
| DIP anahtarı 1, FINS yazma koruması | Yalnız yazmayı engeller (yazma 2102 alır); okuma etkilenmez [Ü W342 s.153-154] | Etkisi yok |
| FINS/TCP IP listesi | TCP hata kodu 22, bağlantı kapanır [Ü W421] | Precondition: "cihaz bu adrese izin vermiyor" |
| Başka cihaz erişim hakkını almış | 3001 [Ü]. İzinli komutların hepsi buna rağmen çalışır [Ü W342 s.153] | Precondition; 0C02 ile hak **alınmaz** |
| NX Packet Filter ya da FINS kapalı | Yanıt yok | Io (zaman aşımı), açıklamada bu olasılık |

Parola hiçbir komutta gönderilmez, sorulmaz, denenmez. NJ'de UM koruması ve FINS yazma koruması yoktur, program zaten okunamaz [Ü W518 s.2-6]. Yani NJ'ye giden yanlış bir yazma ya da kip komutunu cihaz tarafında durduran bir şey yoktur; tek engel izin listesidir. NX701-xx20, NX502 ve NX102'de FINS yazma koruması ayarlanabilir [Ü W596 s.2-8].

## 8. Örnek çerçeveler
Aksi yazılmadıkça UDP yükü. TCP'de önüne `46494e53` + Length (8 + çerçeve boyu) + `00000002` + `00000000` gelir. Elle kurulanlarda istemci düğümü `63`, PLC `c8`, SID `10`.

**8.1 Gerçek kayıt: CP1L-EL20DR-D** [K PCAP]
```
> 46494e530000000c000000000000000000000000   # TCP düğüm alışverişi
< 46494e53000000100000000100000000000000fb000000c8          istemci FB, PLC C8
> 46494e5300000015000000020000000080000200c8000000ef05050100   # 0501, TCP
< 46494e53000000720000000200000000c0000200fbef00c80005050100004350314c2d454c323044522d440000002020202030312e3030000000000030312e3036000000000000000000000000000000000000000000000000010000000000000000000000000000000000010003000a172a1008000000000000
> 800002000000006300ef050100   # 0501, UDP
< c0000200630000c800ef050100004350314c2d454c323044522d440000002020202030312e3030000000000030312e3036000000000000000000000000000000000000000000000000010000000000000000000000000000000000010003000a172a1008000000000000
```
Çözüm: bitiş `0000`, model `CP1L-EL20DR-D`, sürüm `01.00` ve `01.06`, program alanı `000a` = 10 K word, IOM `17`, DM `2a10` = 10768, EM 0, kart yok. TCP isteğinde DA1 = `c8`, SA1 = `00`, SA2 = `ef`, SID = `05`; UDP isteğinde DA1 = `00`, SA1 = `63`, SID = `ef`.

**8.2 Elle kuruldu** (alan düzeni W342; gerçek cihaz yanıtı değildir)
```
> 800002000000006300100601   # 0601: RUN, pil hatası (bitiş 0040, ölümcül olmayan 0010, kod 00F7)
< c0000200630000c8001006010040050400000010000000f720202020202020202020202020202020
> 46494e53000000140000000200000000800002000000006300100601   # aynısı TCP'de
< 46494e53000000300000000200000000c0000200630000c8001006010040050400000010000000f720202020202020202020202020202020
> 80000200000000630010062001   # 0620 01: ortalama 65,0 ms, en büyük 70,0, en küçük 60,0
< c0000200630000c80010062000000000028a000002bc00000258
> 800002000000006300100701   # 0701: 2026-12-29 14:05:30, salı
< c0000200630000c800100701000026122914053002
> 800002000000006300100101b3005a00000a   # 0101 A90-A99: program 2026-12-29 14:05:30, parametre 2026-12-01 09:15:00, UM korumalı
< c0000200630000c80010010100000530291426120002150001092612000200000001
> 800002000000006300100101b30136000002   # 0101 A310-A311: parti 150701 (değerler W394 s.277 örneğinden)
< c0000200630000c800100101000007010015
> 8000020000000063001005020002   # 0502: CPU ve CPU bus birimi 0, son birim dahil
< c0000200630000c80010050200008200434a324d2d43505533322020202020202020202010434a324d2d454950323120202020202020202020
> 800002000000006300100201801001fc0004   # 0201: PLC Setup'ın son 4 word'ü
< c0000200630000c8001002010000801001fc80040000000000000000
> 800002000000006300100306ffff000000000008   # 0306: ilk 8 bayt, sonra son 4 bayt (sayı 8004)
< c0000200630000c8001003060000ffff0000000000080102030405060708
> 800002000000006300100306ffff000000080008
< c0000200630000c8001003060000ffff000000088004090a0b0c
> 800002000000006300100306ffff0000000003e0   # 0306, okuma korumalı (2002 beklentidir, bölüm 7)
< c0000200630000c8001003062002
> 800002000000006300100306ffff0000000003e0   # 0306, NJ (0401 [Ü W518 s.2-2])
< c0000200630000c8001003060401
> 80000200000000630010210200000001   # 2102: bir kayıt, pil hatası
< c0000200630000c800102102000000140001000100f70000053029142612
> 80000200000000630010214000000001   # 2140: düğüm 63, komut 0102
< c0000200630000c8001021400000001400010001006300000102053029142612
> 8000020000000063001022018000000000140000   # 2201: kartın kökü, tek dosya BACKUP.OBJ, 64 bayt, 2026-12-29 14:05
< c0000200630000c80010220100004f4d524f4e202020202020205d9d70a000f0000000e00000000180014241434b555020202e4f424a5d9d70a0000000400020
> 80000200000000630010220280004241434b555020202e4f424a0000000000080000   # 2202: aynı dosyanın ilk 8 baytı
< c0000200630000c8001022020000000000400000000000081122334455667788
```
Benzetici ayrıca şunları üretmeli: SRES bit6/bit7 açık başarı, relay hatası (`8205` + 2 bayt), TCP komut 3 ile hata 20 ve 22, TCP komut 6, parçalı ve birleşik TCP okumaları, yanlış SID'li eski yanıt.
**Uyarı:** `icsnpp-omron-fins` deposundaki öbür kayıtlar (SID `7A`, "AAAA…" dolgulu) yapaydır; gerçek yanıt diye kullanılmasın.

## 9. İzinli komutlar
Denetim MRC, SRC **ve parametre** üzerinde yapılır. DA2 yalnız `00`, DNA yalnız `00`, DA1 ≠ `FF`, ICF = `80`.

| Kod | İzinli biçim | Yan etki |
|---|---|---|
| 0101 | Yalnız alan `B3`, (`005A`,`00`, 10 word) ve (`0136`,`00`, 2 word); giriş ve çıkışlar için alan `F0`, `0000`–`03E7` arası, bir istekte en çok 64 word (bölüm 11) | yok |
| 0201 | Alan `8010`, `8012`, `8013`, `8002` (ya da `8000`) | yok |
| 0306 | `FFFF`, adres ve sayı dördün katı, sayı ≤ 992 | yok |
| 0501 | Tam olarak `00` | yok |
| 0502 | adet 1–25 | yok |
| 0601 | veri yok | yok |
| 0620 | **Tam olarak `01`** | yok (`00` sayaçları sıfırlar: yasak) |
| 0701 | veri yok | yok |
| 2102, 2140 | başlangıç + adet | yok; okuma 2140 kaydına girmez (yalnız yazma komutları girer) [Ü] |
| 2201, 2202 | disk `8000` ya da `8001` | yok |
| TCP komut 0, 2 | 0 bağlantı başına bir kez | Bir bağlantı ve bir düğüm numarası tutar |

Bütün izinli komutlar çevrim sonundaki haberleşme payını kullanır; CP1L-EL/EM'de yoğun trafik çevrim süresini oynatabilir [Ü Omron bilgi bankası]. Bloklar arasında kısa bekleme koy [B].

**En tehlikeli tuzak: eksik RUN çerçevesi makineyi çalıştırır.** 0401 yalnız komut koduyla ya da kod + program numarasıyla gönderilirse CS/CJ/CP CPU'su **MONITOR kipine geçer** [Ü W342 s.189]. NJ aynı eksik çerçevede `0401` hata kodu döner **ama yine de RUN'a geçer** [Ü W518 s.2-3]. Sonuçlar: (1) hata yanıtı "komut etkisizdi" demek değildir; (2) `0401` hem RUN **komutunun** hem "tanımsız komut" **bitiş kodunun** sayısıdır, iki sabiti ayrı türlerde tut; (3) komut kodu asla yanıttan, kullanıcı girdisinden ya da tarama döngüsünden üretilmez; bilinmeyen kod denenmez.

**Asla gönderilmeyecekler** (listede olmayan her kod da engellidir) [Ü W342 s.151-154; yıldızlılar K Wireshark kod adları, 2730 Ü W421]:
- Bellek ve parametre: 0102, 0103, 0105 (yazma, doldurma, taşıma) · 0202, 0203 (parametre yazma, silme) · 0220*, 0221* (veri bağlantı tablosu okuma, yazma).
- Program: 0304*, 0305* (korumayı koyma, kaldırma) · 0307, 0308 (yazma, silme).
- Kip: 0401 RUN · 0402 STOP (veri olsun olmasın programı durdurur) · 0403* sıfırlama · 0702 saat yazma · 0620 `00` çevrim istatistiğini sıfırlama.
- İleti ve hak: 0920 (aynı kod okur ve siler) · 0C01, **0C02** (zorla alma; ağ yazma korumasında bile çalışır), 0C03.
- Günlük: 2101 hata silme · 2103 hata günlüğü silme · 2141 yazma kaydı silme.
- Dosya: 2203 yazma · 2204 biçimleme · 2205 silme · 2206* birim etiketi koyma/silme · 2207 kopyalama · 2208 ad değiştirme · 220A, 220B, 220C bellek/parametre/program ile dosya arası aktarma · 2211* dosya belleğine yazma · 2215 dizin · 2220 bellek kaseti. NJ'de 2203–2208 ve 2215 SD kartta gerçekten çalışır [Ü W518 s.2-5].
- Zorlama ve ad: 2301, 2302 (NJ'de EtherCAT çıkışlarını da etkiler [Ü W518 s.2-5]) · 2601*, 2602*, 2603* (ad koyma, silme, okuma).
- Geçit ve birim: 2803, 2804, 2805 (komutu arkadaki seri cihaza taşır) · 27xx ailesinin tümü; 2730 (FINS/TCP karşı düğümünü değiştirir ve bağlantı kapatır) bunlardandır.
- Ağ sınaması: 0801*, 0802*, 0803* (0803 ağa yayın gönderir).
- Birim adresi: DA2 = `FE`, `10`–`1F`, `20`–`7F`, `E1` olan hiçbir çerçeve. Aynı kodlar haberleşme biriminde başka iş yapar (0403 birimi sıfırlar) [B].
0104 (çoklu okuma) zararsızdır ama gerekmediği için listede değildir.

## 10. Emin olunmayanlar
1. 0306'nın okuma korumasında döndürdüğü kod. 2002 anlamca tam uyuyor, ama W342 komut sayfasında yazmıyor; 2604 ikinci aday. [B]
2. 0306'da bit15'in kullanılan programın mı, bütün alanın mı sonunda geldiği; boş programda ne döndüğü. [B]
3. Program alanı K word × 2048 = bayt üst sınırı. CP1L-EL20 (10) ve CJ2M-CPU32 (20) kapasitesiyle uyuşuyor, belgede formül yok. [B]
4. A90–A97 ve A99'un CP1L/CP1H'de aynı olduğu yalnız arama özetinden [T]; CJ2, CJ3M ve CP2E için kaynak yok [B]. Çevrimiçi düzenlemenin tarihi değiştirip değiştirmediği bilinmiyor.
5. CP1L-EL/EM'in FINS/TCP bağlantı sayısı: katalog metni "2 + 1" okunuyor, bir kılavuz alıntısı "3 kullanıcı + 1 CX-Programmer" diyor [T]. Sürücü tek bağlantı kullanır.
6. CP2E: hangi FINS komutlarını kabul ettiği okunamadı (W614 erişim sınırını aştı). Omron kataloğu CP2E-N için W342'yi gösterir [Ü P145], ama komut başına istisna vermez. CJ2'nin kendi kılavuzları (W473) ve W506, W465, W516 da okunamadı.
7. 0501 sürüm alanındaki ilk metnin birim sürümü olduğu ve ikinci metnin anlamı; tek gerçek kayıt CP1L'den. [B]
8. Hata bitleri ile hata kodlarının eşleştirmesi ve 14. bitin (duplex) kodları. [B]
9. RunMode'da "kip RUN ama bit0 = 0" durumunun Stop sayılması. [B]
10. CP serisinde 1016 sınırına göre blok boyları hesaptır; gerçek CP'de 0306 ve 0201 kaydı görülmedi. [B]
11. NJ/NX'te 0501 model metninin tam biçimi. [B]
12. CJ3M'de FINS/TCP: tablo yerleşimi korunarak yeniden okunduğunda "16 connections" FINS/TCP satırına, "Not possible" ise CJ2M'nin soket hizmeti satırına aittir [Ü P178 ek A-1]. Gerçek cihazda denenmedi.
13. EtherNet/IP kimliği: üretici 47 ve cihaz türü `0C` arama özetinden [T], seri numarası ve ürün adı genel CIP bilgisinden [B].
14. NJ'de 2140, NX1P2'de FINS: belgelerde geçmiyor.
15. 0101 ile A98 dahil 10 word'lük okumanın eski CPU'larda da normal döndüğü. [B]
16. Yıldızlı yasak kodların işi yalnız Wireshark'taki adlarından bilinir; yalnız yasaklamak için kullanılır.
17. NJ'nin 0201 yanıtında `0000`'dan sonra ne geldiği (boş mu, sıfır dolu mu) belgede yazmıyor. [B]
18. Bu denetimde yeniden açılamayan kaynaklar: W472 (CJ2 parti sözcükleri), P150, CP1L kataloğu (1016 bayt; 0201 ve 2202 azami blok hesabı ile tutarlı) ve LF. Bunlara dayanan satırların işareti ilk yazarın okumasıdır.

**Henüz yazılmaması gerekenler:** NJ/NX için 0201, 0306, 2102, 2140, 2201, 2202 · CP2E için 0306, 0201, 220x (gerçek cihaz görülene kadar) · 0920 (aynı kod siler) · 27xx ve birim adresli her istek.

## 11. Giriş ve çıkışlar
2026-12-29'da eklendi; gerçek cihazda denenmedi.

**Adres yazımı.** Kanal ve bit onluktur: `CIO0.00` … `CIO0.15`, sonra `CIO1.00` [Ü W461 s.104]. Bit iki hanelidir; `0.1` hem 01 hem 10 diye okunabileceği için kabul edilmez. `CIO` yazılmasa da olur (`100.07`).

| Aile | Girişler | Çıkışlar | Kaynak |
|---|---|---|---|
| CP1L | CIO 0–99, ilki CPU'nun kendi klemensleri | CIO 100–199, ilki CPU'nun kendi klemensleri | [Ü W461 s.108] |
| CP1H | aynı | aynı | [B]; W450 okunamadı |
| CS, CJ | Raftaki birimin yerine göre CIO 0'dan başlar; ilk kanal 0–999 arasında ayarlanabilir | aynı alan, ayrı bölge yok | [Ü W394 s.305]; CJ2'nin öntanımlı alanı CIO 0–159 [Ü W472 bölüm 1-3-2] |
| CP2E, NJ, NX | okunmaz | okunmaz | CP2E'de komut desteği bilinmiyor (bölüm 1); NJ/NX değişkenleri yalnız CIP ile okunur (bölüm 3.4) |

- CPU'nun kapladığı kanallar: 10, 14 ve 20 noktalı CP1L'de 0 ve 100; 30 ve 40 noktalıda 0–1 ve 100–101; 60 noktalıda 0–2 ve 100–102. Genişleme birimleri takılış sırasıyla sonraki kanalları alır [Ü W461 s.108].
- Klemensi olmayan bitler de okunur. Çıkış kanalının boş üst bitleri programda yardımcı röle olarak kullanılabilir [Ü W461 s.29]; bu yüzden yalnız klemensi olan adresler istenmelidir.
- CS/CJ'de adres, noktanın giriş mi çıkış mı olduğunu söylemez. Sürücü yönü uydurmaz, `Other` verir.
- **Komut:** 0101, alan `F0` = CIO, word, zorlama bilgisiyle. Word başına 4 bayt döner: önce zorlanmış bitler (15–8, 7–0; 1 = zorlanmış), sonra değerler (15–8, 7–0) [Ü W342 s.164-165]. Örnek adres: CIO 10 = `F0 000A 00` [Ü W342 s.168]. Okuma her kipte ve her koruma ayarında çalışır [Ü W342 s.171-172]; zorlamayı koyan ya da kaldıran 2301 ve 2302 gönderilmez.
- Değerler program belleğindendir (`ProcessImage`), klemensin kendisi ölçülmez.
- Okunmayanlar: analog değerler, CJ2M darbe modülünün CIO 2960–2963 kanalları [Ü W472 bölüm 1-3-2], özel G/Ç ve CPU bus birimlerinin alanları.

```
> 800002000000006300100101f00000000001   # elle kuruldu: CIO 0; 0.00 açık, 0.11 açık ve zorlanmış
< c0000200630000c800100101000008000801
```

## Kaynaklar
- **W342-E1-18** (07/2023), CS/CJ/CP/NSJ Communications Commands Reference: https://files.omron.eu/downloads/latest/manual/en/w342_cs_cj_cp_nsj_communications_commands_reference_manual_en.pdf
- **W421-E1-03**, Ethernet Units, Construction of Applications: https://archive.org/download/manualsonline-id-3178efcf-a594-4da9-b947-a945f757c868/
- **W394-E1-16** (12/2018), CS/CJ/NSJ Programming Manual: https://files.omron.eu/downloads/latest/manual/en/w394_cs1_cj1_nsj_series_programmable_controllers_programming_manual_en.pdf
- **W461**, CP1L/CP1E Introduction Manual (bölüm 11): https://files.omron.eu/downloads/latest/manual/en/w461_cp1e_cp1l_getting_started_guide_en.pdf
- **W472** (bölüm 11 için yeniden açıldı): https://files.omron.eu/downloads/latest/manual/en/w472_cj2_cpu_units_hardware_users_manual_en.pdf
- **W339-E1-22**, CS Series Operation Manual · **W472-E1-16**, CJ2 Hardware User's Manual · **P150-E1-02**, CP1E'den CP2E'ye geçiş (files.omron.eu)
- **CP1L kataloğu**, SBCA-CN5-084C (2020, Çince, omron.com.cn)
- **W518-E1-01** (05/2012), NJ FINS Technical Guide: https://assets.omron.com/m/7b1f867d19635636/original/Sysmac-NJ-FINS-Technical-Guide.pdf
- **W596-E1-06** (02/2025), NX FINS Function: https://files.omron.eu/downloads/latest/manual/en/w596_nx-series_-_cpu_unit_fins_function_users_manual_en.pdf
- **P145-E1-07** (09/2019), CP2E kataloğu, "FINS Communications Service Specifications" tablosu (Omron Europe)
- **P178-E1-01**, CJ2M'den CJ3M'ye geçiş: https://files.omron.eu/downloads/latest/manual/en/p178_from_cj2m_to_cj3m_-_replace_guide_replacement_guide_en.pdf
- Omron bilgi bankası, CP1L-EL/EM Ethernet başarımı (2012): https://automation-knowledge-base.omron.eu/support/solutions/articles/103000352729-cp1l-el-em-built-in-ethernet-performance
- **PCAP**: cisagov/icsnpp-omron-fins, `testing/traces/omron_test.pcap` (BSD-3-Clause): https://github.com/cisagov/icsnpp-omron-fins
- **LF**: libfins, işleme 2525b9b (MIT, arşivlendi): https://github.com/lammertb/libfins
- Yalnız okundu, kod alınmaz: Wireshark `packet-omron-fins.c` (GPL-2.0-or-later), Nmap `omron-info.nse` (Nmap lisansı), aphyt/omron_fins ve aphyt/aphytcomm (GPL-2.0)
- Arama özeti [T]: ODVA ürün listesi (marketplace.odva.org, NJ Series Controller ve NX1P2), manualslib/manualshive CP1L ve CP1H sayfaları
