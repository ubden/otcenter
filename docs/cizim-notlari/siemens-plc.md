# Siemens PLC çizim notları

Veri dosyası: `library/siemens-plc.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesinde veya veri sayfasında geçer. Belgelerin çoğu PDF olduğu için tamamı açılamadı; bilgi arama sonucundaki alıntıdan veya `docs.tia.siemens.cloud` sayfasından okundu.
- **[D]** Distribütör sayfasında geçer.
- **[T]** Tahmin veya genel ürün bilgisi. Bu çalışmada kaynaktan okunmadı.
- **[Ş]** Kılavuzdaki şekilden veya ürün broşüründeki resimden ölçüldü; şekil numarası yanında yazar. Resim kopyalanmaz, yalnızca yer ve sıra okunur.
- Renk kodları ve yüzdeler **[T]** sayılır.

Koordinatlar gövdenin sol üst köşesinden verilir: x sağa, y aşağı. S7-300, S7-400 ve S7-1200 bölümlerinde yüzde, ötekilerde milimetredir. Logo çizilmez; üretici adı düz yazıyla da eklenmez.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| Koyu gövde (S7-1200) | `#3A3F44` |
| Arduvaz gövde (S7-1500, ET 200SP) | `#56616B`, öne çıkan parça `#626E79`, geride kalan `#434C55` |
| S7-200 SMART gövdesi | `#3B444A`, orta bant `#48525A` |
| Açık gövde (S7-300, S7-400, S7-200) | `#5B6166` gövde, `#C9CDCF` açık parçalar |
| LOGO! 8 gövdesi | `#6A7883`, orta yüz `#75848F` |
| LOGO! 9 gövdesi | `#43525E`, orta yüz `#4B5B68` |
| Petrol rengi vurgu | `#009999` |
| Açık yazı şeridi | `#D7DBDC` |
| LED kapalı | `#6B7074` |
| LED yeşil, sarı, kırmızı | `#35C44A`, `#F2B600`, `#E2231A` |
| RJ45 içi | `#15181A`, metal çerçeve `#B8BCBE` |
| PROFIBUS D-sub 9 | `#A9AEB1` metal kabuk, `#1E2022` iç |

## siemens-logo-8

- Ölçü: ekransız tip 71,5 x 90 x 58 mm [B]. Ekranlı tip için derinlik 60 mm yazıldı; iki arama sonucu birbirini tutmadığı için onaysız.
- Kaynak: ürün bilgisi A5E46830268-AA, sayfa 1 [Ş]. DIN ray dört modül genişliğindedir [B].
- Üst klemens `X10` [Ş]: y 8'de 11 yer, aralık 5,06 mm. 230 V tipinde `L1 N I1–I4`, bir boş yer, `I5–I8`; 12/24 V tiplerinde `L+ M I1–I8`, boş yer sağdadır.
- Orta yüz [Ş]: y 23–67. Solda parlak siyah ekran alanı (x 0–42), içinde `LOGO!` yazısı ve ekran. Sağda kart kapağı `X50` (x 44–66, y 24–32), altında üçgen biçimli dört yön tuşu, `ESC` ve yeşil `OK`.
- `LAN` lambası ekran alanının sol alt köşesindedir [Ş]; yeşil bağlantı, turuncu veri, sönük bağlantı yok [B].
- Alt basamak [Ş]: MAC adresi, çıkış yazısı, işlevsel toprak vidası (43,4; 70,9), `X1 P1 IE(LAN)` ve aşağı ok. Ağ soketi ön yüzde değil, altta sağdadır.
- Alt klemens `X11` [Ş]: `Q1` … `Q4`, her biri iki vida ve aralarında kontak işareti.
- Ekransız tip (`display: false`) [Ş, sistem kılavuzu 07/2022, sayfa 353]: ekran ve tuş yoktur, kart kapağı aynı yerdedir. `RUN/STOP` lambası solda (5,6; 36,6); RUN yeşil, STOP kırmızı [B, sayfa 354]. Sipariş numarası ve çıkış yazısı sağ alttadır.

## siemens-logo-9

