# Arayüz dili

Amaç: OTCenter'ı açan kişi bir yönetim paneli değil, fabrikasını görsün. Bu sayfa yeni bir ekran yazarken uyulacak kuralları ve hazır parçaları anlatır. Kararların gerekçesi burada, ayrıntısı koddadır.

## Üç yüzey

| Yüzey | Ne için | Nasıl |
|---|---|---|
| **Sahne** | Cihazların durduğu yer: genel bakış, cihaz sayfasının üstü, kütüphane vitrini, giriş | `StageSurface`; iki temada da koyu, ışık imleci izler |
| **Sayfa** | Okuma ve çalışma alanı | `bg-sheet`; bölümler `Heading` ile başlar, satırları ince çizgi ayırır |
| **Kart** | Yalnızca tek başına tutulabilen bir şey: sürüklenen, seçilen veya üstte yüzen parça | `Panel`, `shadow-panel`, `shadow-pop` |

Bir sayfayı eş boyda kartlara bölmeyin. Bir bölümün kutuya ihtiyacı yoktur; başlık, boşluk ve ince çizgi yeter. Kart içinde kart olmaz.

## Renk

- Sağlam fabrika renksizdir. `warn`, `fault` ve `offline` yalnızca birinin bakması gereken durumda kullanılır ve her zaman kendi şekliyle (`Mark`) birlikte gelir.
- `accent` yalnızca bağlantı, seçim ve odak içindir. Ana düğme mürekkep rengindedir (`bg-ink text-panel`).
- Renkler `styles.css` içindeki değişkenlerden gelir; bileşende renk kodu yazılmaz. Her ekran iki temada da denenir.

## Yazı

- Mona Sans: büyük başlıkta geniş ve sık (`DISPLAY`), metinde olağan. Rakamlar `tabular-nums`.
- IBM Plex Mono yalnızca adres, kod ve sipariş numarası için.
- Büyük harfli küçük etiket, başlık üstü etiket ve her bölüme simge kullanılmaz.
- Metin kullanıcının diliyle konuşur: `screen.view` değil "Ekranı izledi". Türkçe ve İngilizce birlikte eklenir.

## Hareket

Hareket bir şeyin nereden gelip nereye gittiğini anlatır, süs değildir.

- Sayfa geçişleri `viewTransition` kullanır. Bir cihazın çizimi `device-<id>` adıyla bir sayfadan ötekine akar; adı yalnızca geçiş sürerken verin (`useViewTransitionState`), listelerde kalıcı ad yavaşlatır.
- Yeni gelen değer bir an parlar (`fresh`), yanıt hat üzerinde ilerler (`pulse`).
- Süre 140–420 ms, eğri `cubic-bezier(0.2, 0.8, 0.2, 1)`. Sürekli dönen veya titreyen bir şey konmaz; tek istisna sorunlu cihazın ışığıdır.
- Azaltılmış hareket ayarında hepsi kapanır (`styles.css` sonundaki kural).

## Cihaz çizimleri

- `DeviceArt`: resim olarak, listeler ve yerleşim için. Aynı modeller tek resmi paylaşır.
- `LiveDrawing`: konuşan çizim. Işıkların, girişlerin ve ekranın ne olduğunu ve ışığın o an ne anlattığını söyler; `picture` verilirse çizimin ekranında gösterir. Sayfada bir tane kullanılır.
- `LiveBoard` ve `LiveFront`: giriş / çıkış sayfasındaki canlı kart ve canlı PLC. PLC'nin her giriş ve çıkış ışığı okunan değerle yanar; listedeki satır ile ışığı birbirini gösterir. Yeni bir şablonda giriş/çıkış ışığına `led(..., { io: ['in', sıra] })` verin; sıra 0'dan başlar ve cihazın kendi sırasıdır.
- Hangi ışığın hangi klemens olduğu kesin değilse (elle girilmiş adres, çizimle uyuşmayan sayı) canlı PLC gösterilmez. Program çalışmıyorsa veya değerler eskiyse çizimdeki ve listedeki giriş/çıkış ışıkları söner, çizim soluklaşır. Yalnız hata değil, 7 saniye cevap gelmemesi de değerleri eski yapar.
- Çizimler birbirine göre gerçek oranda durur. Aynı sırada farklı ölçek kullanılacaksa bu yazıyla söylenir.
- OTCenter'ın bilmediği ışık yanmaz ve "okunamaz" der.

