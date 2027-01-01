# Güncelleme: nasıl çalışır, nasıl yayımlanır

OTCenter yeni sürümü GitHub'daki sürümler sayfasından öğrenir, indirir ve istenirse kurar. Bu belge kuralları ve sözleşmeyi anlatır.

## İlkeler

- **Ağa çıkan tek istek sürüm sorusudur.** Adres `https://api.github.com/repos/<sahip>/<depo>/releases/latest`. İstekte fabrika, cihaz, kullanıcı veya kurulum kimliği yoktur; yalnızca programın adı ve sürümü gider. Denetim ayarlardan kapatılabilir.
- **Yalnızca bizim imzaladığımız kurulur.** GitHub hesabı ele geçirilse bile imzasız dosya çalışmaz. İmza anahtarı depoda ve GitHub'da durmaz. Bu, Windows'ta programın içinden yapılan güncelleme içindir; Linux ve Mac paketleri imzasızdır ve elle kurulur.
- **Geriye gidilmez.** İmzalı bildirimdeki sürüm kurulu olandan yeni değilse kurulmaz.
- **Fabrika izlenmeden kalmaz.** Yeni sunucu başlamazsa önceki programlar ve önceki veritabanı geri gelir; güncelleme programın içinden istendiyse bu olaylarda da yazar.
- **Kendiliğinden kurma başta kapalıdır.** Denetim başta açıktır.
- **Ağı kapalı fabrika da olağandır.** GitHub'a ulaşılamaması arıza değildir; sayfada son başarılı denetimin zamanı yazar.

## Denetim

Sunucu açıldıktan 2 ile 10 dakika sonra, ardından yaklaşık günde bir sorar; anı rastgeledir ve bilgisayarın saatine bağlı değildir. Yönetici ve mühendis dakikada en çok bir kez elle de sorabilir. Yanıtın kendisi 1 MB'ı, bildirim 64 KB'ı geçemez. Dosyalar yalnızca o sürümün kendi dosyalarından, yalnızca `github.com` ve `githubusercontent.com` altından, https ile alınır.

- Yeni sürüm bulununca bir kez `update.available` olayı yazılır.
- Başarısız denetim olay değildir. Sayfada nedeni ve son başarılı denetimin zamanı durur, günlüğe yalnızca neden değişince tek satır yazılır. Daha önce bulunan sürüm görünmeye devam eder.
- Henüz sürüm yayımlanmamışsa (GitHub 404 verir) bu da olağandır; sayfa “güncel” demez, yayımlanmış sürüm olmadığını söyler.
- Etiket, bildirim ve dosya listesi birbirini tutmuyorsa sürüm hiç gösterilmez.

**Vekil sunucu (proxy).** Yalnızca `HTTPS_PROXY`, `HTTP_PROXY` ve `NO_PROXY` ortam değişkenleri kullanılır. Windows'un kendi proxy ayarı okunmaz; öyle bir ağda bu değişkenler sistem ortam değişkeni olarak yazılmalıdır. Hizmetin onları görmesi için bilgisayarı yeniden başlatmak gerekebilir. Sertifikalar Windows'un güvendiği köklerle denetlenir, bu yüzden bilgisayarın saati yanlışsa bağlantı kurulmaz ve sayfa bunu söyler. Windows bu sırada sertifikanın iptal edilip edilmediğini onu veren kuruma kendisi sorabilir.

## Kurulum

1. Boş yere bakılır: kurulum dosyasının boyu, veritabanının boyu ve 512 MB. Yeni sürüm veritabanının biçimini değiştirmeden önce bir kopyasını yazar; ona yer yoksa geri dönüş de olmaz. Kurulum başlamadan hemen önce bir kez daha bakılır, çünkü dosya günler önce inmiş olabilir.
2. Dosya `<veri klasörü>/updates` içine `.part` adıyla iner, inerken özeti çıkarılır. İmzalı bildirimdekinden tek bayt uzunsa indirme orada kesilir. Aynıysa asıl adını alır, değilse silinir.
3. Önemli işlerin bitmesi beklenir: yedek alma, panel verisi alma, geri dönüş (`job`), hafıza kartı (`card`), birinin kumanda ettiği panel ekranı (`screen`), karta program yükleme (`load`). İkinci kopya beklenmez, çünkü sunucuyla birlikte durur ve kaldığı yerden sürer. Buraya kadar yönetici durdurabilir. Kurulum başladığı anda yeni iş kabul edilmez: elle istenen yedek, kopya, kart işi, yükleme ve panel kumandası `update_installing` ile geri çevrilir, kendiliğinden başlayan işler bekler. Kurulum olmazsa hepsi yeniden açılır.
4. İstenen kurulum veritabanına yazılır ve dosya `OTCenterCard` hizmetine verilir. O hizmet sunucuya inanmaz, her şeyi kendisi yeniden denetler (aşağıda).
5. Sunucu yeniden açılınca kendi sürümünü istenenle karşılaştırır ve `update.done` ya da `update.failed` olayını bir kez yazar. Kurulum hâlâ açıksa olmadığını söylemek için onun kapanmasını bekler.