- Ölçü: bütün tipler 71,5 x 90 x 58 mm; Siemens veri föylerinden okundu [B].
- Kaynak: sistem kılavuzu 04/2026, sayfa 17, 46, 50 ve 314 [Ş]. Şekiller düz önden çizilidir. Getting Started 07/2026 sayfa 4 perspektiftir; oradan yalnızca 12/24RCE'nin boş yeri ve analog giriş yazıları okundu.
- Yerleşim [Ş]: üstte `X/10`, altta `X/11` klemens şeridi; vida sıraları y 7,5 ve 82,1. Orta yüz y 22,8–67,5; ekran alanı solda, `LOGO!` yazısı sol kenarda diktir. Ekran 2,4 inç renkli dokunmatik, 320 x 240 [B]; tuş yoktur.
- Sağ sütun [Ş]: üstü çentikli dik kapak (x 62,6, y 23, 34,8 yüksek), altında tip yazısı, `LAN` yazısı ve lambası (66,3; 66).
- Alt basamak [Ş]: MAC adresi çerçevesi, `X1 P1 IE(LAN)` ve aşağı ok (x 50,8; soket alttadır), sağda toprak vidası (66,2; 71,6).
- micro SD yuvası bu kapağın arkasındadır [B, sistem kılavuzu sayfa 17 ve 115; veri föyü 6ED1052-2MD08-0BA3, sayfa 1]. Kapak kapalı çizilir; alt ucunda kart işareti, onun altında tırnak yeri vardır [Ş, sayfa 17]. Kapak, çizimde kart yuvasının parçasıdır (`card`), LOGO! 8'deki gibi. Kapağın altında, yuvanın yanında kısa bir yazı daha vardır [Ş, sayfa 115] ama okunamadı; bu yüzden çizilmez.
- Toprak vidası çizimde kendi klemens parçasıdır ve rölelerden sonra gelir; LOGO! 8'de de böyledir.
- Üst klemens on bir yerdir, aralık 5,06 mm. Boş yer 12/24RCE'de sağda, 230 V tiplerinde yedinci sıradadır [Ş].
- Ekransız tip belgede LOGO! Pure adıyla geçer [B]. `RUN/STOP` lambasının yeri [T].

## siemens-s7-200

- Ölçü: 221 ve 222 90; 224 120,5; 224XP 140; 226 196 mm genişlik, hepsi 80 x 62 mm [B, sistem kılavuzu 08/2008, çizelge A-3, sayfa 396]. Seçim tablosu 226 için 190 mm yazar. Giriş ve çıkış sayıları aynı çizelgededir: 6/4, 8/6, 14/10, 14/10, 24/16.
- Kaynak: aynı kılavuz, şekil 1-1, sayfa 2 [Ş]. Şekil paralel izdüşümdür; yerler 90 mm genişliğe göre ölçüldü. Renkler [T].
- Sol sütun x 0–19 [Ş]: durum lambaları (5,5; 17,3 / 21 / 24,7), altında takılabilir kartuşun yeri (y 28–41), y 41'den sonra daha alçak basamakta dik D-sub 9 (10; 61). Beşli sıra soldadır, 1 numaralı uç üsttedir [B, çizelge 7-7, sayfa 223]; S7-200 SMART ve S7-1500'de tam tersidir.
- Sağdaki yüksek parça [Ş]: üst kapak y 1–17, alt kapak y 63–79. Üst kapağın altında çıkış ve besleme klemensleri, alt kapağın altında giriş klemensleri ve sensör beslemesi [B, şekil A-3 ile A-6].
- Her CPU iki tipte satılır: DC/DC/DC ve AC/DC/Relay [B, çizelge A-3]. Üst şeridin klemens sırası iki tipte farklıdır, yeri aynıdır; kapak kapalı çizildiği için ön yüz iki tipte aynıdır. Kitaplıkta tek model ikisini de anlatır, sıralar `technical` dosyasında tipe göre ayrıdır.
- Durum LED'leri [B]: `SF/DIAG`, `RUN`, `STOP`. SF kırmızı, DIAG sarı, RUN yeşil, STOP sarı [T].
- Giriş ve çıkış LED'leri [Ş]: biri üst kapağın altında (y 20,3), biri alt kapağın üstünde (y 59,6), aralık 3,36 mm. Üst sıranın çıkış, alt sıranın giriş olduğu klemenslerin yerinden çıkarıldı; sekizden çok lambanın dizilişi [T].
- Sağdaki küçük kapak (31 mm geniş, y 25–55) kapalı çizilir; arkasında kip anahtarı, analog ayar potansiyometresi ve genişleme bağlantısı vardır [Ş]. Tip adı kapağın hemen üstündedir [Ş, şekil 2-1, sayfa 8].
- 224XP ve 226 iki portludur [B]; portların önde nasıl durduğunu gösteren şekil yok. Her port için bir sütun çizilir [T]: 224XP, 224'ten tam bir sütun (19,5 mm) geniştir.
- 224XP (`analog: true`): altı uçlu analog klemens, sırayla `M I V M A+ B+` [B, şekil A-5, sayfa 403]. Bağlantı şeması onu çıkış klemensinin solunda gösterir; bu yüzden sol üstte çizilir, kesin yeri [T].

