# Schneider Electric çizim notları

Veri dosyası: `library/schneider.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesi, üretici ürün sayfası veya veri föyü kopyası.
- **[D]** Distribütör sayfası.
- **[T]** Tahmin veya genel ürün bilgisi. Bu çalışmada kaynaktan okunmadı.
- Üretici sayfalarının çoğu doğrudan okumayı reddetti (HTTP 403), PDF belgeler de açılmadı. [B] ve [D] bilgileri çoğunlukla arama sonucundaki özet ve alıntılardan geldi. Doğrudan okunan sayfalar: Zelio katalog sayfası, TM221CE40R ürün sayfası ve bir Twido SSS sayfası. Zelio sayfasındaki sayıların hangi ölçü çizgisine ait olduğu yazmıyordu.
- Twido, M340 ve M580 yerleşimi daha sonra üretici kılavuzlarının şekillerinden okundu; ilgili bölümlerde [B] ile yazılıdır. M241 kılavuzundan ölçü ve LED adları okundu.
- **Diğer ailelerde hiçbir bilgi resimden alınmadı.** Orada bütün renk kodları, yüzdeler, yerleşimler ve kapak biçimleri, yanında işaret olmasa da **[T]** sayılır. Çizimden önce gerçek ürün görselleriyle karşılaştırın.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| M200, M221, M241, M251, M262 gövdesi | `#3C3F42` |
| M340 ve M580 modülü | `#4A4E52`; M580 yeni gri tasarım `#6A6E72` |
| Zelio gövdesi | `#D9DAD6`, ön yüz `#4B5054` |
| Twido gövdesi | `#D6D5CC` |
| Premium ve Quantum | `#3A3C3E`; Quantum kapağı `#4A4C4E` |
| Yeşil vurgu | `#3DCD58` |
| Güvenlik işlemcisi kırmızısı | `#C2202B` |
| Klemens | `#2A2C2E`, vida `#B9BCBE` |
| Panel çerçevesi | GTO, GTU, GTUX `#3A3D40`; XBT `#4B4F52`; ST6, STM6 `#2B2D30`; P6 camı `#0F1113` |
| Ekran kapalı, açık | `#14181B`, `#C9D6DF` |
| Yazı | `#E6E8E9`; açık gövdede `#2B2D2F` |
| LED kapalı | `#6B7074` |
| LED yeşil, sarı, kırmızı | `#35C44A`, `#F2B600`, `#E2231A` |
| RJ45 | iç `#15181A`, metal `#B8BCBE` |

## schneider-zelio

- Ölçü: SR2 20 G/Ç 124,6 x 90 x 59,5 [D]; SR3 10 G/Ç 72 x 90 x 59,5 [D]; SR3 26 G/Ç 125 x 90 x 59,5 [D]. SR2 10 ve 12 G/Ç 71,2 mm genişliktedir [D]. RS bu gövde için 107,6 mm yükseklik yazar; bunun açılmış vida kulakları olduğu [T].
- Gövde [T]: açık gri kutu, köşe yarıçapı 2 mm. Ön yüzde üstten ve alttan %17'lik vidalı klemens şeritleri, arada koyu gri orta bölüm.
- Üst şerit: besleme ve girişler. Alt şerit: çıkışlar. Her klemens yaklaşık 5 mm aralıklıdır [T].
- LCD vardır [B]. Yer: x 12–72, y 28–58, zemin `#A9B89A` [T]. Seçili tiplerin hepsinde `display: true`.
- Tuşlar [T]: ekranın altında dört yön tuşu (gri), y 64–74; sağında `Menu/OK` (yeşil) ve `Shift` (beyaz).
- Programlama yuvası [T]: sağ altta küçük kapak, x 78–92, y 62–78. Kapak altında özel konnektör vardır; port listesine yazılmadı.
- `body: modular` ise sağ kenarda genişletme konnektörü kapağı, x 97–100, y 35–65 [T].
- DIN rayı veya geri çekilen vida kulakları ile takılır [B]. Kulaklar kapalı çizilir.
- LED yoktur [T]. Yazı: referans, sağ üstte 2,5 mm harf [T].

