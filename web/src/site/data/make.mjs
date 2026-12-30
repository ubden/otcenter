/**
 * Takes out of the device library what the landing page shows before the library is loaded.
 * Run it with `node src/site/data/make.mjs` in `web` after the library or a drawing changed;
 * `site.test.ts` tells when it is needed.
 */
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { drawParts, lampSignals, SHOWCASE } from '../../drawings/index.ts'
import { DARK } from '../../drawings/kit.ts'
import { STORY, WALL } from './chosen.ts'

const library = new URL('../../../../library/', import.meta.url)
const makers = new Map()
for (const name of readdirSync(library)
  .filter((x) => x.endsWith('.json'))
  .sort()) {
  const { vendor, families } = JSON.parse(readFileSync(new URL(name, library), 'utf8'))
  const known = makers.get(vendor.id)
  if (known) known.families.push(...families)
  else makers.set(vendor.id, { vendor, families })
}

const entries = new Map(
  [...makers.values()].flatMap(({ vendor, families }) =>
    families.flatMap((family) => family.models.map((model) => [model.id, { vendor, family, model }])),
  ),
)
const need = (id) => {
  const entry = entries.get(id)
  if (!entry) throw new Error(`${id} is not in the library`)
  const { vendor, family } = entry
  const model = { ports: [], screen: null, ...entry.model, drawing: { params: {}, ...entry.model.drawing } }
  return { maker: vendor.name, family: family.name, model }
}

const write = (name, data) => writeFileSync(new URL(name, import.meta.url), `${JSON.stringify(data)}\n`)

write(
  'wall.json',
  WALL.map((id) => {
    const { maker, model } = need(id)
    return {
      id,
      name: model.name,
      maker,
      w: model.size.width,
      h: model.size.height,
      signals: lampSignals(model),
      lit: drawParts(model, SHOWCASE),
      dark: drawParts(model, DARK),
    }
  }),
)
write('story.json', Object.fromEntries(STORY.map((id) => [id, need(id)])))
write(
  'makers.json',
  [...makers.values()]
    .map(({ vendor, families }) => ({
      id: vendor.id,
      name: vendor.name,
      // The outlines of all models, family by family: width, height, width, height …
      families: families.map((f) => f.models.flatMap((m) => [Math.round(m.size.width), Math.round(m.size.height)])),
    }))
    // The stand-ins for models that are not in the library come last.
    .sort(
      (a, b) =>
        Number(a.id === 'generic') - Number(b.id === 'generic') ||
        b.families.flat().length - a.families.flat().length ||
        a.name.localeCompare(b.name, 'en'),
    ),
)

const drivers = JSON.parse(readFileSync(new URL('drivers.json', import.meta.url), 'utf8'))
const evidence = { unverified: 0, documented: 0, simulated: 0, field_verified: 0 }
for (const { capabilities } of drivers) for (const c of capabilities) evidence[c.evidence]++
write('evidence.json', { drivers: drivers.length, evidence })
