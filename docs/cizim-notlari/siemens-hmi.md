# Siemens HMI çizim notları

Veri dosyası: `library/siemens-hmi.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesindeki metin, tablo veya ölçü çiziminde yazan değer.
- **[G]** Belgedeki fotoğrafa veya çizime bakılarak kestirilen yer ve biçim. Hata payı yaklaşık 2 puandır.
- **[T]** Tahmin. Kaynakta görülmedi.
- Bütün renk kodları fotoğraftan göz kararıdır, ölçülmedi: **[G]**. Port ayrıntılarının renkleri **[T]**.

Koordinatlar önyüzün sol üst köşesinden yüzdedir: x sağa, y aşağı. `x 14–86` ekranın sol ve sağ kenarıdır.
JSON'daki derinlik montaj derinliğidir (önyüzün arkasında kalan kısım). Yalnızca Comfort PRO'da toplam derinliktir.
Bütün önyüz ölçüleri [B].

## Bütün aileler için ortak

- Logo çizilmez. Gerçek cihazda sol üstte petrol renkli küçük bir üretici etiketi vardır; yerine aynı ölçüde boş petrol dikdörtgen konur.
- Sağ üstte ürün yazısı vardır: eski ailelerde `SIMATIC PANEL` veya `SIMATIC MULTI PANEL`, yenilerde `SIMATIC HMI`. Harf boyu önyüz yüksekliğinin yaklaşık %2,5'i. Model adı önyüzde yazmaz [G].
- Dokunmatik eski tiplerde ekranın sağında, 90 derece saat yönünde dönük `TOUCH` yazısı vardır [G].
- Panellerin önünde durum LED'i yoktur. Tuşlu tiplerde LED'ler tuşların içindedir [G].
- Portlar önyüzde görünmez. Alt kenarda, aşağı bakar. Port görünümü istenirse alttan görünüş ayrı çizilir.
- Fonksiyon tuşu (F tuşu): kareye yakın açık tuş, sol üst köşesinde küçük koyu kare. Bu kare LED penceresidir [G]. LED'in yandığı renk belgelerde okunmadı; yeşil çizilebilir [T].

| Yer | Renk |
|---|---|
| Petrol etiket | `#009999` |
| Eski ailelerin gövdesi (170–377) | `#C4C6C8` kenar, `#D4D6D8` iç yüz |
| Eski ailelerin turkuaz alanı | `#7FD0CE` |
| Comfort ve Basic 2 çerçevesi | `#A2A4A7` |
| Comfort ve Basic 2 mavi gri alanı | `#7590A3` |
| Ekran çevresi (siyah) | `#17191B` |
| Kapalı ekran | `#3C4247` |
| Unified cam önyüz | `#0C0D0F`, kenarı `#8F9396` |
| Açık tuş, sistem tuşu | `#E3E5E6`, `#9DB0C2` |
| ACK tuşu, ENTER tuşu | `#F2D21B`, `#1FAF54` |
| Arka gövde | `#5D656C` |

## siemens-basic-panels-1

- Gövde [G]: koyu gri plastik (`#6E7074`), köşe yarıçapı 3 mm. Sağ ve sol kenar şeridi hafif eğimlidir. İçte turkuaz alan (`#7FD0BE`) vardır. Sol üstte petrol etiket, sağ üstte `SIMATIC PANEL`.
- `layout` hangi önyüzün çizileceğini söyler. Yerler [G]:

| layout | Turkuaz alan | Ekran | F tuşları | TOUCH |
|---|---|---|---|---|
| `kp300` | ekranın çevresinde ince çerçeve | x 12–66, y 17–51 | 2 sıra x 5, x 14–64, y 57–88 | yok |
| `kp400` | x 18–82, y 9–57 | x 20–80, y 11–40 | 2 sıra x 4, y 43–61 | yok |
| `ktp400-mono` | x 17–83, y 10–87 | x 22–78, y 15–66 | 4 tuş, y 74–87 | x 84–91, y 14–55 |
| `ktp400` | x 10–91, y 11–88 | x 16–85, y 15–64 | 4 tuş, y 74–87 | sağda |
| `ktp600` | x 17–83, y 9–90 | x 22–78, y 16–73 | 6 tuş, y 80–91 | x 83–91, y 8–44 |
| `ktp1000` | x 16–83, y 17–88 | x 19–80, y 21–77 | 8 tuş, y 81–88 | x 85–92, y 18–46 |
| `tp1500` | ekranın çevresinde ince çerçeve | x 11–88, y 12–87 | yok | sağ üstte |

