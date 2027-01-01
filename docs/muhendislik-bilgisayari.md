# Mühendislik bilgisayarı

Bazı cihazlar programını yalnızca üreticinin yazılımına verir. O yazılım bir mühendislik bilgisayarında kuruluysa OTCenter onu köprü üzerinden başlatabilir: cihazın programını okutur, eski bir sürümü geri yükletir, kapalı bir projeyi okunabilir dosyalara çevirtir ya da çalışan bir bilgisayarın imajını aldırır.

> **Buradaki betiklerin hiçbiri üreticinin yazılımıyla henüz çalıştırılmadı.** Üreticilerin belgelerine göre yazıldılar ve yalnızca bizim yaptığımız taklit programlarla denendiler. İlk denemeyi masadaki yedek bir cihazda yapın, çalışan bir makinede değil. Yükleyen betikler bu yüzden kendiliğinden çalışmaz: siz satırın sonuna deneme anahtarını ekleyene kadar reddederler.

OTCenter cihazın programını doğrudan alabiliyorsa bunlara gerek yoktur. Hangi cihazda doğrudan alındığı [README](../README.md) içindeki tabloda yazar.

## Köprüyü eşleme

1. OTCenter'da **Ayarlar > Ağ erişimi** altında ağdan erişimi açın.
2. **Ayarlar > Köprüler** altında **Köprü ekle** deyin ve bilgisayarın adını yazın.
3. Ekranda çıkan komutu mühendislik bilgisayarında çalıştırın. `--allow`, OTCenter'ın okuyabileceği proje klasörüdür; kendi klasörünüzü yazın: `otcenter-bridge pair <kod> --allow "C:\Projeler"`
4. Köprüyü başlatın: `otcenter-bridge run`

Köprünün programı `otcenter-bridge.exe`, OTCenter ile birlikte `C:\Program Files\OTCenter` klasörüne kurulur. Üretici yazılımlarının çoğu açık bir Windows oturumu ister. Köprüyü o yazılımı kullanan kişinin oturumunda çalıştırın ve oturumu kapatmayın.

## Bir programı kurma

Neyin başlatılabileceğine yalnızca o bilgisayarın sahibi karar verir. OTCenter programı adıyla başlatır, satırını göremez ve değiştiremez.

```
otcenter-bridge tool add "<ad>" --for read|write|export|image [--minutes N] [--folder <klasör>] -- <programın tam yolu> bağımsız değişkenler
```

| `--for` | İşi | Dosyalar |
|---|---|---|
| `read` | Cihazdan okur | `{folder}` boştur, program okuduğunu oraya bırakır |
| `write` | Cihaza yükler | Yüklenecek sürümün dosyaları `{folder}` içindedir |
| `export` | Projeyi çevirir | `{project}` okunur, okunabilir dosyalar `{folder}` içine yazılır |
| `image` | Disk imajı alır | `{folder}` içine tek bir dosya bırakır |

- **Yerler:** `{folder}`, `{project}` (yalnızca `export`), `{address}` cihazın adresi, `{port}`, `{name}` cihazın OTCenter'daki adı, `{extra}` cihaz ayarlarındaki **Ek bilgi**. Hepsini çift tırnak içinde yazın. Değeri olmayan bir yer kullanılırsa program başlatılmaz.
- **Ek bilgi** içinde `\ ( ) # @ % &` gibi işaretler ve tırnak kabul edilmez. Her cihazda bir tane vardır; okuyan ve yükleyen program aynı değeri alır.
- **Parola** satıra yazılmaz. Cihaz ayarlarına girilir, programa ortam değişkeni olarak gider: `OTC_USER` ve `OTC_PASSWORD`.
- **Süre:** `--minutes` yazılmazsa 30, imajda 360 dakika. Süre dolunca program zorla kapatılır. Yükleme sırasında bu, cihazda yarım program bırakabilir; süreyi bol verin.
- **Çıkış kodu:** 0 iş bitti, 3 cihaz ya da proje korumalı, 4 cihaz yanıt vermiyor, 5 parola kabul edilmedi, 6 program işi baştan reddetti, başka her sayı hata. 3, 4, 5 ve 6 ayrıca cihaza **hiçbir şey yazılmadığını** söyler. Programın yazdığı son satır OTCenter'da görünür, iş başarılı bitince de.
- **Çeviri başarısız olursa** proje yine saklanır ve hata izlenen klasörde görünür. Köprü çeviriyi bir saat sonra yeniden dener.
- **Köprüyü kapatmak:** okuma, çeviri ve imaj durdurulur, süren yükleme sonuna kadar beklenir. Yarıda kapanan programlardan kalan geçici dosyaları köprü iki gün sonra siler. Adı `otc-before-` ile başlayanlara dokunmaz: onlarda yüklemeden önce cihazda olan program durur.

