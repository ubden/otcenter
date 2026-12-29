# Rockwell (Allen-Bradley) çizim notları

Veri dosyası: `library/rockwell.json`. Şablon adı aile kimliğidir, noktalar tireye çevrilir.

**Kanıt işaretleri**

- **[B]** Üretici belgesi veya üretici ürün sayfası.
- **[D]** Distribütör sayfası veya belge kopyası sunan site.
- **[T]** Tahmin veya genel ürün bilgisi. Bu çalışmada kaynaktan okunmadı.
- Üretici siteleri ve kopya sitelerin çoğu doğrudan okumayı reddetti (HTTP 403). [B] ve [D] bilgileri çoğunlukla arama sonucunda verilen özet ve alıntılardan geldi; birkaç NHP sayfası doğrudan açıldı.
- **Hiçbir bilgi fotoğraftan alınmadı.** Bütün renk kodları, yüzdeler, yerleşimler ve kapak biçimleri, yanında işaret olmasa da **[T]** sayılır. Çizimden önce gerçek ürün görselleriyle karşılaştırın.

Koordinatlar gövdenin sol üst köşesinden yüzde olarak verilir: x sağa, y aşağı. Ölçüler genişlik x yükseklik x derinlik, mm. Logo çizilmez.

## Ortak renkler [T]

| Yer | Renk |
|---|---|
| Koyu gövde (1756, 5069, Micro800) | `#3B3E42` |
| Orta gri gövde (1769, MicroLogix, SLC 500) | `#55595D` |
| PLC-5 yüzü | `#2B2D30`, mavi şerit `#2F4E7E` |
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

- Ölçü: 32 x 300 x 180 [T]. Kaynaklarda ölçü okunamadı. Yüksek ve dar, 1771 şasisine takılan modül.
- Gövde [T]: siyaha yakın düz yüz, üstte ve altta küçük sıkma kolu, sağ kenarda ince mavi dikey şerit. Köşeler keskin.
- Göstergeler: pil, işlemci RUN/FAULT, FORCE ve haberleşme ACTIVE/FAULT [B, hızlı başvuru]. Sıra `leds` parametresindedir; yeri x 15–45, y 5–18, üst üste [T]. BATT kırmızı, PROC yeşil veya kırmızı, FORCE sarı, COMM yeşil veya kırmızı [T].
- Anahtar: ön yüzde anahtarlı kip seçici vardır [B]. Yer: x 65, y 12, çap yaklaşık 14 mm; yazılar `RUN`, `REM`, `PROG` [T].
- DH+ kanalları (`dh_channels`): her biri 3 uçlu yeşil sökülebilir klemens ve yanında 8 uçlu yuvarlak konnektör. 1A ve 1B y 25–60 arasında alt alta; 2A ve 2B varsa ikinci sütunda [T]. Her kanalın yanında bir durum LED'i vardır [B].
- Kanal 0: 25 uçlu D-sub, altta, y 78–94 [T]. Kanalın seri port olduğu [B].
- E tiplerinde kanal 2 Ethernettir [B]. 15 uçlu AUI konnektör olarak çizilir, y 62–75 [T]; bir blog RJ45 der, doğrulanmadı.
- 5/20E için belge parçasında kanal 0 ve 1A göstergeleri, 5/40E ve 5/80E için kanal 0 ve 1B göstergeleri görünür [B]; tam liste okunmadı.
- Yazı: `PLC-5/40E` gibi ad üstte, 4 mm harf [T].

## rockwell-slc-500

- Ölçü: 1747-L551 35 x 145 x 142 [D]. Diğer iki tip aynı alındı [T].
- Gövde [T]: koyu gri dikdörtgen, üstte ve altta plastik tırnak. Yüzün üst %25'i gösterge alanı, ortası düz, altı port alanı.
- Göstergeler [T]: iki sütun, üç satır, x 15–85, y 8–22. Sol sütun `RUN`, `FLT`, `BATT`; sağ sütun `FORCE`, kanal 1 LED'i, `RS232`. RUN yeşil, FLT kırmızı, BATT kırmızı, FORCE sarı, haberleşme yeşil.
- Kanal 1 LED adı: 5/03 `DH485`, 5/04 `DH+`, 5/05 `ENET` [T].
- Anahtar: L531–L553 için anahtarlı kip seçici belgede geçer [B]. x 50, y 30, konumlar soldan sağa `RUN`, `REM`, `PROG` [T].
- `channel1`: `dh485` ise RJ45 benzeri 8 uçlu yuva; `dh_plus` ise 8 uçlu yuvarlak konnektör ve 3 uçlu klemens; `ethernet` ise RJ45. Yer y 42–62 [T].
- Kanal 0: D-sub 9 erkek, dikey, y 68–88 [T].
- Yazı: üstte `SLC 5/05 CPU`, 3 mm harf [T].

