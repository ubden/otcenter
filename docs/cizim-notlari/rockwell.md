# Rockwell (Allen-Bradley) çizim notları

Veri dosyası: `library/rockwell.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesi veya üretici ürün sayfası.
- **[D]** Distribütör sayfası veya belge kopyası sunan site.
- **[T]** Tahmin veya genel ürün bilgisi. Bu çalışmada kaynaktan okunmadı.
- Üretici siteleri ve kopya sitelerin çoğu doğrudan okumayı reddetti (HTTP 403). [B] ve [D] bilgileri çoğunlukla arama sonucunda verilen özet ve alıntılardan geldi; birkaç NHP sayfası doğrudan açıldı.
- MicroLogix ve Micro800 yerleşimi ve gövde rengi daha sonra üretici seçim kılavuzlarındaki ürün resimlerine bakılarak düzeltildi; ilgili bölümlerde [B] ile yazılıdır. Resimler kopyalanmadı.
- PLC-5, SLC 500, MicroLogix, Micro800, CompactLogix, Compact GuardLogix, ControlLogix 5560, 5570 ve 5590, GuardLogix 5570 ve PanelView çizimlerinde soketlerin, klemenslerin ve lambaların yeri, sırası ve adı kılavuzlardaki şekillerden okundu; ilgili bölümde yayın numarası ve sayfa yazar. Şekiller kopyalanmadı.
- Bütün renk kodları ve yanında [B] olmayan ölçü, yüzde ve kapak biçimleri **[T]** sayılır. ControlLogix 5580, GuardLogix 5580, Safety Partner ve CompactLogix 5370 L3 ön yüzü hiçbir resimle karşılaştırılmadı.
- Lambalar cihazın üzerindeki adı taşır (`data-name`). Klemenslerin, yuvarlak soketlerin ve güç fişlerinin sırası `technical/rockwell.json` dosyasındaki bağlantılarla eşleşir: `node technical/check.mjs --parts <model>`.
- Kip anahtarı, sıfırlama düğmesi, pil, enerji modülü, bellek modülü ve ayar düğmeleri çizimin parçalarıdır (`part`); teknik dosyadaki bağlantılar bu parçalara bağlıdır. Yakın görünüm bu yüzden bizim çizimimizi gösterir, üstüne ikinci bir parça koymaz. İki ayar düğmesi kılavuzlarda birlikte anlatıldığı için tek parçadır.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| Koyu gövde (1756, 5069) | `#3B3E42` |
| Orta gri gövde (1769, SLC 500) | `#55595D` |
| Açık gri gövde (MicroLogix, Micro800) | `#D3D7D8`, yüz `#E3E6E6`, yazı `#3B4348` |
| PLC-5 yüzü | `#2B2D30`, üstteki mavi kapak `#2F4E7E` |
| Güvenlik kontrolörü kırmızısı | `#C2202B` |
| Kapak ve klemens | `#2A2C2F` |
| Panel çerçevesi | `#2C2F33`; eski 2711 serisi `#4A4D50` |
| Ekran kapalı, açık | `#14181B`, `#C9D6DF` |
| Yazı | `#E6E8E9` |
| LED kapalı | `#6B7074` |
| LED yeşil, sarı, kırmızı | `#35C44A`, `#F2B600`, `#E2231A` |
| Dört karakterli gösterge | zemin `#101214`, yazı `#35C44A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## rockwell-plc-5

Kaynak: 1785-UM012D s. 1-3 – 1-7 şekilleri.

- Ölçü: 32 x 300 x 180 [T]. Kaynaklarda ölçü okunamadı. Yüksek ve dar, 1771 şasisine takılan modül.
- Gövde: siyaha yakın düz yüz; üstte mavi kapak ve sağında modülü çeken kol [B, şekil], renkler [T].
- Göstergeler sağ kenarda alt alta: `BATT`, `PROC`, `FORCE`, `COMM` [B]. Solunda anahtarlı kip seçici; yazıları anahtarın solundadır: üstte `PROG`, ortada harfleri alt alta `REM`, altta `RUN`, her birinden anahtara kısa bir çizgi gider [B, 1785-UM012D s. 1-3 – 1-7].
- E tiplerinde ayrıca `STAT` ve `XMIT` lambaları vardır; adları lambaların altındadır. Sol üstte dış alıcı-vericinin sigortası durur, üzerinde yazı yoktur [B].
- 5/20 ve 5/20E: bellek modülü sağ üstte, pil bölmesi sağ altta; kanal 0 (25 uçlu D-sub) kanal 1 bloğunun üstündedir ve adı soketin üstünde yazar [B].
- Dikey D-sub soketlerin yönü [B, s. 1-3 – 1-7]: kanal 0’ın uzun sırası 5/20 tipinde sağda, öteki tiplerde soldadır. Ethernet tiplerindeki 15 uçlu kanal 2’nin uzun sırası sağdadır.
- 5/40E, 5/80 ve 5/80E: bellek modülü sağ altta, pil bölmesi en altta soldadır [B].
- Kanal 1: 1A ve 1B üç uçlu yeşil klemens, `A` ve `B` lambası, bir tane 8 uçlu yuvarlak soket. Soket yalnızca 1A ile paraleldir; 5/80’de ikincisi 2A ile paraleldir [B].
- E tiplerinde kanal 2, 15 uçlu AUI soketidir [B].
- Yazı: altta `PLC-5/40E` gibi ad [B], harf boyu [T].

## rockwell-slc-500

Kaynak: 1747-UM011F s. 84–92 ve 224 şekilleri.

- Ölçü: 1747-L551 35 x 145 x 142 [D]. Diğer iki tip aynı alındı [T].
- Gövde: koyu gri dikdörtgen, üstte ad bandı ve gösterge alanı, altta kapağı açık çizilen port alanı. Tonlar [T].
- 5/01 göstergeleri `PC RUN`, `CPU FAULT`, `FORCED I/O`, `BATTERY LOW` [B, s. 84]; 5/02: `RUN`, `CPU FAULT`, `FORCED I/O`, `BATTERY LOW` ve sağ üstte `COMM` [B, s. 86]. Solda pil, sağ altta DH-485 soketi; kip anahtarı yoktur [B].
- 5/03, 5/04 ve 5/05 göstergeleri iki sütun: solda `RUN`, `FLT`, `BATT`; sağda `FORCE`, `DH485` / `DH+` / `ENET`, `RS232` [B]. Altında anahtar: soldan sağa `RUN`, `REM`, `PROG` [B].
- Kanal 1: 5/03 8 uçlu DH-485 soketi [B, s. 89]; 5/04 3 uçlu DH+ klemensi ve altında 8 uçlu yuvarlak DH+ soketi [B, s. 92, 224]; 5/05 RJ45 [B].
- Kanal 0: D-sub 9 erkek, dikey, altta [B].
- 5/03–5/05 tiplerinde pil modülün kartındadır; sol yandan görünür [B, s. 89].

## rockwell-micrologix

Kaynak: MicroLogix Selection Guide 1761-SG001, 05/2009 baskısı ve daha yeni bir baskısı. `series` gövdeyi seçer, `points` toplam giriş ve çıkış sayısıdır, `analog` analog giriş ve çıkış sayısını verir.

- Ölçü [B]: 1000 80 mm yüksek; 10 ve 16 nokta 120, yalnızca L16AWA 133, 20 nokta analog ve 32 nokta 200 mm geniş; derinlik AC beslemede 73, DC beslemede 40. 1100 110 x 90 x 87. 1200 24 nokta 110, 40 nokta 160 x 90 x 87. 1400 180 x 90 x 87. 1500 168 x 138 x 87.
- Bütün seriler açık gridir [B, resim]. Yüzdeler ve tonlar [T].
- **1000** [B, resim]: solda port kapağı ve yuvarlak `COMM` soketi, sağında giriş sırası, `POWER`, `RUN`, `FAULT`, `FORCE` ve çıkış sırası; iki eğik çizgi, sağda ad. Klemens girişleri üst ve alt banttadır.
- **1100** [B, 1763-UM001B s. 11]: solda etiket ve lambalar, altında bellek modülünün kapağı; ortada ekran, altında `ESC`, dört yönlü tuş ve `OK`; sağda pil ve pil soketi. RJ45 (kanal 1) ve yuvarlak kanal 0 soketi **sol yandadır**, ön yüzde soket yoktur. Giriş ve çıkış durumu ekranda gösterilir [B].
- **1200** [B, resim]: üstte ve altta saydam klemens kapağı, ortada numaralı LED sıraları, sağ üstte durum LED'leri, sağda modül kapağı. Altı durum lambası: `POWER`, `RUN`, `FAULT`, `FORCE`, `COMM 0`, `DCOMM` [B, 1762-UM001E]. Solda bellek kapağı, altında kanal 0, iki ayar düğmesi ve haberleşme düğmesi [B, s. 1-1]. Sonunda R olan tipin ikinci portu (`PROG/HMI`) sol yandadır [B, s. 1-1].
- **1400** [B, 1766-IN001B s. 9]: solda dik D-sub 9 (kanal 2), bellek modülü, lamba etiketi, ekran, dört yönlü tuş, `ESC` ve `OK`, sağda pil; sol altta yuvarlak kanal 0. RJ45 (kanal 1) alt kenardadır, önden yalnızca yeri görünür. L32BWA ve L32BWAA tiplerinde sol üstte ayrı bir blokta 24 V DC çıkışı vardır (`+24V DC`, `COM`) [B, s. 9, 20].
- **1500** [B, 1764-UM001B s. 1-1, C-1]: solda dar kapağın arkasında kip anahtarı ve iki ayar düğmesi; ortada işlemcinin yeri, içinde pil, bellek modülü ve ekran modülünün yeri; sağda alt alta `POWER`, `RUN`, `FAULT`, `FORCE`, `BAT.LO`, `COMM 0`, `DCOMM` lambaları, yanında giriş ve çıkış lambaları; sağ altta yuvarlak kanal 0. Kapaklar açık çizilir. Tonlar [T].
- Giriş ve çıkış sayıları bütün tipler için kılavuzdan okundu [B]. Klemens adlarının sırası, kurulum kılavuzlarındaki klemens çizimlerinden tek tek okundu: 1761-IN001, 1763-IN001C, 1762-IN006D, 1766-IN001E, 1764-5.1 [B].

## rockwell-micro800

Kaynak: Micro800 Selection Guide 2080-SG001J, 09/2025 ve Micro820 User Manual 2080-UM005G.

- Ölçü: Micro810 75 x 91 x 59 [B, kopya]. Micro820 LC20 104 x 90 x 75 [B], L20E aynı ölçü [D]. Micro830 16 nokta 100 x 90 x 80, 48 nokta 230 x 90 x 80 [B]; 10 nokta 100 ve 24 nokta 150 mm [B]. Micro850 ve Micro870 24 nokta 158 x 90 x 80, Micro850 48 nokta 238 x 90 x 80; L50E ve L70E aynıdır [B, 2080-UM002P s. 39-40]. Eski belge kopyaları 145 mm, bazı distribütör sayfaları 230 mm yazar; kılavuz değeri kullanıldı.
- Klemens sırası: Micro820 için 2080-UM005G, Micro830, 850 ve 870 için 2080-UM002P klemens çizimlerinden [B]. Micro810: üstte 12, altta dört ikili grupta 8 klemens; adları tipe göre 2080-IN006A s. 10 ve 2080-IN013A s. 5 çizimlerinden [B]. Tipi belli olmayan Micro810’da üst sıra 1–12 numaralıdır. L20E klemensleri Micro820 kılavuzunda ortak anlatılır [B, 2080-UM005G s. 36–40].
- Gövde açık gridir [B, resim]. Sökülebilir klemensler yeşildir [B, resim]; sabit klemenslerin gri tonu [T].
- Micro810 [B, resim]: ortada çerçeveli ekran modülü, sağında `ESC`, dört yön tuşu ve `OK`; sol üstte `PWR` lambası. Sağ altta, çıkış klemenslerinin üstünde USB bağdaştırıcısının kapaklı yuvası vardır [B, 2080-IN006A s. 7].
- Micro850 ve Micro870 [B, resim]: solda port sütunu, yukarıdan aşağı RJ45, yuvarlak seri port, USB B, kip anahtarı. Yanında LED alanı: giriş numaraları, `MS`, `NS`, `POWER`, `RUN`, `FAULT`, `FORCE`, `COMM`, çıkış numaraları. Sağında eklenti yuvaları: 24 noktada 3, 48 noktada 5 [B].
- Micro830 aynı düzende çizilir, RJ45 yoktur [T].
- Micro820 [B, 2080-UM005G s. 10, 109]: seri port 6 uçlu klemens, solda altında giriş numaraları, `RUN`, `FAULT`, `FORCE`, `COMM`, `ENET`, `SD` lambaları ve çıkış numaraları; RJ45 sol altta; iki eklenti yuvası. `POWER` lambası yoktur. microSD yuvası ön yüzde değil **sağ yandadır**, ortanın biraz altında ve ön kenara yakın. Kılavuz şekli eğik olduğu için ölçüler [T]. L20E tipinde USB-C vardır [B]; yeri [T].

## rockwell-compactlogix-5370

Kaynak: 1769-IN029A s. 6, 10 (L1), 1769-IN090B s. 13, 14 (L2), 1769-UM022C s. 24, 31, 32, 53, 197 (L3).

- Ölçüler: L16ER 100 x 144 x 105 [D, kılavuz şekliyle uyumlu]. L24ER-QB1B 115 x 118 x 105 ve QBFC1B 140 x 118 x 105 [D]. L3 55 x 132 x 105; 55 mm genişlik [B], yükseklik ve derinlik [D].
- L1’in 144 mm yüksekliğine üstteki ve alttaki ray mandalları dahildir [B, şekil]; gövde bu yüzden daha kısa çizilir ve gölgesini kendisi verir.
- Lambalar iki sütun: `RUN`, `FORCE`, `I/O`, `OK` ve `NS`, `LINK 1`, `LINK 2`, `SD` [B].
- İki RJ45 de **alttadır**: `1 (Front)` ve `2 (Rear)` [B]. Ön yüzde yalnızca sol alttaki yazı görünür. L1 şeklinde sol kenarda arka arkaya dururlar [B, 1769-IN029A s. 10]; L2 ve L3 için aynısı alındı [T].
- Solda açık çizilen kapak: SD kart, kip anahtarı ve `RESET` [B]. Kip anahtarının kapak içindeki yeri [T].
- `l1`: sol altta 5 uçlu güç fişi, yukarıdan aşağı `VDC+`, `VDC-`, `NC`, `FP+`, `FP-`; yanında tek blokta 4 sütun x 10 sıra yaylı klemens, solda iki sütun giriş, sağda iki sütun çıkış; üstte 16 giriş ve 16 çıkış lambası [B].
- `l2`: altta vidalı `+24VDC`, `COM`, `FG`; sağda 2 x 20 klemens: üst yarısı `DC IN`, alt yarısı `DC OUT` [B]. `l2-analog` bir şerit daha ekler: üstte `HSC`, altta `ANALOG`, ayrıca sayıcı ve `FUSE` / `OK` lambaları [B].
- `l3`: ön yüzün şekli okunamadı. Parçalar (SD kapağı, USB, anahtar, lambalar) ve portların altta olması [B]; yerleri L2’ye göre çizildi [T].

## rockwell-compactlogix-5380

Kaynak: 5069-IN013I s. 5, 9.

- Ölçü: 98,1 x 143,97 x 136,81 [B, kopya]; bütün aile için ortak satır. Yüksekliğe ray mandalları dahildir [B, şekil]; gövde daha kısa çizilir.
- Solda siyah gösterge alanı: dört karakterli gösterge, altında `RUN`, `OK`, `NET A1`, `NET A2` ve `FORCE`, `SD`, `LINK A1`, `LINK A2` [B]. Sağ sütunun üstünde `MOD POWER` ve `SA POWER` [B]. Alandaki ürün adı yazısının yeri [T].
- Altında açık çizilen kapak: SD yuvası, onun altında kip anahtarı (`RUN`, `REM`, `PROG`) ve sıfırlama düğmesi [B, s. 5].
- Kapağın altında USB [B]. `A1` ve `A2` **alttadır** [B]; ön yüzde yalnızca yazı vardır. Alt yüzün şekli bulunamadı, yakın görünümdeki yerleri yaklaşıktır.
- Sağda iki sökülebilir güç fişi: `MOD POWER` 4 uçlu `+ + - -`, `SA POWER` 6 uçlu `+ + - -` ve iki toprak [B, s. 9].
- Renkler: ControlLogix 5580 belgesindeki anlamlar kullanılır: RUN yeşil, FORCE sarı, SD yeşil veya kırmızı, OK yeşil veya kırmızı [B, başka aile]; NET yeşil veya kırmızı, LINK yeşil [T].

## rockwell-compactlogix-5480

Kaynak: 5069-IN019D s. 5, 14.

- Ölçü: 130,21 x 166,2 x 126,54 [D, L4100ERMW]. Teknik belge kopyasında 153,5 x 143,71 x 136,81 de geçer, hangi modele ait olduğu belirsizdir. Onaysız. Şekildeki oran 166,2 mm yüksekliğe mandalların dahil olduğunu gösterir.
- Sol sütun [B, s. 5]: kapak arkasında kip anahtarı, SD yuvası ve sıfırlama düğmesi; altında USB-B, sonra yukarıdan aşağı `B1`, `A1`, `A2`.
- Ortada iki fan ızgarası arasında siyah alan: dört karakterli gösterge, `OK`, `RUN`, `FORCE`, `FAN 1`, `SD`, `FAN 2`; altında her port için `NET` ve `LINK`, `X1` için hız ve bağlantı lambası [B].
- Sağ sütunda `MOD POWER` ve `SA POWER` lambaları; altında üç fiş: UPS (`R`, `B`, `F`, `I`), `MP` (4 uç) ve `SA` (6 uç) [B, s. 5, 14].
- Alt yüz: Windows tarafının RJ45’i `X1`, iki USB 3.0 ve DisplayPort, bu sırayla önden arkaya sol kenarda tek sütun [B, s. 5]. Veri dosyasında `displayport` türü olmadığı için DisplayPort `library/rockwell.json` içinde yalnızca notta durur.

## rockwell-controllogix

- Ölçü: 34,55 mm genişlik ve 145,2 mm yükseklik 1756-L83EPXT için [D]. Diğer tiplere uygulanması ve 140 mm derinlik [T].
- Ortak [B, şekil]: dar ve yüksek modül, üstte ve altta kilit tırnağı, en üstte ad bandı. Tonlar [T]. Bandın yazısı `text`, 5590 tipinde sipariş kodudur.
- **5560** (L63) [B, 1756-UM001O s. 41, B serisi]: yazı göstergesi yoktur; `RUN`, `I/O`, `FORCE`, `RS232`, `BAT`, `OK` iki sütun. Aynı alanın altında `RUN`, `REM`, `PROG` yazıları çizgilerle anahtara iner. Açık çizilen kapağın arkasında sol üstte RS-232, sağ üstte CompactFlash kartı ve mandalı, sol altta pil, sağında pilin fişi. A serisinde kart alttan takılır [B, s. 36], bu seri çizilmedi.
- **5570** (L7x) [B, 1756-UM001O s. 21; 1756-UM020H s. 30]: dört karakterli gösterge, altında tek sırada `RUN`, `FORCE`, `SD`, `OK`. Altında solda anahtar, sağda SD kart; ortada kaburgalı enerji modülü (`ESM`), sol altta siyah tutamağı, sağ altta USB-B. Lambalarda `I/O` yoktur.
- **5580** (L8x): altı gösterge, yazı göstergesinin altında [B]: `NET`, `LINK`, `RUN`, `FORCE`, `SD`, `OK`. USB ve 1 Gb Ethernet [B]. Ön yüzünü gösteren okunabilir bir sayfa bulunamadı; bütün yerler [T], teknik verideki bağlantılar bu yüzden yaklaşık işaretlidir.
- **5590** (L902TS) [B, 1756-SG900B s. 4]: açık gri ad bandı, dört karakterli gösterge, iki sırada `NET 2`, `LINK 2`, `RUN`, `MOD` ve `NET 1`, `LINK 1`, `FORCE`, `SD`; ortada belden daralan siyah kapak ve `LIFT TO OPEN` yazısı; altında yan çevrilmiş iki RJ45, 2 numara üstte. Kart **microSD**’dir [B, 1756-TD001W s. 5], USB C tipidir [B]. Kip anahtarı, sıfırlama, kart ve USB kapağın arkasındadır; oradaki yerleri [T].
- Renkler [B, 5580]: RUN sürekli yeşil; FORCE sürekli veya yanıp sönen sarı; SD yanıp sönen yeşil veya sürekli kırmızı; OK kırmızı ve yeşil. NET yeşil veya kırmızı, LINK yeşil [T].

## rockwell-guardlogix

- 5570: L7x ile aynı ön yüz [B, 1756-UM020H s. 30], yalnızca ad bandı kırmızı [T].
- 5580: L8x çizimiyle aynı düzen [T]; göstergeler 1756-UM543 içinde iki aile için ortak anlatılır [B]. Üst bant ve kapak kenarı kırmızı `#C2202B` [T].
- Safety Partner [T]: kırmızı bantlı modül, dört karakterli gösterge ve tek `OK` LED'i; port ve anahtar yoktur.