Kendiliğinden kurma seçilen saatte başlar ve en geç iki saat içinde başlayabilmelidir; olmazsa ertesi gün yeniden denenir. Günlük denetim açıksa o saatte GitHub'a bir kez daha sorulur: arada geri çekilen bir sürüm kurulmaz, GitHub yanıt vermezse o gece kurulum yapılmaz. Ağ, disk veya süren bir iş yüzünden olmayan kurulum da ertesi gün denenir. Yetkili hizmet yanıt vermezse üç gece daha beklenir, dördüncüde sürümden vazgeçilir ve olay yazılır (`update_helper_gone`); elle istenen denemeler bu sayıya girmez. **Dosyası yanlış çıkan veya kurulup da çalışmayan sürüm kendiliğinden bir daha denenmez**; onu yalnızca bir yönetici yeniden isteyebilir. Kurulduktan sonra yerine yine eski sürüm açılırsa da böyledir, biri elle geri dönmüş olsa bile. Bekleme sırasında bilgisayar kapanırsa kurulum unutulur, kimsenin haberi olmadan sonradan başlamaz.

Kişilerin istediği her şey denetim izine yazılır: `update.check`, `update.install`, `update.stop`, `update.settings`.

### Yetkili hizmet neye bakar

`OTCenterCard` bilgisayarda her şeyi yapabilir. Bu yüzden sunucunun ele geçirilmiş olabileceğini varsayar (`crates/otc-card/src/update.rs`):

- İmzayı kendi içindeki anahtarlarla, sürümü kendi sürümüyle karşılaştırır. Yalnızca daha yenisi geçer.
- Dosya yalnızca kendi veri klasöründeki `updates` altından ve yalnızca bildirimdeki adla alınır. Bağlantı (link, junction) kabul edilmez. Dosya sunucunun haklarıyla açılır; sunucunun okuyamadığı bir şey bu yoldan da okunamaz.
- Dosya `C:\Program Files\OTCenter\update` klasörüne kopyalanır. Klasör yöneticilerin ya da Windows'un olmalıdır, değilse kullanılmaz; yalnızca onlara açılır ve içindekiler önce silinir. Özet hem kopyalarken hem kopyadan yeniden çıkarılır. Kopya başlatılana kadar kimse onu değiştiremez.
- Bir hafıza kartı işleniyorsa kurulum başlamaz; kurulum sürerken de kart işi başlamaz.
- Programlar `Program Files` altında değilse bu yol kapalıdır.

Kurulumun günlüğü `C:\Program Files\OTCenter\update\setup.log` dosyasıdır; bir sonraki güncellemeye kadar durur.

### Geri dönüş

Kurulum dosyası (`installer/otcenter.iss`) elle de çalıştırılsa aynı yolu izler:

1. `service keep`: kurulu programlar `C:\Program Files\OTCenter\previous` klasörüne kopyalanır. Kopya alınamazsa hiçbir şey değişmez. Kurulu program hiç çalışmamışsa eldeki iyi kopya olduğu gibi kalır.
2. `service guard`: bir bekçi kurulumun bitmesini beklemeye başlar.
3. Hizmetler durur. `service hold` ikisini de `previous` içindeki kopyalara bağlar, sonra dosyalar değişir.
4. Yeni dosyalar diske indirilir ve yeni program `service install` ile hizmeti kaydeder. Sunucu başlamazsa veritabanının önceki hâlini geri koyar ve hizmeti yeniden kopyaya bağlar.
5. O zaman `service put-back` önceki dosyaları yerine koyar, kurulum hizmeti oradan kurar, Windows'un listesindeki sürümü kopyanın kendi sürümüne göre düzeltir ve **11** koduyla biter. Dosyalar yerine konamazsa önceki sunucu `previous` içinden çalışır. Sunucu hiç çalışmıyorsa kod **10** olur.

Yarıda kalırsa:

| Ne oldu | Ne olur |
|---|---|
| Dosyalar değişirken elektrik kesildi | Windows açılınca önceki sürümü `previous` içinden başlatır |
| Kurulum zorla kapatıldı | Bekçi, durmuş sunucuyu hemen yeniden başlatır |
| Yeni program kaydedildikten sonra kesildi (elektrik ya da zorla kapatma) ve o program çalışmıyor | Bekçi en az 5 dakika başlatmayı dener, sonra önceki programı ve veritabanını geri koyar |
| Aynı anda kesildi, ama yeni program çalışıyor | Bekçi kart yardımcısının yenisini de kaydeder, güncelleme tamamlanmış olur |
| Kurulumdan vazgeçildi ya da dosya kopyalanamadı | Önceki dosyalar geri konur, sunucu başlar |
| `previous` içindeki yeni kopyayı virüs koruması sildi | Dönüş yolu olmadığı için kurulum başlamaz, sunucu yeniden başlar |

Dosyalar değişirken kesildiyse sunucu `previous` içinden çalışmayı sürdürür. Kesilen bir sürüm kendiliğinden bir daha denenmez. Güncellemeyi yeniden istemek ya da kurulum dosyasını çalıştırmak programları yerine koyar; iyi kopya o sırada korunur.

Geri dönülmeyen durumlar: veritabanı yeni biçime geçmiş ve önceki hâli geri konamamışsa yeni program kurulu kalır, çünkü eskisi o veritabanını açamaz. Yeni sunucu düzgün başlayıp sonradan bozulursa geri dönüş kendiliğinden olmaz; önceki programlar `previous` içinde durur. Bekçi, sunucu yalnızca adresini başka bir program kullandığı için açılmıyorsa da geri dönmez, çünkü önceki sürüm de açılamazdı; 20 dakika boyunca yeniden dener. Kurulumun kendisi bu durumda da önceki sürümü geri koyar; o da açılamazsa **10** koduyla biter. Yeni program açılırken takılıp ne çalışır ne kapanırsa bekçi 3 saat sonra vazgeçer ve yeni program kayıtlı kalır.

Elektrik kesintisinden sonra kendiliğinden dönüş kart yardımcısına (OTCenterCard) dayanır; o kurulu değilse kurulum dosyasını yeniden çalıştırmak gerekir. Veri klasörü o sırada yerinde değilse (örneğin diski takılı değilse) programlar değiştirilmez; bekçi 20 dakika boyunca, sonra da bilgisayarın her açılışında yeniden dener. Bu komutları bilmeyen çok eski bir kurulum hiç güncellenmez: kurulum dosyası önce onun kaldırılmasını ister, veriler kalır.

Kurulumu başlatan kişinin oturumu kapanırsa bekçi de kapanabilir; sunucu o zaman bilgisayar yeniden başlayınca açılır.

`/UPDATE` seçeneğini yalnızca yetkili hizmet kullanır. Kurulum o zaman kimsenin görmediği bir oturumda çalışır, bu yüzden açık OTCenter penceresini ve köprüyü kapatmaz: programlarının adını değiştirip `previous` içine alır. Açık pencere yeni sunucuyla sürer, kapatılıp açılınca kendisi de yenilenir.

## Sürümde duran dosyalar

| Dosya | Ne |
|---|---|
| `OTCenter-<sürüm>-setup.exe` | Kurulum dosyası |
| `OTCenter-<sürüm>-portable.zip` | Kurulumsuz paket |
| `OTCenter-<sürüm>.json` | Bildirim |
| `OTCenter-<sürüm>.json.sig` | Bildirimin Ed25519 imzası, 64 bayt, base64 |
| `SHA256SUMS.txt` | Elle denetlemek için |
| `otcenter_<sürüm>_<amd64, arm64>.deb`, `otcenter-<sürüm>-1.<x86_64, aarch64>.rpm`, `OTCenter-<sürüm>-linux-<x86_64, aarch64>.tar.gz` | Linux |
| `OTCenter-<sürüm>-macos.pkg` ve `.tar.gz` | Mac |
| `SHA256SUMS-linux-macos.txt` | Linux ve Mac dosyaları için |

Bildirim en çok 64 KB, UTF-8, tek nesne:

```json
{
  "product": "OTCenter",
  "version": "0.2.0",
  "released": "2027-01-15",
  "windows": { "name": "OTCenter-0.2.0-setup.exe", "size": 16521690, "sha256": "…64 küçük onaltılık…" },
  "notes": { "tr": ["…"], "en": ["…"] }
}
```

İmza, dosyanın baytları üzerinedir; önce imza denetlenir, sonra içerik okunur. `version` üç sayıdır. Etiket `v<sürüm>` veya `<sürüm>` olmalı ve bildirimle aynı sürümü söylemelidir.

Açık anahtarlar `installer/release-keys.txt` içindedir ve programa derlenirken girer; her satır bir anahtar, base64, 32 bayt. Dosya boşsa program güncelleme kuramaz, yalnızca sürüm sayfasının bağlantısını gösterir. Birden çok satır, anahtar değiştirmek içindir.