## rockwell-micrologix

`series` parametresi gövdeyi seçer. `points` toplam giriş ve çıkış sayısıdır.

- **1000**: L16BWA 120 x 80 x 73 [B]. L32BWA 200 mm genişlik [T]; arama özeti 32 noktalı tip için de 120 mm dedi. Gövde [T]: orta gri kutu, üst ve altta %22 yüksekliğinde vidalı klemens şeridi, üst sırada girişler, alt sırada besleme ve çıkışlar. Göstergeler x 72–95, y 32–68; giriş LED'leri x 15–65, y 32–42, çıkış LED'leri y 58–68 [T]. Yuvarlak 8 uçlu port solda, x 8, y 50 [T].
- **1100**: 110 x 90 x 87 [D]. LCD vardır, 4 satır 12 karakter [D]. LCD x 32–68, y 28–52; altında dört ok tuşu, `ESC` ve `OK` [T]. Kanal 0 solda yuvarlak 8 uçlu, kanal 1 RJ45 onun altında; kanalların görevi [D], yeri [T].
- **1200**: 24 noktalı 110, 40 noktalı 160 mm genişlik, yükseklik 90, derinlik 87. Aile aralığı [D], tiplere dağıtımı [T]. Üst ve altta menteşeli klemens kapağı. Sol altta port kapağı, ortada bellek modülü kapağı, iki küçük ayar potansiyometresi [T].
- **1400**: 180 x 90 x 87 [B]. Arka aydınlatmalı LCD vardır [B]; x 36–64, y 26–54, sağında tuşlar [T]. Portlar solda: kanal 0 yuvarlak 8 uçlu, kanal 1 RJ45, kanal 2 D-sub 9 [T].
- **1500**: 168 x 138 x 87 [B]. İki parçalı gövde [T]: solda x 0–35 sökülebilir işlemci modülü, sağda giriş ve çıkış tabanı. Üstte ve altta geniş klemens kapakları. İşlemcide kip anahtarı, iki ayar düğmesi ve küçük veri erişim ekranı yuvası [T].
- Gösterge renkleri, bütün seriler [T]: `POWER` yeşil, `RUN` yeşil, `FAULT` kırmızı, `FORCE` sarı, `BAT.LO` kırmızı, `COMM 0` yeşil; giriş ve çıkış LED'leri sarı.
- Giriş ve çıkış dağılımı: L16BWA 10/6, 1762-L24BWA 14/10, 1766-L32BWA 20/12 [B]. 1761-L32BWA 20/12, 1762-L40BWA 24/16 ve 1764-24BWA 12/12 çizim için kullanılabilir [T]; veri dosyasına yazılmadı.

## rockwell-micro800

- Ölçüler: Micro810 75 x 91 x 59 [B, kopya]. Micro820 104 x 90 x 75 [D]. Micro830 16 nokta 100 x 90 x 80, 48 nokta 230 x 90 x 80 [B]. Micro850 24 nokta 145 x 90 x 80, 48 nokta 230 x 90 x 80 [B, 2013 belgesi]. Micro870 145 mm [T].
- Gövde [T]: koyu gri kutu, köşe yarıçapı 2 mm. Üstte ve altta %20 yüksekliğinde klemens bandı. Üst bantta girişler, alt bantta besleme ve çıkışlar. 24 ve 48 noktalı tiplerde klemensler sökülebilirdir [B].
- Eklenti yuvaları (`plugins`): ortada y 25–75 arasında yan yana kare kapaklar, her biri yaklaşık 32 x 40 mm, ince dikey birleşim çizgisiyle ayrılır [T]. Micro830 en çok beş eklenti alır [B]; tiplere göre 2, 3 ve 5 dağılımı [T].
- Göstergeler [T]: eklentilerin sol yanında dar sütun, x 4–12, y 28–72. Sıra: giriş LED'leri üstte, sonra `leds` listesi, altta çıkış LED'leri. POWER ve RUN yeşil, FAULT kırmızı, FORCE sarı, COMM yeşil, `MS` ve `NS` yeşil veya kırmızı.
- Portlar [T yer]: USB tip B ve 8 uçlu yuvarlak seri port solda alt alta; Ethernetli tiplerde RJ45 sol altta. Micro850 ve 870 üzerinde USB 2.0, birleşik RS-232/RS-485 ve RJ45 olduğu [B].
- Micro820 [T]: seri port 6 uçlu klemenstir, sağ üstte; RJ45 sol altta; microSD yuvası ortada küçük kapak altında. İki eklenti yuvası vardır.
- Micro810 [T] (`lcd: true`): eklenti yerine ortada takılabilir küçük LCD modülü veya düz kapak; üstte girişler, altta dört röle çıkışı.
- Yazı: `Micro850` gibi ad eklentilerin üstünde, 2,5 mm harf [T].

