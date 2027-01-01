# Omron çizim notları

Veri dosyası: `library/omron.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesinin metninde okundu (kılavuz, veri sayfası veya katalog; bazıları distribütör kopyası).
- **[A]** Arama sonucundaki alıntıda görüldü, belge açılamadı.
- **[G]** Üretici kataloğundaki küçük resimde görüldü. Resimlerin renkleri bozuk okundu; bu yüzden biçim ve yer güvenilir, renk kodu tahmindir.
- **[T]** Tahmin veya genel ürün bilgisi. Çizimden önce gerçek ürün görseliyle karşılaştırın.

Bütün renk kodları ve yanında işaret olmayan bütün yüzdeler **[T]** sayılır. Katalogda resmi görülen aileler: CPM1A, CPM2A, NB, NA, NS, NV. CPM1A, CPM2A, CP1E, CP1L, CP1H, CP2E, CJ2, CS1, NJ, NX1P2, NX102, NX502, NX701 ve NY512 çizimlerinde yerler kılavuzdaki parça resminden ölçüldü; belge ve sayfa ilgili bölümde yazar. Kalan ailelerde kılavuzun parça listesi kullanıldı.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir, yanında mm yazıyorsa mm: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez; marka yazısının yeri boş bırakılır veya düz metinle model adı yazılır.

Çizilen anahtar, ayar potu, düğme, pil ve soketler `part()` ile işaretlidir; `technical/omron.json` onlara bu işaretle bağlanır. İşaretsiz kalırsa sayfa aynı parçayı bir kez daha, çizimin üstüne koyar. CJ2'de pil ve DIP anahtarı kapalı kapağın arkasındadır; kapaktaki `BATTERY` ve `SW SETTING` yazılarına bağlanır.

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

- Ölçü: 66, 86, 130 ve 150 genişlik (10, 20, 30, 40 nokta), yükseklik 90, AC beslemeli tiplerde derinlik 85; DC beslemede 50 [B, W317 s. 141, 142]. Eski 70 mm değeri yanlıştı.
- Gövde: açık gri dikdörtgen. Klemens kapağı yoktur: üstte ve altta iki sıra vida, aralarında siyah bölmeler görünür [B, W317 s. 28]. Alt blok sağa kayıktır; solunda çevre birimi portunun altındaki düz alan kalır.
- Vidaların her biri bir uçtur. Üst blok girişler ve besleme, alt blok çıkışlar ve 24 V çıkışıdır. Uç adları `technical/omron.json` içindeki sırayla aynıdır [B].
- Uç adları klemensin iç kenarında iki satırda yazılıdır, arada ince çizgi vardır [B]. İşlevsel toprak yay altında, koruma toprağı daire içinde bir toprak işaretidir.
- Sol panel (mm): x 2–21, y 24–64. Üstünde 0 ve 1 numaralı iki ayar potu, altında çevre birimi portunun kapağı [B].
- Durum LED'leri giriş ve çıkış satırlarının arasında iki satır iki sütun: `PWR`, `ERR/ALM` üstte ve `RUN`, `COMM` altta olacak biçimde [G]. PWR ve RUN yeşil, ERR/ALM kırmızı, COMM sarı [T].
- Giriş LED'leri `IN`, çıkış LED'leri `OUT` kutusunun sağındadır; 12 ve 8'li satırlar [B]. Numaralar iki hanelidir ve LED'in **altındadır**, solunda kanal adı durur: `0CH`, `1CH`, `10CH`, `11CH` [B]. LED aralığı 10 noktada 5,2, diğerlerinde 4,3 mm. Yanınca sarı [T].
- Yazı: `SYSMAC` ve `CPM1A`; 10 ve 20 noktada orta alanda, 30 ve 40 noktada sağda [B].
- Genişleme konnektörü: sağ kenarda kapak, altında `EXP`; 10 ve 20 noktalı tiplerde yoktur [B].
- Vida kulakları gövdeden 10 mm taşar. Resmin kenar payı 3 mm olduğu için yalnızca başlangıçları görünür. Altta ray mandallarının uçları çıkar: 10 ve 20 noktada bir, 30 ve 40 noktada iki [B].

## omron-cpm2a

- Ölçü: 20 ve 30 nokta 130, 40 nokta 150, 60 nokta 195 genişlik; yükseklik 90; AC beslemeli tiplerde derinlik 90, DC beslemede 55 [B, W352 s. 159, 160].
- Yerler W352 s. 37'deki resimlerden ölçüldü [B]. Gövde açık ile orta gri arası; üstte ve altta iki sıra vidalı siyah klemens, her vida bir uçtur. 20 noktalı tip 30 noktalının klemensini taşır, artan vidalar boştur. Bloğu tutan koyu vidalar bloğun içindedir ve sayılmaz.
- Alt klemens sağa kayıktır, solunda pil kapağı vardır (mm: x 3–29, y 72–88) [B].
- Sol panel: 0 ve 1 numaralı ayar potları, altında çevre birimi portunun kapağı ve `PERIPHERAL` [B].
- LED alanı yukarıdan aşağıya `IN` satırları, durum satırı, `OUT` satırları. Durum satırı tek sıradır: `PWR`, `RUN`, `COMM`, `ERR/ALM` [B]. Renkler CPM1A gibi [T]. Numaralar ve kanal adları CPM1A'daki gibi LED'in altındadır; satır aralığı 4,6 mm [B].
- RS-232C portu: 9 uçlu dişi D-sub, **dik** durur, 1 numaralı uç sol üsttedir. Haberleşme anahtarı (`ON` üstte, `OFF` altta) portun **hemen solundadır**; ikisi aynı çerçevenin içindedir [B, W352 s. 37, 39]. Çerçevenin sol kenarı 130 mm gövdede x 88, 150'de 86,6, 195'te 84 mm.
- 60 noktalı tipte port gövdenin yaklaşık ortasındadır ve `SYSMAC CPM2A` yazısı portun sağındadır; diğerlerinde yazı LED satırlarının arasındadır [B].
- Genişleme: sağ kenarda dikey kapak, altında `EXP` [B].

## omron-cp1e

Üç ayrı önyüz vardır [B, W461 s. 18]: E, N ve adında S olanlar. Boyların yerleri veri sayfasındaki ölçü resimlerinden okundu [B, P061 s. 38, 39].

- Ölçü: normal tip 66, 86, 130, 150, 195 x 90 x 85; E(S), N(S) tipleri aynı genişlikte 79 derinlik [B].
- Gövde: siyaha yakın mat gövde. Renkler [T].
- **E ve N tipleri, ortak** [B]: üstte ve altta iki sıra vidalı klemens, her vida bir uçtur, adım 7,64 mm; alt sıra yarım adım kayıktır. Klemens gövdeyi kaplamaz: üst blok x 12'den (30 noktadan başlayarak 25'ten), alt blok x 23'ten (43'ten) başlar. Uç adları klemensin iç kenarındaki koyu şeritte iki satırdır; girişin ve çıkışın LED'i **numaranın kendisidir** [B, W461 s. 18, 19].
- Sol kenar: 30, 40 ve 60 noktada üstte kapak (N tipinde pil), altında USB kapağı. 10, 14 ve 20 noktada USB kapağı üstte, düz kapak sol **alttadır** [B, P061 s. 38]; N14 ve N20'de pil bu kapağın altındadır [B, P061 s. 31]. USB kapağı açık çizilir: üstünde USB-B, altında **alt alta** iki ayar potu, `0` ve `1` [B].
- Altı LED klemensin yanındaki dikey şerittedir, adları LED'in **altındadır** [B].
- **E tipleri**: opsiyon yuvası yerinde kör kapaklar: 14 ve 20 noktada bir, 30 ve üstünde iki, 10 noktada yok [B].
- **N tipleri**: ilk kapağın yerinde yükseltilmiş panel, üstünde `COMM` LED'i ve **yatay** RS-232C D-sub (sol kenarı x 37,6; 14 ve 20 noktada 45,2). 30, 40 ve 60 noktada sağında bir opsiyon yuvası, sağ kenarı x 113,8 [B]. 14 ve 20 noktada yuva yoktur [B].
- Vida kulağı 10, 14 ve 20 noktada ikidir (sol üst, sağ alt), diğerlerinde dört [B].
- **E(S) tipleri**: 30 noktadan başlayarak N(S) gibi, ama pil kapağı ve RS-232C yoktur [B, W461 s. 18].
- **E14S ve E20S** [B, W461 s. 16; PDF'de 18. sayfa]: vidalar saydam kapakların altındadır, üst kapak x 12'den, alt kapak x 24'ten başlar. Ortada sağ köşeleri yuvarlak, yükseltilmiş alan (x 0–76, y 25–64) ve içinde tek LED paneli: solda durum LED'leri, adları **solunda**; sağda `00CH` ve `100CH` satırları, numaralar altta bir kez. Ayar potu yoktur. Sol alttaki kapak açık çizilir ve USB burada gösterilir: resimde kapak vardır ama adı yazmaz [T].
- **N(S) ve N(S1) tipleri**: sol sütunda yukarıdan aşağıya `BATTERY` kapağı, USB, **dik** duran RS-232C D-sub. Bütün LED'ler ortadaki tek panelde: solda durum LED'leri, sağda giriş satırları ve hemen altında çıkış satırları, numaralar en altta bir kez [B]. Durum LED'leri ile satırların aralığı aynıdır (3 mm). Saydam kapağın altındaki vidalar uç adlarının hizasındadır; 40 noktalı tipte çıkışın alt sırası yarım adım **sağa**, 30 ve 60 noktada sola kayar [B].
- **S1**: D-sub'ın sağında sonlandırma direnci anahtarı (`ON` üstte) ve **3 uçlu** RS-485 klemensi: `A-`, `B+`, `FG` [B, P150 s. 11, P145 s. 27, W461 s. 18]. S tipinde klemens yoktur; S tipinin ayrı resmi görülmedi, S1'e göre çizildi [T].
- Durum LED'leri `leds` parametresindedir. POWER ve RUN yeşil, ERR/ALM kırmızı, diğerleri sarı.

## omron-cp1l

- Ölçü: 66 (L10), 86 (L14, L20), 130 (M30, EL20, EM30), 150 (M40, EM40), 195 (M60) x 90 x 85 [B, katalog çizimi]. Kulaklarla toplam yükseklik 110, vida ekseni aralığı 100 [B]. Vida deliği 4,5 mm [B].
- **L ve M tipleri, ortak**: yerler W461 s. 14, 18 ve CP1L veri sayfası s. 17, 18'deki resimlerden ölçüldü [B]. Klemensler CP1E'deki gibidir: her vida bir uçtur, adlar iç kenarda iki satırdır, numaralar iki hanelidir ve LED'in **kendisidir**. Klemens gövdeyi kaplamaz; üst blok dar tipte x 12'den, geniş tipte x 25'ten başlar.
- LED'ler klemensin yanındaki dikey şerittedir, adları LED'in **altındadır** [B].
- Sol kenarda USB bölmesi (y 28–61), kapağı açık çizilir: üstte USB-B, altında solda ayar potu ve beyaz analog ayar soketi, sağda **dik** DIP anahtarı [B]. Resimde numaralar 2 ile 6 arasında okunur; 1 numara buna göre eklendi [T].
- **L tipleri**: hafıza kaseti yuvası sol üstte, USB'nin üstündedir; pil sol altta kapağın altındadır [B].
- **M tipleri**: pil sol üstte kapağın altındadır; hafıza kaseti yuvası LED şeridinin altındadır (x 24–42, y 64–73) [B].
- `option_slots`: 36 x 36 mm kapak, x 37,5'ten; ikincisi x 77,5'ten. İki yuva varsa tabanın iki ucunda `1` ve `2` yazar [B].
- Genişleme: L10 dışındaki bütün tiplerde sağ kenarda `EXP` yazılı dar kapak [B].
- Vida kulağı L tiplerinde ikidir (sol üst, sağ alt), M tiplerinde dört [B]. Kapakların üstündeki yazıların tam yeri [T].
- **EL ve EM tipleri** [B, CP1L veri sayfası s. 17]: USB yoktur. Sol üstte pil, analog ayar soketi ve DIP anahtarı açıkta; altında `CP1L` yazısı ve hafıza kaseti kapağı. LED'ler koyu dikey şeritte, adları LED'in altında: `POWER`, `RUN`, `ERR/ALM`, `INH`, `LNK/ACT`, `BKUP`; `PRPHL` yoktur.
- EL ve EM'de Ethernet soketi önde değildir: sol alt kenardaki oyuktan **aşağı** açılır, üstünde MAC adresi etiketi vardır [B]. Soketin gövde derinliğindeki yeri belgede ölçülü değildir [T].
- EL ve EM'de alt klemensin solunda 3 uçlu `ANALOG INPUT` klemensi: `V1+`, `V2+`, `COM` [B]. Alt klemens bu yüzden x 44 mm'den başlar. EL20'nin klemensleri kısadır, sağı boştur [B]. Gövde M tipiyle aynı yapıdadır: adlar klemensin yanındaki şeritte basılıdır, sayılar aynı zamanda ışıktır; vida aralığı 7,6 mm [B, veri sayfası s. 17].

## omron-cp1h

- Ölçü: 150 x 90 x 85, üç tipte de aynı [B, CP1H veri sayfası s. 27]. Kulaklarla toplam yükseklik 110.
- Yerler CP1H veri sayfası s. 15'teki resimden ölçüldü [B]. Klemensler, sol üstteki pil kapağı ve USB bölmesi CP1L-M40 ile aynıdır.
- Durum LED'leri klemensin altındaki küçük panelde iki sütundur: solda `POWER`, `ERR/ALM`, `BKUP` [B]; sağda `RUN`, `INH`, `PRPHL` [T: resimde sağdaki adlar yoktur].
- Panelin altında iki haneli yedi parçalı gösterge (x 24–48, y 36–53), onun altında hafıza kaseti yuvası (x 24–42, y 54–61) [B].
- İki opsiyon yuvası x 52'den ve x 92'den başlar; tabanda numara yoktur [B]. Sağda geniş `EXP` kapağı [B].
- `analog` doğruysa (XA): sol altta küçük adımlı analog klemensi; **iki sırada sekizer, toplam 16 uç** (dört giriş ve iki çıkış), üstünde giriş tipini seçen dört uçlu DIP anahtarı [B, CP1H veri sayfası s. 14, 15].
- `line_driver` doğruysa (Y): uç adları başkadır. Hat sürücülü darbe girişleri `A0+`, `B0+`, `Z0+` ... ve çıkışları `CW0+`, `CCW0+` ... adla, kalanlar numarayla yazılır; numaralarda boşluk vardır [B, s. 11–14].

## omron-cp2e

- Ölçü: 86 (14, 20 nokta), 130 (30), 150 (40), 195 (60) x 90 x 80 [B]. 10 noktalı tip yoktur [B].
- Önyüz P145 s. 16 ve 17'deki resimlerden ölçüldü [B]. Klemensler üstte ve altta **dolu** kapakların altındadır; vida görünmez. Kapaklarla düz yüzün arasında iki koyu şerit vardır, uç adları burada iki satırda yazılıdır. Girişin ve çıkışın LED'i, numaranın kendisidir.
- **E ve S tipleri**: solda USB kapağı, sağında LED sütunu: `POWER`, `RUN`, `ERR/ALM`, `INH`, `PRPHL`, `BKUP`, `RS-232C`; S tipinde ayrıca `RS-485` [B].
- Yerleşik RS-232C D-sub değildir: sol altta **altı uçlu** klemenstir (`SD`, `RD`, `RS`, `CS`, `SG`, `FG`). S tipinde sağında **üç uçlu** RS-485 klemensi vardır (`A-`, `B+`, `FG`) [B, P145 s. 16, 17, 27]. Resimde kapak kapalıdır; bloklar burada açık çizilir ve kapağın altındaki tam yerleri [T].
- Çıkış adlarının alt sırası 40 noktalı tipte yarım adım **sağa**, diğerlerinde sola kayar [B, P145 s. 20, 21]. Altta ray mandallarının uçları vardır: geniş gövdede iki, dar gövdede bir [B].
- **N tipleri**: USB yoktur. LED'ler `POWER`, `RUN`, `ERR/ALM`, `INH`, `BKUP` ve `LINK/ACT`; iki soketli tipte `PORT1A LINK/ACT` ile `PORT1B LINK/ACT`; `PRPHL` yoktur [B, P145 s. 16, 17].
- N tiplerinde Ethernet soketleri **alt yüzdedir**; önde yalnızca `Ethernet`, `PORT1A`, `PORT1B` yazıları vardır [B]. 14 ve 20 noktada bir, 30 ve üstünde iki soket.
- N tipinde `option_slots`: 14 ve 20 noktada 1, 30 ve üstünde 2 [B].
- 30, 40 ve 60 noktalı tiplerde sağda `EXP` kapağı [B, P145 s. 17].
- S tipinde sonlandırma direnci için tek anahtar vardır, `ON` yukarıdadır [B, P145 s. 27]. Yeri hiçbir resimde görünmez; bu yüzden çizilmez.

## omron-cj1

- Ölçü: 31, 49 veya 62 x 90 x 65. Yükseklik ve derinlik veri föyünde yazar [B]; genişlik modele göre değişir ve okunmadı [T]. CJ1M-CPU1, CPU2 ve CJ1G/H tiplerinin her biri kendi içinde aynı önyüzü kullanır [T].
- Gövde [T]: koyu gri dar modül. Üstte ve altta sarı kaydırma mandalı; yan ünite bu mandallarla kilitlenir. Üniteler arasında 1 mm birleşim çizgisi.
- Üst bölüm, y 4–26: solda `CJ1M` ve `CPU13` yazıları, sağda LED sütunu. LED sırası `leds` parametresindedir. RUN yeşil, ERR/ALM kırmızı, diğerleri turuncu; renkler CS1 kılavuzuna benzetildi [T].
- Pil bölmesi: y 27–40, `OPEN` yazılı kapak; altında DIP anahtarı [T].
- Hafıza kartı: solda dikey yuva, y 40–70; üstünde `MCPWR` ve `BUSY` LED'leri ile kart güç düğmesi [T].
- Çevre birimi portu y 42–58, RS-232C 9 uçlu D-sub y 66–92, dik yerleşim [T]. Çizimde ikisi de `serial` parçasıdır; önce çevre birimi portu gelir.
- `io_connector` doğruysa (CJ1M-CPU2x) sağ yarıda 40 uçlu dikey MIL konnektör, x 62–92, y 32–90 [T]. Kırk ucu da `terminals` parçasında sayılıdır; 1 numara sol üsttedir, tek sayılar solda [B, W395 s. 23].

## omron-cj2

- Ölçü: CJ2H 48,8 x 90 x 65; CJ2H-EIP 79,8 x 90 x 65; CJ2M-CPU1 31 x 90 x 75; CJ2M-CPU3 62 x 90 x 75 [B]. Üst ve alt mandal çıkıntısı 2,7'şer mm [B]. Aynı sıradaki CPU'ların (CPU64–68, CPU11–15, CPU31–35) önyüzünde yalnızca model adı değişir [B].
- Yerler W472 s. 3-3 ve ölçü sayfalarındaki önden görünüşlerden, CJ2M veri sayfası s. 27'den ölçüldü [B]. Renkler [T]: koyu gri gövde; sarı mandal önden yalnızca sol kenarda, üstte ve altta görünür [B yer].
- Üstte kapak (y 0–25). Yazılar solda alt alta: `OMRON`, `SYSMAC`, seri, CPU adı, `PROGRAMMABLE`, `CONTROLLER`; altta `SW SETTING`, `BATTERY` ve `OPEN` [B]. Arkasında solda pil, sağda dik duran 8'li DIP anahtarı vardır [B, W472 s. 3-3].
- LED'ler kapağın sağ üstündeki siyah alandadır, adları LED'in **solundadır** [B]: `RUN`, `ERR/ALM`, `INH`, `PRPHL`, `COMM`, `BKUP`. RUN yeşil, ERR/ALM kırmızı, diğerleri sarı [B]. CJ2M-CPU3'te COMM yoktur [B].
- Kapağın altında solda yuvarlak kart güç düğmesi, sağında `MCPWR` (yeşil) ve `BUSY` (turuncu); altında dik kart yuvası ve çıkarma düğmesi (x 1–9, y 34–88) [B].
- CJ2H ve CJ2M-CPU1: kart yuvasının sağında `PERIPHERAL` (USB-B, y 40–52) ve `PORT` (9 uçlu D-sub, **dik**, y 54–88). 1 numaralı uç sol üsttedir [B, W472 s. A-122].
- CJ2H: CPU'nun sağında 17 mm genişlikte boş bölüm. EIP tipinde bu bölüm 48 mm'dir ve Ethernet soketi en alttadır, mandalı sağda [B].
- CJ2M-CPU3: USB ve Ethernet soketi yan yanadır (y 34–49, Ethernet mandalı solda); alt yarının tamamı **tek opsiyon kartı kapağıdır** (x 14–50, y 52–89) [B].
- EIP bölümü: siyah alanda iki haneli yedi parçalı gösterge ve `MS`, `NS`, `COMM`, `100M`, `10M`; altında **üç** döner anahtar: üstte birim numarası, altta düğüm adresinin iki hanesi (solda 16¹, sağda 16⁰) [B]. MS ve NS yeşil veya kırmızı, diğerleri sarı [B].

## omron-cs1

- Ölçü: 71 x 130 x 104,3 [B, W339 s. 163]. Arkadaki raf konnektörü 5,2 mm daha uzanır. Eski 64 x 130 x 123 değeri tahmindi ve yanlıştı.
- Yerler W339 s. 156'daki önden görünüşten ölçüldü [B]. Renkler [T]. Gövde koyu gri; üstte ve altta ortası x 15 mm'de birer çıkıntı.
- Sol yarı (x 0–34) iç kart bölmesinin düz kapağıdır [B].
- Sağ yarı, yukarıdan aşağı [B]: LED alanı (y 2–22), pil ve DIP anahtarını örten kapak (y 22–48; `SYSMAC`, `CS1G`, CPU adı ve `OPEN` bu kapaktadır), `MCPWR` ve `BUSY` LED'leri, kapaklı `PERIPHERAL` portu, **dik** RS-232C D-sub `PORT`.
- LED'ler dört satır, iki sütundur. Adlar sağda aynı düzende yazılıdır: solda `RUN`, `ERR/ALM`, `INH`, `PRPHL`; sağda `BKUP` üçüncü, `COMM` dördüncü satırda; sağ sütunun ilk iki penceresi adsızdır [B, W339 s. 157]. RUN yeşil, ERR/ALM kırmızı, diğerleri turuncu [B].
- Hafıza kartı en sağda dik durur (x 60–65, y 75–123); üstünde kart güç düğmesi ve çıkarma düğmesi [B].
- Çevre birimi portunun kapağı cihazda kapalıdır; port burada görünür çizilir. İki port da `serial` parçasıdır, önce çevre birimi portu.

## omron-nj

- Ölçü: 90 x 90 x 90 [B]; üst ve alt çıkıntı 2,7'şer mm [B]. NJ501, NJ301 ve NJ101 aynı çizimi kullanır [B]. Eksen sayısı, veritabanı, robot, CNC ve SECS/GEM tipleri önyüzde yalnızca adla ayrılır.
- Yerler W500 s. A-113'teki önden görünüşten ve s. 3-3'teki kapakları açık resimden ölçüldü [B]. Renkler [T]. Yan kapaklar çıkarılmış çizilir; ortadaki parça yükseltilmiştir, iki yanı pahlıdır.
- Sol sütun, yukarıdan aşağı [B, W500 s. 3-3]: **dik** SD yuvası, yuvarlak `SD PWR` düğmesi, dik 4'lü DIP anahtarı (`ON` solda), pil konnektörü ve yuvarlak pil.
- CPU LED'leri orta parçanın sol pahındadır, adları solda: `RUN` yeşil, `ERROR` kırmızı, `BUSY` sarı; aralıktan sonra `SD PWR` yeşil, `SD BUSY` sarı [B]. Sağlarında `OMRON` ve tam model adı.
- Port LED'leri orta parçanın sağ pahındadır: `NET RUN` yeşil, `NET ERR` kırmızı, `LINK/ACT` sarı; solda `PORT1 EtherNet/IP` ve `PORT2 EtherCAT` [B].
- Sağ sütun: üstte kapağın arkasında USB-B ve beyaz etiket, altta iki RJ45 üst üste. RJ45'ler **yan** durur, mandalı sağdadır [B].

## omron-nx1p

- Ölçü: 154 (1040, 1140) veya 130 (9024) x 100 x 71, uç kapağı dahil [B]. DT ile DT1 yalnızca çıkış tipinde ve çıkış klemensinin uç adlarında ayrılır: NPN ve PNP [B]. SD kapağı yukarı açılınca derinlik 96,3 olur [B].
- Yerler W578 s. 3-4, 3-5 ve 3-10'daki resimlerden ölçüldü [B]. Gövde koyu gri [T]; sağ kenarda 6 mm uç kapağı ayrı parçadır.
- Sol sütun, yukarıdan aşağı: SD kapağı (altında kart yuvası, DIP anahtarı ve kart güç düğmesi), iki RJ45, pil kapağı [B]. RJ45'ler **alt altadır** ve yan durur, port 1 üsttedir.
- Giriş klemensi üstte, çıkış klemensi altta; ikişer sıra yaylı uç, sökülebilir. Alt blok 40 noktalı tipte üst bloktan kısadır [B].
- Orta panel: solda LED sütunu, sağda 40 noktada iki, 24 noktada bir opsiyon yuvası [B].
- LED'ler yukarıdan aşağı: `POWER` yeşil, `RUN` yeşil, `ERROR` kırmızı, `BUSY` sarı, `SD PWR` yeşil, `SD BUSY` sarı; ardından her port için `NET RUN`, `NET ERR`, `LINK/ACT` [B, W578 s. 3-10].
- Uç adları klemenslerin iç kenarında iki satırdadır; giriş ve çıkışta numaranın kendisi yanar [B]. İlk uç işlevsel topraktır, yay altında toprak işaretiyle yazılır [B, W578 s. 3-14].

## omron-nx102

- Ölçü: 72 x 100 x 90 [B, P130]. Bütün tipler aynı gövdededir.
- Yerler W593 s. 3-4, 3-6 ve 3-9'daki resimlerden ölçüldü [B]. Renkler [T].
- Sol sütun: üstte **pil** kapağı (yukarı açılır), altında alt alta üç RJ45: `PORT1` ve `PORT2` EtherNet/IP, `PORT3` EtherCAT. Soketler yan durur [B].
- Orta: LED'lerin bulunduğu kapak; sola açılır, arkasında **SD yuvası ve DIP anahtarı** vardır [B].
- LED'ler: `RUN`, `ERROR`, `BUSY`; `SD` başlığında `PWR` ve `BUSY`; her port için `NET RUN`, `NET ERR` ve **`L/A`** [B, W593 s. 3-6, 3-9]. `POWER` besleme klemensinin üstündedir.
- Sağda sökülebilir besleme klemensi: sekiz sıra; tek sıralar tel girişi, çift sıralar yay açma deliğidir, yani sekiz uç [B]. Sıra numaraları iki kenarda, `A` ve `B` üsttedir [B, W593 s. 3-10]. En sağda 6 mm uç kapağı.

## omron-nx502

- Ölçü: 135 x 100 x 120 [B, P159]. Bütün tipler aynı gövdededir.
- Yerleşim P159 s. 27'deki eğik resme göredir: parçaların sırası [B], yerleri [T].
- Soldan sağa: SD kartı, DIP anahtarını ve pili örten kapak; LED bölümü; alt alta üç RJ45; besleme klemensi; uç kapağı.
- LED'lerin sırası ve aralığı NX102'den alındı [T]; bağlantı LED'i burada `LINK/ACT` yazılır.
- Besleme klemensi NX102'deki gibidir: `A1`, `B1` 24 V, `A3`, `B3` 0 V, `A5`, `B5` boş, `A7`, `B7` işlevsel toprak; çift sıralar kablo almaz [B, W629 s. 5-36 ile 5-38 arası].

## omron-nx701

- Ölçü: 132 x 100 x 100 [B].
- Yerler W535 s. A-3'teki önden görünüşten ve s. 3-2'deki kapakları açık resimden ölçüldü [B]. Renkler [T]. Üstte iki DIN ray kancası.
- Beş dikey bölüm vardır: sol sütun, kapak, LED paneli, kapak, sağ sütun. Sol ve sağ sütunun üst kapakları çıkarılmış çizilir [B].
- Sol sütun: basma düğmesi, altında **dik** 8'li DIP anahtarı (`ON` sağda), model adı; altında `PORT1` ve onun altında `PORT2` [B].
- Sağ sütun, yukarıdan aşağı [B, W535 s. 3-2]: `SD PWR` yazısı ve altında düğmesi, pil, pilin altında konnektörü; sağ kenarda dik SD yuvası, altında `SD`. Sonra boş yüz ve en altta `PORT3` [B].
- RJ45'ler köşeleri kesik çerçevede **yan** durur; mandal cihazın ortasına bakar [B].
- LED paneli (x 51–81): ortada ince şerit. Üstünde `OMRON`, `NX7` ve `RUN` yeşil, `ERROR` kırmızı, `BUSY` sarı; sağda `SD PWR` yeşil, `SD BUSY` sarı. Altında solda `PORT1` ve `PORT2`, sağda `PORT3`; her birinde `NET RUN` yeşil, `NET ERR` kırmızı, `LINK/ACT` sarı [B].
- `SHTDWN` LED'i çizilmez: ad yalnızca belgenin gizli metninde geçer; önden görünüşte ve LED tablolarında (W535 s. 3-5, 3-6) yoktur [B].
- USB portu parça listesinde yoktur [B].

## omron-ny

`kind` parametresi `box` veya `panel` olur.

- Box PC ölçüsü: 282 genişlik, 195 derinlik, 88,75 yükseklik; DVI konnektörüyle 200 derinlik [B]. Bağlantı ayakları arasında 303 mm ölçüsü vardır [B].
- Panel ölçüsü: 332 x 234 x 121 (12,1 inç), 401 x 277 x 121 (15,4 inç); çerçeve pano önünde 8 mm kalındır [B].
- Box gövde: gümüş gri `#A9ADB0` [T]. Önyüz üst üste üç kattır: soğutma, bilgisayar, sürücü ve kart yeri [B, W556 s. 3-5].
- Orta katta soldan sağa [B, W556 s. 3-5, 3-6, 4-18, 4-19]: güç fişi, LED'lerin altında güç düğmesi, I/O fişi, iki USB 3.0 üst üste, iki USB 2.0 üst üste, `3`, `2`, `1` sırasıyla üç Ethernet, DVI-I ve altında SD kart yuvası, en sağda seçenek yuvası (RS-232C, erkek D-sub).
- Güç fişi **iki uçludur** (`+`, `−`); toprak ayrı vidadadır. I/O fişi iki sırada üçer, **altı uçludur** [B, W556 s. 4-13, 4-15]. Güç fişini mandal, I/O fişini alt sıranın iki yanındaki vidalar tutar [B].
- Ethernet soketlerinin mandalı ve LED'leri **üsttedir**, uçları alttadır [B, W556 s. 4-19].
- LED'ler: `PWR`, `ERR`, `HDD`, `RUN`, üst kenarda yan yana [B]. PWR ve RUN yeşil, ERR kırmızı, HDD sarı [T].
- Panel tipinde de SD kart yuvası vardır [B, NY5 veri sayfası s. 2]; arkadadır.
- Panel ön yüzü: koyu cam, ince alüminyum çerçeve `#3A3D40`; ekran alanı 261 x 163 veya 331 x 207 mm [B], ortalanmış [T]. LED'lerin panel tipinde önde olup olmadığı okunmadı.