Kurulanları `otcenter-bridge tool list` gösterir, `otcenter-bridge tool remove "<ad>"` kaldırır. Çalışan köprü değişikliği kendisi fark eder.

Sonra cihazın bağlantı ayarlarında **Üreticinin programı, mühendislik bilgisayarında** seçeneğine geçin, **Cihazdan okuyan program** ve **Cihaza yükleyen program** alanlarını doldurun. `export` programı izlenen proje klasöründe, **Açık biçime çeviren program** altında seçilir.

## Hazır betikler

`engineering` klasörünü olduğu gibi `C:\OTCenter\engineering` içine kopyalayın; betikler yanlarındaki dosyaları kullanır. ZIP olarak indirdiyseniz Windows `.ps1` dosyalarını engeller. İçlerine baktıktan sonra engeli PowerShell'de kaldırın: `Get-ChildItem C:\OTCenter\engineering -Recurse | Unblock-File`

Aşağıdaki satırlarda tırnak içindeki adı, programların klasörlerini, sürümleri ve `<network card>` yerini kendinize göre değiştirin. Hiçbir betik parola, koruma ya da kilit aşmaz.

### Siemens

| Ne için | Okur | Çevirir | Yükler | Gereken yazılım |
|---|---|---|---|---|
| S7-1200, S7-1500 (TIA Portal) | İstasyon, `station.zapNN` | Bloklar metin olarak | Yazılım; güvenlik CPU'su reddedilir | TIA Portal V16 ve üstü, Openness seçeneği. Yükleme V16'da yok |
| S7-1200, S7-1500, paneller (SIMATIC Automation Tool) | Tam yedek, `.s7pbkp` | yok | Aynı yedek | Automation Tool SDK V5.0 (ücretli), .NET 8 SDK |
| S7-300, S7-400 (STEP 7) | CPU'daki bloklar | Projeyi AWL metnine | yok | STEP 7 V5.5 ile V5.7 arası |

**TIA Portal.** Önce programlar sizin TIA Portal sürümünüz için derlenir (ilk satır). Windows kullanıcınız `Siemens TIA Openness` grubunda olmalı. V20 ve öncesinde klasör `...\Portal V20\PublicAPI\V20` biçimindedir. Yükleme istemiyorsanız `-WithDownload` yazmayın. İkinci ve üçüncü satırı ekran başında bir kez çalıştırın: TIA Portal izin sorar, ikincisi ağ kartlarının adını da listeler. `--out` için önce boş bir klasör açın. Ek bilgi: PLC'nin projedeki adı.

