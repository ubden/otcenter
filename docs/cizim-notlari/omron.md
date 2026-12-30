# Omron çizim notları

Veri dosyası: `library/omron.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesinin metninde okundu (kılavuz, veri sayfası veya katalog; bazıları distribütör kopyası).
- **[A]** Arama sonucundaki alıntıda görüldü, belge açılamadı.
- **[G]** Üretici kataloğundaki küçük resimde görüldü. Resimlerin renkleri bozuk okundu; bu yüzden biçim ve yer güvenilir, renk kodu tahmindir.
- **[T]** Tahmin veya genel ürün bilgisi. Çizimden önce gerçek ürün görseliyle karşılaştırın.

Bütün renk kodları ve yanında işaret olmayan bütün yüzdeler **[T]** sayılır. Resmi görülen aileler: CPM1A, CPM2A, NB, NA, NS, NV. Diğer ailelerin resmi görülmedi; onlarda kılavuzun parça listesi kullanıldı.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez; marka yazısının yeri boş bırakılır veya düz metinle model adı yazılır.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| CP serisi gövde (siyaha yakın) | `#2B2D30` |
| CPM gövde, açık gri | `#D5D5CE` |
| CPM klemens kapağı | `#26282A` |
| CJ ve CS gövde | `#3A3C40` |
| NJ ve NX gövde | `#1F2124` |
| NX1P2 gövde | `#2A2C2F`, klemens `#3C3F43` |
| Panel fildişi, gümüş, siyah | `#D9D4C5`, `#B9BCBE`, `#26282B` |
| Yazı, koyu ve açık gövdede | `#E8E8E8`, `#2B2B2B` |
| LED kapalı | `#5E6266` |
| LED yeşil, sarı, turuncu, kırmızı | `#35C44A`, `#F2C200`, `#F28A00`, `#E2231A` |
| Yedi parçalı gösterge | zemin `#1A0A0A`, rakam `#E2231A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |
| Klemens vidası | `#B9BCBE` |

## omron-cpm1a

- Ölçü: 66, 86, 130 ve 150 genişlik (10, 20, 30, 40 nokta) [A]; derinlik AC beslemede 70, DC beslemede 50 [A]; yükseklik 90 [T].
- Gövde: açık gri dikdörtgen. Üstte ve altta gövde boyunca birer siyah klemens kapağı bulunur, her biri yüksekliğin yaklaşık %18'i [G]. Kapakların altından vida başları görünür. Üst ve alt kenarda küçük bağlantı kulakları vardır [G].
- Orta alan: y 20–80, düz açık gri yüz. Üst kapağın altında ve alt kapağın üstünde küçük uç numaraları yazılıdır [G].
- Giriş LED'leri: orta alanın sol üstünde, x 15–50, y 25–37, en çok iki satır; satır başında `IN` ve kanal kutusu [G]. Yanınca sarı [T].
- Durum LED'leri: giriş ve çıkış satırlarının arasında, x 18–45, y 42–55, iki satır iki sütun: `PWR`, `ERR/ALM` üstte; `RUN`, `COMM` altta [G]. PWR ve RUN yeşil, ERR/ALM kırmızı, COMM sarı [T].
- Çıkış LED'leri: x 15–50, y 60–72, satır başında `OUT` [G].
- Yazı: sağ üstte, x 65–93, y 28–40, `SYSMAC` ve altında `CPM1A`, 3 mm harf [G].
- Çevre birimi portu: sol altta kapaklı dikdörtgen, x 3–13, y 62–80 [G, yer yaklaşık].
- Genişleme konnektörü (`expansion`): sağ kenarda kapak, yanında `EXP` [G]. 10 ve 20 noktalı tiplerde yoktur [B].

## omron-cpm2a