## Cihazı inceleme

`/kutuphane?model=<id>&incele=<yüz>`: menü yerinde kalır, içerik alanının tamamı cihaz olur (`pages/library/inspect`). Kütüphanedeki tam ekran simgesinden ve cihaz sayfasındaki "Tam ekranda incele" düğmesinden açılır; "Geri dön" ve Escape gelinen sayfaya götürür.

- `Canvas` çizimi taşır ve büyütür, nereye dokunulduğunu bulur. Hangi soketin nerede durduğunu `spots.ts` çizimin kendisine sorar; şablonlara ayrıca bir yer listesi yazılmaz.
- Sağdaki dört sekme `technical/` verisini gösterir: bağlantılar, elektrik, arızalar, cihaz. Belgede olmayan değer gösterilmez, yerine ne eksik olduğu söylenir.
- Ön yüz cihazın teslim edildiği gibidir. Kapak altında duran (`covered`) veya ayrı satılan parçayla gelen (`optional`) bağlantının yeri kesik çizgiyle görünür; üzerine gelince veya seçilince ortaya çıkar, araç çubuğundaki düğme hepsini birden gösterir. Böylece hiçbir şey komşusunun adını kapatmaz.
- Ön dışındaki yüzler cihazın ölçüsüyle çizilir, ama şematiktir ve sayfa bunu yazar. Yeri belgede ölçülü olmayan soket için "Çizimdeki yeri yaklaşıktır" denir.
- Şablon bir düğmeyi, anahtarı, pili veya fişi kendisi çiziyorsa `part('switch', …)` gibi sarılır. Sarılmazsa sayfa aynı yere ikinci bir tane çizer.

## Parçalar

`ui/base.tsx`: `Button`, `IconButton`, `Field`, `Input`, `TextArea`, `Select`, `SearchInput`, `Chip`, `Switch` (hemen etkili), `Tick` (formla birlikte gönderilen), `Segmented`, `Tabs`, `Heading`, `Facts`, `Panel`, `Modal` (`aside` ile yanında sahne), `Confirm`, `Menu`, `Empty`, `ErrorNote`, `Loading`.
`ui/Choice.tsx`: yüzlerce seçenekten biri. Düğme seçileni gösterir, açılınca yazarak aranır (sıralama `ui/sought.ts` içinde, testli). Seçenek `MANY` (50) sayısını geçmiyorsa `Select` kalır.
`ui/stage.tsx`: `StageSurface`, `STAGE_ACTION`, `STAGE_PRIMARY`, `DISPLAY`. `ui/Timeline.tsx`: olay çizgisi. `ui/device.tsx`: `DeviceArt`, `Mark`, `StateLabel`.

Ölçüler: köşe 10 px (denetim), 16–20 px (yüzey), tam yuvarlak (sahnedeki eylem ve süzgeç). Sayfa kenarı `px-5 sm:px-8`, bölümler arası `gap-12`.

## Ayarlar

- `/ayarlar` bütün sayfaları gruplarıyla ve şu anki durumlarıyla gösterir, `/ayarlar/<sayfa>` tek bir sayfadır. Liste, adres, yetki, simge ve aramadaki sözcükler tek yerdedir: `pages/settings/pages.ts`. Yeni bir sayfa oraya, durum satırı `now.ts` ve `Start.tsx` içine yazılır.
- Yalnızca açık sayfa yüklenir ve sunucuya sorar. Solda duran liste hiçbir şey sormaz, durumları yalnızca başlangıç sayfası gösterir. Dar ekranda liste yoktur, her sayfada başlangıca dönüş vardır.
- Durum satırındaki işaret yalnızca bir şey yapılması gerekiyorsa konur; yeni sürüm oku (`news`) bir haberdir ve renksizdir. Bir kişinin kapattığı özellik arıza değildir.
- Kaydedilmemiş bir şey varsa (`useMarkUnsaved`, pencerelerde `Typed`) ayarların başka bir sayfasına geçerken de sorulur.
- Ayarlar `Rows` içinde `Setting` satırlarıdır: solda ad ve açıklama, sağda denetim. Kaydet düğmesi ilk değişiklikle görünür (`DraftForm`).
- Büyüyebilen her listenin araması ve sayfaları vardır (`lists.ts`, `Pager`); süzme ve bölme bileşende değil, testli işlevlerdedir.
- Dışarı giden bağlantı `External` ile yazılır: yeni sekmede açılır ve bunu söyler. Geliştiricinin adı ve adresleri yalnızca `maker.ts` içindedir.

