# Schneider Electric çizim notları

Veri dosyası: `library/schneider.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesi, üretici ürün sayfası veya veri föyü kopyası.
- **[D]** Distribütör sayfası.
- **[T]** Tahmin veya genel ürün bilgisi. Bu çalışmada kaynaktan okunmadı.
- Üretici sayfalarının çoğu doğrudan okumayı reddetti (HTTP 403), PDF belgeler de açılmadı. [B] ve [D] bilgileri çoğunlukla arama sonucundaki özet ve alıntılardan geldi. Doğrudan okunan sayfalar: Zelio katalog sayfası, TM221CE40R ürün sayfası ve bir Twido SSS sayfası. Zelio sayfasındaki sayıların hangi ölçü çizgisine ait olduğu yazmıyordu.
- Yerleşimler daha sonra üretici kılavuzlarının şekillerinden okundu: Zelio, Twido, M200, M221, M241, M251, M262, M340, M580, Premium, Quantum ve P6 dışındaki bütün paneller. İlgili bölümlerde [B] ve sayfa numarası ile yazılıdır. Kılavuzların adresleri `library/schneider.json` içindeki kaynaklardadır.
- Şekiller ölçekli değildir; milimetre değerleri şekilden oranlandı ve yaklaşıktır. Renkler, yanında işaret olmasa da **[T]** sayılır.
- **P6 ailesinde ön yüzün yerleşimi**, durum LED'inin yeri dışında, resimden alınmadı; orada yüzdeler ve biçimler **[T]** sayılır.
- LED'ler çizimde cihazda yazan adı taşır, böylece arıza kayıtları onları gösterebilir. Panellerin durum LED'inin yanında yazı yoktur; çizimde kılavuzdaki adıyla `Status LED` olur.
- Modicon kompakt gövdelerde rayın yeşil mandalları ve besleme fişi gövdenin altından taşar. Mandal aşağı doğru daralır ve ucunda yarım daire çentik vardır [B].

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| M200, M221, M241, M251, M262 gövdesi | `#3C3F42` |
| M340 ve M580 modülü | `#4A4E52`; M580 yeni gri tasarım `#6A6E72` |
| Zelio gövdesi | `#D0D2CF`, orta alan `#ECEEEC`, mavi bant `#2B3A9E` |
| Twido gövdesi | `#D6D5CC` |
| Premium ve Quantum | `#3A3C3E`; Quantum kapağı `#4A4C4E` |
| Ethernet yuvalarının yeşil alanı, ray mandalı | `#1F9A43` |
| Güvenlik işlemcisi kırmızısı | `#C2202B` |
| Klemens | `#2A2C2E`, vida `#B9BCBE` |
| Panel çerçevesi | GTO `#33363A`, yüzü `#43474B`; GTU `#4A4E52`; GTUX `#8C9296`, yüzü `#AEB4B7`; XBT `#4B4F52`, yüzü `#5A5F62`; ST6 `#303336`, STM6 `#6B7074`; P6 camı `#0F1113` |
| Ekran kapalı, açık | `#14181B`, `#C9D6DF` |
| Yazı | `#E6E8E9`; açık gövdede `#2B2D2F` |
| LED kapalı | `#6B7074` |
| LED yeşil, sarı, kırmızı | `#35C44A`, `#F2B600`, `#E2231A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## schneider-zelio

- Ölçü: SR2 10 ve 12 G/Ç 71,2 x 90 x 59,5, vida kulakları açıkken 107,6 yüksek [B, SR2A101BD veri föyü s. 3]; SR2 20 G/Ç 124,6 x 90 x 59,5 [D]; SR3 10 G/Ç 72 x 90 x 59,5 [D]; SR3 26 G/Ç 125 x 90 x 59,5 [D].
- Yerleşim ölçü çizimlerinden ve ön yüz şekillerinden okundu [B, yönerge kağıtları s. 1; kullanım kılavuzu EIO0000002690 s. 16, 19]. Gövde açık gridir; vidalar ayrı bir koyu şeritte değil, doğrudan üst ve alt kenardadır.
- Üst kenar: besleme ve girişler, adlar vidaların üstünde. Alt kenar: çıkışlar; her çiftin altında röle kontağı simgesi ve `1 Q1 2` yazısı [B]. Giriş aralığı 5,07 mm.
- Klemens yazıları [B, SR2 ve SR3 yönerge kağıtları, s. 3]: SR2A101BD girişleri I1–I6; SR2B121BD I1–I4, IB–IE; SR3B101BD I1, I2, IB–IE; SR2A201E I1–I9, IA–IC. SR3B261BD üst sırada 19 vida vardır, sonuncusu `−`. Q8, Q9 ve QA tek ortak uçla (`C`) dört vidalı bir gruptur; öteki çıkışlar ikişer vidalıdır.
- SR2A201E beslemesi `L`, `N`, 48 V AC [B]. Kağıtta `+` ve `−` yalnızca DC tiplerinde vardır.
- LCD solda, üstünde mavi bant olan açık renkli alandadır, x 8–52, y 28–54 mm [B]; zemin `#B4C78C` [T]. Seçili tiplerin hepsinde `display: true`.
- Tuşlar yuvarlaktır ve ekranın altında tek sıradadır: sol, aşağı, yukarı, sağ (gri), `Menu/OK` (yeşil); `Shift` (beyaz) yuvanın altındadır [B].
- Yedek bellek ve programlama kablosu yuvası ekranın sağındadır, dik kapak, x 59,5–69, y 29–51 mm [B]. Port listesine yazılmadı.
- `body: modular`: genişletme bağlantısı yandadır, önden kapağı görünmez [B]. 26 noktalı ve 20 noktalı geniş gövdede yuvanın sağında 4 x 4 küçük delik vardır [B].
- DIN rayı veya geri çekilen vida kulakları ile takılır [B]. Kulaklar kapalı çizilir.
- LED yoktur [T]. Referans sağ üstte, banttaki `Zelio Logic` yazısı [T].