- Ölçü: 20 ve 30 nokta 130 x 90 x 90 [A]; 40 ve 60 noktada genişlik 150 ve 195 [T].
- Gövde: CPM1A ile aynı düzen; açık ile orta gri arası gövde, üstte ve altta siyah klemens bloğu [G]. Kapaklar açıkken iki sıra vida görünür: her blokta üst üste iki sıra.
- LED alanı: sol üstte, x 15–42, y 22–62 [G]. Yukarıdan aşağıya `IN` satırları, durum satırı, `OUT` satırları.
- Durum satırı tek sıradır: `PWR`, `RUN`, `COMM`, `ERR/ALM` [G]. Renkler CPM1A gibi [T].
- Yazı: `SYSMAC CPM2A`, 60 noktalı tipte sağ üstte x 60–88, y 26–33; 30 noktalı tipte LED'lerin üstünde, y 21–26 [G].
- Çevre birimi portu: sol kenarda, kapaklı dar yuva, x 3–13, y 32–75. Kapak kapalıyken sol altta `PERIPHERAL` yazısı görünür [G].
- RS-232C portu: 9 uçlu dişi D-sub, dik değil yatay, sağ yarıda x 62–80, y 38–55; kapaklıysa düz kapak ve altında `PORT` [G].
- Genişleme: sağ alt kenarda `EXP` kapağı [G].

## omron-cp1e

- Ölçü: normal tip 66, 86, 130, 150, 195 x 90 x 85; E(S), N(S) tipleri aynı genişlikte 79 derinlik [B]. E ve ES tiplerinde yalnızca USB vardır; NS tipinde RS-232C, NS1 tipinde RS-232C ve RS-485 klemensi bulunur [B].
- Gövde [T]: siyaha yakın mat gövde. Üst ve alt %18 klemens bloğu; vidalar kendi kapağının altındadır. Orta alan hafif öne çıkıktır.
- USB portu [T]: sol üstte küçük kapak, x 4–14, y 24–42, yanında `PERIPHERAL`.
- Durum LED'leri [T]: USB kapağının sağında, tek sütun altı satır, x 18–26, y 24–60, sırası `leds` parametresindedir. POWER ve RUN yeşil, ERR/ALM kırmızı, INH, PRPHL ve BKUP sarı.
- Giriş LED'leri üst klemensin altında, çıkış LED'leri alt klemensin üstünde, sarı, sekizli gruplar halinde [T].
- N tipinde yerleşik RS-232C vardır; S tipinde de vardır, S1 tipinde ayrıca RS-485 klemensi vardır [B]. D-sub sol altta, x 4–20, y 52–72; RS-485 klemensi beş uçlu, onun sağında [T].
- `option_slots` 1 ise sağ altta 36 x 36 mm düz kapak çizilir: x 62–88, y 28–70 [T]. E, S ve N14/N20 tiplerinde yuva yoktur [B].
- Yazı [T]: `CP1E` orta üstte, 4 mm harf; altında model kodu.

## omron-cp1l

- Ölçü: 66 (L10), 86 (L14, L20), 130 (M30, EL20, EM30), 150 (M40, EM40), 195 (M60) x 90 x 85 [B, katalog çizimi]. Kulaklarla toplam yükseklik 110, vida ekseni aralığı 100 [B]. Vida deliği 4,5 mm [B].
- Gövde [T]: CP1E ile aynı koyu gövde ve düzen; üst ve alt klemens bloğu sökülebilir.
- USB (L ve M): sol üstte kapak, x 4–14, y 24–42 [T]. EL ve EM tiplerinde aynı yerde RJ45 bulunur, altında MAC etiketi alanı [T]. Hangi tipte hangi portun olduğu [B].
- Durum LED'leri: CP1E ile aynı altı LED ve renkler [T].
- Analog ayar potu ve harici analog giriş konnektörü: LED sütununun altında, 6 mm yuvarlak düğme ve iki uçlu beyaz soket [T].
- Hafıza kaseti yuvası: sol altta dar kapak, x 4–16, y 55–75 [T].
- `option_slots`: 1 veya 2 adet 36 x 36 mm kapak, alt orta ve sağda yan yana. İki yuva varsa x 45–68 ve x 70–93, y 30–72 [T].
- Genişleme: M, EL ve EM tiplerinde sağ kenarda şerit kablo kapağı [T].

