# Siemens PLC çizim notları

Veri dosyası: `library/siemens-plc.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesinde veya veri sayfasında geçer. Belgelerin çoğu PDF olduğu için tamamı açılamadı; bilgi arama sonucundaki alıntıdan veya `docs.tia.siemens.cloud` sayfasından okundu.
- **[D]** Distribütör sayfasında geçer.
- **[T]** Tahmin veya genel ürün bilgisi. Bu çalışmada kaynaktan okunmadı.
- Hiçbir bilgi fotoğraftan alınmadı. Bütün renk kodları, yüzdeler ve oranlar **[T]** sayılır.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Logo çizilmez; üretici adı düz yazıyla da eklenmez.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| Koyu gövde (S7-1500, S7-1200, ET 200SP) | `#3A3F44` |
| Açık gövde (S7-300, S7-400, S7-200) | `#5B6166` gövde, `#C9CDCF` açık parçalar |
| LOGO! gövdesi | `#E4E6E6` |
| Petrol rengi vurgu | `#009999` |
| Açık yazı şeridi | `#D7DBDC` |
| LED kapalı | `#6B7074` |
| LED yeşil, sarı, kırmızı | `#35C44A`, `#F2B600`, `#E2231A` |
| RJ45 içi | `#15181A`, metal çerçeve `#B8BCBE` |
| PROFIBUS D-sub 9 | `#A9AEB1` metal kabuk, `#1E2022` iç |

## siemens-logo-8

- Ölçü: ekransız tip 71,5 x 90 x 58 mm [B]. Ekranlı tip için derinlik 60 mm yazıldı; iki arama sonucu birbirini tutmadığı için onaysız.
- Gövde [T]: açık gri dikdörtgen, köşe yarıçapı 1,5 mm. Üstte ve altta %18 yüksekliğinde klemens bandı, ortada %64 yüksekliğinde biraz öne çıkan yüz. DIN ray dört modül genişliğindedir [B].
- Üst klemens [T]: tek sıra vida. Soldan sağa besleme (`L+ M` veya `L1 N`), sonra `I1` ... `I8`. Vida çapı yaklaşık 4 mm, aralık yaklaşık 5,5 mm.
- Alt klemens [T]: dört röle çıkışı, her biri iki vida: `Q1` ... `Q4`.
- Ekran [T]: x 10–66, y 26–56. Zemin beyaz veya turuncu yanabilen tek renk LCD, koyu yazı, 6 satır. Etrafında ince koyu çerçeve.
- Tuşlar [T]: ekranın altında, y 62–76. Solda `ESC`, ortada dört yön tuşu (artı düzeninde), sağda `OK`. Gri, yuvarlatılmış.
- Ethernet [T]: RJ45 alt kenarda, sağa yakın; yanında link LED'leri. microSD yuvası ön yüzde, ekranın sağında küçük kapak altında. Kartın varlığı [B], yeri [T].
- Ekransız tip (`display: false`): ekran ve tuş yoktur [B]. Yüz düzdür; üzerinde yalnızca `RUN/STOP` durum LED'i vardır, RUN yeşil, STOP kırmızı veya sarı [T].
- Yazı [T]: model adı (`LOGO! 12/24RCE` gibi) ekranın üstünde, yaklaşık 2,5 mm harf.

## siemens-logo-9

- Ölçü: bütün tipler 71,5 x 90 x 58 mm; Siemens veri föylerinden okundu [B].
- Ekran [B]: 2,4 inç renkli dirençli dokunmatik, 320 x 240. Etkin alan yaklaşık 48,8 x 36,6 mm (oran hesabı).
- Yerleşim [T]: ekran ortada, x 16–84, y 27–68. LOGO! 8 yüzündeki yön tuşları çizilmez; ekran dokunmatiktir.
- Girişler üstte, çıkışlar altta; LOGO! 8 düzeni kullanılır [T]. Bir Ethernet portu vardır [D].
- microSD yuvası bu kuşakta doğrulanmadı; çizilmez.
- Ekransız tip belgede LOGO! Pure adıyla geçer [B]. Düz yüz ve durum LED'i [T].