```
powershell -NoProfile -ExecutionPolicy RemoteSigned -File C:\OTCenter\engineering\siemens\siemens-tia-build.ps1 -PublicApi "C:\Program Files\Siemens\Automation\Portal V21\PublicAPI\V21\net48" -Out C:\OTCenter\tools -WithDownload
C:\OTCenter\tools\siemens-tia-read.exe interfaces --out C:\bos-klasor
C:\OTCenter\tools\siemens-tia-download.exe open
otcenter-bridge tool add "TIA Portal read" --for read --minutes 60 -- C:\OTCenter\tools\siemens-tia-read.exe upload --address "{address}" --interface "<network card>" --out "{folder}"
otcenter-bridge tool add "TIA Portal text" --for export --minutes 60 -- C:\OTCenter\tools\siemens-tia-read.exe export --project "{project}" --out "{folder}"
otcenter-bridge tool add "TIA Portal load" --for write --minutes 180 -- C:\OTCenter\tools\siemens-tia-download.exe load --project "{folder}" --plc "{extra}" --address "{address}" --interface "<network card>" --what software --allow-stop
```

**SIMATIC Automation Tool.** `C:\SatSdk\Bin`, açılmış SDK'nın `Bin` klasörüdür. Üçüncü satır ağ kartlarının adını listeler; o da boş bir klasör ister. Ek bilgi: cihazın kendi bildirdiği ad.

```
dotnet build C:\OTCenter\engineering\siemens\siemens-sat.csproj -c Release -p:Tool=siemens-sat-read -p:SatSdk="C:\SatSdk\Bin" -o C:\OTCenter\tools\sat-read
dotnet build C:\OTCenter\engineering\siemens\siemens-sat.csproj -c Release -p:Tool=siemens-sat-restore -p:SatSdk="C:\SatSdk\Bin" -o C:\OTCenter\tools\sat-restore
C:\OTCenter\tools\sat-read\siemens-sat-read.exe interfaces --out C:\bos-klasor-2
otcenter-bridge tool add "SIMATIC backup" --for read --minutes 60 -- C:\OTCenter\tools\sat-read\siemens-sat-read.exe backup --interface "<network card>" --address "{address}" --out "{folder}"
otcenter-bridge tool add "SIMATIC restore" --for write --minutes 180 -- C:\OTCenter\tools\sat-restore\siemens-sat-restore.exe restore --interface "<network card>" --address "{address}" --file "{folder}" --name "{extra}" --allow-stop
```

Yedek alırken CPU'nun durup durmadığı belgede yazmıyor. Okuyan betik bu yüzden STOP'ta olmayan CPU'yu reddeder; yedek bir CPU'da denedikten sonra `--allow-in-run` ekleyin. Panel, yedek sırasında görüntüsünü kapatır; bunu kabul ediyorsanız `--allow-runtime-stop` ekleyin.

**STEP 7.** Hangi CPU'nun okunacağını proje belirler, OTCenter'daki adres değil. Her CPU için ayrı satır kurun; `-OnlyFor` o CPU'nun adresidir. Parolalı CPU okunamaz.

```
otcenter-bridge tool add "STEP 7 read Line1" --for read --minutes 60 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\siemens\siemens-step7-read.ps1" -Action upload -Project D:\Projects\Line1\Line1.s7p -Program "S7 Program(1)" -Device "{address}" -OnlyFor 192.0.2.10 -Out "{folder}"
otcenter-bridge tool add "STEP 7 text" --for export --minutes 60 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\siemens\siemens-step7-read.ps1" -Action export -Project "{project}" -Out "{folder}"
```

### Rockwell

| Ne için | Okur | Çevirir | Yükler | Gereken yazılım |
|---|---|---|---|---|
| ControlLogix, CompactLogix | `.ACD`, L5X, metin | `.ACD` ya da L5X dosyasını metne | Bütün program; güvenlik denetleyicisi reddedilir | Studio 5000 V33 ve üstü, Logix Designer SDK, Python 3.12 ve üstü |
| SLC 500, MicroLogix | `.RSS`, merdiven metni | `.RSS` dosyasını metne | Bütün program, veri tabloları da | RSLogix 500 V5.50 ve üstü, RSLinx Classic |

