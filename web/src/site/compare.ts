import type { Text } from '../api/types'

export type Answer = 'yes' | 'partly' | 'no' | 'unknown'

export interface Cell {
  answer: Answer
  /** The limit or the reason, in one short sentence. */
  why: Text
  /** Where it was read. Empty only for OTCenter itself. */
  source?: string
}

export interface Product {
  id: string
  name: string
  maker: string
}

export interface Row {
  id: string
  name: Text
  cells: Record<Product['id'], Cell>
}

/** The day on which the pages of the other products were last read. */
export const READ_ON = '2026-12-30'

export const PRODUCTS: Product[] = [
  { id: 'otcenter', name: 'OTCenter', maker: 'Ubden®' },
  { id: 'otserver', name: 'OTserver', maker: 'OTserver' },
  { id: 'octoplant', name: 'octoplant', maker: 'AMDT' },
  { id: 'assetcentre', name: 'AssetCentre', maker: 'Rockwell' },
  { id: 'copia', name: 'Copia', maker: 'Copia Automation' },
  { id: 'sda', name: 'SDA', maker: 'Software Defined A.' },
  { id: 'otbase', name: 'OTbase', maker: 'Langner' },
]

const cell = (answer: Answer, tr: string, en: string, source?: string): Cell => ({ answer, why: { tr, en }, source })

const OTSERVER = 'https://github.com/OTserverOtter/OTserver'
const OTSERVER_SITE = 'https://www.otserver.org'
const JOLTEK_SITE = 'https://www.joltek.com'
const ROCKWELL = 'https://www.rockwellautomation.com'
const ROCKWELL_NOTES = 'https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1='
const ROCKWELL_BOOKS = 'https://literature.rockwellautomation.com/idc/groups/literature/documents'
const COPIA = 'https://docs.copia.io'
const SDA = 'https://docs.eu1.sdaconsole.io'
const SDA_SITE = 'https://www.softwaredefinedautomation.io'
const OTBASE = 'https://otbase.com'

/**
 * Read from the public pages of each maker and checked a second time. `unknown` means that the
 * pages do not mention it, not that the product cannot do it.
 */