## rockwell-compact-guardlogix

- `layout: 1769`: 5370 L3 yüzü, ama 89 mm genişlik [B]. Ek genişlik sağda `SAFETY CPU` başlıklı kırmızı bölümdür; lambaları `SFTY RUN`, `SFTY TASK`, `SFTY LOCK`, `SFTY OK` [B, 1769-UM022C s. 197], yerleri [T]. İki RJ45 de alttadır [B, s. 32].
- `layout: 5069`: 5380 çizimiyle aynı [B, 5069-IN014F s. 5]; başlık bantları kırmızı [T]. Ölçü standart tipten alındı [T].

## rockwell-panelview-standard

- Ölçüler: 550 tuşlu 266 x 167 x 106, 550 dokunmatik 185 x 152 x 82; yeni belgede dokunmatik derinlik 96 [B]. 300 Micro yaklaşık 132 x 112 [D, çelişkili]. 1000 dokunmatik 370 x 282 x 112, 1000 tuşlu 423 x 282 x 112, 1400 tuşlu 483 x 355 x 394 [B, 2711-UM014G s. 244, 246].
- Yerler 2711-UM014G s. 26, 29, 40 ve 44 şekillerinden, ön yüzün oranı olarak okundu [B]; tonlar [T].
- Sol ve sağ kenarda boydan boya bir kaburga; üstte bir çizgi, çizginin altında sağda `PanelView 550` gibi ad [B].
- 550 ekranı: 120 x 60 mm görünür alan, 256 x 128 piksel [D]. Tek renk; açık zemin `#B9C4B0`, koyu yazı [T].
- `keys: full` [B]: ekran solda; altında iki sıra `F1` ve sonrası (550’de 5, 1000 ve 1400’de 8 sütun); sağda `7 8 9`, `4 5 6`, `1 2 3`, `. 0 −`, sonra silme tuşu ve iki tuş genişliğinde giriş tuşu; en altta ortası boş dört yön tuşu. 1400’de `F17`–`F21` rakamların solunda bir sütundur. `ESC` tuşu yoktur.
- `keys: function-row` [B, s. 26] (300 Micro): ekranın solunda sol ve sağ, sağında yukarı ve aşağı tuşu; altında `F1`–`F4` ve giriş tuşu. Rakam tuşu yoktur.
- `keys: none` [B, s. 29, 40]: ekran ortada.
- 1400 tüplü ekranlı olduğu için çok derindir.
- `COMM` ve `FAULT` lambaları arkadadır [B, 2711-UM014G s. 28, 33, 43]; ön yüzde lamba çizilmez.
- 300 Micro her zaman bir yuvarlak 8 uçlu RS-232 portu taşır; port sağ yandadır, altında güç klemensi vardır [B, s. 26, 218]. Derinliği okunamadı.
- Portlar arkadadır ve sipariş koduna göre değişir; ön çizimde gösterilmez [T].