## schneider-twido

- Kaynak: Twido Hardware Guide 35011387, 05/2009 (kopya).
- Ölçü [B]: kompakt 10 ve 16 noktalı 80 x 90 x 70, 24 noktalı 95 x 90 x 70, 40 noktalı 157 x 90 x 70. Modüler 20 noktalı HE10 tipi 35,4 x 90 x 70; vidalı 20 noktalı ve 40 noktalı tipler 47,5 x 90 x 70.
- `body: compact`: krem gri kutu [T renk]. Üstte ve altta klemens kapağı, solda menteşeli kapak, sağda LED alanı [B]. Klemens yazıları kılavuzdaki bağlantı çizimlerindendir (35011387, s. 119-122) [B]; vidaların tam yeri [T].
- Sol kapağın arkasında yukarıdan aşağı: seri port 1, analog ayar düğmeleri, seri port 2 yeri [B]. 10 ve 16 noktalı tipte bir düğme vardır; 10 noktalı tipte port 2 yeri yoktur [B]. Çizim kapağı açık gösterir.
- 40DRF: `BAT` LED'i vardır; pil bölümü ve TWDLCAE40DRF Ethernet portu arka yüzdedir [B]. Ethernetli tipte `LAN ACT` ve `LAN ST` LED'leri vardır [B].
- Genişletme konnektörü TWDLCAA24DRF ve 40DRF tiplerinde de vardır (s. 96) [B]; sağ yandadır, önden görünmez.
- `body: modular`: solda ayar düğmesi, analog giriş, seri port 1, kartuş kapakları ve 24 V klemensi; sağda LED alanı ve giriş çıkış blokları [B]. `terminals`: `he10` veya `screw`; `blocks`: blok sayısı. TWDLMDA20DRT: giriş bloğu 13, çıkış bloğu 16 uçludur (s. 158) [B].

## schneider-m200

