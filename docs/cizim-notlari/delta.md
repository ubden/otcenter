# Delta çizim notları

Veri dosyası: `library/delta.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesinin metninde, tablosunda veya ölçü çiziminde okundu (çoğu distribütör kopyası).
- **[A]** Yalnızca arama sonucundaki alıntıda görüldü.
- **[G]** Belgedeki resimde veya çizgi çizimde görüldü. Yüzdeler resimden gözle ölçüldü, yaklaşık ±3 puan hata taşır.
- **[T]** Tahmin veya genel ürün bilgisi. Çizimden önce gerçek ürün görseliyle karşılaştırın.

Bütün renk kodları ve işareti olmayan bütün yüzdeler **[T]** sayılır. Resmi hiç görülmeyen aileler: AH500, AX-5, DOP-A, DOP-100L. DOP-W, DOP-B ve DOP-300S için yalnızca çizgi çizim görüldü; renkleri tahmindir.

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

## delta-dvp-ss2

- Ölçü: 14 ve 12 nokta 25,2 x 90 x 60; 28 nokta 46 x 90 x 60 [B].
- Gövde: dar, beyaz, köşeleri hafif yuvarlak dikdörtgen [G].
- LED'ler: sol üstte alt alta `POWER`, `RUN`, `ERROR`; x 8–45, y 5–16; küçük siyah yuva ve sağında yazı [G].
- RUN/STOP: beyaz sürgü, x 12–25, y 35–45; üstünde `RUN`, altında `STOP` [G].
- Model adı: `DVP-14SS2`, dikey yazı, aşağıdan yukarı okunur, x 10–22, y 50–80 [G].
- Klemens: sağda tek yeşil sütun, x 55–85, y 5–78. Üst blok girişler (`S/S`, `X0`–`X7`), alt blok çıkışlar (`UP`, `ZP`, nokta, `Y0`–`Y5`) [G]. Uç adları sütunun sağında, her adın yanında küçük nokta LED'i [G].
- COM1: altta yuvarlak soket, merkez x 65, y 87 [G].
- Çıkış harfi (R, T veya S): sağ altta küçük koyu kare içinde [G].
- 28 noktalı gövde: iki yeşil sütun (`terminal_columns: 2`) ve solda giriş çıkış LED matrisi (`io_matrix`) [T].

## delta-dvp-sa2

- Ölçü: 12 nokta 37,4 x 90 x 60; 28 nokta 46 x 90 x 60 [B].
- LED'ler: sol üstte `POWER`, `RUN`, `ERROR`, `COM1`; x 6–35, y 5–21 [G].
- RUN/STOP: kırmızı kol, siyah yuva, x 8–18, y 32–42 [G].
- Model adı: `DVP-12SA2`, dikey, x 10–20, y 45–75 [G].
- Potansiyometre: sol altta üst üste iki adet, merkez x 28, y 84 ve y 94; yanlarında `0` ve `1`. Mavi gövde, pirinç vida [G].
- COM1: sağ altta yuvarlak soket, merkez x 63, y 91, kare çerçeve içinde [G].
- Klemens: tek yeşil sütun, x 62–82, y 6–79, iki parça; sağında uç adları ve nokta LED'leri [G].
- Çıkış harfi sol altta [G]. 28 noktalı gövdede iki klemens sütunu vardır [T].

## delta-dvp-sx2

- Ölçü: 70 x 90 x 60; montaj kulaklarıyla yükseklik 109,4 [B].
- Model adı sol üstte. LED'ler: `POWER`, `RUN`, `ERROR`, `USB`, `RS-232`, `RS-485`; x 5–25, y 5–28 [G].
- Giriş çıkış LED matrisi: x 8–38, y 36–62; başlıklar `IN` ve `OUT` [G].
- RUN/STOP: kırmızı kol, x 22–30, y 68–78 [G].
- Potansiyometreler: sol altta yan yana iki adet, merkez x 14 ve x 26, y 88; `0` ve `1` [G].
- COM1: merkez x 46, y 87, kare çerçeve içinde [G].
- Mini USB: matrisin altında, solda [G, yer yaklaşık].
- Klemens: iki yeşil sütun, x 46–56 ve x 82–92, y 4–78. Sol sütun analog, sağ sütun dijital uçlardır [G]. Sütun aralarında uç adları.
- Çıkış harfi sağ altta koyu kare içinde [G].

## delta-dvp-se

- Ölçü: 12 nokta 37,4 x 90 x 60; 26 nokta 46 x 90 x 60 [B].
- LED'ler: `POWER`, `RUN`, `ERROR`, `COM1`; x 6–35, y 5–21 [G]. Altında kırmızı RUN/STOP kolu, y 28–38 [G].
- Mini USB (`COM1`): x 8–25, y 44–52 [G]. Model adı `DVP-12SE` dikey, y 45–70 [G].
- RJ45: altta solda, x 8–48, y 76–94, üstünde `Ethernet` [G]. İki küçük durum LED'i soketin köşelerinde, yeşil ve turuncu [T].
- Klemens: tek yeşil sütun, x 62–82, y 6–78 [G]. RS-485 uçları (`COM2`, `COM3`) altta ayrı küçük klemenstir; 26 noktada yalnızca `COM2` [B: port sayısı, G: yer].

## delta-dvp-se2

- Ölçü: 80 x 90 x 60 [B].
- Düzen `delta-dvp-sv3` ile aynıdır, farklar [G]:
  - microSD yuvası yoktur; mini USB x 6–16, y 53–61.
  - İki RJ45 tek metal blokta yan yana: x 8–41, y 73–92. Her sokette üstte turuncu, altta yeşil LED.
  - Sağ klemens yazıları: `UP0 ZP0 Y0–Y7`, nokta, `UP1 ZP1 Y10–Y13`.

## delta-dvp-sv2

- Ölçü: 70 x 90 x 60 [B]. Yerleşim `delta-dvp-sx2` ile aynıdır [G].
- Farklar: mini USB yoktur [B]. LED'ler `POWER`, `RUN`, `ERROR`, `BAT.LOW` ve iki COM satırıdır [G, küçük resimden okundu]. İki klemens sütunu da dijitaldir: solda `X0`–`X17`, sağda `Y0`–`Y13` [T].
- `analog_inputs: 2` olan tipte sol sütunun alt uçları analogdur [T].

## delta-dvp-sx3

- Ölçü: 80 x 90 x 60 [B]. Düzen `delta-dvp-sv3` ile aynıdır.
- Fark: sol klemens sütunu analog uçlardır (`V0+`, `I0+`, `VI0-` ile başlar); yanında `A/D` ve `D/A` etiketleri. Sağ sütunda üstte `IN` (`S/S`, `X0`–`X7`), altta `OUT` (`C0`, `Y0` ile başlar) [G]. Giriş LED'i bir satır, çıkış LED'i bir satırdır [T].

## delta-dvp-sv3

- Ölçü: 80 x 90 x 60 [B].
- Model adı: sol üstte, x 6–24, y 4 [G].
- Durum LED'leri: sol sütunda siyah dikdörtgenler, y 6–25: `POWER`, `RUN`, `ERROR`, `USB`, `COM1`, `COM2` [G].
- RUN/STOP: kırmızı kol, siyah yuva, x 11, y 30–38; üstte `RUN`, altta `STOP` [G].
- Giriş çıkış LED matrisi: x 20–42, y 36–64. Koyu zeminli `IN` ve `OUT` başlıkları; satırlar 0–7 ve 10–17 giriş, 0–7 ve 10–13 çıkış. Altında `CAN` LED'i [G].
- `MICRO SD`: dikey yuva, x 7–13, y 43–60 [G]. Mini USB: x 6–16, y 63–72 [G].
- RJ45: x 8–26, y 75–94, yanında dikey `Ethernet` yazısı [G].
- Klemens: iki yeşil sütun, x 50–64 ve x 82–95, y 5–81. Her sütun 9 uçlu iki bloktan oluşur, arada ince boşluk [G]. Uç adları sütunların solunda: solda `S/S X0–X7`, `S/S X10–X17`; sağda `C0 Y0 Y1 Y2`, nokta, `C1 Y3 Y4 Y5` ve devamı [G].
- Çıkış harfi sağ altta koyu karede [G].

## delta-dvp-es2

- Ölçü: yükseklik 90, klemens ve kulaklarla 96–110, derinlik 78 [B]. Genişlik: 16 nokta 105; 24 nokta 125; 32 nokta 145; 40 nokta 165; 60 nokta 225; 80 nokta 302; Ethernet tipleri 20 nokta 125, 40 nokta 194, 60 nokta 255; CANopen tipi 145 [B].
- Gövde: koyu gri. Üstte ve altta öne doğru eğimli omuz, içinde siyah klemens boşlukları; dışında açık gri sökülebilir vidalı klemens şeridi. Şeritler y 0–14 ve y 86–100 [G]. Dört köşede vida [G].
- Orta panel: gömük siyah alan, x 25–87, y 35–70, sağ kenarı yuvarlak [G].
- Solda x 8–22: siyah `STOP`/`RUN` sürgüsü y 38–46, altında yuvarlak COM1 y 52–68 [G].
- Panel içi: solda model adı `DVP32ES2` ve yanında küçük kutuda nokta sayısı (`16DI/16DO`); ortada durum LED'leri `POWER`, `RUN`, `ERROR`, `COM1`, `COM2`, `COM3`; sağda `IN` 0–7, 10–17 ve `OUT` 0–7, 10–17 satırları [G].
- Çıkış harfi: sağ kenarda açık renkli küçük kutu, y 45–58 [G].
- `variant: ethernet`: gövdenin sol ucuna yaklaşık 20–30 mm'lik bölüm eklenir, içinde aşağı bakan bir RJ45 [T]. `variant: can`: COM bölümünde CANopen klemensi [T].

## delta-dvp-ex2

- Ölçü: 20 nokta 145, 30 nokta 165; yükseklik 90, derinlik 78 [B].
- Düzen `delta-dvp-es2` ile aynıdır [G]. Panel yazısı `DVP20EX2` veya `DVP30EX2`; kutuda `analog_text` değeri de yazılır [T]. Alt klemens şeridinin sağ bölümü analog uçlardır [T].

## delta-dvp-ec5

- Ölçü: genişlik 95 (24 noktaya kadar), 150 (30–40 nokta), 240 (48–60 nokta); yükseklik 90, kulaklarla 99–108, derinlik 78 [B]. DVP32EC500T 150 mm'dir [B].
- Gövde: koyu gri, düz ve büyük boş ön yüz. Üstte ve altta klemens sırası, her biri yaklaşık %17 [G].
- Model adı solda, `DVP60EC` biçiminde, y 45–55 [G].
- LED'ler sağda x 67–95, y 35–60: `POWER`, `RUN`, `ERROR`, ardından `IN` ve `OUT` satırları [G].
- COM1: sağ altta, x 86–94, y 64–78 [G].
- `generation: ec5`: y 62 hizasında gövde boyunca mavi yatay çizgi; RUN/STOP sürgüsü ve COM1 sağ uçta [G].

## delta-dvp-es3

- Ölçü: 32 nokta 165; 48 nokta 216; 64 nokta 267; 80 nokta 310; 22EX3 165; 28EX3 ve 36EX3 216; yükseklik 90, derinlik 78 [B].
- Gövde ve klemensler `delta-dvp-es2` gibidir [G].
- Fark: siyah panelin üst kenarında mavi şerit, panel yüksekliğinin %6'sı [G].
- Solda `STOP`–`RUN` sürgüsü, altında mini USB (`USB`), yakınında `MICRO SD` yazısı ve yuvası [G].
- LED'ler: `POWER`, `RUN`, `ERROR`, `USB`, `COM1`, `COM2`, `CAN` veya `LINK ACT`; sağda `IN` ve `OUT` satırları [G].
- Sol üstte Ethernet port yuvası, x 3–14, y 8–30. EX3 ve TEC tipinde iki RJ45 yan yana; EX3'te `1` ve `2`, TEC'te `EtherCAT` ve `Ethernet` [G].
- AC beslemeli tiplerde sol üstte kırmızı 4 kutuplu besleme fişi [G]. DVP32ES311T 24 VDC beslenir [B]; fiş rengi [T].
- Tip kutusu: sağ kenarda `type_text` değeri (`R`, `T`, `TEC`, `MT`) [G].

## delta-dvp-eh3

- Ölçü: yükseklik 90, derinlik 82; genişlik 113 (16 ve 20 nokta), 143,5 (32), 158,8 (40), 174 (48), 212 (64), 276 (80) [B]. Vida delikleri genişlikten 10 mm içeride, dikey aralık 80 [B].
- Gövde: açık gri. Üstte y 3–25 ve altta y 75–97 iki sıralı vidalı klemens, üzerinde dumanlı saydam kapak [G].
- Orta bant y 28–72. En solda menteşeli beyaz kapak x 1–17; arkasında COM1 ve RUN/STOP [G: kapak, T: içi]. Ortada x 18–66 düz beyaz işlev kartı kapağı; marka yazısı yeri sol üstünde [G]. En sağda x 90–99 küçük genişleme kapağı, üzerinde ok [G].
- LED'ler: x 68–88. Üstte `POWER`, `RUN`, `ERROR`, `BAT.LOW` alt alta; altında `IN` ve `OUT` noktaları [G].
- Sol üstte ve sağ altta 4,6 mm montaj deliği; altta iki ray mandalı görünür [B, G].

## delta-dvp-mc

- Ölçü: 128 x 110 x 68,4; mandallarla yükseklik 116,2 [B].
- Üst şerit: y 0–17, parlak siyah; solda model adı, x 20–45 durum LED'leri [G].
- Gövde beyaz. Solda x 5–17 iki konnektör: üstte mavi 9 uçlu D-sub (`COM`), y 22–45; altta gri 15 uçlu D-sub (`Encoder`), y 52–78 [G].
- Ortada boş beyaz kapak x 20–73, y 19–80; içinde sağ kenarda uç LED'leri x 64–71 [G].
- Yaylı klemens: x 75–87, y 20–78, yeşil gövde ve turuncu düğmeler; üstte girişler, altta çıkışlar [G].
- Sağda dikey `SD` yuvası x 90–96, y 20–48; altında gri 4 kutuplu besleme ve SSI fişi y 52–72 [G].
- Alt çıkıntı: y 81–94, dört RJ45 yan yana x 20–72. Etiketler `bottom_ports` sırasıyla: 15MC'de iki Ethernet, CANopen, Motion; 50MC'de EtherCAT, Ethernet ve iki CANopen soketi [B: port türleri; sıra G ve T].
- Alt köşelerde montaj delikleri [G].

## delta-dvp-pm

- Ölçü: 174 x 90 x 82, tamamı [T]. PM tipi ölçü tablosunda yoktur.
- Düzen `delta-dvp-eh3` ile aynıdır [G]: açık gri gövde, dumanlı klemens kapakları, solda dikey menteşeli kapak.
- Orta kapağın sağ altında `model_text` (`DVP-10PM` veya `DVP-20PM`) [G].
- LED'ler sağda: 20PM'de `POWER`, `BAT.LOW`, `X READY/BUSY`, `Y READY/BUSY` benzeri dört satır; 10PM'de `POWER`, `RUN`, `ERROR`, `BAT.LOW`; altında giriş çıkış noktaları [G, yazılar küçük olduğu için kısmen T].

## delta-as200

- Ölçü: yükseklik 88 [B], genişlik 85 [T, resim neredeyse karedir], derinlik 75 [T].
- Gövde koyu gri. Sol bölüm x 0–38, `delta-as300` ile aynı düzen: LED'ler, model adı, kapak, RJ45, giriş çıkış LED'leri [G].
- Sağ bölüm: iki dikey yaylı klemens, x 46–60 ve x 73–87, y 27–90; siyah gövde, turuncu düğmeler, alttan ve üstten çıkarma kolu [G].
- İşlev kartı yuvası yoktur [B].

## delta-as300

- Ölçü: 80 x 88 x 75; ray mandallarıyla yükseklik 98,3, konnektörle derinlik 92 [B, ölçü çizimi AS332 ve AS324 için].
- Gövde koyu gri, üç dikey bölüm: x 0–42, x 42–70, x 70–100 [G].
- Sol bölüm [G]:
  - LED'ler x 5–8, y 6–28, altı satır: `POWER`, `RUN`, `ERROR`, `BAT. LOW`, `COM1`, `COM2`. POWER mavi, RUN yeşil yanar; diğerlerinin rengi [T].
  - Marka yeri x 20–40, y 8–14; model adı x 22–40, y 24–30.
  - Kapak x 1–25, y 33–73, üzerinde `PULL` ve ok. Arkasında mini USB, microSD ve RUN/STOP [T].
  - RJ45 x 6–24, y 76–95, üstünde `Ethernet`.
  - Giriş çıkış LED'leri x 29–39, y 36–96, iki sütun, `IN` ve `OUT`.
- Orta bölüm: iki işlev kartı yuvası üst üste, x 48–66, y 10–48 ve y 54–90; boşken düz kapak [G].
- Sağ bölüm: `connector: mil40` için dikey 40 uçlu siyah IDC konnektör x 78–90, y 15–95, üstte ve altta mandal [G]. `terminal` için turuncu düğmeli yaylı klemens [G]. `none` için düz yüz [T].
- RS-485 klemensi önde görünmez [T].

## delta-ah500

- Kaynak: 2012 tarihli AH500 donanım kılavuzu, 3.2 (dağıtıcı kopyası). AHCPU500, 510, 520 ve 530 için geçerlidir. AHCPU5x1 aynı çizilir; portları 2020 kataloğundan okundu, yüzü okunmadı [T].
- Ölçü: 40 x 110 x 103 [B]. AHCPU560 ve AH10EMC için ölçü ve yüz [T].
- Ön yüzde [B]: model adı; `RUN`, `ERROR`, `BUS FAULT`, `SYSTEM` ve port lambaları (`COM1`, `COM2` veya `COM`); dört DIP anahtarı; `RST` ve `CLR` düğmeleri; RUN/STOP anahtarı; SD yuvası; mini USB. Yerleri ve renkleri [T].
- Seri portlar 9 uçlu D-sub'dır [B].
- `network: ethernet` altta bir RJ45; `serial` D-sub COM; `redundant` RJ45 ve eşleme için ek LED'ler; `ethercat` iki RJ45.

## delta-ax3

- Ölçü: dar gövde 110 x 88 x 100, geniş gövde (AX-332E) 135 x 88 x 100 [B].
- `body: narrow` [G]: sol bölüm x 0–52 koyu gri, üst kenarda mavi şerit y 0–6. LED'ler x 4–20, y 10–38. Sol ortada turuncu düğmeli küçük besleme klemensi x 24–34, y 40–68. RJ45'ler sağ altta: üstte bir, altta iki adet, x 22–50, y 60–95. Giriş çıkış LED'leri sol altta x 4–18, y 68–98.
- Sağ bölüm x 52–100 [G]: iki mavi 9 veya 15 uçlu D-sub, x 60–72, y 15–45 ve y 55–88; sağında turuncu yaylı klemens x 80–96, y 12–92, iki parça.
- `body: wide` [G]: sol bölüm x 0–75, mavi üst şerit; solda USB ve iki RJ45 x 6–17, y 48–92; LED'ler x 28–36, y 45–85; model adı x 60–73, y 23. Sağ bölüm x 76–100: turuncu klemens x 82–94, y 10–72 ve altta RJ45 (EtherCAT) x 82–92, y 76–94.

## delta-ax-c

- Ölçü: tablo 100 x 73 x 100 yazar [B]. Resimde gövde dar ve yüksektir, bu yüzden 73 geniş, 100 yüksek alındı [G].
- Gövde koyu gri, üstte mavi şerit y 0–6. LED'ler sol üstte y 12–38 [G].
- Üç RJ45 üst üste, x 22–42: ikisi bitişik y 40–72, biri ayrı y 76–93 [G].
- Klemens: x 62–85, y 12–94, turuncu çerçeveli iki sütun siyah yaylı klemens; iki yanında uç adları [G].

## delta-ax8

- `generation: p0`: 54,2 x 141 x 137,5 [B]. Resim yakından görüldü [G]:
  - Koyu gri yüz, sol kenarda 4 mm açık gri alüminyum şerit, üstte mavi şerit y 0–3.
  - Marka yeri x 12–40, y 6–9. Dikey SD yuvası x 20–28, y 12–27, solunda `SD CARD`.
  - LED'ler x 40–46, y 13–27: `PWR`, `RUN`, `ERR`, `FB1`, `FB2`.
  - `HDMI` dikey soket x 24–32, y 34–44. İki RJ45 üst üste x 24–44, y 49–68, solunda `GLAN 1` ve `2`.
  - Dört USB, iki sıra iki sütun, x 24–52, y 74–95, solunda `USB`.
  - Klemens x 62–80, y 6–70: iki sütun siyah yaylı klemens, turuncu düğme ve üst alt kol. Sol uç adları `TX+ GND RX+ A+ B+ Z+ X0–X7 VCC`; sağda `TX- GND RX- A- B- Z- Y0–Y7 GND`.
  - Altında ikinci küçük klemens x 60–78, y 72–82: `24V` ve `GND`. En altta `ECAT` RJ45 x 62–78, y 85–94.
- `generation: e30`: tablo 140,5 x 77,7 x 141 yazar [B]; resme göre 77,7 geniş, 140,5 yüksek alındı [G]. Solda geniş soğutucu görünür. Üstte SD ve klemens, ortada iki RJ45, altta dört mavi USB 3.0 ve sağında iki RJ45 [G].

## delta-ax5

- Arama alıntısı yalnızca 12 mm genişlikte dilim giriş çıkış modülü der [A]. Resim görülmedi.
- Çizim [T]: 12 x 100 dikey koyu gri dilim, üstte LED sütunu, altta turuncu düğmeli yaylı klemens. Model yazısı boş bırakılır.

## delta-tp

- Ölçü: TP02G ve TP04G-AS2 147 x 97 x 35,5; TP04G-AL 163,6 x 108,6 x 37; TP04G-BL-C 175,8 x 108,8 x 37; TP04P 175,8 x 108,6 x 59,2; TP70P 205,6 x 142,6 x 49; TP70P-RM0 derinlik 37 [B]. TP08G-BT2 210 x 122 [B].
- `body: silver`: açık gri çerçeve `#D5D7D8`, yeşil LCD `#A9C93A`. TP02G ekranı 72 x 22, TP04G-AS2 ekranı 67 x 32 [B]. Ekran üst ortada, altında iki sıra küçük tuş, sağda sarı ok tuşu grubu [G].
- `body: black`: siyah yüz, ekran 101,8 x 35,2 [B], üstte ortada; solda `POWER` ve `ALARM` LED'leri; altta mavi `F1`–`F5` ve altında beyaz veya gri işlev tuşları [G].
- `body: black_numeric`: ekran solda üstte; altta iki sıra beyaz rakam tuşu; sağda mavi, yeşil ve kırmızı tuş sütunu (`SHIFT`, `CLR` ve benzeri) [G].
- `body: touch`: siyah dar çerçeve, 7 inç ekran 154 x 85 [B], ekran ortada; tuş yoktur, marka yeri altta ortada [G].
- `keys` toplam tuş sayısıdır [B].

