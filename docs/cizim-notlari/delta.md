# Delta çizim notları

Veri dosyası: `library/delta.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesinin metninde, tablosunda veya ölçü çiziminde okundu (çoğu distribütör kopyası).
- **[A]** Yalnızca arama sonucundaki alıntıda görüldü.
- **[G]** Belgedeki resimde veya çizgi çizimde görüldü. Yüzdeler resimden gözle ölçüldü, yaklaşık ±3 puan hata taşır.
- **[T]** Tahmin veya genel ürün bilgisi. Çizimden önce gerçek ürün görseliyle karşılaştırın.

Bütün renk kodları ve işareti olmayan bütün yüzdeler **[T]** sayılır. Resmi hiç görülmeyen aile: AX-5 dilim modülü. DOP-A, DOP-W ve DOP-B için yalnızca çizgi çizim görüldü; renkleri tahmindir.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez; marka yazısının yeri boş bırakılır veya düz metinle model adı yazılır.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| DVP-S gövde, kırık beyaz | `#F2F1EC`, kenar çizgisi `#C9C8C2` |
| DVP-S klemens, yeşil | `#8FD18A`, vida yuvası `#4E7F4C` |
| DVP-ES2, EX2, EC gövde, koyu gri | `#3A3B3F`, orta panel `#1C1D20` |
| DVP-ES2 klemens şeridi, açık gri | `#C9CACB` |
| ES3, EC5, AX mavi şerit | `#1E87C8` |
| DVP-EH3, PM gövde, açık gri | `#E3E4E1`, dumanlı kapak `#6E7478` %60 saydam |
| AS gövde | `#3B3D41`, yaylı klemens `#1E1F21` ve turuncu `#E8762B` |
| AX gövde | `#45474B` |
| DOP panel çerçevesi | `#3A3D40`, ince çizgi `#B9BDC0` |
| Kapalı ekran | `#15181B` |
| Yazı, koyu ve açık gövdede | `#E8E8E8`, `#2B2B2B` |
| LED kapalı | `#5E6266` |
| LED yeşil, kırmızı, turuncu, mavi | `#35C44A`, `#E2231A`, `#F28A00`, `#2F7DE1` |
| RUN/STOP kolu | `#D2232A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

DVP LED kuralı: POWER ve RUN yeşil, ERROR kırmızı, COM ve USB turuncu veya yeşil, giriş ve çıkış noktaları kırmızı [T].

**Yuvarlak COM1:** 8 uçlu mini DIN soketi [B]. Çapı yaklaşık 12 mm; siyah daire, içinde 8 küçük nokta ve üstte çentik [G].

**DVP-S ortak gövde:** Yükseklik 90, ray mandallarıyla 96, derinlik 60 [B]. Mandallar sağ üstte ve altta 3 mm dışarı taşar [G]. Yan yüzler dikey havalandırma oluklarıyla kaplıdır, önden görünmez [G].

**DVP-S klemensi:** 9 uçlu yeşil fişler, 11 mm geniş, uç aralığı 3,5 mm; bir kenarda dar vida şeridi, öteki yanda kare tel girişi [G]. Uç adları fişin solunda, beyaz yüzdedir; her ortak uç kendi çıkışlarıyla bir ayraç içindedir [G]. `IN`, `OUT`, `A/D`, `D/A` koyu zeminde beyaz yazılır [G]. Nokta (•) işlevsiz uçtur [B].

**Çizdiğimiz anahtarlar:** RUN/STOP kolu ve potansiyometreler çizimde `switch` parçasıdır; teknik bilgi onlara bu adla bağlanır, yoksa sayfa üzerlerine ikinci bir anahtar çizer. Sıra: önce RUN/STOP, sonra `0` ve `1`.

## delta-dvp-ss2

- Kaynak: DVP-SS2 montaj sayfası s. 2–3.
- Ölçü: 14 ve 12 nokta 25,2 x 90 x 60; 28 nokta 46 x 90 x 60 [B].
- 14 ve 12 nokta [G, yazılar B]:
  - Sol üstte `POWER`, `RUN`, `ERROR`; altında beyaz RUN/STOP sürgüsü; model adı `DVP-14SS2` dikey, aşağıdan yukarı okunur.
  - Sağda tek sütun, iki fiş: girişler (`S/S`, `X0`–`X7`) ve çıkışlar. Uç adları fişin üstündeki beyaz etikettedir; nokta lambaları gövdenin sağ kenarında, adsızdır.
  - Altta siyah kare içinde COM1; çıkış harfi (R, T veya S) sağ altta küçük koyu karede.
- 28 nokta [G, yazılar B]: iki sütun, dört fiş. Soldaki fişlerin tel girişi solda, sağdakilerin sağdadır.
  - Bütün lambalar iki kenardadır ve adı lambanın altında yazar: solda `PWR`, `RUN`, `ERROR`, `COM1`, `COM2` ve `X0`–`X17`, sağda `Y0`–`Y13`.
  - Altta COM1 ve sağında kırmızı RUN/STOP kolu. Potansiyometre yoktur.
- Baskıdaki `PWR`, çizim verisinde `POWER` adını taşır; arıza listesi lambayı bu adla bulur.

## delta-dvp-sa2

- Kaynak: DVP-SA2 montaj sayfası s. 2–3.
- Ölçü: 12 nokta 37,4 x 90 x 60; 28 nokta 46 x 90 x 60 [B].
- 12 nokta [G, yazılar B]:
  - Fişler 7,3 mm genişliktedir; 28 noktada 11 mm.
  - Sol üstte `POWER`, `RUN`, `ERROR`, `COM1`; altında kırmızı RUN/STOP kolu; model adı `DVP-12SA2` dikey.
  - Sol altta üst üste iki potansiyometre, solunda `0` ve `1`: gri yay altında pirinç vida.
  - Tek sütun, iki fiş; solunda `IN` ve `OUT` ayraçları. Son üç uç COM3'tür (`SG COM3+ COM3-`).
  - Nokta lambaları sağ kenarda, adsız. En alttaki ikisi `COM2` ve `COM3`'tür; adları altlarında dikey yazar. Röle tipinde `•` ve `SG` hizasındaki iki delik boştur [G: s. 2]; transistör tipinin şeridi belgede yoktur.
  - COM1 sağ altta siyah kare içinde, çıkış harfi sol altta.
- 28 nokta `delta-dvp-ss2` 28 nokta ile aynıdır [G].

## delta-dvp-sx2

- Kaynak: DVP-SX2 montaj sayfası s. 2.
- Ölçü: 70 x 90 x 60; montaj kulaklarıyla yükseklik 109,4 [B].
- Model adı sol üstte. Lambalar: `POWER`, `RUN`, `ERROR`, `USB`, küçük bir aradan sonra `RS-232`, `RS-485` [G].
- Nokta lambaları: girişler iki sütun, çıkışlar iki sütun, sekizli numara lambanın sağında; çerçevesizdir. Boş delikler 20 noktalı tipte de vardır, numarasız kalır [G].
- Altında solda dik mini USB, sağında kırmızı RUN/STOP kolu; en altta yan yana iki potansiyometre, altlarında `0` ve `1` [G].
- Klemens: iki sütun, dört fiş. Solda analog uçlar, `A/D` ve `D/A` ayraçlarıyla; sağda üstte `IN`, altta `OUT` [G].
- COM1 sol sütunun altında siyah kare içinde; çıkış harfi sol altta [G].

## delta-dvp-se

- Kaynak: DVP-SE montaj sayfası s. 1–4.
- Ölçü: 12 nokta 37,4 x 90 x 60; 26 nokta 46 x 90 x 60 [B].
- 12 nokta [G, yazılar B]: lambalar, RUN/STOP kolu, ayraçlar ve sağ kenardaki `COM2`, `COM3` lambaları `delta-dvp-sa2` 12 nokta gibidir. Nokta lambalarının üstünde koyu zeminde `IN` ve `OUT` yazar, her giriş lambasının altında da küçük bir ad vardır [G: s. 2]; adlar resimde okunmaz, nokta adı olarak yazıldı [T].
  - Kolun altında dik mini USB (`COM1`); potansiyometre yoktur; model adı `DVP-12SE` dikey.
  - Sol altta yan yatmış RJ45, altında `Ethernet`. `COM3+` ve `COM3-` yazıları sokete yer açmak için yukarıdadır, ince çizgiyle uçlarına bağlanır.
- 26 nokta [G, yazılar B]: lambalar iki kenarda, adları altlarında; solda `PWR`, `RUN`, `ERROR`, `USB`, `COM2`.
  - Solda 15 uçlu tek blok (`S/S X0–X7 X10–X15`), sağda çıkışlar için 9 uçlu iki blok.
  - Sol bloğun altında dik mini USB ve yan yatmış RJ45, sağında RUN/STOP kolu.
- COM2 ve 24 V beslemesi alt yüzdedir; 26 noktada COM3 yoktur [B].
- RJ45 lambalarının rengi [T].

## delta-dvp-se2

- Kaynak: DVP-SE2 montaj sayfası s. 1–2. Ölçü: 80 x 90 x 60 [B].
- Düzen `delta-dvp-sv3` ile aynıdır, farklar [G]:
  - Lambaların altında RUN/STOP kolu, onun altında dik mini USB; microSD yuvası yoktur.
  - İki RJ45 tek metal blokta yan yana, sırt sırta yatar; üstünde `Ethernet` yazar.
- S tipinin çıkış uçları: `UP0 ZP0 Y0–Y7`, iki nokta, `UP1 ZP1 Y10–Y13` [B].
- Alt yüz (SX3 ve SV3'te de aynı) [B: montaj sayfaları s. 2]: sökülebilir 2 x 5 uçlu fiş, uç aralığı 3,5 mm. Sol sütun `COM1 + -`, `RSG`, `CAN + -`; sağ sütun `COM2 + -`, `CSG`, iki kez `120Ω`. Arkasında üç uçlu besleme fişi.

## delta-dvp-sv2

- Kaynak: DVP-SV2 montaj sayfası s. 2. Ölçü: 70 x 90 x 60 [B]. Yerleşim `delta-dvp-sx2` gibidir [G].
- Farklar [G, yazılar B]: mini USB yoktur. Lambalar `POWER`, `RUN`, `ERROR`, `BAT.LOW`, `RS-232`, `RS-485`. İki sütun da dijitaldir: solda `X0`–`X17`, sağda `Y0`–`Y13`. COM1 biraz daha soldadır.
- `analog_inputs: 2` olan tipte sol alt fiş `X10 X11 • V0+ I0+ VI0- V1+ I1+ VI1-` olur [B].

## delta-dvp-sx3

- Kaynak: DVP-SX3 montaj sayfası s. 1–2. Ölçü: 80 x 90 x 60 [B]. Düzen `delta-dvp-sv3` ile aynıdır [G].
- Fark: sol klemens sütunu analog uçlardır (`V0+`, `I0+`, `VI0-` ile başlar), `A/D` ve `D/A` ayraçlarıyla. Sağ sütunda üstte `IN` (`S/S`, `X0`–`X7`), altta `OUT` (`C0`, `Y0` ile başlar) [G]. Numarasız lamba delikleri de vardır [G].

## delta-dvp-sv3

- Kaynak: DVP-SV3 montaj sayfası s. 1–2. Ölçü: 80 x 90 x 60 [B].
- Model adı sol üstte, düz yazı; marka yazısı önde yoktur [G].
- Lambalar sol sütunda: `POWER`, `RUN`, `ERROR`, `USB`, `COM1`, `COM2` [G, adlar B].
- Altında kırmızı RUN/STOP kolu; sonra dik `MICRO SD` yuvası, dik mini USB ve yan yatmış RJ45, adları sağlarında dikey [G].
- Nokta lambaları: `IN` ve `OUT` için ikişer sütun, sekizli numaralar sağlarında. Son sütunun altında `CAN` lambası, adı ince bir çizgiyle altında [G].
- Klemens: iki sütun, 9 uçlu ikişer fiş, arada 4 mm boşluk. Solda `S/S X0–X7`, `S/S X10–X17`; sağda R tipinde `C0 Y0 Y1 Y2`, nokta, `C1 Y3 Y4 Y5` ve devamı [B].
- Çıkış harfi sağ altta koyu karede [G].

## delta-dvp-es2

- Ölçü: yükseklik 90, klemens ve kulaklarla 96–110, derinlik 78 [B]. Genişlik: 16 nokta 105; 24 nokta 125; 32 nokta 145; 40 nokta 165; 60 nokta 225; 80 nokta 302; Ethernet tipleri 20 nokta 125, 40 nokta 194, 60 nokta 255; CANopen tipi 145 [B].
- Gövde: koyu gri. Üstte ve altta öne doğru eğimli omuz, içinde siyah klemens boşlukları; dışında açık gri sökülebilir vidalı klemens şeridi. Şeritler y 0–14 ve y 86–100 [G]. Dört köşede vida [G].
- Orta panel: gömük siyah alan, x 25–87, y 35–70, sağ kenarı yuvarlak [G].
- Solda x 8–22: siyah `STOP`/`RUN` sürgüsü y 38–46, altında yuvarlak COM1 y 52–68 [G].
- Panel içi: solda model adı `DVP32ES2` ve yanında küçük kutuda nokta sayısı (`16DI/16DO`); gövdenin üçte ikisinde durum LED'leri `POWER`, `RUN`, `ERROR`, `COM1`, `COM2`, `COM3`, adları sollarında [G: DVP kataloğu, teknik bilgide `cates3`, s. 7].
- Nokta lambaları durum LED'lerinin hemen sağında: `IN` ve `OUT` ikişer satır, sekizli numara her lambanın üstünde. Satırlar `RUN`, `ERROR`, `COM2` ve `COM3` hizasındadır [G: montaj sayfası s. 2, katalog s. 7]. 16 noktadan fazlasında `20` grubu `0` grubunun sağına gelir [G: EC5 resmi; ES ve EX için T].
- Çıkış harfi: sağ kenarda açık renkli küçük kutu, y 45–58 [G].
- Klemens kutup sayısı, üst/alt, montaj sayfalarından [B]: 16 nokta 15/15, 24 nokta 21/17, 32 nokta ve 32C 23/25, 40 nokta 29/27, 60 nokta 41/37, 80 nokta 46/55; Ethernet tipleri 20 nokta 16/17, 40 nokta 28/27, 60 nokta 40/37.
- COM2 ve COM3 alt şeridin ilk uçlarıdır (`D+ D- SG`); üzerlerinde açık renkli küçük etiket vardır [B]. `variant: can`: ayrı CANopen fişi yoktur, CAN uçları alt şeridin başındadır ve portun da lambasının da adı `COM3`'tür; COM2'nin yalnızca iki ucu vardır [B: ES2-C sayfası s. 7, ES2 programlama kılavuzu s. 7-23].
- `variant: ethernet`: gövdenin sol ucuna bölüm eklenir; RJ45 yukarı açılır, ön yüzde soket görünmez [B: ES2-E sayfası s. 2].

## delta-dvp-ex2

- Ölçü: 20 nokta 145, 30 nokta 165; yükseklik 90, derinlik 78 [B].
- Düzen `delta-dvp-es2` ile aynıdır [G]. Panel yazısı `DVP20EX2` veya `DVP30EX2`; kutuda `analog_text` değeri de yazılır [T]. Kutup sayısı: 20 nokta 23/25, 30 nokta 29/27; analog uçların yeri montaj sayfasındaki sırayladır [B].

## delta-dvp-ec5

- Ölçü: EC3 14 nokta 95, 24 ve 30 nokta 150, 40 nokta 164, 60 nokta 240; derinlik 48,5 [B: EC3 sayfası s. 2]. EC5 32 nokta 150, 48 ve 60 nokta 240; derinlik 78 [B]. Yükseklik 90, kulaklarla 99–108 [B].
- Gövde: koyu gri, düz ve büyük boş ön yüz. Üstte ve altta klemens sırası, her biri yaklaşık %17 [G].
- Klemens kutup sayısı, üst/alt [B: EC3 sayfası s. 7–8, EC5 sayfası s. 2]: EC3 14 nokta 11/12, 24 ve 30 nokta 24/19, 40 nokta 27/27, 60 nokta 41/35; EC5 32 nokta 24/24, 48 ve 60 nokta 41/35. Yalnızca 240 mm gövdelerin şeridi sökülür [G].
- COM2 ayrı bir fiş değildir, şeridin son üç ucudur (`D+ D- SG`): 24, 30 ve 32 noktada üstte, 40, 48 ve 60 noktada altta. 14EC'de yoktur [B].
- Model adı solda, `DVP60EC` biçiminde, y 45–55 [G].
- LED'ler sağda: `POWER`, `RUN`, `ERROR`, adları sollarında; hemen sağında `IN` ve `OUT` için ikişer satır, numaralar lambaların üstünde. 60 noktada gruplar yan yanadır: `0 20 40`, altında `10 30` [G: EC5 sayfası s. 1, EC3 sayfası s. 2].
- COM1: sağ altta yuvarlak soket [G].
- `generation: ec5`: y 62 hizasında gövde boyunca mavi yatay çizgi; dik RUN/STOP sürgüsü COM1'in solundadır [G]. EC3 sayfası RUN/STOP anahtarı göstermez, bu yüzden EC3'te çizilmez [B].

## delta-dvp-es3

- Ölçü: 32 nokta 165; 48 nokta 216; 64 nokta 267; 80 nokta 310; 22EX3 165; 28EX3 ve 36EX3 216; yükseklik 90, derinlik 78 [B].
- Gövde ve klemensler `delta-dvp-es2` gibidir [G].
- Fark: siyah panelin üst kenarında mavi şerit, panel yüksekliğinin %6'sı [G].
- Solda `STOP`–`RUN` sürgüsü, altında mini USB (`USB`) [G]. `MICRO SD` yuvası üst omuzdadır; paneldeki yazı ona işaret eder [G].
- LED'ler: `POWER`, `RUN`, `ERROR`, `USB`, `COM1`, `COM2`; adları sollarında, sağda `IN` ve `OUT` satırları `delta-dvp-es2` gibi [G]. ES3'te sütunun sonunda `LINK/ACT` vardır, `CAN` son nokta satırının sağında tek başına durur. EX3'te tersidir: sütunun sonunda `CAN`, sağda `LINK/ACT` başlığı altında `E1` ve `E2` [G: ES3 ve EX3 sayfaları s. 1]. TEC'in lamba sütunu hiçbir resimde okunmadı [T].
- Ethernet soketleri yukarı açılır; ön yüzde yalnızca üst omuzdaki çıkıntı ve ağzı görünür [B: ES3 ve EX3 sayfaları s. 1–2]. EX3'te `1` ve `2`, TEC'te `EtherCAT` ve `Ethernet` yazar [G].
- AC beslemeli tiplerde sol üstte kırmızı 4 kutuplu besleme fişi [G]. DVP32ES311T'nin bu bloğu yoktur [B].
- Klemens kutup sayısı, besleme + üst/alt [B]: 32 nokta 4+20/28, 48 nokta 4+29/38, 64 nokta 4+37/48, 80 nokta 4+48/55, 22EX3 4+16/28, 28EX3 ve 36EX3 4+26/38. DVP32ES300TEC 4+17/28 [B: DVP kataloğu 2025 s. 8].
- COM1, COM2 ve CAN alt şeridin ilk uçlarıdır; 80 noktada CAN üst şerittedir [B].
- Besleme bloğu çizimde en son sayılır: ES311T'de olmadığı için diğer blokların sırası böylece her tipte aynıdır.
- Tip kutusu: sağ kenarda `type_text` değeri (`R`, `T`, `TEC`, `MT`) [G].

## delta-dvp-eh3

- Kaynak: DVP-EH3 montaj sayfası s. 2 (Şekil 1 ve 2), DVP kataloğu 2022 s. 8, DVP programlama kılavuzu s. 11-3 ve 11-4 (uç adları).
- Ölçü: yükseklik 90, derinlik 82; genişlik 113 (16 ve 20 nokta), 143,5 (32), 158,8 (40), 174 (48), 212 (64), 276 (80) [B]. Vida delikleri genişlikten 10 mm içeride, dikey aralık 80 [B].
- Gövde `delta-dvp-pm` ile ortaktır: açık gri, altta ve üstte dumanlı kapaklı, iki sıralı ve şaşırtmalı vidalı klemens; adlar klemens ile orta bant arasında iki satırdır [G]. Uç sayısı ve sırası her nokta sayısı için kılavuzdaki gibidir, `L` ve `N` siyah zemindedir [B].
- Orta bantta üç kapak vardır, üzerlerinde ok: solda haberleşme kapağı, ortada kart kapağı (marka yazısı ve sağ altta `DVP-32EH` gibi ad), sağda genişleme kapağı [B, ad G].
- Lambalar orta kapağın sağında: `POWER`, `RUN`, `ERROR`, `BAT.LOW`, altında `IN` ve `OUT` noktaları [G].
- Kapakların arkası [B, Şekil 1'den ölçüldü]: üstte `COM2` iki vidası, RUN/STOP (yatık), `VR0` ve `VR1`, `COM1`, pil, kart yuvaları, sağda dik genişleme soketi.
- 32 noktanın üstünde nokta lambalarının dizilişi ve 80 noktada klemensin yeri belgede yoktur [T].

## delta-dvp-mc

- Ölçü: 128 x 110 x 68,4; mandallarla yükseklik 116,2 [B].
- Üst şerit: y 0–17, parlak siyah; solda model adı, x 20–45 durum LED'leri [G].
- Gövde beyaz. Solda x 5–17 dik duran iki 15 uçlu, üç sıralı D-sub: üstte mavi `COM/SSI`, altta siyah `Encoder` [B: DVP15MC11T kılavuzu s. 2-3, 6-8]. Uç 1 sağ alttadır, 5 sağ üstte, 11 sol altta, 15 sol üstte [B].
- `COM/SSI` soketini RS-232, RS-485 ve SSI kodlayıcı paylaşır. Teknik bilgide bunlar üç ayrı bağlantıdır; bu yüzden çizimde aynı yerde üç parça vardır, ikisi saydamdır.
- Ortada boş beyaz kapak x 20–73, y 19–80; sağ kenarında uç adları [G].
- Yaylı klemens: x 75–87, y 20–78, yeşil gövde; turuncu düğmeler dışta, tel girişleri ortadadır [G: DVP kataloğu 2022 s. 16, 50MC sayfası s. 1]. Üstte girişler 2 x 9, altta çıkışlar 2 x 5 [B].
- Sağda dikey `SD` yuvası x 90–96, y 20–48; altında vidalı 3 uçlu besleme fişi `24V 0V ⏚` [B]; fiş gridir [G].
- Alt çıkıntı: y 81–94, dört RJ45 yan yana x 20–72. 15MC'de `LAN1`, `LAN2`, `CANopen`, `Motion`; 50MC'de `EtherCAT`, `Ethernet` ve tek CANopen portunun iki soketi [B: DVP kataloğu 2022 s. 16].
- Alt köşelerde montaj delikleri [G].

## delta-dvp-pm

- Ölçü: 10PM 143,5 x 90 x 82; 20PM 174 x 90 x 82 [B: DVP kataloğu 2022 s. 28, montaj sayfaları s. 2]. 20PM sayfası derinliği 82,2 yazar.
- Gövde `delta-dvp-eh3` ile ortaktır [B: montaj sayfaları s. 2]. Kapakların üzerinde ok vardır; 20PM'de en solda düz bir bölüm daha bulunur.
- Klemens: 10PM'de altta ve üstte 24'er uç, 20PM'de 32'şer uç; iki sıra şaşırtmalıdır, adlar montaj sayfalarındaki sıradadır [B]. DVP20PM00M'nin çıkışları `Y2` ile başlar [B]. `L` ve `N` yalnızca 10PM'de siyah zemindedir [B].
- Orta kapağın sağ altında `model_text` (`DVP-10PM` veya `DVP-20PM`) [G].
- LED'ler sağda: 20PM'de `POWER`, `BAT.LOW`, `X READY/ERROR`, `Y READY/ERROR` ve eksen girişleri; 10PM'de `POWER`, `RUN`, `ERROR`, `BAT.LOW`; altında giriş çıkış noktaları [B].
- COM1, RS-485, MANU/AUTO anahtarı, pil ve genişleme soketleri kapakların arkasındadır; çizilmez [B].

## delta-as200

- Ölçü: 88 x 88 x 75, klemenslerle derinlik 95,5 [B: AS donanım kılavuzu s. 3-11].
- Gövde koyu gri. Sol bölüm x 0–38, `delta-as300` ile aynı düzen: LED'ler, model adı, kapak, RJ45, nokta lambaları [G].
- `CAN` lambası `OUT` grubunun sağ alt köşesindedir, adı altında yazar [G: s. 3-15].
- Sağ bölüm: iki dikey yaylı klemens, her biri 2 x 9 uç, merkezleri x 46,7 ve 71,3 mm, uç aralığı 5,27 mm [B: s. 3-11]; siyah gövde, turuncu düğmeler, altta ve üstte gri çıkarma kolu [G]. 228 tiplerinde `IN` ve `OUT`, 218 tiplerinde `AIO` ve `DIO` [B].
- İşlev kartı yuvası yoktur [B].

## delta-as300

- Ölçü: 80 x 88 x 75; ray mandallarıyla yükseklik 98,3, konnektörle derinlik 92 [B, ölçü çizimi AS332 ve AS324 için].
- Gövde koyu gri, üç dikey bölüm: x 0–42, x 42–70, x 70–100 [G].
- Sol bölüm [G]:
  - LED'ler x 5–8, y 6–28, altı satır: `POWER`, `RUN`, `ERROR`, `BAT. LOW`, `COM1`, `COM2`. POWER mavi, RUN yeşil yanar; diğerlerinin rengi [T].
  - Marka yeri x 20–40, y 8–14; model adı x 22–40, y 24–30.
  - Kapak x 1–25, y 33–73, üzerinde `PULL` ve sağa bakan ok. Arkasında mini USB, microSD, RUN/STOP ve iki potansiyometre [B: s. 3-9].
  - RJ45 x 6–24, y 76–95, üstünde `Ethernet`.
  - Nokta lambaları iki grupta: üstte `IN`, altta `OUT`. Her grup 8'erli iki sütundur (0–7 ve 8–15), numara lambanın sağında, grubun solunda ayraç [G: s. 3-9, 3-14, 3-15].
- Orta bölüm: iki işlev kartı yuvası üst üste, x 48–66, y 10–48 ve y 54–90; boşken düz kapak [G].
- Sağ bölüm: `connector: mil40` için dikey 40 uçlu siyah IDC konnektör, üstte ve altta mandal, çentiği sağda. `40` sol üstte, `2` sol altta, `1` sağ altta yazar [B: s. 3-9, 3-14]. `terminal` (AS320) için 2 x 12 yaylı klemens, turuncu düğmeli; satırlar yukarıdan `S/S S/S`, `X0 X1` … `X6 X7`, `C0 C0`, `Y0 Y1` … `Y10 Y11` [B: s. 3-14]. `none` için düz yüz [T].
- RS-485 klemensi alt yüzdedir: 5 uçlu fiş, uç aralığı 3,5 mm, öne yakın üç uç `COM1`, kalan ikisi `COM2` [B: s. 5-25, 5-26]. AS200'de yanında `CAN` için ikinci bir fiş vardır [B].
- Kapağın arkasındaki RUN/STOP, microSD ve mini USB dik durur [B: kılavuzdaki fotoğraf, PDF s. 203].

## delta-ah500

- Kaynak: 2012 tarihli AH500 donanım kılavuzu s. 3-5 ve 3-6 (AHCPU500, 510, 520, 530), AH500 yedekli sistem kılavuzu 2020 s. 2-2 ve 2-3 (AHCPU560), AH hareket denetleyicisi donanım kılavuzu 2017 s. 3-14 – 3-16 (AH10EMC). AHCPU5x1 aynı çizilir; portları 2020 kataloğundan okundu, yüzü okunmadı [T].
- Ölçü: CPU'lar 40 x 110 x 103; AH10EMC 35 x 110 x 103 [B].
- Lambalar sağ üstte, adları solunda: `RUN`, `ERROR`, `BUS FAULT`, `SYSTEM` ve port lambaları (`COM1`, `COM2` veya `COM`); 560'ta ayrıca `MASTER` ve `SYNC` [B].
- DIP anahtarları, `RST`, `CLR` ve RUN/STOP üst kapağın arkasındadır, çizilmez [B].
- Soketler solda, kart yuvası ve mini USB sağdadır [B]. RS2 tiplerinde üstteki 9 uçlu D-sub `COM2`, alttaki `COM1`; EN tiplerinde üstte RJ45, altta `COM` [B]. D-sub dik durur: beşli sıra sağda, 1 numaralı uç bu sıranın en altında [B: donanım kılavuzu s. 3-5, 5-9].
- COM lambaları boşta sönüktür; veri geçerken yanıp söner.
- `network: redundant` (560): solda 5 uçlu yeşil `COM` klemensi (`D- D+ SG RX TX`), altında `SYNC` fiber yuvası, sağda üst üste iki RJ45; USB ve kart kapağın arkasındadır [B].
- `kind: motion` (AH10EMC): solda 36 uçlu `CN1`, sağında mini USB, RUN/STOP ve micro SD, altta `EtherCAT` ve `Ethernet` [B].

## delta-ax3

- Ölçü: AX-304EL 85 x 88 x 100; AX-308EA, 316EA ve 364EL 110 x 88 x 100; AX-332E 135 x 88 x 100 [B: AX-3 kılavuzu s. 2-9, 2-13, 2-14; AX kataloğu 2026 s. 14].
- Dar gövde [G, yazılar B]: üstte mavi şerit. LED'ler solda `POWER RUN ERROR BAT. LOW RS-232 RS-485`; oval çukurda dik RUN/STOP (`RUN` üstte, `STOP` altta) ve mini USB sağ üstte; altında parmak oyuklu micro SD yuvası.
- Ortadaki 5 uçlu yaylı blok besleme değil COM'dur: `RX TX SG` RS-232, `- +` RS-485 [B: s. 2-17]. Besleme fişi sol yandadır, önden görünmez [B].
- Sağ altta EtherCAT, onun altında iki Ethernet soketi [B].
- Sağ bölümde turuncu yaylı klemens: girişler 2 x 9, çıkışlar 2 x 5 [B: s. 2-17]. AX-304EL'de D-sub yoktur; diğerlerinde dik duran 15 uçlu iki D-sub, üstte `SSI`, altta `Encoder` [B].
- Geniş gövde (AX-332E) [B: AX kataloğu 2026 s. 14 ve 16]: solda `PULL` yazılı kapak, USB, `X1` ve `X2`; ortada model adı ve `POWER RUN ERROR BAT.LOW FB1 FB2`; sağda 2 x 13 uçlu fiş ve altında EtherCAT. Fişin sırası `TX SG RX A B Z 0–5` ve son satırda `S/S`, `C0`; resim büyütülerek okundu. Sağ sütundaki adların baş harfi mandalların arkasında kalır, soldakilerin eşi olarak yazıldı; uç sayısı kılavuzla doğrulanmadı [G].
- AX-332E'nin kart yuvası resimde görünmez, bu yüzden çizilmez [G].

## delta-ax-c

- Ölçü: tablo 100 x 73 x 100 yazar [B]. Resimde gövde dar ve yüksektir, bu yüzden 73 geniş, 100 yüksek alındı [G].
- Kaynak: AX kataloğu 2026 s. 12, resim yakından görüldü [G, yazılar B].
- Koyu gri gövde, üstte mavi şerit. Üstte yatay RUN/STOP, altında `Micro SD` yuvası; solda `POWER RUN ERROR FB1`.
- Üç RJ45 üst üste: `Ethernet 1` ve `2` bitişik, `EtherCAT` ayrı.
- `GPIO` fişi 2 x 20 uç, turuncu düğmeli: `485`, `SG`, `A B Z`, `EMG`, `S/S`, girişler 00–15, `C0`, çıkışlar 00–07. En sağda giriş ve çıkış LED'leri.
- Besleme fişi sol yandadır, önden görünmez.

## delta-ax8

- `generation: p0`: 54,2 x 141 x 137,5 [B]. Resim yakından görüldü [G]:
  - Koyu gri yüz, sol kenarda 4 mm açık gri alüminyum şerit, üstte mavi şerit y 0–3.
  - Marka yeri x 12–40, y 6–9. Dikey SD yuvası x 20–28, y 12–27, solunda `SD CARD`.
  - LED'ler x 40–46, y 13–27: `PWR`, `RUN`, `ERR`, `FB1`, `FB2`.
  - `HDMI` dikey soket x 24–32, y 34–44. İki RJ45 üst üste x 24–44, y 49–68, solunda `GLAN 1` ve `2`.
  - Dört USB, iki sıra iki sütun, x 24–52, y 74–95, solunda `USB`.
  - Klemens x 62–80, y 6–70: iki sütun siyah yaylı klemens, turuncu düğme ve üst alt kol. Sol uç adları `TX+ GND RX+ A+ B+ Z+ X0–X7 VCC`; sağda `TX- GND RX- A- B- Z- Y0–Y7 GND`.
  - Altında ikinci küçük klemens x 60–78, y 72–82: solda iki kez `FG`, sağda `24V` ve `GND` [B: AX-8 kataloğu 2021 s. 4]. En altta `ECAT` RJ45 x 62–78, y 85–94.
  - Ön yüzde model adı basılı değildir [G].
- `generation: e30`: 77,7 x 141,5 x 140,5 [B: AX kataloğu 2026 s. 13, AX-8H1E30 için]. 2024 kataloğu 140,5 x 77,7 x 141 yazar. Resim yakından görüldü [G]:
  - Solda geniş soğutucu, sağda dar ön yüz. Dikey SD yuvası, yanında `PWR RUN ERR FB1 SD`; altında HDMI ve üst üste iki `GLAN`.
  - Klemens 2 x 9: `485+ SG X0 X2 X4 X6 Y0 Y2 VCC` ve `485- SG X1 X3 X5 X7 Y1 Y3 GND`. Altında `FG FG` ve `24V GND` fişi.
  - En altta dört mavi USB 3.0 ve çerçeve içinde iki `ECAT` soketi.

## delta-ax5

- Arama alıntısı yalnızca 12 mm genişlikte dilim giriş çıkış modülü der [A]. Resim görülmedi.
- Çizim [T]: 12 x 100 dikey koyu gri dilim, üstte LED sütunu, altta turuncu düğmeli yaylı klemens. Model yazısı boş bırakılır.

## delta-ax5-cpu

- Kaynak: AX kataloğu 2026 s. 14, 16 ve 17; resim yakından görüldü. Ölçü 125 x 100 x 105 [B].
- Aynı gövde: AX-516E, AX-532E, AX-564E ve AX-564EL [B]. Yalnızca AX-564E çizilir.
- Koyu gri gövde, solda üstte mavi şerit. `PULL` yazılı iki kapak [G]. USB, kart yuvası ve besleme girişi resimde görünmez; teknik bilgide ilk ikisi sol kapağın altında, yeri doğrulanmamış olarak durur.
- Sol üstte 5 uçlu yaylı COM bloğu: `RX TX SG` RS-232, `- +` RS-485 [G]. Sol altta dört RJ45: üst sırada `EtherCAT` ve `CAN`, alt sırada `Ethernet X1` ve `X2` [G]. CAN soketi RJ45 biçimindedir, 9 uçlu D-sub değildir [G].
- Durum LED'leri: `RUN ERROR BUS FAULT RS-232 TX RS-232 RX RS-485 TX RS-485 RX SD` [G].
- Sağda dilim biçiminde iki giriş çıkış bloğu, her birinde 16 yaylı uç [G]. Katalog giriş çıkış sayısını yazmaz.
- Parçaların çizim sırası teknik bilgideki sırayla aynıdır: RJ45 `X1`, `X2`, `EtherCAT`, `CAN`; klemens RS-232, RS-485, sol blok, sağ blok.

## delta-tp

- Ölçü: TP02G ve TP04G-AS2 147 x 97 x 35,5; TP04G-AL 163,6 x 108,6 x 37; TP04G-BL-C 175,8 x 108,8 x 37; TP04P 175,8 x 108,6 x 59,2; TP08G-BT2 210 x 122 x 45; TP70P 205,6 x 142,6 x 49; TP70P-RM0 derinlik 37 [B].
- Aşağıdaki yerler mm olarak ölçü çizimlerinden alındı [G]. Tuşlu tiplerin gövdesi dört yanda içe eğimlidir, düz yüz kenardan yaklaşık 6 mm içeride başlar.
- `body: silver`: bej gri yüz [G], ekranın arkasında boydan boya koyu bant (TP02G y 29–54, TP04G-AS2 y 28,5–68). Ekran alanı 72 x 22 ve 67 x 32 [B]. Solda üstte marka yeri, altında `TP02` veya `TP04`. Sağ üstte alt alta `ALARM`, `RS-232`, `RS-485` LED'leri x 115, y 14, 20, 26. Renkleri kırmızı, sarı, yeşil [B].
  - TP02G tuşları 11 x 11: üst sıra y 59–70 `Esc` ve `F0/0`–`F4/4`; alt sıra y 75–86 `F5/5`–`F9/9` ve `Enter`. Köşegenle ikiye bölünmüş tuşlar: sol üst sarı, sağ alt gri. Dört sarı ok tuşunun merkezi x 120, y 73. Yukarı tuşunda `Up` ve altında `Pg Up`, aşağı tuşunda `Pg Dn` ve altında `Down` yazar; TP04G-AS2 de böyledir [B].
  - TP04G-AS2: oval `Esc`, `Shift`, `Enter`; beş bölünmüş tuş `F0/F5`–`F4/F9`; okların merkezi x 120, y 48.
- `body: black` (TP04G-AL): siyah yüz, içte ince çizgi, ekran alanı 101,8 x 35,2 [B], x 31–133. Solda `POWER` ve `ALARM` LED'leri, yazıları altlarında. Altta açık renkli `F1`–`F5`; ikinci sıra `ESC` (kırmızı), aşağı, yukarı, sol (mavi), `ENT` (yeşil).
- `body: black_numeric`, TP04G-BL ve TP04P: ekran x 26–128, y 22–57; altında iki sıra açık renkli rakam tuşu `0`–`4` ve `5`–`9`. Sağda iki sütun: `F`, `ESC`; sol, sağ; yukarı, aşağı; sağ sütunun altında uzun `ENT`. TP04P'nin `ERROR` LED'i ön yüz resminde görünmez, çizilmedi.
- `body: black_numeric`, TP08G: ekran alanı 85,2 x 45,4 [B]; altında beş mavi tuş `F1`–`F5` ve ad alanları. Sağda 19 tuş: `7 8 9 ESC`, `D/4 E/5 F/6` yukarı, `A/1 B/2 C/3` aşağı, `0 . ±`, `SHIFT CLR` sol, iki sıra boyunda `ENT`.
- `body: touch`: bütün çerçeve yatay ince oluklu, ekranın çevresinde gümüş çizgi; 7 inç ekran 154 x 85 [B], merkez x 49,9, y 51,2; marka yeri altta ortada y 92. Tuş ve LED yoktur.
- `keys` toplam tuş sayısıdır [B].
- Soketler: TP04P'de RS-485 hatları tek 8 kutuplu klemenstedir; TP70P'de 9 uçlu D-sub ve USB-B alttadır [B].
- Giriş ve çıkış klemensleri arka yüzde dört dik bloktur: girişler solda, çıkışlar sağda, ilk uç üstte (TP04P kâğıdı s. 1, TP70P hızlı başlangıç s. 1-5) [B]. Blok ortaları TP04P'de x 35,9 ve 120,8, y 32,9 ve 76; TP70P'de x 59,5 ve 145,5, y 43,2 ve 87,3; iki ucun arası yaklaşık 3,5 mm [G].
- TP70P ve TP70P-RM0'da `RUN/STOP` anahtarı yan yüzdedir, önden bakınca solda: ön yüzeyden yaklaşık 21,5 mm, üstten 39,4 mm. Adı ve RESET düğmesi arka yüzdedir (hızlı başlangıç s. 1-3 ve 1-4, kılavuz s. 2-5) [B].

## delta-dop-a

- Ölçüler [B]: AS57 ve A57 184,1 x 144,1 x 47; A80 ve AE80 243,1 x 178,1 x 52,4; A10 297,1 x 222,1 x 51,1. Kaynak: hızlı başlangıç belgesinin ölçü çizimleri.
- Açık gri gövde, köşeler yuvarlak, içte ikinci bir kenar çizgisi [G]; renk `#C4C7C9` [T].
- AS57 [G]: düz folyo yüz x 13–172, y 20–125 mm; marka yeri altta ortada; sağda beş hap biçimli tuş `F1`–`F4`, `SYS`.
- A57, A80, AE80, A10 [G]: ekranın ve tuşların çevresinde, sol üstte marka yazısıyla kesilen ince çizgi; ekran çerçevesi üstte ve altta hafif bombeli; sağda eğik oval tuşlar. A57'de `F1`–`F4` ve `SYS`, A80 ve AE80'de `F1`–`F6` ve `SYS`, A10'da `F1`–`F7` ve `SYS`.
- Önde tek LED vardır: solda üstte, yanında `POWER` yazar [G]; rengi [T].
- Arka yüz [G], eğik görünüşten okundu, hata yaklaşık ±3 mm: AS57'de altta soldan sağa USB, USB Host, COM1, üst üste COM2 ve COM3 klemensi; A57'de COM2, COM1, USB; besleme fişi ikisinde de sağ kenarda dik durur. A80, AE80 ve A10'da besleme sol üstte dik durur, toprak ucu üsttedir; altta sağda USB, COM1, COM2/COM3.