- Kaynak: M100/M200 Hardware Guide EIO0000002023 [B].
- Ölçü: 16 noktalı 110 x 90, 24 noktalı 130 x 90, 32 ve 40 noktalı 175 x 90 (s. 92) [B]. Derinlik 70, TM200C24R için okundu [B].
- Yerleşim TM200CE24R (s. 16) ve TM200C16R (s. 76) şekillerinden [B]; 32 ve 40 noktalı tipte orta bölümün ve mandalların yeri [T].
  - Açık gri vidalı klemensler. Üst sıra girişler. Alt sıra soldan sağa: besleme, `SL` (4 vida: D1, D0, Shield, COM; s. 133), çıkışlar.
  - Ethernetli tipte solda yeşil alanda RJ45, altında kod karesi. 16 noktalı tipte kod karesi solda, y 53–68 mm [B]; TM200C24R için yeri [T].
  - Ortada iki kat çerçeveli koyu alan: solda LED'ler, yanında kartuş kapakları (32 ve 40 noktalı tipte iki tane [T]), sağda kapak: `STOP RUN` anahtarı ve mini USB.
  - Sağ üst köşede üste açılan kapak: micro SD yuvası ve pil, ikisi de üst yüzdedir (s. 16, 76).
- LED'ler: `PWR`, `RUN`, `ERR`, `SD`, `SL`, `BAT` (s. 82) [B]. Ethernet için ayrı durum LED'i yoktur. Girişler `IN`, çıkışlar `OUT` satırlarında sekizerli, 16 noktalı tipte dörderlidir (s. 76) [B].
- Ray mandalı: 16 noktalı tipte bir, 24 noktalı tipte iki tane [B].

## schneider-m221

- Kaynak: M221 Hardware Guide EIO0000003313 [B].
- Ölçü: kompakt tipler 95, 110 veya 163 x 103,6 x 75,9 (s. 93, 111, 130); kitap tipi 70 x 102 x 85 (s. 183, 195, 233, 246) [B]. Yükseklik besleme fişiyledir; gövde 90 mm'dir, çizimde gölge de gövdeye göredir.
- `body: compact` (s. 84-94, 154-174) [B]:
  - Klemens şeritleri gövdenin üstünden ve altından biraz taşar. Girişler 12, 17 veya 27 uç; çıkışlar 9, 13 veya 20 uç. Besleme fişi üç uçludur, sol altta gövdenin altındadır.
  - Solda koyu kapak, y 25–90. Arkasında yukarıdan aşağı: çalıştır/durdur anahtarı, dik SD yuvası, dik mini USB.
  - Orta alan y 26–69, soldan sağa: iki analog girişin fişi, altında seri RJ45 (tek seri port, bütün `TM221C` tiplerinde), kartuş kapakları (16 ve 24 noktalıda bir, 40 noktalıda iki), LED alanı.
  - `TM221CE` tiplerinde seri portun altında, gövdenin alt kenarında Ethernet yuvası; solunda yeşil şerit.
  - LED'ler (s. 93): `PWR`, `RUN`, `ERR`, `SD`, `BAT`, `SL`. `ACT` ve `LINK` Ethernet yuvasının üstündedir (s. 262).
- `body: book` (s. 181-246) [B]:
  - Sol sütun: üstte analog girişlerin dik fişi, altında yan duran iki RJ45. `TM221M` tiplerinde ikisi de `Serial` yazar; `TM221ME` tiplerinde altındaki yeşil alanda Ethernet'tir.
  - Orta kapak: SD, çalıştır/durdur, mini USB. Sağ üstte LED alanı; dik beyaz çizginin sağında dik ürün adı vardır. Adlar `TM221M` tiplerinde `SL1`, `SL2` ile, `TM221ME` tiplerinde `SL` ile biter (LED tabloları; ME16R ve M32TK şekilleri tersini gösterir).
  - `terminals: screw`: giriş bloğu 10 uç (`TB1`), çıkış bloğu 11 uç (`TB2`), yan yana ve altta hizalı (s. 186, 188). `terminals: he10`: sağda yan yana iki dik 20 uçlu siyah konnektör, altlarında `CN1` ve `CN2` yazar (s. 231).
  - Besleme fişi 24V, 0V, toprak; sol altta gövdenin altında (s. 181, 193).