## delta-dop-a

- Resim ve ölçü bulunamadı; bütün bölüm **[T]**.
- Açık gri veya gümüş çerçeve `#C4C7C9`, köşeler yuvarlak. Ekran ortada, ekran inç değerinden 4:3 oranla hesaplanır. Altta üç LED (güç yeşil, haberleşme mavi, alarm kırmızı). Tuş çizilmez.

## delta-dop-b

- Ölçüler [B]: B03 129 x 103 x 39; B07x515 184 x 144 x 50; B05 184 x 144 (derinlik okunmadı); B07x411 ve B07x415 215 x 161 x 50; B10S411 272 x 200 x 61; B10E515 299 x 224 x 46,8. B08 227,1 x 174,1 [A].
- Renk hiç görülmedi; siyah çerçeve [T], S401K gümüş [T].
- `bezel: side_ribs` (B03, B10) [G]: üstte düz bant y 0–16, altta düz bant y 84–100. Arada ekranın iki yanında yatay ince oluklar. Ekran B03 ve B10S411'de x 10–90, y 18–83; B10E515'te x 14–86, y 15–86. Marka yeri x 10–22, y 9–14.
- `bezel: ribs` (B07S411, B07E415) [G]: çerçevenin tamamı yatay ince oluklu; ekran çerçevesi x 14–87, y 21–78; marka yeri x 16–28, y 13–18.
- `bezel: silver_keys` (B07S401K) [G]: iki yanda içe eğimli geniş yan parçalar; ekran x 13–87, y 15–70; altında yuvarlak uçlu şerit içinde sekiz yuvarlak tuş y 77–91: `F1 F2 F3 F4`, sol ok, sağ ok, enter, `SYS`. LED'ler tuşların üstünde sağda iki kısa çubuk.
- `bezel: plain` (B05, B07x515, B08) [T]: düz çerçeve, ekran ortada.
- LED'ler [B]: güç yeşil; işlem mavi, haberleşmede yanıp söner; alarm kırmızı, yanıp söner. Yer: sağ altta, B03'te x 82, y 88; B10S411'de x 77, y 94; B10E515'te x 74, 78 ve 81, y 92; B07E415'te x 64, 69 ve 72, y 88 [G]. S tipi B10 yalnızca güç LED'i taşır [B].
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

