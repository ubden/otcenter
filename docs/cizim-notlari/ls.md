# LS ELECTRIC çizim notları

Veri dosyası: `library/ls.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici kılavuzu, montaj kılavuzu veya kataloğu (kopya olabilir).
- **[G]** Bu belgelerdeki fotoğrafta veya ölçü çiziminde görüldü. Yüzdeler gözle okunmuştur, ±%3 hata olabilir.
- **[T]** Tahmin veya genel ürün bilgisi.
- Bütün renk kodları [T] sayılır; [G] yazsa da renk gözle seçilmiştir.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez; marka yalnızca düz yazı "LS" olarak yazılır.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| MASTER-K ve GLOFA blok gövde | `#2F434D` |
| MASTER-K ve GLOFA raf CPU | `#1E8FB8`, üst bant `#1A1C1E` |
| XBM S üst yüz | `#CDCFDD`, gövde `#3A3C40` |
| XBM H gövdesi | `#5F6672`, üst bant `#16181A` |
| XBC, XEC E, SU, H | kapak `#B5B8B6`, orta bölüm `#8E9290` |
| XBC, XEC U | sol `#D2D3D1`, sağ `#5A5D61` |
| XGK, XGI, XGR | `#C9CBC8`, koyu şerit `#2A2C2F` |
| XMC | `#4C5056` |
| Kırmızı seri etiketi | `#C8202F` |
| Yeşil klemens | `#3FA45B`; turuncu mandal `#E8761E` |
| XP çerçevesi | `#B9C0C9` |
| eXP, iXP çerçevesi | `#2C3440`, iç cam `#0F1214` |
| Ekran kapalı, açık | `#14181B`, `#C9D6DF` |
| LED kapalı | `#6B7074` |
| LED yeşil, sarı, kırmızı | `#35C44A`, `#F2B600`, `#E2231A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## ls-master-k

- Bütün ölçüler tahmindir [T].
- **`body: "block"` (K120S)** [G, katalog fotoğrafı]: koyu mavi gri kutu. Üstte ve altta geride kalan vidalı klemens sıraları, siyah zemin, gümüş vida: y 2–14 ve y 86–98. Vida sayısı `params.io` ile artar, aralık 7–8 mm.
- Orta kapak y 18–82. Sol üstte açık mavi `MASTER-K120S` yazısı, altında beyaz model adı ve üç satır küçük "PROGRAMMABLE LOGIC CONTROLLER".
- LED'ler x 35–40, alt alta üç oval pencere: `PWR` kırmızı, `RUN` yeşil, `ERR` kırmızı [yer G; ad ve renk T].
- LED'lerin sağında x 45–85 iki numara dizisi: üstte `IN`, altta `OUT`; her numaranın yanında küçük kanal LED'i.
- Sağ alt bölümde "LS" yazısı. Sağ ucta genişleme kapağı, x 88–97 [T]. Köşelerde vida kulakları.
- **`body: "rack"` (K200S, K300S)** [G]: rafta güç modülünün yanında dar mavi modül. Üst bant siyah, y 0–17, içinde model adı ve LED'ler. Altta dikey yazılmış beyaz `MASTER-K`. Üst bandın altında sağda küçük sürgülü anahtar, y 24–30. Alt kapak dikişi y 80 [T].

## ls-glofa-gm

- Bütün ölçüler tahmindir [T].
- **block (GM7U)**: genişleme modülleri K120S ile ortaktır [B]. Gövde ve yerleşim aynı kabul edildi [T]; yazı `GLOFA GM7U` olur.
- **rack (GM6, GM4)** [G]: mavi modül, üstte siyah bant y 0–25. Bantta model adı ve ortada yuvarlak anahtar deliği; çevresinde `RUN`, `PAU/REM`, `STOP` yazıları [ad T]. Altta dikey, büyük beyaz `GLOFA`.
- Sol altta küçük `OPEN` yazılı kapak dikişi, y 88 [G]. Seri port kapağın arkasındadır [T].

## ls-xbm

**`gen: "s"`** [G]

- Ölçü: 30 x 90 x 60 [B, XGB kataloğu].
- En üstte kırmızı etiket x 10–75, y 1–6, beyaz `XGB`; altında model adı. Üst yarı (y 0–48) açık lila gri.
- LED'ler sağ üstte x 72–88, y 9–20: `PWR`, `RUN`, `ERR`. Renk: kırmızı, yeşil, kırmızı [B, XEC kılavuzundan aktarıldı].
- Solda yuvarlak programlama soketi, merkez x 38, y 33, çap 11 mm. Sağında küçük `RUN/STOP` anahtarı, y 28–38.
- Alt yarı koyu. y 52–97 arasında `conn` kadar dikey MIL konnektör: 1 ise x 30–70, 2 ise x 8–48 ve 54–94. DR16S'te konnektör yerine klemens olur [T].

**`gen: "h"`**

- Ölçü: 41,5 x 90 x 63 [B].
- Siyah üst bant y 0–17 [G]: solda `XGB`, altında `PWR`, `RUN`, `ERR`; sağda model adı ve kanal LED'leri 4 x 8 düzeninde.
- Sol yarı [G]: y 19–38 kapak, üstünde "LS" ve `▷ OPEN`, altında `MODE S/W, USB`. RJ45 x 14–46, y 44–60. Altta 5 kutuplu dikey klemens, turuncu mandallı, x 18–38, y 66–96; RS-232 ve RS-485 buradadır.
- Sağ yarı x 55–95: `conn: "mil"` ise 40 kutuplu siyah konnektör y 19–97; `"terminal"` ise yeşil klemens [T].

## ls-xbc

E ve SU gövdeleri H ile aynı düzende, yalnızca genişlikleri farklı kabul edildi [T].

**`body: "h"`, `"su"`, `"e"`**

- Ölçü [B]: 32H 114 x 90 x 64, 64H 180 x 90 x 64; ray ayaklarıyla yükseklik 100. E tipi 10 ve 14 nokta 97 x 90 x 64, 20 ve 30 nokta 135 x 90 x 64. SU ölçüleri tahmindir [T]. E tipinde seçenek yuvası 10 ve 14 noktada bir, 20 ve 30 noktada ikidir [B].
- Üst klemens kapağı y 0–28, ortasında küçük ▽; alt kapak y 72–100, ortasında △ [G]. Kapaklar açık gri, hafif çizgili.
- Orta bant y 30–70 daha koyu [G]. Solda x 0–25 menteşeli kapak, üzerinde `▷ OPEN`. Altında USB, RS-232C yuvası ve RUN/STOP anahtarı vardır; kapalı çizin.
- Kapağın sağında kırmızı `XGB` etiketi x 27–37, y 33–39; altında model adı [G].
- LED'ler x 28–32, y 50, 56, 62: `PWR` kırmızı, `RUN` yeşil, `ERR` kırmızı [yer G, renk B].
- Kanal LED'leri [G]: x 38–60. `IN` iki sıra, y 33–43. `OUT` iki sıra, y 58–70. Sıra başına 8 veya 16 nokta; `params.io`'dan hesaplayın.
- Sağ kenarda genişleme kapağı x 90–99, y 35–65 [G].

**`body: "u"`** [G]

- Ölçü tahmin: 185 x 90 x 64 [T].
- Sol %35 açık gri, düz ve yatay ince çizgili; sol üstte kırmızı `XGB` etiketi ve model adı, sağ altta "LS".
- Sağ %65 koyu gri. Üstte siyah bant y 0–14; `PWR`, `RUN`, `ERR` ve durum LED'leri.
- x 40–62 arası y 16–50 kapak. Altında üst üste iki RJ45, x 45–55, y 55–70 ve y 78–93.
- x 72–97 iki dikey yeşil klemens sütunu, y 16–97.

## ls-xec

- Yerleşim ls-xbc ile aynıdır; tek çizim iki aileye yeter. H ölçüleri XEC kılavuzundan okundu [B].
- Tek fark model adındaki `XEC` yazısıdır [G].

## ls-xgk

- Ölçü: 27 x 98 x 90 [B]. Yalnızca CPU modülü.
- Gövde [G]: açık gri, dar. Sol üstte model adı (`params.label`), 2 mm, siyah.
- Sağ kenarda koyu dikey şerit x 78–100, y 3–40; içinde altı LED alt alta, eşit aralık.
- LED sırası [B]: `RUN/STOP` yeşil veya kırmızı, `REM` sarı, `ERR` kırmızı, `PS` kırmızı, `BAT` kırmızı, `CHK` kırmızı.
- y 47'de yatay dikiş; altı açılan kapaktır, tutamağı sağ altta 6 mm girinti [G, tutamak T].
- Kapak açık çizilirse [G]: üstte üç konumlu DIP (`BOOT/NOR`, `REMOTE`, `M.XCHG`), `RUN/STOP` ve `RST/D.CLR` anahtarları, sonra USB, en altta dikey 9 kutuplu D-sub (`RS-232C`). Varsayılan çizim kapalıdır.

## ls-xgi

- Katalog XGK ve XGI için aynı görseli gösterir [G]. ls-xgk çizimini kullanın, yalnızca `params.label` değişir.
- 27 x 98 x 90 ölçüsü XGK'dan aktarıldı [T].

## ls-xgr

Yakın görsel incelenmedi; yerleşim [T].

- Ölçü tahmin: 55 x 98 x 90. Çift genişlikte modül.
- Gövde XGK ile aynı renkte. Üstte x 6–94, y 5–20 koyu ekran penceresi; dört haneli gösterge ve yanında LED'ler `RUN/STOP`, `REM`, `ERR`, `RED`, `MASTER`.
- Sol yarıda anahtarlar ve USB kapağı y 30–60; altında RS-232C D-sub y 65–92.
- Sağ yarıda iki genişleme portu [B]: `media: "copper"` ise RJ45, `"fiber"` ise çift LC yuva; y 50–68 ve y 74–92.
- Model adı sol üstte.

## ls-xmc

- Ölçü: 188 x 85 x 96 [B]. Tabloda yükseklik ve derinlik karışmış olabilir; XGB ailesinin gövdesi 90 mm yüksektir.
- Düzen [G, montaj kılavuzu çizimi]: sol %40 düz kapak, model adı sol üstte. Altında besleme klemensi [T].
- Orta sütun x 42–55: LED'ler alt alta `POWER`, `RUN/STOP`, `ERR`, `SD STATE`, `SD RD/WR`; altında SD düğmesi, RUN/STOP/RESET anahtarı, USB ve mikro SD yuvası. LED renkleri [T]: yeşil, yeşil veya kırmızı, kırmızı, yeşil, sarı.
- x 44–54, alt bölümde üst üste iki RJ45: Ethernet ve EtherCAT; her birinin `RUN` ve `ACT` LED'i vardır.
- Sağ %45: dikey geçmeli klemens sütunları; girişler (8), çıkışlar (16), kodlayıcı. `variant: "a"` ise analog, `"c"` ise RS-232C ve RS-485 klemensi.
- Gövde koyu gri [T].

## ls-xp

- Ölçü [B]: XP30 181 x 140, XP40 203,5 x 153,5, XP50 240 x 174, XP70 ve XP80 317 x 243.
- Çerçeve [G]: mavimsi gümüş, mat; köşe yarıçapı 4 mm. Ekran çevresinde ince koyu iç çizgi.
- Ekran [G]: genişliğin %78'i, ortalı, dikeyde merkezin %2 üstünde. Oran çözünürlükten alınır.
- Üst kenarda solda küçük seri adı (`XP30` gibi), alt kenar ortasında "LS" [G].
- Durum LED'i [B]: önde sol altta, x 4, y 95; yeşil çalışıyor, kırmızı hata.
- Portlar altta ve yandadır, önden görünmez.
- **`keys: true` (XP10)** [G; ölçü T]: gümüş gri çerçeve. LCD x 15–85, y 22–68, yeşil zemin `#9DBB3C`. Solda `F1`, `F2`, sağda `F3`, `F4` yuvarlak tuş. Alt sırada sekiz yuvarlak tuş: `ESC` kırmızı, `ALM`, ▲, ▼, ◀, ▶, `SET`, `ENT` yeşil. Sol üstte `XGT`.