Yüklemeden önce bir kişi denetleyiciyi **Program** konumuna alır; betik konumu değiştirmez. Zorlama (force) varsa yükleme reddedilir. Ek bilgi: denetleyicinin programdaki adı. SLC ve MicroLogix'te hangi işlemcinin yanıt vereceğini `.RSS` içinde kayıtlı iletişim ayarı belirler; dosyanın adı işlemcinin adıyla aynı olmalıdır. `-Keep` ve `--keep` klasörünü önce siz açın: yüklemeden önceki program orada da kalır.

```
otcenter-bridge tool add "Logix read" --for read --minutes 60 -- "C:\Program Files\Python312\python.exe" "C:\OTCenter\engineering\rockwell\rockwell-logix-read.py" upload --path "AB_ETH-1\{address}" --out "{folder}"
otcenter-bridge tool add "Logix export" --for export --minutes 60 -- "C:\Program Files\Python312\python.exe" "C:\OTCenter\engineering\rockwell\rockwell-logix-read.py" export --project "{project}" --out "{folder}"
otcenter-bridge tool add "Logix load" --for write --minutes 180 -- "C:\Program Files\Python312\python.exe" "C:\OTCenter\engineering\rockwell\rockwell-logix-load.py" --project "{folder}" --path "AB_ETH-1\{address}" --confirm "{extra}" --keep "D:\OTCenter before a load"
otcenter-bridge tool add "RSLogix 500 read" --for read -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\rockwell\rockwell-rslogix500-read.ps1" -Action upload -Project "D:\RSS\{extra}.RSS" -Confirm "{extra}" -Out "{folder}"
otcenter-bridge tool add "RSLogix 500 export" --for export -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\rockwell\rockwell-rslogix500-read.ps1" -Action export -Project "{project}" -Out "{folder}"
otcenter-bridge tool add "RSLogix 500 load" --for write --minutes 120 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\rockwell\rockwell-rslogix500-load.ps1" -Project "{folder}" -Confirm "{extra}" -Keep "D:\OTCenter before a load"
```

Rafın 0. yuvasındaki Logix için yol `"AB_ETH-1\{address}\Backplane\0"` olur. Üç yerde de FactoryTalk Linx'te gördüğünüz yolu yazın.

### Schneider

| Ne için | Okur | Çevirir | Yükler | Gereken yazılım |
|---|---|---|---|---|
| M340, M580, Premium, Quantum (Control Expert) | `application.sta` | `.stu`, `.sta` dosyalarını `.xef` metnine | yok | Control Expert ya da Unity Pro, lisansıyla |
| M340, M580, Momentum (Unity Loader) | `.sta`, olmazsa `.stm` | yok | yok | Unity Loader, `UlUmas.exe` |
| M221, yalnızca USB | `application.smbk` | yok | yok | Machine Expert - Basic, `TransferToolBasic.exe` |

Control Expert ile okurken Ek bilgi, aynı denetleyici ailesinden bir projenin adıdır (`D:\Projects` içinde, `.stu` olmadan). `.stm` dosyasını Control Expert açamaz. M221'de hangi denetleyicinin okunduğunu araç söylemez; yalnızca bir USB kablosu takılı olsun.

```
otcenter-bridge tool add "Control Expert read" --for read --minutes 60 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\schneider\control-expert-read.ps1" -Action upload -Project "D:\Projects\{extra}.stu" -Address "{address}" -Folder "{folder}"
otcenter-bridge tool add "Control Expert export" --for export --minutes 60 -- C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\schneider\control-expert-read.ps1" -Action export -Project "{project}" -Folder "{folder}"
otcenter-bridge tool add "Unity Loader read" --for read --minutes 60 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\schneider\unity-loader-read.ps1" -Tool "C:\Program Files (x86)\Schneider Electric\Unity Loader\UlUmas.exe" -Address "{address}" -Folder "{folder}"
otcenter-bridge tool add "M221 read" --for read -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\schneider\m221-read.ps1" -Tool "C:\Program Files (x86)\Schneider Electric\EcoStruxure Machine Expert-Basic\TransferToolBasic.exe" -Folder "{folder}"
```