## delta-dop-b

- Ölçüler [B]: B03 129 x 103 x 39; B07x515 184 x 144 x 50; B05 184 x 144 x 50; B07x411 ve B07x415 215 x 161 x 50; B08 227,1 x 174,1 x 61; B10S411 272 x 200 x 61; B10E515 299 x 224 x 46,8.
- Renk hiç görülmedi; siyah çerçeve [T], S401K gümüş [T].
- `bezel: side_ribs` (B03, B10) [G]: üstte düz bant y 0–16, altta düz bant y 84–100. Arada ekranın iki yanında yatay ince oluklar. Ekran B03 ve B10S411'de x 10–90, y 18–83; B10E515'te x 14–86, y 15–86. Marka yeri x 10–22, y 9–14.
- `bezel: ribs` (B07S411, B07E415, B08E515) [G]: çerçevenin tamamı yatay ince oluklu; ekran ortada; marka yeri sol üstte x 14, y 15, B08'de y 9,5.
- `bezel: ribs` ve `logo: bottom_center` (B05S100, B07E515) [G]: aynı oluklu yüz, marka yeri altta ortada y 89 ve y 94. B05'te LED solda x 7,5, y 34, yanında `POWER` yazar; B07E515'te sağda x 93,5, y 68,5.
- `bezel: silver_keys` (B07S401K) [G]: iki yanda içe eğimli geniş yan parçalar; ekran x 13–87, y 15–70; altında yuvarlak uçlu şerit içinde sekiz yuvarlak tuş y 77–91: `F1 F2 F3 F4`, sol ok, sağ ok, enter, `SYS`. LED'ler tuş şeridinin üst kenarında sağda: güç, işlem, alarm x 75, 79 ve 81, y 77.
- LED'ler [B]: güç yeşil; işlem mavi, haberleşmede yanıp söner; alarm kırmızı, yanıp söner. Yer: sağ altta, B03'te x 82, y 88; B10S411'de x 77, y 94; B10E515'te x 74, 78 ve 81, y 92; B07E415'te x 64, 69 ve 71, y 88; B07S411'de yalnızca güç x 71, y 88; B08E515'te x 76, 80,5 ve 83, y 93 [G]. S tipi B10 yalnızca güç LED'i taşır [B].
- Arka yüz [G]: altta soldan sağa 24 V klemensi, COM3, COM2, COM1 D-sub; üstlerinde sağda ses, USB host, USB slave, LAN. B03'te solda alt alta LAN, sistem tuşu, USB host, USB slave; sağda besleme ve COM.