- Ray mandalı: kompakt tiplerde bir tane, soldan 41,5 (16 noktalı), 52 (24) veya 76 mm (40); kitap tipinde 27 mm (s. 93, 111, 138, 195) [B].

## schneider-m241

- Kaynak: M241 Hardware Guide EIO0000003083 [B].
- Ölçü: 150 veya 190 x 94,5 x 87,5 (s. 101) [B]. Yükseklik ray mandalıyladır; gövde 90 mm'dir.
- Yerleşim (s. 76, 97, 143-145, 171) [B]:
  - Üst sıra soldan sağa: seri hat 2 (COM, Shield, D0, D1), 13 uçlu giriş bloğu, sonra 7 veya 17 uçlu giriş bloğu.
  - Solda kod karesi, Ethernetli tipte yeşil alanda RJ45. Seri hat 1'in RJ45 yuvası üst yüzdedir (s. 168), önden görünmez.
  - Ortada koyu alan: LED sütunu, ad, kartuş kapağı (24 noktalıda bir, 40 noktalıda iki), giriş ve çıkış numaraları. Ayrı LED yoktur, numaranın kendisi yanar.
  - Sağda kapak: çalıştır/durdur anahtarı, pil, dik SD yuvası, altta mini USB.
  - Alt sıra: `CEC` tipinde iki vidalı 5 uçlu CANopen fişi ve yanında `LT` yazılı sonlandırma anahtarı; sağında çıkışlar, 17 veya 25 uç.
  - Besleme fişi sol altta gövdenin altındadır. Gerçekte daha aşağı uzanır, resme sığması için kısa çizildi.
  - İki ray mandalı: 24 noktalı tipte soldan 25 ve 109 mm, 40 noktalı tipte 37 ve 137 mm (s. 118) [B].
- LED'ler [B]: `PWR`, `RUN`, `ERR`, `I/O`, `SD`, `BAT`, `SL1`, `SL2`, `TM4`; Ethernetli tipte `ETH`, `CEC` tipinde `CAN_R` ve `CAN_E`.

## schneider-m251

- Kaynak: M251 Hardware Guide EIO0000003101 [B].
- Ölçü: 54 x 90 x 90 (s. 62) [B].
- Yerleşim (s. 57, 60, 63) [B]:
  - Sol sütun yukarıdan aşağı: kod karesi, açıkta `RUN/STOP` anahtarı, yan duran seri RJ45, yeşil alanda alt alta iki Ethernet yuvası.
  - Sağ altta MESE tipinde `Ethernet 2`, MESC tipinde 9 uçlu erkek CANopen D-sub.
  - Sağ üstte yuvarlak köşeli koyu alan: LED sütunu, dik yazılmış ad, sağ kenarda kapak arkasında SD yuvası ve mini USB.
  - Besleme fişi (24V, 0V, toprak) ve pil alt yüzdedir. Önden yalnızca fişin kenarı görünür.
- LED'ler [B]: `PWR`, `RUN`, `ERR`, `I/O`, `SD`, `BAT`, sonra MESE'de `ETH.1`, `SL`, `TM4`, `ETH.2`, MESC'de `ETH`, `SL`, `TM4`, `CAN-R`, `CAN-E`.

## schneider-m262

- Kaynak: M262 Hardware Guide EIO0000003659 [B].
- Ölçü: 125 x 100 x 84,3 (s. 77, 97) [B].
- Yerleşim (s. 60, 73, 93, 107) [B]:
  - Solda alt alta üç Ethernet yuvası: `Ethernet 1` (CN1), `Ethernet 2` (CN2, CN3), yeşil alanda. CN yazıları yuvaların solundadır. `motion: true` ise birincisi kırmızı `SERCOS` alanındadır.
  - Yanında koyu alan: LED sütunu, SD yuvası, mini USB. Altında açıkta `RUN/STOP` anahtarı ve kod karesi.
  - Sağ üstte beyaz çerçevede seri RJ45 (CN6).
  - Sağ kenarda dik duran tek giriş çıkış fişi, 11 uç: I0–I3, C, Q0–Q3, 24V, 0V (CN8); sağında giriş ve çıkış LED'leri.
  - Altında besleme fişi, 5 uç: AL1, AL2 (aralarında kontak simgesi), 24V, 0V, toprak (CN7). `motion: true` ise sağ altta 15 uçlu enkoder yuvası (CN9).