## siemens-s7-200-smart

- Ölçü: SR20 ve CR20s 90, SR30 110, ST40 125, ST60 175 mm genişlik; hepsi 100 x 81 mm [B].
- Kaynak: ürün broşürü 09/2020, sayfa 2 ve 7 (resim), sayfa 6 (ön yüz krokileri), sayfa 30, 31 ve 36 (gövde çizgili bağlantı şemaları) [Ş]. Alt ve üst kapak açık çizilir; klemensler, ağ soketi ve kart yuvası başka türlü görülmez. Eğik duran raf ve ağ soketi düz açılmış çizilir; bu yüzden giriş yazıları gerçekte olduğundan yaklaşık 8 mm aşağıdadır.
- Klemensler [Ş]: aralık 4 mm. Üstte `X10` ve `X11` (y 9), altta `X12` ve varsa `X13` (y 91). Uç sayıları ve yazıları bağlantı şemalarından [B]. Yerler çizimde genişliğe göre `SMART_STRIPS` tablosundadır.
- Ethernet [Ş]: `X10` klemensinin altında solda, kablo yukarıdan girer. Altında MAC adresi, `LINK` ve `Rx/Tx` lambaları.
- Orta bant y 37–67 öne çıkar [Ş]. `RUN`, `STOP`, `ERROR` lambaları bandın sol üst kenarındadır, yazıları diktir.
- Sinyal kartı yerinin kapağı x 26–61, y 29–77 [Ş]; altında havalandırma yarıkları vardır. CR20s'de kart takılamaz [B] ama kapak gövdede durur [Ş].
- Giriş lambaları bandın üst kenarında, çıkış lambaları alt kenarında; sekizli öbekler, aralık 2,5 mm, öbek arası 25 mm. Öbek adı son lambanın sağındadır [Ş]. SR20'de tek üst sıra (8 + 4), SR30'da üstte `DIa`, altta `DIb` ve `DIc`; ST40'ta üstte iki, altta bir öbek; çıkışlar hep tek sıradır [Ş, sayfa 6 ve 7]. ST60'ta öbeklerin yeri krokiden, resimden değil.
- RS-485 `X20` sol altta dik D-sub 9; beşli sıra sağdadır [Ş]. micro SD yuvası `X50` sağ altta [Ş, sayfa 7].
- CR20s [B, broşür sayfa 34]: 12 giriş, 8 röle çıkışı, bir seri port; Ethernet, bellek kartı ve sinyal kartı yoktur. Kart yuvasının açıklığı gövdede durur ama arkası boştur [Ş, sayfa 36]; parça olarak sayılmaz.

## siemens-s7-300

- Kaynak: CPU 31xC ve CPU 31x Technical specifications 03/2011; F tipleri için veri föyleri. Yerleşim bu kılavuzun şekillerinden okundu [B]; yüzdeler çizim için yaklaşıktır [T].
- Ölçü [B]: 312, 314, 315, 317 40 mm; 319 120 mm; kompakt tipler 80 veya 120 mm genişlik. Hepsi 125 mm yüksek, 130 mm derin. Her tipin ölçüsü `size` alanındadır.
- LED sütunu solda üst üstedir; olmayan LED'in yeri boş kalır [B]. Sıra `drawing.params.leds` içindedir.
- Bellek kartı yuvası LED'lerin sağında diktir, yanında çıkarma düğmesi vardır; kip sürgüsü onun altındadır [B].
- D-sub 9 yuvaları diktir. PN tipinde iki RJ45 bir şeritte yan yanadır [B].
- Kompakt tipler: `blocks` parametresi sağdaki ön bağlantı bölümlerinin yazılarını verir.
- F tipleri: 319F kapağında sarı etiket şeridi vardır (`failsafe`) [B, veri föyü resmi]. 315F ve 317F resimlerinde sarı parça görülmedi; yalnızca yazı değişir.

## siemens-s7-400