- `kp300`: gövde açık gridir. Ekran tek renktir; yeşil zemin çizilebilir, arka ışık beyaz, kırmızı, yeşil ve sarı da olur [B]. Ok tuşları artı düzeninde x 68–92, y 18–44. Sağ sütunda ESC y 54, ACK (sarı) y 68, ENTER (yeşil) y 83. TAB, DEL, HELP gridir [G].
- `kp400`: sayı tuşları 3 x 4, x 10–36, y 65–94. Ok tuşları artı düzeninde, ortası x 57, y 75. Çift ok sütunu x 72–80, y 68–82. Sağ sütun x 82–91, y 65–94: en altta ENTER (yeşil), üstünde ACK (sarı). Alt sırada x 40–75, y 87–94 dört sistem tuşu [G]. Toplam 8 F tuşu ve 26 sistem tuşu [B].
- KTP600 mono PN, color PN ve color DP ile KTP1000 PN ve DP: önyüz ve ölçü aynıdır, ölçü çizimleri tek tek okundu [B]. Mono tipte ekran tek renktir.
- Alttan görünüş, KTP400 mono [G]: RJ45 x 22–34, ortada iki kıskaç oluğu x 41–54, topraklama vidası x 60, iki uçlu besleme fişi x 68–78. DP tiplerinde RJ45 yerine 9 uçlu Sub-D ve arkada DIP anahtarı bulunur [B].

## siemens-basic-panels-2

- Gövde [G]: gri plastik çerçeve (`#9A9BA0`), içinde mavi gri alan (`#6E8799`). Ekran çevresi koyudur.
- KTP700 yerleşimi [G]: alan x 8–92, y 2–92. Petrol etiket x 14–28, y 7–12. `SIMATIC HMI` beyaz, x 67–87. Ekran x 14–86, y 18–73. `TOUCH` x 87–92, y 18–45. F tuşları tek sıra, y 79–92.
- KTP1200 yerleşimi [G]: alan x 7–93, y 0–92. Etiket x 10–18, y 3–6. Ekran x 10–89, y 14–81. `TOUCH` y 14–25. F tuşları y 86–92.
- KTP400 ve KTP900 için KTP700 oranları kullanılır; KTP400'de tuş sırası y 74–87 [T].
- F tuşları (`f_keys`: 4, 8, 8 veya 10) [B]: dolu kare değil, ince beyaz L çizgisiyle belirtilir; yanında küçük rakamla `F1`, `F2`... yazar [G]. Ekran genişliğine eşit aralıkla dağıtılır.
- Alttan görünüş, soldan sağa [G]: PN tiplerinde RJ45, USB A, besleme. DP tiplerinde USB A, 9 uçlu Sub-D, besleme.

## siemens-comfort

- Gövde [B]: 4 inç tiplerde plastik, 7 inçten itibaren alüminyum. Renk `#A9ABAC` [G]. İçte mavi gri alan, onun içinde siyah ekran çevresi vardır.
- Petrol etiket siyah alanın sol üstünde, beyaz `SIMATIC HMI` sağ üstünde.
- Tuşsuz tipler (`touch: true`, `keypad: "none"`) [G]:
  - TP700: mavi kenar x 6–94, y 2–89. Siyah alan x 8–92, y 2–87. Ekran x 14–87, y 21–78. `TOUCH` sağda.
  - TP900 ve TP1200: TP700 oranları [T].
  - TP1500: ekran x 10–90, y 13–81. TP1900 aynı oranla çizilir [T].
  - TP2200: ekran x 7–93, y 11–83.