## delta-dop-w

- Ölçüler: W105B 299 x 224 x 46,8; W127B 313,2 x 239,5 x 67,5; W157B 384,4 x 295,8 x 67,8 [B]. Renk siyah veya koyu gri [T].
- W105B [G]: ekranın çevresinde içe eğimli çerçeve, ekran x 14–86, y 14–86; marka yeri x 8–22, y 5–11. Altta y 90–94 ince bant; LED'ler x 73, 77 ve 80, y 92.
- W127B ve W157B [G]: ekran x 10–90, y 9–87; marka yeri x 11–22, y 3–8. Alt köşelerde iki oval hoparlör ızgarası x 11–21 ve x 79–89, y 89–93. LED'ler sağ hoparlörün altında x 80, 84 ve 87, y 95.
- LED'ler: güç, ardından işlem ve alarm [B]; renkler yeşil, mavi, kırmızı [T].
- Arka yüz [G]: solda havalandırma ızgarası; altta besleme, COM2 ve COM3 üst üste, USB, LAN1 ve LAN2 üst üste, ses; sağ kenarda dikey SD yuvası.

## delta-dop-103

- Ölçüler [B]: 103BQ ve 103WQ 137 x 103 x 37,1; 103SQ ve 103DQ ölçü çiziminde 129 x 103 x 37,8, tabloda 137 x 103 x 37,1; 105CQ 184 x 144 x 50. Çizimdeki değer kullanıldı.
- `bezel: thin_frame` (BQ, WQ) [G]: iki yanda 4 mm dikey kenar parçası; içte ince gri dikdörtgen çizgi x 7–93, y 5–95; ekran x 15–86, y 23–77; marka yeri x 14–31, y 11–17.
- `bezel: top_line` (SQ, DQ) [G]: ekran x 12–88, y 23–78; ekranın hemen üstünde y 19 hizasında mavi yatay çizgi; marka yeri x 13–30, y 9–15. Çizginin rengi [G], kodu [T].
- `bezel: framed` (105CQ) [G]: ince beyaz çerçeve çizgisi x 11–90, y 12–88, sol üstte marka yazısıyla kesilir; ekran x 19–81, y 21–79.
- Ekran alanı: 4,3 inç 95 x 53,9; 5,6 inç 113,3 x 84,7 [B]. Önde LED veya tuş yoktur [G].

