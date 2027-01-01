# Microsoft Store gönderimi: sayfa metni dışındaki alanlar

Partner Center'da yeni bir **EXE or MSI app** gönderiminin alanları ve yanıtları. Sayfanın metinleri `listing.en.md` ve `listing.tr.md` dosyalarında. Sıra, maliyet ve bağlantılar [docs/magaza.md](../../docs/magaza.md) içinde.

Alan adları Microsoft'un Aralık 2026'da okunan belgelerinden alındı. Partner Center'ı açıp görmedik; ekranda başka bir ad ya da soru çıkarsa doğru olan ekrandır. Örneğin "Search terms" belgelerin bir yerinde "Keywords", "Product features" ise "App features" diye geçiyor.

## Availability · Yayın

| Alan | Yanıt |
|---|---|
| Product name | OTCenter |
| Markets | Hepsi |
| Discoverability | Mağazada bulunabilir |
| Pricing | Free |

## Properties · Özellikler

| Alan | Yanıt |
|---|---|
| Category | Business |
| Secondary category | Utilities + tools |
| Does this product access, collect or transmit personal information | **Yes.** Program kullanıcı adlarını ve kimin ne yaptığını sizin bilgisayarınızda saklar. Bize bir şey gelmez, ama soru saklamayı da kapsıyor. |
| Privacy policy URL | `https://github.com/ubden/otcenter/blob/main/docs/privacy.md` |
| Website | `https://www.ubden.com` |
| Support contact info | `support@ubden.com` |
| Phone, address | Şirketin kendi bilgileri. Mağazada görünebilir, depoya yazılmaz. |
| This app depends on non-Microsoft drivers or NT services | **İşaretli.** İki Windows hizmeti kurar. Sürücü (driver) kurmaz. |
| This app has been tested to meet accessibility guidelines | İşaretsiz. Bu ölçüyle denenmedi. |
| This product supports pen and ink input | İşaretsiz |
| This product incorporates generative AI features | İşaretsiz. Programda yapay zekâ yok. |
| System requirements | Klavye ve fare işaretlenir. Bellek, işlemci ve ekran kartı boş kalır; en az değerler ölçülmedi. |

## Age ratings · Yaş derecesi

Anketi IARC hazırlıyor, sorularını görmedik. İlk soru programın türüdür: oyun ya da sosyal ağ değil, yardımcı program ya da iş aracı seçilir. Ankete yazılan yayıncı adı ve e-posta IARC ile paylaşılır; `support@ubden.com` yazın.

| Konu | Yanıt | Neden |
|---|---|---|
| Şiddet, korku, cinsellik, küfür, uyuşturucu, kumar | Hayır | Hiçbiri yok |
| Satın alma, reklam, ödül kutusu | Hayır | Program ücretsiz, içinde satış ve reklam yok |
| Kullanıcıların birbirini bulması, yazışması, içerik paylaşması | Hayır | Sohbet ve herkese açık içerik yok. Kullanıcıları fabrikanın yöneticisi ekler |
| Konum paylaşma | Hayır | Program konum okumaz. Kat planındaki yerleri kullanıcı koyar |
| Kişisel bilgilerin başkalarına verilmesi | Hayır | Bilgiler kullanıcının bilgisayarında kalır |
| Tarayıcı ya da sınırsız internet erişimi | Hayır | Pencere yalnızca OTCenter'ı açar; dış bağlantılar normal tarayıcıya gider |

## Packages · Kurulum dosyası

| Alan | Yanıt |
|---|---|
| Package URL | `https://www.ubden.com/…/OTCenter-<sürüm>-setup.exe`. **Adres henüz yok.** Sürümü içermeli, doğrudan dosyayı vermeli, içeriği sonradan değişmemeli. GitHub'ın indirme adresi başka bir adrese yönlendirir, doğrudan bağlantı sayılmayabilir. |
| Architecture | x64 |
| Languages | en-us, tr-tr |
| App type | EXE |
| Installer parameters | `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-` |

**Installer handling**, dönüş kodları:

| Durum | Kod |
|---|---|
| Installation successful | 0 |
| Installation cancelled by user | 2, 5 |
| Reboot required | 8 |
| Application already exists, Installation already in progress, Disk space is full, Network failure, Package rejected during installation | Boş. Kurulumun bunlar için ayrı bir kodu yok; ağa da çıkmaz. |
| Diğer kodlar: 1, 3, 4, 7, 10, 11 | Açıklama adresi: `https://github.com/ubden/otcenter/blob/main/docs/kurulum-kodlari.md` |

## Notes for certification

Sınır: 2000 karakter. Şimdi: 2000.

Denetleyen kişinin okuyacağı not. Müşteriler görmez.

