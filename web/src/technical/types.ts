/**
 * What the files in `technical` hold: every socket and terminal of a device, where it
 * is, what it is for and what each of its contacts carries; what the device takes and gives; and
 * what its lamps and codes say when something is wrong. The rules stand in the README there.
 */
import type { Text } from '../api/types/Text.ts'

/** Seen by somebody who stands before this side of the device. */
export type Face = 'front' | 'top' | 'bottom' | 'left' | 'right' | 'back'
export const FACES: Face[] = ['front', 'top', 'bottom', 'left', 'right', 'back']

/** The kinds of `ports` in the library, and what is no port there. */
export const KINDS = [
  'ethernet',
  'fiber',
  'rs232',
  'rs485',
  'rs422',
  'usb_a',
  'usb_b',
  'usb_mini',
  'usb_micro',
  'usb_c',
  'sd',
  'micro_sd',
  'cf',
  'can',
  'profibus',
  'mpi',
  'expansion',
  'audio',
  'hdmi',
  'power',
  'io',
  'analog',
  'relay',
  'ground',
  'video',
  'antenna',
  'battery',
  'switch',
  'other',
] as const
export type ConnectionKind = (typeof KINDS)[number]

/** How a socket looks; this decides how it is drawn. */
export const SOCKETS = [
  'rj45',
  'rj11',
  'rj9',
  'm12',
  'db9_female',
  'db9_male',
  'db15_female',
  'db25_female',
  'db25_male',
  'mini_din',
  'usb_a',
  'usb_b',
  'usb_mini',
  'usb_micro',
  'usb_c',
  'hdmi',
  'dvi',
  'vga',
  'displayport',
  'audio',
  'dc_jack',
  'sd',
  'micro_sd',
  'cf',
  'fiber',
  'terminals',
  'header',
  'board',
  'stud',
  'battery',
  'switch',
  'button',
  'dial',
  'antenna',
  'outlet',
  'mains_plug',
] as const
export type Socket = (typeof SOCKETS)[number]

export const ROLES = [
  /** A supply that can go either way, such as the 5 V pin of a board. */
  'supply',
  'supply_in',
  'supply_out',
  'zero',
  'earth',
  'common',
  'input',
  'output',
  'analog_in',
  'analog_out',
  'data',
  'control',
  /** Input or output, as the program of the device sets it up. */
  'signal',
  'shield',
  'unused',
] as const
export type Role = (typeof ROLES)[number]

export interface Term {
  /** What the documents call it, where only a number is printed on the device. */
  signal?: string
  role: Role
  level?: Text
  what: Text
  tip?: Text
}

export interface SourceRef {
  /** A key of `sources` of the file. */
  of: string
  /** Page, table or figure. */
  where: string
}
export interface Source {
  title: string
  url: string
}

/**
 * The place on the drawing: the nth part of a kind that the front has already, a point in
 * millimetres from the upper left corner of the face, or an edge along which it lies.
 */
export type At =
  { part: string; index: number } | { x: number; y: number } | { edge: 'top' | 'bottom' | 'left' | 'right' }

export const TURNS = [true, 'left', 'over'] as const
export type Turn = (typeof TURNS)[number]

export interface ConnectionEntry {
  /** Unique within a model. */
  id: string
  /** As printed on the device; empty where nothing is printed. */
  label: string
  is: ConnectionKind
  socket: Socket
  face: Face
  /** Without it the drawing puts everything of this face in a row. */
  at?: At
  /** Only where a document shows or measures the place. */
  placed?: true
  /**
   * How it stands: a quarter turn clockwise (`true`), a quarter turn the other way (`'left'`) or upside down
   * (`'over'`). A lying Ethernet socket has its latch below, a lying D-sub its long row above.
   */
  turned?: Turn
  /**
   * The row of contacts of the library that this is, so that the page shows it once and on the right side.
   * A list for a socket of several rows; several entries may share a row when each has a part of it.
   */
  row?: string | string[]
  /** Distance of two terminals in millimetres. */
  pitch?: number
  /** Under a door or a cover that has to be opened first. */
  covered?: true
  /** Sold separately, such as a second serial port on a board. */
  optional?: true
  /** Where one model of the library is sold in several types: the type that has this one, as its label says. */
  type?: string
  purpose: Text
  level?: Text
  /** Contacts as printed, row by row. Left out where the standard of the socket says it all. */
  rows?: string[][]
  terms?: Record<string, Term>
  tips?: Text[]
  /** The cable for it: its type or order code, and which contact goes where on the other end. */
  cable?: Text
  /** Ethernet: whether the ports of the device pass on what is meant for others. Left out where no document says it. */
  switched?: boolean
  sources?: SourceRef[]
}

export const VALUES = [
  'supply',
  'current',
  'inrush',
  'power',
  'fuse',
  'sensor_supply',
  'input',
  'output',
  'analog_input',
  'analog_output',
  'bus_supply',
  'battery',
  'isolation',
  'temperature',
  'protection',
] as const
export type ValueKind = (typeof VALUES)[number]

export interface Fault {
  /** A lamp with what it does, or the code as the device shows it; in both languages where it has words. */
  sign: string | Text
  /** The lamp on the front, by its name in the drawing. */
  lamp?: string
  meaning: Text
  /** What to look at, in the order in which one does it. */
  remedy?: Text
  sources?: SourceRef[]
}

export interface TechnicalSet {
  /** Model ids; `*` stands for any ending. */
  models: string[]
  /** Meaning of contacts by their printed name; `*` stands for any ending, the longest match counts. */
  terms?: Record<string, Term>
  connections?: ConnectionEntry[]
  /** For the whole device. */
  tips?: Text[]
  /** What the device does in a plant and how it works, in a few sentences. */
  about?: Text
  /** What it takes and gives: volts, amperes, watts. */
  values?: Partial<Record<ValueKind, Text>>
  faults?: Fault[]
  sources: SourceRef[]
}

/** A file `technical/<vendor>.json`. */
export interface TechnicalFile {
  vendor: string
  sources: Record<string, Source>
  sets: TechnicalSet[]
}

export interface UsualTip extends Text {
  /** Only where the label or the English purpose of the connection matches this expression. */
  for?: string
  /** Only for boards whose pins the library names, or only for all others. */
  boards?: boolean
}

/** `technical/standard.json`: what holds for every device with such a socket. */
export interface StandardFile {
  sources: Record<string, Source>
  kinds: Partial<Record<ConnectionKind, { purpose: Text; level?: Text; tips?: UsualTip[]; sources?: SourceRef[] }>>
  /** By kind and socket, such as `ethernet/rj45`. */
  pinouts: Record<string, { rows: string[][]; terms: Record<string, Term>; sources: SourceRef[] }>
}