## delta-dop-107

- Ölçüler [B]: BV ve DV 215 x 161 x 35,5; CV, EV, IV 215 x 161 x 61,2; EG 184 x 144 x 51,5; PV 196,6 x 136,6 x 38,8; WV 196 x 136 x 39; SV 215 x 161 x 36,5; 108IG 227,1 x 174,1 x 61.
- Gövde koyu gri, dış kenarda ince açık çizgi [G].
- `bezel: framed` [G]: çerçeve çizgisi x 8–92, y 13–87, sol üstte marka yazısıyla kesilir (x 13–28); ekran x 14–86, y 23–77. 108IG'de ekran x 13–86, y 14–85.
- `bezel: thin_frame`: WV'de içte ince çizgi x 4–96, y 4–95, ekran x 11–89, y 18–82, marka yeri x 11–26, y 8–14 [G]. EG'de ekran x 11–89, y 10–84 ve marka yeri altta ortada x 42–58, y 88–94 [G].
- `bezel: top_line` (PV) [G]: ekran x 11–89, y 16–82, üstünde kalın çizgi y 15; marka yeri x 11–25, y 7–12. SV'de ekran ortada x 14–86, çizgi y 20, marka yeri x 14, y 15 [G].
- Ekran alanı: 154,1 x 85,9; EG 141 x 105,8; 108IG 162 x 121,5 [B].

