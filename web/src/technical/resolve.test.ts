import { describe, expect, it } from 'vitest'
import type { Model } from '../api/types'
import { filesOf } from './load'
import { isRow, merged, roleOf, technicalOf, term } from './resolve'
import type { ConnectionEntry, StandardFile, TechnicalFile, Term } from './types'

const words = (en: string) => ({ tr: en, en })
const means = (what: string, role: Term['role'] = 'data'): Term => ({ role, what: words(what) })

const model = (over: Partial<Model> = {}): Model =>
  ({ id: 'maker.family.one', name: 'One', ports: [], pins: [], size: { width: 40, height: 125 }, ...over }) as Model

const standard: StandardFile = {
  sources: { norm: { title: 'The norm', url: 'https://example.org/norm' } },
  kinds: {
    ethernet: { purpose: words('network'), tips: [words('shielded cable')], sources: [{ of: 'norm', where: '1' }] },
  },
  pinouts: {
    'ethernet/rj45': {
      rows: [['1', '2']],
      terms: { '1': means('transmit'), '2': means('receive') },
      sources: [{ of: 'norm', where: '2' }],
    },
    'rs232/db9_male': { rows: [['2']], terms: { '2': means('RxD') }, sources: [{ of: 'norm', where: '3' }] },
  },
}
const file = (sets: TechnicalFile['sets']): TechnicalFile => ({
  vendor: 'maker',
  sources: { manual: { title: 'Manual', url: 'https://example.org/manual' } },
  sets,
})
const sources = [{ of: 'manual', where: 'p. 7' }]

describe('what a contact means', () => {
  const terms = { 'I*': means('input'), 'I1*': means('fast input'), 'I1.0': means('counter') }
  it('goes by the name itself, then by the longest pattern', () => {
    expect(term('I1.0', terms)?.what.en).toBe('counter')
    expect(term('I1.1', terms)?.what.en).toBe('fast input')
    expect(term('I0.1', terms)?.what.en).toBe('input')
    expect(term('Q0.1', terms)).toBeUndefined()
  })
  it('does not take what every object has for a name', () => {
    expect(term('constructor', terms)).toBeUndefined()
  })
})

describe('a model whose documents were read', () => {
  const read = file([
    {
      models: ['maker.family.*'],
      sources,
      terms: { M: means('0 V', 'zero') },
      values: { supply: words('24 V DC'), power: words('5 W') },
      faults: [{ sign: 'SF', lamp: 'SF', meaning: words('fault') }],
      connections: [
        { id: 'net', label: 'X1', is: 'ethernet', socket: 'rj45', face: 'bottom', purpose: words('PROFINET') },
        {
          id: 'pwr',
          label: 'X80',
          is: 'power',
          socket: 'terminals',
          face: 'bottom',
          purpose: words('supply'),
          rows: [['L+', 'M']],
        },
      ],
    },
    { models: ['maker.family.one'], sources, values: { power: words('7 W') } },
  ])
  const known = technicalOf(model(), [read], standard)

  it('says of every contact who says so', () => {
    const [net, pwr] = known.connections
    expect(net!.rows.flat().map((c) => c.known?.by)).toEqual(['standard', 'standard'])
    expect(net!.standard[0]).toMatchObject({ title: 'The norm', where: '1; 2' })
    const [plus, minus] = pwr!.rows[0]!
    expect(minus!.known).toMatchObject({ by: 'maker', role: 'zero' })
    // Nothing is made up for a contact that no source explains.
    expect(plus).toEqual({ name: 'L+' })
    expect(roleOf(plus!)).toBeUndefined()
    expect(pwr!.standard).toEqual([])
  })
  it('lets what is said about one model go before its family', () => {
    expect(known.values).toEqual({ supply: words('24 V DC'), power: words('7 W') })
  })
  it('names the document behind every fault', () => {
    expect(known.faults[0]!.sources).toEqual([{ title: 'Manual', url: 'https://example.org/manual', where: 'p. 7' }])
  })
})

it('knows a module whose contacts all stand in the library', () => {
  const pins = [{ id: 'P1', pins: [{ name: 'GND', kind: 'ground' }] }] as unknown as Model['pins']
  const ports = [{ kind: 'expansion' as const, count: 1, label: 'GPIO' }]
  const read = file([{ models: ['maker.family.one'], sources: [], values: { supply: words('5 V') } }])
  const known = technicalOf(model({ pins, ports }), [read], standard)
  expect(known.documented).toBe(true)
  expect(known.connections.map((c) => c.label)).toEqual(['P1'])
  expect(technicalOf(model({ pins, ports }), [], standard).documented).toBe(false)
})

