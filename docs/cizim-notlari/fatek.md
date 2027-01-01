# FATEK çizim notları

Veri dosyası: `library/fatek.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

Bütün aileler üreticinin kılavuz ve kataloglarındaki resim ve ölçülere göre çizildi. Sayfa numaraları aşağıdaki **Kaynaklar** bölümündeki belgelerindir.

**Kanıt işaretleri**

- **[B]** Belgede okundu veya belgedeki ölçülü resimden ölçüldü.
- **[T]** Tahmin; hiçbir belge göstermiyor.

Koordinatlar gövdenin sol üst köşesinden mm olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Renk kodları resimlere göre seçildi, belgelerde renk kodu yoktur [T]. Logo çizilmez; marka düz metin yazılır.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| FBs gövde, koyu gri | `#3B4246`, kapaklar `#343B3F` |
| FBs lamba alanı, mavi | `#18A6C0`, sönük lamba `#1795AE`, numarası `#06313B`; sönük durum lambası `#1D5560` |
| FBs `L N` ve model etiketi | `#DAD7D2` |
| B1 ve B1z gövde, koyu gri | `#50545B`, klemens yatağı `#33363B` |
| M Series gövde, koyu gri | `#33363A`, kapak `#2E3135` |
| M Series fiş ve turuncu basma yerleri | `#1C1E20`, `#F0762B` |
| P5 çerçeve | `#2B2D30`, ön cam `#1A1C1E` |
| Yazı, açık ve koyu gövdede | `#2B2B2B`, `#E8E8E8` |

## fatek-fbs

- Kaynak: donanım kılavuzu s. H1-1, H1-5, H1-10, H1-11, H1-12, H1-21 ve FBs kataloğu kapak, s. 09, 10, 21. Bütün ana birimler aynı yapıdadır: sol 51 mm her gövdede aynıdır, yalnızca sağ taraf genişler [B].
- Ölçü [B]: yükseklik 90, derinlik 80 mm. Genişlik 10 ve 14 noktada 60, 20 ve 24 noktada 90, 32 ve 40 noktada 130, 44MN ve 60 noktada 175 mm.
- Köşeler [B]: sol üstte ve sağ altta vida deliği (4; 4), çapı 4,5 mm; yanında küçük bir delik (6; 12,4). Ray kilidi 21 mm, ortada; 130 ve 175 mm gövdede yeri [T].
- Klemens [B]: üstte ve altta iki sıralı birer blok, aralık 7,62 mm, alttaki sıra yarım adım sağda. Bir sırada adı olan 6, 9, 14 veya 20 uç vardır. Üst blok x 9,4'ten, alt blok x 2,1'den başlar; alt blok üsttekinin yarım tur dönmüş halidir. Vida sıraları y 4,5 ve 12,3 ile 77,7 ve 85,5. 130 ve 175 mm gövdede yatay yer aynı kuralla hesaplandı [T].
- Uç sırası [B, s. H1-10, H1-11, H1-12]: çizimdeki adlar `technical/fatek.json` ile aynıdır. `•` boş uçtur.
  - Üst blok, üst sıra `+ − X0 X2 X4`..., alt sıra `S/S • X1 X3 X5`....
  - Alt blok, üst sıra `L N • Y1 Y2 Y4 Y5 Y6 Y8`..., alt sıra `⏚ C0 Y0 C2 Y3 C4 C6 Y7`.... Gruplar 2, 2, 2 ve sonra dörder noktadır.
  - MN: hızlı giriş ve çıkışlar diferansiyeldir (`X0+ X0−`, `Y0+ Y0−`). `fast` böyle grupların sayısıdır: 20MN 1, 32MN 2, 44MN 4 (eksen sayısı).