## schneider-twido

- Kaynak: Twido Hardware Guide 35011387, 05/2009 (kopya).
- Ölçü [B]: kompakt 10 ve 16 noktalı 80 x 90 x 70, 24 noktalı 95 x 90 x 70, 40 noktalı 157 x 90 x 70. Modüler 20 noktalı HE10 tipi 35,4 x 90 x 70; vidalı 20 noktalı ve 40 noktalı tipler 47,5 x 90 x 70.
- `body: compact`: krem gri kutu [T renk]. Üstte ve altta klemens kapağı, solda menteşeli kapak, sağda LED alanı [B]. Klemens yazıları kılavuzdaki bağlantı çizimlerindendir (35011387, s. 119-122) [B]; vidaların tam yeri [T].
- Sol kapağın arkasında yukarıdan aşağı: seri port 1, analog ayar düğmeleri, seri port 2 yeri [B]. 10 ve 16 noktalı tipte bir düğme vardır; 10 noktalı tipte port 2 yeri yoktur [B]. Çizim kapağı açık gösterir.
- 40DRF: `BAT` LED'i vardır; pil bölümü ve TWDLCAE40DRF Ethernet portu arka yüzdedir [B]. Ethernetli tipte `LAN ACT` ve `LAN ST` LED'leri vardır [B].
- `body: modular`: solda ayar düğmesi, analog giriş, seri port 1, kartuş kapakları ve 24 V klemensi; sağda LED alanı ve giriş çıkış blokları [B]. `terminals`: `he10` veya `screw`; `blocks`: blok sayısı. Vidalı bloktaki uç sayısı yaklaşıktır [T].

## schneider-m200

- Ölçü: TM200C24R 130 x 90 x 70 [B]. 16 noktalı 90 mm ve 32, 40 noktalı 175 mm genişlik [T].
- Gövde [T]: M221 kompakt gövdesine benzer koyu gri kutu. Üst %20 giriş klemensi, alt %20 besleme ve çıkış klemensi.
- LED alanı [T]: x 40–80, y 30–48. `PWR` yeşil, `RUN` yeşil, `ERR` kırmızı, `SL` yeşil; Ethernetli tipte `ETH`. Altında giriş ve çıkış numaraları.
- Portlar: USB, izole olmayan seri hat ve Ethernet [B]. Yer [T]: hepsi solda. USB mini-B x 5–11, y 28–36, kapak altında; RJ45 seri x 5–16, y 40–56; RJ45 Ethernet x 5–16, y 58–74.
- Çalıştır/durdur anahtarı solda, seri portun sağında [T].
- Yazı: `M200` sol üstte 4 mm, referans sağ altta 2,5 mm [T].

## schneider-m221

- Ölçü: 16 noktalı kompakt 95 x 90 x 70 [D], 24 noktalı 110 x 90 x 70 [B, üretici grubu sayfası], 40 noktalı 160 x 90 x 70 [B]. TM221C16T, TM221C40R ve TM221CE40T veri föyünden okundu; föyü okunmayan tiplerde aynı gövdeli tipin değeri yazıldı. Kitap tipi 70 x 90 x 70 [B ve D].
- Gövdede SD yuvası, USB, Ethernet, seri hat, çalıştır/durdur anahtarı ve kartuş yuvası bulunur [B]. Yerleri aşağıda [T].
- `body: compact` [T]: koyu gri kutu; üst %19 giriş klemensi, alt %19 besleme ve çıkış klemensi, ikisi de sökülebilir ve vidalı.
  - Sol sütun, x 3–22: üstte SD yuvası y 24–30; mini USB y 33–39; çalıştır/durdur anahtarı y 42–48; en altta RJ45 portlar y 52–76. Solda `SL1`, sağında Ethernetli tipte `ETH`, diğerlerinde ikinci seri port `SL2` [B, TM221C16T ve TM221C40R veri föyleri; yer T].
  - Kartuş yuvası, düz kapaklı: 16 ve 24 noktalı tipte bir, 40 noktalı tipte iki tane (`cartridges`). Birincisi x 30–52, y 50–76; ikincisi hemen sağında. Her kapak yaklaşık 35 mm.
  - LED alanı x 30–92, y 26–44.
