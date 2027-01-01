// node scripts/media/shots.mjs <tr|en> [name…] : screenshots and moving pictures of the README, from the built demo (pnpm build:pages).
import { browser, film, gif, open, serve } from './film.mjs'
import { save, tool } from './lib.mjs'
import { en } from '../../src/i18n/en.ts'
import { tr } from '../../src/i18n/tr.ts'
import { said as named } from '../../src/demo/names.ts'

const [lang = 'tr', ...only] = process.argv.slice(2)
const t = lang === 'tr' ? tr : en
const said = (name) => named(name, lang)
const end = lang === 'tr' ? '' : '-en'
const why = lang === 'tr' ? 'Bant kontrolü' : 'Checking the belt'

const site = await serve()
const chrome = await browser()

/** Opens the demo at a page and waits until its pictures stand. */
async function at(path, look = {}) {
  const it = await open(chrome, { lang, ...look })
  await it.page.goto(`${site.at}demo/#/${path}`)
  await it.page.locator('main').first().waitFor()
  await it.wait(look.settle ?? 2600)
  const text = (s, exact = true) => it.page.getByText(s, { exact }).first()
  const button = (name, exact = true) => it.page.getByRole('button', { name, exact }).first()
  const link = (name) => it.page.getByRole('link', { name }).first()
  return { ...it, text, button, link }
}
const tab = (it, name) => it.page.getByRole('tab', { name: t[`tab_${name}`] }).or(it.button(t[`tab_${name}`])).first()
/** The address of a device, found by its name as a visitor would. */
async function device(name, part, look) {
  const it = await at('cihazlar', { ...look, settle: 1400 })
  await it.page.getByText(said(name), { exact: true }).first().click()
  await it.page.waitForURL(/cihaz\//)
  if (part) await tab(it, part).click()
  await it.wait(2200)
  return it
}

/** A connection of the device that fills the screen. */
const part = (it, id) => it.page.locator(`.look-canvas [data-conn="${id}"]`).first()
const search = async (it) => {
  await it.button(t.add_device).click()
  await it.wait(900)
  await it.page.getByRole('radio', { name: t.pick_network }).click()
  await it.wait(300)
  await it.button(t.seek_start).click()
}

const down = async (it, far) => {
  await it.page.mouse.move(760, 420)
  await it.page.mouse.wheel(0, far)
  await it.wait(1200)
}

const STILLS = {
  'genel-bakis': () => at(''),
  fabrika: () => at('fabrika'),
  kutuphane: async () => {
    const it = await at('kutuphane')
    await it.page.getByRole('searchbox').or(it.page.locator('input[type=text],input:not([type])')).last().fill('S7-1500')
    await it.wait(1200)
    await down(it, 560)
    return it
  },
  cihaz: () => device('Şişe yıkama PLC'),
  pinler: async () => {
    const it = await device('Dolum ölçüm kartı', 'pins')
    await down(it, 250)
    return it
  },
  gecmis: async () => {
    const it = await device('Streç PLC', 'history')
    await it.page.locator('a[href*="/surum/"]').first().click()
    await it.wait(2200)
    await it.page.getByText(/^Main/).first().click()
    await it.wait(1000)
    await it.button(t.change_next).click()
    await it.wait(1500)
    return it
  },
  inceleme: async () => {
    const it = await at('kutuphane?model=siemens.comfort.tp900&incele=bottom')
    await part(it, 'x2').click()
    await it.wait(1200)
    return it
  },
  arama: async () => {
    const it = await at('cihazlar')
    await search(it)
    await it.wait(5200)
    return it
  },
  panel: async () => {
    const it = await device('Dolum paneli', 'screen')
    await it.page.locator('a[href$="/ekran"]').first().click()
    await it.wait(4000)
    return it
  },
}

const LOOK = { width: 1200, height: 720, pointer: true }
/** The program without its menu, for films that stand beside a text. */
const PART = { left: 236, top: 46, width: 964, height: 640 }
const FILMS = {
  tur: async () => {
    const it = await at('', LOOK)
    const reel = await film(it.page, async () => {
      await it.wait(900)
      await it.click(it.link(t.nav_factory), 800)
      await it.wait(1900)
      const name = await it.text(said('Dolum PLC')).boundingBox()
      const plc = [name.x + name.width / 2, name.y - 24]
      await it.move(...plc, 900)
      await it.wait(300)
      await it.page.mouse.dblclick(...plc)
      await it.wait(2000)
      await it.click(tab(it, 'pins'), 700)
      await it.wait(2600)
    })
    return [it, reel]
  },
  kutuphane: async () => {
    const it = await at('fabrika', LOOK)
    const shelf = it.page.getByRole('button', { name: t.nav_library }).last()
    const reel = await film(it.page, async () => {
      await it.wait(500)
      await it.click(shelf, 700)
      await it.wait(700)
      await it.click(it.page.getByPlaceholder(t.lib_search).last(), 600)
      await it.page.keyboard.type('CPU 1214C', { delay: 90 })
      await it.wait(900)
      const model = await it.page.getByText('CPU 1214C', { exact: true }).last().boundingBox()
      await it.drag([model.x + model.width / 2, model.y - 40], [470, 205], 1200)
      await it.wait(900)
      await it.page.keyboard.type(lang === 'tr' ? 'Yeni hat PLC' : 'New line PLC', { delay: 55 })
      await it.wait(250)
      await it.click(it.page.getByLabel(t.host).first(), 500)
      await it.page.keyboard.type('192.168.0.20', { delay: 45 })
      await it.wait(300)
      await it.click(it.page.getByRole('dialog').getByRole('button', { name: t.create_device }), 700)
      await it.wait(2400)
    })
    return [it, reel]
  },
  inceleme: async () => {
    const it = await at('kutuphane?model=siemens.s7-300.cpu-315-2-pn-dp', LOOK)
    await it.button(t.insp_open).scrollIntoViewIfNeeded()
    const socket = (kind) => it.page.locator(`.look-canvas [data-part=${kind}]`).first()
    const reel = await film(it.page, async () => {
      await it.wait(700)
      await it.click(it.button(t.insp_open), 800)
      await it.wait(1700)
      await it.click(socket('ethernet'), 800)
      await it.wait(2300)
      await it.click(socket('terminals'), 800)
      await it.wait(2300)
      await it.click(it.page.getByRole('tab', { name: t.insp_tab_faults }), 700)
      await it.wait(2400)
    })
    return [it, reel, { crop: PART }]
  },
  gecmis: async () => {
    const it = await device('Streç PLC', 'history', LOOK)
    const reel = await film(it.page, async () => {
      await it.wait(900)
      await it.click(it.page.locator('a[href*="/surum/"]').first(), 800)
      await it.wait(2400)
      await it.click(it.page.getByText(/^Main/).first(), 800)
      await it.wait(1300)
      await it.click(it.button(t.change_next), 700)
      await it.wait(1500)
      await it.click(it.button(t.change_next), 100)
      await it.wait(2200)
    })
    return [it, reel, { crop: PART }]
  },
  ekran: async () => {
    const it = await device('Dolum paneli', 'screen', { ...LOOK, width: 1100, height: 700 })
    await it.page.locator('a[href$="/ekran"]').first().click()
    await it.wait(3000)
    const glass = await it.page.locator('canvas').first().boundingBox()
    const key = (x) => [glass.x + glass.width * x, glass.y + glass.height * 0.885]
    const reel = await film(it.page, async () => {
      await it.wait(1200)
      const tools = it.page.locator('button[aria-expanded=false]').filter({ hasText: /\d\d:\d\d/ })
      if (await tools.count()) await it.click(tools.first(), 700)
      await it.wait(300)
      await it.click(it.button(t.screen_take), 500)
      await it.wait(500)
      await it.page.keyboard.type(why, { delay: 55 })
      await it.wait(250)
      await it.click(it.page.getByRole('button', { name: t.screen_take, exact: true }).last(), 600)
      await it.wait(1100)
      await it.click(key(0.375), 800)
      await it.wait(1900)
      await it.click(key(0.145), 700)
      await it.wait(2200)
    })
    return [it, reel]
  },
  pinler: async () => {
    const it = await device('Dolum ölçüm kartı', 'pins', { ...LOOK, height: 1020, pointer: false })
    const reel = await film(it.page, () => it.wait(7000))
    return [it, reel, { crop: { left: 256, top: 262, width: 924, height: 660 } }]
  },
}

/** `gecmis` means the film and `ekran-gecmis` the picture, as the files are called. */
const wants = (name) => !only.length || only.includes(name)
for (const [name, make] of Object.entries(STILLS)) {
  if (!wants(`ekran-${name}`)) continue
  const it = await make()
  const sharp = await tool('sharp')
  const png = await it.page.screenshot()
  save(`ekran-${name}${end}.webp`, await sharp(png).webp({ quality: 88, effort: 5, smartSubsample: true }).toBuffer())
  await it.context.close()
}
for (const [name, make] of Object.entries(FILMS)) {
  if (!wants(name)) continue
  const [it, reel, look] = await make()
  await it.context.close()
  const seconds = reel.reduce((n, f) => n + f.ms, 0) / 1000
  console.log(`${name}: ${reel.length} frames, ${seconds.toFixed(1)} s`)
  save(`${name}${end}.gif`, await gif(reel, look))
}
await chrome.close()
site.close()