- LED'ler [B]: `PWR`, `RUN`, `ERR`, `FSP`, `I/O`, `SD`, `SL`, `ETH.1`, `ETH.2`, `MS`, `NS`; `motion` ise `S3`.

## schneider-m340

- Ölçü: BMXP342000 33 x 100 x 115 [D]. Diğer işlemciler aynı ön yüzde sayıldı [T].
- Kaynak: M340 Setup Guide 35012676.16. Parçaların sırası şekillerden okundu [B]; yüzdeler yaklaşıktır [T].
- LED alanı en üsttedir. Sıralar [B]: `RUN`, `ERR`, `I/O`; `CAN RUN`, `CAN ERR`; `SER COM`, `CARD ERR`; `ETH ACT`, `ETH STS`; `ETH 100`. Tipte olmayan LED'in yeri boştur. Yeni sürümde son LED'in adı `ETH LNK` olur.
- Mini USB sağ üsttedir. Hafıza kartı kapağı solda, dik durur [B].
- Portlar sağda [B]: 1000 ve 2000 altta tek seri RJ45 (siyah çerçeve). 2010 ortada seri RJ45, altta 9 uçlu CANopen. 2020 ortada Ethernet RJ45 (yeşil çerçeve), altta seri RJ45. 2030 ortada Ethernet, altta CANopen.
- Yazı: `P34 2020` en üstte 3 mm beyaz [T].

## schneider-m580

- Ölçü: standart işlemciler 64,6 x 134,6 x 116; kart kapağıyla 130,3 derinlik [B, Hardware Reference EIO0000001578, 12/2018]. BMEP582040 için üretici sayfası 64 x 130 x 135 verir [B]. Güvenlik ve yedekli tiplerde yükseklik 134,6 ve derinlik 135 [B]; genişlik okunmadı.
- Yerleşim kılavuz şeklinden [B], yüzdeler [T]: sağ üstte LED alanı, solunda kod etiketi. Solda `M580` yazılı SD kart kapağı. Sağ sütunda yukarıdan aşağı mini USB, `Service` RJ45, iki `Device Network` RJ45; yedekli tipte en altta `HSBY` SFP yuvası ve `Hsby Diag` LED'i.
- LED'ler [B]: `RUN`, `ERR`, `I/O`, `DL`, `BACKUP`, `ETH MS`, `ETH NS`. Yedekli tipte ayrıca `A`, `B`, `REMOTE RUN`, `PRIM`, `STBY`. Güvenlik tipinde ayrıca `SRUN`, `SMOD`, `FORCED IO` [B, veri föyleri].
- `variant`: `standard` gri, `safety` kırmızı, `redundant` ek portlu. Güvenlikli yedekli tip için `variant: redundant` ve `safety: true` birlikte yazılır. Kılavuz iki tür arasındaki tek görünür farkın kırmızı renk olduğunu yazar [B]; tonu [T].
- 58 x020 ve x040 tiplerinin ön yüzü aynıdır; yalnızca yazı değişir.

## schneider-premium