## omron-cp1h

- Ölçü: 150 x 90 x 85 [T]; alıntıdaki 40 noktalı tip ölçüsü 110 yükseklikle verilir [A]. Üç tipin gövdesi aynı alındı [T].
- Gövde [T]: CP1L-M40 ile aynı dış biçim, koyu gövde.
- İki haneli yedi parçalı gösterge vardır: durum LED'lerinin sağında, x 26–33, y 24–38, kırmızı [T].
- Durum LED'leri: CP1E ile aynı altı LED, x 18–25, y 22–55 [T].
- USB kapağı sol üstte, hafıza kaseti yuvası onun altında [T].
- İki opsiyon yuvası altta yan yana [T].
- `analog` doğruysa (XA): sol alt klemensin üstünde ayrı, küçük adımlı analog klemensi ve giriş tipi seçen dört uçlu DIP anahtarı [T].
- `line_driver` doğruysa (Y): alt klemensin solunda hat sürücülü darbe uçları için ayrı grup [T].
- Yazı: `CP1H` sağ üstte, altında `XA`, `X` veya `Y` [T].

## omron-cp2e

- Ölçü: 86 (14, 20 nokta), 130 (30), 150 (40), 195 (60) x 90 x 80 [B]. 10 noktalı tip yoktur [B].
- Gövde [T]: CP1E ile çok benzer koyu gövde, daha düz yüz ve keskin köşe. Üretici de iki gövdenin hemen hemen aynı olduğunu yazar [B].
- E tipi: USB ve RS-232C; S tipi: ayrıca RS-485 klemensi; N tipi: Ethernet, yerleşik seri port yoktur [B].
- N tipinde `option_slots`: 14 ve 20 noktada 1, 30 ve üstünde 2 [B, tablo bozuk çıktı].
- N14 ve N20: tek RJ45, sol altta x 4–24, y 45–72. N30 ve üstü: iki RJ45 yan yana, x 4–30 [T].
- LED düzeni CP1E gibi; Ethernet tiplerinde RJ45 yanında `LINK/ACT` ve `100M` benzeri küçük LED'ler bulunabilir [T].

## omron-cj1

- Ölçü: 31, 49 veya 62 x 90 x 65. Yükseklik ve derinlik veri föyünde yazar [B]; genişlik modele göre değişir ve okunmadı [T]. CJ1M-CPU1, CPU2 ve CJ1G/H tiplerinin her biri kendi içinde aynı önyüzü kullanır [T].
- Gövde [T]: koyu gri dar modül. Üstte ve altta sarı kaydırma mandalı; yan ünite bu mandallarla kilitlenir. Üniteler arasında 1 mm birleşim çizgisi.
- Üst bölüm, y 4–26: solda `CJ1M` ve `CPU13` yazıları, sağda LED sütunu. LED sırası `leds` parametresindedir. RUN yeşil, ERR/ALM kırmızı, diğerleri turuncu; renkler CS1 kılavuzuna benzetildi [T].
- Pil bölmesi: y 27–40, `OPEN` yazılı kapak; altında DIP anahtarı [T].
- Hafıza kartı: solda dikey yuva, y 40–70; üstünde `MCPWR` ve `BUSY` LED'leri ile kart güç düğmesi [T].
- Çevre birimi portu y 42–58, RS-232C 9 uçlu D-sub y 66–92, dik yerleşim [T].
- `io_connector` doğruysa sağ yarıda 40 uçlu dikey MIL konnektör, x 62–92, y 32–90 [T].

## omron-cj2