- Ölçüler [B]: BV ve DV 215 x 161 x 35,5; CV, EV, IV 215 x 161 x 61,2; EG 184 x 144 x 51,5; PV 196,6 x 136,6 x 38,8; WV 196 x 136 x 39; 108IG 227,1 x 174,1 x 61. SV [T].
- Gövde koyu gri, dış kenarda ince açık çizgi [G].
- `bezel: framed` [G]: çerçeve çizgisi x 8–92, y 13–87, sol üstte marka yazısıyla kesilir (x 13–28); ekran x 14–86, y 23–77. 108IG'de ekran x 13–86, y 14–85.
- `bezel: thin_frame`: WV'de içte ince çizgi x 4–96, y 4–95, ekran x 11–89, y 18–82, marka yeri x 11–26, y 8–14 [G]. EG'de ekran x 11–89, y 10–84 ve marka yeri altta ortada x 42–58, y 88–94 [G].
- `bezel: top_line` (PV) [G]: ekran x 11–89, y 16–82, üstünde kalın çizgi y 15; marka yeri x 11–25, y 7–12.
- Ekran alanı: 154,1 x 85,9; EG 141 x 105,8; 108IG 162 x 121,5 [B].

## delta-dop-110

- Ölçüler [B]: CS 272 x 200 x 61; IS 272,6 x 200,6 x 54; WS 270 x 180,9 x 47,25; CG ve IG 299 x 224 x 46,8. DS [T].
- `framed` [G]: çerçeve çizgisi x 6–95, y 11–90; marka yeri x 8–21, y 9–12; ekran x 9–91, y 18–82. CG ve IG'de çizgi x 8–92, y 8–92, ekran x 15–86, y 14–86.
- `thin_frame` (WS) [G]: içte ince çizgi x 3–97, y 4–96; ekran x 9–92, y 15–85; marka yeri x 9–22, y 7–13.
- Ekran alanı: CS ve IS 226 x 128,7; WS 225,5 x 128,1; CG ve IG 211,2 x 158,4 [B].

