# SLMP / MC protokolü 3E (MELSEC Q, L, iQ-R, iQ-F) ve MELSEC/GOT FTP sunucuları

Denetim: 2026-12-29, ikinci okuma. Çerçeve düzeni, komutlar, model kodları, dosya kayıtları SLMP (L) ile, istek biçimleri ayrıca MCP (AB) ile; bitiş kodları ve FTP Q-ETH, L-ETH, R-ETH, FX5-SLMP, FX5-ETH ile; SM/SD numaraları Q-HW, FARK, FX5-APP, R-WIN ile karşılaştırıldı; bölüm 4'teki bütün uzunluk alanları yeniden hesaplandı. Belgelerin PDF metni kullanıldı, sayfa görüntüsü ve gerçek cihaz kullanılmadı. SSS sayfaları, GOT2, GOT3 ve pymcprotocol yeniden açılmadı.

Hedef: MELSEC Q, L, iQ-R ve FX5 için yalnız okuyan sürücü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir.

İşaretler: **[Ü]** üretici belgesi okundu · **[K]** çalışan bir uygulamanın kaynak kodu okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim ya da çıkarımım.
Kısaltmalar (künyeler sonda): **SLMP** başvuru kılavuzu · **FX5-SLMP**, **FX5-ETH**, **FX5-APP** · **Q-ETH**, **Q-FUNC**, **Q-HW** · **L-ETH** · **R-ETH** (eski baskı C) · **R-WIN** (iQ-R'nin MELSECWinCPU'su, RnCPU değil) · **FARK** (Q → iQ-R fark bülteni) · **MCP** (MC protokolü kılavuzu) · **GOT1**, **GOT2**, **GOT3**.
Uyarı: PDF tabloları düz metinden okundu. Satırı komşusuna kaymış olabilecek yerler ayrıca yazıldı. Sayılar aksi yazılmadıkça onaltılıktır; SM ve SD numaraları ondalıktır.

## 1. Kapsam
| Aile ve bağlantı noktası | 0101 | 0401 SM/SD | Dosya komutları 1810–182A | FTP ile program |
|---|---|---|---|---|
| Q yerleşik Ethernet (QnUDE(H), QnUDV, QnUDPV) | listede yok | var | listede yok | var, FTP açıksa |
| L yerleşik Ethernet | listede yok | var | listede yok | var, FTP açıksa |
| Q/L, Ethernet modülü üzerinden (QJ71E71-100, LJ71E71-100) | var | var | var (0000) | bu not kapsamıyor |
| iQ-R (CPU yerleşik, RnENCPU, RJ71EN71) | var | var | var (0040) | **.PRG ve .PFB veri belleğinden okunamıyor** |
| iQ-F FX5S/UJ/U/UC | var | var | **yok** | **yok** (yalnız SD kart) |

Kaynaklar: Q [Ü Q-ETH s.54; Mitsubishi SSS 22608], L [Ü L-ETH s.38; SSS 22726], E71 [Ü SLMP s.33-34; MCP], iQ-R [Ü R-ETH s.26-27, 101], FX5 [Ü FX5-SLMP; FX5-ETH s.136-147].

- **Q/L yerleşik kapının tam komut listesi** 0401, 1401, 0403, 1402, 0801, 0802, 1630, 1631'dir [Ü Q-ETH s.54, L-ETH s.38]. 0406 için C059 döndüğü ayrıca yazılı [Ü SSS 22608]. 0101 ve 1810–182A için de C059 beklenir; bu listeden çıkarımdır [B].
- Q/L yerleşik kapısından yalnız bağlanılan CPU'ya erişilir [Ü Q-ETH]. 1E, 4E çerçeveleri: L yerleşik kapıda yok [Ü SSS 22731/22732]; Q'da 4E yalnız QnUDV/UDPV ve seri numarasının ilk beş hanesi 18052 ve üstü [Ü Q-ETH Ek 3; eski baskı L "4E yok" der]; FX5'te 4E yok [Ü FX5-SLMP]. **Sürücü yalnız 3E ikili kullanır.**
- FX3, A, QnA ve MX Controller bu notun dışındadır.

**Kapı ve bağlantı sayısı**

| Aile | Kapı | Bağlantı |
|---|---|---|
| Q, L | Varsayılan MC kapısı yok; projede verilir: 1025–4999 ya da 5010–65534. 5000–5009 sistemindir | Toplam 16 (soket ve MELSOFT ile ortak), ayrıca 1 FTP [Ü Q-ETH, L-ETH] |
| iQ-R | Bağlantı ayarı gerektirmeden kendiliğinden açılan **UDP** kapısı: CPU 5005, RJ71EN71 5000 [Ü R-ETH s.25, 229]. TCP kapısı projede verilir | Projede açılan bağlantı kadar |
| FX5 | Varsayılan yok; projede verilir. 5549–5569 sistemindir [Ü FX5-ETH] | Toplam 8, FTP ayrı; FX5-ENET 32 [Ü FX5-ETH] |

**Onaltılık tuzağı:** GX Works2'nin "Open Setting" penceresi kapıyı onaltılık gösterir, `1000H` = 4096 [Ü L-ETH s.37, 68]; "Ethernet Conf." penceresi ondalıktır. Sürücü ondalık bekler ve yardım metni bunu söyler.

Sürücü kapıyı kullanıcıdan almalı, 5000/5005/5007'yi kendiliğinden denememelidir: 5006 ve 5007 MELSOFT'undur, SLMP konuşmaz [Ü Q-ETH, R-ETH].

**Cihazda açılması gerekenler**
- Q/L: PLC Parameter > Built-in Ethernet Port > Open Setting içinde "MC Protocol", kapı numarası, "Binary Code". Çalışırken yazma izni ("Enable online change") **kapalı kalmalı**. Ayar, CPU sıfırlanınca ya da yeniden enerjilenince geçerlidir [Ü Q-ETH, L-ETH].
- iQ-R, FX5: External Device Configuration içine "SLMP Connection Module"; veri kodu "Binary"; çalışırken yazma "Disable All (SLMP)" [Ü R-ETH, FX5-ETH].
- FTP ayrı ayardır ve varsayılan olarak kapalıdır [Ü R-ETH, FX5-ETH].

**Yük.** SLMP istekleri CPU'nun END işleminde yanıtlanır, tarama süresini uzatır [Ü SLMP, Q-ETH]. FX5'te yanıt gelmeden yeni istek gönderilmez [Ü FX5-SLMP]; Q'da UDP üzerinden erken gelen istek atılır [Ü Q-ETH]. Öneri [B]: cihaz başına tek bağlantı, sırayla istek, okuma aralığı en az 1 s.

## 2. Çerçeve
Çok baytlı bütün alanlar **küçük uç önce** gider. Dayanak: [Ü SLMP s.17-28; Ü FX5-SLMP s.17-22]; aynı düzen pymcprotocol'de [K, MIT].

### 2.1 İstek (3E ikili)
| Ofset | Uzunluk | Alan | Değer |
|---|---|---|---|
| 0 | 2 | Alt başlık | `50 00` |
| 2 | 1 | Ağ no | `00` |
| 3 | 1 | İstasyon no | `FF` |
| 4 | 2 | Modül G/Ç no | `FF 03` (03FF: bağlanılan CPU) |
| 6 | 1 | Çoklu bırakma istasyonu | `00` |
| 7 | 2 | İstek veri uzunluğu | Ofset 9'dan sona kadar bayt sayısı |
| 9 | 2 | İzleme süresi | 250 ms birimi; `10 00` = 4 s. `00 00` = sınırsız bekleme, **kullanılmaz**. Kendi istasyonu için önerilen 0001–0028. **Q yerleşik kapısı bu alanı dikkate almaz** [Ü Q-ETH s.59]; sürücünün kendi zaman aşımı her ailede şarttır |
| 11 | 2 | Komut | ör. 0401 → `01 04` |
| 13 | 2 | Alt komut | ör. `00 00` |
| 15 | n | Veri | komuta göre |