- Her blok iki parçadır: soldaki üç uç besleme (`24V OUT`, `S/S` ya da `L N ⏚`), kalanı giriş veya çıkış. Parça sırası: 0 sensör beslemesi, 1 girişler, 2 besleme, 3 çıkışlar.
- Sökülür klemens [B, katalog s. 09, kılavuz s. H1-5]: MB, MC ve MN'de, 20 noktadan başlayarak. MA ile 10MC ve 14MC'de sabittir. Kılavuzun 24MC resmi her sırada adı olmayan bir vida daha gösterir (18 yerine 20 vida); kataloğun sabit klemensli resimlerinde bu vidalar yoktur. Bloğu tutan vidalar oldukları [T]. Çizimde vardırlar ama uç sayılmazlar.
- Ad şeritleri [B]: her blokta iki satır, her ad kendi vidasının altında veya üstünde. `24V OUT` iki işaretinin arasındadır, solunda `max. 400mA` yazar. `L N` açık zeminlidir, üstünde `IN`, dalgalı akım işareti ve `AC100~240V` vardır. Bu, AC beslemeli türün yazısıdır.
- Haberleşme kartının kapağı [B]: x 0,4–50,4, y 20,5–50, solda y 67,1'e kadar iner. Üstünde marka ve `PROGRAMMABLE CONTROLLER` yazar. `TX` ve `RX` lambaları y 51,3'tedir.
- PORT0 [B]: her gövdede aynı yerde, kendi kapağının altındadır (x 35,2–50,4, y 52,6–69,7). Kapak kapalı çizilir; soketin merkezi (42,5; 60,1). RS232 veya USB olur, teknik dosya ikisini de anlatır.
- Lamba alanı [B]: x 51,3'ten başlar, y 21–69. Yukarıda girişler, ortada `POW RUN ERR`, altta çıkışlar; numara lambanın üstünde yazar. Satırda 60 mm gövdede 2, 90 mm gövdede 4, 130 mm gövdede 6, 175 mm gövdede 9 lamba vardır; numaralar soldan sağa gider. Sönük lambanın numarası mavi üstünde koyudur, beyaz değildir [B, katalog kapağındaki 40 ve 60 noktalı birimler]. Çıkışlar `OUT(Y)` çizgisinin hemen altından başlar; 10, 20, 32 ve 44 noktada çıkışlar iki satırdır ve aynı yerden başladıkları kabul edildi [T].
- Genişleme kapağı sağ kenarda, y 29–61, yalnızca 20 nokta ve üstünde [B]. Modül bağlantısı bu kapağın altında, ön yüzde dik duran bir iğne başlığıdır [B, kılavuz s. H1-1, 20 numara]. Resimde 2 x 7 iğne sayılır; tam ekrandaki soket ise her başlık için aynı olan genel resimdir ve 2 x 8 iğne gösterir. Sol kenarda ayrı kapak yoktur [B].
- Sol kapağın altı [B, kılavuz s. H1-1, kapaksız ön görünüş; merkezler resimden ölçüldü]: takma kart soketi (17; 44,8; 16 numara, 2 x 10 uç), haberleşme modülünün iğne başlığı (5,1; 44,9; 17 numara, 2 x 7 iğne, yalnız MC ve MN), bellek paketi soketi (45,8; 35,1; 18 numara, 2 x 5 uç). Kapak kapalı çizilir; üçü yalnızca teknik dosyada yer alır. Tam ekrandaki soketler aynı genel resimdir, uç sayısını göstermez.
- Model etiketi sağ altta, y 66–69 [B]. 60 mm gövdede yerini hiçbir belge göstermez; sol kapağın üstüne kondu [T].
- Adresler ondalık ve art ardadır: X0, X1 ... X35 [B].

## fatek-b1

