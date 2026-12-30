# winget ve Microsoft Store: adım adım

OTCenter'ı `winget install` ile kurulabilir hâle getirmek ve Microsoft Store'a koymak için yapılacaklar. Hazır olanlar depoda durur. Hiçbir betik bir şey göndermez; hesap açan, sözleşme onaylayan ve gönderen kişi projenin sahibidir.

Ücretler ve kurallar Aralık 2026'da Microsoft'un sayfalarından okundu. Göndermeden önce bağlantılardan yeniden bakın.

Buradaki komutlar **PowerShell** içindir. Başka bir şey yazmıyorsa OTCenter'ın proje klasöründe çalıştırın. `<sürüm>` gibi yerlere kendi değerinizi yazın, `<` ve `>` işaretlerini de silin.

## Durum

**Bugün ikisine de gönderilemez.** Eksikler:

| Eksik | winget | Store |
|---|---|---|
| GitHub'da yayımlanmış bir sürüm | gerekli | gerekli |
| Windows 10 ve 11'de deneme. Kurulum dosyası yalnızca Windows Server 2022'de denendi | gerekli | gerekli |
| Kurulum dosyasında ve programlarda imza sertifikası | önerilir | gerekli |
| Kurulum dosyası için kendi sitenizde kalıcı bir adres | | gerekli |
| Microsoft geliştirici hesabı | | gerekli |

Hazır olanlar:

| Dosya | Ne |
|---|---|
| `installer/winget/make.mjs`, `texts.json` | Kurulum dosyasından winget bildirimlerini yapar ve denetler |
| `installer/store/listing.tr.md`, `listing.en.md` | Mağaza sayfasının metinleri, alan alan |
| `installer/store/submission.md` | Gönderimin diğer alanları, yaş derecesi, ilkeler ve denetleyene not |
| `installer/store/gorsel` | Mağaza logosu ve afişi. `web/scripts/media/store.mjs` yapar |
| `installer/store/check.mjs` | Metinlerin uzunluğunu ve görsellerin boyutunu denetler |
| [gizlilik.md](gizlilik.md), [privacy.md](privacy.md) | Gizlilik bildirimi |
| [kurulum-kodlari.md](kurulum-kodlari.md) | Sessiz kurulumun dönüş kodları |

## Maliyet

| Adım | Ücret |
|---|---|
| GitHub'da sürüm, sürüm anahtarı | Yok |
| winget'e gönderme | Yok |
| Microsoft geliştirici hesabı | [Yok](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account), kişi için de şirket için de. Kayıt <https://storedeveloper.microsoft.com> adresinden başlatılmalı |
| İmza sertifikası | Seçeneğe göre yılda 0 ile 400 dolar ve üstü, 5. adım |
| Kurulum dosyasının adresi | Kendi siteniz varsa ek ücret gerekmeyebilir; dosya yaklaşık 17 MB |

## 1. Şimdi mi, sonra mı

OTCenter gerçek bir cihazla denenmedi. Metinlerin hepsi bunu açıkça söylüyor, ama mağazada gören biri yine de üretimde kullanmaya kalkabilir. Microsoft da Store'a [yalnızca bitmiş programların](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/app-certification-process) gönderilmesini istiyor; "geliştirme aşamasında" yazan bir sayfa bu yüzden geri çevrilebilir. Bu cümleyi silmeyin; gerçek cihaz denemeleri bitene kadar bekleyin.

Önerimiz bu sıra: önce GitHub'da sürüm, sonra winget, [gerçek cihazlarla denendikten](saha-testi.md) sonra Store. Hesap ve sertifika zaman aldığı için onlara daha önce başlanabilir.

## 2. Belgeleri yayımlayın

winget bildirimleri ve mağaza sayfası şu dosyalara bağlantı verir. Göndermeden önce GitHub'daki `main` dalında olmaları gerekir:

- `docs/privacy.md`, `docs/gizlilik.md`
- `docs/kurulum-kodlari.md`, `docs/kurulum.md`
- `LICENSE`

Gizlilik bildirimini siz de okuyun. Koda bakılarak yazıldı, bir hukukçu görmedi.

## 3. Windows 10 ve 11'de deneyin

OTCenter kurulu olmayan bir bilgisayarda ya da sanal makinede, kurulum dosyasının bulunduğu klasörde, yönetici olarak açılmış PowerShell'de:

```
$k = Start-Process .\OTCenter-<sürüm>-setup.exe -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-', "/LOG=`"$env:TEMP\otcenter.log`"" -Wait -PassThru
$k.ExitCode
```

İkinci satır 0 yazmalı ([öteki kodlar](kurulum-kodlari.md)) ve OTCenter Başlat menüsünden açılmalı. İlk açılışı "Demo fabrika" ile tamamlayın, sonra Windows'un **Uygulamalar** listesinden kaldırın.

Deneme iyi geçince "yalnızca Windows Server 2022'de denendi" cümlesini şuralarda düzeltin: `installer/winget/texts.json`, `docs/kurulum.md`, `docs/surumler/<sürüm>.*.md`.

## 4. Sürüm anahtarı

Programın içinden güncellemeyi koruyan anahtardır, bir kez yapılır. Windows'un tanıdığı imza değildir. Nasıl saklanacağı [guncelleme.md](guncelleme.md#bir-kez-anahtar) içinde:

```
node installer/release-key.mjs new E:\otcenter-surum.pem
```

## 5. İmza sertifikası

Store, kurulum dosyasının ve içindeki bütün programların, Microsoft'un [güvendiği bir kurumdan](https://learn.microsoft.com/en-us/security/trusted-root/participants-list) alınmış sertifikayla [imzalanmasını ister](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/app-package-requirements). winget bunu istemez, ama imzasız dosyada Windows uyarı verir. Yeni bir sertifikada da uyarı bir süre sürebilir.

| Seçenek | Ücret | Bilinmesi gereken |
|---|---|---|
| [SignPath Foundation](https://signpath.org/) | Ücretsiz | Açık kaynak projeler için. Önce bir sürüm yayımlanmış olmalı. Programlar otomatik ve denetlenebilir biçimde derlenmeli, yani GitHub Actions gerekir. İmzada SignPath'in adı görünür. Sayfaya bir "Code signing policy" bölümü eklenir. [Koşullar](https://signpath.org/terms) |
| OV sertifikası | Yılda [150-300 dolar](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options) | Her ülkeden alınabilir. İmzada şirketin adı görünür. Anahtar bir USB aygıtında ya da kurumun sunucusunda durur |
| Azure Artifact Signing | Ayda [yaklaşık 10 dolar](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options) | Yalnızca [belirli ülkelerdeki](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart) kuruluşlara açık. Listede Türkiye yok. |
| EV sertifikası | Yılda 400 dolar ve üstü | OV'ye göre bir üstünlüğü kalmadı |

Türkiye'deki bir şirket için iki yol var: ücretsiz ama derlemeyi GitHub'a taşımayı gerektiren SignPath ya da ücretli OV.

**SignPath'i seçecekseniz önce Microsoft'a sorun.** Store kuralları güvenilen bir kurumun sertifikasını yeterli sayıyor, türünü belirtmiyor. Ama SignPath'te imzadaki ad ile mağazadaki yayıncı farklı olur; bunun kabul edilip edilmediğini bir sayfada bulamadık.

[Seçeneklerin anlatıldığı sayfada](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options) Azure, OV ve EV satırlarındaki "Store eligible: No" sözü bu sertifikaların Store'da geçmediği anlamına gelmez. Sayfa o satırların mağaza dışındaki dağıtımı anlattığını söylüyor; yayıncının imzaladığı EXE'nin kendi satırında "Yes" yazıyor.

Sertifika bu bilgisayarda kullanılacaksa derleme programları ve kurulum dosyasını kendisi imzalar. `signtool` Windows SDK ile gelir, ama komut olarak bulunması için klasörünü ilk satırdaki gibi eklemek gerekir. Parmak izi sertifikanın ayrıntılarında yazar, zaman damgası adresini sertifikayı veren kurum bildirir:

```
$env:Path += ';C:\Program Files (x86)\Windows Kits\10\bin\<SDK sürümü>\x64'
installer\build.ps1 -Key E:\otcenter-surum.pem -Sign 'signtool sign /sha1 <parmak izi> /fd SHA256 /tr <zaman damgası adresi> /td SHA256 $f'
```

Derleme yalnızca OTCenter'ın kendi programlarını imzalar. Pakete `restic.exe` ya da `rclone.exe` koyarsanız Store için onların da imzalı olması gerekir.

Windows imzası her zaman önce, sürüm anahtarının imzası sonra atılır. Kurulum dosyası sonradan imzalanırsa özeti değişir ve kurulu programlar güncellemeyi reddeder.

## 6. İlk sürüm

[guncelleme.md, "Her sürümde"](guncelleme.md#her-sürümde) adımlarını izleyin. Dosya bir kez yayımlandıktan sonra değiştirilmemeli: winget ve Store aynı baytları arar. Yanlış çıktıysa yeni bir sürüm numarasıyla yenisini çıkarın.

## 7. winget

1. Bildirimleri yapın. Betik, yayımladığınız kurulum dosyasını `installer\out` içinde arar:

   ```
   node installer/winget/make.mjs --date <yayımlandığı gün, 2027-01-31 gibi>
   ```

   Dört dosya `installer\out\winget\manifests\u\Ubden\OTCenter\<sürüm>` klasörüne yazılır.
2. Windows 10 ya da 11 bir bilgisayarda [denetleyin](https://learn.microsoft.com/en-us/windows/package-manager/package/repository) ve kurup kaldırın. OTCenter'ın gerçekten kullanıldığı bilgisayarda denemeyin:

   ```
   winget validate --manifest "<klasör>"
   winget settings --enable LocalManifestFiles
   winget install --manifest "<klasör>"
   winget uninstall --manifest "<klasör>"
   ```

   İkinci komut yönetici yetkisi ister. Paket henüz winget'in listesinde olmadığı için kaldırırken de adı değil klasörü verilir. Bitince `winget settings --disable LocalManifestFiles` ile kapatın.
3. <https://github.com/microsoft/winget-pkgs> sayfasında **Fork** deyin. Sonra OTCenter klasörünün dışında bir yerde:

   ```
   git clone --depth 1 --filter=blob:none --no-checkout https://github.com/<hesabınız>/winget-pkgs
   cd winget-pkgs
   git sparse-checkout set manifests/u/Ubden
   git checkout
   git checkout -b otcenter-<sürüm>
   xcopy /E /I "<OTCenter klasörü>\installer\out\winget\manifests\u\Ubden\OTCenter\<sürüm>" manifests\u\Ubden\OTCenter\<sürüm>
   git add manifests/u/Ubden
   git commit -m "New package: Ubden.OTCenter version <sürüm>"
   git push origin otcenter-<sürüm>
   ```

   Kayıttaki ad ve e-posta herkese görünür. Önce `git config user.email` ile hangi adresin yazılacağına bakın.
4. GitHub'da **pull request** açın, başlığı kayıttakiyle aynı olsun. Bir istekte tek paket ve tek sürüm bulunur.
5. İlk istekte Microsoft'un robotu katkı sözleşmesini (CLA) onaylamanızı ister. Okuyup siz onaylarsınız. Şirket adına çalışıyorsanız onu da sorar.
6. Dosya birkaç virüs programıyla taranır, denenir, sonra bir kişi bakar. Bir şey isterlerse 10 gün içinde yanıtlayın, yoksa istek kapanır.

Kabul edilince `winget install Ubden.OTCenter` çalışır. winget'in kendisi Windows 10'un 1809 ve sonrasında, Windows 11'de ve Windows Server 2025'te bulunur. OTCenter kendi kendini güncellediği için `winget upgrade --all` onu atlar; `winget upgrade Ubden.OTCenter` ise günceller.

Takılabileceği yerler:

- Kaldırma denenirken `C:\ProgramData\OTCenter` klasörünün kalması. Sessiz kaldırmada veriler bilerek bırakılır; sorarlarsa böyle açıklayın.
- İmzasız ve hizmet kuran bir dosyanın virüs programlarınca şüpheli bulunması. Bulursa [Microsoft'a inceletilebilir](https://www.microsoft.com/wdsi/filesubmission).

## 8. Microsoft Store

1. **Hesap.** <https://storedeveloper.microsoft.com> üzerinden açın. Program şirket adıyla yayımlanacaksa [şirket hesabı](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account) seçin; kişisel hesap sonradan şirket hesabına çevrilemez. Gerekenler: D-U-N-S numarası ya da şirketin resmî belgesi ve şirketin alan adında bir iş e-postası. Belgeyle doğrulama 2-5 iş günü sürebilir.
2. **Adres.** Kurulum dosyasını kendi sitenize koyun, örneğin `https://www.ubden.com/otcenter/<sürüm>/OTCenter-<sürüm>-setup.exe`. Adres [https olmalı, sürümü içermeli ve doğrudan dosyayı vermeli](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/upload-app-packages). GitHub'ın indirme adresi dosyayı doğrudan vermez, başka bir adrese yönlendirir; bu yüzden ona güvenmeyin. Dosya oradan kaldırılmamalı ve hiç değişmemeli. Denetleyin; ilk satırda 200 yazmalı, 301 ya da 302 değil:

   ```
   curl.exe -I https://www.ubden.com/otcenter/<sürüm>/OTCenter-<sürüm>-setup.exe
   ```