- Kaynaklar: 35010524 (Unity) ve 35011052 (PL7) [B].
- Ölçü: hepsi tahmindir. TSXP57153M tek, TSXP57203M çift genişliklidir [B, ürün adı]; TSXP57204M ve TSXP574634M de çift genişliklidir [B, 35010524 s. 22-23].
- Yerleşim (35010524 s. 84, 90; 35011052 s. 149-152) [B]: üstte LED alanı. Sol kenarda alt alta iki dik PCMCIA yuvası; üsttekinin sağında sıfırlama düğmesi, `TER` ve `AUX` 8 uçlu mini-DIN yuvaları.
- TSXP57153M'de alt yuvanın sağında yerleşik Fipio bağlantısı vardır, 9 uçlu erkek D-sub (`fipio: true`) [B, 35011052 s. 149-152]. TSXP574634M'de Fipio yoktur; sağ yarıda Ethernet RJ45 vardır [B, 35010524 s. 84, 90].
- LED'ler: `RUN`, `ERR`, `I/O`, `TER`; Fipiolu tipte `FIP` (35011052 s. 213) [B]. Alan içindeki sıraları [T].
- `TER` ve `AUX` RS-485 çalışır [B]; port listesinde yoktur, notta yazar.

## schneider-quantum

- Kaynak: Quantum Hardware Reference Manual 35010529 [B].
- Ölçü: tek yuvalı modül 40,34 x 250 x 103,85 [B, modül ailesi için]. Çift yuvalı işlemciler iki kat genişlik alındı [T].
- `display: false` (s. 102, 113) [B]: üstte LED alanı. Altında yukarıdan aşağı pil, anahtar, iki kayar anahtar, `MODBUS` ve `MODBUS PLUS` 9 uçlu D-sub yuvaları. Çizim kapağı çıkarılmış gösterir.
  - LED'ler: `Ready`, `Run`, `Bat1 Low`, `Modbus 1`, `Modbus 2`, `Modbus +`, `Error`, `Mem Prt`.
- `display: true` (s. 141-155) [B]: üstte LCD, altında pil, `RESTART` düğmesi, anahtar ve tuşlar. Sol yarıda, sol kenarda alt alta `PC CARD A` ve `PC CARD B`; sağlarında `MODBUS` RJ45, USB-B, `MODBUS PLUS` D-sub; en altta `COM` ve `STS` LED'leriyle Ethernet RJ45. `hsby: true` ise RJ45 yerinde dik fiber bağlantı [biçimi T] ve üstte `Mem. Extract Rdy` LED'i. Sağ yarı düz kapaktır.
  - Tuşların yanındaki iki kırmızı LED'in cihazda yazısı yoktur; çizimde adsızdır.
  - Dik duran D-sub yuvalarında geniş kenar soldadır; RJ45 yuvalarının dili sağa bakar (s. 102, 141) [B].
  - Modbus portu RS-232 veya RS-485 çalışır (s. 141, 155) [B]; port listesinde `rs232` yazar.

## schneider-magelis-xbt

- Ölçü: XBTGT2330 167,5 x 135 x 59,5 (s. 115), XBTGT5330 270,5 x 212,5 x 57 (s. 131), XBTGT7340 395 x 294 x 60 (s. 139), XBTGK2330 220,3 x 265 x 60,3 (s. 143) [B, 35010372].
- Pano kesitleri [B]: GT2330 156 x 123,5; GT5330 259 x 201; GT7340 383,5 x 282,5.
- Gövde: düz ön yüz, sol ve sağ kenarda dar birer şerit, köşeler dik. Ekran ortadadır ve gerçek boyundadır (s. 77, 86, 92, 115, 131, 139) [B].
- Durum LED'i [B]: GT2330'da ekranın sol altında (s. 77); GT5330 ve GT7340'ta sağ kenarın ortasında (s. 131, 139). Yeşil çalışıyor, turuncu veya kırmızı uyarı ve açılış.
- `keys: keypad` (GK2330) [B, s. 96, 143]: dik gövde. Ekran üstte; iki yanında `R1`–`R10`, altında durum LED'i ve `R21`–`R24`; daha aşağıda iki kenarda `F1`–`F10`, her birinin küçük LED'i vardır. Ortada sekiz yuvarlak sistem tuşu, altında iki düğmeli gösterge aygıtı, sağda `7ABC` düzeninde sayı tuşları (s. 54). Tek tek sistem tuşlarının yeri ve hangi `R` ile `F` tuşunun hangi yanda olduğu [T].
- Portlar arkadadır, önden görünmez [T]. GK2330'da CF yuvası, iki seri port, bir Ethernet ve bir USB-A yuvası vardır (s. 97-98, 144) [B]. GT2330, GT5330 ve GT7340'ta da CF yuvası vardır; GT7340'ta mikrofon ve kamera girişi bulunur (s. 78-95) [B].
- Yazı: ekranın sol üstünde ürün kodu (cihazda marka yazar), sağ üstünde `Magelis` [B, yeri].
- XBT N, XBT R ve XBT RT metin panelleri veri dosyasına alınmadı; ölçü ve ekran bilgisi bulunamadı.