## rockwell-panelview-800

- Ölçüler: 4 inç 138 x 116 [B], derinlik 43 [D]; 7 inç 197 x 144 x 54 ve 10 inç 287 x 225 x 55 [D].
- Üstte sol tarafında ad yazan bir şerit, altta dar bir şerit [B, 2711R-UM001H s. 11–13]. Renk [T]: koyu gri, parlak olmayan. Ekran ortada. Etkin alan yaklaşık: 4 inç 95 x 54, 7 inç 152 x 91, 10 inç 211 x 158 mm.
- Çözünürlük: 480 x 272, 800 x 480, 800 x 600 [D].
- `POWER` lambası ekranın altında, **solda**dır [B, 2711R-UM001H s. 11–13]. Çalışırken yeşil, ekran koruyucuda kırmızıdır [B].
- 4 inç tipte ekranın altında `F1`–`F4` tuşları vardır [B, s. 11].
- Ethernet, RS-232, RS-422/485 klemensi, USB ve microSD yanlarda, altta ve arkadadır [B, s. 11–13]. USB aygıt portu kullanıcı için değildir [B].

## rockwell-panelview-plus-6

- Ölçüler: 700 dokunmatik 246 x 179 x 55 [B, ürün sayfası]; 700 tuşlu 290 x 193 x 55, 1000 dokunmatik 329 x 248 x 55 [B, 2711P-UM006A s. 156]. 399 x 248 tuşlu 1000 tipinindir.
- Üstte sağında `PanelView Plus 1000` gibi ad yazan şerit, altında düz yüz; ekranın çevresinde yanları hafif kavisli çerçeve [B, s. 16]. Tonlar [T]. Etkin alan 700 için 132 x 99, 1000 için 211 x 158 mm.
- `COMM` ve `FAULT` lambaları arkadadır [B, s. 15, 141]; ön yüzde lamba yoktur.
- `keys: full` [B, s. 16, şekil 1000 tipinindir]: ekranın solunda ve sağında `K` tuşları (700’de `K1`–`K12`), altında iki sıra `F1`–`F10`; sağda rakamlar, silme, giriş, iki sekme, `SHIFT`, `ESC`, `CTRL`, `ALT` ve yuvarlak yön tuşu.
- Portlar arkada ve altta; ön çizimde gösterilmez.