- Kaynak: S7-400 CPU Specifications 03/2023 ve S7-400H System Manual 07/2014. Yerleşim şekillerden okundu [B]; yüzdeler yaklaşıktır [T].
- Ölçü [B]: tipe göre 25 veya 50 mm genişlik, 290 mm yükseklik, 219 mm derinlik. 414-3 PN/DP ve 417-4 de bu kılavuzdan okundu.
- LED adları LED'in solundadır [B]. Adlar `drawing.params.leds` içindedir.
- Altında bellek kartı yuvası, kip sürgüsü ve portlar gelir. `modules` değeri kadar arayüz modülü yuvası (IF) vardır [B].
- H tipleri (`redundant`): sağda ikinci LED sütunu bulunur; yuvalarda fiber eşitleme modülleri vardır [B].
- Alt kenarda `EXT. BATT.` jakı vardır [B].
- F tiplerinin resmi görülmedi; yalnızca yazı değişir.
- Güç kaynağı ve rack çizilmez.

## siemens-s7-1200

- Ölçü [B]: 1211C ve 1212C 90; 1214C 110; 1215C 130; 1217C 150 mm genişlik. Hepsi 100 mm yüksek, 75 mm derin.
- Parçalar [B]: güç klemensi, üst kapak altında bellek kartı yuvası, kapakların arkasında sökülebilir klemensler, giriş ve çıkış LED'leri, altta bir veya iki PROFINET portu.
- Gövde [T]: koyu gri. Üst kapak y 0–22, alt kapak y 78–100. Orta yüz y 22–78, biraz açık ton.
- Sinyal kartı yuvası: ortada; kart 38 x 62 mm [B]. Çizimde yatay merkezde, y 24–76 [T].
- CPU LED'leri [T]: solda, y 28–44, üst üste `RUN/STOP`, `ERROR`, `MAINT`. RUN yeşil, STOP sarı, ERROR kırmızı, MAINT sarı.
- Giriş LED'leri üst kapağın hemen altında `DIa`, `DIb`; çıkış LED'leri alt kapağın hemen üstünde `DQa`, `DQb`; yeşil [T].
- PROFINET: alt yüzdedir ve önden görünmez [B]. Önden yalnızca alt kapağın solunda `X1 P1` yazısı çizilir [T]. Port LED'leri alt kapak açılınca görünür [B].
- `analogOut: true` ise analog klemens bölümünde `AQ` da bulunur [T].
- Yazı [T]: `CPU 1214C` ve `DC/DC/DC` sağ altta, y 70–76, yaklaşık 2,5 mm harf.
- F tipleri (1212FC, 1214FC, 1215FC): orta bandın solunda ve sağında sarı şerit vardır [B, veri föyü resmi]. Ölçü standart tiple aynıdır [B].

## siemens-s7-1200-g2

- Ölçü [B]: 1212C ve 1212FC 70 x 125 x 100; 1214C ve 1214FC 80 x 125 x 100 mm.
- Parçalar [B]: üst yüzde iki PROFINET portu; ön kapağın arkasında bellek kartı yuvası ve sökülebilir giriş klemensi; CPU LED'leri; giriş ve çıkış LED'leri; genişleme kartı; alt kapak arkasında çıkış klemensi ve güç klemensi.
- PROFINET portları üst kenardadır, önden yalnızca konumları belli edilir. Port LED'leri de üstten görünür [B].
- Genişleme kartı yuvası: 1212 tiplerinde 1, 1214 tiplerinde 2; kart önden 15 x 62 mm [B]. `boards` değeri sayıyı verir. Yer [T]: sağ yarıda dikey, y 30–80.
- CPU LED'leri [B]: `STOP/RUN` sarı veya yeşil, `ERROR` kırmızı, `MAINT` sarı. Yer: solda, y 28–40 [T].
- Giriş ve çıkış LED'leri yeşildir [B]. Giriş sırası kapağın altında, çıkış sırası alt kapağın üstünde [T].
- Kapaklar [T]: üst kapak y 4–26, alt kapak y 80–98.
- CPU'da NFC etiketi vardır [B]; ön yüzde küçük NFC işareti konur [T].
- `failsafe: true` ise model adı alanı sarı şerit alır [T].

## siemens-s7-1500