export const ROWS: Row[] = [
  {
    id: 'open_source',
    name: { tr: 'Açık kaynak', en: 'Open source' },
    cells: {
      otcenter: cell(
        'yes',
        'Bütün kaynak AGPL-3.0 lisansıyla GitHub’da.',
        'All of the source is on GitHub under AGPL-3.0.',
      ),
      otserver: cell(
        'yes',
        'Sunucu, tarayıcı ve yardımcı program AGPL-3.0 ile açık.',
        'Server, scanner and agent are open under AGPL-3.0.',
        OTSERVER,
      ),
      octoplant: cell(
        'no',
        'Ticari lisanslı yazılım.',
        'Commercial licensed software.',
        'https://amdt.com/wp-content/uploads/2026/09/GT_EN_AMDT_62026.pdf',
      ),
      assetcentre: cell(
        'no',
        'Ticari lisanslı yazılım.',
        'Commercial licensed software.',
        `${ROCKWELL}/en-us/company/about-us/legal-notices/software-cloud-services-agreement.html`,
      ),
      copia: cell(
        'no',
        'Koşullar süreli ve devredilemez bir kullanım hakkı veriyor.',
        'The terms grant a limited, non-transferable licence for the paid term.',
        'https://copia.io/terms-of-service/',
      ),
      sda: cell(
        'no',
        'Mülkiyet üreticide, müşteri sınırlı kullanım hakkı alıyor.',
        'The maker keeps ownership; the customer gets a limited right of use.',
        `${SDA_SITE}/terms-and-conditions/`,
      ),
      otbase: cell(
        'no',
        'Cihaz sayısına göre lisanslanan ticari ürün.',
        'A commercial product licensed by number of devices.',
        `${OTBASE}/products/otbase-enterprise/`,
      ),
    },
  },
  {
    id: 'free',
    name: { tr: 'Ücretsiz', en: 'Free of charge' },
    cells: {
      otcenter: cell('yes', 'Cihaz sınırı ve lisans ücreti yok.', 'No device limit and no licence fee.'),
      otserver: cell(
        'yes',
        'AGPL sürümü ücretsiz.',
        'The AGPL version is free of charge.',
        `${OTSERVER}/blob/main/LICENCE.md`,
      ),
      octoplant: cell(
        'no',
        'Cihaz sayısına göre üç sürüm hâlinde satılıyor.',
        'Sold in three editions, by number of devices.',
        'https://octoplant.com/pricing/',
      ),
      assetcentre: cell(
        'no',
        'Kalıcı ya da abonelik lisansıyla satılıyor, temel paket 10 cihaz.',
        'Sold as a perpetual or subscription licence; the base package covers 10 assets.',
        `${ROCKWELL_BOOKS}/sg/ftalk-sg004_-en-p.pdf`,
      ),
      copia: cell(
        'no',
        'Yazma yetkisi olan her kullanıcı ücretli.',
        'Every user with write permission is a paid seat.',
        `${COPIA}/docs/git-based-source-control/administration/organizations-and-billing.md`,
      ),
      sda: cell(
        'no',
        'Cihaz başına abonelik, ücretsiz deneme var.',
        'A subscription per device; there is a free trial.',
        `${SDA_SITE}/pricing/`,
      ),
      otbase: cell(
        'partly',
        'İki keşif aracı ücretsiz, merkezî envanter lisanslı.',
        'Two discovery tools are free; the central inventory is licensed.',
        `${OTBASE}/download-now/`,
      ),
    },
  },
  {
    id: 'no_cloud',
    name: { tr: 'Bulut olmadan çalışma', en: 'Runs without a cloud' },
    cells: {
      otcenter: cell(
        'yes',
        'Kendi bilgisayarınızda çalışır, internet gerekmez.',
        'Runs on your own computer and needs no internet.',
      ),
      otserver: cell(
        'yes',
        'Kendi sunucunuzda çalışır, çevrimiçi kaynaklar kapatılabilir.',
        'Self-hosted; online feeds can be switched off.',
        `${OTSERVER_SITE}/docs/configuration/docker-deployment/`,
      ),
      octoplant: cell(
        'yes',
        'Yerel sunucu; Bosch her tesisinde kendi kurulumunu kullanıyor.',
        'A local server; Bosch has an installation of its own at every site.',
        'https://amdt.com/resources/backup-for-manufacturing-a-service-for-all-global-bosch-locations/',
      ),
      assetcentre: cell(
        'yes',
        'Fabrikadaki sunucularda çalışır, internetsiz kullanım belgeli.',
        'Runs on servers in the plant; use without internet is documented.',
        `${ROCKWELL_NOTES}66127`,
      ),
      copia: cell(
        'partly',
        'Varsayılan üreticinin bulutu; kendi barındırma AWS ve Azure için belgeli.',
        'The maker’s cloud is the default; self-hosting is documented for AWS and Azure.',
        `${COPIA}/self-hosted-docs/getting-started/before-you-get-started.md`,
      ),
      sda: cell(
        'yes',
        'Üretici, sunucunun müşterinin kendi altyapısında da çalıştığını yazıyor; kurulum belgesini bulamadık.',
        'The maker says that the server can run in the customer’s own infrastructure; we found no guide for it.',
        `${SDA_SITE}/service/compliance/`,
      ),
      otbase: cell(
        'yes',
        'Enterprise sürümü kendi sunucunuzda çalışır.',
        'The Enterprise edition runs on your own server.',
        `${OTBASE}/products/otbase-enterprise/`,
      ),
    },
  },
  {
    id: 'simple_install',
    name: { tr: 'Tek dosyayla kurulum', en: 'Installs from one file' },
    cells: {
      otcenter: cell(
        'partly',
        'Kurulum dosyası Windows Server 2022’de denendi ama henüz yayımlanmadı, imzasız.',
        'The setup file was tried on Windows Server 2022, but it is not published or signed yet.',
      ),
      otserver: cell(
        'no',
        'Docker Compose ve MongoDB 8 gerekiyor.',
        'Needs Docker Compose and MongoDB 8.',
        `${OTSERVER_SITE}/docs/configuration/docker-deployment/`,
      ),
      octoplant: cell(
        'unknown',
        'Sunucu ve istemcilerden oluşuyor; nasıl kurulduğu açık sayfalarda yazmıyor.',
        'It has a server and clients; the public pages do not say how they are installed.',
        `${JOLTEK_SITE}/technologies/amdt/octoplant/architecture`,
      ),
      assetcentre: cell(
        'no',
        'Önce ayrıca Microsoft SQL Server kurulmalı.',
        'Microsoft SQL Server must be installed separately first.',
        `${ROCKWELL_BOOKS}/in/ftac-in005_-en-e.pdf`,
      ),
      copia: cell(
        'partly',
        'Bulutta yalnızca bir yardımcı program; kendi sunucunuzda Kubernetes gerekir.',
        'In the cloud only an agent; on your own server it needs Kubernetes.',
        `${COPIA}/self-hosted-docs/copia-web-app/self-hosted-bootstrap-pre-requisites`,
      ),
      sda: cell(
        'partly',
        'Bulutta yalnızca bir ağ geçidi; yerel sunucu için kılavuz bulunamadı.',
        'In the cloud only a gateway; no guide for a local server was found.',
        `${SDA}/core-concepts-and-features/sda-gateway/step-2-gateway-installation`,
      ),
      otbase: cell(
        'no',
        'Merkezî envanter Docker, Podman ya da Kubernetes ister.',
        'The central inventory needs Docker, Podman or Kubernetes.',
        `${OTBASE}/products/otbase-enterprise/`,
      ),
    },
  },
  {
    id: 'device_backup',
    name: { tr: 'Cihazdan zamanlanmış yedek', en: 'Scheduled backup from the device' },
    cells: {
      otcenter: cell(
        'yes',
        'S7-300/400, S7-1500 (V4.2’den itibaren, izin verirseniz çalışırken), Omron CS, CJ, CP1L ve CP1H, Schneider M241/M251/M262 ve bazı IoT cihazlarından doğrudan; simülatörde denendi. Öbürleri üreticinin programını ister; o yol gerçek yazılımla denenmedi.',
        'Straight from S7-300/400, S7-1500 (from V4.2, while running if you allow it), Omron CS, CJ, CP1L and CP1H, Schneider M241/M251/M262 and some IoT devices; tried on simulators. Others need the maker’s program; that way has not been tried with the real software.',
      ),
      otserver: cell(
        'no',
        'Yalnızca kimlik bilgisi okur, program blokları alınmaz.',
        'Reads identity data only; program blocks are not fetched.',
        `${OTSERVER_SITE}/protocols/s7/`,
      ),
      octoplant: cell(
        'yes',
        'PLC, HMI, robot, CNC ve sürücüler için; derinlik cihaza göre değişir.',
        'For PLCs, HMIs, robots, CNCs and drives; the depth depends on the device.',
        'https://octoplant.com/solutions/plc-scada-hmi-backup-version-control-recovery/',
      ),
      assetcentre: cell(
        'yes',
        'Rockwell ile bazı Siemens, Schneider ve Mitsubishi cihazları; ek lisans ve üreticinin yazılımı gerekir.',
        'Rockwell and some Siemens, Schneider and Mitsubishi devices; needs an extra licence and the maker’s software.',
        `${ROCKWELL_NOTES}66127`,
      ),
      copia: cell(
        'yes',
        'DeviceLink takvimle, üreticinin yazılımını kullanarak yedekler; bazı markalarda yalnızca sürüm takibi var.',
        'DeviceLink backs up on a schedule, using the maker’s software; some brands have version control only.',
        `${COPIA}/docs/devicelink/jobs/creating-jobs.md`,
      ),
      sda: cell(
        'yes',
        'İstendiğinde ya da takvimle; bazı araçlarda yalnızca dosya yedeği.',
        'On demand or on a schedule; for some tools files only.',
        `${SDA}/core-concepts-and-features/pipelines/pipeline-actions`,
      ),
      otbase: cell(
        'unknown',
        'Program okuma anlatılmıyor, yalnızca yapılandırma verisi.',
        'Reading programs is not described, only configuration data.',
        `${OTBASE}/features/ot-configuration-management/`,
      ),
    },
  },
  {
    id: 'history',
    name: { tr: 'Programların sürüm geçmişi', en: 'Version history of programs' },
    cells: {
      otcenter: cell(
        'yes',
        'Her sürüm tarihi ve nereden geldiğiyle saklanır.',
        'Every version is kept with its date and where it came from.',
      ),
      otserver: cell(
        'partly',
        'Envanter kayıtlarının değişikliği tutulur, program sürümleri tutulmaz.',
        'Changes of inventory records are kept, program versions are not.',
        `${OTSERVER}/blob/main/src/collections/AuditLogs.ts`,
      ),
      octoplant: cell(
        'yes',
        'Neyin, ne zaman ve kim tarafından değiştiği kaydedilir.',
        'Records what changed, when and by whom.',
        'https://amdt.com/about-octoplant/',
      ),
      assetcentre: cell(
        'yes',
        'Sürüm numarası, tarih, kullanıcı ve açıklama tutulur.',
        'Keeps number, date, user and comment of each version.',
        `${ROCKWELL}/en-pl/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/archive/ftac-archive-faq.html`,
      ),
      copia: cell(
        'yes',
        'Her değişiklik açıklaması, zamanı ve kişisiyle kaydedilir.',
        'Every change is kept with a message, the time and the person.',
        `${COPIA}/docs/git-based-source-control/basic/making-changes/saving-changes.md`,
      ),
      sda: cell(
        'yes',
        'Her sürümde kimin, neyi, ne zaman değiştirdiği görünür.',
        'Each version shows who changed what and when.',
        `${SDA_SITE}/service/version-control/`,
      ),
      otbase: cell(
        'partly',
        'Cihaz başına yapılandırma zaman çizelgesi var, program sürümleri anlatılmıyor.',
        'A configuration timeline per device; versions of the program are not described.',
        `${OTBASE}/features/ot-configuration-management/`,
      ),
    },
  },
  {
    id: 'git',
    name: { tr: 'Geçmiş git deposunda', en: 'History kept in git' },
    cells: {
      otcenter: cell('yes', 'Her cihazın kendi git deposu var.', 'Each device has a git repository of its own.'),
      otserver: cell(
        'no',
        'Kayıtlar uygulamanın veritabanında.',
        'Records are kept in the application’s database.',
        `${OTSERVER}/blob/main/src/collections/AuditLogs.ts`,
      ),
      octoplant: cell(
        'no',
        'Git yerine onaylı sürüm düzeni var: dosya alınır, değiştirilir, geri verilir.',
        'Uses approved versions with check-out and check-in instead of git.',
        `${JOLTEK_SITE}/technologies/automation-change-management/plc-version-control-software-comparison`,
      ),
      assetcentre: cell(
        'no',
        'Sürümler Microsoft SQL Server’da saklanır.',
        'Versions are kept in Microsoft SQL Server.',
        `${JOLTEK_SITE}/blog/factorytalk-assetcentre`,
      ),
      copia: cell(
        'yes',
        'Projeler git deposudur, komut satırından da kullanılır.',
        'Projects are git repositories and also work from the command line.',
        `${COPIA}/docs/support/faqs/git-based-source-control.md`,
      ),
      sda: cell(
        'partly',
        'GitHub’a bağlanabilir; kendi geçmişinin git olduğu yazmıyor.',
        'Can be linked to GitHub; its own history is not said to be git.',
        `${SDA_SITE}/faq-integration/`,
      ),
      otbase: cell(
        'unknown',
        'Okunan sayfalarda git geçmiyor.',
        'The pages read do not mention git.',
        `${OTBASE}/features/ot-configuration-management/`,
      ),
    },
  },
  {
    id: 'diff',
    name: { tr: 'İki sürüm arasındaki fark', en: 'Difference between two versions' },
    cells: {
      otcenter: cell(
        'yes',
        'L5X, SCL, TIA dışa aktarımı ve PLCopen XML gibi açık biçimlerde satır satır ya da basamak basamak. Kapalı projede, üreticinin programı onu metne çevirmedikçe yalnızca dosyanın değiştiği görülür.',
        'Line by line or rung by rung for open formats such as L5X, SCL, TIA exports and PLCopen XML. For a closed project you only see that the file changed, unless the maker’s program turns it into text.',
      ),
      otserver: cell(
        'unknown',
        'Program sürümlerinin karşılaştırılması geçmiyor.',
        'Comparing program versions is not mentioned.',
        `${OTSERVER_SITE}/features/`,
      ),
      octoplant: cell(
        'yes',
        'Grafik, tablo ya da metin; ayrıntı cihaza göre değişir.',
        'As graphics, tables or text; the detail depends on the device.',
        'https://octoplant.com/octoplant/',
      ),
      assetcentre: cell(
        'yes',
        'Logix programları mantık düzeyinde, bazı cihazlarda yalnızca sağlama toplamı.',
        'Logix programs at logic level; some devices by checksum only.',
        `${JOLTEK_SITE}/blog/factorytalk-assetcentre`,
      ),
      copia: cell(
        'yes',
        'Başlıca PLC araçlarında grafik, diğerlerinde metin.',
        'Graphical for the main PLC tools, text for others.',
        `${COPIA}/docs/overview/supported-vendors-and-device-types`,
      ),
      sda: cell(
        'yes',
        'Tarayıcıda yan yana; her aracı kapsamıyor.',
        'Side by side in the browser; not for every tool.',
        `${SDA}/core-concepts-and-features/projects/project-view-and-compare`,
      ),
      otbase: cell(
        'unknown',
        'İki program sürümünün karşılaştırılması anlatılmıyor.',
        'Comparing two program versions is not described.',
        `${OTBASE}/features/ot-configuration-management/`,
      ),
    },
  },
  {
    id: 'outside_change',
    name: { tr: 'Dışarıdan değişikliği fark etme', en: 'Noticing changes made outside' },
    cells: {
      otcenter: cell(
        'yes',
        'S7-300/400, S7-1500 (V4.2’den itibaren), Omron CS/CJ ve Schneider M221/M241/M251/M262’de program ya da sağlaması karşılaştırılır. Rockwell, Mitsubishi, Delta, LS ve Weintek’te yalnızca ipucu vardır, FATEK ve ABB’de o da yok.',
        'On S7-300/400, S7-1500 (from V4.2), Omron CS/CJ and Schneider M221/M241/M251/M262 the program or its checksum is compared. Rockwell, Mitsubishi, Delta, LS and Weintek give only a hint; FATEK and ABB not even that.',
      ),
      otserver: cell(
        'partly',
        'Yazılım sürümü gibi alanlar değişince bildirir, programa bakmaz.',
        'Reports changed fields such as the firmware version, not the program.',
        `${OTSERVER}/blob/main/src/domain/assetNotifications.ts`,
      ),
      octoplant: cell(
        'yes',
        'Takvimli işler cihazı onaylı sürümle karşılaştırır.',
        'Scheduled jobs compare the device with the approved version.',
        'https://amdt.com/about-octoplant/',
      ),
      assetcentre: cell(
        'yes',
        'Logix 5000 değişiklik günlüğünü okur, diğerlerini takvimle karşılaştırır.',
        'Reads the change log of Logix 5000 controllers; compares others on a schedule.',
        `${ROCKWELL}/en-us/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/schedules.html`,
      ),
      copia: cell(
        'yes',
        'Her yedek öncekiyle karşılaştırılır ve e-posta gönderilebilir.',
        'Each backup is compared with the last one and can trigger an e-mail.',
        `${COPIA}/docs/devicelink/administration/notifications.md`,
      ),
      sda: cell(
        'yes',
        'Yedek, hedef sürümle karşılaştırılır.',
        'A backup is compared with the target version.',
        `${SDA}/core-concepts-and-features/devices/device-backups`,
      ),
      otbase: cell(
        'yes',
        'Üretici program ve yazılım değişikliklerini algıladığını söylüyor, markaları yazmıyor.',
        'The maker says it detects logic and firmware changes; brands are not named.',
        `${OTBASE}/features/ot-configuration-management/`,
      ),
    },
  },
  {
    id: 'restore',
    name: { tr: 'Cihaza geri yükleme', en: 'Writing back to the device' },
    cells: {
      otcenter: cell(
        'yes',
        'S7-1500 ve S7-1200 G2’ye (CPU STOP’tayken), Schneider M241/M251/M262’ye ve Node-RED’e doğrudan; yalnızca simülatörde denendi. Öbürleri üreticinin programını ister; o yol gerçek yazılımla denenmedi.',
        'Straight into S7-1500 and S7-1200 G2 (CPU in STOP), Schneider M241/M251/M262 and Node-RED; tried on simulators only. Others need the maker’s program; that way has not been tried with the real software.',
      ),
      otserver: cell(
        'no',
        'Tarayıcı yalnızca okur.',
        'The scanner only reads.',
        'https://github.com/OTserverOtter/OTserver-otter',
      ),
      octoplant: cell(
        'yes',
        'Üretici son geçerli sürümün tek düğmeyle geri geldiğini söylüyor; yolu cihaza göre değişir.',
        'The maker says the last valid state comes back at the push of a button; how depends on the device.',
        'https://octoplant.com/solutions/plc-scada-hmi-backup-version-control-recovery/',
      ),
      assetcentre: cell(
        'partly',
        'Arşiv sürümü verir, yüklemeyi kullanıcı yapar.',
        'The archive supplies the version; the user downloads it to the controller.',
        `${ROCKWELL_BOOKS}/um/secure-um001_-en-p.pdf`,
      ),
      copia: cell(
        'partly',
        'Sürümü verir, cihaza kendisi yazmaz; yüklemeyi kullanıcı yapar.',
        'Hands out the version but does not write it; the user loads it into the device.',
        'https://help.copia.io/knowledge/can-devicelink-deploy-code-to-devices',
      ),
      sda: cell(
        'yes',
        'Saklanan sürüm ağ geçidinden cihaza yazılabilir; her araçta değil.',
        'A stored version can be written through the gateway; not for every tool.',
        `${SDA}/core-concepts-and-features/pipelines/pipeline-supported-vendors/`,
      ),
      otbase: cell(
        'unknown',
        'Cihaza geri yazma anlatılmıyor.',
        'Writing back to a device is not described.',
        `${OTBASE}/features/ot-configuration-management/`,
      ),
    },
  },
  {
    id: 'image',
    name: { tr: 'Disk veya hafıza kartı imajı', en: 'Images of disks or memory cards' },
    cells: {
      otcenter: cell(
        'yes',
        'Hafıza kartı ve sökülmüş disk doğrudan (yalnızca Windows’ta); çalışan bilgisayar, kurduğunuz bir imaj programıyla alınır ve onunla geri yüklenir. Elle başlatılır, gerçek kartla denenmedi.',
        'Memory cards and removed disks directly (on Windows only); a running computer with an imaging program you set up, which also restores it. Started by hand; not tried with a real card.',
      ),
      otserver: cell(
        'unknown',
        'Okunan sayfalarda geçmiyor.',
        'Not mentioned on the pages read.',
        `${OTSERVER_SITE}/features/`,
      ),
      octoplant: cell(
        'yes',
        'Disk imajı alır ve geri yükler, bunun için başka üreticilerin araçlarını kullanır; hafıza kartları geçmiyor.',
        'Takes and restores drive images with tools of other makers; memory cards are not mentioned.',
        'https://amdt.com/resources/drive-recovery-in-a-silicon-wafer-manufacturing-facility/',
      ),
      assetcentre: cell(
        'unknown',
        'Uzak bilgisayarın klasör yedeği var, imaj geçmiyor.',
        'Backs up folders of a remote computer; images are not mentioned.',
        `${ROCKWELL}/en-fi/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/welcome-to-factorytalk-assetcentre/ftac-disaster-recov-capability/remote-comp-disaster-recov.html`,
      ),
      copia: cell(
        'unknown',
        'Kendi imaj özelliği anlatılmıyor; iş ortağı sayfası Acronis’i gösteriyor.',
        'No imaging of its own is described; a partner page points to Acronis.',
        'https://www.acronis.com/en/integrations/copia-automation.md',
      ),
      sda: cell(
        'unknown',
        'İşlem listesinde imaj geçmiyor.',
        'The list of actions does not mention images.',
        `${SDA}/core-concepts-and-features/pipelines/pipeline-actions`,
      ),
      otbase: cell(
        'unknown',
        'Okunan sayfalarda geçmiyor.',
        'Not mentioned on the pages read.',
        `${OTBASE}/features/ot-configuration-management/`,
      ),
    },
  },
  {
    id: 'vnc',
    name: { tr: 'Panel ekranı tarayıcıda (VNC)', en: 'Panel screen in the browser (VNC)' },
    cells: {
      otcenter: cell(
        'yes',
        'Önce yalnızca izleme; kumanda ayrı izin ister, oturum kaydedilir.',
        'Watching first; control needs its own permission and the session is recorded.',
      ),
      otserver: cell(
        'unknown',
        'Okunan sayfalarda geçmiyor.',
        'Not mentioned on the pages read.',
        `${OTSERVER_SITE}/features/`,
      ),
      octoplant: cell(
        'unknown',
        'Okunan sayfalarda geçmiyor.',
        'Not mentioned on the pages read.',
        'https://octoplant.com/octoplant/',
      ),
      assetcentre: cell(
        'unknown',
        'Okunan sürüm notlarında geçmiyor.',
        'Not mentioned in the release notes read.',
        `${ROCKWELL_NOTES}64737`,
      ),
      copia: cell(
        'unknown',
        'Belge dizininde böyle bir sayfa yok.',
        'The index of the documentation has no such page.',
        `${COPIA}/docs/llms.txt`,
      ),
      sda: cell(
        'unknown',
        'Cihazlara güvenli tünel var, VNC geçmiyor.',
        'There is a secure tunnel to devices; VNC is not mentioned.',
        `${SDA}/platform-overview/architecture/sda-connectivity-service/`,
      ),
      otbase: cell(
        'unknown',
        'Okunan sayfalarda geçmiyor.',
        'Not mentioned on the pages read.',
        `${OTBASE}/features/ot-asset-inventory/`,
      ),
    },
  },
  {
    id: 'plan',
    name: { tr: 'Kat planında yerleşim', en: 'Placement on a floor plan' },
    cells: {
      otcenter: cell(
        'yes',
        'Kendi planınızı yükler, cihazları üzerine sürüklersiniz.',
        'You add your own plan and drag the devices onto it.',
      ),
      otserver: cell(
        'unknown',
        'Ağ haritası ve tesis ağacı var, kat planı geçmiyor.',
        'Has a network map and a site tree; a floor plan is not mentioned.',
        `${OTSERVER_SITE}/features/`,
      ),
      octoplant: cell(
        'unknown',
        'Konum bilgisi var, kat planı geçmiyor.',
        'Tracks locations; a floor plan is not mentioned.',
        'https://octoplant.com/solutions/asset-management/',
      ),
      assetcentre: cell(
        'unknown',
        'Cihaz ağacı var, kat planı geçmiyor.',
        'Has an asset tree; a floor plan is not mentioned.',
        `${ROCKWELL}/en-fi/docs/factorytalk-assetcentre/16-00-00/assetcentrewebhelp-ditamap/welcome-to--ftasc--web-client/assets.html`,
      ),
      copia: cell(
        'unknown',
        'Pano beş grafikten oluşuyor, plan geçmiyor.',
        'The dashboard has five charts; a plan is not mentioned.',
        `${COPIA}/docs/devicelink/dashboard.md`,
      ),
      sda: cell(
        'partly',
        'Ağ geçitlerini dünya haritasında gösterir, kat planı anlatılmıyor.',
        'Shows gateways on a world map; a floor plan is not described.',
        `${SDA}/introduction/release-notes/release-notes-Q2_2026`,
      ),
      otbase: cell(
        'yes',
        'Üretici, cihazların yerini gösteren kat haritalarından söz ediyor.',
        'The maker describes floor maps that show where each device is.',
        `${OTBASE}/`,
      ),
    },
  },
  {
    id: 'drawings',
    name: { tr: 'Her model için çizim', en: 'A drawing for each model' },
    cells: {
      otcenter: cell(
        'yes',
        '1353 model; 1167’sinin ölçüsü belgeden, kalanlar yaklaşık.',
        '1353 models; the size of 1167 is from a document, the others are approximate.',
      ),
      otserver: cell(
        'unknown',
        'Katalog üretici ve ürün kayıtlarından oluşuyor.',
        'The catalogue is described as maker and product records.',
        `${OTSERVER_SITE}/docs/inventory-structure/device-catalog/`,
      ),
      octoplant: cell(
        'unknown',
        'Okunan sayfalarda geçmiyor.',
        'Not mentioned on the pages read.',
        'https://octoplant.com/solutions/asset-management/',
      ),
      assetcentre: cell(
        'unknown',
        'Okunan sayfalarda geçmiyor.',
        'Not mentioned on the pages read.',
        `${ROCKWELL}/en-fi/docs/factorytalk-assetcentre/16-00-00/assetcentrewebhelp-ditamap/welcome-to--ftasc--web-client/assets.html`,
      ),
      copia: cell(
        'unknown',
        'Cihaz kaydında resim geçmiyor.',
        'The device record does not mention a picture.',
        `${COPIA}/docs/devicelink/projects-and-devices.md`,
      ),
      sda: cell(
        'unknown',
        'Cihaz sayfasında resim geçmiyor.',
        'The device page does not mention a picture.',
        `${SDA}/core-concepts-and-features/devices/`,
      ),
      otbase: cell(
        'partly',
        'Ürüne resim eklenebilir; yoksa logo ya da simge görünür.',
        'A picture can be set for a product; otherwise a logo or an icon is shown.',
        'https://support.langner.com/hc/en-us/articles/360022392971-Device-profiles',
      ),
    },
  },
  {
    id: 'live_io',
    name: { tr: 'Canlı giriş ve çıkışlar', en: 'Live inputs and outputs' },
    cells: {
      otcenter: cell(
        'yes',
        'Birçok sürücüde, çizimin üzerinde; yalnızca okunur.',
        'With many drivers, on the drawing itself; read only.',
      ),
      otserver: cell(
        'no',
        'Belgeler Modbus ve S7 değerlerinin okunmadığını söylüyor.',
        'The documents say Modbus and S7 values are not read.',
        `${OTSERVER_SITE}/protocols/modbus-tcp/`,
      ),
      octoplant: cell(
        'unknown',
        'Durum yedek işlerinden geliyor, canlı değer geçmiyor.',
        'Status comes from jobs; live values are not mentioned.',
        'https://octoplant.com/solutions/asset-management/',
      ),
      assetcentre: cell(
        'unknown',
        'Okunan sürüm notlarında geçmiyor.',
        'Not mentioned in the release notes read.',
        `${ROCKWELL_NOTES}64737`,
      ),
      copia: cell(
        'unknown',
        'Cihaz sayfalarında geçmiyor.',
        'Not mentioned on the device pages.',
        `${COPIA}/docs/devicelink/projects-and-devices.md`,
      ),
      sda: cell(
        'partly',
        'Temmuz 2026’da seçili müşterilere kapalı ön izleme olarak duyuruldu.',
        'Announced in July 2026 as a private preview for selected customers.',
        `${SDA_SITE}/resources/news/software-defined-automation-launches-five-new-platform-capabilities-at-automate-2026/`,
      ),
      otbase: cell(
        'unknown',
        'Keşif 24 saatte bir çalışıyor, canlı değer geçmiyor.',
        'Discovery runs every 24 hours; live values are not mentioned.',
        `${OTBASE}/features/ot-asset-inventory/`,
      ),
    },
  },
  {
    id: 'iot',
    name: { tr: 'ESP, Raspberry Pi, MQTT, Zigbee', en: 'ESP, Raspberry Pi, MQTT, Zigbee' },
    cells: {
      otcenter: cell(
        'yes',
        'ESPHome, Tasmota, Shelly, Zigbee2MQTT, Node-RED ve Raspberry Pi.',
        'ESPHome, Tasmota, Shelly, Zigbee2MQTT, Node-RED and Raspberry Pi.',
      ),
      otserver: cell(
        'partly',
        'Tarayıcısı Raspberry Pi’de çalışır; MQTT ve Zigbee geçmiyor.',
        'Its scanner runs on a Raspberry Pi; MQTT and Zigbee are not mentioned.',
        `${OTSERVER_SITE}/scanner/`,
      ),
      octoplant: cell(
        'partly',
        'Genel olarak IoT cihazlarından söz ediyor, bunların adı geçmiyor.',
        'Speaks of IoT devices in general; none of these is named.',
        'https://octoplant.com/octoplant/',
      ),
      assetcentre: cell(
        'partly',
        'Rockwell’in OptixEdge ağ geçidini yedekler, bunların adı geçmiyor.',
        'Backs up Rockwell’s OptixEdge gateways; none of these is named.',
        `${ROCKWELL_NOTES}66127`,
      ),
      copia: cell(
        'unknown',
        'Adları geçmiyor; genel FTP yedeği bazılarına ulaşabilir.',
        'Not named; the generic FTP backup might reach some of them.',
        `${COPIA}/docs/overview/supported-vendors-and-device-types`,
      ),
      sda: cell(
        'unknown',
        'Ağ geçidi Raspberry Pi’de çalışabilir, yönetimi anlatılmıyor.',
        'Its gateway can run on a Raspberry Pi; managing them is not described.',
        `${SDA}/core-concepts-and-features/sda-gateway/`,
      ),
      otbase: cell(
        'partly',
        'Keşif programı Raspberry Pi’de çalışır, yönetimi anlatılmıyor.',
        'Its discovery runs on a Raspberry Pi; managing them is not described.',
        `${OTBASE}/features/ot-asset-discovery/`,
      ),
    },
  },
  {
    id: 'asian_brands',
    name: { tr: 'Delta, FATEK, LS, Weintek bağlantısı', en: 'Connects to Delta, FATEK, LS, Weintek' },
    cells: {
      otcenter: cell(
        'yes',
        'Sağlık izlenir: Delta’da DVP, Weintek’te projesinde MODBUS sunucusu olan paneller. Geçmiş proje dosyasından.',
        'Watches health: DVP from Delta, Weintek panels with a MODBUS server in the project. History comes from the project file.',
      ),
      otserver: cell(
        'partly',
        'Üretici listesinde yalnızca Delta var, tarayıcı belgelerinde geçmiyor.',
        'Only Delta is in its list of makers; the scanner documents do not name it.',
        'https://github.com/OTserverOtter/OTserver-metadata/blob/main/data/ot-manufacturers.json',
      ),
      octoplant: cell(
        'unknown',
        'Açık sayfalarda adları yok; tam cihaz listesi giriş istiyor.',
        'Not named on public pages; the full device list needs a login.',
        `${JOLTEK_SITE}/technologies/amdt/supported-devices`,
      ),
      assetcentre: cell(
        'unknown',
        'Sürüm notlarında adları geçmiyor.',
        'Not named in the release notes.',
        `${ROCKWELL_NOTES}66127`,
      ),
      copia: cell(
        'unknown',
        'Listedeki 18 marka arasında yoklar; genel FTP yedeği işe yarayabilir.',
        'Not among the 18 brands listed; the generic FTP backup might help.',
        'https://copia.io/solutions/vendor/',
      ),
      sda: cell(
        'unknown',
        'Marka listesinde yoklar; genel FTP yedeği işe yarayabilir.',
        'Not in the list of brands; the generic FTP backup might help.',
        `${SDA}/getting-started/supported-automation-vendors`,
      ),
      otbase: cell(
        'unknown',
        'Marka listesi yok, adları geçmiyor.',
        'There is no list of brands and none is named.',
        `${OTBASE}/features/ot-asset-discovery/`,
      ),
    },
  },
  {
    id: 'field_proven',
    name: { tr: 'Gerçek fabrikada kullanım', en: 'Used in real plants' },
    cells: {
      otcenter: cell(
        'no',
        'Yalnızca kendi simülatörlerimizle denendi.',
        'So far tried only against our own simulators.',
      ),
      otserver: cell(
        'unknown',
        'Sitede müşteri adı yok; depo Ağustos 2026’da açılmış.',
        'The site names no customers; the repository dates from August 2026.',
        `${OTSERVER_SITE}/`,
      ),
      octoplant: cell(
        'yes',
        'Bosch ve thyssenkrupp Presta gibi müşterileri yayımlıyor.',
        'Names customers such as Bosch and thyssenkrupp Presta.',
        'https://amdt.com/resources/thyssenkrupp-presta-ag/',
      ),
      assetcentre: cell(
        'yes',
        'CpK Interior Products üç fabrikasında kullanıyor.',
        'CpK Interior Products uses it in three plants.',
        `${ROCKWELL}/en-us/company/news/case-studies/auto-tier-asset-control.html`,
      ),
      copia: cell(
        'yes',
        'Amazon’u müşteri olarak yayımlıyor.',
        'Names Amazon as a customer.',
        'https://copia.io/resources/amazon-uses-copia-to-connect-1000-plcs/',
      ),
      sda: cell(
        'yes',
        'GRASS gibi müşterileri yayımlıyor.',
        'Names customers such as GRASS.',
        `${SDA_SITE}/our-customers/grass-improves-plc-management-with-software-defined-automation-version-control/`,
      ),
      otbase: cell(
        'partly',
        'Üretici büyük işletmelerle çalıştığını yazıyor; adı verilen bir müşteri bulamadık.',
        'The maker says it works with large enterprises; we found no customer named.',
        `${OTBASE}/company/`,
      ),
    },
  },
  {
    id: 'support',
    name: { tr: 'Üretici destek sözleşmesi', en: 'Support contract from the maker' },
    cells: {
      otcenter: cell(
        'no',
        'Soru için bir e-posta adresi var, sözleşmeli destek yok.',
        'There is an address for questions, but no support contract.',
      ),
      otserver: cell(
        'partly',
        'İstek üzerine deniyor, ama “yakında” yazıyor.',
        'Offered on request, but marked as coming soon.',
        `${OTSERVER_SITE}/enterprise/`,
      ),
      octoplant: cell(
        'yes',
        'Destek kaydı, güncelleme ve devreye alma hizmeti.',
        'Support cases, updates and commissioning.',
        'https://amdt.com/service-and-support/',
      ),
      assetcentre: cell(
        'yes',
        'Aboneliklerde hafta içi mesai saatlerinde destek.',
        'Subscriptions include support in office hours on weekdays.',
        `${ROCKWELL_BOOKS}/sg/ftalk-sg004_-en-p.pdf`,
      ),
      copia: cell(
        'yes',
        'Mesai saatlerinde e-posta ve sohbet desteği.',
        'Support by e-mail and chat in office hours.',
        'https://copia.io/terms-of-service/',
      ),
      sda: cell(
        'yes',
        'Her abonelikte e-posta desteği, ücretli üst seviye var.',
        'E-mail support in every subscription; a premium level is sold.',
        `${SDA_SITE}/exhibit-a/`,
      ),
      otbase: cell(
        'yes',
        'Destek kayıt sistemi ve ücretli ek destek.',
        'A ticket system and a paid extra support plan.',
        `${OTBASE}/products/otbase-enterprise/`,
      ),
    },
  },
]
