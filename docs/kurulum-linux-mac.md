# Linux ve Mac'e kurulum

> Paketler [sürümler sayfasındadır](https://github.com/ubden/otcenter/releases); sayfa boşsa ilk sürüm henüz çıkmamıştır. Bir kişinin kullandığı bir bilgisayarda denenmediler. GitHub'ın boş bilgisayarlarında kurulup demo fabrikanın sanal cihazlarıyla denenirler: `.deb` Ubuntu 24.04'te ve `.pkg` macOS 15'te hizmet olarak, `.rpm` AlmaLinux 9 kapsayıcısında hizmet olmadan. Öteki dağıtımlarda ve Raspberry Pi'de denenmediler. Üretimdeki bir bilgisayara kurmadan önce başka bir bilgisayarda deneyin.

Windows için: [kurulum.md](kurulum.md).

## Hangi dosya

| Bilgisayar | Dosya |
|---|---|
| Debian 11, Ubuntu 20.04 ve sonrası | `otcenter_<sürüm>_amd64.deb` |
| Raspberry Pi 4 ve 5, 64 bit Raspberry Pi OS | `otcenter_<sürüm>_arm64.deb` |
| Fedora, Red Hat 9, AlmaLinux, Rocky | `otcenter-<sürüm>-1.x86_64.rpm` ya da `aarch64.rpm` |
| Başka bir Linux ya da kurmadan deneme | `OTCenter-<sürüm>-linux-x86_64.tar.gz` ya da `aarch64.tar.gz` |
| Mac, macOS 11 ve sonrası, Intel ve Apple işlemci | `OTCenter-<sürüm>-macos.pkg` |

İndirdiğiniz dosyanın bozulmadığını anlamak için `sha256sum <dosya>` (Mac'te `shasum -a 256 <dosya>`) sonucunu `SHA256SUMS-linux-macos.txt` içindeki değerle karşılaştırın. Linux paketleri imzalı değildir ve bu değer yalnızca bozulmayı gösterir; dosyaları yalnızca OTCenter'ın kendi sürümler sayfasından alın.

## Linux

```
sudo apt install ./otcenter_<sürüm>_amd64.deb
```

Fedora ve Red Hat ailesinde:

```
sudo dnf install ./otcenter-<sürüm>-1.x86_64.rpm
```

Hizmet hemen başlar ve bilgisayarla birlikte açılır. Tarayıcıda <http://127.0.0.1:8470> adresini açın; ilk açılış soruları [Windows'takiyle aynıdır](kurulum.md#ilk-açılış).

| Ne | Nerede |
|---|---|
| Programlar | `/usr/bin/otcenter`, `/usr/bin/otcenter-bridge` |
| Veriler, ayarlar, yedekler | `/var/lib/otcenter` |
| Hizmet | `otcenter`, aynı adlı yetkisiz bir hesapla çalışır |
| Günlük | `journalctl -u otcenter` |

- **Başka bir yedek klasörü:** önce `sudo chown otcenter: /yedek` ile hizmetin hesabına verin, sonra OTCenter'da seçin.
- **NAS:** OTCenter Linux'ta ağ klasörünü kendisi bağlamaz; bağlandığı yolu yazarsınız. Windows paylaşımını (SMB) `/etc/fstab` içinde `cifs` türüyle ve `uid=otcenter` seçeneğiyle bağlayın. NFS'te bu seçenek yoktur; NAS'taki klasörde `id -u otcenter` komutunun gösterdiği numaraya yazma hakkı verin.
- **Başka port:** `sudo systemctl edit otcenter` yazıp açılan dosyaya `[Service]` ve altına `Environment=OTCENTER_LISTEN=127.0.0.1:9000` satırlarını ekleyin, sonra `sudo systemctl restart otcenter`.
- **Ağdan girme:** Ayarlar > Ağ erişimi, 8471 portu. Güvenlik duvarını siz açarsınız, örneğin `sudo ufw allow from 192.168.1.0/24 to any port 8471 proto tcp`.
- **Unutulan parola:** `sudo -u otcenter otcenter reset-password <kullanıcı adı>`
- **Kurtarma anahtarı ve ikinci kopyadan geri dönüş:** önce `sudo systemctl stop otcenter`, sonra `sudo -u otcenter otcenter recover` ya da `sudo -u otcenter otcenter restore --from <kopyanın klasörü>`, sonunda `sudo systemctl start otcenter`. Yalnızca `sudo` ile çalıştırmayın: dosyalar yöneticinin olur ve hizmet onları okuyamaz. Kopya başka bir bilgisayardan gelen bir diskteyse önce `sudo chown -R otcenter: <kopyanın klasörü>` yazın; hesabın numarası orada başkaydı ve klasörü yeni hesap açamaz.
- **Güncelleme:** yeni paketi aynı komutla kurun, veriler durur. Hizmeti siz kapattıysanız kapalı kalır.
- **Kaldırma:** `sudo apt remove otcenter` ya da `sudo dnf remove otcenter`. Veriler ve yedekler `/var/lib/otcenter` içinde kalır; onları siz silersiniz.

## Mac

Paket, Apple'ın tanıdığı bir geliştirici adıyla imzalı değildir. Çift tıklayınca macOS açmaz. **Sistem Ayarları > Gizlilik ve Güvenlik** sayfasının altındaki **Yine de Aç** düğmesine basıp yeniden deneyin. Uyarıyı **Bitti** ile kapatın, dosyayı Çöp Sepeti'ne taşımayın. macOS 11 ve 12'de bu yer **Sistem Tercihleri > Güvenlik ve Gizlilik** altındadır. Düğme çıkmazsa Terminal'de `sudo installer -pkg OTCenter-<sürüm>-macos.pkg -target /` yazın. Dosyayı yalnızca OTCenter'ın kendi sayfasından alın.

Paket yalnızca Apple işlemcili macOS 15'te denenir. Intel işlemcide yalnızca programın açıldığına bakılır; daha eski macOS sürümleri için derlenir, ama denenmedi.

Kurulum yetkisiz bir hesap (`_otcenter`) oluşturur ve sunucuyu bilgisayarla birlikte başlatır. Tarayıcıda <http://127.0.0.1:8470> adresini açın.

| Ne | Nerede |
|---|---|
| Programlar | `/usr/local/libexec/otcenter`; `/usr/local/bin` içindeki `otcenter` ve `otcenter-bridge` oraya bağlantıdır |
| Veriler, ayarlar, yedekler | `/Library/Application Support/OTCenter` |
| Günlük, her gün için bir dosya, 14 gün | `/Library/Logs/OTCenter`, okumak için `sudo` gerekir |

- **Demo fabrika:** sanal cihazların her biri `127.77.0.x` adresini kullanır. Mac bu adresleri kendisi tanımadığı için kurulum onları her açılışta ekler. Bu bilgisayarın dışından ulaşılamaz.
- **Başka yedek klasörü:** Mac'in kendi diskinde ve kullanıcı klasörlerinin dışında olsun, örneğin `/Users/Shared/OTCenter-yedek`. `sudo chown _otcenter <klasör>` ile hizmetin hesabına verin. macOS harici diske, NAS'a, Belgeler ve Masaüstü gibi klasörlere bir hizmetin erişmesini engeller; bunlar denenmedi.
- **Güncelleme:** yeni paketi aynı şekilde kurun, veriler durur.
- **Unutulan parola:** `sudo -u _otcenter otcenter reset-password <kullanıcı adı>`
- **Kurtarma anahtarı ve ikinci kopyadan geri dönüş:** `sudo launchctl bootout system/com.ubden.otcenter`, sonra `sudo -u _otcenter otcenter recover` ya da `sudo -u _otcenter otcenter restore --from <kopyanın klasörü>` (kopya başka bir bilgisayardan geldiyse önce `sudo chown -R _otcenter <kopyanın klasörü>`), sonunda `sudo launchctl bootstrap system /Library/LaunchDaemons/com.ubden.otcenter.plist`.
- **Kaldırma:** `sudo /usr/local/libexec/otcenter/uninstall.sh`. Veriler, yedekler, günlük ve `_otcenter` hesabı kalır.

## Kurmadan deneme

`.tar.gz` dosyasını açın ve klasörde `./start.sh` yazın. Veriler aynı klasörde `data` altında durur, `Ctrl+C` sunucuyu durdurur. Mac'te önce `xattr -dr com.apple.quarantine <klasör>` yazın, yoksa macOS programı açmaz; demo fabrika için ayrıca `sudo ./addresses.sh` gerekir.

## Windows'tan farkları

| | Windows | Linux ve Mac |
|---|---|---|
| Kendi penceresi | var | yok, tarayıcıda açılır |
| Hafıza kartı ve disk imajı | var | yok; başka yerde alınmış imaj eklenebilir |
| Programın içinden güncelleme | var | yok; yeni sürüm bildirilir, paketi siz kurarsınız |
| Ağda aramada MAC adresi, üretici ve ping'e yanıt vermeyen cihazlar | var | Linux'ta var, Mac'te yok |
| Ağ klasörünü hesapla açma | var | yok; klasörü işletim sistemi bağlar |
| Parola kasasının anahtarı | bu Windows'a bağlı | yalnızca hizmetin hesabının okuyabildiği bir dosya |

Son satır şu demektir: Linux ve Mac'te veri klasörünün kopyasını ele geçiren biri kayıtlı cihaz parolalarını da açabilir. Klasörün kopyalarını buna göre saklayın ve diski şifreleyin.