- Ölçü: 1511-1 ve 1513-1 35, 1511C-1 85, 1512C-1 110, 1516-3 70, 1517-3 PN/DP 175 mm genişlik; hepsi 147 x 129 mm [B]. 1511F, 1511T, 1513F 35; 1515 tipleri ve 1516F 70; 1516T, 1517F, 1517T, 1518, 1518F ve 1518-3 PN 175 mm. Bütün değerler Siemens veri föyünden, sipariş numarasıyla okundu [B].
- Ön yüz kapaklar kapalı çizilir. Lambalar, ekran ve tuşlar görünür; ağ soketi, kart yuvası ve 24 V klemensi ön yüzde yoktur [B].
- Lambalar [Ş]: üst kenarda y 4,5, sırayla `RUN/STOP`, `ERROR`, `MAINT`. Gövdede adları basılı değildir; ad yalnızca çizimin verisindedir.
- 35 mm [Ş, 1511-1 kılavuzu sayfa 29–30]: siyah alan y 12–67, içinde dik ekran; tuş alanı y 76–116. 70 mm [Ş, 1515-2 şekil 2-5, 1516-3 sayfa 29]: ekran ve tuşlar solda 51 mm'de, sağda düz kapak.
- 175 mm [Ş, 1517-3 sayfa 26]: ekran ve tuşlar solda 70 mm'de, ortada düz kapak, sağda 35 mm parça.
- Altta (35 ve 70 mm) [B]: SD kart yuvası, RJ45'ler ve `X80`. Kapağın arkasında yalnızca STOP ve RUN düğmeleri vardır.
- 175 mm tiplerde RJ45'ler alta bakar; kart yuvası sol üstte, kip anahtarı ekranın sağında, `X80` sol altta kapak arkasındadır [B].
- PROFIBUS dik durur: 1516-3'te sağdaki kapağın arkasında (58,9; 77,2), 175 mm tiplerde sağ kenarda (164; 87,7) [Ş]. İkisinde de beşli sıra sağdadır [Ş, 1516-3 şekil 3-4, sayfa 29; 1517-3 şekil 3-4, sayfa 26].
- 175 mm tiplerde kip anahtarı dik durur: üstte `RUN`, ortada `STOP`, altta `MRES` [Ş, 1517-3 sayfa 26].
- 1511C ve 1512C (`onboardIo: true`): solda 35 mm CPU, sağda 25 mm genişliğinde kapaklar. 1511C'de `X10`, `X11` [B, sayfa 38]; 1512C'de `X10`, `X11`, `X12` [B, sayfa 41]. Yazılar `blocks` ile verilir. Her kapakta iki yanda lamba sütunu, ortada etiket şeridi [Ş, 7-2 ve 7-3].
- 1516T-3 ve 1518-3 PN için kendi şekilleri bulunmadı; 175 mm gövde kullanılır [T].
- 1518-3 PN: X1 ve X2 ikişer portlu, X3 tek portludur; PROFIBUS yoktur [B].
- F tipi: gövde resimlerinde sarı parça görülmedi; sarı bant yalnızca ekran içindedir [B, veri föyü resmi].

## siemens-s7-1500-rh

- Ölçü: 1515R-2 70, 1517H-3 210 mm genişlik; 1513R-1 35, 1518HF-4 210 mm; hepsi 147 x 129 mm [B].
- 1513R ve 1515R, S7-1500'ün 35 ve 70 mm gövdesiyle aynıdır; RJ45, kart yuvası ve `X80` alttadır [B, 1515R şekil 3-6, sayfa 28].
- 1517H-3 [Ş, sayfa 22 ve 24]: 175 mm gövdenin düzeni, sağda 35 mm eşitleme parçası. RJ45 ve H-Sync modülleri alta bakar; ön yüzde görünmez. 1518HF-4 aynı gövdeyi kullanır.
- 1518HF-4: sarı bant gövdede değil ekrandadır; S7-1500 F tipleriyle aynı çizilir [T].
- R tipinde eşitleme X1 üzerinden normal ağ kablosuyla yapılır [T].

## siemens-et200sp-cpu

- Ölçü: bütün tipler 100 x 117 x 75 mm; her sipariş numarasının Siemens veri föyünden okundu [B].
- Kaynak: 1512SP kılavuzu, şekil 3-2 ve 3-3, sayfa 21–22 [Ş]. Ekran yoktur.
- Sol sütun x 0–22: üstte dik RJ45 (`X1 P3`, 1514SP tiplerinde `X2 P1`); `LK3` ayrı bir lamba değil, soketin sol üst köşesindeki lambadır [Ş, şekil 3-2]. Altta `X80`, 2 x 2 uçlu tek fiş.
- BusAdapter x 23–43, y 3–72. İki soketi alta bakar; ön yüzde yalnızca `P1 R` ve `P2 R` işaretleri ile `LK1`, `LK2` lambaları görünür.
- Sağ parça x 43–100: `R/S`, `ER`, `MT` lambaları sağ üstte, `PWR` lambası y 66; kip anahtarı (91,4; 75,6); altında dik SD kart yuvası `X50`.
- F tipleri: etiket alanı (x 49–62, y 16–48) sarıdır [B, veri föyü resmi].
- Lambaların çizimdeki adı uzundur: `RUN/STOP`, `ERROR`, `MAINT`, `PWR`, `LK1`–`LK3`.
- Sunucu modülü çizilmez.

