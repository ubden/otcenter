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

## Parçalar

`ui/base.tsx`: `Button`, `IconButton`, `Field`, `Input`, `TextArea`, `Select`, `SearchInput`, `Chip`, `Switch` (hemen etkili), `Tick` (formla birlikte gönderilen), `Segmented`, `Tabs`, `Heading`, `Facts`, `Panel`, `Modal` (`aside` ile yanında sahne), `Confirm`, `Menu`, `Empty`, `ErrorNote`, `Loading`.
`ui/stage.tsx`: `StageSurface`, `STAGE_ACTION`, `STAGE_PRIMARY`, `DISPLAY`. `ui/Timeline.tsx`: olay çizgisi. `ui/device.tsx`: `DeviceArt`, `Mark`, `StateLabel`.

Ölçüler: köşe 10 px (denetim), 16–20 px (yüzey), tam yuvarlak (sahnedeki eylem ve süzgeç). Sayfa kenarı `px-5 sm:px-8`, bölümler arası `gap-12`.

## Her ekranda aranan

- 390 px genişlikte yatay taşma yok, dokunma alanı en az 32 px.
- Yalnızca klavyeyle kullanılabilir; odak görünür; simge düğmesinin adı var.
- Boş, yükleniyor, hata ve yetkisiz durumları da tasarlanmış.
- 500 cihaz ve 900 modelle akıcı: uzun listeler yalnızca görünen kısmı çizer. Canlı mesajlar 300 ms toplanıp bir kerede işlenir (`api/gather.ts`); bir satır yalnızca kendi verisi değişince yeniden çizilir. Yerleşimde yakınlaştırırken hazır görüntü büyür, çizimler kamera durunca netleşir. Ölçüm: 500 cihazlı deneme fabrikası.
- Doğrulanmamış bir bilgi kesinmiş gibi yazılmaz.
