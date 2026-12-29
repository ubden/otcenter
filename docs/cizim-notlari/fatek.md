# FATEK çizim notları

Veri dosyası: `library/fatek.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Bu notlar hazırlanırken hiçbir ürün görseli incelenmedi.** Yerleşim ve renkler büyük ölçüde tahmindir. Çizim bitmeden önce gerçek bir ön yüzle karşılaştırılmalıdır.

**Kanıt işaretleri**

- **[B]** Üretici veya dağıtıcı sayfasında okundu.
- **[A]** Yalnızca üretici belgesinin arama alıntısında görüldü.
- **[T]** Tahmin veya genel ürün bilgisi.

Bütün renk kodları ve işareti olmayan bütün konumlar **[T]** sayılır. Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez; marka yeri boş kalır veya düz metin yazılır.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| FBs gövde, açık gri | `#D9DAD6`, kenar çizgisi `#A9ABA7` |
| FBs orta kapak | `#C9CBC7` |
| B1 ve B1z gövde, koyu gri | `#4A4D51`, orta yüz `#3A3C40` |
| M Series gövde, koyu gri | `#3B3E42`, ince vurgu `#8A9096` |
| P5 çerçeve | `#2B2D30`, iç kenar `#4A4D50` |
| Klemens | `#2A2C2E`, vida `#B9BCBE` |
| Kapalı ekran | `#15181B` |
| Yazı, açık ve koyu gövdede | `#2B2B2B`, `#E8E8E8` |
| LED kapalı | `#5E6266` |
| LED yeşil, kırmızı | `#35C44A`, `#E2231A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## fatek-fbs

- Ölçü: dört gövde genişliği vardır: 60, 90, 130 ve 175 mm [A]. Bütün ana birimler aynı yapıdadır, yalnızca genişlik değişir [A]. 10 ve 14 nokta 60, 20 ve 24 nokta 90, 32 ve 40 nokta 130, 60 nokta 175 mm kabul edildi [T]. Yükseklik 90, derinlik 80 [T].
- Biçim: yatay dikdörtgen, köşe yarıçapı 1,5 mm. Üstten alta beş yatay bant: klemens, uç adları, orta yüz, uç adları, klemens.
- Klemensler: giriş ve çıkışlar ayrı klemens bloklarındadır [A]. Üst blok y 3–17, alt blok y 83–97. Vida başları iki sıra, kaydırmalı; çap 4,5 mm, aralık yaklaşık 7,6 mm. 60 mm gövdede blok x 6–94, geniş gövdede x 3–97.
- Uç adları: üstte y 18–23, girişler `X0`, `X1`…; altta y 77–82, çıkışlar `Y0`, `Y1`….
- Kart kapağı: solda düz bir kapak, sol kenardan 4 mm, genişlik 38 mm, y 26–74. Haberleşme kartı takılmadığında standart kapak kullanılır, her haberleşme kartının kendi kapağı vardır [A].
- PORT0 kapağı: ana birimdeki yerleşik portun ayrı küçük kapağı vardır [A]. Solda, kart kapağının altında veya üstünde 14 x 12 mm kare; port RS232 türünde yuvarlak mini DIN, USB türünde USB B olarak çizilir. Yazı `PORT0`.
- LED'ler: orta yüzün sağında. Durum sütunu yukarıdan aşağı `POW`, `RUN`, `ERR`, `TX`, `RX`; ad ve sıra tahmindir. POW, RUN, TX ve RX yeşil, ERR kırmızı.
- Nokta LED'leri: durum LED'lerinin sağında iki grup, üstte `IN` ve altta `OUT`; her noktada 2 mm kare LED, 4 mm aralık, yanan renk kırmızı. Satır başına en çok 16 LED.
- Model adı: orta yüzün üst kısmında, 3 mm harf, örnek `FBs-24MA`.
- Genişleme bağlantısı: sağ kenarda dar kapak, x son 4 mm, y 40–60.
- Ray mandalı: arkada alt kenardadır; önden 10 x 3 mm küçük çıkıntı görünür. 35 mm ray ve vida delikleri vardır [A]. Vida delikleri sol üst ve sağ alt köşede, çap 4,5 mm.
- `points`: toplam nokta sayısıdır; gövde genişliğini, vida ve LED sayısını belirler. Giriş ve çıkış dağılımı modelde yoksa (20 ve 24 nokta) LED grupları eşit bölünmez, 12/8 ve 14/10 kullanılır [T].

## fatek-b1

- Ölçü: kaynakta okunamadı. FBs genişlikleri kabul edildi [T].
- FBs ile aynı bant düzeni kullanılır, gövde koyu gridir ve orta yüz tek parça parlak görünür.
- Giriş ve çıkış sayıları dağıtıcı sayfasından alındı: 6/4, 8/6, 12/8, 14/10, 24/16, 36/24 [B].
- PORT0: orta yüzün solunda, y 40–62; RS232 [B], yuvarlak mini DIN olarak çizilir.
- Durum LED'leri PORT0'ın sağında alt alta `POW`, `RUN`, `ERR`; nokta LED'leri sağda iki sıra, kırmızı.
- Her iki yana modül eklenebilir: solda analog veya seri port modülü, sağda G/Ç modülü [B]. İki kenarda 3 mm dar bağlantı kapağı çizilir.
- Model adı orta yüzün üst solunda, örnek `B1-24MR`.

## fatek-b1z

- `fatek-b1` ile aynı düzen [T]. Genişletilemez [B], bu yüzden yan bağlantı kapakları çizilmez.
- İkinci port: RS485 [B]. PORT0'ın altında 3 uçlu küçük klemens, 12 x 6 mm, yazı `PORT2` [T].
- En büyük gövde 24 noktadır; 10 ve 14 nokta 60 mm, 20 ve 24 nokta 90 mm [T].
- Model adı örneği `B1z-14M`.

## fatek-m-series

- İşlemci sınıfları `MQ`, `MA`, `MS/MU` ve `ME` [B]. Hangi sınıfın hangi porta sahip olduğu bilinmiyor.
- Ölçü okunamadı; 60 x 100 x 90 yer tutucudur [T].
- Seri için Ethernet, iki RS-485, SD kart yuvası, USB Type-C ve RUN/STOP anahtarı sayılır; klemensler vidasız itmeli tiptir [A]. Bir başka alıntı bir RS485 ve bir RS232 yazar [A].
- Gövde: dikey dikdörtgen, koyu gri, köşe yarıçapı 2 mm, sağda modül birleşim çizgisi x 97.
- Üst bant y 0–12: model yazısı, 3,5 mm harf, `MA` gibi. Marka yeri x 6–40 boş bırakılır.
- LED'ler: x 6–40, y 14–32, alt alta `PWR`, `RUN`, `ERR`, `BAT`; ilk ikisi yeşil, diğerleri kırmızı.
- RUN/STOP anahtarı: x 62–80, y 16–30, küçük siyah yuva.
- USB-C: x 62–80, y 34–38. SD yuvası: x 10–50, y 36–40, ince yatay yarık.
- Ethernet: iki RJ45 üst üste, x 12–40, y 46–62 ve y 64–80. Sayı tahmindir.
- İtmeli klemens: altta x 50–92, y 46–90, iki sütun kare delik, turuncu itme noktaları `#E07B2A`.
- Bu ailede çizim yer tutucu sayılmalı ve ilk düzeltilecek çizim olmalıdır.

