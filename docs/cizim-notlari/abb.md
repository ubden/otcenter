# ABB çizim notları

Veri dosyası: `library/abb.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesi, üretici yardım sayfası veya veri föyü kopyası.
- **[D]** Distribütör veya satıcı sayfası.
- **[G]** Üretici yardımındaki ya da veri föyündeki görselde veya ölçü çiziminde görüldü. Yüzdeler gözle okunmuştur, ±%3 hata olabilir.
- **[T]** Tahmin veya genel ürün bilgisi.
- Bütün renk kodları [T] sayılır; [G] yazsa da renk gözle seçilmiştir.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez; marka yalnızca düz yazı "ABB" olarak yazılır.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| AC500-eCo V3 gövdesi | `#5A5A5C`, klemens bloğu `#C9CBCA` |
| AC500-eCo V2 gövdesi | `#5A5B5D`, yazılar açık, klemens bloğu siyah [B, V2 veri sayfası s. 1, 2CDC125090M6802 s. 2] |
| AC500 ve klemens tabanı | `#C8C9C7`, dikiş `#9A9C9A` |
| Marka şeridi | `#E3000F`, yazı `#FFFFFF` |
| Emniyet modülü | `#F5E400`, yazı `#1A1A1A` |
| Turuncu mandal | `#E8761E` |
| AC500 ekranı | zemin `#AEB89F`, segment `#20261C` |
| CP600 çerçevesi | gri `#A9ACAD`, siyah tip `#1C1E1F` |
| CP600-Pro camı | `#0E1012` |
| Ekran kapalı, açık | `#14181B`, `#C9D6DF` |
| LED kapalı | `#6B7074` |
| LED yeşil, sarı, kırmızı | `#35C44A`, `#F2B600`, `#E2231A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## abb-ac500-eco

İki ayrı ön yüz vardır; `params.gen` seçer.

**gen 3 (PM50xx)**

- Ölçü: 82 x 135 x 73,05; PM5012'den PM5092'ye kadar ortak ölçü çizimi [B]. Üst ve altta taşan bağlama kulaklarıyla yükseklik 149,5 [B]. Kulaklar x 50–70 arasındadır [G].
- Gövde [G]: koyu gri kutu, üç dikey sütun. Dikişler x 29 ve x 64'te. Köşe yarıçapı 1 mm.
- Sol sütun [G], yukarıdan aşağı:
  - `MC` mikro kart yuvası, sağ üstte, y 3–6. y 11'de yatay basamak.
  - LED grubu y 14–20, iki sütun, üç sıra. Sol: `PWR`, `ERR`, adsız. Sağ: `MC`, `MOD1`, adsız [G, PM5072-T-2ETH görseli]. Adsız ikisi kullanıcının sarı LED'leridir [B].
  - RUN/STOP düğmesi y 23–29, dikdörtgen, genişliği sütunun %85'i. `RUN` LED'i düğmenin üstünde, sol kenarında durur; `RUN` yazısı onun sağındadır [G].
  - RJ45 `ETH1` y 36–46, RJ45 `ETH2` y 52–62; x 7–25. Adları solda dikey yazılır. `params.eth` 1 ise ikinci yuva yerine düz kapak çizin [T].
  - y 66–80 küçük tip yazısı ve kare kod yeri. Kare kodu düz gri kare olarak çizin.
  - Besleme klemensi y 84–95, üç kutup; soldan sağa `⏚`, `L+`, `M`, adları gövdede, klemensin üstünde. Klemensin üzerinde yukarıdan aşağı numara (1–3), turuncu mandal, tel girişi [G]. Sol alt köşede vida deliği.
- Orta sütun [G]: y 1–4 kırmızı şerit, solda "ABB", altında model adı. Sonra üst üste ek kart kapakları: y 4–37, 37–69, 69–100. `params.slots` kadar kapakta ince çerçeve çizin; kalanını düz bırakın [T].
- Sağ sütun [G]: açık gri yaylı klemens bloğu x 70–85, y 4–97, y 52'de ikiye bölünür. Üstte 13, altta 12 kutup. Klemensin üzerinde soldan sağa tel girişi, turuncu mandal, numara (1–25); ad ve LED klemensin sağında [G]. `params.io_rows` 1 ise alt blok yoktur. Uç sırası ABB yardımındaki uç tablolarındandır (Table 39–42): ilk uç `COM`, sonda `UP` ve `ZP`; röleli tipte her grubun ortak ucu `R` [B].
- Kanal LED'leri [B]: hepsi sarı, 1,5 mm kare, x 92–95. Girişler `I0…I11`; transistör çıkış `O0…O7`, röle çıkış `NO0…NO5` (`params.relay`); ayarlanabilir kanallar `C12`, `C13`. PM5012'de `I0…I5` ve `O0…O3` veya `NO0…NO3`.
- LED renkleri [B]: PWR yeşil, RUN yeşil, ERR kırmızı, MC sarı, MOD1 sarı.

**gen 2 (PM55x, PM56x)**

- Ölçü: 82 x 135 x 74 [B].
- Gövde [G]: açık gri. Üstte tam genişlikte ince kırmızı şerit y 0–4, solda "ABB", sağda model adı [T].
- y 5–20: solda `PWR`, `RUN` yeşil, `ERR` kırmızı; sağda dörder LED'lik dört sütun kanal LED'i, sarı [B, 2CDC125090M6802].
- y 22'de yatay basamak; altı biraz geridedir [G].
- Sol: y 23–52 seçenek kapağı; üstünde RUN/STOP anahtarı, SD kart yuvası ve COM2 yeri [B, 2CDC125090M6802].
- Sağ: 20 uçlu tek dikey klemens. Yazılar kılavuzdan [B]: PM554-T ve PM564-R-AC gösterilir; PM554-R ve PM564-T bu iki tipin giriş ve çıkış bölümlerinden birleştirildi [T].
- Sol alt: COM1 için 9 kutuplu dişi D-sub, x 8–28, y 75–95, yuvarlatılmış çerçeve [G]. Etiketi `COM1`.
- `params.eth` 1 ise D-sub üstünde RJ45, x 8–28, y 58–70 [T]. Besleme klemensi 5 kutupludur, altta x 40–70: `L+ M FE L+ M`, AC tipte `L N FE L+ M` [B].

## abb-ac500

- Ölçü: klemens tabanına takılı CPU 67,5 x 135 x 75; CPU modülü tek başına 67,5 x 76 x 54 [B]. JSON tabanlı ölçüyü verir, çünkü kart yuvası dışındaki bütün soketler tabandadır. Tabanın CPU'nun solundaki iletişim yuvaları çizilmez; her yuva 28 mm ekler [B].
- Aşağıdaki y değerleri, taban satırları dışında, 76 mm yüksekliğindeki CPU modülüne göredir.
- V2 (`gen: 2`): tek yuvalı TB511 ile 95,5 x 135 x 75 [B]; yuva çıkınca 67,5 kalır. CPU modülünün görünüşü V3 ile aynı kabul edildi, 2CDC125028M0203 s. 3-4'teki şekil de böyle gösterir [G].
- Gövde [G]: açık gri, köşe yarıçapı 1 mm. y 3–9 kırmızı şerit, solda "ABB", sağda model adı beyaz [T].
- Ekran [G]: x 17–76, y 13–32. Altı haneli yedi segment. Soldaki üçgenler `MC`, `SYS`, `BATT`, `I/O-Bus`; sağdaki kareler `ETH1`, `ETH2`, `COM1`, `CAN`.
- LED'ler [G]: y 41'de yan yana üç kare, x 24, 41 ve 59: `PWR` yeşil, `RUN` yeşil, `ERR` kırmızı. Adları LED'lerin üstünde.
- Tuşlar [G]: iki sütun, dört sıra oval tuş; x 41 ve 59, y 51, 61, 71, 80. Solda `RUN`, `VAL`, `ESC`, `OK`; sağda `DIAG`, `CFG`, yukarı ok, aşağı ok. Tuş başına 7 x 5 mm.
- Pil kapağı [G]: x 4–26, y 45–85; üstünde yarım daire tırnak.
- Hafıza kartı [G]: sağda x 77–97, y 38–68 oval girinti, ortasında dikey kart. Kart kapalı durumda ince yarık olarak çizin.
- Etiket [G]: y 87'de dikiş; altında x 3–32, y 88–98 beyaz şerit.
- `params.xc: true` ise ekranın sağına küçük kar tanesi işareti koyun, bkz. abb-ac500-xc.
- V3 tabanı [G, TB5620-2ETH], alttaki 59 mm: solda sarı uyarı üçgeni ve altında iki vidalı 5 uçlu `CAN` fişi, her uçta iki tel girişi, kahverengi iki mandal ve aralarında numara; ortada üst üste 5 uçlu 24 V klemensi (`L+ L+ M M ⏚`) ve 9 uçlu `COM1`, soldan sağa tel girişi, turuncu mandal, ad; sağda üst üste `ETHERNET 1` ve `ETHERNET 2`, mandal yuvası sağa bakar.
- V2 tabanı [G, 2CDC125028M0203 s. 3-4]: solda üstte yuvarlak M12 `FBP`; ortada aynı iki klemens (`L+ L+ M M FE` ve `COM1`); sağda üstte tek RJ45, altında dik 9 kutuplu dişi D-sub `COM2`, beşli sıra sağda.
- Tabandaki yazıların yeri ve V2 tabanının renkleri [T].

## abb-ac500-s

- Ölçü: 28 x 135 x 75 [B, SM560-S teknik verileri].
- Gövde [G]: bütünüyle sarı. y 0–5 kırmızı şerit; solda "ABB", sağda `params.label` beyaz. FD adları uzundur, punto küçültülür.
- LED'ler [G]: x 50, beşi alt alta, adları solda x 4'ten başlar: `PWR` yeşil y 17, `DIAG` sarı y 22, `RUN` yeşil veya sarı y 27, `I-ERR` kırmızı y 33, `E-ERR` kırmızı y 38. LED 2 x 3 mm.
- Döner anahtarlar [G]: x 50, y 49 ve y 62, çap 8 mm, çevresinde saat yönünde 0–F: 4 üstte, 0 solda, 8 sağda, C altta. Sağlarında `ADDR x10H` ve `ADDR x01H`.
- Beyaz etiket [G]: x 13–87, y 75–83. y 84,5'te yatay dikiş; altı düz sarı.
- Port ve klemens yoktur [B].

## abb-ac500-xc

- Ölçü ve ön yüz abb-ac500 ile aynıdır; aynı çizimi kullanın [B].
- Fark: ekranın sağında, x 82–90, y 14–24, gri kar tanesi işareti. Üretici görselinde işaret görüldü [G]; hangi çeşitte bulunduğu metinden kesin anlaşılmadı.
- Sipariş kodu `1SAP3…` ile başlar [B]. Model adının sonuna `-XC` yazın.

## abb-cp400

Çerçeve, pencere, tuş ve LED yerleri kılavuzlardaki ölçü çizimlerinden mm olarak ölçüldü [G]; `abb.ts` içindeki `FRONTS_400` tablosundadır. Renkler hiçbir belgede yoktur [T].

- Ölçü [B]: CP410M 173 x 105,5 x 51,8; CP415M 96 x 96 x 40,6; CP420B 170,3 x 102,6 x 45,3; CP430 195 x 145 x 59,1; CP435T ve CP440C-ETH 231 x 176 x 45,8; CP450T 297 x 222 x 52,3; CP405 203,6 x 148,5 x 37,1; CP408 270,1 x 211,9 x 43,4.
- Gövde: açık gri `#C4C7C8` çerçeve, içte koyu gri `#4A4E51` folyo. Üstte ince bir bant, solunda "ABB", sağında seri adı; seri adı harfsizdir, CP435T için `CP435` [G].
- CP405 ve CP408: düz, koyu gri `#3A3D40` çerçeve; tuş ve LED yok [G].
- `keys: "full"` (CP410): 16 tuş [B].
- `keys: "side"`: `MENU` ile F tuşları pencerenin sağında tek sütun. CP430'da F1–F5, CP440C'de F1–F6, CP450T'de F1–F7 [G].
- `keys: "below"` (CP435T): `MENU` ile F1–F6 pencerenin altında tek sıra [G].
- `keys: "none"`: CP415M, CP420B, CP405, CP408 [G].
- LED adları ve yerleri [G]: CP410 `Power` ve `COM1`; CP415 `COM1` ve `Power`; CP420 `Power`, `COM1`, `COM2` alt alta; CP430 `Network`, `COM2`, `COM1`, `Power`; CP435, CP440 ve CP450 `Network`, `COM3`, `COM2`, `COM1`, `Power`. LED renkleri [T].
- CP410M'de LED'in yazısı `COM1`, arkadaki soketin adı `COM2`'dir; ikisi de kılavuzdan böyle okundu [B].
- `mono: true` ise ekran zemini `#B7C0AE`, yazı koyu.
- Bağlantılar arkada veya alttadır, önden görünmez. CP435T, CP440C-ETH ve CP450T'nin CF yuvası arka gövdenin yan duvarındadır, önden bakınca solda; yüksekliği ölçü çiziminden okundu [G], ön yüze uzaklığı yaklaşıktır.