## schneider-harmony-gto

- Ölçü: 1310 132 x 106 x 42 (s. 39), 2310 169,5 x 137 x 59,5 (s. 52), 3510 ve 4310 218 x 173 x 60 (s. 67), 5310 272,5 x 214,5 x 57 (s. 81), 6310 315 x 241 x 56 (s. 96) [B, EIO0000001133]. `gto-7-wide` HMIGTO3510 tipidir.
- Pano kesitleri [B]: 1310 118,5 x 92,5; 3510 ve 4310 204,5 x 159,5; 5310 259 x 201; 6310 301,5 x 227,5.
- Gövde: düz ön yüz, sol ve sağ kenarda dar birer şerit, köşeler dik (s. 25-31) [B]. Cihazda ekranın sol üstünde marka yazar; çizimde orada ürün kodu vardır.
- Ekran gerçek boyundadır ve ortadadır; 1310'da 9 mm soldadır (s. 46) [B].
- `function_keys` [B]: `6` (1310) ekranın sağında dik oval alanda `F1`–`F6` (s. 25, 46); `8` (3510) ekranın altında yatay oval alanda `F1`–`F8` (s. 28, 74). Tuş üstündeki yazı [T].
- Durum LED'i ekranın sol altındadır (s. 25-31) [B]; yeşil çalışıyor, turuncu açılış, kırmızı enerji geldi (s. 26).
- Ön USB kapağı standart tipte yoktur [T]. Diğer portlar arkada, yanda ve alttadır.
- 1310'da tek seri port vardır (COM1; s. 26, 42). Öteki tiplerde SD yuvası vardır (s. 27-32, 56) [B, EIO0000001133].

## schneider-harmony-gtu

- Ölçü: HMIDT351 203,6 x 148,6 x 36, HMIDT551 268,5 x 198,5 x 67, HMIDT651 308,5 x 230,5 x 67, HMIDT752 414 x 295 x 69 (s. 49), HMIDT732 397 x 296 x 67 (s. 48) [B, EIO0000001735]. Pano kesitleri: 732 383,5 x 282,5; 752 396 x 277 [B].
- Kutu modülü 188 x 131 x 35 [B]. Ekranın arkasında kalır; ön görünüşte çizilmez, arka görünüşte ortada koyu metal kutu olur.
- `shape: wide` [T]: düz ön yüz, ekran çevresinde eşit kenar, kısa kenarın %9'u. `shape: 4:3` [T]: daha kalın alüminyum görünümlü çerçeve `#8C9093`, kısa kenarın %11'i.
- Durum LED'i ekranın sol altındadır, 351, 551 ve 651'de ekranın sol kenarı hizasında, alttan 11 mm (s. 39-43) [B]; yeşil çalışıyor, turuncu bekleme, kırmızı hata.
- Ön USB kapağı, arkasında USB-A ve mini-B yuvası (s. 39-40, 55, 68) [B]: HMIDT732'de ekranın sağında dik; HMIDT752'de alt şeridin solunda yatık. İkisinde de sağ üstte ışık algılayıcısı, sol altta durum LED'i vardır [B].
- Bazı ekranlarda kablosuz modül göstergesi olabilir [T]; çizilmez.

## schneider-harmony-gtux