## omron-nt

Yerleşim [T]; çözünürlükler [A].

- Ölçü: NT11 218 x 113 x 38,2 [B, V084]; NT631C 315 x 250 x 54 [B, V063 s. 245, 255]; NT21 190 x 110 x 53,5 [A, modelle eşleşmesi tahmindir]; NT31C 195 x 142 x 54 [T].
- NT11: fildişi çerçeve. Solda tek renkli yeşil ekran, x 8–56, y 20–62. Ekranın altında dört işlev tuşu, sağda sayı tuş takımı (4 x 4) x 64–94, y 15–85. Tuşlar açık gri, köşesi yuvarlak.
- NT21: fildişi veya siyah çerçeve, ortada ekran, x 19–81, y 21–79; tuş yok, dokunmatik. RUN LED'i sol üstte.
- NT31C ve NT631C: çerçeve NS5 ve NS12 gibi. LED'ler sol üstte `POWER` ve `RUN`, yeşil.
- Portlar arkadadır ve altta kenardadır. NT11'de RS-232C ile `SDA`, `SDB`, `RDA`, `RDB` uçlu RS-422A klemensi [B, V084 s. 17, 41]. NT631C'de A ve B portları (RS-232C) ile B portunun RS-422A/485 klemensi [B, V063 s. 30, 248]; B portu ikisinden yalnızca biri olarak çalışır.