- `body: book` [T]: dikey dar gövde. Üst %25 kontrol alanı, altında iki giriş çıkış bloğu yan yana. `terminals: screw` ise iki sökülebilir klemens sütunu, x 8–46 ve x 54–92, y 45–95. `terminals: he10` ise aynı yerde 20 uçlu iki dikey konnektör, açık gri `#B9BCBE`, yanlarda mandal. Portlar gövdenin altına bakar, önden yalnızca kapakları görünür.
- LED'ler [B, TM221M16R veri föyü]: `PWR` yeşil, `RUN` yeşil, `ERR` kırmızı, `SD` yeşil, `BAT` kırmızı, `SL1` yeşil, `SL2` yeşil; her giriş ve çıkış için bir yeşil LED. Ethernetli tipte `SL` yeşil, `ACT` yeşil, `Link` sarı [B]. Sıra yukarıdaki gibidir, satırlara dağılımı [T].
- Yazı: `M221` sol üstte 4 mm, referans sağ altta 2,5 mm [T].

## schneider-m241

- Ölçü: 24 noktalı 150 x 90 x 95, 40 noktalı 190 x 90 x 95 [D]. Donanım kılavuzu EIO0000003083 genişlikleri doğrular; yüksekliği ray mandalıyla 94,5 mm, derinliği 87,5 mm verir [B].
- Önde bulunan parçalar [B, yardım sayfası]: çalıştır/durdur anahtarı, SD yuvası, pil yuvası, kartuş yuvası, giriş ve çıkış LED'leri, CANopen sonlandırma anahtarı, 24 V DC besleme, sağda TM3/TM2 ve solda TM4 veri yolu konnektörleri, koruyucu kapak, durum LED'leri. Yan taraf bilgisi [T].
- Yerleşim [T]: üst %20 giriş klemensi, alt %20 çıkış klemensi, ortası düz yüz.
  - Sol sütun x 3–18: SD yuvası y 24–30, pil kapağı y 33–42, çalıştır/durdur anahtarı y 45–51. Mini USB x 3–9, y 54–60, kapaklı.
  - Port sırası y 58–78, soldan sağa: `SL1` RJ45 x 20–28, `ETH` RJ45 x 30–38, `CAN` 5 uçlu klemens x 40–50. `SL2` alt klemens şeridinin solunda vidalı uçtur.
  - Kartuş kapağı x 55–78, y 48–78; 40 noktalı tipte ikinci kapak sağında (`cartridges`).
- LED'ler [B]: `PWR`, `RUN`, `ERR`, `I/O`, `SD`, `BAT`, `SL1`, `SL2`, `TM4`, `ETH`, `CAN R`, `CAN E`. TM4 ve CAN adları üretici tablosunda geçer. Renkler [T]: PWR, RUN, SD, SL1, SL2, ETH, CAN R yeşil; ERR, I/O, BAT, TM4, CAN E kırmızı. CAN LED'leri yalnızca CEC tipinde.
- Giriş ve çıkış LED'leri yeşildir, girişler 24 noktalıda 0–13 numaralıdır [B]. Yer [T]: girişler y 24–32, çıkışlar y 80 üstünde tek sıra; durum LED'leri x 20–50, y 34–50, iki satır.
- Yazı: `M241` sol üstte 4 mm [T].

## schneider-m251

