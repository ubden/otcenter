# Kurulum dosyasının dönüş kodları

[English below](#return-codes-of-the-setup)

Kurulum dosyası sessiz çalıştırıldığında (`/VERYSILENT`, winget, Microsoft Store) kimseye bir şey sormaz; sonucu bu kodla bildirir.

| Kod | Anlamı | Ne yapılır |
|---|---|---|
| 0 | Kuruldu, sunucu çalışıyor. | |
| 1 | Kurulum başlayamadı. Çoğu zaman daha yeni bir OTCenter kuruludur; eski sürüm onun üzerine kurulmaz. | Ayarlar > Hakkında altında kurulu sürüme bakın. |
| 2 | Kurulum başlamadan vazgeçildi. | |
| 3, 4 | Kurulum bir hata yüzünden durdu. | Kurulumun günlüğüne bakın. |
| 5 | Kurulum sürerken vazgeçildi. | |
| 7 | Hazırlık tamamlanamadı, programlar değişmedi. Örneğin bir hafıza kartına yazılıyordur ya da kurulu sürümün kopyası alınamamıştır. | İşin bitmesini bekleyip yeniden deneyin. |
| 8 | 7 ile aynı, ama önce bilgisayarın yeniden başlaması gerekir. | Bilgisayarı yeniden başlatıp yeniden deneyin. |
| 10 | Dosyalar kuruldu, ama sunucu çalışmıyor. | [Kurulum kılavuzu](kurulum.md#bir-şey-ters-giderse), son bölüm. |
| 11 | Yeni sürüm başlamadı. Önceki sürüm geri kondu ve çalışıyor. | Sunucunun günlüğüne bakın, sonra yeniden deneyin. |

Kurulumun günlüğü `/LOG="dosya"` ile istediğiniz yere yazılır. Sunucunun günlüğü `C:\ProgramData\OTCenter\logs` klasöründedir.

## Return codes of the setup

When the setup runs silently (`/VERYSILENT`, winget, Microsoft Store) it asks nobody anything and tells its result by this code.

| Code | Meaning | What to do |
|---|---|---|
| 0 | Installed, the server runs. | |
| 1 | The setup could not start. Most often a newer OTCenter is installed; an earlier version does not go over it. | See which version is installed under Settings > About. |
| 2 | Given up before the installation began. | |
| 3, 4 | An error ended the installation. | See the log of the setup. |
| 5 | Given up during the installation. | |
| 7 | The preparation could not be finished and the programs were not changed. For example, a memory card is being written, or the installed version could not be copied. | Wait for the work to end and try again. |
| 8 | The same as 7, but the computer has to be restarted first. | Restart the computer and try again. |
| 10 | The files are installed, but the server does not run. | See the log of the server. Often another program uses port 8470. |
| 11 | The new version did not start. The earlier version is back and runs. | See the log of the server, then try again. |

`/LOG="file"` writes the log of the setup to a place of your choice. The log of the server is in `C:\ProgramData\OTCenter\logs`.