## rockwell-panelview-plus-7

- Performance ölçüleri [D]: 7 inç 212 x 170, 10 inç 297 x 252, 15 inç 381 x 318, 19 inç 485 x 411; derinlik 69,6. 12 inç geniş: 340 x 240 paslanmaz tip için; standart tip 246 mm yüksek olabilir.
- Çözünürlük: 7 inç 640 x 480, 10 inç 800 x 600 [B]. 19 inç SXGA [B], 1280 x 1024 olarak yazıldı. 12 inç WXGA [B], piksel yazılmadı.
- Çerçeve: dışta dar bir çerçeve, içinde düz yüz, ortada ekran [B, 2711P-UM008I s. 14]. Şekilde üreticinin adının durduğu sol üst köşeye biz ürünün adını yazarız [T]. Renkler [T]: siyaha yakın `#1F2225`, gümüş ince kenar `#9EA3A6`.
- Ön yüzde lamba yoktur; `STS` ve `ERR` arkadadır [B, 2711P-UM007C s. 12, 2711P-UM008I s. 14].
- `edition: standard`: ad sağ alttadır, ekranın çevresinde yanları kavisli çerçeve vardır [B, 2711P-UM007C s. 12]; şekil 4 inçten büyük bir tipi gösterir.

## rockwell-panelview-5000