- Ölçü: CJ2H 48,8 x 90 x 65; CJ2H-EIP 79,8 x 90 x 65; CJ2M-CPU1 31 x 90 x 75; CJ2M-CPU3 62 x 90 x 75 [B]. Üst ve alt mandal çıkıntısı 2,7'şer mm [B]. Aynı sıradaki CPU'ların (CPU64–68, CPU11–15, CPU31–35) önyüzünde yalnızca model adı değişir [B].
- Gövde [T]: koyu gri. Üstte ve altta sarı kaydırma mandalı; mandalların varlığı [B].
- LED'ler üst bölümdedir [B]. CJ2H'de tek sütun, yukarıdan aşağı: `RUN`, `ERR/ALM`, `INH`, `PRPHL`, `COMM`, `BKUP` [B]. RUN yeşil, ERR/ALM kırmızı, diğerleri sarı [B]. CJ2M-CPU3'te COMM yoktur [B].
- Yazı: LED'lerin solunda alt alta `SYSMAC`, `CJ2H`, `CPU64-EIP`, `PROGRAMMABLE CONTROLLER` [B]. Seri adı 4 mm, diğerleri 1,5–2 mm [T].
- Pil bölmesi: LED'lerin altında, üzerinde `OPEN` yazan kapak; içinde pil ve DIP anahtarı [B]. Yer y 28–40 [T].
- Kart LED'leri: `MCPWR` (yeşil) ve `BUSY` (turuncu) ön yüzün ortasında, yanında kart güç düğmesi [B]. Yer y 42–48 [T].
- USB: B tipi, altında `PERIPHERAL` yazısı, kart LED'lerinin altında [B]. Kart yuvası ve çıkarma düğmesi solda, y 50–88 [T].
- RS-232C: 9 uçlu D-sub, en altta, yanında `PORT` [B]; y 66–92 [T]. CJ2M-CPU3'te bunun yerine opsiyon kartı kapağı bulunur [B].
- EIP bölümü: CJ2H-EIP'de sağ sütunda, CJ2M-CPU3'te sağ üstte. Yukarıdan aşağı iki haneli yedi parçalı gösterge ve `MS`, `NS`, `COMM`, `100M`, `10M`; altında düğüm adresi için iki döner anahtar; en altta RJ45 [B]. MS ve NS yeşil veya kırmızı, diğerleri sarı [B]. Döner anahtar çapı 8 mm [T].

## omron-cs1

- Ölçü: 64 x 130 x 123 [T]. Belgedeki ölçü yalnızca resim olarak vardır ve okunamadı. Yükseklik, aynı kılavuzda ölçüsü verilen 35 x 130 x 128 mm'lik başka bir üniteden de desteklenir [B].
- Gövde [T]: koyu gri, CJ'den daha yüksek ve geniş. Üst kenar rafa kancayla takılır, altta tek vida vardır [B].
- LED'ler en üstte, iki sütun: solda `RUN`, `ERR/ALM`, `INH`, `PRPHL`; sağda `BKUP`, `COMM` son iki satırın yanında [B]. RUN yeşil, ERR/ALM kırmızı, diğerleri turuncu [B]. Yer x 40–92, y 4–14 [T].
- Yazı: solda `SYSMAC CS1G` ve `CPU45H` [T].
- Pil bölmesi: `OPEN` yazılı kapak, altında DIP anahtarı [B]; y 17–32 [T].
- Kart bölümü: `MCPWR` (yeşil), `BUSY` (turuncu), kart güç düğmesi, çıkarma düğmesi ve yuva [B]; y 34–60 [T].
- İkinci `OPEN` kapağı: iç kart bölmesi [B]; sol altta, y 60–96 [T].
- Çevre birimi portu `PERIPHERAL`, altında RS-232C D-sub `PORT` [B]; sağda, y 62–76 ve y 78–95 [T].

## omron-nj