- KTP400: siyah alan x 9–91, y 4–70. Ekran x 15–85, y 16–64. Ekranın sağında mavi `TOUCH`. 4 F tuşu y 74–86.
- KP400 (`keypad: "below"`): mavi alanda siyah çevre x 15–85, y 3–42; ekran x 18–82, y 10–40. F tuşları 2 sıra x 4, y 44 ve 53. Tuş takımı y 63–97: solda sayılar 3 x 4, ortada oklar, yanında çift ok sütunu, sağ sütunda HELP, ESC, ACK (sarı), ENTER (yeşil). Alt sırada TAB, INS/DEL, SHIFT, CTRL, ALT.
- KP700 (`keypad: "right"`): mavi alan x 5–74, y 2–86. Siyah alan x 13–67, y 2–67. Ekran x 15–65, y 18–63. Yan F tuşları x 6–12 ve x 68–73. Alt F tuşları 2 sıra, y 68–86. Tuş takımı x 75–98, y 18–94: üstte sayılar, ortada sistem tuşları, altta oklar.
- KP900 ve KP1200: KP700 düzeni; çizimde aynı bölünme görülür [G]. KP1200'de ekran x 12–70, y 14–72.
- KP1500: ekran x 13–78, y 10–78. Sağ F sütunu x 82–86, sayı tuşları x 88–98, y 8–33. Oklar sağ altta.
- F tuşu sayıları [B]: 8, 4, 24, 26, 34, 36. Sol, sağ ve alt dağılımı (`f_left`, `f_right`, `f_bottom`) çizimden sayıldı [G]; alt tuşlar iki eşit sıradır.
- Arka gövde koyu mavi gri, ortalanmış kutudur [G]. Arkada iki kart yuvası: veri kartı ve sistem kartı [B].
- Alttan görünüş, soldan sağa [G]:
  - 7–12 inç: besleme X80, topraklama, X2, X61/X62, X1 (iki RJ45), X90, X60.
  - 15 inç ve üstü: X80, topraklama, X2, X3, X1, X61/X62, X90. Eski sürümde sonda X60.

## siemens-comfort-outdoor

- Standart Comfort'tan farklıdır: siyah alan önyüzü kaplamaz [G].
- Dış çerçeve gri, eğik kesitli (`#8E9698`). İç yüz toz boyalı alüminyum (`#C3C6CD`), x 7–93, y 3–89. Aralarında ince koyu çizgi [G].
- Petrol etiket x 14–28, y 7–12. `SIMATIC HMI` koyu gri, x 67–87, aynı hizada. Yazının hemen sağında, x 89, y 9,5'te ışık algılayıcısı: çapı 4 mm koyu yuvarlak [G], işlevi [B].
- Ekran siyah cam, x 13–87, y 20–80. `TOUCH` yazısı ve tuş yoktur [G].
- TP1500 Outdoor aynı düzenle çizilir; ekranı x 10–90, y 13–81 [T].
- Alt portlar 7 inçlik standart Comfort gibidir; X3 yoktur [B].

## siemens-comfort-pro

- Önyüz kenardan kenara siyah camdır, çevresinde ince koyu metal çizgi, köşe yarıçapı 3 mm [G].
- Petrol etiket sol üstte: x 6–14, y 3–6. `SIMATIC HMI` sağ üstte, silik gri, x 84–94 [G].
- Ekran [G]: TP1200 x 8–92, y 13–87. TP1500 x 6–94, y 11–89. TP1900 x 5–95, y 10–90. TP2200 x 5–95, y 9–91.
- Arka gövde açık gridir (`#D8D9DA`). Ortada üst kenardan %80'e kadar inen, x 26–74 arası çıkıntı ve beş düşey soğutma çizgisi vardır [G].
- Bağlantı parçası istenirse alt kenarın ortasına çizilir: 76 mm genişlik, 48 mm yükseklik [B]. JSON'daki yükseklik bunu kapsamaz.
- Portlar arka kapağın altındadır; dışarıdan görünmez [B].

## siemens-mobile-panels-2

- Gövde [G]: köşeleri geniş yuvarlatılmış (yaklaşık 20 mm) koyu mavi gri plastik (`#5F7180`). Dışında kalın darbe kenarı, içinde koyu ekran yüzü vardır.
- F tiplerinde (`estop: true`) üst kenarın ortasında turuncu bir yuva (`#E8622A`) ve kırmızı mantar düğme bulunur. Düğmenin genişliği önyüzün yaklaşık %20'sidir. F tipinin fazladan 23 mm yüksekliği bu düğmedir [B: 195 ile 172, 224 ile 201 mm]. Yuvasız tipte üst kenar düzdür.
- Gövde bu yüzden F tiplerinde y 12–100, KTP400F'de y 10–100 arasına çizilir [G].
- Tuşlar ekranın iki yanındadır, altında değil [G]. `f_keys` ikiye bölünür: 2+2, 4+4, 5+5. Sütunlar x 9–14 ve x 86–91.
- Her sütunun altında, biraz aşağıda bir kare tuş daha vardır (x 9–14 ve 86–91, y yaklaşık 80–86). Görevi okunmadı [G].
- Ekran [G]: 4 inç x 25–75; 7 inç x 19–81; 9 inç x 18–82. Gövde yüksekliğinin %20'si ile %80'i arası.
- Petrol etiket ekranın sol üstünde. Tuşların LED'i vardır [B].
- Yan görünüşte sağ üstte yuvarlak bir düğme ve arkada tutma kolu vardır [G]. Kablo çıkışı ve onay düğmesi okunan çizimde ayırt edilemedi.