3. **İmza.** Dosyanın **Özellikler > Dijital İmzalar** sekmesinde imza görünmeli. `C:\Program Files\OTCenter` içindeki bütün `.exe` dosyaları için de böyle olmalı.
4. **Ekran görüntüleri.** Yayımlanan programdan, demo fabrika açıkken, 1920 x 1080 PNG olarak alın; Türkçe ve İngilizce için ayrı. Hangi sayfalar ve altyazılar olduğu `listing.*.md` dosyalarının sonunda.
5. **Denetim.** Metinlerde bir şey değiştirdiyseniz:

   ```
   node installer/store/check.mjs --write
   ```

6. **Gönderim.** [Partner Center](https://aka.ms/submitwindowsapp) içinde **New product > EXE or MSI app** ile başlayın, adı ayırın ve alanları `submission.md` ile iki `listing` dosyasından doldurun. Yaş derecesi anketini siz yanıtlarsınız; `submission.md` neyin neden "hayır" olduğunu yazar.
7. **Bekleme.** Denetim [en çok üç iş günü](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/app-certification-process) sürer. Geçerse program kendiliğinden yayımlanır.

Geri çevrilebileceği yerler, en önemlisi başta:

- **Hizmetler.** [İlke 10.2.4](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies), Microsoft'un olmayan Windows hizmetlerine bağımlılığa genel olarak izin vermediğini söylüyor. OTCenter hizmetini kendisi kurar ve onsuz çalışmaz. Durum açıklamada ve denetim notunda yazıyor, kararı Microsoft verir. Sertifikaya para ödemeden önce [destekten](https://aka.ms/windowsdevelopersupport) sormak yerinde olur.
- **Kaldırma.** Denetim, kaldırmanın [geride dosya ve klasör bırakmamasını](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/app-certification-process) istiyor. OTCenter sessiz kaldırmada verileri bilerek bırakır, çünkü fabrikanın yedekleri onların içindedir. Denetim notunda anlatılıyor, ama yetmeyebilir.
- **Yönetici yetkisi.** Denetim, standart bir kullanıcıyla da kurulabildiğine bakıyor. OTCenter o zaman Windows'un penceresinde yönetici parolası ister; buna izin var, ama yetkisi olmayan biri kuramaz.
- **Geliştirme aşaması.** 1. adımda anlatıldı.

Diğer ilkeler `submission.md` sonundaki tabloda.

**Neden MSIX değil?** Microsoft bu biçimdeki paketleri ücretsiz imzalar ve barındırır, yani sertifika ve adres gerekmezdi. Ama pakete Windows hizmeti koymak `packagedServices`, Local System hesabıyla çalışan hizmet için ayrıca `localSystemServices` izni ister ve Microsoft bunların Store'da [çoğu durumda onaylanmadığını](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations#restricted-capability-list) yazıyor. Programın kendi güncellemesi de o biçimde çalışmaz.

## Sonraki sürümlerde

1. Sürümü [guncelleme.md](guncelleme.md#her-sürümde) adımlarıyla çıkarın.
2. winget: GitHub'daki kopyanızda (fork) **Sync fork** deyin, eski `winget-pkgs` klasörünü silin ve 7. adımı yeni sürümle yineleyin. Kaydın ve isteğin adı bu kez `Update: Ubden.OTCenter to <sürüm>` olur.
3. Store: dosyayı yeni sürümün adresine koyun, eskisini silmeyin. Partner Center'da **Package URL** ve "What's new in this version" alanlarını güncelleyip yeniden gönderin.
4. Program artık başka bir şey gönderiyor ya da saklıyorsa iki gizlilik bildirimini de aynı sürümde düzeltin.

## Karar bekleyenler

| Soru | Neyi etkiler |
|---|---|
| Geliştirme aşamasındaki sürüm şimdi yayımlansın mı? | Her şeyi |
| İmza: SignPath mı, OV sertifikası mı? Önce Microsoft'un yanıtı | 5. adım, Store'un tamamı |
| Yayıncı kim, hangi ülkedeki hangi şirket? | Sertifika, geliştirici hesabı |
| Pencerede SmartScreen kapatılsın mı? Pencere yalnızca OTCenter'ı açar. Kapatılırsa [Microsoft'a giden veri](gizlilik.md#otcenter-penceresi) azalır ve bildirimdeki o bölüm kısalır | `crates/otc-desktop`, gizlilik bildirimi |
| Kaldırma değişsin mi? Örneğin içinde hiç cihaz olmayan bir kurulumun verileri sessiz kaldırmada da silinebilir | `installer/otcenter.iss`, winget ve Store denetimi |
| Kurulum kılavuzunun İngilizcesi yazılsın mı? Şimdi yalnızca Türkçe | winget sayfası, yabancı kullanıcılar |