describe('a model whose documents were not read', () => {
  const ports = [
    { kind: 'ethernet' as const, count: 2, label: 'X1' },
    { kind: 'rs232' as const, count: 1, label: 'COM' },
  ]
  const known = technicalOf(model({ ports }), [], standard, { ethernet: 1 })

  it('shows the ports of the library and admits that no more is known', () => {
    expect(known.documented).toBe(false)
    expect(known.connections.map((c) => c.label)).toEqual(['X1 (1)', 'X1 (2)', 'COM'])
    // The front has one of the two; where the other one is nobody wrote down.
    expect(known.connections.map((c) => c.face)).toEqual(['front', undefined, undefined])
    expect(known.connections[1]!.at).toBeUndefined()
  })
  it('does not say how a serial port is wired, because makers do that as they like', () => {
    expect(known.connections[0]!.rows.flat()).toHaveLength(2)
    expect(known.connections[2]!.rows).toEqual([])
  })
})

it('gives general advice only where it fits', () => {
  const fits: StandardFile = {
    ...standard,
    kinds: {
      switch: {
        purpose: words('switch'),
        tips: [{ ...words('stops the machine'), for: '\\bSTOP\\b' }, words('every one')],
      },
      io: { purpose: words('contacts'), tips: [{ ...words('not for 24 V'), boards: true }, words('fuse')] },
    },
  }
  const one = (id: string, is: 'switch' | 'io', purpose: string) =>
    ({ id, label: id, is, socket: 'switch', face: 'front', purpose: words(purpose) }) as const
  const read = file([
    {
      models: ['maker.*'],
      sources,
      connections: [
        one('MODE', 'switch', 'RUN and STOP'),
        one('RESET', 'switch', 'starts again'),
        one('X1', 'io', 'inputs'),
      ],
    },
  ])
  const advice = (m: Model) =>
    technicalOf(m, [read], fits)
      .connections.filter((c) => !isRow(c))
      .map((c) => c.usualTips.map((t) => t.en).join(', '))
  expect(advice(model())).toEqual(['stops the machine, every one', 'every one', 'fuse'])
  expect(advice(model({ pins: [{ id: 'J1', pins: [] }] }))[2]).toBe('not for 24 V, fuse')
})

it('names every document once, with all its pages', () => {
  const manual = { title: 'Manual', url: 'https://example.org/manual' }
  const list = [
    { ...manual, where: 'p. 7; p. 9' },
    { title: 'Data sheet', url: 'https://example.org/sheet', where: '' },
    { ...manual, where: 'p. 9' },
    { ...manual, where: 'p. 2' },
  ]
  expect(merged(list).map((s) => s.where)).toEqual(['p. 7; p. 9; p. 2', ''])
})

it('names a general document only where something of it is read', () => {
  const kinds: StandardFile['kinds'] = {
    switch: {
      purpose: words('switch'),
      tips: [{ ...words('stops the machine'), for: '\\bSTOP\\b' }],
      sources: [{ of: 'norm', where: '4' }],
    },
  }
  const one = (id: string, purpose: string) =>
    ({ id, label: '', is: 'switch', socket: 'switch', face: 'front', purpose: words(purpose) }) as const
  const read = file([
    { models: ['maker.*'], sources, connections: [one('mode', 'RUN and STOP'), one('reset', 'again')] },
  ])
  const known = technicalOf(model(), [read], { ...standard, kinds }).connections
  expect(known.map((c) => c.standard.length)).toEqual([1, 0])
})

it('gives a board its pins, with what the chip can stand', () => {
  const pin = (name: string, kind: 'signal' | 'ground') =>
    ({ number: 1, name, kind, address: null, functions: [], caution: null, x: null, y: null }) as never
  const board = model({ pins: [{ id: 'J1', pins: [pin('IO4', 'signal'), pin('GND', 'ground')] }] })
  const known = technicalOf(
    board,
    [file([{ models: ['maker.*'], sources, terms: { 'IO*': means('3.3 V only', 'signal') } }])],
    standard,
  )
  const [io, ground] = known.connections[0]!.rows[0]!
  expect(io!.known?.what.en).toBe('3.3 V only')
  expect(roleOf(ground!)).toBe('zero')
})

