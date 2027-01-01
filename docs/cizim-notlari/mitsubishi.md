# Mitsubishi Electric çizim notları

Veri dosyası: `library/mitsubishi.json`. Şablon adı aile kimliğidir, nokta yerine tire yazılır.

**Kanıt işaretleri**

- **[B]** Üreticinin web sayfasında veya kılavuzunda okundu. Kılavuzdaki şekilden alınan yerlerde belge numarası ve sayfa yazar.
- **[A]** Yalnızca arama sonucundaki kılavuz veya bülten alıntısında görüldü; belge açılmadı.
- **[H]** Eldeki sayılardan hesaplandı.
- **[T]** Tahmin veya genel ürün bilgisi. Bu çalışmada kaynaktan okunmadı.
- Hiçbir bilgi fotoğraftan alınmadı. Bütün renk kodları ve yanında başka işaret olmayan yerler **[T]** sayılır. PLC ve denetleyicilerin ön yüzleri, donanım kılavuzlarındaki parça adları şekline göre yeniden çizildi; şekildeki sıra ve yön esastır, milimetreler şekilden ölçülmüştür. GOT panellerinin ön yüzleri de şekillerden ölçüldü; şekli bulunamayanlar aşağıda yazılıdır.
- Tıklanabilen parçalar (soket, klemens, anahtar, düğme, pil) `technical/mitsubishi.json` ile sıra numarasıyla bağlıdır. Çizimde parça eklenir veya sırası değişirse `node technical/check.mjs mitsubishi` çalıştırılır.

Koordinatlar gövdenin sol üst köşesinden yüzdedir: x sağa, y aşağı. Logo çizilmez, üretici adı eklenmez.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| FX1, FX2 gövdesi | `#D9D8D0` |
| FX3 gövdesi | `#3C3F42`, açık kapaklar `#5A5E62` |
| FX5 gövdesi | `#2F3336`, kapak `#3E4347` |
| Q gövdesi | `#D8D9D4`, üst bant `#4B5054` |
| L gövdesi | `#E1E2DE`, üst bant `#4B5054` |
| iQ-R gövdesi | `#33373A`, kapak `#45494D` |
| MX-R, MX-F gövdesi | `#2B2F33`, kapak `#3B4045` |
| A, AnS gövdesi | `#CFCDC2` |
| GOT siyah çerçeve | `#1E2022`, gümüş tür `#B9BDC0`, beyaz tür `#E6E6E2` |
| Klemens | `#24272A`, vida `#B9BCBE` |
| LED kapalı | `#5E6367` |
| LED yeşil, kırmızı, sarı | `#3CCB4B`, `#E0312A`, `#F0B400` |
| RJ45 içi | `#14171A`, metal kenar `#B4B8BB` |

## mitsubishi-a

- Ölçü [T]: A1SJHCPU 330 x 130 mm, A3NCPU 79,5 x 250 mm; onaylı değildir. Q2ASCPU 54,5 x 130 x 110 mm [B, SH-3599 s. 4-3]; A2USHCPU-S1 aynı gövde boyundadır.
- Ön yüz kapağı açık çizilir. Program portu bütün türlerde 25 uçlu dişi D-sub'dır (RS-422), dik durur ve uzun sırası soldadır [B].
- `form: small`, A2USHCPU-S1 [B, IB-66789 s. 4-45]: solda üstte `RUN` ve `ERROR`, sağında anahtarlı kol. RS-422 sağ yarıda, yaklaşık 39 mm soldan ve 91 mm üstten. Pil, bellek soketi ve DIP anahtarı da kapağın altındadır. DIP anahtarının dokuz kolu yukarıdan aşağıya 9'dan 1'e sayılır, sayılar sağındadır.
- `card: true`, Q2ASCPU [B, SH-3599 s. 15-2, 15-3]: lambalar `RUN`, `ERROR`, `USER`, `BAT. ALARM`, `BOOT`. Kart yuvası solda dik durur, üstünde `EJECT` düğmesi vardır. RS-422 sağdadır. İki DIP anahtarı ve kart için bir sürgü çizilir.
- `form: integrated`, A1SJHCPU [B, IB-66469 s. 45, 47]: solda güç kaynağı, alt alta dört vida `INPUT`, `INPUT`, `LG`, `FG`. CPU bölümünde `POWER`, `RUN`, `ERROR`; RS-422 bölümün sağ altındadır. Sonra beş boş yuva, en sağda `OUT` uzatma soketi.
- `form: large`, A3NCPU [B, IB-66543 s. 4-11, 4-31]: üstte 16 karakterlik ekran ve yalnızca `RUN` lambası; `ERROR` lambası yoktur. Altında iki anahtar ve `INDICATOR RESET` düğmesi, ortada hafıza kaseti kapağı, RS-422 sağ altta.

