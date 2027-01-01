# Kurulum kılavuzu

Windows 10 veya Windows Server 2016 ve sonrası, 64 bit. Linux ve Mac için: [kurulum-linux-mac.md](kurulum-linux-mac.md).

> Hizmetler ve pencere, bu kılavuzdaki komutlarla bir Windows Server 2022 bilgisayarında denendi: kurma, çökme sonrası yeniden başlama, başarısız kurulumdan geri dönme, eski sürümün verileriyle güncelleme, kaldırma. Kurulum dosyası da aynı bilgisayarda denendi: kurma, güncelleme, yarıda kesilen güncellemeden dönme, eski sürümü reddetme, kaldırma, kalan verilerin üzerine yeniden kurma. Windows 10 ve 11'de deneme yapılmadı. Üretimdeki bir bilgisayara kurmadan önce başka bir bilgisayarda deneyin.

## Kurma

1. `OTCenter-<sürüm>-setup.exe` dosyasını çalıştırın. Windows yönetici izni ister.
2. **Kur** düğmesine basın. Başka soru yoktur. Diğer bilgisayarlardan da girilecekse önce güvenlik duvarı kutusunu işaretleyin.
3. Kurulum bitince OTCenter açılır.

Dosya imzalı değilse Windows tanımadığını söyler. Dosyanın inerken bozulmadığını şöyle anlarsınız: `certutil -hashfile OTCenter-<sürüm>-setup.exe SHA256` komutunun sonucu, dosyayla birlikte verilen `SHA256SUMS.txt` içindeki değerle aynı olmalı. İkisi de aynı yerden geldiği için bu, dosyayı bizim koyduğumuzu kanıtlamaz; dosyayı yalnızca OTCenter'ın kendi sayfasından alın. Programın içinden güncellemede ayrıca bizim imzamız denetlenir.

| Ne | Nerede |
|---|---|
| Programlar | `C:\Program Files\OTCenter` |
| Veriler, ayarlar, günlükler | `C:\ProgramData\OTCenter` |
| Yedekler | Başka yer seçmediyseniz `C:\ProgramData\OTCenter\backups` |
| Hizmetler | `OTCenter`, hafıza kartları için `OTCenterCard` |

OTCenter hizmeti Windows ile birlikte, kimse oturum açmasa da başlar. Pencereyi kapatmak onu durdurmaz. Veri klasörünü yalnızca hizmet ve yöneticiler açabilir. `OTCenterCard` yalnızca bir kart ya da güncelleme için gerekince çalışır; durmuş görünmesi normaldir.

OTCenter kendi penceresi için Microsoft Edge WebView2 Runtime kullanır. O yoksa normal tarayıcınızda açılır: <http://127.0.0.1:8470>.

## Mühendislik bilgisayarı

Programını yalnızca üreticinin yazılımına veren cihazlar için, o yazılımın kurulu olduğu bilgisayara köprü kurulur: [muhendislik-bilgisayari.md](muhendislik-bilgisayari.md).

## İlk açılış

Sırayla fabrika adı, yönetici hesabı, yedek klasörü, yedeklerin ikinci kopyası (atlanabilir) ve nasıl başlamak istediğiniz sorulur. "Demo fabrika" ile gerçek cihaz olmadan deneyebilirsiniz.

Sonunda bir **kurtarma kodu** gösterilir. Yazdırıp başka bir yerde saklayın; bu bilgisayar bozulursa kayıtlı cihaz parolaları yalnızca bu kodla açılır. Kod bir daha gösterilmez, ama Ayarlar sayfasından yenisi yapılabilir.

**Başka bir yedek klasörü seçecekseniz** önce, yönetici olarak açılmış bir komut isteminde iki hizmete de bildirin:

```
cd "C:\Program Files\OTCenter"
otcenter service install --backups "D:\Yedek"
otcenter-card service install --backups "D:\Yedek"
```

OTCenter yazamadığı bir klasörü seçerseniz bu komutu size gösterir. Bütün bir disk, Windows'un ve programların klasörleri kabul edilmez: hizmet oradaki her şeyi değiştirebilir hâle gelirdi.

Hizmet, bir kişinin bağladığı ağ sürücüsü harflerini (`Z:` gibi) görmez ve Masaüstü gibi kişisel klasörleri açamaz. Ağdaki bir yer için `\\sunucu\paylaşım` yazın.

## Diğer bilgisayarlardan girme

1. OTCenter'da **Ayarlar > Ağ erişimi** altında "Ağdan erişime izin ver" anahtarını açın. Bağlantı şifrelidir ve 8471 portunu kullanır.
2. Windows güvenlik duvarı izin vermelidir. Kurulumdaki kutuyu işaretlemediyseniz aynı kurulum dosyasını yeniden çalıştırıp işaretleyin; veriler durur.
3. Diğer bilgisayarda ayarlarda görünen adresi açın, örneğin `https://192.168.1.10:8471`.