## delta-dop-112

- Ölçüler [B]: 112 tipleri 317,4 x 246,4 x 52,7; 115 tipleri 387,7 x 295,7 x 63,5.
- Koyu gri dar çerçeve; içte ince çizgi kenardan %3 içeride [G]. Ekran 112'de x 11–89, y 12–87; 115'te x 11–89, y 11–88 [G]. Marka yeri x 11–21, y 6–10 [G].
- Ekran alanı: 245,8 x 184,3 ve 304,1 x 228,1 [B]. WX ve MX önden aynıdır [G].

## delta-dop-107h

- Ölçü: 257,4 x 170,3 x 71,8, acil durdurma ve askı dahil [B].
- Gövde: koyu gri, köşeleri çok yuvarlak, iki elle tutulan biçim. Üst kenar sağda yükselir, kabartı x 52–92, y 0–15 [G].
- Ekran: x 10–73, y 32–84; marka yeri x 11–24, y 22–28 [G].
- Acil durdurma: sarı halka üstünde kırmızı mantar, merkez x 67, y 16, çap yaklaşık 38 mm [G]. `handwheel: true` tipinde sağında siyah el çarkı, merkez x 83, y 18, çap yaklaşık 32 mm [G]. Aradaki küçük güç simgesi x 54, y 24 [G].
- Tuş takımı: ekranın sağında x 76–95, y 31–80, 3 sütun 5 satır [G]: `MENU`, yukarı, `ESC`; sol, `ENTER`, sağ; `PRE.`, aşağı, `NEXT`; `AUTO`, `MODE`, `HOME`; `RUN`, `PAUSE`, `STOP`. İlk üç satır mavi, `ENTER` yeşil, diğerleri gri [G].
- Kablo: sağ alttan çapraz çıkar, siyah [G]. İzin anahtarı arkadadır.