## fatek-p5

- Ölçüler [B]: 4,3 inç 128 x 102 x 38,1; 7 inç 201 x 147 x 38,1; 10,2 inç 271,5 x 213,5 x 44,6. 15 inç yaklaşık 365 x 292 [A], alıntı bozuktur.
- Gövde: tek parça koyu çerçeve, köşe yarıçapı 4 mm, dış kenarda 1 mm açık çizgi. Önde tuş yoktur [T].
- Ekran alanı [T]: 4,3 inçte 95 x 54 mm, 7 inçte 154 x 86 mm, 10,2 inçte 222 x 133 mm, 15 inçte 304 x 228 mm. Ortalanır, 2 mm yukarı kaydırılır.
- Ekran çevresinde 2 mm iç çizgi vardır.
- LED: çerçevenin sağ altında tek küçük nokta, çap 2 mm, yeşil. Yeri ve sayısı tahmindir.
- Marka yeri: üst kenarda solda, x 6–20, boş bırakılır. Model adı ön yüzde yazmaz.
- Arka ve alt yüz: USB ve seri portlar, N türlerinde RJ45 Ethernet [A], 24 VDC klemensi. P5150NH arkasında COM3/COM4 için sonlandırma anahtarı vardır [A]. Önden hiçbiri görünmez.
- S ve N türlerinin ön yüzü aynı kabul edildi [T].

## Kaynaklar

Bağlantılar `library/fatek.json` içinde her ailenin `sources` alanındadır. PDF belgeler açılmadı; yalnızca arama alıntıları kullanıldı.
