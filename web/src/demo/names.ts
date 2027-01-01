import type { Lang } from '../prefs'

/** What the virtual plant calls its places, devices and people. Everything else has both languages. */
const ENGLISH: Record<string, string> = {
  // Areas
  'Demo fabrika': 'Demo factory',
  'Dolum hattı': 'Filling line',
  Paketleme: 'Packaging',
  'Enerji merkezi': 'Energy centre',
  'Kartlar ve bilgisayarlar': 'Boards and computers',
  // Devices
  'Dolum PLC': 'Filling PLC',
  'Kapaklama PLC': 'Capping PLC',
  'Dolum paneli': 'Filling panel',
  'Şişe yıkama PLC': 'Bottle washer PLC',
  'Paletleme PLC': 'Palletizer PLC',
  'Etiketleme PLC': 'Labelling PLC',
  'Koli PLC': 'Box packer PLC',
  'Streç PLC': 'Stretch wrapper PLC',
  'Film sarma PLC': 'Film winder PLC',
  'Paketleme paneli': 'Packaging panel',
  'Tartım PLC': 'Weighing PLC',
  'Şurup paneli': 'Syrup panel',
  'Pano ölçüm PLC': 'Cabinet metering PLC',
  'Kompresör ağ geçidi': 'Compressor gateway',
  'Kompresör PLC': 'Compressor PLC',
  'Su arıtma PLC': 'Water treatment PLC',
  'Pano fanı': 'Cabinet fan',
  'Pano kapısı': 'Cabinet door',
  'Soğuk depo': 'Cold store',
  'Su sensörü': 'Water sensor',
  'Yazıcı prizi': 'Printer socket',
  'Zigbee ağı': 'Zigbee network',
  'Dolum ölçüm kartı': 'Filling sensor board',
  'Pompa röle kartı': 'Pump relay board',
  'Pres sayaç bilgisayarı': 'Press counter computer',
  'Dolum akışları': 'Filling flows',
  // People and places of copies
  'Demo Yönetici': 'Demo Admin',
  'Bakım Mühendisi': 'Maintenance Engineer',
  'Vardiya Operatörü': 'Shift Operator',
  'Yedek sunucu': 'Backup server',
  // What a device calls itself
  Kapaklama: 'Capping',
  'Şişirme PLC': 'Blow moulding PLC',
  'Depo PLC': 'Warehouse PLC',
  'Deneme kartı (Dolum paneli)': 'Test card (Filling panel)',
  'Alarm 7: Koli itici: servo sürücüsü yanıt vermiyor': 'Alarm 7: Box pusher: servo drive does not answer',
  // The engineering computer and what may be started there
  'Streç hattı okuma': 'Read the wrapper line',
  'Streç hattı yükleme': 'Load the wrapper line',
  'Projeyi L5X yap': 'Export the project as L5X',
  // Notes
  'Uyarı sınırı 0,1 bar yükseltildi': 'Warning limit raised by 0.1 bar',
  'Devreye alma sonrası': 'After commissioning',
  'Dolum süresi ayarlandı': 'Filling time adjusted',
  'Film bitince tabla durur': 'Table stops when the film runs out',
  'Hız ayarı': 'Speed adjustment',
  'Basınç daha sık ölçülüyor': 'Pressure is measured more often',
  'Karttaki program': 'The program on the board',
  // Inputs and outputs
  'Şişe sensörü': 'Bottle sensor',
  'Çıkış sensörü': 'Exit sensor',
  Kapak: 'Cap',
  Basınç: 'Pressure',
  Seviye: 'Level',
  Bant: 'Conveyor',
  Vana: 'Valve',
  'Damla tutucu': 'Drip tray',
  'Yeşil lamba': 'Green lamp',
  'Pano içi': 'Inside the cabinet',
}

const TURKISH = Object.fromEntries(Object.entries(ENGLISH).map(([tr, en]) => [en, tr]))

function each(value: unknown, words: Record<string, string>): unknown {
  if (typeof value === 'string') return Object.hasOwn(words, value) ? words[value] : value
  if (Array.isArray(value)) return value.map((v) => each(v, words))
  if (value && typeof value === 'object')
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, each(v, words)]))
  return value
}

/** Everything is kept in Turkish. A name that the visitor has changed stays as it was typed. */
export const said = <T>(value: T, lang: Lang) => (lang === 'en' ? (each(value, ENGLISH) as T) : value)
/** The way back, so that a form that was only opened and saved renames nothing. */
export const heard = <T>(value: T, lang: Lang) => (lang === 'en' ? (each(value, TURKISH) as T) : value)
