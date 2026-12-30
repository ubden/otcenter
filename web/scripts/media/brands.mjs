// node scripts/media/brands.mjs : one card for each maker, its mark and some of its devices side by side in true proportion.
import { esc, fonts, models, save, stand, vendors } from './lib.mjs'
import { INK, rail, wall } from './scene.mjs'
import { MAKER_LOGOS } from '../../src/site/logos.ts'

/** Ids of the models on a card. What is higher than the rail part of a cabinet allows stands on its foot. */
const CARDS = {
  siemens: ['siemens.s7-1500.cpu-1516-3', 'siemens.s7-1200.cpu-1214c', 'siemens.s7-300.cpu-314', 'siemens.basic-panels-2.ktp700'],
  mitsubishi: ['mitsubishi.iq-r.r04cpu', 'mitsubishi.iq-f.fx5s-40m', 'mitsubishi.got-simple.gs2107-wtbd-n'],
  omron: ['omron.nx102.9000', 'omron.cp2e.e20dr-a', 'omron.nj.101-9000', 'omron.na.7w001'],
  rockwell: ['rockwell.compactlogix-5380.l306er', 'rockwell.micro800.micro810', 'rockwell.panelview-plus-7.t7c22d9p'],
  schneider: ['schneider.m241.tm241c24r', 'schneider.m221.tm221c16r', 'schneider.m340.bmxp342000'],
  abb: ['abb.ac500-eco.pm5012-t-eth', 'abb.ac500.pm5650', 'abb.cp600-pro.cp6607'],
  delta: ['delta.dvp-es3.dvp32es300r', 'delta.as300.as332t-a', 'delta.dop-107.dop-107bv'],
  weintek: ['weintek.cmt-x.cmt2078x', 'weintek.cmt-headless.cmt-svr', 'weintek.ip.mt8051ip'],
  ls: ['ls.xbc.xbc-dr14e', 'ls.xgk.cpue', 'ls.xgi.cpus', 'ls.exp.exp30-tta'],
  fatek: ['fatek.fbs.fbs-14ma', 'fatek.m-series.ma', 'fatek.b1.b1-14mr', 'fatek.p5.p5043s'],
  'raspberry-pi': ['raspberry-pi.pi-5.pi-5', 'raspberry-pi.zero.zero-w', 'raspberry-pi.pico.pico-w', 'raspberry-pi.compute-module.cm5'],
  espressif: ['espressif.esp32.devkitc-v4', 'espressif.esp32-s3.devkitc-1', 'espressif.esp32-c3.devkitm-1', 'espressif.esp32-c6.devkitc-1', 'espressif.esp32-p4.function-ev-board'],
  shelly: ['shelly.pro.1pm', 'shelly.pro-em.3em', 'shelly.plus.plug-s', 'shelly.gen3.1pm', 'shelly.wall-display.x2i'],
  sonoff: undefined,
}
const W = 640
const H = 268
const GAP = 14

for (const [id, wanted] of Object.entries(CARDS)) {
  const vendor = vendors.get(id)
  // Without a choice: the first model of each family until the card is full.
  const list = (wanted ?? vendor.families.map((f) => f.models[0].id)).filter((m) => models.has(m) || console.log('no model', m))
  const width = (n) => list.slice(0, n).reduce((sum, m) => sum + models.get(m).size.width, 0)
  const high = Math.max(...list.map((m) => models.get(m).size.height))
  let n = wanted ? list.length : 6
  n = Math.min(n, list.length)
  const scale = Math.min((W - 64 - GAP * (n - 1)) / width(n), 158 / high, 2.3)
  let x = (W - width(n) * scale - GAP * (n - 1)) / 2
  const middle = 168
  const placed = list.slice(0, n).map((m) => {
    const { size } = models.get(m)
    const p = stand(m, x, middle + (size.height * scale) / 2, scale)
    x = p.right + GAP
    return p.art
  })
  const name = vendor.name.replace(/ \(.*/, '')
  const mark = MAKER_LOGOS[id]
  const head = mark
    ? `<rect x="24" y="20" width="44" height="44" rx="10" fill="#fff"/><svg x="31" y="27" width="30" height="30" viewBox="0 0 24 24"><path fill="${mark.colour}" d="${mark.path}"/></svg><text x="82" y="50" class="d" font-size="24" fill="${INK}">${esc(name)}</text>`
    : `<text x="26" y="50" class="d" font-size="24" fill="${INK}">${esc(name)}</text>`
  const faces = await fonts(name, [['D', 112, 640]])
  save(`marka-${id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" role="img" aria-label="${esc(name)}"><title>${esc(name)}</title><style>${faces}.d{font-family:D,"Segoe UI",sans-serif}</style><clipPath id="r"><rect width="${W}" height="${H}" rx="18"/></clipPath><g clip-path="url(#r)">${wall(W, H)}${rail(-4, middle - 8, W + 8, 16)}${placed.join('')}${head}</g></svg>`)
}