## Güncelleme

- Panel `Hakkında` sayfasında sürümün hemen altındadır (`pages/settings/Update.tsx`). Tek cümle ne olduğunu söyler, altında yalnızca ona ait olanlar durur. Hangi durumda ne yazacağı `release.ts` içindedir ve testlidir.
- "Güncel" sözü yalnızca GitHub son üç gün içinde yanıt verdiyse yazılır. Daha eskiyse veya yayımlanan sürümün dosyaları doğru değilse "son denetimde yoktu" denir ve son başarılı denetimin zamanı yazar.
- GitHub'a ulaşılamaması arıza rengi almaz; yanında yeni sürümün elle nasıl kurulacağı ve sürümler sayfasının bağlantısı vardır. Uyarı işareti yalnızca imzası veya dosyaları yanlış olan sürümde ve kurulamayan sürümde görünür.
- Yöneticiler kurar ve ayarları değiştirir, mühendisler durumu görür ve denetleyebilir, diğerleri yalnızca sürümü görür. Yetkisi olmayan için sunucuya soru gitmez.
- Yeni sürüm arıza değildir: `Ayarlar` girişinde ve özet sayfasında yalnızca yöneticinin gördüğü renksiz bir ok (`NewerSign`) vardır.
- Açık kalan her pencere sunucunun sürümünü ilk aldığı yanıtla karşılaştırır (`bornWith`). Sürüm değiştiyse bunu söyler ve dört saniye sonra kendini yeniden yükler (`NewVersion`, kurallar `restart.ts`). Kaydedilmemiş ayar, sayfaya yazılmış bir şey, açık bir pencere veya kumanda edilen bir panel varsa yeniden yüklemez, yalnızca düğmeyi gösterir. Arama kutusuna yazılan sayılmaz. Bir kez düğme gösterildiyse sonradan kendiliğinden yüklemez.

## İkinci kopya

- Yer çizimleri (`drawings/places.ts`) cihaz çizimleri gibi özgündür. Işıkları yalnızca oraya ulaşıldığı bilindiğinde yanar, kopya sürerken sarıdır.
- `Way`: yedek klasöründen kopyanın yerine giden yol. Kesik çizgi eksik sürüm olduğunu, düz çizgi hepsinin gittiğini, ortadaki işaret kopyanın alınamadığını söyler. Sürerken yol ilerleme çubuğu olur. Geri dönüşte aynı parça ters yönde kullanılır.
- "Dene" sonuçlarını geldikçe satır satır yazar (`useTrial`, `TrialLines`). Yer iyi cevap vermeden form ilerlemez; klasör, tür veya hesap değişirse yeniden denenir.
- Yedeklerle aynı diskteki kopya her yerde uyarıdır: denemede, kartta (kopya sürerken de) ve genel bakışta.
- Genel bakışta tek satır vardır ve en kötü durumu söyler (`summaryOf`). Yedeklerle aynı diskteki kopya, başka bir yer varken "hepsi kopyalandı" dedirtmez. Sürümlerdeki işaret yalnızca açık bir yer varken görünür.
- Elle durdurulan kopya arıza değildir. "Geri okundu" cümlesi yalnızca okunan dosya sayısını söyler, bütün kopyanın denetlendiğini söylemez.

## Reçeteler ve kayıtlar

- Kendi sekmesidir (`pages/device/data`), program geçmişinin yanındadır ama içinde değildir. "Yedek", "sürüm" ve "program değişti" sözcükleri burada geçmez; panelin projesinin gelmediği her durumda yazılıdır.
- Boş durum bir yol çizimidir: gelenler düz çizgi, gelmeyen proje kesik çizgi. Form aynı yerde açılır.
- Üstteki cümle son turu söyler (`stateOf`). Bir kişi gerekiyorsa ne yapacağını yazar ve ana düğme ayarlardır; kendiliğinden düzelecekse ne zaman deneneceğini yazar.
- `ChangeLine`: bütün reçeteler aynı zaman ölçeğinde. Büyük nokta son hâl, küçük noktalar öncekiler, dikey çizgi panelden silindiği an.
- `SheetView` yalnızca görünen satırları çizer. Eski değer üstü çizili, yenisi kalın ve zeminlidir; renk tek başına anlam taşımaz. Tablo olarak okunamayan yazı satır satır, yazı olmayan dosya yalnızca indirilerek açılır.
- Olaylarda her reçete değişikliği kendi satırıdır ve değişen değeri söyler: "Limon, Sıcaklık (°C): 65 → 67". Kimin değiştirdiği bilinmez, yazılmaz.