```text
OTCenter watches the PLCs, panels and IoT boards of a plant. You need no device and no account from us: the first start creates the administrator account, and a demo plant with virtual devices is included.

HOW TO TRY IT
1. Open OTCenter from the Start menu.
2. Plant: any name. Administrator: any name and a password of at least 10 characters. Backups: keep the folder. Second copy: "Do it later". First devices: "Demo plant", then "Finish setup".
3. A recovery code is shown once. Confirm that you kept it.
4. The page Plant shows the virtual devices. They run inside the program on addresses 127.77.x.x and do not touch your network.
5. Settings > Demo plant: "Change the program" of "Paletleme PLC". After a short time the page of this device has a new version under "Program history".
6. Page of the device "Dolum paneli", tab "Screen", "Watch": the screen of a virtual panel.

SERVICES (POLICY 10.2.4)
OTCenter installs and uses two NT services of its own. OTCenter: the server. It watches the devices also when nobody is signed in. OTCenterCard: works with memory cards and installs updates that we have signed. It runs only when needed; "stopped" is normal. Both need administrator rights to be installed. No drivers are installed.

DEVICES
OTCenter only reads from devices, with three exceptions that need a permission: loading an ESP board, restoring an earlier program into a controller, and controlling a panel over VNC.

NETWORK
The server listens on 127.0.0.1:8470 only, until an administrator allows other computers. Once a day it asks api.github.com for a newer version. This can be switched off under Settings > About.

REMOVAL
Removing OTCenter deletes the programs and both services. A person is asked whether to delete the data too. A silent removal keeps it, because it holds the backups of the plant. It is in C:\ProgramData\OTCenter and can be deleted by an administrator.

STATE
In development, tried with its own simulators and not with real devices. The description says so.
```

## İlkelere karşı durum

[Mağaza ilkeleri](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies) sürüm 7.20 içinden OTCenter'ı ilgilendirenler. "Açık" olanlar bitmeden göndermeyin.

| İlke | Durum |
|---|---|
| 10.1.1 Sayfa programı ve sınırlarını doğru anlatmalı | Tamam. Geliştirme aşamasında olduğu ve yalnızca simülatörlerle denendiği açıklamanın başında yazıyor. |
| 10.1.2 Program tam çalışır durumda olmalı | **Karar Microsoft'un.** [Denetim sayfası](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/app-certification-process) yalnızca bitmiş programların gönderilmesini istiyor; geliştirme aşamasındaki bir programı kabul etmeyebilir. |
| 10.1.3 Arama terimlerinde başka ürün adı olmamalı | Tamam, `check.mjs` denetliyor. |
| 10.2.4 Microsoft'un olmayan hizmet ve sürücüler | **En büyük risk.** İlke, Microsoft'un olmayan Windows hizmetlerine bağımlılığa genel olarak izin vermiyor ve bildirilmesini istiyor. OTCenter kendi hizmetini kendisi kurar; bunun kapsama girip girmediğine Microsoft karar verir. Açıklamanın başında ve denetim notunda yazıyor. |
| 10.2.2 Program sonradan başka bir şeye dönüşmemeli | Program kendi yeni sürümünü GitHub'dan alıp kurabilir; yalnızca bizim imzaladığımız kurulur, kendiliğinden kurma başta kapalıdır. Denetim notunda yazıyor. |
| 10.2.7 Program temiz kaldırılabilmeli | **Karar gerekli.** Denetim, geride dosya ve klasör kalmamasına bakıyor. Sessiz kaldırmada veriler bilerek kalır. Nedeni notta yazıyor; kabul edilmezse kaldırmanın değişmesi gerekir. |
| 10.2.9 Kurulum dosyası ve içindeki bütün programlar imzalı olmalı, adres sürüm içermeli, dosya değişmemeli | **Açık.** İmza sertifikası ve kalıcı adres yok. Her yeni sürümün adresi Partner Center'a da yazılmalı; GitHub'da yayımlamak yetmez. |
| 10.3 Program denenebilmeli | Demo fabrika ile denenir. **Windows 10 ve 11'de henüz denenmedi, açık.** |
| 10.5.1 Gizlilik bildirimi olmalı | Metin hazır: `docs/privacy.md`. Depoya konunca adresi çalışır. |
| 10.7 Her dilin kendi sayfası olmalı | Tamam: İngilizce ve Türkçe. Demo cihazlarının adları yalnızca Türkçe. |
| 10.14 Şirketler şirket hesabı açmalı | **Açık.** Yayıncı adı bir şirket adı gibi görünüyorsa da şirket hesabı istenir. |
| 11.2 Başkasının markası ve içeriği | Mağaza görsellerinde marka yok, metinde üretici adı geçmiyor. Ekran görüntülerinde ürün adları düz yazıyla görünür. |
| 11.3 İnsana ve mala zarar verme riski olmamalı | **Karar Microsoft'un.** OTCenter cihazları okur. Cihazı değiştirebilen üç iş var: ESP kartına program yüklemek, eski bir programı denetleyiciye geri yüklemek ve panel ekranını yönetmek; üçü de yetki ister ve kaydedilir. Geri yükleme yalnızca simülatörde denendi. Açıklama, üretimdeki makinelerde kullanılmamasını söylüyor. |