Deponun adresi tek yerdedir: `Cargo.toml` içindeki `[workspace.package] repository`. Boşsa denetim yapılamaz ve sayfa bunu söyler.

## Sürüm çıkarma

Windows dosyaları anahtarın durduğu bilgisayarda yapılır ve imzalanır. Linux ve Mac dosyalarını GitHub yapar ve yalnızca deponun sahibinin gördüğü bir taslağa koyar (`.github/workflows/packages.yml`). Herkese açan son adımı bir kişi yapar. Etiketli çalışmanın paketleri üç gün Actions sayfasında da durur; GitHub hesabı olan herkes onları oradan indirebilir. Etiket olmadan yapılan denemelerin paketleri saklanmaz.

### Bir kez: anahtar

```
node installer/release-key.mjs new E:\otcenter-surum.pem
```

Parolayı iki kez sorar. Gizli yarı bu dosyaya parolayla korunmuş olarak yazılır; depo içinde bir yer kabul edilmez. Açık yarı `installer/release-keys.txt` dosyasına eklenir, bu değişiklik depoya konur.

- Dosyanın bir kopyasını başka bir yerde, parolayı ikisinden de ayrı saklayın.
- Anahtar ya da parola kaybolursa kurulu programlar bir daha kendiliğinden güncellenemez; yeni anahtarla çıkan sürüm her bilgisayara elle kurulur.
- **Bir program yalnızca derlendiği anda listede olan anahtarlara inanır.** Anahtar değiştirirken yenisini ekleyin, eskisini silmeyin, o sürümü eski anahtarla imzalayın. Eski satırı ancak bütün bilgisayarlar bu sürüme geçince kaldırın.
- Anahtar başkasının eline geçtiyse yeni anahtar yapın, eski satırı silin, sürümü yeni anahtarla çıkarın ve herkese elle kurdurun. Eski anahtara inanan programlar o zamana kadar onunla imzalanmış bir dosyayı kabul eder.

### Her sürümde

1. `Cargo.toml` içindeki `[workspace.package] version` değerini artırın. Üç sayıdan oluşur.
2. `docs/surumler/<sürüm>.tr.md` ve `<sürüm>.en.md` dosyalarını yazın: her satır bir madde, iki dilde aynı sayıda. `#` ile başlayan satır alınmaz. Programın güncelleme sayfası bunları gösterir.
3. Denetimler: `cargo test`, `cargo clippy --all-targets`, `node library/check.mjs`, `web` içinde `pnpm check` ve `pnpm test`.
4. Derleyin:

   ```
   installer\build.ps1 -Key E:\otcenter-surum.pem
   ```

   Anahtar, parola ve sürüm notları en başta denetlenir. Parola komut satırına yazılmaz; sorulur ya da `OTCENTER_KEY_PASSPHRASE` ortam değişkeninden gelir. `-Key` verilmezse kurulum dosyası yine oluşur, ama kurulu programlara güncelleme olarak sunulmaz.
5. `installer\out` içindeki kurulum dosyasını başka bir bilgisayarda deneyin: ilk kurulum ve bir önceki sürümün üzerine.
6. `OTCenter-<sürüm>.json` içine bakın: sürüm, tarih ve notlar doğru mu.
7. Değişiklikleri depoya koyun ve sürümün etiketini gönderin:

   ```
   git tag v<sürüm>
   git push origin main v<sürüm>
   ```

   GitHub Linux ve Mac paketlerini yapar, boş bilgisayarlara kurup dener ve taslağı açar. **Actions** sayfasında "Packages" yeşil olana kadar bekleyin; bir adım başarısızsa taslak açılmaz.
   Aynı etiketi yeniden göndermeden önce GitHub'daki eski taslağı silin; ikinci bir taslak oluşmasın diye çalışma orada durur.
8. Windows dosyalarını taslağa koyun, sonra yayımlayın. İkinci komut herkese açar:

   ```
   cd installer\out
   gh release upload v<sürüm> OTCenter-<sürüm>-setup.exe OTCenter-<sürüm>-portable.zip OTCenter-<sürüm>.json OTCenter-<sürüm>.json.sig SHA256SUMS.txt
   gh release edit v<sürüm> --draft=false --latest --notes-file ..\..\docs\surumler\<sürüm>.tr.md
   ```

   Yüklenen beş dosya da aynı derlemeden olmalı. Kurulum dosyası sonradan değiştirilirse imza tutmaz ve program sürümü kabul etmez. Kurulu programlar "Latest" olarak işaretli sürümü görür; taslak ve "pre-release" görünmez.
9. Kurulu bir OTCenter'da **Ayarlar > Hakkında** altında **Şimdi denetle** deyip yeni sürümü ve notları görün.

Sürümü winget ve Microsoft Store'da da sunmak için: [magaza.md](magaza.md).