### Mitsubishi

| Ne için | Okur | Çevirir | Yükler | Gereken yazılım |
|---|---|---|---|---|
| GOT2000, GOT SIMPLE panelleri | `project.GTXS` | yok | Aynı paket | GT Works3 ile gelen Data Transfer Tool, yönetici yetkisi |

Üretici bu aracı sanal bilgisayarda ve uzak masaüstünde desteklemiyor. Parolalı panel okunmaz ve yüklenmez, çünkü araç parolayı yalnızca komut satırında açıkta alıyor. Araç panelin adını söylemez: yüklemeden önce adresi iki kez denetleyin. Yükleme sırasında panelin ekranı gider.

```
otcenter-bridge tool add "GOT read" --for read -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\mitsubishi\got-read.ps1" -Tool "C:\Program Files\MELSOFT\DataTransfer\DtComm2000.exe" -Address "{address}" -Folder "{folder}"
otcenter-bridge tool add "GOT load" --for write --minutes 120 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\mitsubishi\got-load.ps1" -Tool "C:\Program Files\MELSOFT\DataTransfer\DtComm2000.exe" -Address "{address}" -Folder "{folder}"
```

### CODESYS

| Ne için | Okur | Çevirir | Yükler | Gereken yazılım |
|---|---|---|---|---|
| CODESYS V3.5 ve ona dayanan ürünler | Denetleyicideki kaynak arşivi | Projeyi `.export` ve `.xml` metnine | Bir uygulama, başlangıç uygulaması ve kaynak | CODESYS 3.5 SP12 ve üstü ya da Automation Builder 2.x |
| CODESYS V2.3 | yok | `.pro` dosyasını `.exp` metnine | yok | CODESYS V2.3 |

Kaynak arşivi ancak biri onu denetleyiciye göndermişse vardır ve **çalışan programla aynı olmayabilir**. Yüklemeden önce bir kişi uygulamayı durdurur. Ek bilgi, denetleyicinin CODESYS ağ taramasında görünen adıdır; okuma için `D:\Projects` içinde aynı adla bir proje bulunmalıdır.

```
otcenter-bridge tool add "CODESYS source" --for read --minutes 60 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\run-codesys.ps1" -Exe "C:\Program Files\CODESYS 3.5.20.0\CODESYS\Common\CODESYS.exe" -ProfileName "CODESYS V3.5 SP20" -Script codesys_read.py action=source open=yes "project=D:\Projects\{extra}.project" "address={address}" "folder={folder}"
otcenter-bridge tool add "CODESYS export" --for export --minutes 60 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\run-codesys.ps1" -Exe "C:\Program Files\CODESYS 3.5.20.0\CODESYS\Common\CODESYS.exe" -ProfileName "CODESYS V3.5 SP20" -Script codesys_read.py action=export "project={project}" "folder={folder}"
otcenter-bridge tool add "CODESYS load" --for write --minutes 180 -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\run-codesys.ps1" -Exe "C:\Program Files\CODESYS 3.5.20.0\CODESYS\Common\CODESYS.exe" -ProfileName "CODESYS V3.5 SP20" -Script codesys_load.py "folder={folder}" "address={address}" "confirm={extra}"
otcenter-bridge tool add "CODESYS V2.3 export" --for export -- C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "C:\OTCenter\engineering\codesys\codesys23-export.ps1" -Exe "C:\Program Files (x86)\3S Software\CoDeSys V2.3\codesys.exe" -Project "{project}" -Folder "{folder}"
```

**Hazır betiği olmayanlar.** Mitsubishi PLC, Omron, Delta, Weintek, FATEK ve LS için komutla okuma ya da yükleme anlatan bir üretici belgesi bulamadık. Bu cihazlarda projenin durduğu klasörü izletin.