- Ölçü [B, katalog s. 12, 13]: yükseklik 90, standart gövde derinliği 60, ince (-S) gövde 32 mm. Genişlik 10 ve 14 noktada 60, 20 ve 24 noktada 90, 32 ve 40 noktada 140, 60 noktada 200,4 mm.
- Klemens [B, klemens belgesi s. 1, 2; katalog s. 12]: üstte ve altta **tek sıra**, 5 mm aralık. Bir sırada 11, 17, 27 veya 39 uç. Vida merkezleri y 7,4 ve 82,7.
- Uç sırası 24 VDC (-D24) türündür [B]: üstte `+ − S/S X0 X1`..., altta `• • ⏚ C0 Y0 Y1 C2`.... 40 noktada topraktan sonra iki boş uç daha vardır. Çizimdeki adlar `technical/fatek.json` ile aynıdır.
- 60 noktanın uç sırası hiçbir belgede yok: uçlar çizilir, adları boş bırakılır, bağlantı olarak sayılmaz.
- PORT0 yuvarlak soketi **kapağın altındadır** [B]; kapak x 9,9–24,9, y 37,3–54,4 (60 noktada x 11,1). `TX` ve `RX` lambaları üstündedir.
- Lambalar açık renkli bir çerçevenin içindedir [B]: üstte iki sıra giriş, ortada `POW RUN ERR`, altta iki sıra çıkış. Bir sırada 4, 7, 12 veya 18 lamba; aralık 3,5 mm.
- Koyu yarık y 31,6–33,5, ince çizgi y 56,5 [B]. Ray kilidi 21 mm; 60 noktada iki tanedir (x 60,1 ve 140,3) [B].
- Önde yan bağlantı kapağı yoktur; modül bağlantısı yan duvardadır [B].

## fatek-b1z

- `fatek-b1` ile aynı gövde ve aynı şekiller [B, katalog s. 8, 9].
- PORT2 (RS485): okunabilen hiçbir belge klemensinin yerini veya uç sırasını göstermez. Katalog fotoğrafında ön yüzün sol kenarında, PORT0 kapağının yanında dikey küçük bir yazı vardır ama okunmuyor. Çizimdeki `PORT2 (RS485)` yazısı ve teknik dosyadaki sol yüz bu yüzden tahmindir [T].
- Besleme sipariş koduna bağlıdır; çizim -D24 düzenini gösterir.

## fatek-m-series

- Ölçü [B, kılavuz s. 6-1, 6-15]: 63,4 x 90 x 90. Katalog s. 29 bütün sınıflar için 63,3 x 90 x 90 yazar; MQ’da bu kullanılır. Kilit pimleri üstten ve alttan 3 mm taşar.
- Durum lambaları sağ üsttedir, adları sollarında durur [B, kılavuz s. 5-6]: sağ sütun `PWR RUN PO1 ERR1`, sol sütun `SD PO2 ERR2`. BAT lambası yoktur.
- Sol üstte kapak, x 0–24,8, y 14,6–38,6 [B]. Altında USB-C (12,1; 20,1), microSD (7,6; 28,9) ve RUN/STOP anahtarı (14; 37,2) vardır [B, kılavuz s. 5-1]. Kapak kapalı çizilir; bu üçü yalnızca teknik dosyada yer alır. MQ’da katalog s. 4 aynı kapağın altında kart yuvasını ve `RUN STOP` yazısını gösterir, USB-C orada seçilmez.
- Ethernet soketi yan durur: mandal solda, 1 numaralı uç üstte; x 10,3–24, y 42,8–59,8 [B]. Solundaki iki lamba `LINK/ACT` (üst) ve `STATUS` (alt). MS, MU ve ME’de 20,1 mm sağda aynısından EtherCAT vardır [B, kılavuz s. 5-2].
- `PO1/PO2` tek bir altı uçlu itmeli fiştir [B, kılavuz s. 5-5]: sol sütun PO1, sağ sütun PO2, yukarıdan aşağı `+ − G`. Analog giriş fişi `AI0/AI1` (MS, MU, ME) 20,1 mm sağdadır, `V I G`.
- Giriş ve çıkışlar: 40 uçlu soket, x 48,5–57,1, y 17,7–88,4, aralık 2,54 mm; sol sütun girişler, sağ sütun çıkışlar [B, kılavuz s. 5-9].
- 24 V fişi **sol yan yüzdedir**, merkezi (12,4; 75,5), yukarıdan aşağı `⏚ − +` [B, kılavuz s. 10-9].
- Sağ kenarda 32 giriş çıkış lambası, aralık 2,18 mm [B]. Hepsi sarımsı yeşil yanar [B, kılavuz s. 5-7]. MQ’da çıkış yarısının zemini koyu kırmızıdır [B, katalog s. 4, 5]; öteki sınıfların resimlerinde şeridi fiş örttüğü için orada zemin düz koyu bırakıldı [T].
- MQ farkları [B, katalog s. 4, 16, 29]: analog fiş ve EtherCAT soketi yoktur, PO2’nin üçüncü ucunda `RSV` yazar, ortada iki takma kart için yuva vardır (alt kapağında `DOWN` yazar), G/Ç soketi yerinde iki ucu turuncu kollu 36 uçlu (2 x 18) itmeli fiş durur. Fişin uç sırası katalog s. 21’dedir: sol sütun 1–18 `X0…X7 S/S0 X8…X15 S/S1`, sağ sütun 19–36 `Y0…Y7 COM Y8…Y15 COM`. Çizimde uçlar satır satır sayılır: soldaki, sonra sağdaki. MQ’nun beslemesi katalog s. 20’dedir (24 V DC ±%20, 0,15 A); besleme fişinin yerini katalog göstermez.
- **Belgeler arasında fark:** Kılavuz V1.1 MA, MS ve ME için 40 uçlu soketi, Kasım 2026 kataloğu (s. 16, 21, 29) aynı sınıflarda 36 uçlu turuncu fişi gösterir. Çizim ve teknik dosya kılavuza uyar. Kılavuz (s. 1-1, 6-6) hiçbir MA türünde EtherCAT göstermez, katalog (s. 16, 24) MA1N3 ve MA1I4’te Ethernet soketiyle ortak bir EtherCAT portu yazar.

