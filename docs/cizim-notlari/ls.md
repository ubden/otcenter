# LS ELECTRIC çizim notları

Veri dosyası: `library/ls.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici kılavuzu, montaj kılavuzu veya kataloğu (kopya olabilir).
- **[G]** Bu belgelerdeki fotoğrafta veya ölçü çiziminde görüldü. Yüzdeler gözle okunmuştur, ±%3 hata olabilir.
- **[T]** Tahmin veya genel ürün bilgisi.
- Bütün renk kodları [T] sayılır; [G] yazsa da renk gözle seçilmiştir.

Koordinatlar gövdenin sol üst köşesinden verilir: x sağa, y aşağı. Yanında `mm` yazanlar milimetre, ötekiler yüzdedir. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez; marka yalnızca düz yazı "LS" olarak yazılır.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| MASTER-K ve GLOFA blok gövde | `#2F434D` |
| MASTER-K ve GLOFA raf CPU | `#1E8FB8`, üst bant `#1A1C1E` |
| XBM S üst yüz | `#CDCFDD`, gövde `#3A3C40` |
| XBM H gövdesi | `#5F6672`, üst bant `#16181A` |
| XBC, XEC E, SU | `#D3D6D4` |
| XBC, XEC H | kapak `#B5B8B6`, orta bölüm `#8E9290` |
| XBC, XEC U | sol `#D2D3D1`, sağ `#5A5D61` |
| XGK, XGI, XGR | `#C9CBC8`, koyu şerit `#2A2C2F` |
| XMC | `#4C5056` |
| Kırmızı seri etiketi | `#C8202F` |
| Yeşil klemens | `#3FA45B`; turuncu mandal `#E8761E` |
| XP çerçevesi | `#B9C0C9`, ekran çevresi `#AEB6BF` |
| eXP, iXP çerçevesi | `#2C3440`, iç cam `#0F1214` |
| eXP2 çerçevesi | `#46525E` |
| iXP2 çerçevesi | `#22272E` |
| XP10 çerçevesi | `#C9C6C4`, yüz `#EDEBE9` |
| Ekran kapalı, açık | `#14181B`, `#C9D6DF` |
| LED kapalı | `#6B7074` |
| LED yeşil, sarı, kırmızı | `#35C44A`, `#F2B600`, `#E2231A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## ls-master-k

**`body: "block"` (K120S)**, ön yüz klemens kapakları açıkken çizilir [G, kılavuz s. 4-1 ile 4-7]

- Ölçü [B, ek s. App3-1]: DR14UE 95 x 95 x 73, DR20U ve DR30U 145 x 95 x 73, DR60U 225 x 95 x 73. Montaj kulaklarıyla yükseklik 115 mm.
- Koyu mavi gri kutu. Köşelerde dört vida deliği vardır; 95 mm gövdede yoktur.
- Üstte ve altta iki sıra vidalı klemens, adım 7,6 mm, alt sıra yarım adım sağda. Bir sıradaki vida: 95 mm'de 6, 145'te 11, 175'te 14, 225'te 20. Klemensin yanında iki satırlık ad şeridi.
- Alt klemens iki bağlantıdır: soldaki 2 + 1 vida besleme, kalanı çıkışlar.
- Sol üstte üç konumlu `RUN / PAU/REM / STOP` anahtarı ve `BUILT-IN CNET / ROM MODE` DIP anahtarı. UE tipinde anahtarın yerinde iki `ANALOG TIMER` düğmesi, DIP'in üstünde `RS232 RS485` yazar.
- Solda `MASTER-K120S`, altında model adı ve üç satır "PROGRAMMABLE LOGIC CONTROLLER". Sol altta RS-232C kapağı; RS-485 sol yan yüzdedir.
- Ortada oval çerçeveli üç lamba alt alta: `PWR` kırmızı, `RUN` yeşil, `ERR` kırmızı [yer ve ad G, renk T].
- Kanal lambaları birer sıra: `IN` 00'dan, `OUT` 40'tan başlar, sayı on altılıdır.
- Sağ uçta 20 x 40 mm genişleme kapağı.

**`body: "rack"` (K200S, K300S)**

- Ölçü [B]: K200S 35 x 110 x 90, K300S 35 x 135 x 121,5. Mavi modül, üstte siyah bant, altında dikey beyaz `MASTER-K`.
- Yalnız iki lamba vardır: `RUN` yeşil, `STOP` kırmızı [B, s. 4-32]. `ERR` yoktur; `REMOTE` yalnız K1000S'tedir.
- K300S: bantta model adı, altında iki lamba yan yana, ortada anahtarlı kilit ve `RUN`, `PAU/REM`, `STOP` [G].
- K200S: lambalar sağ üstte alt alta. Kilit, kapağın sağ üstündeki pencereden görünür [G]. Öteki soketler kapağın arkasındadır.
- K200S'in B tipinde (K3P-07BS) RS-422/485, C tipinde sayıcı klemensi kapağın arkasındadır [B, s. 4-33]. Kütüphane kaydı bütün tipleri gösterdiği için bu yalnız notta yazar.

## ls-glofa-gm

- **block (GM7U)**: çizim K120S ile ortaktır, yazı `GLOFA GM7U`. Ölçü [B, ek s. App4-1]: DR30U 145 x 95 x 73, DR40U 175 x 95 x 73, DR60U 225 x 95 x 73. Kanallar onluk sayılır, çıkışlar da 00'dan başlar [G, s. 4-1 ile 4-4].
- **rack (GM6, GM4)**: çizim K200S ve K300S ile ortaktır, yazı `GLOFA`. Ölçü [B]: GM6 35 x 110 x 90, GM4 35 x 135 x 121,5.
- Lambalar `RUN` yeşil ve `STOP` kırmızıdır [B, GM6 s. 4-39, GM4 s. 4-2].
- GM6-CPUB'de RS-422/485 klemensi vardır [B, s. 4-40]; kapağın arkasındadır, kütüphanede notta yazar.

## ls-xbm

**`gen: "s"`** [G, kılavuz s. 4-3, 4-4 ve katalog ölçü çizimi]

- Ölçü: 30 x 90 x 60 [B, XGB kataloğu]. Ortada 21,6 mm açık lila gri yüz, iki yanda koyu kenar.
- Kanal lambaları koyu kenarlardadır: solda girişler, sağda çıkışlar; 8'li ya da 16'lı tek sütun.
- Sol üstte kırmızı `XGB` etiketi, altında model adı. `PWR`, `RUN`, `ERR` sağ üstte, yazıları solda. Renk: kırmızı, yeşil, kırmızı [B].
- Yuvarlak 6 uçlu programlama soketi, merkez 11,8 / 29,3 mm; sağında `RUN / STOP` anahtarı.
- Altta iki sütun. DN16S ve DN32S: 20 kutuplu iki kutu konnektör, ikisinin resmi aynıdır. DR16S: 9 kutuplu iki yeşil klemens.
- Alt yüzde 24 V fişi sağda, 5 kutuplu haberleşme fişi soldadır [G, s. 4-4 ve XGB kataloğu s. 102].

**`gen: "h"`** [G, kurulum kılavuzu s. 1, 2]

- Ölçü: 41,5 x 90 x 63 [B].
- Siyah üst bant 14 mm: solda `XGB` ve altında `PWR`, `RUN`, `ERR`; sağda model adı ve 8'li kanal lambası sıraları.
- Sol yarı: `OPEN` kapağı (altında `MODE S/W` ve `USB`), yan yatan RJ45, altta iki ucu vidalı 5 kutuplu klemens: `-`, `+`, `SG`, `TX`, `RX`. RS-485 ile RS-232C bu tek fiştedir [B].
- Sağ yarı: DN32H'de 40 kutuplu konnektör (A sağda, B solda, 20 üstte). H2 tiplerinde üstte 9 kutuplu giriş, altta 10 kutuplu çıkış klemensi.
- DR14H2'nin çıkış fişi 10 kutupludur [B, XEM-DR14H2 ölçü çizimi]; hangi ucun ne olduğu belgede yoktur, adları boş bırakıldı.

## ls-xbc

**`body: "e"`, `"su"`**, ön yüz klemensleri açıkken çizilir [G, XBC kılavuzu s. 4-7, 4-9 ve A2-1 ile A2-3]

- Ölçü [B]: DR10E ve DR14E 100 x 90 x 64; 20 ve 30 nokta 135 x 90 x 64; DR40SU 161 x 90 x 64; DR60SU 210 x 90 x 64. Ray ayaklarıyla yükseklik 100.
- Açık gri gövde. Sol üstte kırmızı `XGB` etiketi, model adı, altında kare `PWR`, `RUN`, `ERR`. Kanal lambaları da karedir.
- Sol altta 25,7 x 31 mm bölme: `RUN / STOP` anahtarı, yanında dik USB Mini-B (yalnız SU), altında yuvarlak RS-232C soketi.
- Üstte ve altta iki sıra klemens, adım 7,6 mm. Bir sıradaki vida: 100 mm'de 7, 135'te 12, 161'de 15, 210'da 21. Üst klemenste önce 3 + 2 haberleşme ucu, sonra girişler; altta 2 + 1 besleme, çıkışlar, 1 + 1 ile 24 V.
- SU klemensleri iki ucundan vidalıdır, E'de vida yoktur.
- Seçenek yuvası 100 mm'de bir, ötekilerde ikidir [B]; kapak olarak çizilir.
- XBC kanalları on altılıktır, çıkışlar 40'tan başlar. XEC onluk sayar, çıkışlar da 00'dan başlar [G].

**`body: "h"`**

- Ölçü [B]: 32H 114 x 90 x 64, 64H 180 x 90 x 64; ray ayaklarıyla yükseklik 100.
- Üst klemens kapağı y 0–28, ortasında küçük ▽; alt kapak y 72–100, ortasında △ [G]. Kapaklar açık gri, hafif çizgili.
- Orta bant y 30–70 daha koyu [G]. Solda x 0–25 menteşeli kapak, üzerinde `▷ OPEN`. Altında USB, RS-232C yuvası ve RUN/STOP anahtarı vardır; kapalı çizin.
- Kapağın sağında kırmızı `XGB` etiketi x 27–37, y 33–39; altında model adı [G].
- LED'ler x 28–32, y 50, 56, 62: `PWR` kırmızı, `RUN` yeşil, `ERR` kırmızı [yer G, renk B].
- Kanal LED'leri [G]: x 38–60. `IN` iki sıra, y 33–43. `OUT` iki sıra, y 58–70. Numaraları belgeyle karşılaştırılmadı [T].
- Sağ kenarda genişleme kapağı x 90–99, y 35–65 [G].

**`body: "u"`** [G, 2015 kataloğu s. 64 ve 101, eğitim belgesi s. 20]

- Ölçü: 150 x 90 x 64 [B].
- Solda ince dikey çizgili koyu kenar, sonra 43 mm açık gri besleme bölümü: kırmızı `XGB` şeridi, model adı, üç sütun delik, altta besleme kapağı.
- Orta ve sağ bölümün üstünde siyah bant: solda `PWR`, `RUN`, `ERR`; yanında `SD` başlığı altında `STATE` ve `RD/WR`; sağda 16'şar kanal lambası.
- Orta bölüm: `OPEN` kapağı; altında dik SD yuvası, `MODE S/W` ve USB. Aşağıda yan yatan iki RJ45, `TX1` ve `TX2`.
- Sağda iki sütun yeşil klemens: solda girişler, sağda çıkışlar; üstte 8 kutup (0–7), altta 10 kutup (8–F ve ortak uçlar).
- RS-232C ile RS-485 alt yüzdeki 5 kutuplu tek fiştedir [B].

## ls-xec

- Yerleşim ls-xbc ile aynıdır; tek çizim iki aileye yeter. Ölçüler XEC kılavuzlarından okundu [B].
- Fark model adındaki `XEC` yazısı ve E ile SU tiplerinde kanal numaralarının onluk olmasıdır [G, s. 4-7].

## ls-xgk

- Ölçü: 27 x 98 x 90 [B]. Yalnızca CPU modülü.
- Gövde [G]: açık gri, dar. Sol üstte model adı (`params.label`), siyah; üst kenarda mandal.
- Sağda koyu dikey şerit, x 19,4–23,2 mm, y 0,6–25,4 mm; içinde altı lamba alt alta, adları solunda.
- Lamba sırası [B, XGK s. 4-6]: `RUN/STOP` yeşil veya kırmızı, `REM` sarı, `ERR` kırmızı, `PS` kırmızı, `BAT` kırmızı, `CHK` kırmızı.
- Şeridin altından aşağı beş ince çizgi iner. y 44,1 mm'deki düz çizginin altı açılan kapaktır; CPUE, CPUS, CPUA, CPUH ve CPUU'da DIP, `RUN/STOP`, `RST/D.CLR`, USB ve RS-232C bu kapağın arkasındadır. Kapalı çizilir.
- **CPUUN** [G, s. 4-9]: dikiş çizgisi basamaklıdır, kapak kısadır (y 54–67,3 mm). Altında RS-232C yerine yan yatan RJ45 vardır, mandalı sağdadır. Yanında üstte sarı `LINK`, altta yeşil `TX/RX`; soketin altında `10/100 BASE-TX`.

## ls-xgi

- ls-xgk çizimini kullanın, yalnızca `params.label` değişir. Lambalar [B, XGI s. 4-4] ve CPUUN'un RJ45'i [G, s. 4-7] aynıdır.
- Kapak 3,5 mm daha aşağıdadır: y 47,6 mm, CPUUN'da y 57,5–70,8 mm. CPUUN'un RJ45 mandalı soldadır [G, s. 4-4, 4-7].
- Ölçü: 27 x 98 x 90 [B, s. A2-1].

## ls-xgr

- Ölçü tahmin: 55 x 98 x 90 [T]; kılavuzda ölçü çizimi bulunmadı. Yerleşim kılavuzdaki resimden okundu [G, s. 4-3 ile 4-6].
- Üstte siyah pencere: model adı; `1` ve `2` numaralı `ACT`, `LINK` çiftleri (sarı, yeşil), `RING`, `RED`, `MASTER`, `CPU-A`, `CPU-B`; sağda dört haneli gösterge.
- Sol sütunda alt alta `Sync.` (her iki tipte çift optik soket), `PORT1` ve `PORT2`. İkisi genişleme ağı içindir: `media: "copper"` ise yan yatan RJ45, `"fiber"` ise optik soket.
- Sağ sütunda üst kapak ve `RUN/STOP`, `WAR`, `ERR` lambaları; ortada `RUN REM STOP` kilidi; altta ikinci kapak. `REM` lambası yoktur.
- DIP ile `RESET/D.CLR` üst kapağın, USB ile yuvarlak RS-232C soketi alt kapağın arkasındadır; kapalı çizilir.

## ls-xmc

- Ölçü: 188 x 96 x 85 [B, kurulum kılavuzu s. 2]. Genişlik x yükseklik x derinlik; alttaki ray mandalıyla yükseklik 101.
- Düzen [G, aynı sayfa]: solda besleme bölümü, "LS", `XGT`, model adı, altta `OPEN`. Besleme klemensi ve PE vidası alt yüzdedir.
- Orta bölüm üst kapağı açıkken çizilir: `PWR`, `RUN`, `ERR`, `STATE`, `RD/WR` lambaları; `RUN STOP RST` anahtarı, yuvarlak `SD CMD` düğmesi, micro SD yuvası, dik USB Mini-B. `RUN` yeşil, öteki dört lamba kırmızıdır [B, XMC yardımı, Hardware Overview].
- Altında üst üste iki RJ45: `Ethernet` ve `EtherCAT`; her birinin `RUN` ve `ACT` lambası vardır.
- Sağda siyah gövdeli, turuncu mandallı, iki ucu vidalı klemensler: `IN` 8 ve 10 kutup, `OUT` 8 ve 10 kutup, en sağda 6'şar kutuplu iki fiş. `variant: "a"` ise `A/D` ve `D/A`, `"c"` ise `RS-232C` ve `RS-485`.
- `OUT` ile sağdaki fişler arasında iki sütun kanal lambası.
- Gövde koyu gri [T].

## ls-xp

- Ölçü [B]: XP30 181 x 140, XP40 203,5 x 153,5, XP50 240 x 174, XP70 ve XP80 317 x 243.
- Çerçeve [G]: mavimsi gümüş, mat; köşe yarıçapı 5 mm. Ekran gerçek boyunda ve ortadadır.
- Ekranın üstünde ve altında 9 mm'lik gri şerit vardır: üsttekinin solunda seri adı (`XP30` gibi), alttakinin ortasında "LS" [G, katalog s. 38].
- XP40'ta şerit yoktur [G, katalog s. 38]: çerçevenin üstünde ve altında eğik çizgili dar bant, sağ altta "LS". Adın yeri [T].
- Durum lambası ekranın solundadır [G, s. 2-1, 2-3 ve katalog s. 38], merkezi mm olarak: XP30 26,8 / 121,8, XP40 11 / 96,9, XP50 11,5 / 126,6, XP70 ve XP80 19,1 / 186,4. Yeşil çalışıyor, kırmızı hata [B].
- Portlar altta ve arkadadır, önden görünmez.

**`keys: true` (XP10)** [G, kılavuz s. 2-1]

- Ölçü: 150 x 93 x 35 [B, s. 3-2]. Gri çerçeve, ince yatay çizgili açık yüz; köşeler neredeyse diktir.
- Siyah alan içinde 4,1 inç, 192 x 64 noktalı yeşil LCD. Üstünde solda `XGT`, sağda "LS".
- Ekranın solunda `F1`, `F2`, sağında `F3`, `F4`. Altta sekiz yuvarlak tuş: `ESC` yeşil, `ALM`, gri zemin üstünde ▲ ▼ ◀ ▶, `SET`, `ENT` kırmızı.

## ls-exp

- Ölçü [B]: 4 inç 128 x 102, 5 inç 165 x 132,5, 7 inç 208 x 154, 10 inç 276 x 218. eXP2'nin derinliği: 04 32,5 mm, 05 36,1 mm, 07 44,4 mm, 10 35,1 mm.
- Çerçeve [G]: koyu lacivert gri dış kenar, 4–5 mm; içinde kenara kadar siyah yüzey. Köşe yarıçapı 5 mm.
- eXP2'de çerçeve daha açık gridir, siyah yüzün üstünde ve altında geniş bant olarak görünür [G, eXP2 s. 2-1, 2-3, 2-5, 2-7]: 04 7,8 mm, 05 6 mm, 07 9,4 mm, 10 16,2 mm.
- Ekran gerçek boyunda ve ortadadır [G].
- Alt kenar ortasında gümüş "LS" [G].
- Besleme lambası üstte ortada küçük mavi nokta [B ve G, eXP s. 2-1].
- USB Mini-B soketinin kauçuk kapağı yatay ovaldir: 4 inçte yoktur, 5 inçte sol altta, 7 ve 10 inçte sağ altta [G].
- Diğer portlar altta ve arkadadır. 7 ve 10 inçte pil kapağının altında solda üstte reset, ortada pil, sağda altta ayar anahtarı vardır [G, eXP s. 2-6, 2-8, eXP2 s. 2-6, 2-8].

## ls-ixp

- Ölçü [B]: iXP50 240,5 x 180, iXP70 270,5 x 212,5, iXP80 313 x 239, iXP90 395 x 294. iXP2 ölçüleri hemen aynıdır.
- Çerçeve [G]: koyu. iXP2'de köşe yarıçapı 6 mm; iXP'de köşeler diktir, üstte ve altta eğik çizgili dar bant vardır. Ekran 4:3, gerçek boyunda, ortada; iXP'de 4 mm kadar sağda.
- iXP [G, s. 2-1, 2-3]: ön USB soketlerinin uzun dikey kapağı sol alttadır; yeşil güç lambası bu kapağın üst ucundadır.
- `sensor: true` (iXP70, 80, 90) ise sol üstte kare hareket algılayıcı penceresi [G, s. 2-3].
- `gen: 2` (iXP2) [G, s. 2-1]: kapak sağ kenarda, mavi güç lambası sağ üstte küçük çizgi.
- "LS" iXP2'de alt kenarın ortasında, iXP'de sağ alttadır [G, iXP2 s. 2-1, iXP s. 2-3 ve katalog s. 34].
- iXP70, 80 ve 90'ın arkasında `MONITOR` yazılı VGA soketi vardır [B, s. 2-4]. Kütüphanede VGA için port türü yoktur, notta yazar.
- Altta soldan sağa, iXP2 [B, s. 2-3]: ses, HDMI, USB, Ethernet, Ethernet, RS-232C, RS-422/485, besleme. Önden görünmez.