- Ölçü: 54 x 90 x 95 [D]. Aynı sayfa derinlikte kendi içinde çelişir. Yükseklik gerçekte 100 mm olabilir [T]; M262 için 100 mm okunmuştur.
- TM251MESC: iki portlu Ethernet anahtarı ve 9 uçlu D-sub CANopen [B]. TM251MESE: iki ayrı Ethernet [B].
- Yerleşim [T]: dar dik gövde. Üst sağda iki sütun durum LED'i, x 45–95, y 6–26. Üst solda SD yuvası x 6–38, y 6–12 ve çalıştır/durdur anahtarı y 16–22; mini USB kapağı y 25–31.
- Port sütunu [T]: `Ethernet 1` çift RJ45 yan yana x 10–80, y 34–50. Altında `second: ethernet` ise tek RJ45, `second: canopen` ise 9 uçlu erkek D-sub, y 53–68. Seri RJ45 y 71–84. En altta 3 uçlu 24 V klemensi y 87–97.
- LED adları [T]: `PWR`, `RUN`, `ERR`, `I/O`, `SD`, `BAT`, `SL`, `ETH.1`; MESE'de `ETH.2`, MESC'de `CAN R` ve `CAN E`. Renkler M241 ile aynı.

## schneider-m262

- Ölçü: 125 x 100 x 90 [D], TM262L20MESE8T için. Diğerleri aynı gövde kabul edildi [T].
- Üretici sayfası numaralı parça listesinde hızlı giriş ve hızlı çıkış LED'lerini (6 numara) ve durum LED'lerini (14 numara) ayrı verir [B]. Kesin yerler okunmadı.
- Yerleşim [T]: üstte solda giriş, sağda çıkış yaylı klemensi, y 3–20; hemen altında LED sıraları, girişler `I0–I3`, çıkışlar `Q0–Q3`, yeşil. Ortada x 40–60, y 28–52 durum LED bloğu.
- Portlar [T], alt yarı: `Ethernet 1` x 8–20, y 58–76; `Ethernet 2` çift RJ45 x 24–50, y 58–76; seri RJ45 x 56–68. `motion: true` ise Ethernet 1 altında `Sercos` yazısı vardır ve gövdede ince yeşil şerit çizilir. TM262M tiplerinde ayrıca enkoder konnektörü x 74–94, y 56–80.
- Sol üstte SD yuvası, mini USB ve çalıştır/durdur anahtarı kapak altında x 5–30, y 26–50 [T].
- LED adları [T]: `PWR`, `RUN`, `ERR`, `I/O`, `SD`, `FSP`, `MS`, `NS`, `SL`, `ETH1`, `ETH2`; `motion` ise `S3`. MS ve NS yeşil veya kırmızı, FSP kırmızı, S3 yeşil.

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

- Ölçü: hepsi tahmindir. TSXP57153M tek, TSXP57203M çift genişliklidir [B, ürün adı]. Unity tiplerinin çift genişlikli olduğu [T].
- Gövde [T]: koyu gri dik modül, üstte yuvarlatılmış LED penceresi, y 4–18.
- LED'ler [T]: `RUN` yeşil, `ERR` kırmızı, `I/O` kırmızı, `TER` sarı, `FIP` sarı yalnızca `fipio: true` ise.
- Portlar [T]: `TER` ve `AUX` 8 uçlu mini-DIN, x 15–45, y 26–38 ve y 42–54. Çift genişlikte sağ yarıda Ethernet RJ45 y 30–42. Fipio için 9 uçlu D-sub, y 58–74, sağ yarı.
- PCMCIA kart yuvaları [T]: altta dikey yarıklar, y 58–94; tek genişlikte bir, çift genişlikte iki tane.
- Sıfırlama düğmesi, LED'lerin altında kalem ucu deliği [T].

## schneider-quantum