## siemens-s7-1500-software-controller

- CPU 1515SP PC2: 160 x 117 x 75 mm [B]. Yerleşim [Ş, şekil 5-3, 8-1 ve 15-1]: sol kenarda sırayla DisplayPort `X70`, dört USB (`X60`–`X63`) ve dik RJ45 `X2`; yanında BusAdapter, ortada soğutma kanatları. `X70` diktir, kesik köşesi sağ alttadır [Ş, şekil 5-3, sayfa 29] ve çizimde kendi parçasıdır (`connector`).
- Sağda `X50` CFast kapağı (56 mm yüksek), kip anahtarı, dik SD yuvası `X51` ve 2 x 2 uçlu `X80` fişi. SIMATIC Memory Card yuvası yoktur [B]. Toplam üç RJ45 vardır; ikisi BusAdapter üzerinde alta bakar [B].
- IPC427E: 262 x 133 x 55,5 mm [B, kılavuz 09/2017, sayfa 105]. Bütün soketler, açma kapama anahtarı ve CFast kapağı alt yüzdedir [B, sayfa 13]; ön yüzde soket çizilmez. Açma kapama anahtarı dik durur [Ş, sayfa 13]. Üçüncü Ethernet, `COM1` ve `COM2` isteğe bağlıdır [B, sayfa 11 ve 13].
- IPC427E ön yüzü [Ş, sayfa 14; oluklar sayfa 101 ve 102 ölçü çiziminden]: solda sekiz soğutma oluğu, sağda düz yüz. Altında soketlerin basılı şeması ve dört lamba: `PC ON/WD`, `RUN/STOP`, `ERROR`, `MAINT`; son üçünün yanında `L1`, `L2`, `L3` yazar.

## Okunamayan veya çelişen noktalar

- S7-300, S7-400 ve S7-1200 için çoğu ürün kılavuzunun ön görünüş sayfası açılamadı. Oradaki yüzdeler çizim için başlangıç değeridir.
- 1516T-3 ve 1518-3 PN: ön ve alt yüzün şekli bulunmadı. 1518-3 PN'de `X2` ve `X3` soketlerinin yeri bilinmiyor.
- ET 200SP ve 1515SP PC2: BusAdapter soketlerinin alt yüzdeki derinliği okunmadı.
- LOGO! 9 ekransız tip: `RUN/STOP` lambasının yeri belgede görülmedi.
- 1515SP PC2: `X2` soketindeki iki lambadan hangisinin `LK3` olduğu belgede yazmaz; çizimde adsızdır.
- S7-1500: `STOP ACTIVE` ve soketlerin `LINK RX/TX` lambaları kapağın arkasında veya alttadır; çizilmez.
- S7-200: kip anahtarının küçük kapağın arkasında dik mi yatık mı durduğunu gösteren şekil bulunmadı.
- S7-1200: kart yuvasının yanında yazı görülmez [Ş, 1214C bağlantı şeması]; G2'de kart işaretinin altında kısa bir yazı vardır ama okunamadı. Bu yüzden kitaplıkta `sd` portunun adı boştur.
- S7-200 224XP ve 226: ikinci portun ve 224XP analog klemensinin önde yeri gösterilmez; `technical` dosyasında bu iki tipin yerleri bu yüzden kesin sayılmaz.
- D-sub soketler: `technical` dosyasında uçlar numara sırasıyla yazılır (`1 2 3 4 5` ve `6 7 8 9`). Çizim 1 numarayı soketin duruşuna göre kendisi yerleştirir: S7-200 portunda sol üsttedir [Ş, sistem kılavuzu çizelge 7-7, sayfa 223].
- Alt yüzdeki RJ45 soketleri: 1511-1 tipinde mandal sağda, uçlar soldadır [Ş, kılavuz 11/2023, şekil 3-5, sayfa 30]; LOGO! 8 [Ş, A5E46830268, sayfa 1] ve IPC427E [Ş, sayfa 13] tiplerinde mandal yukarıdadır. Ortak çizim dik soketin mandalını sola, yatık soketinkini alta koyar; `technical` biçiminde bunun için bir alan yoktur.