## mitsubishi-fx1

- Ölçü [T]: yükseklik 90, derinlik 75 mm; genişlik nokta sayısına göre veri dosyasında.
- Yerleşim [B, FX1S JY992D83901 ve FX1N JY992D89301, s. 3-2]. Şekil yalnızca FX1S-14M ve FX1N-24M'yi gösterir; büyük gövdelerde yerler aynı sayıldı.
- Üstte giriş, altta çıkış klemensi, iki sıra kaymış vida. Klemens sırası [B, aynı kılavuzlar, bölüm 2]: FX1S, FX3S ile; FX1N, FX3G ile aynıdır.
- Solda üstte ek kart kapağı. Altında açık kapak içinde soldan sağa yuvarlak 8 uçlu RS-422, üst üste `VR1` ve `VR2`, `RUN/STOP` sürgüsü.
- Kart soketi ve FX1N'in genişletme soketi dik durur; ikisi de kapak altındadır, önde çizilmez.
- Lambalar sağda: küçük gövdelerde dörderli sıralar `IN` ve `OUT`, aralarında `POWER`, `RUN`, `ERROR`.
- `line: fx1n`: sağ kenarda genişletme kapağı vardır, `fx1s`'te yoktur.

## mitsubishi-fx2

- Ölçü [T]: FX2N yüksekliği 90, derinliği 87 mm. FX2NC 90 mm yüksek ve dardır.
- `line: fx2n` [B, JY992D66301 s. 3-2, 7-2]: sol uçta üstte kart yuvasının kapağı, altta açık kapak içinde `RUN/STOP` ve yuvarlak RS-422. Klemensler yaklaşık 35 mm'den başlar ve iki uçtan vidayla tutulur. Sağ uçta genişletme soketinin kapağı; soket altında dik durur.
- Klemens sırası [B, aynı kılavuz, bölüm 2]: /ES tipi, FX3U ile aynı sıradadır.
- Dört lamba: `POWER`, `RUN`, `BATT.V` ve iki adı olan tek lamba `PROG.E` / `CPU.E` (yanıp sönerse program, sürekli yanarsa işlemci hatası).
- Şekildeki FX2N-64'te G/Ç lambaları yüzün sağ yarısında iki sıradır; çizimde soldan başlayan tek sıradır [T].
- `line: fx2nc` [B, JY992D87201 s. 1-2, 3-2, 4-2]: üstte lambalar `POWER`, `RUN`, `BATT`, `ERROR`, sürgü ve RS-422. Altta yan yana 20 uçlu düz kablo soketleri: solda giriş, sağda çıkış. Her 32 nokta bir çift ekler.
- FX2NC'nin 24 V soketi alt yüzdedir, önde çizilmez [B].

## mitsubishi-fx3