- Ölçü: 90 x 90 x 90 [B]; üst ve alt çıkıntı 2,7'şer mm [B]. NJ501, NJ301 ve NJ101 aynı çizimi kullanır [B]. Eksen sayısı, veritabanı, robot, CNC ve SECS/GEM tipleri önyüzde yalnızca adla ayrılır.
- Gövde [T]: parlak siyaha yakın yüz. Üstte ve altta sarı kaydırma mandalı [T renk, B parça].
- Yazı: sol üstte `series_text` (`NJ501`, `NJ301`, `NJ101`), 5 mm harf [T].
- Sol yarı, yukarıdan aşağı: SD kart kapağı, CPU LED'leri, SD kart güç düğmesi, DIP anahtarı, pil konnektörü ve pil bölmesi [B, parça numaralarının sırası]. SD kapağı x 4–40, y 14–40 [T].
- CPU LED'leri ön yüzün üst bölümündedir [B]: `RUN` yeşil, `ERROR` kırmızı, `BUSY` sarı, `SD PWR` yeşil, `SD BUSY` sarı [B]. Yer x 44–58, y 6–30, tek sütun [T].
- Sağ yarı, yukarıdan aşağı: USB (B tipi) `PERIPHERAL`, port 1 EtherNet/IP, port 2 EtherCAT [B sıra]. RJ45'ler x 62–84; y 38–58 ve y 66–86 [T].
- Her RJ45'in yanında üç LED: `NET RUN` yeşil, `NET ERR` kırmızı, `LINK/ACT` sarı [B]. Yer x 48–60 [T]. Port adları `PORT1 EtherNet/IP`, `PORT2 EtherCAT` [T].

## omron-nx1p

- Ölçü: 154 (1040, 1140) veya 130 (9024) x 100 x 71, uç kapağı dahil [B]. DT ile DT1 yalnızca çıkış tipinde ayrılır: NPN ve PNP [B]. SD kapağı yukarı açılınca derinlik 96,3 olur [B].
- Gövde [T]: koyu gri. Sağ kenarda 12 mm genişlikte uç kapağı ayrı parça olarak görünür [B parça, T genişlik].
- Üst şerit: giriş klemensi, vidasız (yaylı), sökülebilir; solunda SD kapağı [B]. SD kapağının altında SD yuvası, DIP anahtarı ve kart güç düğmesi vardır [B]. SD kapağı x 2–18, y 4–28; klemens x 22–88, y 4–24 [T].
- Alt şerit: solda iki RJ45, sağda çıkış klemensi [B]. Port 1 en solda, port 2 onun sağında [B]. RJ45'ler x 3–14 ve x 16–27, y 70–94; çıkış klemensi x 40–88, y 78–96 [T].
- Orta: CPU LED'leri yüzün ortasındadır [B]: `POWER` yeşil, `RUN` yeşil, `ERROR` kırmızı, `BUSY` sarı [B]. Yanlarında her port için `NET RUN`, `NET ERR`, `LINK/ACT` [B]. Yer x 4–28, y 36–62 [T].
- Giriş ve çıkış LED'leri sarıdır; kontak numarasının kendisi yanar [B]. Giriş satırı üst klemensin altında, çıkış satırı alt klemensin üstünde.
- `option_slots`: 40 noktada solda 1 ve sağda 2 olmak üzere iki yuva, 24 noktada bir yuva [B]. Kapaklar 36 x 36 mm, x 32–58 ve x 60–86, y 34–70 [T].
- Pil kapağı: sol orta, küçük dikdörtgen [T yer].
- Yazı: `NX1P2` sol ortada, 4 mm harf [T].

## omron-nx102

- Ölçü: 72 x 100 x 90 [B, P130]. Bütün tipler aynı gövdededir.
- Yerleşim tümüyle [T]: siyah gövde, sağda ince uç kapağı. Sol üstte LED sütunu, altında SD kapağı. Altta üç RJ45: `PORT1` ve `PORT2` EtherNet/IP, `PORT3` EtherCAT. Besleme klemensi sağ üstte, vidasız 8 uçlu blok.
- LED'ler [T]: `POWER`, `RUN`, `ERROR`, `BUSY`, `SD PWR`, `SD BUSY`; renkler NX701 gibi.
- RJ45'ler x 8–32, dikey dizili, y 40–56, y 58–74, y 76–92 [T].

## omron-nx502