## delta-dop-110

- Ölçüler [B]: CS 272 x 200 x 61; IS 272,6 x 200,6 x 54; WS 270 x 180,9 x 47,25; DS 272,6 x 200,6 x 27,5; CG ve IG 299 x 224 x 46,8.
- `framed` [G]: çerçeve çizgisi x 6–95, y 11–90; marka yeri x 8–21, y 9–12; ekran x 9–91, y 18–82. CG ve IG'de çizgi x 8–92, y 8–92, ekran x 15–86, y 14–86.
- `top_line` (DS) [G]: ekran ortada, hemen üstünde y 14 hizasında iki ince çizgi; marka yeri x 9, y 10.
- `thin_frame` (WS) [G]: içte ince çizgi x 3–97, y 4–96; ekran x 9–92, y 15–85; marka yeri x 9–22, y 7–13.
- Ekran alanı: CS ve IS 226 x 128,7; WS 225,5 x 128,1; CG ve IG 211,2 x 158,4 [B].

## delta-dop-112

- Ölçüler [B]: 112 tipleri 317,4 x 246,4 x 52,7; 115 tipleri 387,7 x 295,7 x 63,5.
- Koyu gri dar çerçeve; içte ince çizgi kenardan %3 içeride [G]. Ekran 112'de x 11–89, y 12–87; 115'te x 11–89, y 11–88 [G]. Marka yeri x 11–21, y 6–10 [G].
- Ekran alanı: 245,8 x 184,3 ve 304,1 x 228,1 [B]. WX ve MX önden aynıdır [G].