- Ölçü [B, FX kataloğu]: FX3S 60 (10, 14), 75 (20), 100 (30) x 90 x 75. FX3G 90 (14, 24), 130 (40), 175 (60) x 90 x 86. FX3GE 130 (24), 175 (40) x 90 x 86. FX3U 130 (16), 150 (32), 182 (48), 220 (64), 285 (80), 350 (128) x 90 x 86. FX3UC 34 (16, 32), 59,7 (64), 85,4 (96) x 90 x 87.
- Gövde koyu gri yatay blok. Klemensler kapakları açık, kaymış iki sıra vidayla çizilir; her vida `technical/` dosyasındaki uca bağlıdır.
- `line: fx3s` [B, JY997D48601 s. 24]: solda kart kapağı. Lambalar, `RUN/STOP`, `VR1 VR2`, USB ve altında RS-422 sağ uçtadır.
- `line: fx3g` [B, JY997D46001 bölüm 1.1]: sol uçta yukarıdan aşağıya `RUN/STOP` ile `VR1 VR2`, RS-422, USB. Sonra bir (14, 24) veya iki (40, 60) kart kapağı. Lambalar `POW`, `RUN`, `ERR`, `ALM`.
- `line: fx3ge` [B, JY997D49401 bölüm 2.1]: FX3G'nin solunda ayrı bir bölüm: üstte analog giriş, altta analog çıkış klemensi, ortada `100M`, `SD/RD`, `ERR`, `OPEN` lambaları ve yan duran RJ45.
- `line: fx3u` [B, JY997D18801 bölüm 1.1]: sol uçta üstte pil kapağı, ortada kart yuvasının kapağı, sol alt köşede `RUN/STOP`, sağında RS-422. Lambalar `POWER`, `RUN`, `BATT`, `ERROR`. USB yoktur.
- `line: fx3uc` [B, JY997D50501 bölüm 1.1]: FX2NC düzeni, lambalar `POW`, `RUN`, `BAT`, `ERR`. 24 V soketi alt yüzdedir.
- Klemens sırası her tip için donanım kılavuzundaki klemens çizimindendir (AC beslemeli tip) [B]: JY997D48601, JY997D31301, JY997D16501. FX3U-16M röleli tiptir, her çıkışın iki ucu ayrıdır; transistörlü tipte alt uçlar `COM0`–`COM7` olur. FX3GE, FX3G sırasını kullanır; JY997D49401 yalnızca ilk uçları gösterir.

## mitsubishi-iq-f

- Ölçü [B]: FX5S 100 (30), 130 (40), 175 (60) x 90 x 79. FX5UJ 95, 130, 175 ve FX5U 150, 220, 285 x 90 x 83. FX5UC 42,1–82,3 x 90 x 89,1; genişlik nokta sayısına, soketli veya yaylı klemense ve röleye göre değişir.
- Yerleşim [B, SH-082452ENG s. 64–75]. Klemens sırası [B]: SH-082452ENG ve JY997D55301, AC beslemeli tip. FX5S, FX5UJ ve FX5U'nun klemens kapakları kapalı çizilir.
- `fx5s`: lambalar `PWR`, `ERR`, `P.RUN`, `SD/RD`. `fx5uj`: bunlara `CARD` eklenir; SD yuvası, `SD CARD OFF` düğmesi, anahtar, USB ve RJ45 sol kapağın altındadır. `SD CARD OFF` yazısı düğmenin üstündedir; RJ45 dik durur, mandalı soldadır [B, s. 68]. İkisinde de `BAT` lambası yoktur.
- `fx5u`: sol bölümde solda yukarıdan aşağıya SD yuvası, `SD CARD OFF`, `RUN/STOP/RESET`, sonlandırma direnci sürgüsü (`330 Ω`, `OPEN`, `110 Ω`). Yanında üstte analog (`V1+ V2+ V- V+ V-`), altta RS-485 (`SG SDB SDA RDB RDA`) klemensi. Onların sağında `CARD`, `RD`, `SD`, `SD/RD` lambaları ve kapağın alt kenarında, mandalı yukarıda RJ45 [B, s. 71]; en sağda `PWR`, `ERR`, `P.RUN`, `BAT`.
- `fx5uc`: dik dar gövde. RS-485 klemensi solda dik durur, yukarıdan aşağıya `RDA RDB SDA SDB SG`. Soketli türde (`connector`) 20 uçlu soketler, yaylı türde (`spring`) çift sıralı klemensler; üstte giriş, altta çıkış. 24 V soketi alt yüzdedir.
- FX5UC'nin soketli türünde gerçekte tek sütunda 16 lamba vardır; sağ altta `DISP` anahtarı lambaların girişleri mi çıkışları mı göstereceğini seçer [B, s. 73]. Canlı görünüm her G/Ç'ye bir lamba istediği için çizimde çıkış lambaları `DISP` anahtarının üstünde ikişerli kısa sıralardadır. Sayılar soketli türde lambanın solunda, yaylı türde sağındadır [B]. Şekil yalnızca 32 noktalı türü gösterir; 64 ve 96 noktada anahtar son sütuna konuldu [T].