### 2.2 Başarılı yanıt
| Ofset | Uzunluk | Alan | Değer |
|---|---|---|---|
| 0 | 2 | Alt başlık | `D0 00` |
| 2 | 5 | Erişim yolu | istekteki değerler |
| 7 | 2 | Yanıt veri uzunluğu | Ofset 9'dan sona kadar (bitiş kodu dahil) |
| 9 | 2 | Bitiş kodu | `00 00` |
| 11 | n | Veri | komuta göre |

### 2.3 Hatalı yanıt
| Ofset | Uzunluk | Alan |
|---|---|---|
| 0–8 | 9 | 2.2 ile aynı; uzunluk `0B 00` |
| 9 | 2 | Bitiş kodu (0'dan farklı) |
| 11 | 1+1+2+1 | Yanıtı veren istasyonun ağ, istasyon, modül G/Ç ve çoklu bırakma alanları |
| 16 | 2+2 | Hataya yol açan komut ve alt komut |

Okuma kuralı [B]: önce 9 bayt oku, `D0 00` değilse `Protocol`; uzunluk 2'den küçükse ya da beklenen en büyük boyu aşarsa `Protocol`; sonra tam o kadar bayt oku. 3E'de istek numarası yoktur; zaman aşımından sonra geç gelen yanıt sonraki isteğe karışabilir, bu yüzden **zaman aşımında bağlantı kapatılır**.

### 2.4 Bitiş kodları
| Kod | Anlam | Sürücü sonucu [B] |
|---|---|---|
| 0050 (Q) | Alt başlık ya da komut türü tanınmadı | `Protocol` |
| 0055 (Q, L) | Çalışırken yazma kapalıyken yazma istendi. Okuyan sürücü bunu görürse **yanlış komut göndermiştir** | `Protocol`, günlüğe hata |
| C050 | ASCII veri ikiliye çevrilemedi | `Precondition` (veri kodu ayarı) |
| C051–C054 | Okuma noktası sayısı sınır dışı | `Protocol` |
| C056; 4031 (CPU) | En büyük adres aşıldı; aygıt numarası yok ya da sınır dışı [Ü Q-ETH s.211-212] | `Unsupported`: istenen klemens bu CPU'da yok |
| C059 | Komut ya da alt komut hatalı veya desteklenmiyor | `Unsupported` |
| C057, C058 | İstek uzunluğu ile içerik uyuşmuyor | `Protocol` |
| C05A (iQ-R), C05B | CPU bu aygıtı okuyamıyor | `Unsupported` |
| C05D | İzleme kaydı yok (0802); bu sürücüde beklenmez | `Protocol` |
| C05C, C060, C061 | İstek içeriği ya da uzunluğu hatalı | `Protocol` |
| C05E (iQ-R) | Hedef, izleme süresinde yanıtlamadı | `Timeout` |
| C05F | İstek bu hedefte yürütülemez | `Unsupported` |
| C070–C075 | Aygıt genişletmesi, etiket erişimi ya da istek içeriği hatalı | `Protocol` |
| C0D8 | Blok sayısı sınır dışı | `Protocol` |
| C06F | Veri kodu uyuşmuyor. **Yanıt gelmez**, yalnız cihazın hata geçmişine yazılır | belirtisi `Timeout` |
| C200, C201, C202–C205, C208, C810–C816 | Uzak parola, bölüm 6 | `Protected` |
| 4000–4FFF | CPU'nun kendi algıladığı hata (dosya, kip, parola) | aşağıda ve bölüm 6 |

[Ü Q-ETH bölüm 5 (s.63 dolayı); R-ETH bölüm 3.5]. Q ve L'de "RUN'da yazma kapalı" kodu **0055**'tir [Ü Q-ETH s.62, L-ETH bölüm 5.1.4]; **C055** yalnız iQ-R'dedir ve dosya veri boyunun sınır dışı olduğunu söyler [Ü R-ETH]. İkisi karıştırılmamalıdır. C207 (dosya adı uzun) parola kodu değildir.
Dosya ve kip kodları: 4004 sistem koruması, 4005 veri çok büyük, 4010 CPU RUN'da, 4021 sürücü yok, 4022 dosya yok, 4024 kullanıcıya kapalı dosya, 4025 dosya başka istekte, 4027 aralık dosyayı aşıyor [Ü Q-HW Ek]; FX5 kılavuzunda 4013 STOP değil, 413B eşzamanlı erişim, 41C5 dosya yok, 41D8 dosya kullanımda, 41FE SD kart yok [Ü FX5-APP Ek 3].
**4A00–4A03 ve 4B00–4B04 parola değil, yönlendirme ve hedef hatasıdır** [Ü Q-HW Ek, R-WIN s.255-256]. Görev metnindeki "0x4A.. = parola" varsayımı belgelerle uyuşmuyor.

### 2.5 0401 aygıt okuma
| Alt komut | Birim | Adres | Aygıt kodu | Kullanılacağı yer |
|---|---|---|---|---|
| 0000 | kelime | 3 bayt | 1 bayt | Q, L, FX5; iQ-R'de uyumluluk için geçerli |
| 0001 | bit | 3 bayt | 1 bayt | aynı |
| 0002 | kelime | 4 bayt | 2 bayt | yalnız iQ-R ve iQ-L |
| 0003 | bit | 4 bayt | 2 bayt | yalnız iQ-R ve iQ-L |

Veri: baş adres, aygıt kodu, nokta sayısı (2 bayt) [Ü SLMP s.34-49]. FX5 listesinde 0002/0003 yok [Ü FX5-SLMP]. 0080–0083 ayrı biçimdir, kullanılmaz.
- Aygıt kodları: **SM 91, SD A9**, M 90, D A8, X 9C, Y 9D, B A0, W B4, R AF, ZR B0 [Ü SLMP]. İki baytlı biçimde `91 00`, `A9 00`. Sürücü yalnız SM, SD, X ve Y okur (X ve Y: bölüm 3.9).
- Sınır: kelime 960; bit 7168, FX5'te 3584 [Ü SLMP, FX5-SLMP].
- Kelime yanıtı: nokta başına 2 bayt. Bit yanıtı: bayt başına iki nokta, **ilk nokta üst yarım bayt**; tek sayıda noktada son yarım bayt 0. Bit aygıtı kelimeyle okunursa kelimenin en düşük biti baş adrestir [Ü SLMP s.47-49].

**Karar önerisi [B]:** dört ailede de 0000/0001 ile okuyun. SM ve SD numaraları 3 bayta sığar, iQ-R bu biçimi kabul eder; böylece sürücü ve izin listesi tek biçim taşır.

## 3. İşlevler

### 3.1 Kimlik
**0101, alt komut 0000, veri yok.** Yanıt 18 bayt: 16 bayt ASCII ad (sağı boşluk) + 2 bayt model kodu [Ü SLMP s.137-140; FX5-SLMP s.109-111]. Üretici, modeli addan değil koddan ayırmayı söyler.

| Alan | Kaynak | Durum |
|---|---|---|
| vendor | sabit "Mitsubishi Electric" | |
| model, order_code | 0101 adı ve kodu | FX5'te ad tam sipariş kodudur (`FX5U-32MR/ES`); Q/L/iQ-R'de CPU tipidir |
| serial | — | **SLMP ile okunamıyor**; okunan belgelerde yok. Boş bırakılır |
| firmware | iQ-R SD160 | Yalnız R-WIN'de üretici belgesi var [Ü R-WIN s.286]; RnCPU için [T]. `extra` içinde "doğrulanmadı" diye verilebilir. Q/L: bulunamadı. FX5 SD8001 tip ve sürüm taşır, biçimi okunan belgede açıklanmıyor [Ü FX5-APP] |
| hardware, name | — | bulunamadı, boş |

Q/L yerleşik kapıda 0101 C059 dönerse kimlik "MELSEC Q/L, model bilinmiyor" kalır; hata sayılmaz, sağlık okunur. iQ-R'ye iQ-R uyumlu olmayan bir istasyon üzerinden erişilirse ad `RCPU`, kod 0360 gelir [Ü SLMP s.139-140].

**Model kodları** [Ü SLMP s.138-139]. Bilinmeyen kod hata değildir; ad olduğu gibi gösterilir.

| Aile | Kodlar |
|---|---|
| Q temel, yüksek başarım | Q00J 250, Q00 251, Q01 252, Q02/Q02H/Q02PH 41, Q06H/PH 42, Q12H/PH 43, Q25H/PH 44, Q12PRH 4B, Q25PRH 4C, QS001 230 |
| Q evrensel | Q00UJ 260, Q00U 261, Q01U 262, Q02U 263, Q03UD(E) 268, Q04UD(E)H 269, Q06UD(E)H 26A, Q10UD(E)H 266, Q13UD(E)H 26B, Q20UD(E)H 267, Q26UD(E)H 26C, Q50UDEH 26D, Q100UDEH 26E |
| Q yüksek hızlı evrensel ve proses | Q03UDV 366, Q04UDV/UDPV 367, Q06UDV/UDPV 368, Q13UDV/UDPV 36A, Q26UDV/UDPV 36C |
| L | L02S(-P) 543, L02(-P) 541, L06(-P) 544, L26(-P) 545, L26-BT/PBT 542 |
| iQ-L | L04H 48C0, L08H 48C1, L16H 48C2, L32H 48C3 |
| iQ-R | R00 48A0, R01 48A1, R02 48A2; R04/08/16/32/120: 4800–4804; EN: 4805–4809; R08/16/32/120P: 4841–4844; PSF: 4851–4854; SF: 4891–4894; R12CCPU-V 4820 |
| FX5U (32M/64M/80M sırasıyla) | R/ES 4A21, 4A23, 4A24 · T/ES 4A29, 4A2B, 4A2C · T/ESS 4A31, 4A33, 4A34 · R/DS 4A41, 4A43, 4A44 · T/DS 4A49, 4A4B, 4A4C · T/DSS 4A51, 4A53, 4A54 |
| FX5UC | 32MT/D 4A91, 64MT/D 4A92, 96MT/D 4A93, 32MT/DSS 4A99, 64MT/DSS 4A9A, 96MT/DSS 4A9B, 32MR/DS-TS 4AA9, 32MT/DS-TS 4AB1, 32MT/DSS-TS 4AB9 |
| FX5UJ (24M/40M/60M) | R/ES 4B0D–4B0F · T/ES 4B14–4B16 · T/ESS 4B1B–4B1D |
| FX5S (30M/40M/60M/80M) | R/ES 4B4E–4B51 · T/ES 4B55–4B58 (4B58 belgede "80MT/ESS" basılı, büyük olasılıkla T/ES [B]) · T/ESS 4B5C–4B5F |

FX5 kodları [Ü FX5-SLMP s.110].

### 3.2 Sağlık: çalışma durumu
| Kaynak | Q, L | FX5 | iQ-R |
|---|---|---|---|
| SM203 STOP teması, SM204 PAUSE teması | Q [Ü Q-HW böl. 11]; L [T] | [Ü FX5-APP s.224] | [T osdes tablosu]; RnCPU belgesi okunamadı |
| SD203 | b0–3: 0 RUN, 1 STEP-RUN, 2 STOP, 3 PAUSE; b4–7 neden [Ü Q-HW böl. 11] | **"b0 RUN, b2 STOP, b3 PAUSE" diye basılı** [Ü FX5-APP s.244] | Numara ve ad aynı [Ü FARK s.20]; değerler yalnız [T] |
| SM8000 | — | RUN'da açık [Ü FX5-APP s.233] | — |
| SM400 "Always ON" | Q [Ü Q-HW böl. 11]; L [T osdes] | [Ü FX5-APP s.224] | [Ü R-ETH s.79, program örneği] |

- STOP/PAUSE nedeni (Q, b4–7): 0 anahtar, 1 uzak temas, 2 uzaktan işlem, 3 programdaki komut, 4 hata [Ü Q-HW]. L için aynı düzen [T].
- **Kural (Q, L, FX5):** SM203 ve SM204'ü bit olarak okuyun. SM203=1 → `Stop`; SM204=1 → `Pause`; ikisi 0 → `Run`; ikisi 1 → `Unknown`. İkinci kaynak çelişirse `Unknown`: Q ve L'de SD203 (0 ve 1 `Run`, 2 `Stop`, 3 `Pause`), FX5'te SM8000. Böylece FX5'teki SD203 belirsizliğine bağımlı kalınmaz.
- **`Run` yalnız sıfırlardan çıkarılmaz [B].** SM203=0, SM204=0 ve SD203=0, bu numaraları başka anlamda kullanan bir cihazın yanıtı da olabilir. Bu yüzden dört ailede de `Run` için SM400'ün açık olması aranır; kapalıysa `Unknown`. SM400 aynı istekle okunur.
- **iQ-R:** SD203'ün düşük dört biti 0, 2, 3 ise `Run`, `Stop`, `Pause`; kanıt `unverified`. SM203/SM204 topluluk tablosunda iQ-R için de vardır [T]; ikisi SD203 ile çelişirse `Unknown`. 1 (STEP-RUN) iQ-R için hiçbir kaynakta yok: `Unknown`. R-WIN'de aynı numara program durumunu değil Y çıkış durumunu taşır [Ü R-WIN s.286]; model R102WCPU ya da R12CCPU ise `Unknown`.
- STEP-RUN → `Run` ve `extra` notu. `Monitor`, `Program`, `Startup` bu ailelerde karşılıksızdır [B].
- Anahtar: SD200, Q'da b0–3: 0 RUN, 1 STOP, 2 L.CLR [Ü Q-HW]; FX5'te 0 RUN, 1 STOP [Ü FX5-APP s.244].

### 3.3 Sağlık: hata, zaman, pil, tarama süresi
| Bilgi | Q (L [T]) | iQ-R | FX5 |
|---|---|---|---|
| Son tanılama hatası | SD0; belgede **ondalık** kod | SD0 | SD0, onaltılık |
| Hata zamanı | SD1–SD3 BCD: SD1 yıl(2 hane)·ay, SD2 gün·saat, SD3 dakika·saniye | SD1–SD7 ikili sayı: yıl(4 hane), ay, gün, saat, dk, sn, haftanın günü | iQ-R ile aynı |
| Süren hatalar | — | SD10–SD25, en çok 16 kod | SD10–SD25, en çok 16 kod |
| Hata bayrağı | SM0 (uyarıcı dahil), SM1 (uyarıcı hariç) | SM0 | SM0, SM1 |
| Pil | SM51 mandallı, SM52 anlık; ayrıntı SD51/SD52, b0 CPU pili | SM51, SM52 [T]; **SD51/SD52 yok** | SM51 mandallı, SM52 anlık |
| Tarama süresi (ms / µs) | şimdiki SD520/521, en az SD524/525, en çok SD526/527 | şimdiki SD520/521, **en az SD522/523, en çok SD524/525** | iQ-R ile aynı |

Q [Ü Q-HW böl. 11; QnUDV numaraları FARK s.20-21; Q-FUNC]; iQ-R numaraları [Ü FARK s.20-21], biçimleri [Ü R-WIN s.281, akraba CPU]; FX5 [Ü FX5-APP s.224, 240-245].

- BCD örneği: Ekim 1995 → SD1 = 9510; 25'i saat 10 → SD2 = 2510; 35 dk 48 sn → SD3 = 3548 [Ü Q-HW].
- **SM0, SM1 ve SD0 arıza geçince silinmez**, biri hatayı silene kadar kalır [Ü Q-HW]. Metin "son kaydedilen hata" demelidir. Silindikten sonra SD0 durabilir; o zaman kod `SD0 = …` biçiminde Info olur, yoksa uyarı hiç bitmez. Süren arıza için iQ-R/FX5'te SD10–SD25, pil için SM52 esas alınır.
- Bilinen kodlar: Q 1600 (ondalık) pil hatası, CPU çalışmayı sürdürür [Ü Q-HW]. FX5: 1080 veri belleği yazma sayısı, 1090 pil, 1130 IP çakışması, 1800 uyarıcı açık, 1810/1811 işlem hatası, 1900 sabit tarama aşımı, 2120/2121 bellek kartı [Ü FX5-APP Ek 3]. Diğer kodlar numarasıyla ve "üretici kılavuzuna bakın" metniyle verilir.
- Önem: FX5 hataları "durduran" ve "sürdüren" diye ayırır [Ü FX5-APP]; bazı kodların davranışı parametreyle değişir [Ü]. Öneri [B]: CPU `Stop` ve SD0≠0 → `Fault`; CPU `Run` ve SM0=1 → `Warning`; SM52=1 → `Warning`; yalnız SM51=1 → `Info`.
- **Saat okunabilir sayılmaz.** SD210… yalnız SM213 (saat okuma isteği) açıkken tazelenir [Ü Q-HW böl. 11; FX5-APP s.46-47]. SM213'ü açmak yazmadır ve yasaktır. Sürücü SM213'ü okur: 1 ise saat verilir, 0 ise "saat bilinmiyor". Biçim: Q'da SD210–SD213 BCD (yıl·ay, gün·saat, dk·sn, yüzyıl·haftanın günü) [Ü Q-HW, Q-FUNC s.125]; FX5'te SD210–SD216 yıl, ay, gün, saat, dk, sn, haftanın günü [Ü FX5-APP]; iQ-R'de aynı numaralar [Ü FARK].

### 3.4 Değişiklik izi
Okunan hiçbir belgede SLMP ya da FTP ile alınabilen **program sağlama toplamı yoktur; `Exact` üretilemez**. En çok `Hint`:

| Aile | Kaynak | `parts` |
|---|---|---|
| Q, L | FTP `dir` (sürücü 0, 4, varsa 2) | dosya başına ad, boy, tarih, saat |
| Q, L (Ethernet modülü üzerinden) | 1810/0000, sürücü 0 ve 4. **SLMP sürücüsü bunu kullanır**; yerleşik kapı C059 verdiği için orada `Unsupported` | aynı |
| iQ-R | 1810/0040, sürücü 4, `$MELPRJ$` | dosya başına ad, boy, tarih, saat |
| FX5 | **yok, burada durulur** | — |

Dosya tarihi 1826 komutuyla değiştirilebildiği için [Ü SLMP s.186] aynı iz "değişmedi" kanıtı değildir. Yedek alındıysa dosya içeriklerinin SHA-256 özeti ayrıca saklanır. FTP `dir` satır biçimi okunan belgelerde yok; ayrıştırıcı tanımadığı satırı ham saklamalıdır.

### 3.5 Program okuma: FTP, Q ve L (önerilen yol)
[Ü Q-ETH s.141-160; L-ETH s.120-135]
- Kontrol TCP 21, veri TCP 20; **aynı anda tek istemci**. Bağlıyken mühendis FTP kullanamaz; iş biter bitmez kapatın.
- Varsayılan kullanıcı/parola: QnUDV, QnUDPV ve L `MELSEC`/`MELSEC`; QnUDE(H) `QNUDECPU`/`QNUDECPU`. Sürücü bunları **kendiliğinden denemez**; kullanıcı girer.
- Yol `0:\MAIN.QPG`. Sürücüler: 0 program belleği, 1 SRAM kart, 2 bellek ya da SD kart, 3 standart RAM, 4 standart ROM. Aktarım her zaman ikilidir.
- Yedek sınıfları: program `*.QPG`; parametre `PARAM.QPA`, `IPARAM.QPA`; açıklama `*.QCD`; ilk değer `*.QDI`; dosya yazmacı `*.QDR`; kaynak bilgisi `SRCINF1M/2M/1I/2I` (`.CAB`; QnUDV/UDPV'de `.C32`); önyükleme `AUTOEXEC.QBT`; günlük ayarı `LOGCOM.QLG`, `LOG01–10.QLG`; `QN.DAT`; `ECPRTCL.QPT`.
- **`00000000.QTM` uzak parola dosyasıdır: alınmaz**, `missing` listesine "gizli bilgi, alınmadı" diye yazılır.
- Blok parolasında "Execution Program Protection" açıksa `get`/`mget` o program için çalışmaz [Ü Q-ETH s.147] → `Protected`, `missing`.
- `quote status` RUN, STOP ya da PAUSE metni verir [Ü Q-ETH s.159]; yanıtın önündeki FTP kodu belgede yok.
- `restorable`: öneri, gerçek cihazda geri yükleme denenene dek `false`.

### 3.6 Program okuma: iQ-R
**FTP** [Ü R-ETH s.98-109]: varsayılan "Not Use"; varsayılan kullanıcı CPU'da `RCPU`, modülde `RJ71EN71`. Sürücü 4'ten okunabilenler: CPU, sistem ve modül parametresi (`.PRM`, `.PPR`), aygıt açıklaması (`.DCM`), geri yükleme bilgisi (`.CAB`), genel dosyalar. **Sürücü 4'teki `.PRG` ve `.PFB` okunamaz; yalnız SD karttan (sürücü 2) okunur.** Tablo eski baskıdan ve düz metinden okundu, satırlar uzantı sırasına göre eşlendi. `.SYP` uzak parola dosyasıdır, zaten okunamaz.
Sonuç: iQ-R'de FTP yedeği eksiktir; `missing` içinde `.PRG`, `.PFB` bulunur, `restorable=false`. Üretici de `$MELPRJ$` içeriğinin yalnız bütün dosyalarla birlikte yedeklenip geri yüklenmesini ister [Ü SLMP s.157].

**SLMP dosya komutları** [Ü SLMP s.146-199]. Kılavuz bazı dosya türlerine SLMP ile erişilemediğini söyler, hangileri olduğunu modül kılavuzuna bırakır (s.151); o kılavuz okunamadı. **`.PRG` dosyasının 1827/1828 ile okunup okunmadığı açık sorudur.** Çalışan açık kaynak örneği de bulunamadı.

| Komut | İstek verisi | Yanıt verisi |
|---|---|---|
| 1810/0040 dizin | `00 00 00 00`, sürücü 2, baş dosya no 4 (1'den), istenen 2 (1–36), yol karakter sayısı 2, yol UTF-16LE | dosya sayısı 2, son dosya no 4, kayıtlar |
| 1827/0040 aç | parola uzunluğu 2 (`00 00` = yok), kip 2, sürücü 2, ad karakter sayısı 2, ad UTF-16LE | dosya işaretçisi 2 |
| 1828/0000 oku | işaretçi 2, ofset 4 (çift sayı), bayt 2 (0–1920) | okunan bayt 2, veri |
| 182A/0000 kapat | işaretçi 2, tür 2 (**yalnız 0**) | yok |

- 1810/0040 kaydı: ad uzunluğu 2, ad UTF-16LE, öznitelik 2, yedek 7, yedek 2, saat 2, tarih 2, yedek 2, boy 4. Kök dışında `.` ve `..` da gelir, atlanır.
- Saat: b15–11 saat, b10–5 dakika, b4–0 saniye/2. Tarih: b15–9 yıl−1980, b8–5 ay, b4–0 gün [Ü SLMP].
- Sonraki sayfa (0040): baş no = son dosya no + 1. Bitiş: MCP s.211'e göre 0040'ta FFFF, 0000'da dosya sayısı 0; SLMP metni ikisini ayırmaz. Sürücü 0040'ta FFFF'yi, dosya numarası taşımayan ya da geriye giden 0'ı bitiş sayar. **0 ile birlikte ileri bir son dosya no gelirse bitiş değildir:** silinmiş dosyalar numara tutar ama listelenmez [Ü SLMP s.162], yani o sayfa yalnız silinmiş dosyalardan oluşuyordur [B]; okuma son no + 1'den sürer. **0040'ta istenenden az kayıt gelmesi bitiş değildir:** uzun adlarda bir yanıta daha az kayıt sığar [Ü SLMP s.162]; orada durmak dosya kaçırır.
- Öznitelik değerleri [Ü SLMP s.163, MCP s.204]: dosya 01 ya da 21 salt okunur, 00 ya da 20 okunur-yazılır; dizin 11 ya da 31 salt okunur, 10 ya da 30 okunur-yazılır. **Başka değer sistem dosyasıdır, ona erişilmez**; yalnız adı listelenir.
- iQ-R sürücüleri: 2 SD kart, 3 aygıt/etiket belleği, 4 veri belleği. Program ve parametreler `$MELPRJ$` klasöründedir [Ü SLMP s.149].
- **Yan etki:** 1827 dosyayı kilitler; kilit 182A'ya ya da CPU sıfırlanana dek sürer [Ü SLMP s.189, 198]. Bağlantı koparsa mühendisin yazması engellenebilir. İlk sürümde 1827, 1828 ve 182A **izin listesine alınmamalıdır**.

### 3.7 Program okuma: Q/L Ethernet modülüyle ve FX5
Q/L: 1810/0000 yanıtı 2 bayt sayı + 32 baytlık kayıtlardır: ad 8, uzantı 3, öznitelik 2, yedek 7, yedek 2, saat 2, tarih 2, yedek 2, boy 4 [Ü SLMP s.165]. **İstek:** `10 18 00 00` · sabit `30 30 30 30` · sürücü 2 · baş dosya no 2 (1'den) · istenen 2 (1–36) · `00 00` [Ü SLMP s.165 ve MCP s.213 aynı örneği basar]. Sonraki sayfa: baş no = önceki baş no + istenen sayı [Ü SLMP s.164]; bitişte sayı 0 döner.
1827/0000 (Q) parola 4 bayt (yoksa dört boşluk), kip 2, sürücü 2, ad uzunluğu 2, ad ASCII 8.3. L'de parola alanı 32 karakterlik olan alt komut 0004'tür; 0000 L'de yalnız dosyada parola yoksa çalışır, 0004 Q'da çalışmaz [Ü MCP s.63, SLMP s.34]. Aynı kilit yan etkisi geçerlidir.
FX5: SLMP'de dosya komutu yok; FTP yalnız SD kartı gösterir [Ü FX5-SLMP; FX5-ETH s.136-147]. **Program yedeği alınamaz: `Unsupported`.** FX5 FTP: varsayılan kapalı, `FXCPU`/`FXCPU`, tek istemci, 900 s boşta kalınca kapanır.

### 3.8 GOT FTP sunucusu
| Konu | GOT1000 [Ü GOT1 böl. 1.3, 6.1] | GOT2000, GOT3000 |
|---|---|---|
| Varsayılan | kapalı, `GOT1000`/`GOT1000` | okunan belgelerde yok |
| İstemci, kapı | 1 istemci, 20/21 | okunan belgelerde yok |
| Okunabilen | CSV, Unicode metin, JPEG, koşullu `.G1` | işlev var [Ü GOT2, GOT3]; dosya listesi okunamadı |
| Okunamayan | `.OUT`, `.FON`, `.INI`, `.G2`, `.PRF` | bilinmiyor |

Sunucu bellek kartındaki alarm geçmişi, reçete, ekran görüntüsü gibi kaynak verileri verir. **GOT proje yedeği FTP ile belgelenmemiştir; sürücü burada durur.** Model, sürüm ve sağlık bilgisi de bu yoldan gelmez. Okunan bültenlerde GOT sunucusu için FTPS geçmiyor; bağlantı şifresiz sayılmalıdır [B].

### 3.9 Giriş ve çıkışlar
Fiziksel girişler **X (9C)**, çıkışlar **Y (9D)** aygıtıdır. 0401/0000 ile, 16 noktalık kelimeler halinde okunur; kelimenin en düşük biti baş adrestir. **Bu iki aygıt izin listesine yalnız okumak için eklendi.** Programın gördüğü değer (proses görüntüsü) okunur, klemensteki gerilim değil [B].

| Aile | Sayım | Aralık | Kaynak |
|---|---|---|---|
| Q | onaltılık: XF'den sonra X10 | X0–X1FFF, Y0–Y1FFF | [Ü Q-ETH s.56, 179] |
| L | onaltılık | X0–X1FFF, Y0–Y1FFF | [Ü L-ETH s.39, 174] |
| iQ-R | onaltılık | X0–X2FFF, Y0–Y2FFF | sayım [Ü SLMP s.35]; aralık CPU kılavuzunun yalnız arama özetinden [T] |
| FX5 | **sekizlik: X7'den sonra X10** | X0–X1777, Y0–Y1777 (1024 nokta) | sayım [Ü FX5-SLMP s.66-67]; aralık [Ü FX5-APP s.95] |

- **FX5'te ikili çerçevedeki numara.** Kural "ikili kodda onaltılık"tır [Ü FX5-SLMP s.67, dipnot 3], yani X20 (sekizlik) = 16 = `10 00 00`. 1E örneği buna uyar: Y100 için `40 00 00 00` (s.123-124). 3E örnekleri ise aynı X20 için `20 00 00`, Y160 için `60 01 00` basar (s.79-80, 86-88). Belge kendisiyle çelişir. Sürücü bu yüzden FX5'te **her zaman 0 numaradan** okur; 0 iki yorumda da aynıdır, sonraki noktalar sırayla gelir: kelimenin alt baytı X20–X27, üst baytı X30–X37'dir [Ü FX5-SLMP s.80]. En çok 64 kelime tutar.
- Q, L ve iQ-R'de baş adres 16'nın katına indirilir. Kelime okumada 16'nın katı olmayan başlangıç hata sayılabilir [Ü Q-ETH s.64, 1E tablosu].
- Sayım aileye bağlı olduğu için sürücü önce 0101 sorar. 0101 C059 dönerse Q/L sayılır. Tanınmayan model kodunda X/Y okunmaz (`Unsupported`), çünkü yanlış sayım yanlış klemensi gösterir.
- Zorlanmış (forced) nokta: SLMP, FX5-SLMP, Q-ETH ve L-ETH metinlerinde bunu bildiren bir alan yok; `forced` boş kalır.
- Analog modüllerin değeri X/Y'de değildir, bu sürücü okumaz.

Kaynak adresleri: SLMP https://dl.mitsubishielectric.com/dl/fa/document/manual/plc/sh080956eng/sh080956engl.pdf · FX5-SLMP https://dl.mitsubishielectric.com/dl/fa/document/manual/plcf/jy997d56001/jy997d56001k.pdf · Q-ETH https://dl.mitsubishielectric.com/dl/fa/document/manual/plc/sh080811eng/sh080811engx.pdf · L-ETH https://dl.mitsubishielectric.com/dl/fa/document/manual/plc/sh080891eng/sh080891engs.pdf · iQ-R aralığı https://manualslib.com/manual/2919238/Mitsubishi-Electric-Melsec-Iq-R-Series.html?page=453

## 4. Örnek çerçeveler
"Basılı" veri bölümü kılavuzdan; başlıkla birleştirilmiş tam çerçeveler ve "elle kuruldu" yazanlar bu not için hesaplandı, uzunluk alanları betikle denetlendi. Gerçek cihaz kaydı değildir.

| No | Ne | Çerçeve | Kaynak |
|---|---|---|---|
| 1 | 0101 istek | `50 00 00 FF FF 03 00 06 00 10 00 01 01 00 00` | veri SLMP s.140; tam çerçeve elle kuruldu |
| 1y | FX5U-32MR/ES | `D0 00 00 FF FF 03 00 14 00 00 00 46 58 35 55 2D 33 32 4D 52 2F 45 53 20 20 20 20 21 4A` | veri FX5-SLMP s.111 |
| 1y | Q02UCPU | `D0 00 00 FF FF 03 00 14 00 00 00 51 30 32 55 43 50 55 20 20 20 20 20 20 20 20 20 63 02` | veri SLMP s.140 |
| 1h | 0101 desteklenmiyor | `D0 00 00 FF FF 03 00 0B 00 59 C0 00 FF FF 03 00 01 01 00 00` | elle kuruldu |
| 2 | SM203, SM204 bit | `50 00 00 FF FF 03 00 0C 00 10 00 01 04 01 00 CB 00 00 91 02 00` | elle kuruldu |
| 2y | STOP | `D0 00 00 FF FF 03 00 03 00 00 00 10` | elle kuruldu |
| 3 | SD0–SD7 | `50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 00 00 00 A9 08 00` | elle kuruldu |
| 3y | Q: 1600, 29.12.2026 07:15:30 | `D0 00 00 FF FF 03 00 12 00 00 00 40 06 12 26 07 29 30 15 00 00 00 00 00 00 00 00` | elle kuruldu |
| 3y | FX5: 1090, 29.12.2026 07:15:30 Salı | `D0 00 00 FF FF 03 00 12 00 00 00 90 10 EA 07 0C 00 1D 00 07 00 0F 00 1E 00 02 00` | elle kuruldu |
| 4 | SD200–SD203 | `50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 C8 00 00 A9 04 00` | elle kuruldu |
| 4y | Q: anahtar RUN, PAUSE, neden uzaktan | `D0 00 00 FF FF 03 00 0A 00 00 00 00 00 00 00 00 00 23 00` | elle kuruldu |
| 5 | SM48–SM63 kelime (pil) | `50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 30 00 00 91 01 00` | elle kuruldu |
| 5y | SM51 ve SM52 açık | `D0 00 00 FF FF 03 00 04 00 00 00 18 00` | elle kuruldu |
| 6 | SD10–SD25 | `50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 0A 00 00 A9 10 00` | elle kuruldu |
| 7 | SD520–SD527 | `50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 08 02 00 A9 08 00` | elle kuruldu |
| 8 | SD200–SD203, iQ-R biçimi | `50 00 00 FF FF 03 00 0E 00 10 00 01 04 02 00 C8 00 00 00 A9 00 04 00` | elle kuruldu |
| 9h | 0401, kapı uzak parolayla kilitli | `D0 00 00 FF FF 03 00 0B 00 01 C2 00 FF FF 03 00 01 04 00 00` | elle kuruldu |
| 10 | 1810, iQ-R, `$MELPRJ$`, 36 dosya | `50 00 00 FF FF 03 00 24 00 10 00 10 18 40 00 00 00 00 00 04 00 01 00 00 00 24 00 08 00 24 00 4D 00 45 00 4C 00 50 00 52 00 4A 00 24 00` | elle kuruldu |

Satır 3y (Q) çözümü: SD0 = 0640 = 1600; SD1 = 2612 (Aralık 2026); SD2 = 2907 (29'u, saat 07); SD3 = 1530 (15 dk 30 sn).

**Basılı veri bölümleri** (komuttan başlar; benzetici sınamasında kullanılabilir)
- Bit okuma M100–M107: `01 04 01 00 64 00 00 90 08 00` → `00 01 00 11` [Ü SLMP s.47-49].
- Kelime okuma M100–M131: `01 04 00 00 64 00 00 90 02 00` → `34 12 02 00` [Ü aynı].
- 1810/0000 isteği (sürücü 0, 1. dosyadan 3 dosya): `10 18 00 00 30 30 30 30 00 00 01 00 03 00 00 00` [Ü SLMP s.165, MCP s.213].
- 1810/0000 kaydı: `41 42 43 44 45 46 47 48 51 50 47 01 00 00 00 00 00 00 00 00 00 00 5D A6 81 3C 00 00 00 04 00 00` → ABCDEFGH.QPG, salt okunur, 1.4.2010 20:50:58, 1024 bayt [Ü SLMP s.165].
- 1810/0040 istek: `10 18 40 00 00 00 00 00 04 00 01 00 00 00 03 00 06 00 53 00 55 00 42 00 44 00 49 00 52 00`; yanıtın başı `03 00 05 00 00 00`; LINE.CSV kaydı `08 00 4C 00 49 00 4E 00 45 00 2E 00 43 00 53 00 56 00 01 00 00 00 00 00 00 00 00 00 00 FA 71 91 47 00 00 00 04 00 00` [Ü SLMP s.168].
- 1828 istek: `28 18 00 00 00 00 00 00 00 00 00 04` → `00 04` + 1024 bayt [Ü SLMP s.194].
- Basılı başlıklar: istek `50 00 00 FF FF 03 00 0C 00 00 00`, hata `D0 00 00 FF FF 03 00 0B 00 51 C0 00 FF FF 03 00` + komut + alt komut [Ü FX5-SLMP s.21-22].
- **Örnek alınmasın:** kılavuzun Q/L için bastığı 1827 örneği yazma kipindedir (`00 01`, s.190), 182A örneği tür 2'dir (`02 00`, s.199). İkisi de bu sürücüde yasaktır.

## 5. İzinli komutlar
Denetim komut **ve** alt komut **ve** parametre düzeyinde yapılır; listede olmayan her şey `Blocked`.

| İzinli | Koşul | Yan etki |
|---|---|---|
| 0101/0000 | veri boş | yok; bir bağlantı ve END işleminde süre kullanır |
| 0401/0000 | aygıt kodu yalnız 91, A9, 9C ya da 9D; veri tam 6 bayt; 1–65 kelime; SM, X, Y'de baş adres 16'nın katı; bitiş SM/SD'de 8511'i, X/Y'de 2FFF'yi aşamaz | aynı |
| 1810/0040 (iQ-R) | sürücü yalnız 4, yol yalnız `$MELPRJ$`, istenen sayı 1–36, sabit baytlar aynen (3.6) | yalnız okur; dosya kilidi yok [B; kılavuz söz etmiyor] |
| 1810/0000 (Q/L, Ethernet modülü) | sürücü yalnız 0 ya da 4, istenen sayı 1–36, sabit baytlar aynen (3.7) | aynı |

İzin listesi sürücünün gönderdiği istekler kadar dardır: 0401/0001 (bit okuma) listede yoktur, çünkü SM203 ve SM204 kelime içinde okunur ve böylece tek istek yeter (SM0–SM415, SM400 dahil). Sıra: 0101 · SM0–SM415 · FX5'te SM8000 · SD200–SD203 · SD0–SD3 (Q/L) ya da SD0–SD25 · SD520–SD527.

| İlk sürümde kapalı, sonra ayrı kararla | Neden |
|---|---|
| 1827/0040 kip 0000, 1828/0000, 182A/0000 tür 0 | dosyayı kilitler, kopan bağlantıda kilit kalabilir |
| 1630 uzak parola açma | oturum durumunu değiştirir, yanlış denemeyi sayaca yazar |
| 0403, 0406, 0601, 0610, 0613, 0619, 041A, 041C, 1811 ve QnA'nın 0201–0206 komutları | okuma ya da yankı, ancak gerek yok; her birinin komşusu yazar |

| Asla gönderilmeyecek komşular | Ne yapar |
|---|---|
| **1401, 1402, 1406, 141A, 141B, 1601, 1613** | aygıt, etiket ya da belleğe yazar. 0401 ile 1401 arasındaki fark tek yarım bayttır |
| **1001, 1002, 1003, 1005, 1006** | uzaktan RUN, STOP, PAUSE, mandal silme, RESET |
| **1820, 1822, 1824, 1825, 1826, 1829** | dosya oluşturur, siler, kopyalar, özniteliğini ya da tarihini değiştirir, yazar |
| **1827 kip 0100; 182A tür 1 ve 2** | yazma için açar; başkasının kilidini kaldırır |
| 1617, 1631 | hatayı siler; kapıyı kilitler |
| 0801, 0802 | izleme kaydı; başka istemcinin kaydını ezebilir |
| 2101 | istenmeden gönderim [Ü MCP] |
| **0808; 1202–1207** (QnA dosya komutları) | dosya kilidini koyar ya da kaldırır; dosya oluşturur, yazar, değiştirir, siler, kopyalar, belleği düzenler [Ü MCP s.64] |
| 0630, 0631; 1610, 1612, 1615, 1618 (seri iletişim modülü) | CPU izlemeyi kaydeder, siler; kullanıcı çerçevesini kaydeder, siler; iletişim kipini değiştirir; gönderim sırasını sıfırlar; genel sinyali sürer [Ü MCP s.64] |

SM50 (hata silme), SM210 (saat yazma) ve SM213 (saat okuma isteği) de yazma gerektirir; yasaktır.

**FTP izin listesi:** `USER`, `PASS`, `TYPE I`, `PWD`, `LIST`, `NLST`, `RETR`, `PORT`/`PASV`, `QUIT`; gerekirse alt komut `status`. RFC 959 karşılıkları [B]; belgeler istemci komutlarını (`get`, `dir`, `ls`) sayar. `CWD` gönderilmez, yol her zaman sürücüyle tam yazılır: Q ve iQ-R listelerinde `cd` yok [Ü Q-ETH s.149-150, R-ETH s.102]. `status` FX5'te yok [Ü FX5-ETH s.142]. **Yasak:** `STOR`, `DELE`, `RNFR`, `RNTO` (put, mput, delete, mdelete, rename) ve alt komutlar `run`, `stop`, `pause`, `pm-write`, `change`, `password-lock`, `password-unlock`, `passwd-rd`, `passwd-wr`, `keyword-set`, `cpuchg` [Ü Q-ETH böl. 9.4, R-ETH s.102-109, FX5-ETH s.142]. `passwd-rd`, `passwd-wr` ve `keyword-set` değişkensiz gönderilince **oturumda tanımlı parolayı gösterir**, bu yüzden okuma gibi görünse de yasaktır. `pause` okunan üç listede yoktur, yine de yasak kalır. FTP'de `quote stop` CPU'yu durdurur; alt komut adı mutlaka beyaz listeden geçmelidir.
Yan etki: FTP oturumu cihazın tek FTP bağlantısını tutar. PASV desteği aileye göre belirsizdir (bölüm 7).

## 6. Korumalı cihaz
| Durum | Belirti | Kaynak |
|---|---|---|
| Kapı uzak parolayla kilitli | Her SLMP isteğine C201; FX5 CPU kodu 4171 | [Ü Q-ETH, R-ETH, FX5-APP] |
| Uzak parola yanlış (yalnız 1630'dan sonra) | C200; iQ-R ve FX5'te C810 | [Ü] |
| Çok sayıda yanlış deneme | iQ-R: C811 1 dk, C812 5 dk, C813 15 dk, C814 ve C815 60 dk bekleme, C816 kilit; FX5: ilk 9 yanlışta C810, onuncuda C815, sonra C816 | [Ü R-ETH s.182-183; FX5-SLMP s.138-139] |
| Başka istasyona parola geçmiyor | C202, C205 | [Ü R-ETH] |
| Uzak parola denetiminde hata; kilidi başka cihaz açmış | C203 (iQ-R); C204 | [Ü R-ETH, Q-ETH, L-ETH, FX5-SLMP] |
| Q/L sürücüsüne (belleğe) konmuş parola | 4026 | [Ü Q-HW Ek] |
| Dosya parolası 32 uyuşmuyor | 4127, 4408 (FX5 kılavuzu) | [Ü FX5-APP Ek 3] |
| Okuma parolası doğrulanmadı | 4401 | [Ü FX5-APP Ek 3] |
| Yazma parolası doğrulanmadı | 4402 | [Ü aynı] |
| Okuma ve yazma parolası birlikte uyuşmuyor | 4403 | [Ü aynı; satır sırasından eşlendi] |
| Güvenlik işlevi devrede, parola doğrulanamıyor | 440E | [Ü aynı; satır sırasından eşlendi] |
| Dosya kalıcı kilitli | 4412 | [Ü aynı; satır sırasından eşlendi] |
| Sistem koruması | 4004 | [Ü Q-HW Ek] |
| FTP: uzak parola kilidi / parola hatası | `555` / `556` ile başlayan yanıt | [Ü FTP bölümleri] |
| Q/L: korumalı program bloğu | FTP `get` başarısız | [Ü Q-ETH s.147] |

Hepsi `Protected` olur; metin hangi korumanın görüldüğünü söyler. Sürücü parola denemez, varsayılan parolayı kullanmaz, aynı isteği yinelemez (deneme sayacı bekleme süresini büyütür). FX5, başarısız uzak parola sayısını SD10320–SD10327'de tutar [Ü FX5-APP].
Sürücü 4400–44FF aralığının tamamını `Protected` saymalıdır; tek tek anlamlar yalnız metin içindir [B]. 44xx ve 41xx kodları FX5 kılavuzundan okundu; iQ-R'de aynı anlama geldikleri varsayımdır [B].

## 7. Emin olunmayanlar
1. **RnCPU'da SD203 değerleri** (0/2/3) üretici belgesinden okunamadı [T]. SM203/SM204'ün iQ-R'de bulunduğu yalnız topluluk tablosundadır [T]. İkinci okumada RnCPU kılavuzu yine açılamadı; `Run`/`Stop` sonucu iQ-R'de `unverified` kalır.
2. **FX5 SD203:** belge "b0, b2, b3" yazar. Değer mi (0, 2, 3), bit mi (1, 4, 8) belli değil. Sürücü SM203/SM204 kullanır.
3. **iQ-R `.PRG`/`.PFB`:** 1827/1828 ile okunup okunmadığı bilinmiyor. FTP tablosu eski baskı C'den; yeni baskıda değişmiş olabilir. Aynı baskı sürücü verilmezse "program belleği (sürücü 4)" der, tabloda program belleği 0'dır.
4. **Q/L yerleşik kapıda 0101 → C059** komut listesinden çıkarımdır. SLMP kılavuzu Q/L CPU'yu erişilebilir modül diye sayar, hangi kapıdan olduğunu orada ayırmaz.
5. **L serisi SM/SD düzeni** (SD1–SD3, SD203, SD210–SD213, tarama süresi) Q ile aynı varsayıldı; dayanak arama özetleri [T]. SM203/SM204 L için ayrıca okunmadı.
6. iQ-R'de SM51, SM52, SD160 ve SD164–SD171 yalnız topluluk tablosunda [T] (SD160 ayrıca R-WIN'de). SD1–SD7 biçimi akraba CPU'nun kılavuzundan.
7. **1810/0040 ikili isteğinin ilk dört baytı:** SLMP (s.158, 168) `00 00 00 00`, MCP (s.211, 215) `30 30 30 30` yazar. Örnek 10 SLMP biçimidir; gerçek cihazda sınanmadan hangisinin kabul edildiği bilinmez. Dizin özniteliği ASCII örnekte 30, ikili örnekte 03 basılıdır; 03 büyük olasılıkla baskı hatasıdır, dosya/dizin ayrımı yalnız ona dayandırılmasın.
8. SD51/SD52'de b0 dışındaki bitlerin sırası (kart A/B pilleri) düzleşmiş bir şekilden okundu; kullanılmasın.
9. 4000–4FFF kodları 2002 baskılı Q kılavuzundan; QnU ve L için aynı oldukları varsayıldı. FX5'in 41xx ve 44xx satırları düz metinde karışıktır, kod ile anlam sıra ile eşlendi.
10. FTP `dir` satır biçimi, `quote status` yanıtının FTP kodu ve 555/556 metninin tam yazımı doğrulanmadı.
11. PASV: bir GOT bülteni iQ-F'ye bağlanırken PASV, uzak parola ve yazmanın desteklenmediğini söyler; sınır GOT'tan mı FX5'ten mi geliyor belli değil. Q, L, iQ-R kılavuzlarında açık bir PASV ifadesi bulunamadı. İstemci iki kipi de desteklemeli.
12. GOT1000 kılavuzu `.G1` için aynı sayfada hem "koşullu okunur" hem "okunmaz" der. GOT2000/3000 ekran tasarım kılavuzları okunamadı; bu diziler için dosya listesi, varsayılan kullanıcı ve bağlantı sayısı bilinmiyor.
13. **FX5'te X/Y numarasının ikili yazımı** kılavuzda çelişkilidir (3.9). Sürücü 0 numaradan okuyarak soruyu dolanır; ilk gerçek cihazda X10 ve X20 klemensleriyle sınanmalıdır.
14. Önem eşlemesi, okuma aralığı, `DriverError` eşlemesi ve zaman aşımı davranışı tasarım önerisidir [B]. Hiçbir çerçeve gerçek cihaz kaydı değildir.

## Kaynaklar
Üretici (Mitsubishi Electric; `DL` = https://dl.mitsubishielectric.com/dl/fa/document/manual):
- SLMP: SLMP Reference Manual, SH(NA)-080956ENG-L, 07/2023, DL/plc/sh080956eng/sh080956engl.pdf
- FX5-SLMP: FX5 User's Manual (SLMP), JY997D56001K, DL/plcf/jy997d56001/jy997d56001k.pdf
- FX5-ETH: FX5 User's Manual (Ethernet Communication), JY997D56201U, DL/plcf/jy997d56201/jy997d56201u.pdf (sayfa numaraları baskı T'den)
- FX5-APP: FX5 User's Manual (Application), JY997D55401C, archive.org kopyası (eski baskı; güncel baskı okunamadı)
- Q-ETH: QnUCPU User's Manual (Communication via Built-in Ethernet Port), SH(NA)-080811ENG-X, DL/plc/sh080811eng/sh080811engx.pdf
- Q-FUNC: QnUCPU User's Manual (Function Explanation, Program Fundamentals), SH(NA)-080807ENG-X, https://hiflex.nl/downloads/docu/mit_plc/QnUCPU_users_manual_(function_explanation_program_fundamentals).pdf
- Q-HW: High Performance Model QCPU User's Manual, SH(NA)-080037-F, 10/2002, https://dn790000.ca.archive.org/0/items/manualsbase-id-133662/133662.pdf
- L-ETH: MELSEC-L CPU Module User's Manual (Built-In Ethernet Function), SH(NA)-080891ENG-S, DL/plc/sh080891eng/sh080891engs.pdf
- R-ETH: MELSEC iQ-R Ethernet User's Manual (Application), SH(NA)-081257ENG-C, https://5.imimg.com/data5/SELLER/Doc/2024/2/386062980/RT/KL/IX/19188892/mitsubishi-rj71en71.pdf
- R-WIN: MELSEC iQ-R MELSECWinCPU Module User's Manual, SH(NA)-082431ENG-B, https://eu-assets.contentstack.com/v3/assets/blt5412ff9af9aef77f/bltf551163c2e3d831b/6273be6e8681151716941141/sh082431engb.pdf
- MCP: MELSEC Communication Protocol Reference Manual, SH(NA)-080008-AB, DL/plc/sh080008/sh080008ab.pdf
- FARK: Technical Bulletin FA-A-0171-B, https://www.mitsubishielectric.co.jp/fa/document/technews/plc/fa-a-0171/faa0171b.pdf
- GOT1: GT Works3 Gateway Functions Manual, SH(NA)-080858ENG-P, DL/got/sh080858eng/sh080858engp.pdf
- GOT2, GOT3: Technical Bulletin GOT-A-0167-C, GOT-A-0256-A, GOT-A-0272-A, 01/2026, https://www.mitsubishielectric.co.jp/fa/document/technews/got/got-a-0167/gota0167c.pdf , …/got-a-0256/gota0256a.pdf , …/got-a-0272/gota0272a.pdf
- SSS 22608, 22726, 22731, 22732: https://fa-faq.mitsubishielectric.com/faq/show/22608 (diğerleri aynı adres kalıbında; özet çıkaran araçla okundu)

Kaynak kodu ve topluluk:
- pymcprotocol, `type3e.py`, MIT, https://github.com/senrust/pymcprotocol (özet çıkaran araçla okundu; dosya komutu içermiyor)
- Apache PLC4X SLMP sayfası, Apache-2.0, https://plc4x.apache.org/plc4x/latest/users/protocols/slmp.html (yalnız D/R/W okuma)
- SM/SD tablosu, https://osdes.com/en/mi/doc/mismsd.html
