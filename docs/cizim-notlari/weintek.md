# Weintek çizim notları

Veri dosyası: `library/weintek.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Bu notlar hazırlanırken hiçbir ürün görseli incelenmedi.** Ölçüler ve port listeleri üretici sayfalarındandır; yerleşim ve renkler tahmindir. Çizim bitmeden önce gerçek bir ön yüzle karşılaştırılmalıdır.

**Kanıt işaretleri**

- **[B]** Üretici sayfasında okundu.
- **[A]** Yalnızca veri sayfasının arama alıntısında görüldü.
- **[T]** Tahmin veya genel ürün bilgisi.

Bütün renk kodları ve işareti olmayan bütün konumlar **[T]** sayılır. Koordinatlar gövdenin sol üst köşesinden yüzde veya mm olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez; marka yeri boş kalır veya düz metin yazılır.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| Plastik çerçeve, cMT X, cMT, iP, iE | `#2C2E31`, dış kenar `#17181A` |
| XE ve eMT çerçeve, alüminyum gri | `#8D9296`, iç kenar `#3A3D40` |
| i serisi çerçeve, koyu gri | `#4B4E52` |
| Cam yüzey (`bezel: glass`) | `#0E1012`, metal kenar `#A9ADB1` |
| Kapalı ekran | `#15181B` |
| Kutu tipi cihaz gövdesi | `#E4E5E3`, kenar `#B4B7B5` |
| Yazı, koyu ve açık gövdede | `#D8DADC`, `#2B2B2B` |
| LED yeşil, turuncu, kapalı | `#35C44A`, `#F28A00`, `#5E6266` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## Ortak panel düzeni [T]

- Tek parça düz çerçeve, köşe yarıçapı 4 mm, dış kenarda 1 mm koyu çizgi. Ön yüzde tuş, vida ve port yoktur.
- Ekran ortadadır. Ekran alanı: 4,3 inç 95 x 54; 5,6 inç 113 x 85; 7 inç 154 x 86; 9,7 inç 197 x 148; 10,1 inç 223 x 125; 12,1 inç 246 x 184; 15 inç 304 x 228; 15,6 inç 344 x 194; 21,5 inç 476 x 268 mm. Değerler ekran köşegeni ve en boy oranından hesaplandı.
- `bezel: framed`: ekranın 3 mm dışında ince iç çizgi vardır, dokunmatik yüzey çerçeveden biraz çukurdadır.
- Durum LED'i: alt kenarda sağda tek nokta, çap 2 mm, sağ kenardan 10 mm, alttan 6 mm, yeşil. Adı ve sayısı doğrulanmadı.
- Marka yeri: alt kenarın ortasında 24 x 4 mm, boş bırakılır. Model adı ön yüzde yazmaz.
- Panel kesimi gövdeden her kenarda 4–6 mm küçüktür; arka gövde önden görünmez [B].

## weintek-cmt-x

- Ölçüler [B]: 7 inç plastik tipler 200,3 x 146,3; 10,1 inç tipler 271 x 213; ötekiler veri dosyasında. Eski veri föyü alıntılarından gelen değerler veri föyleriyle düzeltildi.
- `bezel: framed` olan modeller plastik gövdeli ve dirençli dokunmatiktir [B]. Ortak panel düzeni kullanılır.
- `bezel: glass` olan modeller kapasitif cam yüzeylidir [B]. Cam bütün ön yüzü kaplar, 2 mm metal veya plastik kenar kalır; iç çizgi çizilmez. cMT3162X çerçevesi plastik, arkası alüminyumdur; cMT3218XP tümüyle alüminyumdur [B]. cMT3108XP, cMT3152X ve cMT2166X de camlıdır [B].
- `bezel: metal` olan modeller (cMT3072XHT, cMT2158X) alüminyum çerçeveli ve dirençli dokunmatiktir [B]; XE çerçevesiyle çizilir [T].
- Portlar arka alt kenardadır [T]: soldan sağa güç klemensi, USB, `LAN 2`, `LAN 1` [A, cMT3162X (iV) için]; seri portlar `Con.A` ve `Con.B` adını taşır [B]. Con.A RS-485, Con.B RS-232 taşır [B]; ikisi 9 uçlu D-sub olarak çizilir [T].
- cMT3072XH3'te microSD yuvası ve iki USB vardır [B].

## weintek-cmt-x-codesys

- Donanım cMT X ile aynıdır, CODESYS lisansı sonradan eklenir [B]. `weintek-cmt-x` çizimi aynen kullanılır, ön yüze ek yazı konmaz.

## weintek-cmt-ctrl