## ls-exp

- Ölçü [B]: 4 inç 128 x 102 x 32, 5 inç 165 x 132,5 x 36,1, 7 inç 208 x 154 x 44,4, 10 inç 276 x 218 x 44,4. eXP2 aynı gövde ölçülerindedir.
- Çerçeve [G]: koyu lacivert gri dış kenar, 4–5 mm; içinde kenara kadar siyah yüzey. Köşe yarıçapı 5 mm.
- Ekran [G]: genişliğin %76'sı, yatayda ortalı, üst boşluk %14, alt boşluk %24.
- Alt kenar ortasında gümüş "LS" [G].
- Sağ altta USB cihaz portunun kauçuk kapağı, x 86–96, y 85–94, yatay oval; 7 ve 10 inçte görüldü [G].
- Durum LED'i [G, eXP2 çizimi]: üstte ortada küçük nokta, y 6. eXP için yeri doğrulanmadı.
- Diğer portlar altta ve arkadadır.

## ls-ixp

- Ölçü [B]: iXP50 240,5 x 180, iXP70 270,5 x 212,5, iXP80 313 x 239, iXP90 395 x 294. iXP2 ölçüleri hemen aynıdır.
- Çerçeve [G]: koyu, köşe yarıçapı 6 mm. Ekran 4:3, genişliğin %76'sı; ekran çevresi eşit kalınlıkta.
- Güç LED'i yeşil, öndedir [B]. `gen: 2` için çizimde sağ üst köşede, x 96, y 5 [G].
- Ön USB [G, iXP2 çizimi]: sağ kenarda dikey kauçuk kapak, x 94–98, y 38–62; içinde USB cihaz ve USB ana portu. iXP için yeri aynı kabul edildi [T].
- `sensor: true` ise üst kenar ortasında 5 mm koyu yuvarlak insan algılayıcı penceresi; varlığı [B], yeri [T].
- Alt kenar ortasında "LS" [T].
- Altta soldan sağa, iXP2 [B, sıra yaklaşık]: besleme, SD, ses, USB, Ethernet, HDMI, RS-232C, RS-422/485. Önden görünmez.
