# Mitsubishi Electric çizim notları

Veri dosyası: `library/mitsubishi.json`. Şablon adı aile kimliğidir, nokta yerine tire yazılır.

**Kanıt işaretleri**

- **[B]** Üreticinin web sayfasında okundu (özellik tablosu veya ürün listesi).
- **[A]** Yalnızca arama sonucundaki kılavuz veya bülten alıntısında görüldü; belge açılmadı.
- **[H]** Eldeki sayılardan hesaplandı.
- **[T]** Tahmin veya genel ürün bilgisi. Bu çalışmada kaynaktan okunmadı.
- Hiçbir bilgi fotoğraftan alınmadı. Bütün renk kodları, yüzdeler ve yerleşimler, yanında başka işaret yoksa **[T]** sayılır. Donanım kılavuzlarının çizim sayfaları açılamadı; çizimi yapan kişi yerleşimi kesin saymamalıdır.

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

- Ölçü [T]: küçük CPU 54,5 x 130 mm, A1SJHCPU 330 x 130 mm, A3NCPU 79,5 x 250 mm. Hiçbiri onaylı değildir.
- `form: small` (A2USHCPU-S1, Q2ASCPU): dik dikdörtgen, köşe yarıçapı 1 mm. Üstte y 2–8 model adı, koyu yazı, 3 mm harf.
- LED'ler: y 11–20, solda alt alta iki LED. `RUN` yeşil, `ERROR` kırmızı.
- Anahtar: x 60–85, y 12–22, konumları `RUN`, `STOP`, `RESET` olan küçük kol veya döner anahtar.
- Program portu: ön kapağın altında, x 25–75, y 45–70, 25 pinli dişi D-sub (RS-422). Kapak kapalı çizilirse yalnızca dikdörtgen birleşim çizgisi görünür. Pil alt kapağın içindedir.
- `card: true` (Q2ASCPU): y 74–92 arasında bellek kartı kapağı.
- `form: integrated` (A1SJHCPU): x 0–17 güç kaynağı (altta vidalı klemens), x 17–34 CPU yüzü, sağda beş boş yuva; yuvalar 5 dik çizgiyle ayrılır.
- `form: large` (A3NCPU): `small` ile aynı düzen, boy iki katı. Üst ve alt kenarda birer vidalı sabitleme kulağı.

## mitsubishi-fx1

- Ölçü [T]: yükseklik 90, derinlik 75 mm; genişlik nokta sayısına göre veri dosyasında.
- G/Ç sayısı model adından gelir. FX1S-30 için 16, FX1N-60 için 36 giriş dağıtıcı başlığında geçer [A].
- Gövde: açık gri yatay blok. Üst %25 giriş klemensi, alt %25 çıkış klemensi, ortada %50 yüz. Klemenslerin üstünde kapak vardır; kapakta uzun kenar boyunca birleşim çizgisi görünür.
- Üst klemens yazıları: `L N` ve toprak işareti, `S/S`, `X0` ... Alt klemens: `0V 24V`, `COM0` ..., `Y0` ... Numaralar sekizlidir: X7'den sonra X10 gelir.
- LED'ler: giriş LED'leri `IN` y 30–36, çıkış LED'leri `OUT` y 64–70, sekizli kümeler, kırmızı.
- Durum LED'leri: x 82–95, y 40–60, alt alta `POWER` yeşil, `RUN` yeşil, `ERROR` kırmızı.
- Sol ortada x 4–22, y 38–62 küçük kapak. Altında yuvarlak 8 pinli mini DIN (RS-422) ve `RUN/STOP` sürgüsü.
- `line: fx1s`: genişletme soketi çizilmez. `line: fx1n`: sağ kenarda x 95–100, y 38–62 genişletme kapağı.
- Yazı: model adı ortada, yaklaşık 4 mm harf; sağ altta tam sipariş kodu 2 mm.

## mitsubishi-fx2

- Ölçü [T]: FX2N yüksekliği 90, derinliği 87 mm. FX2NC 90 mm yüksek ve dardır.
- `line: fx2n`: FX1 düzeni. Farklar: durum LED'leri dört tanedir, `POWER` yeşil, `RUN` yeşil, `BATT.V` kırmızı, `PROG-E/CPU-E` kırmızı. Sol ortadaki kapak daha büyüktür (x 3–25), altında kart yuvası ve mini DIN portu vardır.
- `line: fx2nc`: dik dar gövde. Üst %15'te durum LED'leri ve `RUN/STOP` sürgüsü, y 18–32 mini DIN portu. Alt yarıda yan yana dikey iki sıra 20 pinli MIL soketi: solda girişler, sağda çıkışlar. 32 noktada sıra başına bir, 64'te iki, 96'da üç soket.
- 24 V beslemesi FX2NC'de alttan küçük bir soketle girer.