## Windows programının açılış sayfası

- Arayüz henüz yokken görünür (`crates/otc-desktop/src/words.rs`, `start.css`). Renkler `styles.css` ile aynıdır; orada değişen renk burada da değişir. Açık ve koyu tema Windows'u izler. Windows'un dili veya bölgesi Türkçeyse metin Türkçedir.
- Tek sütun: ne oldu, bu ne demek ve ne yapmalı, varsa programın verdiği neden, tek düğme. Beklenirken düğme yoktur.
- Başlık çubuğu arayüzün temasını izler. F11 ve Ctrl+0 önce sayfaya gider; sayfa kullanmazsa pencerenindir.
- Sayfa başlığındaki `(3)` biçimi arızalı cihaz sayısıdır ve bildirimi başlatır; biçimi değişirse `rules.rs` da değişir.

## Kurulum dosyası

- Tek sayfa, tek düğme: masaüstü simgesi, güvenlik duvarı kutusu ve "Kur". Klasör ve lisans sorulmaz. Dil Windows'un bölgesinden gelir.
- Hata kutusu önce ne olduğunu, sonra ne yapılacağını, en sonda programın kendi nedenini söyler. Metinler `installer/otcenter.iss` içindedir, iki dilde.

## Her ekranda aranan

- 390 px genişlikte yatay taşma yok, dokunma alanı en az 32 px.
- Yalnızca klavyeyle kullanılabilir; odak görünür; simge düğmesinin adı var.
- Boş, yükleniyor, hata ve yetkisiz durumları da tasarlanmış.
- 500 cihaz ve 900 modelle akıcı: uzun listeler yalnızca görünen kısmı çizer. Canlı mesajlar 300 ms toplanıp bir kerede işlenir (`api/gather.ts`); bir satır yalnızca kendi verisi değişince yeniden çizilir. Yerleşimde yakınlaştırırken hazır görüntü büyür, çizimler kamera durunca netleşir. Ölçüm: 500 cihazlı deneme fabrikası.
- Durum soran bir bileşen, her cevapta değil yalnızca gösterdiği şey değişince çizilmelidir. Bunun için `useOfStatuses` ile gerekeni seçin ve değişmeyen sonucu aynı nesne olarak döndürün: bölümlerin durumu (`areaStates.ts`), raftaki görünüm (`looks.ts`). Aramada bulunanlar duruma bağlı değildir (`useKnown`, `useFound`), durum yalnızca gösterilen satırlara eklenir.
- Olay sayfası yeni bir olayda yalnızca en yeni 50 olayı sorar ve açık sayfalarla birleştirir (`pages/events/reread.ts`). Bu, her yeni olayın bir mesajla duyulmasına dayanır; başkasının gördüğü olay, yanıttaki bekleyenler listesinden anlaşılır. Birisi olayları gördüğünü işaretleyince sunucu `seen` mesajını gönderir. İşaretleyen pencere kendi satırları kapanana kadar bu mesajı atlar ve sonunda listeyi kendisi sorar (`api/marking.ts`). Bağlantı kesildiyse veya bir cihaz silindiyse `missed()` çağrılır ve bütün sayfalar yeniden sorulur. Olayları mesaj göndermeden değiştiren yeni bir şey eklenirse o da bunu yapmalıdır. Silinen cihazın olayları o zamana kadar gösterilmez (`isOf`).
- Yolda olan olay yanıtı yeni bir mesajla kesilmez, gelince bir kez daha sorulur (`api/again.ts`). Yoksa yavaş bağlantıda art arda gelen olaylar hiç görünmez. “Daha eski” düğmesi yoldaki yanıtı keser, bu yüzden onun ardından da yeniden sorulur (`furtherBack`).
- Kaydın günleri (`pages/log/Day.tsx`) yalnızca ekrana yaklaşınca çizilir. Yükseklikleri satır sayısından tahmin edilir, kaydırma çubuğu bu yüzden zıplamaz.
- Doğrulanmamış bir bilgi kesinmiş gibi yazılmaz.