## fatek-p5

- Ölçüler [B, kurulum kılavuzları s. 3, 4]: 4,3 inç 128 x 102 x 38,1; 7 inç 201 x 147 x 38,1; 10,2 inç 271,5 x 213,5 x 44,6. 15 inç yaklaşık 365 x 292; yalnızca arama alıntısında görüldü, doğrulanmadı.
- Ön yüz düzdür: ince kenar çizgileri ve ortalanmış ekran, tuş yoktur [B, s. 3].
- Güç lambası ekranın altında ortada duran marka yazısıdır [B, s. 3, 1 numaralı ok]. Panel açıkken yazı parlar; ışığın rengi yazmıyor, beyaz kabul edildi [T].
- Yazının yeri [B]: 4,3 inçte (64; 89), 7 inçte (100; 130), 10,2 inçte (135; 192).
- Bütün soketler altta ve arkadadır, önden görünmez [B]. P5043’te COM1, COM2 ve COM3 tek bir 9 uçlu sokettedir. P5070 ve P5102’de COM3 ile COM4 tek bir 7 uçlu fiştedir. USB-A soketi üçünde de dik durur. Ses ve microSD yalnızca N1 türlerinde vardır.
- P5150NH: çizimi öteki panellere göredir [T] ve teknik dosyada kaydı yoktur. Kurulum kılavuzu kılavuz sitelerinde duruyor (manualslib 2838979, manualshive 546545) ama bu siteler otomatik okumaya kapalıdır, belge okunamadı. Arama alıntısı 365 x 292 x 54,7 mm yazıyor; kütüphanedeki 50 mm derinlik doğrulanmadı.

## Kaynaklar

Bağlantılar `library/fatek.json` içinde her ailenin `sources` alanında ve `technical/fatek.json` başındadır.

- FBs: kullanım kılavuzu, donanım, 1. bölüm (s. H1-1 – H1-21) ve FBs kataloğu (dağıtıcı kopyası; kapak, s. 09, 10, 21).
- B1 ve B1z: katalog (dağıtıcı kopyası) ve ana birimlerin klemens belgesi.
- M Series: `M PLC CPU module hardware user manual V1.1` ve `M PLC catalogue, November 2026`, arka kapağında `M-CV1-11-2026` yazar (sayfa numaraları basılı olanlardır). MQ yalnızca katalogda vardır.
- P5: P5043, P5070 ve P5102 kurulum kılavuzları (dağıtıcı kopyası).