- 5310: 6 inç 186 x 153, 12 inç geniş 340 x 246, derinlik 69,5 [B]. 7 inç geniş için yalnızca 237 genişlik, 10 inç için 252 yükseklik ve 69,5 derinlik okundu [B].
- 5510: 15 inç 381 x 318 [B]; 7 inç 212 x 170 ve 19 inç 485 x 411 [D].
- Görünür alan: 7 inç geniş 152 x 91, 10 inç 211 x 158 mm [B].
- Çözünürlük: 5510 7 inç 640 x 480, 15 inç 1024 x 768, 19 inç 1280 x 1024 [B]. 5310 tiplerinde okunmadı.
- Çerçeve Plus 7 ile aynı dildedir. 5310’da ad ekranın sağ altında yazar, düğme yoktur [B, 2713P-UM001D s. 12]. 5510’da ekranın altında ortada gezinme düğmesi vardır [B, 2715P-UM001C s. 12]. Durum lambaları iki seride de arkadadır [B, 2713P-UM001D s. 12, 2715P-UM001C s. 12].

## Eksikler

- FactoryTalk View SE bir bilgisayar yazılımıdır; ön yüzü olmadığı için kütüphaneye alınmadı.
- SLC 500 sabit tipleri, 1768 CompactLogix, 5510 geniş ekran ve tuşlu tipler bu turda yazılmadı.