- Ölçü: 50 x 109 x 81; plastik gövde, 35 mm ray [B].
- Portlar [B]: `Ethernet 1` (gigabit), `Ethernet 2` (100 Mbit), `COM1` RS-232, `COM2` ve `COM3` RS-485. Yerleri okunamadı.
- Gövde: açık gri dikey kutu, köşe yarıçapı 2 mm. Sağ kenarda G/Ç modülü birleşim çizgisi x 96, içinde 10 mm yüksek bağlantı kapağı y 40–50 [T].
- LED'ler [T]: üstte y 5–20, iki sütun, 2 mm nokta ve yanında yazı: `PWR`, `RUN`, `ERR`, `L.V`. Sayfada LED listesi yoktur; adlar doğrulanana kadar yazısız çizilmesi daha doğrudur.
- Yerleşim [T]: iki RJ45 üst üste x 14–46, y 28–44 ve y 47–63; seri port 9 uçlu D-sub, dikey, x 58–82, y 28–62; güç klemensi altta x 14–60, y 82–93, üç uç `+`, `-` ve toprak.
- Model adı: üst kenarda 3 mm harf, `cMT-CTRL01` [T].

## weintek-cmt

- Ölçüler: cMT3090 260,6 x 203,1 x 36,5; cMT3151 366 x 293 x 48,2 [B]. cMT3072 kesimi 192 x 138 [A]; dış ölçüsü tahmindir.
- Ortak panel düzeni kullanılır, çerçeve koyu gri [T]. cMT3151 metal çerçevelidir (`bezel: metal`) [B].
- cMT3090'da SD kart yuvası arkadadır [A].

## weintek-cmt-headless

- Ölçü [B]: cMT-SVR 27 x 130 x 115; cMT-SVRX-820 ve cMT-FHDX-820 29,8 x 130 x 115. Öteki tiplerin ölçüsü bulunamadı, tahmindir.
- cMT-SVR, SVRX ve FHDX: dik dar kutu, köşe yarıçapı 2 mm. Üstte model adı ve küçük LED'ler, altında alt alta portlar: RJ45, USB, varsa HDMI ve microSD. Portların türü ve sayısı [B], sırası ve yeri [T].
- `hdmi: true`: portların arasında HDMI soketi vardır. HDMI çıkışı 1080p'dir [A].
- cMT-G01: dikey ray tipi dar kutu; iki RJ45 üst üste, altta küçük klemens [T]. İki LAN ve COM1 RS-232 vardır [A].

## weintek-ip

- Ölçü: MT6071iP, MT8071iP ve MT8072iP 200,4 x 146,5 x 34, plastik gövde, dirençli dokunmatik [B]. MT8051iP ve MT8102iP ölçüleri veri dosyasındadır [B].
- Ortak panel düzeni kullanılır. Portlar arkada: Ethernet, USB Host, `COM1`, `COM2` [B].

## weintek-ie

- Ölçüler [B]: MT8051iE ve MT8053iE 4,3 inç gövde 128 x 102; MT8070iE, MT8071iE ve MT8073iE 200,3 x 146,3; MT8102iE ve MT8103iE 271 x 213. MT8121iE ve derinlikler veri dosyasındadır.
- Ortak panel düzeni kullanılır.
- MT8051iE arka port sırası: güç, COM, USB Host, Ethernet [A]. MT8102iE'de seri portlar `Con.A` ve `Con.B` adını taşır [A].

## weintek-xe

- Ölçüler [B]: MT8090XE ve MT8092XE 260,6 x 203,1 x 36,5, plastik; MT8121XE3 317 x 243 x 41, plastik; MT8150XE 366 x 293 x 57, alüminyum.
- Metal görünümlü gri çerçeve, içte siyah ekran bandı 6 mm [T].
- Arkada 9 uçlu D-sub RS-232 ve CAN Bus portu vardır (MT8092XE) [A].

## weintek-emt

- Yalnızca panel kesimleri okundu [A]: eMT3070B1 192 x 138; eMT3120A 305 x 231; eMT3150A 352 x 279. Dış ölçüler bunlardan tahmin edildi.
- XE ile aynı gri çerçeve ve siyah iç bant kullanılır [T].

## weintek-mt8000-i

- Ölçüler [A]: MT6056i 204 x 150 x 48; MT6070iH 200 x 146 x 42,5; MT8070iH 200,3 x 146,3; MT8100i 271 x 212 x 50.
- Koyu gri plastik çerçeve, köşe yarıçapı 5 mm; ekran çevresinde 4 mm eğimli iç kenar [T].
- LED'ler [T]: sağ alt kenarda yan yana üç nokta, `PWR`, `CPU`, `COM`; güç yeşil, diğerleri turuncu. Adlar doğrulanmadı.
- Arkada USB Client portu vardır; MT8070iH ve MT8100i'de Ethernet de vardır [A].

## Kaynaklar

Bağlantılar `library/weintek.json` içinde her ailenin `sources` alanındadır. PDF veri sayfaları açılmadı; yalnızca arama alıntıları kullanıldı.
