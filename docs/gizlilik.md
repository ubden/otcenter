# OTCenter gizlilik bildirimi

30 Aralık 2026, sürüm 0.1.0 için. [English](privacy.md)

Bu bildirim Windows için OTCenter programını anlatır. Programı Ubden® yapar: [www.ubden.com](https://www.ubden.com), support@ubden.com. Bildirim, [herkese açık](https://github.com/ubden/otcenter) olan kaynak koduna bakılarak yazıldı.

## Kısaca

- OTCenter kendi bilgisayarınızda çalışır ve verilerini orada tutar. Bilgi gönderdiği bir sunucumuz yoktur, programdan bize hiçbir şey gelmez.
- OTCenter internete kendiliğinden tek bir soru sorar: yaklaşık günde bir kez GitHub'a yeni sürüm olup olmadığını. Bunu kapatabilirsiniz.
- OTCenter penceresi, Microsoft'un Edge WebView2 bileşenini kullanır. Bu bileşen Microsoft'a veri gönderebilir, aşağıda anlatılıyor.
- Reklam, kullanım istatistiği ve veri satışı yoktur.

## Bilgisayardan kendiliğinden çıkanlar

### Yeni sürüm sorusu

Sunucu açıldıktan 2 ile 10 dakika sonra, ardından yaklaşık günde bir `api.github.com` adresine sorar. İstekte programın adı ve sürümü ("OTCenter/0.1.0") ile GitHub'ın bir önceki yanıtında verdiği işaret bulunur; işaret, değişmemiş yanıtın yeniden gönderilmesini önler. İstekte kişi adı, fabrikanız ya da cihazlarınız hakkında bilgi ve kurulumu tanıtan bir numara yoktur. İnternetteki her istekte olduğu gibi GitHub, isteğin geldiği IP adresini görür. GitHub'ın bununla ne yaptığı [kendi gizlilik bildiriminde](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) yazar.

Yeni sürüm varsa OTCenter onun imzalı, küçük bir tanıtım dosyasını da GitHub'dan alır. Sürümün kendisi yalnızca bir yönetici isterse ya da başta kapalı olan kendiliğinden kurmayı açtıysa indirilir; kendiliğinden kurmadan hemen önce GitHub'a bir kez daha sorulur. **Şimdi denetle** düğmesi de aynı soruyu gönderir. Şifreli bağlantı kurulurken Windows, sertifikanın geçerli olup olmadığını onu veren kuruma sorabilir.

Kapatmak için: **Ayarlar > Hakkında**.

### OTCenter penceresi

Pencere, arayüzü Microsoft Edge WebView2 Runtime ile gösterir. OTCenter bu yolla Microsoft Defender SmartScreen'i de içerir. SmartScreen kullanıcı bilgilerini toplar ve Microsoft'a gönderir; ayrıntısı [Microsoft Gizlilik Bildirimi](https://aka.ms/privacy) ile [Microsoft Edge gizlilik belgesinin](https://learn.microsoft.com/en-us/legal/microsoft-edge/privacy#smartscreen) SmartScreen bölümündedir. WebView2 ayrıca Microsoft'a zorunlu tanılama verilerini, çökerse de bir çökme raporu gönderir. İsteğe bağlı tanılama verilerini gönderip göndermeyeceğini Windows'un **Gizlilik ve güvenlik > Tanılama ve geri bildirim** ayarı belirler. Microsoft bunu [bu sayfada](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy) anlatıyor. Bu verilerin hiçbiri bize gelmez.

OTCenter'ı kendi penceresi yerine bir tarayıcıda açarsanız o tarayıcının kuralları geçerlidir.

## Siz istediğiniz için çıkanlar

- **Cihazlarınız.** OTCenter sizin yazdığınız adreslere bağlanır: PLC'ler, paneller, bilgisayarlar, MQTT sunucuları ve diğerleri. Onlara kendi protokollerinin sorularını, tanımladıysanız kullanıcı adını ve parolayı gönderir. Endüstriyel cihazların birçok protokolü şifresizdir. İnternetteki bir adresi yazarsanız bağlantı oraya gider.
- **ESP kartına program yükleme.** Bir mühendis başlatırsa olur. OTCenter karta, sizin MQTT sunucunuz üzerinden imzalı bir iş gönderir: kartın adı ve MAC adresi, programın adı, sürümü ve özeti, bir de OTCenter'ın adresi. Kart programı OTCenter'dan şifreli bağlantıyla alır. Kart için hazırlanan ayar dosyasına bir saat sunucusu yazmazsanız kart, saati internetteki `pool.ntp.org` adresinden öğrenir.
- **İkinci kopya.** Kurarsanız kopya, seçtiğiniz diske ya da ağ klasörüne gider. İçinde kullanıcılarla birlikte bütün veritabanı, programlar ve geçmişleri, panellerden alınan dosyalar, bilgisayarın ve fabrikanın adı, isterseniz kart imajları ve ekran kayıtları bulunur. Cihaz parolaları kopyada da şifrelidir, geri kalanı şifreli değildir.
- **Diğer bilgisayarlar.** OTCenter başta yalnızca çalıştığı bilgisayarda açılır. Bir yönetici **Ağ erişimi** ayarını açarsa diğer bilgisayarlardan şifreli bağlantıyla girilebilir.
- **Köprü.** Kurduğunuz mühendislik bilgisayarından sizin OTCenter sunucunuza şifreli bağlantıyla şunları gönderir: izin verdiğiniz klasörlerdeki proje dosyaları, bilgisayarın adı, **o bilgisayarda oturum açmış kişinin Windows kullanıcı adı** ve köprünün sürümü. Kullanıcı adı, dosyaları kimin değiştirmiş olabileceğini göstermek içindir.
- **Bağlantılar.** Sitemize, GitHub'a, üretici belgelerine ve panellerin kendi web sayfalarına giden bağlantılar yalnızca tıklarsanız ve kendi tarayıcınızda açılır.

## OTCenter neyi, ne kadar saklar

Veriler `C:\ProgramData\OTCenter` klasöründedir. Bu klasörü yalnızca OTCenter hizmeti ve bilgisayarın yöneticileri açabilir. Yedekler için başka bir klasör seçtiyseniz oraya kimin girebileceğini siz belirlersiniz. Kurulumsuz pakette veriler programın yanındaki `data` klasöründedir; orası için de böyledir.

| Ne | Ne kadar |
|---|---|
| Kullanıcılar: kullanıcı adı, ad soyad, yetki, parolanın özeti (Argon2), oluşturulduğu gün | Bir yönetici silene kadar |
| Oturumlar: yalnızca anahtarın özeti | 12 saat |
| Cihazlar, bölümler, planlar ve notlar; cihazlara ve ağ klasörlerine girmek için yazdığınız kullanıcı adları ve şifrelenmiş parolalar | Siz silene kadar |
| Denetim kaydı: kim girdi, kim ne zaman ne yaptı | Kendiliğinden silinmez. Kullanıcı silinse de kalır, yoksa bir şey kanıtlamazdı |
| Olaylar ve onları onaylayan kişinin adı | Cihaz silinene kadar. OTCenter'ın kendi olayları silinmez |
| Cihaz programları ve geçmişleri, sürümü ekleyen ve onaylayan kişinin adıyla. Köprüden gelen sürümlerde bu, Windows kullanıcı adı ve bilgisayarın adıdır | Liste cihazla birlikte silinir. Yedek klasöründeki dosyalar ve oradaki geçmişte yazan adlar biri elle silene kadar kalır |
| Köprüler: verdiğiniz ad, bilgisayarın adı, köprünün sürümü, son bağlantı zamanı | Siz kaldırana kadar |
| İşler (yedek alma, kopya, kart işi, yükleme), başlatan kişinin adıyla | Son 2000 iş; eskileri sunucu açılırken silinir |
| Panel ekranını kimin, ne zaman, hangi nedenle açtığı; yalnızca izleyenler de | Cihaz silinene kadar |
| Birinin kontrol ettiği ekranların kaydı: yalnızca görüntü, basılan tuşlar değil | 30 gün; değiştirilebilir ya da kapatılabilir. Yalnızca izlenen oturumların görüntüsü kaydedilmez |
| Panellerden alınan reçete ve kayıt dosyaları | Kayıt dosyaları 365 gün, değiştirilebilir; reçeteler cihaz silinene kadar |
| Hafıza kartı imajları, alan ve kartı doğrulayan kişinin adıyla | Dosyalar biri elle silene kadar, adlar cihaz silinene kadar |
| Cihazların yanıt süreleri | 30 gün |
| Sunucunun günlükleri | 14 gün |

Tarayıcı ya da pencere, oturum için bir çerez (12 saat), görünüm ayarlarını ve son açtığınız cihazları tutar. Pencere bunları, kendi boyutunu ve yerini `%LOCALAPPDATA%\OTCenter` klasöründe saklar. Köprü de kurulu olduğu bilgisayarda sunucunuzun adresini, kendi anahtarını ve izin verdiğiniz klasörlerin listesini aynı adlı klasöre yazar.

OTCenter, giren kişilerin IP adreslerini saklamaz. Bilgisayarın konumunu, kamerasını, mikrofonunu ve kişi listesini okumaz.

## Neler yapabilirsiniz

- **Görmek:** Her kullanıcı kendi hesabını Ayarlar'da görür. Yönetici bütün kullanıcıları ve denetim kaydını görür.
- **Düzeltmek ve silmek:** Yönetici **Ayarlar > Kullanıcılar** altında bir kullanıcının yetkisini ve parolasını değiştirir, hesabını kapatır ya da siler. Yazılmış bir ad değiştirilemez; kullanıcıyı silip yenisini ekleyin. Denetim kaydında, olaylarda, program geçmişinde ve yukarıdaki tabloda "kişinin adıyla" denen öteki kayıtlarda kullanıcı adı kalır.
- **Her şeyi silmek:** OTCenter'ı Windows'un uygulamalar listesinden kaldırırken verilerin silinmesini seçin. Sessiz kaldırmada veriler kalır; o zaman bir yönetici `C:\ProgramData\OTCenter` klasörünü silebilir. Başka klasördeki yedekler, ikinci kopyalar ve diğer Windows kullanıcılarının pencere ve köprü dosyaları elle silinir.

Fabrikada OTCenter'ı kim işletiyorsa kimlerin kullanıcı olarak ekleneceğine ve verileri kimin göreceğine o karar verir. Veriler çalışanlarla ilgiliyse ülkenizin yasaları onları bilgilendirmenizi isteyebilir. Biz bu verileri göremeyiz; bunlarla ilgili istekler o OTCenter'ı işletene yapılmalıdır.

## Tanıtım sayfası ve demo

`ubden.github.io/otcenter` altındaki sayfalar programdan ayrıdır. Sayaç, çerez ve reklam içermez; dil ve tema seçiminiz yalnızca tarayıcınızda durur. Demo bütünüyle tarayıcınızda çalışır, yazdıklarınız hiçbir yere gönderilmez. Sayfaları GitHub barındırır ve her web sunucusu gibi ziyaretçilerin IP adresini görür: [GitHub gizlilik bildirimi](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

## Bize yazarsanız

support@ubden.com adresine yazarsanız yazdıklarınız ve adresiniz bize ulaşır, size yanıt vermek için kullanılır. GitHub'da açılan kayıtları herkes görür. Parola ve fabrikanıza ait program göndermeyin.

## Değişiklikler

Program başka bir şey göndermeye ya da saklamaya başlarsa bu sayfa da değişir. Önceki hâllerin hepsi [dosyanın geçmişindedir](https://github.com/ubden/otcenter/commits/main/docs/gizlilik.md).
