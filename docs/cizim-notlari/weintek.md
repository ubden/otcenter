# Weintek çizim notları

Veri dosyası: `library/weintek.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

Kutu tipi cihazların (cMT-SVR, SVRX, FHD, FHDX, G01, CTRL01) ve i serisinin ön yüzü ile bütün panellerin lamba yerleri veri sayfalarındaki ölçülü şekillerden ölçüldü. Öteki panellerde ekranın büyüklüğü ve ortada oluşu şekillerle karşılaştırıldı; **çerçevenin biçimi ve renkler tahmindir.**

**Kanıt işaretleri**

- **[B]** Üretici sayfasında, veri sayfasında veya kılavuzda okundu ya da oradaki ölçülü şekilden ölçüldü.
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
| Kutu tipi cihaz gövdesi, koyu gri | `#6A6B6A`, yanlar `#525352` |
| Kutu tipi cihazın besleme fişi, yeşil | `#3F8F55`, yuvası `#2C6B40` |
| Yazı, koyu ve açık gövdede | `#D8DADC`, `#2B2B2B` |
| LED yeşil, turuncu, kapalı | `#35C44A`, `#F28A00`, `#5E6266` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## Ortak panel düzeni [T]

- Tek parça düz çerçeve, köşe yarıçapı 4 mm, dış kenarda 1 mm koyu çizgi. Ön yüzde tuş, vida ve port yoktur.
- Ekran ortadadır [B]. Ekran alanı: 4,3 inç 95 x 54; 5,6 inç 113 x 85; 7 inç 154 x 86; 9,7 inç 197 x 148; 10,1 inç 223 x 125; 12,1 inç 246 x 184; 15 inç 304 x 228; 15,6 inç 344 x 194; 21,5 inç 476 x 268 mm. Değerler ekran köşegeni ve en boy oranından hesaplandı.
- `bezel: framed`: ekranın 3 mm dışında ince iç çizgi vardır, dokunmatik yüzey çerçeveden biraz çukurdadır.
- Tek lambalı paneller, gövdenin sol üst köşesinden mm (x / y) [B]: 4,3 inç 38,9 / 11; 7 inç 39 / 15; 10,1 inç 33,5 / 22,6 (1280 x 800 olanlarda 31 / 17); cMT2128X 296,5 / 66; cMT2158X 350,5 / 110,3; cMT3152X 351 / 98,3; 15,6 inç 382 / 97,3; cMT3218XP 527,4 / 143. 12 inçe kadar lambanın üzerinde güç işareti vardır, MT8071iE'de işaret 5 mm alttadır; 15 inç ve üstünde lamba düz bir noktadır. Rengini hiçbir belge yazmaz: çalışırken yeşil, arızada turuncu çizilir [T].
- Üç lambalı paneller [B]: eMT3070B1'de ekranın solunda üstte, soldan sağa ağ, işlemci, güç, işaretleri 5 mm altta. eMT3120A, eMT3150A, cMT3151, MT8121XE3, MT8150XE ve MT8121iE'de ekranın sağında, yukarıdan aşağıya güç, işlemci, ağ; aralık 18 mm, işaretin kendisi yanar. Renkler EasyBuilder Pro kılavuzunun 4-2. sayfasından: güç turuncu, işlemci yeşil, haberleşme mavi [B]; kılavuz eMT ve cMT3151 için haberleşmeye "mavi veya kırmızı" der, mavi çizildi.
- **Açık nokta:** cMT3092X, cMT3090, MT8090XE, MT8092XE, MT8072iP, MT8071iP ve MT6071iP şekillerinde lamba görünmez; EasyBuilder Pro kılavuzu ise bütün panellere lamba yazar. Bunlarda lamba eski tahmini yerinde, sağ altta kaldı [T].
- **Açık nokta:** iP, XE ve eMT şekillerinde, 4,3 ve 10,1 inç iE ile cMT3090, cMT3092X ve cMT3151'de ekranın üstünden ve altından boydan boya birer çizgi geçer [B]. Çizimde yoktur.
- Marka yeri: alt kenarın ortasında 24 x 4 mm, boş bırakılır. Model adı ön yüzde yazmaz.
- Panel kesimi gövdeden her kenarda 4–6 mm küçüktür; arka gövde önden görünmez [B].

## weintek-cmt-x