Tarayıcı ilk seferde sertifikayı tanımadığını söyler. Gösterdiği parmak izi ayarlardakiyle aynıysa devam edin, değilse etmeyin.

Güvenlik duvarı kuralı yalnızca "özel" ağlarda ve etki alanında geçerlidir. Açılmıyorsa Windows'un ağ ayarlarına bakın: fabrika ağı "ortak" görünüyorsa "özel" yapın. OTCenter'ı internete açmayın.

## Güncelleme

**Programın içinden:** OTCenter yeni sürümü kendisi bulur; bir yönetici **Ayarlar > Hakkında** altında kurdurur ya da orada seçtiği saatte kendiliğinden kurulmasını ister. Sunucu önce süren yedeklerin ve kart işlerinin bitmesini bekler. Açık pencereyi kapatmanız gerekmez, yeni sürüm açılınca kendiliğinden yenilenir. Bunun için bilgisayarın GitHub'a ulaşabilmesi gerekir.

**Elle:** yeni kurulum dosyasını çalıştırın. Pencereyi kapatır, hizmetleri durdurur, programları değiştirir ve yeniden başlatır.

İkisinde de veriler, port ve yedek klasörü aynı kalır. Bu sırada, genellikle bir dakikadan kısa, cihazlar izlenmez.

- Elle güncellerken o anda bir cihazdan yedek alınıyorsa yarıda kalır ve başarısız görünür; sonra yeniden alın. İkinci kopya kaldığı yerden sürer.
- Hafıza kartına yazılıyorsa kurulum bekler, sonra vazgeçer. Yazma bitince yeniden deneyin.
- Daha eski bir sürüm, yenisinin üzerine kurulmaz: veritabanı artık eski sürümün okuyamayacağı biçimde olabilir.
- Yeni sürüm veritabanının biçimini değiştirecekse önce bir kopyasını yanına koyar, örneğin `otcenter.db.v7`. Bu yüzden ilk başlangıç birkaç dakika sürebilir ve diskte veritabanı kadar boş yer gerekir. Yer yoksa kopya alınmaz, günlüğe yazılır ve sunucu yine başlar.

### Önceki sürüme dönme

**Yeni sürüm başlamazsa** kurulum kendiliğinden geri döner: önceki programlar ve veritabanının güncellemeden önceki hâli yerine konur, OTCenter önceki sürümle çalışmayı sürdürür. Kurulum bunu söyler; güncelleme programın içinden istendiyse Olaylar sayfasında da yazar. Nedeni `C:\ProgramData\OTCenter\logs` altındaki son günlüktedir. Kurulumun kendi günlüğü, güncelleme programın içinden istendiyse `C:\Program Files\OTCenter\update\setup.log` dosyasıdır; elle yapıldıysa `%TEMP%` klasöründe `Setup Log` ile başlar.

**Güncelleme yarıda kesilirse** (elektrik gitti ya da kurulum zorla kapatıldı) OTCenter önceki sürümle çalışır; yalnızca yeni sürüm artık kaydedilmişse ve açılıyorsa o kalır ve güncelleme tamamlanmıştır. Hangisinin çalıştığı Ayarlar > Hakkında sayfasında yazar. Önceki programlar bu sırada `C:\Program Files\OTCenter\previous` klasöründen çalışıyor olabilir. O klasöre dokunmayın. Kesinti yeni sürümün ilk açılışına denk geldiyse ve o sürüm açılamıyorsa önceki sürümün dönmesi en az 5 dakika sürer; veritabanı büyükse daha uzun. Güncellemeyi uygun bir zamanda yeniden yapın, programlar yerine konur.

> Programın içinden güncelleme ve açılmayan bir sürümden geri dönme, Windows Server 2022'de gerçek hizmetlerle baştan sona denendi; GitHub'ın yerine kendi deneme sunucumuz vardı. Yayımlanmış bir sürümle henüz denenmedi. Yarıda kesilen güncelleme yalnızca hizmetlerin yerine geçen testlerle denendi.

**Yeni sürüm başlayıp sonradan sorun çıkarırsa** geri dönüş elle yapılır ve önceki sürümün kurulum dosyası gerekir:

1. OTCenter'ı Windows'un **Uygulamalar** listesinden kaldırın ve **Veriler kalsın** seçeneğini seçin.
2. Yönetici olarak açılmış bir komut isteminde veritabanının kopyasını arayın:

   ```
   cd C:\ProgramData\OTCenter
   dir otcenter.db*
   ```

   Aranan dosyanın adı `.v` ve tek bir sayıyla biter, örneğin `otcenter.db.v7`. Tarihi de bu güncellemenin günü olmalı. Böyle bir dosya yoksa ya da tarihi daha eskiyse ona dokunmayın ve 4. adıma geçin: bu güncelleme biçimi değiştirmemiştir. Kopya alınamadıysa sunucunun günlüğünde ya da kurulumun günlüğünde yazar; o zaman eski sürüm bu veritabanını açamaz.
3. Yeni veritabanını saklayıp kopyayı yerine koyun. İkinci satır yalnızca listede `otcenter.db-wal` varsa gerekir:

   ```
   ren otcenter.db otcenter.db.yeni
   ren otcenter.db-wal otcenter.db.yeni-wal
   ren otcenter.db.v7 otcenter.db
   ```

   Güncellemeden sonra kaydedilen cihazlar, olaylar ve ayarlar artık görünmez; `otcenter.db.yeni` içinde dururlar.
4. Önceki sürümün kurulum dosyasını çalıştırın. Bulduğu verileri kullanmayı sorarsa kabul edin.

## Kaldırma

Windows'un **Uygulamalar** listesinden OTCenter'ı kaldırın. Önce verilerin ne olacağı sorulur, sonra hizmetler ve güvenlik duvarı kuralı silinir:

- **Veriler kalsın:** önerilen seçenek. Sonraki kurulum bu verileri bulur ve sürer.
- **Verileri sil:** `C:\ProgramData\OTCenter` içindeki her şey, yedekler de dahil, kalıcı olarak silinir. Başka klasördeki yedekler ve ikinci kopyalar durur.

Sessiz kaldırmada (`/SILENT`) veriler her zaman kalır. Bir kurulum açıkken ya da güncelleme sürerken kaldırma başlamaz.

## Bilgisayarı kapatma

Hizmet kendiliğinden düzgün durur. **Hafıza kartına yazılırken bilgisayarı kapatmayın veya yeniden başlatmayın:** Windows yazmanın bitmesini beklemez. Kart o zaman boş görünür ve makineyi başlatmaz; aynı imajı yeniden yazın. Yazmadan önce kartta olanı saklamayı seçtiyseniz o kopya durur.

## Başka bilgisayara taşıma

Her iki yolda da **kurtarma kodu** gerekir.

**İkinci kopyanız varsa** (Ayarlar > İkinci kopya): eski bilgisayarda son bir kopya alın ve OTCenter'ı orada kapatın. Yeni bilgisayara OTCenter'ı kurun, ilk ekranda "Bu bilgisayara eski bir OTCenter'ı geri getir" bağlantısını açın. İş bitince ikinci kopya kapalı gelir; Ayarlar sayfasından yeniden açın.

**İkinci kopya yoksa** veri klasörü elle taşınır:

1. Eski bilgisayarda yönetici komut isteminde `net stop OTCenter` yazın ve `C:\ProgramData\OTCenter` klasörünü bir diske kopyalayın. Yedekler başka bir klasördeyse onu da alın.
2. Yeni bilgisayara OTCenter'ı kurun, ilk kurulum sorularını yanıtlamayın, pencereyi kapatın ve `net stop OTCenter` yazın.
3. Yeni bilgisayardaki `C:\ProgramData\OTCenter` klasörünün içini boşaltıp eskisini yerine koyun. Başka klasördeki yedekler aynı yola konmalıdır.
4. Yönetici komut isteminde:

   ```
   cd "C:\Program Files\OTCenter"
   otcenter recover
   otcenter service install
   ```

   İlk komut kurtarma kodunu sorar. İkincisi klasörün erişim haklarını düzeltir ve hizmeti başlatır.

   Yedekler başka bir klasördeyse son satırın yerine şu ikisini yazın:

   ```
   otcenter service install --backups "D:\Yedek"
   otcenter-card service install --backups "D:\Yedek"
   ```

## Unutulan parola

Başka bir yönetici, Ayarlar sayfasından yeni parola verebilir. Yoksa OTCenter'ın kurulu olduğu bilgisayarda yönetici olarak açılmış bir komut isteminde:

```
cd "C:\Program Files\OTCenter"
otcenter reset-password <kullanıcı adı>
```

Yeni parolayı yazıp Enter'a basın. Yazdıklarınız ekranda görünür. Hizmeti durdurmak gerekmez; o kullanıcının açık oturumları kapanır.

## Kurmadan deneme

`OTCenter-<sürüm>-portable.zip` dosyasını bir klasöre açıp `Baslat-Start.cmd` dosyasını çalıştırın. Yönetici izni gerekmez, veriler aynı klasörde `data` altında durur. Pencere kapanınca sunucu da durur ve cihazlar izlenmez. Bu bilgisayarda OTCenter hizmeti kuruluysa pencere onu açar, klasördeki verileri değil.