## mitsubishi-fx3

- Ölçü [B, FX kataloğu]: FX3S 60 (10, 14), 75 (20), 100 (30) x 90 x 75. FX3G 90 (14, 24), 130 (40), 175 (60) x 90 x 86. FX3GE 130 (24), 175 (40) x 90 x 86. FX3U 130 (16), 150 (32), 182 (48), 220 (64), 285 (80), 350 (128) x 90 x 86. FX3UC 34 (16, 32), 59,7 (64), 85,4 (96) x 90 x 87.
- `line: fx3ge`: FX3G düzeni; yerleşik Ethernet için ayrıca bir RJ45 çizilir. RJ45 yeri [T].
- Gövde koyu gri yatay blok, üstte ve altta klemens kapakları (%22'şer). Orta yüz hafif öne çıkar.
- `line: fx3s`, `fx3g`: solda x 4–24, y 30–70 kapak; altında üstte USB Mini-B, altta mini DIN (RS-422) ve `RUN/STOP` sürgüsü. Ortada bir (FX3S, FX3G-24M) veya iki (FX3G-40M, 60M) ek kart kapağı.
- Durum LED'leri sağda, x 85–96, y 38–62: `POW` yeşil, `RUN` yeşil, `ERR` kırmızı; FX3G'de dördüncü olarak `ALM` kırmızı.
- `line: fx3u`: solda çıkarılabilir üst kapak x 3–33, y 28–72. Durum LED'leri `POWER` yeşil, `RUN` yeşil, `BATT` kırmızı, `ERROR` kırmızı. Port mini DIN'dir, USB çizilmez. Sağ kenarda genişletme kapağı.
- `line: fx3uc`: FX2NC düzeni, koyu gövde. Soket sayısı 32 noktada iki, 64 noktada dört.
- Giriş LED'leri üstte, çıkış LED'leri altta; kırmızı, sekizli kümeler. Klemens sırası her tip için donanım kılavuzundaki klemens çizimindendir (AC beslemeli tip) [B]: JY997D48601, JY997D31301, JY997D16501. FX3U-16M röleli tiptir, her çıkışın iki ucu ayrıdır; transistörlü tipte alt uçlar `COM0`–`COM7` olur. FX3GE, FX3G sırasını kullanır; JY997D49401 yalnızca ilk uçları gösterir.

## mitsubishi-iq-f

- Ölçü [B]: FX5S 100 (30), 130 (40), 175 (60) x 90 x 79. FX5UJ 95, 130, 175 ve FX5U 150, 220, 285 x 90 x 83. FX5UC 42,1–82,3 x 90 x 89,1; genişlik nokta sayısına, soketli veya yaylı klemense ve röleye göre değişir.
- Arayüzler [B]: FX5U ve FX5UC'de Ethernet, RS-485, SD yuvası. FX5UJ'de Ethernet, USB Mini-B, SD yuvası. FX5S'te Ethernet ve USB Mini-B; SD yuvası listelenmez.
- Klemens [B]: FX5U sökülebilir klemens, M3 vida. FX5UC sonu `D` olan türde soketli, `TS` olan türde yaylı.
- Klemens sırası [B]: SH-082452ENG ve JY997D55301, AC beslemeli tip.
- Gövde: koyu yatay blok. Üst %22 giriş klemensi (`L N`, toprak, `S/S`, `0V`, `24V`, `X0` ...), alt %22 çıkış klemensi (`COM0`, `Y0` ...).
- Sol bölüm x 3–25: üstte y 26–48 RJ45, etrafında küçük bağlantı LED'leri; altında y 52–72 kapak. Kapağın içinde SD yuvası ve `RUN/STOP/RESET` anahtarı. FX5UJ ve FX5S'te USB aynı kapağın içindedir.
- FX5U'da RS-485 klemensi sol altta beş uçludur: soldan sağa `SG SDB SDA RDB RDA`. Yanında analog klemens (`V1+ V2+ V- V+ V-`). FX5U'da 2 analog giriş ve 1 analog çıkış vardır [B].
- Durum LED'leri x 78–96, y 30–48: `PWR` yeşil, `ERR` kırmızı, `P.RUN` yeşil, `BAT` kırmızı. P.RUN'ın yeşil, BAT'ın pil düşünce kırmızı yandığı kılavuz alıntısında geçer [A].
- İkinci küme x 78–96, y 52–62: `CARD` yeşil [A], `RD`, `SD`, `SD/RD` yeşil.
- G/Ç LED'leri ortada iki satır, x 34–74: `IN` y 32–46, `OUT` y 54–68. Giriş ve çıkış açıkken LED yanar [B]; renk yeşil.
- `line: fx5uc`: dik dar gövde. Üst %40'ta RJ45, SD kapağı ve LED'ler; alt %60'ta soketler (`connector`) veya yay klemensleri (`spring`). Soket sayısı 32 noktada iki, 96 noktada altı.
- Yazı: model kısa adı (`FX5U-32MR`) orta yüzün sağ altında, 3,5 mm.

## mitsubishi-q

- Ölçü [B]: Ethernet portlu ve QnUDV tipleri 27,4 x 98 x 115; öteki CPU'lar 27,4 x 98 x 89,3; Q00UJCPU 245 x 98 x 98.
- Gövde: dik ince dikdörtgen. Üst y 0–6 model adı bandı. Altta ve üstte rafa takma mandalı.
- LED'ler y 8–22, iki sütun. Sol: `MODE` yeşil, `RUN` yeşil, `ERR.` kırmızı, `USER` kırmızı. Sağ: `BAT.` sarı, `BOOT` yeşil. Ethernet tiplerinde ek olarak `SD/RD`.
- `form: basic` (Q01CPU): yalnızca `RUN` ve `ERR.`; y 60–72'de yuvarlak mini DIN (RS-232).
- `form: high-performance` (Q02, QnH): solda `MODE`, `RUN`, `ERR.`, `USER`, sağda `BAT.`, `BOOT` LED'leri. Üst bölmede dik kart yuvası, beşli DIP anahtarı ve iki kol (`STOP/RUN`, `RESET/L.CLR`); alt bölmede portlar. Yerler [T].
- `form: universal`: orta kısım y 26–50 kapak, altında kart yuvası ve çıkarma düğmesi (`card: memory`). y 54–66 USB Mini-B. y 70–84 mini DIN RS-232; Ethernet tipinde bunun yerine RJ45. En altta `RESET / STOP / RUN` kolu.
- `form: high-speed`: `card: sd`; SD yuvası [B] y 26–44, üstünde `SD CARD` LED'i yeşil. Ethernet [B] y 70–86.
- `form: integrated`: x 0–22 güç kaynağı ve klemens, x 22–33 CPU yüzü, x 33–100 beş boş modül yuvası.

## mitsubishi-l

- Ölçü: L02SCPU, L02CPU, L06CPU ve L26CPU 70 x 90 x 95 mm, L26CPU-BT 98,5 x 90 x 95 mm [B]. 13 mm uç kapağı [B] ayrıca sağa eklenir, ölçüye dahil değildir.
- Raf yoktur. Modüller yandan birbirine geçer; iki yanda üstte ve altta küçük koyu kilit mandalları çizilir.
- `display: true`: ekran birimi L6DSPU isteğe bağlıdır [B]. x 6–48, y 8–38 küçük LCD, zemini yeşilimsi `#A9BF9A`, dört satır; altında yön tuşları, `OK` ve `ESC`. Ekran yoksa aynı yerde düz kapak vardır.
- LED'ler x 54–94, y 6–24, iki sütun: `MODE` yeşil, `RUN` yeşil, `ERR.` kırmızı, `USER` kırmızı; `BAT.` sarı, `BOOT` yeşil, `I/O ERR.` kırmızı.
- Portlar: x 8–28, y 50–72 RJ45; x 32–44 USB Mini-B; x 48–66 SD kapağı. L02SCPU'da Ethernet ve SD yoktur, yerinde mini DIN (RS-232) vardır.
- `RUN/STOP/RESET` anahtarı x 74–92, y 30–42.
- Tümleşik G/Ç [B]: 24 V giriş ve transistör çıkış. Ön alt kenarda y 78–97 tek 40 pinli soket.
- `cclink: true` (L26CPU-BT): x 72–100 ayrı bölüm. Üstte istasyon LED'leri, altta CC-Link klemensi (`DA DB DG SLD`).

## mitsubishi-iq-r

- Ölçü [B]: RnCPU, RnPCPU, R32MTCPU ve R64MTCPU 27,8 x 106 x 110 mm, RnENCPU 56 x 106 x 110 mm. Yükseklik rafa takılan kısımda 98 mm'dir. RnSFCPU-SET iki modülün toplamıdır [H]; R16MTCPU ölçüsü onaysızdır.
- Gövde: koyu, dik. Üst kenarda y 0–5 açma mandalı, y 5–9 model adı açık yazıyla 2,5 mm.
- LED'ler y 10–26, iki sütun. Sol: `READY` yeşil, `ERROR` kırmızı, `P RUN` yeşil, `USER` kırmızı. Sağ: `BATTERY` sarı, `BOOT` yeşil, `CARD READY` yeşil, `CARD ACCESS` yeşil, `FUNCTION`. READY ve ERROR adları alıntıda geçer [A], renkler [T].
- Orta kapak y 30–62: altında `RUN/STOP/RESET` anahtarı ve SD yuvası. Kartla ilgili düğme SD yuvasının yanındadır. `sd: false` ise yuva çizilmez.
- Portlar [B], yerleri [T]: USB Mini-B y 66–72, RJ45 y 76–90. R04CPU'da bir Ethernet ve bir USB vardır.
- `network: true` (R04ENCPU): genişlik iki yuvadır. Sol yarı CPU, sağ yarı ağ bölümü. Ağ bölümünde iki gigabit RJ45 [B], alt alta y 52–68 ve y 72–88. Üstünde `RUN`, `ERR.`, `D LINK`, `SD/RD` LED'leri.
- `kind: process`: R04CPU düzeni. `kind: safety`: iki modül yan yana, ortada tam boy birleşim çizgisi; sağ modülde yalnızca LED'ler ve düz kapak. `kind: motion`: alt yüzde fiber SSCNET soketleri.

## mitsubishi-mx-r

- iQ-R rafında üç yuva kaplar [B]. Genişlik 3 x 27,8 = 83,4 mm [H]. Derinliği iQ-R'den 21 mm fazladır [A]; 131 mm [H]. Yükseklik 106 mm iQ-R'den alındı.
- Portlar [B]: 1 Ethernet, 2 adet CC-Link IE TSN / EtherCAT portu, USB-C, SD yuvası. Yerleri okunmadı.
- Düzen [T]: tek parça koyu gövde, üstte mandal ve model adı. Sol üçte birde LED'ler (y 10–28) ve altında SD ile USB-C kapağı. Orta ve sağda üç RJ45 alt alta veya yan yana, y 50–90.
- LED adları kaynakta bulunmadı. `READY`, `ERROR`, `RUN` yalnızca iQ-R'den yola çıkan tahmindir. Çizimde yazısız LED daha dürüsttür.
- Modeller arasında ön yüz farkı bulunmadı; bu yüzden parametre yoktur.

## mitsubishi-mx-f

- Ölçü: EtherCAT türü için 91 x 90 x 105 mm [A]. Diğer türlere aynı ölçü verildi, onaysızdır.
- Portlar [B]: 2 Ethernet (biri veya ikisi CC-Link IE TSN), USB-C, SD yuvası. EC türünde `P1` EtherCAT, `P2` Ethernet'tir [A].
- 16 giriş, 16 transistör çıkış, 24 V DC besleme [B].
- Düzen [T]: neredeyse kare koyu gövde. Solda x 5–32 iki RJ45 alt alta (y 20–45, y 50–75). Ortada x 38–62 durum LED'leri, altında SD ve USB-C kapağı. Sağda x 68–96 iki dikey G/Ç soketi. Altta 24 V klemensi.
- `network: ethercat`: port yazıları P1 ve P2. `safety: true`: sağ üstte ince sarı `#F2C200` şerit; bu şerit ayırt etmek için konmuş tahmindir.

## GOT panelleri için ortak kurallar

- Ön yüz tek parça düz çerçevedir; köşe yarıçapı yaklaşık 3 mm [T]. Dokunmatik ekran çerçeveden 1 mm içeride durur.
- Ekran alanı veri tablosundaki görünür ölçüye göre ortalanır; yatay kenarlar eşittir, alt kenar biraz daha kalındır [T].
- RS-232, RS-422/485, Ethernet, SD ve besleme arka yüzde veya alttadır; önden çizilmez [T]. USB'nin hangisinin önde olduğu aşağıda yazılıdır.
- Donanım tuşu çizilmez.

## mitsubishi-got1000

- Ölçüler [T]. GT1575 genişliği 303 mm ve GT1585 genişliği 316 mm alıntıda geçer [A]; yükseklikler okunamadı.
- Çerçeve koyu gri `#2A2D30`. Kenar kalınlığı büyük panelde yaklaşık %11, 5,7 inçte yaklaşık %14.
- `front_usb: true`: sağ altta küçük lastik kapak, x 86–94, y 90–96.
- `POWER` LED'i sağ altta, yeşil; ekran koruyucuda turuncu.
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

- GT27 ön yüzü [B]: önde bir USB-A ve bir USB Mini-B, arkada ikinci USB-A. `POWER` LED'i mavi ve turuncu yanar. GT2712'de insan algılayıcı vardır, 1 m'ye kadar algılar.
- Yerler [T]: USB kapağı sağ alt kenarda, x 82–94, y 91–97; LED kapağın solunda, x 78; insan algılayıcı (`human_sensor: true`) ortada altta, 8 mm yarı saydam koyu daire.
- GT25 ve GT21 geniş türler [B]: önde yalnızca USB Mini-B, USB-A arkadadır. Gümüş türde (kod sonu SD) alttaki bant ve USB kapağı siyah kalır [B]. Alt bant yüksekliği yaklaşık %10 [T].
- GT2107 özellik sayfasında POWER LED'i listelenmez [B]; çizilmez.
- `series: gt23`: düz siyah çerçeve, 4:3 ekran [T]. USB portları arkadadır, önde kapak çizilmez [B].
- GT2104 ve GT2103: önde port yoktur [T]. GT2103 tek renk ekranlıdır; zemin `#DADFD8`, arka ışık birkaç renk olabilir [T].

## mitsubishi-got3000

| Model | Dış ölçü (mm) | Görünür ekran (mm) | Kanıt |
|---|---|---|---|
| GT3715-XRBA | 397 x 294 x 61 | 304,1 x 228,1 | [B] |
| GT3712-WXCBD | 316 x 244 x 63 | 261,1 x 163,2 | [B] |
| GT3708-XRBD | 241 x 188 x 61 | 170,9 x 128,2 | [B] |

- GT3715-FHCBD, GT3712-XRBA ve GT3710-XRBA ölçüleri tahmindir [T].
- Çerçeve siyahtır [B]. Önde USB-C, arkada USB-A vardır [B]. `POWER` LED'i tek renktir, limon yeşili `#A6E22E` [B].
- Temassız etiket okuyucu ön yüzdedir [B]. Yeri [T]: alt kenarda solda, x 6–18, y 90–97; ince çizgili kare işaret.
- USB-C kapağı [T]: sağ altta, x 84–92, y 91–96. LED kapağın solunda.
- `wide: true`: kapasitif dokunmatik [A]; ekran ve çerçeve tek cam yüz gibi çizilir, birleşim çizgisi yoktur [T]. `wide: false`: dirençli dokunmatik [A]; ekranın çevresinde ince girinti çizgisi vardır [T].

## mitsubishi-got-simple

- GS2107-WTBD-N 206 x 155 x 50, GS2110-WTBD-N 272 x 214 x 56 mm [B]. GS2512-WXTBD 299 x 219 x 48 mm [A].
- Çerçeve siyah, düz, köşe yarıçapı 4 mm [T]. Görünür ekran GS2107'de yaklaşık 154 x 86 mm, GS2110'da yaklaşık 222 x 132 mm [T].
- USB Mini-B, Ethernet, RS-232, RS-422/485 ve SD vardır [B]; hepsi arkada sayıldı [T]. Ön yüze port çizilmez.
- `POWER` LED'i sağ altta tek küçük nokta [T].
- `series: gs25`: GT25 geniş düzeni, aynı dış ölçü [A].

## mitsubishi-got-softgot

- Yazılımdır, gövdesi yoktur. `window: true`: 4:3 pencere, ince gri kenar `#8A9096`, üstte %6 başlık çubuğu, ortada boş panel ekranı.
- Başlıkta `GT SoftGOT2000` yazar. Pencere boyutu gerçek bir ölçü değildir.