- Ölçüler [B]: 7 inç plastik tipler 200,3 x 146,3; 10,1 inç tipler 271 x 213; ötekiler veri dosyasında. Eski veri föyü alıntılarından gelen değerler veri föyleriyle düzeltildi.
- `bezel: framed` olan modeller plastik gövdeli ve dirençli dokunmatiktir [B]. Ortak panel düzeni kullanılır.
- `bezel: glass` olan modeller kapasitif cam yüzeylidir [B]. Cam bütün ön yüzü kaplar, 2 mm metal veya plastik kenar kalır; iç çizgi çizilmez. cMT3162X çerçevesi plastik, arkası alüminyumdur; cMT3218XP tümüyle alüminyumdur [B]. cMT3108XP, cMT3152X ve cMT2166X de camlıdır [B].
- `bezel: metal` olan modeller (cMT3072XHT, cMT2158X) alüminyum çerçeveli ve dirençli dokunmatiktir [B]; XE çerçevesiyle çizilir [T].
- Portlar arka alt kenardadır [T]: soldan sağa güç klemensi, USB, `LAN 2`, `LAN 1` [A, cMT3162X (iV) için]; seri portlar `Con.A` ve `Con.B` adını taşır [B]. Con.A dişi 9 uçlu D-sub, RS-485 ve bazı tiplerde CAN Bus taşır; Con.B erkek 9 uçlu D-sub, RS-232 taşır [B].
- cMT3092X ve cMT3152X: veri sayfası Con.A için CAN Bus yazar, yeni kurulum kılavuzu göstermez [B]. Belgeler çelişir; cihazın üzerindeki yazı geçerlidir.
- cMT3072XH3'te microSD yuvası ve iki USB vardır [B].

## weintek-cmt-x-codesys

- Donanım cMT X ile aynıdır, CODESYS lisansı sonradan eklenir [B]. `weintek-cmt-x` çizimi aynen kullanılır, ön yüze ek yazı konmaz.

## weintek-cmt-ctrl

- Ölçü: 50 x 109 x 81; plastik gövde, 35 mm ray [B]. Aşağıdaki yerler veri sayfasının 2. sayfasındaki şekilden ölçüldü, mm [B].
- Portlar [B]: `Ethernet 1` (gigabit) üstte, `Ethernet 2` (100 Mbit) altta, solda; uçları sağa bakar. SD kart yuvası solda altta, dik. Erkek 9 uçlu D-sub sağda dik: `COM1 [RS232] COM2/COM3 [RS485]`, beş uçlu sırası solda.
- Besleme: sağ altta 3 uçlu yeşil fiş, yukarıdan aşağıya `+`, `−`, toprak [B]. Başka klemens yoktur.
- LED'ler [B]: üstte tek başına `L.V`; altında yan yana dört nokta, `CPU` ve `IO` başlıklı ikişer lamba. Her çiftte önce RUN, sonra ERR çizilir; bu sıra şekilde yazmaz, kurulum kılavuzunun 2. sayfasındaki tablonun sırasıdır. Renkleri hiçbir belge yazmaz [T].
- `PLC` RUN / STOP sürgülü anahtarı lambaların altında, `RST` düğmesi onun altındadır [B]. İkisi de `technical/weintek.json` içinde çizimdeki parçaya bağlıdır.
- G/Ç modüllerinin takıldığı soket sağ yan yüzdedir [B]; önden görünmez.

## weintek-cmt

- Ölçüler [B]: cMT3072 200,3 x 146,3 x 35; cMT3090 260,6 x 203,1 x 36,5; cMT3151 366 x 293 x 48,2.
- Ortak panel düzeni kullanılır, çerçeve koyu gri [T]. cMT3151 metal çerçevelidir (`bezel: metal`) [B].
- cMT3090'da SD kart yuvası arkadadır [A].

## weintek-cmt-headless