## delta-dop-100l

- Teknik kaynak bulunamadı; bütün bölüm **[T]**.
- `delta-dop-107` şablonunun `framed` düzeni, 215 x 161 ölçüyle yer tutucu olarak kullanılır. Model yazısı boş bırakılır.

## delta-dop-300s

- Ölçüler: 3S07S3E2 196 x 136 x 39; 3S10S3E2 270 x 180,9 x 47,25 [B].
- Dar çerçeve; üst kenarda kalın koyu çizgi [G]. Ekran 7 inçte x 9–91, y 18–88; 10,1 inçte x 5–94, y 11–91 [G]. Marka yeri sol üstte x 9–20, y 9–14 [G]. Çerçevenin sağ kenarında üstte küçük dikey yazı bulunur, içeriği okunamadı [G]. Renk siyah [T].
- Ekran alanı: 154,2 x 85,9 ve 222,7 x 125,3 [B].
- Arka ve alt yüz [B]: besleme, COM2/COM3, COM1, LAN2, LAN1, USB C, USB A, microSD, LTE ve Wi-Fi anten soketleri, IIoT aksesuar yuvası.

## Kaynaklar

Bağlantılar `library/delta.json` içinde her ailenin `sources` alanındadır. PDF belgelerde metin okunmuş, ölçü çizimleri ve resimler sayfa görüntüsünden incelenmiştir.