## rockwell-compactlogix-5370

- Ölçüler: L16ER 100 x 144 x 105 [D, kılavuz şekliyle uyumlu]. L24ER-QB1B 115 x 118 x 105 ve QBFC1B 140 x 118 x 105 [D]. L3 55 x 132 x 105; 55 mm genişlik [B], yükseklik ve derinlik [D].
- Ortak [T]: orta gri gövde; solda kontrolör bölümü. Göstergeler üstte iki sütun, x 8–45, y 6–22: `RUN`, `FORCE`, `I/O`, `OK`, `NS`, `LINK 1`, `LINK 2`, `SD`. RUN ve LINK yeşil; FORCE sarı; I/O, OK ve NS yeşil veya kırmızı; SD yeşil. L1 tipinde ek güç göstergesi olabilir.
- Kip anahtarı [T]: göstergelerin altında üç konumlu kayar anahtar, `RUN`, `REM`, `PROG`.
- `l1`: sol yarıda kontrolör, sağ yarıda tek sütun yaylı klemens bloğu ve üstünde `00`–`15` giriş, çıkış LED'leri [T].
- `l2`: x 0–45 kontrolör, x 45–100 iki sütun sökülebilir klemens; tümleşik 16 giriş ve 16 çıkış [D]. `l2-analog` sağa bir sütun daha ekler [T].
- `l3`: dar modül. Üst %25 gösterge, y 28–38 anahtar, y 40–52 SD kapağı ve USB, y 58–92 iki RJ45 alt alta [T].
- RJ45 yazıları `PORT 1`, `PORT 2`; MAC etiketi portların yanında beyaz `#F0F0F0` [T].

## rockwell-compactlogix-5380

- Ölçü: 98,1 x 143,97 x 136,81 [B, kopya]; bütün aile için ortak satır.
- Gövde [T]: koyu gri. x 0–62 kontrolör yüzü, x 62–100 klemens sütunu. Arada düşey birleşim çizgisi. Üst ve altta havalandırma ızgarası.
- Gösterge [T]: sol üstte dört karakterli kayan yazı göstergesi, x 6–40, y 8–14. Altında iki sütun: `RUN`, `FORCE`, `SD`, `OK` ve `NET A1`, `LINK A1`, `NET A2`, `LINK A2`.
- Renkler: ControlLogix 5580 belgesindeki anlamlar kullanılır: RUN yeşil, FORCE sarı, SD yeşil veya kırmızı, OK yeşil veya kırmızı [B, başka aile]; NET yeşil veya kırmızı, LINK yeşil [T].
- Kip anahtarı x 48, y 11, `RUN`, `REM`, `PROG` [T]. Altındaki kapak y 24–52: SD yuvası, USB, sıfırlama düğmesi, IP çevirmeli anahtarları [T].
- RJ45 `A1` ve `A2` altta alt alta, x 8–35, y 58–92 [T].
- Sağda iki güç klemensi: üstte `MOD POWER`, altta `SA POWER` [T yer]. İki güç girişi belgede geçer; sökülebilir klemensler ayrı satılır [B].
- `text` parametresi: `L330ER` gibi, üst kenarda 3 mm harf [T].

## rockwell-compactlogix-5480