- Ölçüler [B]: cMT-SVR 27 x 130 x 115; cMT-SVRX-820, cMT-FHD ve cMT-FHDX-820 29,8 x 130 x 115; cMT-G01 27 x 109 x 81. Aşağıdaki sıralar kılavuz ve veri sayfası şekillerinden alındı [B].
- cMT-SVR, SVRX, FHD, FHDX: dik dar kutu. Yukarıdan aşağıya: marka yeri; yan yana üç yassı lamba (ağ, işlemci ve güç işaretli: Communication, CPU, Power); USB-A; `LAN 2`; `LAN 1`; dik erkek 9 uçlu D-sub; 3 uçlu yeşil besleme fişi.
- Besleme uçları yukarıdan aşağıya toprak, `−`, `+` sırasındadır; panellerin tersidir. cMT-SVR toprağı `FG` diye yazar.
- Ethernet soketleri yan yatar. cMT-SVR'de uçlar sağa, ötekilerde sola bakar. cMT-SVR soketlere `Ethernet 2`, `Ethernet 1` ve `USB Host` yazar.
- 29,8 mm genişlikteki tiplerin sağında soğutma levhası görünür.
- Üst yüzde: cMT-SVR'de SD, SVRX'te microSD kart yuvası, FHD ve FHDX'te HDMI. FHD ve FHDX'te kart yuvası yoktur. Alt yüzde iki küçük servis anahtarı ve reset düğmesi vardır. Bunlar ön yüze çizilmez; yerleri `technical/weintek.json` içindedir.
- cMT-SVR çizimi 100 ve 102 tipidir. 200 ve 202 tiplerinde tek Ethernet portu ve Wi-Fi anten soketi vardır, besleme 10,5–28 V'tur [B].
- cMT-G01: kısa ray kutusu, USB'si yoktur. Üstte dört yuvarlak lamba (soldan sağa LAN 2, LAN 1, tanıma, güç), altında `LAN2`, `LAN1` (kendi lambaları yok), erkek 9 uçlu D-sub, besleme fişi. Yan yüzlerin kaburgaları iki kenarda görünür. `Default` düğmesi alt yüzdedir.
- Lamba renkleri cMT-SVR, FHDX ve G01 kılavuzlarından: Communication ve LAN mavi, CPU ve tanıma yeşil, güç turuncu [B]. FHD için yalnız güç lambasının rengi, SVRX için hiçbiri yazılı bulunmadı; ikisi FHDX gibi çizildi [T].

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

- Ölçüler [B]: eMT3070B1 200,3 x 146,3 x 42,5; eMT3120A 317 x 244 x 46; eMT3150A 366 x 293 x 57. Panel kesimleri 192 x 138, 305 x 231 ve 352 x 279 [B].
- Gri metal çerçeve, içinde ekrana inen eğimli kenar ve 3 mm siyah bant [T]. Lambalar için ortak panel düzenine bakın.
- Portlar altta: Ethernet, USB, SD, erkek D-sub RS-232, dişi D-sub RS-485 ve CAN Bus [B]. USB Client eMT3070B1'de Micro, ötekilerde Mini USB'dir [B].

## weintek-mt8000-i

- Ölçüler [B]: MT6056i 204 x 150 x 48; MT6070iH 200 x 146 x 42,5; MT8070iH 200,3 x 146,3 x 42,5; MT8100i 271 x 212 x 50.
- Koyu gri plastik çerçeve [T], köşe yarıçapı 5 mm. Şekillerde köşeleri yuvarlak bir iç çizgi vardır, lambalar ve ekran onun içindedir; ön yüz folyosunun kenarı sayıldı [T]. Çizgi kenardan MT6056i'de 10, 7 inçlerde 5,8, MT8100i'de 6,5 mm içeridedir. MT6056i'nin iki yanında 38–115 mm arasında 7 mm derinliğinde kavrama oyuğu vardır [B].
- MT8100i'nin ekranı 5:3'tür, 218 x 131 mm çizilir; şekilde 223 x 134 mm ölçülür [B].
- LED'ler ekranın üstünde soldadır; ilk lambanın yeri ve aralık MT6056i'de 49,1 / 15,8 ve 10, 7 inçlerde 29,4 / 14 ve 10,1, MT8100i'de 30 / 21,3 ve 18 mm'dir [B]. MT6056i, MT6070iH ve MT8070iH'de soldan sağa `COM`, `CPU`, `PWR` yazar; yazı MT6056i'de lambaların altında, ötekilerde üstündedir. MT8100i'de yazı yerine güç, işlemci ve ağ işareti vardır. Renkleri hiçbir belge yazmaz: güç yeşil, ötekiler turuncu çizildi [T].
- USB Client Mini USB'dir; MT8070iH ve MT8100i'de Ethernet, SD kart ve ses çıkışı da vardır [B].

## Kaynaklar

Bağlantılar `library/weintek.json` içinde her ailenin `sources` alanındadır. Veri sayfaları ve kılavuzlar okundu; adında `search excerpt only` yazan kaynakların yalnızca arama alıntısı görüldü.
