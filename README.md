<h1 align="center">Top #1 açık kaynak OT merkezi: OTCenter</h1>

<p align="center">
  <a href="https://ubden.github.io/otcenter/demo/"><img src="docs/gorsel/kapak-tr.svg" width="100%" alt="OTCenter: PLC, HMI ve IoT cihazları bir pano rayında yan yana. Birinin programı dışarıdan değişiyor, OTCenter yeni sürümü kaydediyor."></a>
</p>

<p align="center">
  <a href="https://ubden.github.io/otcenter/demo/"><b>Canlı demoyu aç</b></a> ·
  <a href="https://ubden.github.io/otcenter/">Tanıtım sayfası</a> ·
  <a href="https://ubden.github.io/otcenter/kutuphane/">Cihaz kütüphanesi</a> ·
  <a href="#kurulum">Kurulum</a> ·
  <a href="README.en.md">English</a>
</p>

<p align="center">
  <a href="LICENSE"><img alt="Lisans: AGPL-3.0" src="https://img.shields.io/badge/lisans-AGPL--3.0-2456C7"></a>
  <img alt="Durum: geliştiriliyor" src="https://img.shields.io/badge/durum-geli%C5%9Ftiriliyor-B06A00">
  <img alt="1353 model" src="https://img.shields.io/badge/k%C3%BCt%C3%BCphane-1353%20model-1C6B41">
  <img alt="Rust ve React" src="https://img.shields.io/badge/Rust%20%2B%20React-tek%20program-33424B">
  <img alt="Türkçe ve İngilizce" src="https://img.shields.io/badge/dil-T%C3%BCrk%C3%A7e%20%7C%20English-33424B">
</p>

Fabrikanızdaki PLC, HMI, endüstriyel bilgisayar ve IoT cihazlarını tek yerden görün, yedekleyin ve yönetin. OTCenter kendi bilgisayarınıza kurulur, buluta ihtiyaç duymaz ve kaynağı açıktır.