**Program değişmediği hâlde her gece yeni sürüm oluşuyorsa** cihaz ayarlarında **Yalnız okunabilir dosyaları karşılaştır** anahtarını açın. Logix okuma satırına ayrıca `--no-l5x` ekleyin.

## İlk yükleme

Hiçbir yükleme betiği cihaza başlat komutu vermez; bunu makinenin başındaki kişi yapar. Cihaz yine de kendiliğinden çalışabilir: SIMATIC yedeğinden sonra CPU'nun hangi konumda kaldığı belgede yazmıyor, GOT paneli yeniden başlar. Yükleme bitene kadar makinenin yanında kimse çalışmasın.

1. Yedek cihazı masaya koyun. Çıkışlarına motor, vana ya da ısıtıcı bağlı olmasın.
2. Önce yalnızca okuyan programı kurun ve deneyin. Okunan dosyayı üreticinin yazılımıyla açın.
3. Yükleyen satırı kurun ve satırın sonuna anahtarı ekleyin. TIA Portal, SIMATIC ve Logix için `--tried-on-spare`; RSLogix 500, GOT ve CODESYS için `-TriedOnSpare`. Anahtar ilk denemede de gerekir. Denemeler bitene kadar satırı yalnızca masadaki cihazda kullanın.
4. **Cihaza geri yükle** ile deneyin. OTCenter cihazın adını ve makinenin güvenli olduğunu sorar, önce bugünkü programı okur, yükletir, sonra cihazı yeniden okur.
5. Üreticinin yazılımıyla bağlanıp doğru programın yüklendiğini görün. Sonra yanlış bir Ek bilgi, yanlış parola ve çekilmiş ağ kablosuyla da deneyin; hiçbirinde "tamam" dememeli.
6. Hepsi doğruysa satırı gerçek makine için kullanın. Bir şey yanlışsa satırı kaldırın ve bize yazın.

## Çalışan bilgisayarın imajı

Köprü, imajı alınacak bilgisayarın kendisinde ve **yönetici olarak** çalışmalı. `--folder`, kopyalanan diskten başka bir diskte, yeterince boş yeri olan bir klasördür. İmaj, cihazın sayfasında **Çalışırken imaj al** ile başlatılır. Programları kendiniz indirirsiniz, OTCenter ile gelmezler. Bu satırlar da gerçek bir bilgisayarda henüz denenmedi. Bir imajın işe yaradığını yalnızca onu yedek bir diske açıp bilgisayarı o diskle başlatmak gösterir.

**wimlib-imagex** (açık kaynak) bir sürücünün dosyalarını `.wim` dosyasına, **Disk2vhd** (Microsoft Sysinternals) diski bir `.vhd` dosyasına alır:

```
otcenter-bridge tool add "C diski" --for image --folder D:\Imajlar -- C:\Araclar\wimlib-imagex.exe capture C:\ "{folder}\disk-c.wim" --snapshot --check
otcenter-bridge tool add "Disk" --for image --folder D:\Imajlar -- C:\Araclar\disk2vhd.exe * "{folder}\disk.vhd"
```

wimlib-imagex:

- `C:\` sonundaki ters bölüyü unutmayın ve onu tırnak içine almayın. Yalnız `C:` yazılırsa hata çıkmadan tek bir klasörün imajı alınır. Dosya, diskteki dolu alana göre çok küçükse nedeni budur. `wimlib-imagex.exe verify disk-c.wim` dosyanın sağlam olduğunu gösterir, eksiksiz olduğunu değil.
- Veritabanlarına hazırlanmaları söylenmez. Veritabanının kendi yedeğini de alın.
- Başlangıç bölümü ve bölüm tablosu dosyada yoktur. Geri açmak için Windows PE ile diski bölmek, `dism /Apply-Image` ve `bcdboot` gerekir.

Disk2vhd:

- `*` bütün diskleri alır ve her disk için ayrı dosya yazar, OTCenter ise tek dosya bekler. `D:` ikinci bir diskse `*` yerine yalnızca ilk diskin sürücülerini yazın, örneğin `C:`. O zaman harfi olmayan başlangıç bölümü dosyada olmaz.
- Önce elle bir kez açın; ilk açılışta soru sorarsa köprüden başlatıldığında süresi dolana kadar bekler.
- BitLocker'lı diskte çalışmaz. Dosyayı aynı bilgisayara bağlamayın. Dosya bir sanal makinede açılır; gerçek diske geri yazma belgede anlatılmıyor.

**wbadmin** Windows ile gelir; Windows Server'da önce Windows Server Yedekleme özelliği eklenir. Yedeği bir klasöre değil, ayrı bir diskin köküne yazar, OTCenter ise tek dosya bekler. Aşağıdakini `C:\Araclar\wbimaj.cmd` olarak kaydedin. `E:` bu işe ayrılmış, iki yedek sığacak bir disktir.

```
@echo off
if exist E:\WindowsImageBackup (echo E: diskinde eski bir yedek var 1>&2 & exit /b 1)
wbadmin start backup -backupTarget:E: -allCritical -vssCopy -quiet || exit /b 1
"%SystemRoot%\System32\tar.exe" -cf "%~1\WindowsImageBackup.tar" -C E:\ WindowsImageBackup || exit /b 1
rd /s /q E:\WindowsImageBackup
exit /b 0
```

Satırı: `otcenter-bridge tool add "Windows yedegi" --for image --folder E:\Imajlar -- C:\Araclar\wbimaj.cmd "{folder}"`

- Microsoft bu yedeği Windows 10 ve 11'de artık geliştirmiyor ve çıkış kodlarını belgelemiyor. Önce elle deneyin, `.tar` dosyasını açıp içine bakın.
- Geri yükleme: `.tar` dosyasını bir diskin köküne açın, bilgisayarı Windows kurtarma ortamıyla başlatın.

## Kendi programınız

Zaten kullandığınız bir programı ya da betiği de kurabilirsiniz, örneğin: `otcenter-bridge tool add "Hat 1 okuma" --for read --minutes 30 -- C:\Araclar\oku.exe "{address}" "{folder}"`

1. Programın tam yolunu yazın. Satırı bir kabuk çalıştırmaz; `>` ve `|` işe yaramaz. `.ps1` için `powershell.exe`, `.py` için `python.exe` yolunu verin.
2. Program kimseye soru sormadan kendisi bitmeli. İş gerçekten bittiyse 0 ile çıksın; yarım kalan bir okuma 0 ile çıkarsa eksik yedek sağlam görünür.
3. Neden olmadığını son satıra kısaca yazsın. Parolayı yazmasın ve komut satırında başka programa vermesin.
4. Programın 3, 4, 5 ve 6 kodları başka anlama geliyorsa araya bir betik koyup kodu çevirin.
5. Yükleyen bir program, yazmaya başladıktan sonra asla 3, 4, 5 ya da 6 ile çıkmamalı. Önce cihazın adını, modelini ve durduğunu denetlesin; sonra cihazı geri okuyup karşılaştırsın. Emin olamadığı yerde reddetsin.

## Denediyseniz bize yazın

Olmayanı da yazın. Form [saha-testi.md](saha-testi.md) içindedir. Ayrıca şunları ekleyin:

- Betiğin adı ve kurduğunuz satır. Adresi, parolayı, müşteri ve makine adını silin.
- Üretici yazılımının ve Windows'un tam sürümü, cihazın modeli ve yazılım sürümü.
- OTCenter'da görünen son satır; betiği elle çalıştırdıysanız çıkış kodu. Beklenmeyen bir soru ya da pencere çıktıysa metni.
- Okuma: dosya üreticinin yazılımında açıldı mı, art arda iki okuma aynı mıydı.
- Yükleme: cihazın lambaları ne yaptı, sonra hangi konumda kaldı, üreticinin yazılımı "aynı" dedi mi.