## mitsubishi-q

- Ölçü [B]: Ethernet portlu ve QnUDV tipleri 27,4 x 98 x 115; öteki CPU'lar 27,4 x 98 x 89,3; Q00UJCPU 245 x 98 x 98.
- Yerleşim [B, SH-080483ENG s. 124–140], kapaklar açık. Gövde dik ince dikdörtgen, üstte ad ve raf mandalı.
- `form: basic` (Q00, Q01): yalnızca `RUN` ve `ERR.`, pil, anahtar ve yuvarlak 6 uçlu RS-232.
- `form: high-performance` (Q02, QnH) [B, s. 121]: sağda tek sütunda `MODE`, `RUN`, `ERR.`, `USER`, `BAT.`, `BOOT`. Sol üstte `EJECT` düğmesi, altında dik kart yuvası. Ortada dik duran beşli DIP anahtarı (`ON` sağda) ve iki yatay kol (`STOP/RUN`, `RESET/L.CLR`). Altta sağda USB-B (Q02CPU'da yoktur), en altta yuvarlak RS-232.
- `form: universal`: `MODE`, `RUN`, `ERR.`, `USER`, `BAT.`; kart yuvası olan türde ayrıca `BOOT`. Q00U ve Q01U'da kart ve `BOOT` yoktur. Altta yatay `RESET STOP RUN` sürgüsü, USB ve RS-232 veya RJ45.
- QnUDE ve QnUDV'de `100M` ve `SD/RD` lambaları RJ45'in içindedir, yazıları yanında durur. QnUDE'de `10BASE-T/100BASE-TX` yazısı soketin altındadır [B, s. 140], QnUDV'de üstündedir.
- `form: high-speed` (QnUDV): SD yuvası, `SD CARD OFF` düğmesi ve `SD CARD` lambası.
- `form: integrated` (Q00UJ): sol uçta `OUT` uzatma soketi, güç kaynağında alt alta dört vida `FG`, `LG`, `N`, `L`, CPU bölümünde ayrıca `POWER` lambası (`BOOT` yok), sonra beş boş yuva.

## mitsubishi-l

- Ölçü: L02SCPU, L02CPU, L06CPU ve L26CPU 70 x 90 x 95 mm, L26CPU-BT 98,5 x 90 x 95 mm [B]. 13 mm uç kapağı [B] ayrıca sağa eklenir, ölçüye dahil değildir.
- Yerleşim [B, SH-080890ENG s. 64–69]. Raf yoktur; modüller yandan birbirine geçer.
- `display: true`: ekran birimi L6DSPU isteğe bağlıdır [B]; sol üstte küçük LCD, altında yön tuşları, `OK` ve `ESC`. Ekran yoksa aynı yerde düz kapak vardır.
- Lambalar: `MODE`, `RUN`, `BAT.` ve `ERR.`, `I/O ERR.`, `USER`. `BOOT` lambası yoktur.
- Sol altta açık kapakta SD yuvası ve kilit sürgüsü, USB, `RESET STOP RUN` sürgüsü ve RJ45; `100M` ve `SD/RD` lambaları RJ45'in içindedir. L02SCPU'da SD ve Ethernet yoktur, sol altta yuvarlak RS-232 vardır.
- Sağ sütunda 16 giriş ve 8 çıkışın 40 uçlu soketi; sol sütun B20–B01, sağ sütun A20–A01. Üstünde 24 lamba.
- `cclink: true` (L26CPU-BT): sağda ayrı bölüm [B, s. 68]; üstte iki sırada `RUN MST SD ERR.` ve `L RUN S MST RD L ERR.`, altında `B RATE` (`156K`–`10M`) lambaları ve `STATION NO.` yazıları, sonra iki sütunda yedi vida (`NC DA DB DG`, `NC SLD FG`). `STATION NO.` lambalarının sayısı şekilden okunamadı, yalnızca yazıları çizilir.

## mitsubishi-iq-r

- Ölçü [B]: RnCPU, RnPCPU ve RnMTCPU 27,8 x 106 x 110 mm, RnENCPU 56 x 106 x 110 mm. Yükseklik rafa takılan kısımda 98 mm'dir. RnSFCPU-SET iki modülün toplamıdır [H].
- Yerleşim [B, SH-081263ENG s. 24–32], kapak açık.
- R00, R01, R02: lambalar `READY`, `ERROR`, `P RUN`, `USER`, `FUNCTION`; R01 ve R02'de ayrıca `CARD READY`, `CARD ACCESS`. `BATTERY` ve `BOOT` lambası yoktur. RJ45 alt yüzdedir; önde yalnızca `SPEED` ve `SD/RD` lambaları ve bir ok görünür.
- R04 ve üstü, P, SF, EN: `READY`, `ERROR`, `P RUN`, `USER`, `BATTERY`, `CARD READY`, `CARD ACCESS`, `FUNCTION`; `BOOT` yoktur. Solda alt alta SD yuvası, `SD CARD OFF` düğmesi ve `RESET STOP RUN` sürgüsü, altında USB ve RJ45.
- `network: true` (RnENCPU): sağ yarıda `P1` ve `P2` alt alta, her birinin yanında `L ER` ve `LINK`; üstte ağın lambaları. Bağlantı varken yalnızca `LINK` yanar, `L ER` hata lambasıdır.
- `kind: safety`: iki modül yan yana; sağdaki güvenlik modülünde yalnızca lambalar ve düz kapak vardır.
- `kind: motion` [B, IB-0300235ENG s. 35, 36, 86]: ön yüzde döner kip anahtarı `SW1`, sürgü, `SD CARD OFF`, SSCNET III/H optik soketleri ve RJ45 (`PERIPHERAL I/F`). `CN1` hepsinde, `CN2` yalnızca R32MT ve R64MT'de vardır.

## mitsubishi-mx-r

- Ölçü [B, FA-A-0457 s. 11]: 84,2 x 110 x 131 mm; iQ-R rafında üç yuva kaplar.
- Yerleşim [B, üreticinin sistem yapılandırma sayfasındaki parça adları şekli]: RJ45'ler sol kenarda alt alta, `P1`, `P2` (CC-Link IE TSN veya EtherCAT) ve en altta `P3` (Ethernet). Dik dururlar.
- Orta üçte bir, kapakları açık: solda pil boşluğu, sağında `RESET`, `STOP`, `RUN` sürgüsü, `SD CARD OFF` düğmesi ve dik SD yuvası; altında pil fişi, en altta USB-C. Sağ üçte bir düz kapaktır.
- Lambalar: `READY`, `ERROR`, `PROGRAM RUN`, `USER`, `CARD`, `FUNCTION`. `P1` ve `P2` için `STS` ve `D LINK`; `STS`'nin iki lamba olduğu şekildeki ayraçtan çıkarıldı [T]. RJ45'lerde bağlantı varken yalnızca `LINK` yanar.
- Modeller arasında ön yüz farkı bulunmadı; bu yüzden parametre yoktur.

## mitsubishi-mx-f

- Ölçü [B, IB-0800698, IB-0800746, IB-0800729, bölüm 1.3]: MXF100 ve MXF100-EC 91 x 90 x 105 mm, MXF100S 111 x 90 x 105 mm.
- Yerleşim [B, aynı kılavuzlar bölüm 1.2 ve SH-082746ENG s. 18–21]: `P2` üstteki, `P1` alttaki RJ45'tir. EC türünde `P1` EtherCAT'tir.
- Sol kenarda dar bir lamba şeridi: `PWR`, `RDY`, `ERROR`, `P.RUN`, `USER`, `CARD`, `FUNC`; altında `P2` ve `P1` başlıklarıyla `ERR`, iki `STS` ve `D LINK`. EC türünde `P1` altında `ECER`, `ECRN` ve adı olmayan iki lamba vardır [B, IB-0800698 s. 1, SH-082746ENG s. 18].
- Şeridin sağında kapak altında sürgü, `SD CARD OFF` düğmesi (yazısı altında), SD yuvası ve USB-C. Alttaki soketin altında ağın adı yazar. RJ45'lerde bağlantı varken yalnızca `LINK` yanar.
- 24 V klemensi dik durur, yukarıdan aşağıya `+24V`, `24G`, toprak. Sağda giriş klemensi üstte, çıkış klemensi altta, yaylı çift sıra.
- `safety: true` (MXF100S): gövde 20 mm daha geniştir; ayrıca `SAFETY COM RUN`, `SAFETY COM ERR` ve `TEST` lambaları vardır.

## GOT panelleri için ortak kurallar

- Ön yüz tek parça düz çerçevedir; köşe yarıçapı yaklaşık 3 mm [T]. Dokunmatik ekran çerçeveden 1 mm içeride durur.
- Ekran alanı veri tablosundaki görünür ölçüdedir ve ortadadır. Geniş türlerde alt kenar daha kalındır; birkaç türde ekran şekildeki gibi birkaç milimetre yana kayar [B].
- Kapak, `POWER` lambası, insan algılayıcı, ad plakası ve etiket okuyucunun yerleri `web/src/drawings/mitsubishi.ts` içindeki `fronts` tablosundadır, milimetredir ve kılavuz şekillerinden ölçüldü [B]. `POWER` yazısı hiçbir şekilde yoktur, çizilmez.
- RS-232, RS-422/485, Ethernet, SD ve besleme arka yüzde, altta veya yandadır; önden çizilmez [B, donanım kılavuzları]. Yerleri `technical/mitsubishi.json` dosyasındadır; kart yuvaları ve yanlarındaki USB-A arkada dik durur. USB'nin hangisinin önde olduğu aşağıda yazılıdır.
- Donanım tuşu çizilmez.

## mitsubishi-got1000

- Ölçüler [T], şunlar dışında: GT1455 164 x 135 x 56 [B, JY997D44801 ek 1], GT1030 145 x 76 x 29,5 ve GT1020 113 x 74 x 27 [B, JY997D24701 bölüm 3]. GT1575 genişliği 303 mm ve GT1585 genişliği 316 mm alıntıda geçer [A].
- Çerçeve koyu gri `#2A2D30`. Kenar kalınlığı büyük panelde yaklaşık %11, 5,7 inçte yaklaşık %14.
- `front_usb: true`: GT1695, GT1685 ve GT1575'te sol kenarda dik kapak, GT1455'te sağ kenarda dik kapak, GT1155'te sol altta yatık kapak [B]. GT1275, GT1050, GT1030 ve GT1020'de önde USB yoktur [B, IB-0800448ENG bölüm 2, JY997D24701 s. 4-1, 4-2].
- `POWER` LED'i yeşil, ekran koruyucuda turuncudur. GT16, GT15 ve GT12'de sol kenarda yaklaşık yarı yükseklikte, GT1455, GT1155 ve GT1050'de sol alttadır; GT1030 ve GT1020'de yoktur [B].
- GT1695 ve GT1685'te sol üstte insan algılayıcı penceresi vardır [B, SH-080928ENG s. 4-1, 4-3].
- GT1455, GT1050, GT1030 ve GT1020'de sol üstte, GT1155'te sağ üstte çerçeveli ad plakası vardır [B].
- `mono: true`: tek renk ekran, zemin `#9DB08A`, yazı koyu. GT1020 ve GT1030 yatık küçük panellerdir; ekran yüzün yaklaşık %75 genişliğindedir.

## mitsubishi-got2000

| Model | Dış ölçü (mm) | Görünür ekran (mm) | Yan kenar [H] | Kanıt |
|---|---|---|---|---|
| GT2712-STBA | 316 x 246 x 52 | 246 x 184,5 | 35 | [B] |
| GT2512-WXTBD | 299 x 219 x 48 | 261,1 x 163,2 | 19 | [B] |
| GT2510-WXTBD | 252 x 194 x 48 | 217 x 135,6 | 17,5 | [B] |
| GT2507-WTBD | 189 x 142 x 48 | 152,4 x 91,4 | 18,3 | [B] |
| GT2107-WTBD | 189 x 142 x 48 | 152,4 x 91,4 | 18,3 | [B] |
| GT2715-XTBA | 397 x 300 x 60 | 304,1 x 228,1 | 46 | [B] |
| GT2710-VTBA, GT2510-VTBA | 303 x 218 x 52 | 211 x 158 | 46 | [B] |
| GT2708, GT2508-VTBA | 241 x 194 x 52 | 171 x 128 | 35 | [B] |
| GT2705-VTBD | 167 x 139 x 60 | 115 x 86 | 26 | [B] |
| GT2505-VTBD | 164 x 139 x 53,5 | 115 x 86 | 24 | [B] |
| GT2512-STBA | 316 x 246 x 52 | 246 x 184,5 | 35 | [B] |
| GT2310, GT2308-VTBA | 303 x 218 x 56, 241 x 194 x 56 | GT2710, GT2708 gibi | | [B] |
| GT2104-RTBD | 128 x 102 x 40 | 95 x 54 [H] | 16 | [B] |
| GT2103-PMBD | 113 x 74 x 32 | 89 x 35,6 [A] | 12 | [B] |

- GT27 ön yüzü [B]: önde bir USB-A ve bir USB Mini-B, arkada ikinci USB-A. `POWER` LED'i mavi ve turuncu yanar. GT2715 ve GT2712'de insan algılayıcı vardır, 1 m'ye kadar algılar.
- Yerler [B, SH-081194ENG s. 4-2–4-7, IB-0800502ENG, IB-0800537ENG]: USB kapağı sol kenarda dik durur, `POWER` LED'i sol kenarda yarı yükseklikte yatık çubuktur, insan algılayıcı (`human_sensor: true`) sol üstte 16 mm kare penceredir. GT2505'te kapak sağ kenarda, LED sol alttadır.
- GT25 ve GT21 geniş türler [B]: önde yalnızca USB Mini-B, USB-A arkadadır. Gümüş türde (kod sonu SD) alttaki bant ve USB kapağı siyah kalır [B]. Alt bant yaklaşık 19 mm'dir; kapak ve LED bandın solundadır [B, IB-0800564ENG, IB-0800632ENG].
- GT2107 özellik sayfasında `POWER` LED'i listelenmez [B]; çizilmez. Kapağı GT2507 ile aynı yerdedir [B, üreticinin GT21 sayfasındaki parça şekli].
- `series: gt23`: düz siyah çerçeve, 4:3 ekran [T]. USB portları arkadadır, önde kapak çizilmez [B]. Kılavuz yalnızca GT2310'u gösterir; GT2308'de LED aynı yükseklik oranına konuldu [T].
- GT2104 ve GT2103: önde port yoktur [T]. GT2103 tek renk ekranlıdır; zemin `#DADFD8`, arka ışık birkaç renk olabilir [T].

## mitsubishi-got3000

| Model | Dış ölçü (mm) | Görünür ekran (mm) | Kanıt |
|---|---|---|---|
| GT3715-XRBA | 397 x 294 x 61 | 304,1 x 228,1 | [B] |
| GT3712-WXCBD | 316 x 244 x 63 | 261,1 x 163,2 | [B] |
| GT3708-XRBD | 241 x 188 x 61 | 170,9 x 128,2 | [B] |
| GT3715-FHCBD | 397 x 276 x 63 | | [B] |
| GT3712-XRBA | 316 x 240 x 61 | | [B] |
| GT3710-XRBA | 303 x 212 x 61 | | [B] |

- Son üç ölçü SH-082591ENG s. 45, 51 ve 52'dendir; görünür ekranları tahmindir [T].
- Seri soket tektir: RS-232, RS-422 ve RS-485 için bir 9 uçlu dişi D-sub [B, aynı kılavuz s. 42, 47].
- Çerçeve siyahtır [B]. Önde USB-C, arkada USB-A vardır [B]. `POWER` LED'i tek renktir, limon yeşili `#A6E22E` [B].
- Yerler [B, SH-082591ENG s. 45, 51–53, 58, 60]: üst kenarda yaklaşık 18,5 mm'lik ad şeridi, altında bir çizgi. `wide: false` türlerinde USB-C kapağı sol kenarda dik durur, `POWER` LED'i onun üstünde, etiket okuyucunun işareti ekranın solundadır. `wide: true` türlerinde üçü de alt şerittedir: LED, kapak, etiket işareti.
- Temassız etiket okuyucu ince çizgili kare işaretle gösterilir [B]. GT3715-XRBA ve GT3712-XRBA'da sol üstte insan algılayıcı penceresi vardır [B].
- `wide: true`: kapasitif dokunmatik [A]; ekran ve çerçeve tek cam yüz gibi çizilir, birleşim çizgisi yoktur [T]. `wide: false`: dirençli dokunmatik [A].

## mitsubishi-got-simple

- GS2107-WTBD-N 206 x 155 x 50, GS2110-WTBD-N 272 x 214 x 56 mm [B]. GS2512-WXTBD 299 x 219 x 48 mm [B].
- Çerçeve siyah, düz, köşe yarıçapı 4 mm [T]. Görünür ekran GS2107'de yaklaşık 154 x 86 mm, GS2110'da yaklaşık 222 x 132 mm [T].
- GS2107 ve GS2110: USB Mini-B, Ethernet, RS-232, RS-422/485 ve SD vardır, hepsi arka veya alt yüzdedir [B, üreticinin GOT SIMPLE sayfası]. Ön yüzde port da `POWER` LED'i de yoktur [B].
- `series: gs25`: GT25 geniş düzeni, aynı dış ölçü [B]. Önde USB Mini-B vardır [B, ADVANCE 190]; ön yüzünün şekli bulunamadı, kapağın ve LED'in yeri GT2512-WXTBD'den alındı [T]. İki Ethernet portu, arkada USB-A ve ses çıkışı vardır [B, seçim kılavuzu 23. baskı s. 224].

## mitsubishi-got-softgot

- Yazılımdır, gövdesi yoktur. `window: true`: 4:3 pencere, ince gri kenar `#8A9096`, üstte %6 başlık çubuğu, ortada boş panel ekranı.
- Başlıkta `GT SoftGOT2000` yazar. Pencere boyutu gerçek bir ölçü değildir.