## siemens-unified-basic

- Önyüz tek parça siyah camdır, çevresinde ince açık kenar, köşe yarıçapı 3 mm. Tuş ve `TOUCH` yazısı yoktur [G].
- Petrol etiket sol üstte: MTP400 x 12–52, y 9–17; MTP700 x 10–35, y 7–12; MTP1000 ve MTP1200 x 9–20, y 5–9 [G]. MTP400 ve MTP700 değerleri çizimdeki yazıdan alındı; fotoğrafla doğrulanmadı.
- Ekran [G]: MTP400 x 16–84, y 25–75. MTP700 x 14–86, y 21–79. MTP1000 x 11–89, y 17–83. MTP1200 x 10–90, y 15–85.
- Alttan görünüş, soldan sağa [G]: X61, X62 (USB A), B1 düğmesi, X1 (RJ45), X80 besleme, topraklama. B1 küçük gömük yuvarlak bir bakım düğmesidir [B].

## siemens-unified-comfort

- Önyüz siyah cam, çevresinde ince alüminyum kenar, köşe yarıçapı 3 mm. Tuş yoktur [G].
- Petrol etiket x 5–13, y 3–6; beyaz `SIMATIC HMI` sağ üstte [G].
- Ekran [G]:

| Model | x | y |
|---|---|---|
| MTP700 | 14–86 | 21–79 |
| MTP1000 | 11–89 | 17–83 |
| MTP1200 | 10–90 | 15–85 |
| MTP1500 | 6–94 | 12–88 |
| MTP1900 | 5–95 | 10–90 |
| MTP2200 | 5–95 | 9–91 |

- Alttan görünüş, soldan sağa [G]: dört USB A (ikişer üst üste, X61–X64), X1 (iki RJ45), B1 bakım düğmesi, X2 (gigabit RJ45), X20 (9 uçlu Sub-D), X80 besleme.
- Arkada iki SD yuvası: solda X51 (veri), sağda X50 (sistem) [B].

## siemens-key-panels

- Ekran yoktur. Önyüz fırçalanmış metal görünümlü açık gri (`#C2C6CA`), çevresinde koyu gri ince kenar (`#6B6A73`) [G].
- Petrol etiket sol üstte, `SIMATIC HMI` koyu gri, sağ üstte [G].
- Tuşlar kare, 2,5 mm koyu mor gri çerçeveli (`#5A5870`), yüzü yarı saydam süt beyazı (`#CFDADA`) [G].
- KP32F (`columns: 8, rows: 4`) [G]: tuş alanı x 7–93, y 14–86. Tuş yaklaşık 25 x 25 mm. Sütun aralığı önyüzün %11'i, sıra aralığı %18,5'i.
- KP8 ve KP8F (`columns: 2, rows: 4`) [G]: sütunlar x 21–47 ve 52–78, sıralar y 15–87 arasında eşit aralıklı. İki tipin önyüzü aynıdır.
- Tuş yüzeyi LED'i [B]: kırmızı, mavi, yeşil, sarı, beyaz. Yanarken bütün yüz o renkle dolar: `#D8232A`, `#2C6FBF`, `#3BA55C`, `#E5B33B`, `#F5F6F6`.
- Arka yüz, KP8 [G]: açık gri. Üstte x 33–60, y 17–25 arası siyah klemens (besleme ve giriş/çıkış). Altta y 76–90 arası yan yana iki RJ45.

## siemens-panels-70

- Yerler 09/2007 kılavuzunun ölçü çiziminden ve önyüz resminden okundu [G]; tuş adları ve sayıları [B].
- Gövde açık gri, sağda ve solda koyu yan şerit. Yazı `SIMATIC PANEL`. Tek renk, sarı yeşil karakter ekranı.
- OP 73: 153 x 83 x 28 [B], yatık. Ekran x 24–106 mm, y 22–47 mm. Altında F1–F4, LED'siz. Sağda 2 x 4 sistem tuşu: ◀ ▶, ▲ ESC, ▼ ACK, SHIFT ENTER.
- OP 77A ve OP 77B: 150 x 186 x 38,5 [B], dik; önyüzleri aynıdır. Ekran x 23–127 mm, y 24–66 mm. F1–F4 LED'siz, K1–K4 LED'li. Sağda iki LED: ileti göstergesi ve `HELP`. Altta 3 x 4 sayı tuşu ve 11 denetim tuşu.
- LED'ler hep sönük çizilir; durumları okunmaz. MMC yuvası OP 77B'nin yan yüzündedir, önden görünmez [B].