## delta-dop-107h

- Ölçü: 257,4 x 170,3 x 71,8, acil durdurma ve askı dahil [B].
- Gövde: koyu gri, iki elle tutulan biçim; kâğıdın ön görünüşünden mm olarak alındı [G]. Üst kenar solda y 25; x 113'ten sonra yükselir, tepe acil durdurmanın üstünde (x 171, y 0), sonra sağa doğru y 20'ye iner. Yanlar hafif dışa, alt kenar yaklaşık 8 mm içe kavislidir. Gölge de bu biçimdedir.
- Ekran: merkez x 41,8, y 58,2; marka yeri x 11–24, y 23–27 [G].
- Acil durdurma: sarı halka üstünde kırmızı mantar, merkez x 66,4, y 16,3, çap yaklaşık 35 mm [G]. `handwheel: true` tipinde sağında siyah el çarkı, merkez x 83,1, y 19,3, çap yaklaşık 32 mm [G]. Aradaki küçük güç simgesi x 53,5, y 25 [G].
- Tuş takımı: ekranın sağında x 77–94, y 33–83, 3 sütun 5 satır [G]: `MENU`, yukarı, `ESC`; sol, `ENTER`, sağ; `PRE.`, aşağı, `NEXT`; `AUTO`, `MODE`, `HOME`; `RUN`, `PAUSE`, `STOP`. Adı `ZM` ile biten tiplerde `MENU`, `ESC`, `PRE.`, `NEXT` yerine `F1`, `F2`, `F3`, `F4` vardır [B]. İlk üç satır mavi, `ENTER` yeşil, diğerleri gri [G].
- `HE47xZD` tipinde 21 tuş (7 satır) vardır [B]; kitaplıkta bu tip yoktur.
- Kablo: sağ alttan çapraz çıkar, siyah [G]. İzin anahtarı arkadadır.
- Alt yüz [G]: mini USB x 62 mm, SD kart x 101 mm. Kablonun ucundaki teller ve fiş bu yüzde yan yana gösterilir; yerleri belgede yoktur.