> [!IMPORTANT]
> **OTCenter geliştiriliyor.** Bugüne kadar yalnızca kendi simülatörlerimizle denendi, gerçek bir cihazda doğrulanmadı. Üretimdeki makinelerde kullanmayın.
>
> "Top #1" bağımsız bir sıralama değil, bizim iddiamız. Dayanağı aşağıdaki [karşılaştırma](#benzer-ürünlerle-karşılaştırma): bu özellikleri bir arada sunan başka bir açık kaynak ürün bulamadık.

## Kurmadan deneyin

[**Demo**](https://ubden.github.io/otcenter/demo/) OTCenter'ın gerçek arayüzüdür ve bütünüyle tarayıcınızda çalışır. Sanal fabrikada bir PLC'nin programını dışarıdan değiştirin, OTCenter'ın bunu nasıl fark ettiğini görün, bir panelin ekranını açıp düğmesine basın.

<p align="center"><a href="https://ubden.github.io/otcenter/demo/"><img src="docs/gorsel/tur.gif" width="100%" alt="Demoda kısa bir gezinti: genel bakış, kat planı, cihaz sayfası"></a></p>

## Neler yapıyor?

<table>
<tr>
<td width="58%"><img src="docs/gorsel/kutuphane.gif" alt="Kütüphaneden model seçiliyor, çizimi fabrika planında yerini alıyor"></td>
<td>

### Modeli seçin, çizimi gelsin

1353 modelin hepsinin çizimi var: ölçüleri, ışıkları ve klemensleriyle. Seçtiğiniz cihazı kat planına ya da bölümüne koyun, ışıkları cihazdan okunan durumu göstersin.

</td>
</tr>
<tr>
<td width="58%"><img src="docs/gorsel/inceleme.gif" alt="Bir PLC tam ekranda açılıyor, Ethernet soketine ve besleme klemensine basılınca ayrıntıları yanında çıkıyor"></td>
<td>

### Her portun ne işe yaradığını görün

Cihazı tam ekranda açın, bir sokete, klemense ya da ışığa basın: ne işe yarar, kaç volttur, hangi kablo takılır, ışık yanarsa ne yapılır. Ön yüzün yanında arka, alt, üst ve yan yüzler de vardır. Her bilginin alındığı belge yanında yazar; belgede bulunmayan şey tahmin edilmez, boş bırakılır.

</td>
</tr>
<tr>
<td width="58%"><img src="docs/gorsel/gecmis.gif" alt="Bir programın iki sürümü arasındaki fark: önce etiketler, sonra ladder satırları"></td>
<td>

### Program değiştiyse haberiniz olsun

Yedekler git geçmişinde sürüm sürüm durur. Biri programı üreticinin yazılımıyla değiştirirse OTCenter bunu birçok cihazda kendisi fark eder. Yeni sürümü cihazdan ya da izlediği proje klasöründen alır; L5X ve SCL gibi açık biçimlerde farkı satır satır gösterir.

[Hangi cihazda ne yapılabiliyor?](#özellikler-ve-durumları)

</td>
</tr>
<tr>
<td width="58%"><img src="docs/gorsel/ekran.gif" alt="Bir HMI panelinin ekranı tarayıcıda izleniyor, sonra kumanda ediliyor"></td>
<td>

### Panelin ekranı tarayıcınızda

VNC destekleyen HMI'lara bağlanın. Önce yalnızca izlersiniz, kumanda için ayrıca izin gerekir ve oturum kaydedilir. VNC kapalıysa OTCenter, adımları bilinen modellerde nasıl açılacağını anlatır.

</td>
</tr>
<tr>
<td width="58%"><img src="docs/gorsel/pinler.gif" alt="Bir ESP32 kartının pinleri çizim üzerinde canlı yanıyor"></td>
<td>

### Girişler ve çıkışlar canlı

Destekleyen PLC'lerin klemensleri, ESP ve Raspberry Pi pinleri çizimin üzerinde yanar. OTCenter yalnızca okur, hiçbir çıkışı değiştirmez.

</td>
</tr>
</table>

Ayrıca eski bir sürümü cihaza geri yükleme, hafıza kartı ve bilgisayar imajları, yedeklerin NAS'a ikinci kopyası, panellerden reçete ve kayıt toplama, ESP kartına ağdan program yükleme, Node-RED ve Zigbee2MQTT yönetimi, denetim kaydı ve roller var. Hepsinin durumu [aşağıda](#özellikler-ve-durumları).

## Ekranlar

<table>
<tr>
<td width="50%"><img src="docs/gorsel/ekran-fabrika.webp" alt="Kat planı üzerinde cihazlar"><br><sub>Fabrika: kat planı üzerinde cihazlar</sub></td>
<td width="50%"><img src="docs/gorsel/ekran-cihaz.webp" alt="Bir cihazın sayfası"><br><sub>Cihaz: durum, yanıt süresi, kimlik</sub></td>
</tr>
<tr>
<td><img src="docs/gorsel/ekran-gecmis.webp" alt="Program geçmişi ve fark"><br><sub>Geçmiş: iki sürüm arasındaki fark</sub></td>
<td><img src="docs/gorsel/ekran-pinler.webp" alt="Canlı giriş ve çıkışlar"><br><sub>Giriş ve çıkışlar: kart üzerinde canlı pinler</sub></td>
</tr>
<tr>
<td><img src="docs/gorsel/ekran-kutuphane.webp" alt="Cihaz kütüphanesi"><br><sub>Kütüphane: her model için bir çizim</sub></td>
<td><img src="docs/gorsel/ekran-panel.webp" alt="Bir panelin ekranı"><br><sub>Ekran: panel, VNC ile tarayıcıda</sub></td>
</tr>
<tr>
<td><img src="docs/gorsel/ekran-inceleme.webp" alt="Bir panelin alt yüzü ve seçilen soketin uçları"><br><sub>İnceleme: panelin alt yüzü ve bir soketin uçları</sub></td>
<td><img src="docs/gorsel/ekran-arama.webp" alt="Ağda bulunan cihazların listesi"><br><sub>Ağda bul: cihazlar markası ve modeliyle listelenir</sub></td>
</tr>
</table>

## Marka kütüphanesi

41 üretici, 266 ürün ailesi, 1353 model. 1167 modelin ölçüsü belgeden doğrulandı, kalanlar yaklaşık olarak işaretli. Karta tıklayın, o markanın bütün çizimleri açılsın.

<!-- brands:start -->
<table>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=siemens"><img width="420" src="docs/gorsel/marka-siemens.svg" alt="Siemens"></a><br><sub><b>Siemens</b> · 174 model, 29 aile</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=mitsubishi"><img width="420" src="docs/gorsel/marka-mitsubishi.svg" alt="Mitsubishi Electric"></a><br><sub><b>Mitsubishi Electric</b> · 151 model, 15 aile</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=omron"><img width="420" src="docs/gorsel/marka-omron.svg" alt="Omron"></a><br><sub><b>Omron</b> · 168 model, 20 aile</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=rockwell"><img width="420" src="docs/gorsel/marka-rockwell.svg" alt="Rockwell Automation"></a><br><sub><b>Rockwell Automation</b> · 124 model, 15 aile</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=schneider"><img width="420" src="docs/gorsel/marka-schneider.svg" alt="Schneider Electric"></a><br><sub><b>Schneider Electric</b> · 110 model, 18 aile</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=abb"><img width="420" src="docs/gorsel/marka-abb.svg" alt="ABB"></a><br><sub><b>ABB</b> · 67 model, 8 aile</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=delta"><img width="420" src="docs/gorsel/marka-delta.svg" alt="Delta Electronics"></a><br><sub><b>Delta Electronics</b> · 172 model, 34 aile</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=weintek"><img width="420" src="docs/gorsel/marka-weintek.svg" alt="Weintek"></a><br><sub><b>Weintek</b> · 53 model, 10 aile</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=ls"><img width="420" src="docs/gorsel/marka-ls.svg" alt="LS ELECTRIC"></a><br><sub><b>LS ELECTRIC</b> · 83 model, 12 aile</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=fatek"><img width="420" src="docs/gorsel/marka-fatek.svg" alt="FATEK Automation"></a><br><sub><b>FATEK Automation</b> · 38 model, 5 aile</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=raspberry-pi"><img width="420" src="docs/gorsel/marka-raspberry-pi.svg" alt="Raspberry Pi"></a><br><sub><b>Raspberry Pi</b> · 37 model, 11 aile</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=espressif"><img width="420" src="docs/gorsel/marka-espressif.svg" alt="Espressif"></a><br><sub><b>Espressif</b> · 16 model, 11 aile</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=shelly"><img width="420" src="docs/gorsel/marka-shelly.svg" alt="Shelly"></a><br><sub><b>Shelly</b> · 33 model, 7 aile</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=sonoff"><img width="420" src="docs/gorsel/marka-sonoff.svg" alt="SONOFF"></a><br><sub><b>SONOFF</b> · 23 model, 13 aile</sub></td>
</tr>
</table>

**Ayrıca:** [Adafruit](https://ubden.github.io/otcenter/kutuphane/?marka=adafruit), [Ai-Thinker](https://ubden.github.io/otcenter/kutuphane/?marka=ai-thinker), [Aqara](https://ubden.github.io/otcenter/kutuphane/?marka=aqara), [Arduino](https://ubden.github.io/otcenter/kutuphane/?marka=arduino), [Athom](https://ubden.github.io/otcenter/kutuphane/?marka=athom), [DOIT](https://ubden.github.io/otcenter/kutuphane/?marka=doit), [dresden elektronik](https://ubden.github.io/otcenter/kutuphane/?marka=dresden-elektronik), [IKEA](https://ubden.github.io/otcenter/kutuphane/?marka=ikea), [Industrial Shields](https://ubden.github.io/otcenter/kutuphane/?marka=industrial-shields), [KinCony](https://ubden.github.io/otcenter/kutuphane/?marka=kincony), [KUNBUS](https://ubden.github.io/otcenter/kutuphane/?marka=kunbus), [LilyGO](https://ubden.github.io/otcenter/kutuphane/?marka=lilygo), [LOLIN (WEMOS)](https://ubden.github.io/otcenter/kutuphane/?marka=lolin), [M5Stack](https://ubden.github.io/otcenter/kutuphane/?marka=m5stack), [Nabu Casa](https://ubden.github.io/otcenter/kutuphane/?marka=nabu-casa), [Node-RED](https://ubden.github.io/otcenter/kutuphane/?marka=openjs), [NodeMCU](https://ubden.github.io/otcenter/kutuphane/?marka=nodemcu), [NORVI](https://ubden.github.io/otcenter/kutuphane/?marka=norvi), [NOUS](https://ubden.github.io/otcenter/kutuphane/?marka=nous), [Olimex](https://ubden.github.io/otcenter/kutuphane/?marka=olimex), [OnLogic](https://ubden.github.io/otcenter/kutuphane/?marka=onlogic), [Seeed Studio](https://ubden.github.io/otcenter/kutuphane/?marka=seeed), [Sfera Labs](https://ubden.github.io/otcenter/kutuphane/?marka=sfera-labs), [SMLIGHT](https://ubden.github.io/otcenter/kutuphane/?marka=smlight), [Waveshare](https://ubden.github.io/otcenter/kutuphane/?marka=waveshare), [Wireless-Tag](https://ubden.github.io/otcenter/kutuphane/?marka=wireless-tag), [Zigbee2MQTT](https://ubden.github.io/otcenter/kutuphane/?marka=zigbee2mqtt).
<!-- brands:end -->

## Benzer ürünlerle karşılaştırma

<p align="center"><img src="docs/gorsel/karsilastirma-tr.svg" width="100%" alt="OTCenter ile benzer ürünlerin özellik karşılaştırması. Aynı bilgiler aşağıda tablo olarak da var."></p>

OTCenter'ın yanıtları kendi simülatörlerimizdeki denemelere dayanır; üretici programlarının ve hafıza kartlarının yerinde de deneme karşılıkları vardı. Diğer ürünler için okuyabildiğimiz açık sayfalara baktık; ❔ "yok" demek değildir.

<!-- compare:start -->
<details>
<summary><b>Tablo ve kaynaklar</b></summary>

| Özellik | **OTCenter** | OTserver | octoplant | AssetCentre | Copia | SDA | OTbase |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| Açık kaynak | ✅ | [✅](https://github.com/OTserverOtter/OTserver) | [❌](https://amdt.com/wp-content/uploads/2026/09/GT_EN_AMDT_62026.pdf) | [❌](https://www.rockwellautomation.com/en-us/company/about-us/legal-notices/software-cloud-services-agreement.html) | [❌](https://copia.io/terms-of-service/) | [❌](https://www.softwaredefinedautomation.io/terms-and-conditions/) | [❌](https://otbase.com/products/otbase-enterprise/) |
| Ücretsiz | ✅ | [✅](https://github.com/OTserverOtter/OTserver/blob/main/LICENCE.md) | [❌](https://octoplant.com/pricing/) | [❌](https://literature.rockwellautomation.com/idc/groups/literature/documents/sg/ftalk-sg004_-en-p.pdf) | [❌](https://docs.copia.io/docs/git-based-source-control/administration/organizations-and-billing.md) | [❌](https://www.softwaredefinedautomation.io/pricing/) | [🟡](https://otbase.com/download-now/) |
| Bulut olmadan çalışma | ✅ | [✅](https://www.otserver.org/docs/configuration/docker-deployment/) | [✅](https://amdt.com/resources/backup-for-manufacturing-a-service-for-all-global-bosch-locations/) | [✅](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=66127) | [🟡](https://docs.copia.io/self-hosted-docs/getting-started/before-you-get-started.md) | [✅](https://www.softwaredefinedautomation.io/service/compliance/) | [✅](https://otbase.com/products/otbase-enterprise/) |
| Tek dosyayla kurulum | 🟡 | [❌](https://www.otserver.org/docs/configuration/docker-deployment/) | [❔](https://www.joltek.com/technologies/amdt/octoplant/architecture) | [❌](https://literature.rockwellautomation.com/idc/groups/literature/documents/in/ftac-in005_-en-e.pdf) | [🟡](https://docs.copia.io/self-hosted-docs/copia-web-app/self-hosted-bootstrap-pre-requisites) | [🟡](https://docs.eu1.sdaconsole.io/core-concepts-and-features/sda-gateway/step-2-gateway-installation) | [❌](https://otbase.com/products/otbase-enterprise/) |
| Cihazdan zamanlanmış yedek | ✅ | [❌](https://www.otserver.org/protocols/s7/) | [✅](https://octoplant.com/solutions/plc-scada-hmi-backup-version-control-recovery/) | [✅](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=66127) | [✅](https://docs.copia.io/docs/devicelink/jobs/creating-jobs.md) | [✅](https://docs.eu1.sdaconsole.io/core-concepts-and-features/pipelines/pipeline-actions) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Programların sürüm geçmişi | ✅ | [🟡](https://github.com/OTserverOtter/OTserver/blob/main/src/collections/AuditLogs.ts) | [✅](https://amdt.com/about-octoplant/) | [✅](https://www.rockwellautomation.com/en-pl/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/archive/ftac-archive-faq.html) | [✅](https://docs.copia.io/docs/git-based-source-control/basic/making-changes/saving-changes.md) | [✅](https://www.softwaredefinedautomation.io/service/version-control/) | [🟡](https://otbase.com/features/ot-configuration-management/) |
| Geçmiş git deposunda | ✅ | [❌](https://github.com/OTserverOtter/OTserver/blob/main/src/collections/AuditLogs.ts) | [❌](https://www.joltek.com/technologies/automation-change-management/plc-version-control-software-comparison) | [❌](https://www.joltek.com/blog/factorytalk-assetcentre) | [✅](https://docs.copia.io/docs/support/faqs/git-based-source-control.md) | [🟡](https://www.softwaredefinedautomation.io/faq-integration/) | [❔](https://otbase.com/features/ot-configuration-management/) |
| İki sürüm arasındaki fark | ✅ | [❔](https://www.otserver.org/features/) | [✅](https://octoplant.com/octoplant/) | [✅](https://www.joltek.com/blog/factorytalk-assetcentre) | [✅](https://docs.copia.io/docs/overview/supported-vendors-and-device-types) | [✅](https://docs.eu1.sdaconsole.io/core-concepts-and-features/projects/project-view-and-compare) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Dışarıdan değişikliği fark etme | ✅ | [🟡](https://github.com/OTserverOtter/OTserver/blob/main/src/domain/assetNotifications.ts) | [✅](https://amdt.com/about-octoplant/) | [✅](https://www.rockwellautomation.com/en-us/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/schedules.html) | [✅](https://docs.copia.io/docs/devicelink/administration/notifications.md) | [✅](https://docs.eu1.sdaconsole.io/core-concepts-and-features/devices/device-backups) | [✅](https://otbase.com/features/ot-configuration-management/) |
| Cihaza geri yükleme | ✅ | [❌](https://github.com/OTserverOtter/OTserver-otter) | [✅](https://octoplant.com/solutions/plc-scada-hmi-backup-version-control-recovery/) | [🟡](https://literature.rockwellautomation.com/idc/groups/literature/documents/um/secure-um001_-en-p.pdf) | [🟡](https://help.copia.io/knowledge/can-devicelink-deploy-code-to-devices) | [✅](https://docs.eu1.sdaconsole.io/core-concepts-and-features/pipelines/pipeline-supported-vendors/) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Disk veya hafıza kartı imajı | ✅ | [❔](https://www.otserver.org/features/) | [✅](https://amdt.com/resources/drive-recovery-in-a-silicon-wafer-manufacturing-facility/) | [❔](https://www.rockwellautomation.com/en-fi/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/welcome-to-factorytalk-assetcentre/ftac-disaster-recov-capability/remote-comp-disaster-recov.html) | [❔](https://www.acronis.com/en/integrations/copia-automation.md) | [❔](https://docs.eu1.sdaconsole.io/core-concepts-and-features/pipelines/pipeline-actions) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Panel ekranı tarayıcıda (VNC) | ✅ | [❔](https://www.otserver.org/features/) | [❔](https://octoplant.com/octoplant/) | [❔](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=64737) | [❔](https://docs.copia.io/docs/llms.txt) | [❔](https://docs.eu1.sdaconsole.io/platform-overview/architecture/sda-connectivity-service/) | [❔](https://otbase.com/features/ot-asset-inventory/) |
| Kat planında yerleşim | ✅ | [❔](https://www.otserver.org/features/) | [❔](https://octoplant.com/solutions/asset-management/) | [❔](https://www.rockwellautomation.com/en-fi/docs/factorytalk-assetcentre/16-00-00/assetcentrewebhelp-ditamap/welcome-to--ftasc--web-client/assets.html) | [❔](https://docs.copia.io/docs/devicelink/dashboard.md) | [🟡](https://docs.eu1.sdaconsole.io/introduction/release-notes/release-notes-Q2_2026) | [✅](https://otbase.com/) |
| Her model için çizim | ✅ | [❔](https://www.otserver.org/docs/inventory-structure/device-catalog/) | [❔](https://octoplant.com/solutions/asset-management/) | [❔](https://www.rockwellautomation.com/en-fi/docs/factorytalk-assetcentre/16-00-00/assetcentrewebhelp-ditamap/welcome-to--ftasc--web-client/assets.html) | [❔](https://docs.copia.io/docs/devicelink/projects-and-devices.md) | [❔](https://docs.eu1.sdaconsole.io/core-concepts-and-features/devices/) | [🟡](https://support.langner.com/hc/en-us/articles/360022392971-Device-profiles) |
| Canlı giriş ve çıkışlar | ✅ | [❌](https://www.otserver.org/protocols/modbus-tcp/) | [❔](https://octoplant.com/solutions/asset-management/) | [❔](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=64737) | [❔](https://docs.copia.io/docs/devicelink/projects-and-devices.md) | [🟡](https://www.softwaredefinedautomation.io/resources/news/software-defined-automation-launches-five-new-platform-capabilities-at-automate-2026/) | [❔](https://otbase.com/features/ot-asset-inventory/) |
| ESP, Raspberry Pi, MQTT, Zigbee | ✅ | [🟡](https://www.otserver.org/scanner/) | [🟡](https://octoplant.com/octoplant/) | [🟡](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=66127) | [❔](https://docs.copia.io/docs/overview/supported-vendors-and-device-types) | [❔](https://docs.eu1.sdaconsole.io/core-concepts-and-features/sda-gateway/) | [🟡](https://otbase.com/features/ot-asset-discovery/) |
| Delta, FATEK, LS, Weintek bağlantısı | ✅ | [🟡](https://github.com/OTserverOtter/OTserver-metadata/blob/main/data/ot-manufacturers.json) | [❔](https://www.joltek.com/technologies/amdt/supported-devices) | [❔](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=66127) | [❔](https://copia.io/solutions/vendor/) | [❔](https://docs.eu1.sdaconsole.io/getting-started/supported-automation-vendors) | [❔](https://otbase.com/features/ot-asset-discovery/) |
| Gerçek fabrikada kullanım | ❌ | [❔](https://www.otserver.org/) | [✅](https://amdt.com/resources/thyssenkrupp-presta-ag/) | [✅](https://www.rockwellautomation.com/en-us/company/news/case-studies/auto-tier-asset-control.html) | [✅](https://copia.io/resources/amazon-uses-copia-to-connect-1000-plcs/) | [✅](https://www.softwaredefinedautomation.io/our-customers/grass-improves-plc-management-with-software-defined-automation-version-control/) | [🟡](https://otbase.com/company/) |
| Üretici destek sözleşmesi | ❌ | [🟡](https://www.otserver.org/enterprise/) | [✅](https://amdt.com/service-and-support/) | [✅](https://literature.rockwellautomation.com/idc/groups/literature/documents/sg/ftalk-sg004_-en-p.pdf) | [✅](https://copia.io/terms-of-service/) | [✅](https://www.softwaredefinedautomation.io/exhibit-a/) | [✅](https://otbase.com/products/otbase-enterprise/) |

✅ var · 🟡 sınırlı · ❌ yok · ❔ açık belgelerde bulunamadı. İşarete tıklayınca okunan kaynak açılır.

</details>
<!-- compare:end -->

## Özellikler ve durumları

<details>
<summary><b>Bütün özellikler</b></summary>

| | Durum |
|---|---|
| Cihaz envanteri, bölümler, kat planı üzerinde yerleşim | Çalışıyor |
| Her model için bir çizim içeren kütüphane | 266 ürün ailesi, 1353 model |
| Tam ekran inceleme: soketler, klemensler, gerilim ve akım, kablolar, ışık ve arıza kodları | 1307 modelin 10028 bağlantısı belgelerden işlendi; ön yüz dışındaki yüzler şematiktir |
| Ağda cihaz arama: marka, model ve önerilen protokolle tek tıkla bağlanma | Simülatörlerde denendi; hangi markanın nasıl bulunduğu: [kesif.md](docs/protokol/kesif.md) |
| MQTT sunucusundaki cihazları bulup toplu ekleme | ESP, ESPHome, Tasmota ve Zigbee |
| Canlı sağlık denetimi, olay kaydı | Aşağıdaki sürücülerle |
| Canlı giriş ve çıkışlar (PLC klemensi, ESP ve Raspberry Pi pini) | Aşağıdaki sürücülerle |
| Program geçmişi (git), dışarıdan değişikliği fark etme | Cihazdan, üreticinin programıyla ya da proje klasörü izlenerek |
| Eski bir sürümü cihaza geri yükleme: önce yedek, sonra yazma, sonra karşılaştırma | Siemens Web API, Schneider M241/M251/M262, Node-RED; yalnızca simülatörde denendi |
| Mühendislik bilgisayarındaki üretici programını başlatma (okuma, yükleme, projeyi metne çevirme) | Gerçek köprüyle, üretici programının yerine deneme programıyla denendi; hazır betikler üreticinin yazılımıyla henüz denenmedi |
| ESP kartına ağdan program yükleme | Yalnızca sanal kartla denendi |
| Hafıza kartı ve sökülmüş disk imajı alma ve geri yazma | Çalışıyor, gerçek kartla denenmedi |
| Çalışan Windows ya da Linux bilgisayarın imajı, o bilgisayara kurduğunuz bir imaj programıyla | Gerçek köprüyle, deneme programıyla denendi; geri yükleme o programın kendi araçlarıyla yapılır |
| Yedeklerin ikinci diske veya NAS'a kopyası, tek dosyayı ya da bütün kurulumu geri getirme | Çalışıyor, gerçek NAS ile denenmedi |
| Panellerden reçete ve kayıt dosyaları toplama (Weintek, GOT2000, DOP-100) | Yalnızca sanal panelle denendi |
| Windows hizmeti ve kendi penceresi | Çalışıyor, Windows Server 2022'de denendi |
| Windows kurulum dosyası | Çalışıyor, Windows Server 2022'de denendi; imzasız |
| Linux (.deb, .rpm, .tar.gz) ve Mac (.pkg) paketleri | [Hazırlandı](docs/kurulum-linux-mac.md); GitHub her değişiklikte Ubuntu 24.04, macOS 15 ve bir AlmaLinux 9 kapsayıcısında demo fabrikayla dener; öteki dağıtımlarda ve birinin kullandığı bir bilgisayarda denenmedi |
| winget ve Microsoft Store | Dosyaları hazır, ilk sürüm yayımlanınca gönderilecek |
| GitHub'daki yeni sürümü denetleme ve istenirse kendiliğinden kurma | Kendi deneme sunucumuzla baştan sona denendi; yayımlanmış sürüm henüz yok |
| Bulut kopyası | Sırada |
| VNC ile ekran izleme ve kontrol | Yalnızca sanal panelle denendi; VNC açma adımları bilinen modellerde gösterilir |

</details>

<details>
<summary><b>Sürücüler: hangi cihazla ne yapılabiliyor</b></summary>

| Bağlantı | Sağlık | Canlı G/Ç | Programı alma | Değişikliği fark etme | Cihaza geri yükleme |
|---|---|---|---|---|---|
| Siemens S7-300/400 | var | var | var | var | – |
| Siemens S7-1500, S7-1200 G2 (Web API) | var | – | CPU STOP'tayken; S7-1500 V4.2'den itibaren, izin verirseniz çalışırken de | V4.2'den itibaren | tam yedek, CPU STOP'tayken |
| Mitsubishi MELSEC (SLMP) | var | var | – | ipucu; FX5'te yok | – |
| Omron (FINS) | var | var | CS, CJ, CP1L ve CP1H | var | – |
| FATEK | var | var | – | – | – |
| LS ELECTRIC (FEnet) | var | var | – | ipucu | – |
| Rockwell (EtherNet/IP) | var | – | – | ipucu | – |
| Schneider M340 (UMAS) | erişim | – | – | ipucu | – |
| Schneider M221 (Modbus TCP) | var | – | – | var | – |
| Schneider M241, M251, M262 (Modbus TCP) | var | – | – | ipucu | – |
| Delta DVP ES2, EX2, SS2, SA2, SX2, SE (Modbus TCP) | var | var | – | ipucu | – |
| Schneider M241, M251, M262 (FTP, FTPS) | erişim | – | derlenmiş program ve ayarlar | var | program; siz yeniden başlatınca geçerli olur |
| Omron NJ, NX (FTP) | erişim | – | SD kartta hazır duran yedek | yeni yedeği | – |
| Weintek panel (projede MODBUS Server varsa) | var | – | – | ipucu | – |
| Modbus TCP | erişim | var | – | – | – |
| ESP kartı (MQTT) | var | var | – | var | yeni program yüklenir |
| ESPHome | var | var | – | ipucu | – |
| Tasmota | var | var | – | – | – |
| Shelly | var | var | var | var | – |
| Zigbee cihazları (Zigbee2MQTT) | var | var | – | – | – |
| Zigbee2MQTT kurulumu | var | – | izin verilirse yedeği | ipucu | – |
| Raspberry Pi ve Linux (SSH) | var | var | var | var | – |
| Node-RED | var | – | akışlar | var | akışlar |

"İpucu", programın değişmiş olabileceğini gösterir, kanıtlamaz.

Durumu bir yoldan, programı başka bir yoldan veren cihazlarda iki bağlantı birlikte kullanılır. Tabloda "–" olan yerde mühendislik bilgisayarında kurulu üretici programı devreye girer: OTCenter onu köprü üzerinden başlatır, program cihazı okur ya da yükler ([mühendislik bilgisayarı](docs/muhendislik-bilgisayari.md)). O da yoksa geçmiş, proje dosyası eklenerek veya mühendislik klasörü izlenerek tutulur.

Her yetenek bir kanıt etiketi taşır: *doğrulanmadı*, *belgeli*, *simülatörde denendi* veya *sahada doğrulandı*. Şu anda hiçbir yetenek sahada doğrulanmış değildir.

</details>

## Kurulum

İlk sürüm henüz yayımlanmadı. Yayımlanınca Windows, Linux ve Mac dosyaları [proje sayfasında](https://ubden.github.io/otcenter/#indir) ve [GitHub'da](https://github.com/ubden/otcenter/releases) olacak. Kurulum adımları: [Windows](docs/kurulum.md), [Linux ve Mac](docs/kurulum-linux-mac.md).

## Kaynağından çalıştırma

Gerekenler: [Rust](https://rustup.rs) 1.91 veya üstü, [Node.js](https://nodejs.org) 22.12 veya üstü, [pnpm](https://pnpm.io).

```
cd web
pnpm install
pnpm build
cd ..
cargo run --release -p otc-server
```

Tarayıcıda <http://127.0.0.1:8470> adresini açın. İlk kurulum beş kısa adımdır; sonunda "Demo fabrika" seçilirse gerçek cihaz olmadan sanal cihazlarla denenebilir.

Veriler Windows'ta `%ProgramData%\OTCenter`, Linux'ta `/var/lib/otcenter`, Mac'te `/Library/Application Support/OTCenter` altında durur. Başka bir klasör için `--data <klasör>` kullanın. Yönetici parolası unutulduysa: `otcenter reset-password <kullanıcı>`; OTCenter hizmet olarak kuruluysa yönetici komut isteminde. İkinci kopyadan geri dönmek için ilk kurulum ekranındaki "Bu bilgisayara eski bir OTCenter'ı geri getir" bağlantısı veya `otcenter restore` kullanılır.

### Mühendislik bilgisayarındaki projeleri izleme

Ayarlar > Ağ erişimi açılır, sonra Köprüler altında bilgisayar eklenir. Ekranda çıkan komut o bilgisayarda çalıştırılır:

```
otcenter-bridge pair <kod> --allow "C:\Projeler"
otcenter-bridge run
```

Aynı köprü, o bilgisayarda kurulu üretici programını da başlatabilir: [mühendislik bilgisayarı](docs/muhendislik-bilgisayari.md).

## Güvenlik ilkeleri

- İzleme yalnızca okuma komutları gönderir. Her sürücünün gönderebileceği komutlar bellidir, başka komut ağa çıkamaz.
- OTCenter cihaza yalnızca iki işte yazar: ESP kartına program yükleme ve eski bir sürümü geri yükleme. İkisi de cihazın adını ve makinenin güvenli olduğunu sorar, önce cihazda olanı saklar.
- Bir kişi, panelin düğmelerine VNC üzerinden de basabilir. Bunun için ayrı yetki ve gerekçe gerekir, aynı anda tek kişi yapabilir ve denetim kaydına yazılır.
- Parola veya okuma koruması aşılmaz; sonuç "korumalı" olarak gösterilir.
- Sunucu başta yalnızca kurulduğu bilgisayardan açılır. Yönetici ağ erişimini açarsa bağlantı TLS ile şifrelenir.
- Cihaz parolaları şifreli saklanır, yapılan işlemler zincirlenmiş bir denetim kaydına yazılır.

## Belgeler

- Kurulum: [Windows](docs/kurulum.md), [Linux ve Mac](docs/kurulum-linux-mac.md)
- [Mühendislik bilgisayarı: üreticinin programıyla yedek, geri yükleme ve bilgisayar imajı](docs/muhendislik-bilgisayari.md)
- [Mimari](docs/mimari.md)
- [Cihaz kütüphanesi nasıl genişletilir](library/README.md)
- [Gerçek cihazda ilk deneme ve kayıt formu](docs/saha-testi.md)
- [Araştırma notları](docs/arastirma)

## Lisans

[AGPL-3.0-or-later](LICENSE). Geliştiren: Ubden® · [www.ubden.com](https://www.ubden.com) · support@ubden.com

Ürün ve marka adları ile logolar sahiplerine aittir ve yalnızca hangi cihazların desteklendiğini göstermek için kullanılır; üreticilerle bağlantı veya onay ifade etmez. Logolar [Simple Icons](https://simpleicons.org) koleksiyonundandır. Cihaz çizimleri bu proje için sıfırdan yapıldı; fotoğraf ve logo içermez.