## omron-ns

- Ölçü: NS5 195 x 142 x 54; NS8 232 x 177 x 48,5; NS10 ve NS12 315 x 241 x 48,5; NS15 405 x 304 x 75,8 [B]. NSH5 223 x 176 x 70,5: V090 s. 75'teki ölçülü çizim 176 der ve çizimin oranı buna uyar; s. 69'daki tablo 179 yazar [B, belge kendisiyle çelişir].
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
- Seri port 9 uçlu D-sub RS-232C'dir. Sonunda `-V2` olmayan tiplerde ayrılmıştır, kullanılmaz; `-V2` tiplerinde çalışır [B, V117 s. 1-11, 2-4; V128 s. 1-12, 2-7].
- Alt yüzdeki sıra [B, parça şekli]: SD kart, Ethernet 1 ve 2, seri port, USB A (iki adet), USB B, güç konnektörü, sıfırlama düğmesi. Önden görünmez. Konnektör grubu yaklaşık 194 mm genişliğinde aynı arka kutudadır [B].

## omron-nv

- Ölçü: NV3W 110 x 72 x 28; NV4W 146 x 74 x 30; NV3Q 110 x 92,2 x 33,8 [B, V103 s. 19, 47]. Çerçeve kalınlığı 4 mm [B]. En ve boy eşlemesi NV3W için çizim metninden çıkarıldı. NV3W'de 104 mm ölçüsü de geçer.
- Pano kesiti: 105 x 67, 139 x 67, 99,2 x 85,2 [B].
- Ekran alanı: 70 x 35, 109 x 41, 72 x 54,2 mm [B].
- Çerçeve: düz, açık gümüş gri; köşesi az yuvarlak. Dış kenarda ince basamak vardır [G].
- NV4W: siyah ekran penceresi geniş ve basıktır, x 9–93, y 13–83 [G]. NV3Q: pencere x 18–83, y 21–81 [G]. NV3W: x 16–84, y 18–74 [T].
- Marka yazısının yeri sağ alt köşedir, x 78–95, y 90 [G]. Ön yüzde LED veya tuş görünmez [G].
- Arka ışık renk değiştirir: NV3W-MG yeşil, turuncu, kırmızı; NV3W-MR ve NV3Q-MR beyaz, pembe, kırmızı; NV3Q-SW yalnızca beyaz [B].
- Portlar arkadadır: 8 uçlu klemens (seri ve besleme), NV3W'de ayrıca 5 uçlu Mini DIN araç portu; yani NV3W'de iki RS-232C bağlantısı vardır [B, V103 s. 14, 30], NV4W'de Mini USB B, NV3Q'da USB B [B]. SD yuvası NV4W ve NV3Q'da vardır [B].