- Ölçü: 135 x 100 x 120 [B, P159]. Bütün tipler aynı gövdededir.
- Yerleşim tümüyle [T]: siyah gövde, üst yarıda soğutma ızgarası, sol üstte `NX502` yazısı ve LED'ler. Altta yan yana üç RJ45, x 8–60, y 70–92. SD kapağı sağ üstte. Besleme klemensi sağ kenarda.
- LED adları NX102 ile aynı alındı [T].

## omron-nx701

- Ölçü: 132 x 100 x 100 [B].
- Gövde [T]: siyah, geniş. DIN ray kancaları üstte iki adet [B].
- Üst kenar, soldan sağa: DIP anahtarı (8'li), basma düğmesi, güç ünitesi konnektörü, kanca, fan ünitesi, pil, kart güç düğmesi, SD yuvası, kanca, kılavuz, konnektör [B]. Önden görünüşte bunların çoğu yalnızca üst kenarda çıkıntıdır; fan için x 35–60, y 0–6 arasında ızgara çizilebilir [T].
- LED'ler yüzün ortasındadır, iki grup [B]. Üst grup: `RUN` yeşil, `ERROR` kırmızı, `BUSY` sarı, `SHTDWN` [B ad, T renk: turuncu], `SD PWR` yeşil, `SD BUSY` sarı [B]. Alt grup: `PORT1 EtherNet/IP`, `PORT2 EtherNet/IP` ve `PORT3 EtherCAT` başlıkları, her birinin altında `NET RUN` yeşil, `NET ERR` kırmızı, `LINK/ACT` sarı [B]. PORT1 ve PORT2 alt alta solda, PORT3 sağdadır [B, çizimdeki yazı yerleri].
- Alt kenar, soldan sağa: port 1, port 2, (LED'ler), port 3 [B]. RJ45'ler x 6–20, x 24–38, x 62–76, y 74–95 [T].
- USB portu parça listesinde yoktur [B].

## omron-ny

`kind` parametresi `box` veya `panel` olur.

- Box PC ölçüsü: 282 genişlik, 195 derinlik, 88,75 yükseklik; DVI konnektörüyle 200 derinlik [B]. Bağlantı ayakları arasında 303 mm ölçüsü vardır [B].
- Panel ölçüsü: 332 x 234 x 121 (12,1 inç), 401 x 277 x 121 (15,4 inç); çerçeve pano önünde 8 mm kalındır [B].
- Box gövde [T]: gümüş gri alüminyum `#A9ADB0`, üst yüzde soğutma kanatları. Konnektör yüzü 282 x 88,75 olarak çizilir.
- Konnektörler: güç, I/O konnektörü, iki USB 2.0, iki USB 3.0, üç RJ45, bir DVI-I ve bir seçenek yuvası (RS-232C, DVI-D veya NY Monitor Link) [B]. Sıra [T]: soldan güç x 4–12, I/O x 14–22, seçenek x 26–38, DVI-I x 40–54, USB x 57–68 iki sütun iki satır, RJ45 x 71–95 yan yana.
- LED'ler: `PWR`, `ERR`, `HDD`, `RUN` [B]; güç düğmesinin yanında, soldan sağa [T]. PWR ve RUN yeşil, ERR kırmızı, HDD sarı [T].
- Panel ön yüzü: koyu cam, ince alüminyum çerçeve `#3A3D40`; ekran alanı 261 x 163 veya 331 x 207 mm [B], ortalanmış [T]. LED'lerin panel tipinde önde olup olmadığı okunmadı.

## omron-nt

Bu ailenin hiçbir belgesi açılamadı; ölçü ve yerleşim [T]. Çözünürlükler [A].

- Ölçü: NT11 218 x 113 x 38,2; NT21 190 x 110 x 53,5 (iki ölçü alıntıda geçer, modelle eşleşmesi tahmindir); NT31C 195 x 142 x 54; NT631C 315 x 241 x 48,5 (NS5 ve NS12 gövdesine benzetildi).
- NT11: fildişi çerçeve. Solda tek renkli yeşil ekran, x 8–56, y 20–62. Ekranın altında dört işlev tuşu, sağda sayı tuş takımı (4 x 4) x 64–94, y 15–85. Tuşlar açık gri, köşesi yuvarlak.
- NT21: fildişi veya siyah çerçeve, ortada ekran, x 19–81, y 21–79; tuş yok, dokunmatik. RUN LED'i sol üstte.
- NT31C ve NT631C: çerçeve NS5 ve NS12 gibi. LED'ler sol üstte `POWER` ve `RUN`, yeşil.
- Portlar arkadadır: 9 uçlu ve 25 uçlu D-sub.

## omron-ns

- Ölçü: NS5 195 x 142 x 54; NS8 232 x 177 x 48,5; NS10 ve NS12 315 x 241 x 48,5; NS15 405 x 304 x 75,8 [B]. NSH5 223 x 176 x 70,5 [T].
- Pano kesiti: 184 x 131, 220,5 x 165,5, 302 x 228, 383,5 x 282,5 [B].
- Çerçeve: köşesi hafif yuvarlak, düz ve geniş; dış kenarda ince basamak çizgisi vardır. Ekranın etrafında gri ikinci çerçeve bulunur [G]. Kasa fildişi veya siyah; NS15 gümüş veya siyah [B].
- Ekran alanı [G, yaklaşık]: NS5 x 18–82, y 17–83; NS8 x 13–87, y 13–87; NS10 x 14–86, y 13–87; NS12 x 9–91, y 11–89; NS15 x 11–89, y 11–89.
- RUN LED'i [B parça, G yer]: NS10 ve NS12'de sol üst, x 4, y 13; NS8'de sağ orta, x 95, y 46; NS5'te sol, x 6, y 33. Üçgene benzer küçük pencere, altında `RUN` yazısı. Yeşil çalışıyor, turuncu pil zayıf, kırmızı açılış hatası; kart aktarımında yanıp söner [B].
- NS15: işlev tuşları ön yüzdedir [B]; ekranın sağında ve solunda dikey dizilir [G]. Her yanda dört tuş çizilir [T].
- Portlar arkadadır [B]: güç klemensi, seri A ve B (9 uçlu D-sub), Ethernet, USB A (NS5'te yoktur) ve USB B, kart yuvası, DIP anahtarı, sıfırlama düğmesi, pil kapağı, genişleme kapağı. NS15'te ayrıca RS-422A klemensi ve analog RGB çıkışı vardır [B].
- NSH5: gövde koyu gri, köşeleri büyük yarıçaplı ve lastik kenarlı [G]. Ekran ortada, x 27–73, y 21–77. Ekranın solunda dört, sağında üç tuş görünür; belge toplam on işlev tuşu der (F1–F10) [B sayı, G yer]. Acil durdurma düğmesi sağ üst köşede, yuvarlak, çapı yaklaşık 28 mm, kırmızı; SQG tipinde gri [B renk, G yer]. Sol yanda el kayışı [G]. Üç konumlu izin anahtarı arkadadır [T yer].

## omron-nb

- Ölçü: NB3Q 129,8 x 103,8 x 52,8; NB5Q 184 x 142 x 46; NB7W 202 x 148 x 46; NB10W 268,8 x 210,8 x 54 [B]. TW00B, TW01B, TW10B ve TW11B tiplerinin önyüzü aynıdır; yalnızca arkadaki portlar değişir [B].
- Pano kesiti: 119 x 93, 172,4 x 131, 191 x 137, 258 x 200 [B]. İç basamak çizgisi NB3Q'da 118,5 mm, NB5Q'da 172,2 mm, NB10W'da 257 mm genişlikte çizilir [B].
- Çerçeve: açık gümüş gri, `#C9C6C1`; köşe yarıçapı 3 mm. Dış kenarda ikinci ince çizgi vardır [G].
- Ekran çevresi: çerçeve içinde siyah dikdörtgen [G]. NB7W'de x 15–86, y 15–85; görüntü x 18–82, y 20–80 [G, yaklaşık: resmin en-boy oranı gövde ölçüsüne tam uymuyor, hangi model olduğu yazılı değil]. NB3Q'da siyah alan x 18–82, y 22–82 [G, yaklaşık]. NB5Q ve NB10W'de siyah alan x 14–86, y 13–87 [G, yaklaşık].
- LED: sol üstte küçük koyu dikdörtgen pencere (6 x 3 mm), hemen altında `POWER` yazısı; x 22, y 9 [G]. Yeşil yanar [T]. `front_led` yanlışsa (NB7W-TW10B ve TW11B) LED çizilmez [B, tablo bozuk çıktı].
- Marka yazısının yeri sağ alt köşedir, x 83–94, y 91 [G]. Ön yüzde tuş yoktur [G].
- Portlar arkadadır [T]: altta güç klemensi, USB B, USB A, Ethernet; yanlarda COM1 ve COM2 (9 uçlu D-sub). Port listesi [B].

## omron-na

- Ölçü: 7W 236 x 165; 9W 290 x 190; 12W 340 x 244; 15W 420 x 291; derinlik 69 [B]. Çerçeve pano önünde 6 mm'dir [B].
- Ekran alanı `display_mm`: 152 x 91, 197 x 118, 261 x 163, 331 x 207 [B].
- Çerçeve: fırçalı metal görünümlü gümüş `#B9BCBE` veya siyah `#1E2022` [B renk seçeneği]. Dört köşe hafif kırpıktır. Sol ve sağ kenarda, yüksekliğin yaklaşık yarısında ince yatay çizgi vardır; çizginin altında yan kenarlar biraz içeri girer [G].
- Ekran yatayda ortada, düşeyde biraz yukarıdadır [G]. Tahmini üst boşluk, kalan yüksekliğin %40'ı.
- İşlev tuşları: `F1`, `F2`, `F3`, ekranın altında yan yana, ortalanmış; dokunmatik ve mavi göstergeli [B sayı ve renk, G yer]. Her biri 8 mm'lik daire veya kısa çizgi, aralık yaklaşık 25 mm [T].
- RUN LED'i: ön yüzde, yeşil normal, kırmızı hata [B]. Yer üst kenarda sağa yakın, x 92, y 5 [T].
- Marka yazısının yeri sağ alt köşedir, x 90–97, y 92 [G].
- Alt yüzdeki sıra [B, parça şekli]: SD kart, Ethernet 1 ve 2, seri port, USB A (iki adet), USB B, güç konnektörü, sıfırlama düğmesi. Önden görünmez. Konnektör grubu yaklaşık 194 mm genişliğinde aynı arka kutudadır [B].

## omron-nv

- Ölçü: NV3W 110 x 72 x 28; NV4W 146 x 74 x 30; NV3Q 110 x 98,2 x 33,8 [B]. Çerçeve kalınlığı 4 mm [B]. En ve boy eşlemesi NV3W ve NV3Q için çizim metninden çıkarıldı. NV3W'de 104 mm ölçüsü de geçer.
- Pano kesiti: 105 x 67, 139 x 67, 99,2 x 85,2 [B].
- Ekran alanı: 70 x 35, 109 x 41, 70 x 53 mm [B].
- Çerçeve: düz, açık gümüş gri; köşesi az yuvarlak. Dış kenarda ince basamak vardır [G].
- NV4W: siyah ekran penceresi geniş ve basıktır, x 9–93, y 13–83 [G]. NV3Q: pencere x 18–83, y 21–81 [G]. NV3W: x 16–84, y 18–74 [T].
- Marka yazısının yeri sağ alt köşedir, x 78–95, y 90 [G]. Ön yüzde LED veya tuş görünmez [G].
- Arka ışık renk değiştirir: NV3W-MG yeşil, turuncu, kırmızı; NV3W-MR ve NV3Q-MR beyaz, pembe, kırmızı; NV3Q-SW yalnızca beyaz [B].
- Portlar arkadadır: 8 uçlu klemens (seri ve besleme), NV3W'de 5 uçlu Mini DIN, NV4W'de Mini USB B, NV3Q'da USB B [B]. SD yuvası NV4W ve NV3Q'da vardır [B].