it('shows a row of the library once, where a connection says that it is that row', () => {
  const pin = (name: string, address: string | null = null) =>
    ({ number: 1, name, kind: 'signal', address, functions: [], caution: null, x: null, y: null }) as never
  const rows = { left: [pin('G1', 'GPIO1'), pin('GND')], right: [pin('G2', 'GPIO2'), pin('GND')], other: [pin('G3')] }
  const board = model({ pins: Object.entries(rows).map(([id, pins]) => ({ id, pins })) })
  const terms = { 'GPIO*': means('3.3 V only', 'signal') }
  const one = (id: string, row: string | string[], ...names: string[]): ConnectionEntry => ({
    id,
    row,
    label: '',
    is: 'io',
    socket: 'header',
    face: 'front',
    purpose: words('pins'),
    rows: [names],
  })
  const ids = (...connections: ConnectionEntry[]) =>
    technicalOf(board, [file([{ models: ['maker.*'], sources, terms, connections }])], standard).connections

  const header = ids(one('header', ['left', 'right'], 'G1', 'GND', 'G2', 'GND'))
  expect(header.map((c) => c.id)).toEqual(['header', 'row-other'])
  // The name on the board says nothing here, the contact of the chip behind it does.
  expect(header[0]!.rows.flat().map((c) => c.known?.what.en)).toEqual([
    '3.3 V only',
    undefined,
    '3.3 V only',
    undefined,
  ])
  expect(header[0]!.rows.flat().map((c) => c.pin?.name)).toEqual(['G1', 'GND', 'G2', 'GND'])

  const shared = ids(one('signal', 'left', 'G1'), one('ground', 'left', 'GND'))
  expect(shared.map((c) => c.id)).toEqual(['signal', 'ground', 'row-right', 'row-other'])
})

it('tells contacts of the same name apart by what stands beside them', () => {
  const names = ['CH', 'CL', 'GS', 'RA', 'RB', 'GS', 'RT', 'RX', 'GD', 'GD', 'I1', 'GI', 'O1', 'O2', 'GD']
  const pins = names.map((name, i) => ({ number: i + 1, name, kind: 'signal', address: null, functions: [] }) as never)
  const board = model({ pins: [{ id: 'terminal', pins }] })
  const numbers = (...contacts: string[]) => {
    const connections = [
      {
        id: 'x',
        row: 'terminal',
        label: '',
        is: 'io',
        socket: 'terminals',
        face: 'bottom',
        purpose: words('pins'),
        rows: [contacts],
      } as ConnectionEntry,
    ]
    const found = technicalOf(board, [file([{ models: ['maker.*'], sources, connections }])], standard)
    return found.connections[0]!.rows.flat().map((c) => c.pin?.number)
  }
  // Seen from below the terminal runs the other way.
  expect(numbers('GD', 'O2', 'O1')).toEqual([15, 14, 13])
  expect(numbers('GD', 'GD', 'RX', 'RT')).toEqual([10, 9, 8, 7])
  expect(numbers('GS', 'RB', 'RA')).toEqual([6, 5, 4])
  expect(numbers('GS', 'CL', 'CH')).toEqual([3, 2, 1])
  expect(numbers(...names)).toEqual(names.map((_, i) => i + 1))
})

it('finds every file of a maker and none of another one', () => {
  const paths = ['a/siemens-classic.json', 'a/siemens-hmi.json', 'a/siemens.json', 'a/siemensx.json', 'a/standard.json']
  expect(filesOf('siemens', paths)).toEqual(paths.slice(0, 3))
})

describe('a socket that only looks like a standard one', () => {
  const same = { ...standard.pinouts['ethernet/rj45']! }
  const known: StandardFile = {
    ...standard,
    pinouts: { ...standard.pinouts, 'hdmi/hdmi': same, 'usb_a/usb_a': same },
  }
  const contactsOf = (kind: string, label: string) =>
    technicalOf(model({ ports: [{ kind, label, count: 1 }] as Model['ports'] }), [], known).connections[0]!.rows.flat()
      .length
  it('gets no contacts from the standard', () => {
    expect(contactsOf('hdmi', 'HDMI')).toBe(2)
    expect(contactsOf('hdmi', 'X1, micro HDMI')).toBe(0)
    expect(contactsOf('usb_a', 'USB 2.0')).toBe(2)
    expect(contactsOf('usb_a', 'USB 3.2')).toBe(0)
  })
  it('also where a document names it without its contacts', () => {
    const serial = (label: string) =>
      technicalOf(
        model(),
        [
          file([
            {
              models: ['maker.family.*'],
              sources,
              connections: [
                { id: 'com', label, is: 'rs232', socket: 'db9_male', face: 'bottom', purpose: words('serial') },
              ],
            },
          ]),
        ],
        standard,
      ).connections[0]!.rows.flat().length
    expect(serial('COM1')).toBe(1)
    expect(serial('COM1 (RS-232/422/485)')).toBe(0)
  })
})