## Bir şey ters giderse

| Belirti | Bakılacak yer |
|---|---|
| Pencere "OTCenter hizmeti çalışmıyor" ya da "OTCenter hizmeti bir hatayla durdu" diyor | Penceredeki düğmeyle başlatın. Neden durduğu `C:\ProgramData\OTCenter\logs` altındaki son dosyada yazar |
| Kurulum "hizmet çalışmıyor" diyor | Kutudaki neden. 8470 portunu başka bir program kullanıyorsa onu kapatın ya da OTCenter'a başka bir port verin: yönetici komut isteminde `cd "C:\Program Files\OTCenter"`, sonra `otcenter service install --listen 127.0.0.1:9000`. Simgeler yeni adresi kendileri bulur; tarayıcıda <http://127.0.0.1:9000> yazın |
| `otcenter service install` hata veriyor | Daha önce çalışan sunucu yeniden başlatılır, farklı ayarlarla kurulmuşsa onlarla; iletinin sonunda bu yazar. Komut başka klasördeki yeni bir programı kurarken veritabanının biçimi değiştiyse önceki hâli yerine konur, değişmiş olanın adı da iletide yazar. Önceki hâli yerine konamazsa yeni program kurulu kalır, çünkü eskisi bu veritabanını açamaz. Bunlardan biri yapılamadıysa o da yazar, nedeni günlüktedir |
| "Başlamayı sürdürüyor" yazıyor | Sunucu on dakikadır başlıyor ama durmadı. Kapatmayın, günlüğe bakın ve `otcenter service status` ile izleyin |
| Komut "OTCenter'ın programları bu klasörün içinde" diyor | Veriler programlarla aynı klasörde. Hizmet programları değiştirememeli: programları `C:\Program Files\OTCenter` klasörüne taşıyıp komutu oradan, `--data` ile veri klasörünü göstererek çalıştırın. Programların altındaki ayrı bir `data` klasörü sorun değildir |
| `otcenter-card service install` "Program Files altında değil" diyor | Kart hizmeti bilgisayarda her şeyi yapabilir, bu yüzden programını yalnızca yöneticiler değiştirebilmelidir. Programların hepsini `C:\Program Files\OTCenter` klasörüne taşıyıp iki komutu da oradan çalıştırın |
| Kartlar görünmüyor | `otcenter-card service status`. Yedek klasörü değiştiyse yukarıdaki `otcenter-card service install` komutunu yeni klasörle çalıştırın |
| Kurulum "başka bir kullanıcıya ait" diyor | `C:\ProgramData\OTCenter` klasörünü başka biri hazırlamış. Veriler sizinse kutudaki `icacls` komutunu, sonra `otcenter service install` komutunu çalıştırın. Değilse klasörü başka yere taşıyıp yeniden kurun |
| Pencere "başka bir program kullanıyor" diyor | OTCenter hizmeti kurulu ama 8470 portunda başka bir program yanıt veriyor. Orada parolanızı yazmayın. O programı kapatamıyorsanız OTCenter'a yukarıdaki gibi başka bir port verin |
| Kurulum "önceki sürüm geri kondu" diyor | OTCenter önceki sürümle çalışıyor, acele gerekmez. Kutudaki nedeni ve sunucunun günlüğünü okuyun. Kurulum yeniden denenebilir |
| Kurulum "önceki sürüm geri kondu, ama o da çalışmıyor" diyor | Kutudaki neden, çoğu zaman 8470 portunu alan başka bir programdır. Onu kapatıp hizmeti başlatın ya da yukarıdaki gibi başka bir port verin |
| Kurulum "dönüş yolu hazırlanamadı" diyor | Hiçbir şey değişmedi ve sunucu yeniden başlatıldı. Kutudaki nedeni okuyun, virüs korumasının `C:\Program Files\OTCenter\previous` klasöründen dosya silip silmediğine bakın ve kurulumu yeniden deneyin |
| Kurulum "kurulu sürümün kopyası alınamadı" diyor | Hiçbir şey değişmedi. `C:` diskinde yer açın ya da programın klasöründeki dosyaları tutan virüs korumasına bakın |
| Pencere uzun süre "OTCenter güncelleniyor" diyor | Bir OTCenter kurulumu açık ve yanıt bekliyor olabilir. 15 dakika sonra pencere asıl durumu gösterir |
| Kurulumun günlüğü | Elle kurulumda `%TEMP%` klasöründe `Setup Log` ile başlayan dosya. Programın içinden güncellemede `C:\Program Files\OTCenter\update\setup.log`; yalnızca yöneticiler açabilir |