- Ölçü: 130,21 x 166,2 x 126,54 [D, L4100ERMW]. Teknik belge kopyasında 153,5 x 143,71 x 136,81 de geçer, hangi modele ait olduğu belirsizdir. Onaysız.
- Gövde [T]: 5380 dilinde ama daha geniş; sağda büyük soğutma kanatları, x 60–85.
- Sol üstte dört karakterli gösterge, altında `RUN`, `FORCE`, `SD`, `OK`; 5380 ile aynı kapak ve anahtar [T].
- Portlar [T]: `A1`, `A2` ve Windows tarafı için `B1` RJ45 alt sırada; USB ve DisplayPort kapağın yanında. Belge USB ve DisplayPort kablolarından söz eder [B]; sayı ve yer okunmadı. Veri dosyasında `displayport` türü olmadığı için DisplayPort yalnızca notta durur.

## rockwell-controllogix

- Ölçü: 34,55 mm genişlik ve 145,2 mm yükseklik 1756-L83EPXT için [D]. Diğer tiplere uygulanması ve 140 mm derinlik [T].
- Gövde [T]: koyu gri, dar ve yüksek modül. Üstte ve altta kilit tırnağı. Alt %55 menteşeli kapaktır; kapağın sol kenarında açma çentiği vardır.
- `text`: üst kenarda, y 2–6, 2,5 mm harf [T].
- `display: true`: dört karakterli kayan yazı göstergesi, x 12–88, y 8–15. Göstergenin varlığı 5580 ve 5590 için [B]; L73 için [T].
- 5580: altı gösterge, yazı göstergesinin altında [B]: `NET`, `LINK`, `RUN`, `FORCE`, `SD`, `OK`. İki satır olarak y 17–25 [T].
- 5590: sekiz gösterge [B]: `MOD`, `RUN`, `FORCE`, `SD` ve Ethernet için `LINK`, `NET`. İki `LINK`/`NET` çifti sekiz sayısından çıkarıldı [T].
- Renkler [B, 5580]: RUN sürekli yeşil; FORCE sürekli veya yanıp sönen sarı; SD yanıp sönen yeşil veya sürekli kırmızı; OK kırmızı ve yeşil. NET yeşil veya kırmızı, LINK yeşil [T].
- Kip anahtarı: y 27–34, anahtarlı, `RUN`, `REM`, `PROG` [T].
- Kapak altı [T]: SD yuvası, USB ve 5580 için altta bir RJ45, 5590 için iki RJ45. USB ve 1 Gb Ethernet L83E için [B]. 5590 USB türü [T].
- 5560 (`display: false`) [T]: yazı göstergesi yoktur; `RUN`, `I/O`, `FORCE`, `RS232`, `BAT`, `OK` LED'leri iki sütun; altta D-sub 9.

## rockwell-guardlogix

- ControlLogix 5570 ve 5580 çizimiyle aynı düzen [T]; göstergeler 1756-UM543 içinde iki aile için ortak anlatılır [B].
- Fark [T]: ön yüzün üst bandı ve kapak kenarı kırmızı `#C2202B`; üstte `GuardLogix` yazısı.
- Safety Partner [T]: kırmızı bantlı modül, dört karakterli gösterge ve tek `OK` LED'i; port ve anahtar yoktur.

## rockwell-compact-guardlogix

- `layout: 1769`: 5370 L3 yüzü, ama 89 mm genişlik [B]. Ek genişlik sağda düz kırmızı bölüm olarak çizilir [T].
- `layout: 5069`: 5380 çizimiyle aynı, üst kenarda kırmızı bant [T]. Ölçü standart tipten alındı [T].

## rockwell-panelview-standard

- Ölçüler: 550 tuşlu 266 x 167 x 106, 550 dokunmatik 185 x 152 x 82; yeni belgede dokunmatik derinlik 96 [B]. 300 Micro yaklaşık 132 x 112 [D, çelişkili]. 1000 ve 1400 [T].
- Çerçeve [T]: mat koyu gri, köşe yarıçapı 4 mm, kenarda ince açık çizgi. Üst kenarda `PanelView 550` gibi 4 mm yazı.
- 550 ekranı: 120 x 60 mm görünür alan, 256 x 128 piksel [D]. Tek renk; açık zemin `#B9C4B0`, koyu yazı [T].
- `keys: full` [T]: ekran solda, x 5–62; sağda sayı tuş takımı 3 x 4, ok tuşları ve `Enter`; ekranın altında `F1` ile başlayan `function_keys` kadar tuş, iki sıra olabilir. Tuş 12 x 10 mm, açık gri `#C8CBCD`.
- `keys: function-row` [T] (300 Micro): ekran üst yarıda; altında `F1`–`F4`, ok tuşları ve sayı tuşları.
- `keys: none` [T]: ekran ortada; dört kenarda eşit çerçeve.
- 1400 tüplü ekranlı olduğu için çok derindir [T]; yalnızca önden çizilir.
- Portlar arkadadır ve sipariş koduna göre değişir; ön çizimde gösterilmez [T].