## siemens-panels-170

- Fotoğraf görülmedi. Yerleşim, aynı ölçüdeki TP 177 ve OP 177B'den tahmin edildi [T].
- TP170A ve TP170B (`keys: false`): `siemens-panels-177` içindeki 6 inç dokunmatik düzeni.
- OP170B (`keys: true`): ekran üst ortada, x 25–75, y 12–47. 24 F tuşu ekranın iki yanında ve altında, sistem tuşları en altta [T]. 24 F tuşunun 18'inde LED vardır, 35 sistem tuşu bulunur [B].
- Renkler eski aile renkleri. Yazı: `SIMATIC PANEL` [T].

## siemens-panels-270

- Fotoğraf görülmedi; ölçüler ve tuş sayıları [B], yerleşim [T].
- TP270 6": `siemens-panels-177` 6 inç dokunmatik düzeni. TP270 10": `siemens-mp-277` 10" Touch düzeni, yazı `SIMATIC PANEL`.
- OP270 6": `siemens-panels-277` OP 277 düzeni. 24 F tuşu (18 LED'li), 36 sistem tuşu [B].
- OP270 10": `siemens-mp-277` 10" Key düzeni. 36 F tuşu (28 LED'li), 38 sistem tuşu [B].

## siemens-panels-177

- Gövde [G]: açık gri plastik, sağda ve solda x 0–7 ve 93–100 arası hafif koyu yan şerit. İç yüz ince koyu çizgiyle çevrilidir. 4 inç tipin gövdesi daha koyudur (`#A49CA0`).
- `keys: "none"` (TP 177A, TP 177B 6"): petrol etiket x 8–23, y 5–11. `SIMATIC PANEL` x 68–92. Turkuaz alan x 16–84, y 17–83. Ekran x 22–78, y 21–79. `TOUCH` turkuaz harflerle x 85–92, y 17–47 [G].
- `keys: "four"` (TP 177B 4"): turkuaz alan x 11–90, y 11–88. Ekran x 15–85, y 16–64. 4 F tuşu y 74–87, sol üst köşeleri siyah kare [G].
- `keys: "full"` (OP 177B): turkuaz alan x 15–85, y 9–46 ve ortada x 21–78 ile y 68'e kadar iner. Ekran x 25–75, y 15–59. `TOUCH` yatay yazılıdır, x 58–76, y 8–14. Solda x 12–18 ve sağda x 81–87 birer sütun: üstte 4 tuş (y 15–50), altta 3 tuş (y 64–90). Ortada 6 sütun x 3 sıra, x 26–75, y 64–90 [G]. Toplam 32 tuş, çizimden sayıldı.
- Alttan görünüş, TP 177B 4", soldan sağa [G]: 9 uçlu Sub-D (X10), kıskaç oluğu, RJ45 (X1), sağda üstte besleme ve altında USB A (X20). Bellek kartı yuvası yan yüzdedir [B].

## siemens-panels-277

- TP 277 (`keys: false`): önyüzü TP 177B 6" ile aynı ölçü ve düzendedir. Ekran çevresi x 16–84, ekran x 22–78 [G].
- OP 277 (`keys: true`) [G]: gümüş gri yüz. Turkuaz alan x 9–66, y 12–74. Ekran x 17–57, y 18–62.
  - Sol F sütunu x 9–14, sağ F sütunu x 61–66: üstte 4 tuş (y 17–52), altta 2 tuş (y 65–83).
  - Alt F tuşları 2 sıra x 6, x 18–55, y 65–83. Toplam 24.
  - Tuş takımı mavi gri, x 71–92: üstte y 9–47 harf ve sayı tuşları, y 49–57 sistem tuşları, çift ok sütunu x 69–74, y 45–60.
  - Oklar artı düzeninde, ortası x 79, y 70. Sağ sütunda HELP y 63, ESC y 70, ACK (sarı) y 78, ENTER (yeşil) y 88.
  - Alt sırada x 67–86, y 88: TAB, SHIFT, CTRL, ALT.
- Yazı: `SIMATIC PANEL` [G].

## siemens-mp-277

- Yazı her modelde `SIMATIC MULTI PANEL` [G].
- 8" Touch [G]: yeşilimsi gri kenar (`#A3ADA6`), metalik iç yüz. Turkuaz alan x 14–85, y 13–87. Ekran x 18–82, y 19–81. `TOUCH` x 86–92, y 13–45.
- 10" Touch [G]: turkuaz alan x 14–86, y 14–86. Ekran x 18–82, y 20–79. `TOUCH` x 87–94, y 14–38.
- 8" Key [G]: petrol etiket x 5–14. Ekran x 16–60, y 15–67. Yan F tuşları 5+5 (x 9–13 ve 63–67, y 13–59). Alt F tuşları 2 sıra x 8, x 17–60, y 71–88. Tuş takımı x 69–92, y 13–88. Toplam 26 F tuşu, 18'i LED'li [B].
- 10" Key [G]: çerçevenin dört köşesine yakın, sol ve sağ kenarda yarım yuvarlak vida yuvası vardır. Turkuaz alan x 10–67, y 11–74. Ekran x 16–61, y 13–64. Yan F tuşları 6+6, y 11–57. Alt F tuşları 3 sıra x 8, x 17–61, y 68–88. Tuş takımı x 71–92: harf ve sayılar y 14–40, sistem tuşları y 43–49, oklar ortası x 80, y 71, ACK sarı y 77, ENTER yeşil y 86. Kılavuz 34 F tuşu (26 LED'li) yazar [B], çizimde 36 sayıldı.
- Alttan görünüş, 8" Touch, soldan sağa [G]: iki USB A (X20, X21), RJ45 (X1), 9 uçlu Sub-D (X10), besleme.

## siemens-mp-377

- Fotoğraf görülmedi; yerler ölçü çizimindendir [G]. Renkler MP 277 gibi alınır [T].
- 12" Touch: ekran x 13–86, y 16–85; çevresinde ince çift çizgi. `TOUCH` x 89–94, y 13–31.
- 15" Touch: ekran x 12–88, y 13–87. `TOUCH` x 91–95, y 11–31.
- 19" Touch: ekran x 11–89, y 10–86. Çizimde etiket, yazı ve `TOUCH` görülmez.
- 12" Key: köşelere yakın dört vida yuvası. Ekran x 13–64, y 13–73. Yan F tuşları 8+8 (x 7–11 ve 67–70, y 13–66). Alt F tuşları 2 sıra x 10, x 14–63, y 76–89. Tuş takımı x 71–92: üst grup y 14–40, tek sıra y 47–52, oklar ortası x 82, y 73, alt sıra y 83–89.

## siemens-ipc477e

- Önyüz [G]: açık gümüş kenar (`#C9CCCB`), içte ince açık mavi alan (`#8FBCCB`), onun içinde siyah ekran çevresi.
- Siyah alan x 5–94, y 2–84. Petrol etiket x 10–18, y 3–6. `SIMATIC HMI` beyaz, x 79–90. `TOUCH` sağda, x 90–94, y 13–33 [G].
- Ekran [G]: 15" x 10–90, y 13–80. 19" x 7–93, y 12–82. 22" x 9–92, y 12–83.
- USB kapağı: sol altta gri dikdörtgen, sağ ucunda tırnak. 15" x 9–20, y 86–93; 19" ve 22" x 7–15, y 87–94 [G]. Arkasında bir USB A vardır [B].
- Alt portlar, 24 V tipi [B, sıra G]: kapaklı açma kapama anahtarı, besleme, topraklama, dört USB 3.0, iki DisplayPort, iki veya üç RJ45, isteğe bağlı iki seri port, CFast yuvası. JSON biçiminde DisplayPort türü olmadığı için orada yalnızca notta geçer.

## Belirsiz kalanlar

- TP/OP 170 ve 270 ailelerinin önyüzü hiç görülmedi.
- KP400 Basic color PN: kılavuz çizimi 162 x 190 mm, Japonya broşürünün tablosu 150 x 186 mm. Çizim esas alındı.
- KP900, KP1200 ve KP1500 Comfort'ta F tuşlarının sol, sağ ve alt dağılımı küçük bir çizimden sayıldı.
- Mobile Panel'lerin tuş altındaki kare düğmeleri ile yan düğmelerinin görevi okunmadı.
- LED renkleri yalnızca Key Panel tuşları için belgelidir.

## Kaynaklar

Belge adları ve adresleri `library/siemens-hmi.json` içinde, ailelerin `sources` alanındadır.