- Ölçü: 35X 203,6 x 148,6 x 37, 65X 308 x 230,5 x 68, 75X 408 x 264 x 68 (s. 30) [B, EIO0000003565].
- Pano kesiti: 35X 190 x 135, 65X 295 x 217, 75X 394 x 250 (s. 30) [B].
- Gövde: paslanmaz çelik çerçeve, yuvarlak köşe, ortada ekran; başka bir şey yoktur (s. 24, 25, 30) [B].
- Durum LED'i ön yüzde değil, arkadaki kutu modülünün üstündedir (s. 22) [B]; bu yüzden çizimde yoktur. Önde USB kapağı yoktur [B].

## schneider-harmony-st6

- Ölçü: 6200 134,5 x 108,5 x 43; 6400 208 x 153 x 45; 6500 273 x 203 x 47; 6600 313 x 235 x 50; 6700 412 x 268 x 50 [D]. Pano kesiti: 6200 118,5 x 92,5; 6600 295 x 217 [D].
- Gövde: düz ön yüz, tuş yok, altta 6 mm (6200) veya 10 mm eğik kenar (s. 31-37) [B].
- Ekran geniştir, gerçek boyundadır ve ortadadır [B].
- Durum LED'i ekranın üstünde, solda yatık bir çizgidir (s. 17-19, 31-37) [B]; boyu tipe göre 6,6–22 mm. Yeşil çalışıyor, turuncu açılış, kırmızı hata.
- Portlar arka alttadır [T]: 24 V klemensi, Ethernet, seri, USB. 6200'de bir seri ve bir Ethernet; 6500, 6600 ve 6700'de ikişer tane [B]. Programlama için USB yuvası micro-B'dir (s. 17-20, 27) [B, EIO0000003527]. 6200'ün COM1 portu RS-232C veya RS-485 çalışır [B].
- Yazı: alt kenarda küçük seri adı, 3 mm, gri [T].

## schneider-harmony-stm6

- Ölçü: HMISTM6400 201,2 x 137,2 x 57,7 (s. 35); 6200 140,4 x 101,1 (s. 26), arkasındaki modülle derinliği 53,95 (s. 33) [B, EIO0000004129].
- Gövde: ST6 gibi düz ön yüz, altta eğik kenar yok (s. 33, 35) [B]. Arka modül önden görünmez; yandan bakışta ayrı, yuvarlak bağlantı boynu olan bir kutudur.
- Ekran ortadadır, genişliğin %69'u (6200) veya %77'si (6400) [B]. Durum LED'i ekranın üstünde, solda yatık bir çizgidir (s. 33, 35) [B].
- İki tipte de bir seri port (RS-232C veya RS-485), iki Ethernet, USB-A ve micro-B yuvası vardır (s. 22, 29) [B]; hepsi arka modüldedir.

## schneider-harmony-p6

- Ölçü: 12 inç geniş HMIDM6600WC 308,5 x 230,5 x 30 [D]; HMIDM6700WC 408 x 264 [B, veri föyü s. 1]. Diğerleri tahmin. Pano kesiti: 12 inç 295 x 217, 22 inç 518,5 x 316,5 [B].
- Gövde: cam ön yüzlü, çoklu dokunmatik [D]. Çizim [T]: kenardan kenara siyah cam, çevresinde 1,5 mm ince metal kenar `#9A9EA1`, köşe yarıçapı 4 mm.
- Ekran etkin alanı [T]: 12 inçte genişliğin %85'i, 22 inçte %90'ı; ortalı. Oran 16:10 veya 16:9, çözünürlükten alınır.
- Durum LED'i sol altta, camın altında küçük nokta [B, yönerge kağıdı s. 2]; rengi yeşil, turuncu veya kırmızı. Ön yüzde tuş yoktur. 12 inç XGA `HMIDM6600TM` tipinde ön USB vardır [D]; bu tip listede yoktur.
- Kutu modülü arkada kalır, önden görünmez. Tek başına satılan kutu bilgisayar için ölçü bulunamadı; listeye alınmadı.