## delta-dop-100l

- Kaynak: DOP-300 ve DOP-100L kataloğu (2026), s. 43 ve 44. Ölçüler [B]: DOP-107L1 208,7 x 154,7 x 40,8; DOP-110L1 271,3 x 213,3 x 42,2.
- Siyah düz yüz; üst kenarın altında koyu mavi dar bant; ekranın çevresinde koyu gri cam kenarı (katalog s. 24); marka yeri camın sol üstünde; camın sağında üstte dikey `DOP-100L` yazısı [G]. Önde LED veya tuş yoktur [G].
- Alt yüz [G], soldan sağa: dik USB-A, 9 uçlu D-sub, Ethernet, 3 kutuplu besleme. Yerler mm olarak ölçü çiziminden alındı.
- Seri portun türü (RS-232, 422, 485) katalogda yazmaz.

## delta-dop-300s

- Ölçüler: 3S07S3E2 196 x 136 x 39; 3S10S3E2 270 x 180,9 x 47,25 [B].
- Dar çerçeve; üst kenarda mavi bant, ekranın çevresinde yaklaşık 5 mm koyu gri cam kenarı (katalog s. 7) [G]. Ekran 7 inçte x 9–91, y 18–88; 10,1 inçte x 5–94, y 11–91 [G]. Marka yeri sol üstte x 9–20, y 9–14 [G]. Çerçevenin sağ kenarında üstte küçük dikey `DOP-300S` yazısı bulunur, siyah gövde katalog resminde görülür [G].
- Ekran alanı: 154,2 x 85,9 ve 222,7 x 125,3 [B].
- Arka ve alt yüz [B]: besleme, COM2/COM3, COM1, LAN2, LAN1, USB C, USB A, microSD, LTE ve Wi-Fi anten soketleri, IIoT aksesuar yuvası. 7 inçte microSD yuvasının ortası arkadan bakınca x 182 [G]; kapağı gövdede kalsın diye 181'de çizilir.

## Kaynaklar

Bağlantılar `library/delta.json` içinde her ailenin `sources` alanındadır. PDF belgelerde metin okunmuş, ölçü çizimleri ve resimler sayfa görüntüsünden incelenmiştir.
