import type { Rail } from './arrange'
import { DEVICES } from './devices'

const { s7315, m340, tp900, s7317, dvp32, m580, gateway } = DEVICES

/** The first devices of the demo plant, as many as find room here; see `PLANT` in demo.rs. */
export const DEMO: Rail[] = [
  {
    key: 'demo-1',
    name: 'Dolum hattı',
    devices: [
      { model: s7315, name: 'Dolum PLC' },
      { model: m340, name: 'Kapaklama PLC' },
      { model: tp900, name: 'Dolum paneli' },
    ],
  },
  {
    key: 'demo-2',
    name: 'Paketleme',
    devices: [
      { model: s7317, name: 'Paletleme PLC' },
      { model: dvp32, name: 'Etiketleme PLC' },
    ],
  },
  {
    key: 'demo-3',
    name: 'Enerji merkezi',
    devices: [
      { model: m580, name: 'Pano ölçüm PLC' },
      { model: gateway, name: 'Kompresör ağ geçidi' },
    ],
  },
]