- Ölçü: tek yuvalı modül 40,34 x 250 x 103,85 [B, modül ailesi için]. Çift yuvalı işlemciler iki kat genişlik alındı [T].
- `display: false` [T]: ince uzun modül. Üst %15 LED alanı: `Ready`, `Run`, `Bat Low`, `Modbus`, `Modbus+`, `Mem Prt`, `Error A`; yeşil, uyarılar kırmızı. Altında menteşeli tam boy kapak, y 18–95; kapak altında D-sub 9 portlar ve kayar anahtarlar.
- `display: true` [T]: çift genişlikte modül. Üstte yukarı açılan kapak; arkasında 2 satır LCD x 12–88, y 14–24 ve beş tuşlu tuş takımı y 27–42 ile kilit. Alt yarıda portlar: mini-DIN Modbus/RS232 y 55–62, USB y 66–70, RJ45 Ethernet y 74–82. `hsby: true` ise RJ45 yerine fiber konnektör. PCMCIA yarıkları sağ yarıda y 55–92.
- Yazı: `140 CPU 651 50` üst kenarda 4 mm [T].

## schneider-magelis-xbt

- Ölçü: XBTGT5330 270,5 x 212,5 x 57 [D]. Diğerleri pano kesiti veya ekran boyundan tahmindir.
- Pano kesitleri [B]: GT2330 156 x 123,5; GT5330 259 x 201; GT7340 383,5 x 282,5.
- Gövde [T]: koyu gri düz çerçeve, köşe yarıçapı 4 mm. Ekran ortadadır; genişliğin %75–80'ini, yüksekliğin %73–78'ini kaplar, hafif yukarı kaymıştır.
- Durum LED'i [T]: ön yüzde sağ altta tek küçük LED, yeşil çalışıyor, turuncu veya kırmızı hata.
- `keys: keypad` (GK2330) [T]: dik gövde. Ekran üst yarıda, y 8–50; iki yanında dikey dizilmiş işlev tuşları; altında `F` tuş sırası, sonra yön tuşları solda, sayı tuşları sağda, y 56–94. Tuşlar `#D9DBDC`.
- Portlar arkadadır, önden görünmez [T]. GK2330'da CF yuvası, iki seri port ve bir Ethernet vardır [D].
- Yazı: marka yazısı yerine model adı alt kenar ortasında 3 mm [T].
- XBT N, XBT R ve XBT RT metin panelleri veri dosyasına alınmadı; ölçü ve ekran bilgisi bulunamadı.

## schneider-harmony-gto

- Ölçü: 1310 132 x 106 x 42, 2310 169,5 x 137 x 59,5, 5310 272,5 x 214,5 x 57 [D]. 7 ve 7,5 inç için 218 x 173 x 60 [B, modele bağlanması çıkarım].
- Pano kesitleri [B]: 1310 118,5 x 92,5; 4310 204,5 x 159,5; 5310 259 x 201; 6310 301,5 x 227,5.
- Gövde [T]: koyu gri plastik çerçeve, köşe yarıçapı 5 mm, ince iç kenar çizgisi. Çerçeve kalınlığı kısa kenarın yaklaşık %10'u, alt kenarda %14.
- Ekran en boy oranı çözünürlükten alınır: 4:3; 7 inç geniş tipte 5:3 [T]. Ekran yatayda ortalı.
- `function_keys` [B: 6 ve 8 tuşlu tipler vardır; T: hangi tipte]: ekranın altında tek sıra, dikdörtgen gri tuşlar, `F1`–`F8` veya `R1`–`R8`. Tuş sırası y 84–94.
- Durum LED'i [T]: alt kenarın sağında, yeşil veya turuncu.
- Ön USB kapağı standart tipte yoktur [T]. Diğer portlar arkada ve alttadır.

## schneider-harmony-gtu

- Ölçü: HMIDT732 397 x 296 x 67 [D]. Diğerleri tahmindir. Pano kesitleri: 732 383,5 x 282,5; 752 396 x 277 [B].
- Kutu modülü 188 x 131 x 35 [B]. Ekranın arkasında kalır; ön görünüşte çizilmez, arka görünüşte ortada koyu metal kutu olur.
- `shape: wide` [T]: düz ön yüz, ekran çevresinde eşit kenar, kısa kenarın %9'u. `shape: 4:3` [T]: daha kalın alüminyum görünümlü çerçeve `#8C9093`, kısa kenarın %11'i.
- Durum LED'i [T]: sol alt köşede, yeşil çalışıyor, turuncu bekleme, kırmızı hata. 15 inç tiplerde sağ altta ön USB kapağı 14 x 20 mm [T].
- Bazı ekranlarda kablosuz modül göstergesi olabilir [T]; çizilmez.