## siemens-s7-200

- Ölçü: 221 ve 222 90 x 80 x 62; 224 120,5 x 80 x 62; 226 190 x 80 x 62 mm [B, seçim tablosu]. 224XP 140 mm [T]. 226 için bazı yerlerde 196 mm geçer; 190 okundu.
- Gövde [T]: koyu gri dikdörtgen; üstte ve altta %22 yüksekliğinde menteşeli klemens kapağı, birleşim çizgisi koyu.
- Üst kapak altında çıkış ve besleme klemensleri, alt kapak altında giriş klemensleri ve sensör beslemesi [T].
- Durum LED'leri [B]: `SF/DIAG`, `RUN`, `STOP`. Yer: x 6–20, y 30–45, üst üste [T]. SF kırmızı, DIAG sarı, RUN yeşil, STOP sarı [T].
- Giriş ve çıkış LED'leri [T]: ortada iki sıra küçük yeşil LED; üstte `Q0.0` ..., altta `I0.0` ....
- Sağ ön kapak altında [T]: RUN/TERM/STOP anahtarı, analog ayar potansiyometresi, genişleme bağlantısı.
- Seri port: sol altta D-sub 9 dişi, y 62–80 [T]. 224XP ve 226 modellerinde iki port yan yana [T].
- 224XP (`analog: true`): üst sırada ayrı analog klemens bloğu `A+ B+ M I V` [T].

## siemens-s7-200-smart

- Ölçü: SR20, ST20 ve 6ES7288-1CR20 90 x 100 x 81 mm [B]. SR30 110, ST40 125 ve ST60 175 x 100 x 81 mm [B].
- Gövde [T]: açık gri üst yüz, koyu gri klemens kapakları. Üst ve alt kapak %20 yüksekliğinde.
- Orta bölüm: `board: true` ise x 35–70, y 28–66 arasında sinyal kartı kapağı [T].
- Durum LED'leri [T]: solda, y 30–45: `RUN` yeşil, `STOP` sarı, `ERROR` kırmızı.
- Giriş LED'leri üst sırada, çıkış LED'leri alt sırada; yeşil [T].
- Ethernet: üst kenarda solda RJ45, `LINK` ve `Rx/Tx` LED'leri [T]. RS-485: sol altta D-sub 9 [T]. microSD: alt kapak altında [T].
- CR tipinde Ethernet ve sinyal kartı çizilmez [T].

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
- 1518-3 PN: X1 ve X2 ikişer portlu, X3 tek portludur; PROFIBUS yoktur [B].
- Kapalı kapak [B]: ön yüzde CPU durum LED'leri, ekran ve kontrol tuşları bulunur.
- Gövde [T]: koyu gri, üstte ray kancası için 5 mm açık bant. Ön kapak neredeyse bütün yüzü kaplar; alttan açılır.
- LED'ler: `RUN/STOP` yeşil veya sarı, `ERROR` kırmızı, `MAINT` sarı [B]. Yer: en üstte y 3–8, yan yana [T].
- Ekran [T]: `small` için x 12–88, y 12–32; `large` için x 8–92, y 12–46. Siyah cam, içinde petrol renkli başlık satırı.
- Tuşlar [T]: ekranın altında; küçük tipte dört yön, `ESC` ve `OK`. Büyük tipte ekran altında sırayla dizilir.
- Kapak açıkken [T]: kip düğmeleri veya anahtarı `RUN STOP MRES` y 50–56; 24 V klemensi `X80` en altta, y 92–99.
- Yeni donanımda (6ES7516-3AP03) `STOP-ACTIVE` LED'i de belgede geçer [B]. Düğmenin yeri [T].
- Portlar [T]: X1 iki RJ45 `P1R`, `P2R`, alt yarıda üst üste, y 60–78. `X2 P1` ve varsa `X3 P1` onların yanında veya altında. PROFIBUS D-sub 9 en altta, y 80–91.
- Bellek kartı `SMC` yuvası [T]: ekranın altında, dikey ince yarık.
- 1511C ve 1512C (`onboardIo: true`): solda 35 mm CPU bölümü, sağda ön bağlantı kapakları ve LED sütunları. `blocks` kapak yazılarını verir; 1511C düzeni kılavuzdan okundu [B].
- 1516T-3 ön yüzü 1516-3 yüzünden farklıdır [B]. Fark okunamadı; 1517 şablonu kullanılır [T].
- F tipi: gövde resimlerinde sarı parça görülmedi; sarı bant yalnızca ekran içindedir [B, veri föyü resmi].