## abb-cp600-eco

- Ölçü: CP604 147 x 107 x 34 ve CP607 187 x 147 x 34 (5 mm çerçeve, 29 mm gövde) [B]; CP610 282 x 197 x 35 (6 mm çerçeve, 29 mm gövde) [B].
- Çerçeve [G]: düz, köşe yarıçapı 4 mm. Çevrede 1,5 mm içeride ikinci ince çizgi vardır. `frame: "grey"` gri, `"black"` siyah.
- Gri tipte üst kenarda ince kırmızı şerit görüldü [G]; kalınlığı 3 mm [T]. Siyah tipte şerit yoktur.
- Ekran: CP604'te etkin alan 96,4 x 55,3 [B]; yatayda ve dikeyde ortalı, x 17–83, y 24–76 [G]. CP607 ve CP610'da genişliğin %81'i, ortalı [T].
- Önde tuş, LED ve port yoktur [G].
- Portlar altta, arka gövdededir [G]. Alttan bakışta soldan sağa: USB, LAN, COM (9 kutuplu D-sub), 24 V klemensi (3 kutup). Arkadan yazılar `24V`, `COM`, `LAN`, `USB`.

## abb-cp600

- Ölçü [B]: CP620 147 x 107 x 56; CP630 ve CP635 187 x 147 x 51; CP651 287 x 232 x 60; CP661 ve CP665 336 x 267 x 60; CP676 392 x 307 x 64; CP6407 187,5 x 147,5 x 44; CP6410 287,5 x 232,5 x 44; CP6415 392,5 x 307,5 x 49.
- Ön yüzün renkli görseli incelenmedi; görünüş [T]: metal, açık gri `#B4B7B8` çerçeve, köşe yarıçapı 5 mm, üst kenarda 4 mm kırmızı şerit ve solunda "ABB".
- Ekran [T]: 4:3 tiplerde genişliğin %74'ü, geniş tiplerde %82'si; yatayda ortalı, dikeyde merkezin %2 altında.
- `gen: 1`: tek durum LED'i sol üstte, kırmızı şeridin altında; yeşil, hatada kırmızı [B, 3ADR010098 s. 28]. Tuş yok.
- `gen: 2` (CP64xx): kırmızı şerit incelir, çerçeve koyulaşır `#5B5F61` [T]. Sağ alttaki LED hiçbir belgede görülmedi [T], bu yüzden adsızdır.
- Portlar arka gövdenin altındadır [G]. CP630, CP635, CP651, CP661, CP665, CP676 ve CP64xx tiplerinde USB soketleri dik durur [G]; CP620'nin tek USB soketi yatay durur [G, 3ADR010098 s. 20].

## abb-cp600-pro

- Ölçü [B]: CP6605 147,42 x 107 x 60,5; CP6607 187,42 x 147,42 x 55,5; CP6610 282 x 197 x 60,5; CP6615 422 x 267 x 64,2; CP6621 552 x 347 x 64,2.
- Cam ön yüz ve çoklu dokunma [B]. Görünüş [T]: kenardan kenara siyah cam, çevresinde 2 mm metal kenar `#8F9395`, köşe yarıçapı 4 mm.
- Ekran [T]: genişliğin %82'si (5 ve 7 inç) ile %90'ı (21,5 inç), ortalı.
- Sol üstte küçük "ABB" yazısı, beyaz veya kırmızı; tuş ve LED yok [T].
- Portlar arka gövdenin altındadır [G]. USB soketleri CP6605'te yatay, diğerlerinde dik durur [G]. CP6607, CP6610, CP6615 ve CP6621'de alttan bakınca, ön yüz yukarıdayken soldan sağa: iki USB, iki Ethernet, seri fiş, üçüncü Ethernet, besleme [G, 3ADR010108 s. 17].