## schneider-harmony-gtux

- Ölçü: 35X 203,6 x 148,6 x 37 ve 65X 308 x 230,5 x 68 [B]. 75X tahmin.
- Pano kesiti: 35X 190 x 135, 65X 295 x 217 [B]. Aynı arama özetinde geçen 394 x 250 mm'nin 75X'e ait olduğu [T].
- Gövde [T]: GTU geniş ekranla aynı düzen, daha koyu mat çerçeve `#2C2F32`, köşe yarıçapı 6 mm. Dış ortam için ışık algılayıcı penceresi üst kenar ortasında 3 mm daire.
- Durum LED'i sol alt köşede [T]. Önde USB kapağı yoktur [T].

## schneider-harmony-st6

- Ölçü: 6200 134,5 x 108,5 x 43; 6400 208 x 153 x 45; 6500 273 x 203 x 47; 6600 313 x 235 x 50; 6700 412 x 268 x 50 [D]. Pano kesiti: 6200 118,5 x 92,5; 6600 295 x 217 [D].
- Gövde [T]: tek parça siyaha yakın düz çerçeve, köşe yarıçapı 5 mm, tuş yok.
- Ekran geniştir [B]. Etkin alan [T]: genişliğin %74–86'sı; büyük ekranda oran artar. Yatayda ortalı, dikeyde ortadan 1–2 mm yukarıda.
- Durum LED'i [T]: alt kenarda sağda 2 mm nokta; yeşil çalışıyor, turuncu açılış, kırmızı hata.
- Portlar arka alttadır [T]: 24 V klemensi, Ethernet, seri, USB. 6200'de bir seri ve bir Ethernet; 6500, 6600 ve 6700'de ikişer tane [B].
- Yazı: alt kenarda küçük seri adı, 3 mm, gri [T].

## schneider-harmony-stm6

- Ölçü: HMISTM6400 201,2 x 137,2 x 57,7 [D]; 6200 tahmin.
- Gövde [T]: ST6 ile aynı görünüm, daha ince kenar. Arka modül önden görünmez; yandan bakışta ayrı, yuvarlak bağlantı boynu olan bir kutudur.
- Ekran etkin alanı genişliğin %77'si, ortalı [T]. Durum LED'i alt kenarda sağda [T].
- 6400'de bir seri port, iki Ethernet, USB ana ve cihaz portu vardır [B]; hepsi arka modüldedir.

## schneider-harmony-p6

- Ölçü: 12 inç geniş HMIDM6600WC 308,5 x 230,5 x 30 [D]. Diğerleri tahmin. Pano kesiti: 12 inç 295 x 217, 22 inç 518,5 x 316,5 [B].
- Gövde: cam ön yüzlü, çoklu dokunmatik [D]. Çizim [T]: kenardan kenara siyah cam, çevresinde 1,5 mm ince metal kenar `#9A9EA1`, köşe yarıçapı 4 mm.
- Ekran etkin alanı [T]: 12 inçte genişliğin %85'i, 22 inçte %90'ı; ortalı. Oran 16:10 veya 16:9, çözünürlükten alınır.
- Durum LED'i [T]: alt kenar ortasında camın altında küçük nokta, beyaz veya yeşil. Ön yüzde tuş yoktur. 12 inç XGA `HMIDM6600TM` tipinde ön USB vardır [D]; bu tip listede yoktur.
- Kutu modülü arkada kalır, önden görünmez. Tek başına satılan kutu bilgisayar için ölçü bulunamadı; listeye alınmadı.