## rockwell-panelview-800

- Ölçüler: 4 inç 138 x 116 [B], derinlik 43 [D]; 7 inç 197 x 144 x 54 ve 10 inç 287 x 225 x 55 [D].
- Çerçeve [T]: koyu gri, parlak olmayan, köşe yarıçapı 5 mm. Ekran ortada. Etkin alan yaklaşık: 4 inç 95 x 54, 7 inç 152 x 91, 10 inç 211 x 158 mm.
- Çözünürlük: 480 x 272, 800 x 480, 800 x 600 [D].
- Güç LED'i vardır [B]. Yer: sağ alt çerçeve, x 95, y 95, yeşil [T].
- 4 inç tipte ekran altında `F1`–`F4` dokunmatik alanları olabilir [T]; `keys: none` olduğu için çizilmez.
- Ethernet ve seri portlar [D] arkadadır. USB aygıt portu kullanıcı için değildir [B].

## rockwell-panelview-plus-6

- Ölçüler: 700 dokunmatik 246 x 179 x 55, 1000 dokunmatik 399 x 248 x 55 [B, ürün sayfası]. 700 tuşlu [T].
- Çerçeve [T]: koyu gri, köşe yarıçapı 6 mm, dışta ince yükselti. Ekran ortadan biraz yukarıda; 700 için etkin alan 132 x 99, 1000 için 211 x 158 mm.
- 1000 dokunmatik tipte ekranın iki yanı geniş boştur; ölçü oranı bunu gösterir [T].
- Alt çerçevede iki küçük LED [T]: `COMM` solda, `FAULT` sağda; biri yeşil, öteki kırmızı.
- `keys: full` [T]: ekranın altında `F1`–`F10`, sağında sayı takımı ve yön tuşları.
- Portlar arkada ve altta; ön çizimde gösterilmez.

## rockwell-panelview-plus-7

- Performance ölçüleri [D]: 7 inç 212 x 170, 10 inç 297 x 252, 15 inç 381 x 318, 19 inç 485 x 411; derinlik 69,6. 12 inç geniş: 340 x 240 paslanmaz tip için; standart tip 246 mm yüksek olabilir.
- Çözünürlük: 7 inç 640 x 480, 10 inç 800 x 600 [B]. 19 inç SXGA [B], 1280 x 1024 olarak yazıldı. 12 inç WXGA [B], piksel yazılmadı.
- Çerçeve [T]: siyaha yakın, düz ön yüz `#1F2225`, köşe yarıçapı 6 mm, gümüş ince kenar `#9EA3A6`. Yan çerçeve yaklaşık 35 mm, üst 30 mm, alt 40 mm.
- Alt çerçevenin ortasında küçük durum LED'i; yeşil, sarı veya kırmızı [T].
- `edition: standard`: aynı biçim, daha ince gövde [T].

## rockwell-panelview-5000

- 5310: 6 inç 186 x 153, 12 inç geniş 340 x 246, derinlik 69,5 [B]. 7 inç geniş için yalnızca 237 genişlik, 10 inç için 252 yükseklik ve 69,5 derinlik okundu [B].
- 5510: 15 inç 381 x 318 [B]; 7 inç 212 x 170 ve 19 inç 485 x 411 [D].
- Görünür alan: 7 inç geniş 152 x 91, 10 inç 211 x 158 mm [B].
- Çözünürlük: 5510 7 inç 640 x 480, 15 inç 1024 x 768, 19 inç 1280 x 1024 [B]. 5310 tiplerinde okunmadı.
- Çerçeve [T]: Plus 7 ile aynı dil; ekranın altında ortada ana sayfa simgesi biçiminde küçük dokunmatik düğme. `series: 5510` alt çerçevede durum LED'i taşır.

## Eksikler

- FactoryTalk View SE bir bilgisayar yazılımıdır; ön yüzü olmadığı için kütüphaneye alınmadı.
- SLC 500 sabit tipleri, SLC 5/01 ve 5/02, 1768 CompactLogix, 5510 geniş ekran ve tuşlu tipler bu turda yazılmadı.