## siemens-s7-1500-rh

- Ölçü: 1515R-2 70, 1517H-3 210 mm genişlik; 1513R-1 35, 1518HF-4 210 mm; hepsi 147 x 129 mm [B].
- S7-1500 düzeni kullanılır [T].
- `sync: true` [T]: portların yanında iki eşitleme modülü yuvası, her birinde iki LC fiber göz. 1518HF için bu arayüzler dördüncü ve beşinci arayüzdür [B]; 1517H için `X3 / X4` etiketi [T].
- 1518HF-4: sarı bant gövdede değil ekrandadır; S7-1500 F tipleriyle aynı çizilir [T].
- R tipinde eşitleme X1 üzerinden normal ağ kablosuyla yapılır [T].

## siemens-et200sp-cpu

- Ölçü: bütün tipler 100 x 117 x 75 mm; her sipariş numarasının Siemens veri föyünden okundu [B].
- F tipleri: sarı etiket alanı vardır [B, veri föyü resmi].
- Gövde [T]: koyu gri, düz blok. Ekran yoktur.
- LED'ler: `RUN/STOP`, `ERROR`, `MAINT` [B, S7-1500 ortak düzeni]. Yer: üst kenarda solda, y 5–12, yan yana [T]. Altında yeşil `PWR` LED'i [T].
- BusAdapter: port 1 ve 2 için gereklidir [B]. Yer [T]: solda, x 4–42, y 45–88, ayrı çıkarılabilir blok; içinde iki RJ45 yan yana.
- `X1 P3` RJ45: BusAdapter sağında, x 46–60, y 60–78 [T]. 1514SP tiplerinde X1 iki portu BusAdapter üzerindedir, X2 tek porttur [B].
- Kart yuvası ve kip anahtarı `RUN STOP MRES` sağ üstte, y 18–40 [T].
- 24 V klemensi sağ altta, 4 kutuplu [T].
- Sunucu modülü çizilmez.

## siemens-s7-1500-software-controller

- CPU 1515SP PC2: 160 x 117 x 75 mm [B]. Portlar [B]: CFast yuvası, SD yuvası, BusAdapter bağlantısı, bir Gigabit Ethernet, 2 USB 3.0, 2 USB 2.0, DisplayPort.
- LED'ler [B]: `RUN/STOP` sarı veya yeşil, `ERROR` kırmızı, `MAINT` sarı. Yer: üst kenar, y 5–10 [T].
- Yerleşim [T]: solda BusAdapter (x 3–26, y 45–88), ortada RJ45 ve USB sütunu, sağda DisplayPort ve kart kapağı. En sağda ET 200SP modül bağlantısı.
- IPC427E: 262 x 140 x 56 mm [T]. Yatay metal kutu `#B9BDBF`, üst yüzü soğutma kanatlı. Portların tamamı bir uzun kenardadır. Dört küçük durum LED'i sol tarafta [T]. Çizimden önce IPC belgesi okunmalıdır.

## Okunamayan veya çelişen noktalar

- Çoğu ürün kılavuzunun ön görünüş sayfası açılamadı. Yüzdeler çizim için başlangıç değeridir.
- S7-1500 port etiketleri kılavuzla karşılaştırılmalıdır.
- S7-200 224XP, 226 ve SMART SR30, ST40, ST60 giriş ve çıkış sayıları okunmadığı için veri dosyasında yoktur.
