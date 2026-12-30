import { useEffect } from 'react'
import { create } from 'zustand'

/**
 * The filling machine behind the devices of the page. The panel shows it, the inputs and
 * outputs of the PLC belong to it, so whoever stops it on the panel sees the lamps go out.
 */
interface Machine {
  running: boolean
  /** Bottles a minute. */
  speed: number
  count: number
  /** Levels from 0 to 1. */
  tank: number
  filler: number
  /** The valve that fills the tank again. */
  refill: boolean
  /** The part of the way of one bottle, from 0 to 1. */
  way: number
  cover: boolean
  tick: (seconds: number) => void
  run: (on: boolean) => void
  faster: (by: number) => void
  clear: () => void
  setCover: (closed: boolean) => void
}

export const SPEEDS = { least: 20, most: 60, step: 5 }
const clamp = (v: number, a: number, b: number) => Math.max(a, Math.min(b, v))

export const useMachine = create<Machine>()((set) => ({
  running: true,
  speed: 40,
  count: 1284,
  tank: 0.72,
  filler: 0.5,
  refill: false,
  way: 0,
  cover: true,
  tick: (seconds) =>
    set((m) => {
      const on = m.running && m.cover
      const refill = m.tank < 0.24 ? true : m.tank > 0.86 ? false : m.refill
      const flow = on ? (m.speed / 60) * 0.055 : 0
      const way = on ? m.way + (m.speed / 60) * seconds : m.way
      return {
        refill,
        tank: clamp(m.tank - flow * seconds + (refill ? 0.11 * seconds : 0), 0.05, 0.95),
        filler: 0.5 + 0.12 * Math.sin((m.count + way) * 0.55),
        way: way % 1,
        count: m.count + Math.floor(way),
      }
    }),
  run: (running) => set({ running }),
  faster: (by) => set((m) => ({ speed: clamp(m.speed + by, SPEEDS.least, SPEEDS.most) })),
  clear: () => set({ count: 0 }),
  setCover: (cover) => set({ cover }),
}))

/** What the PLC sees and does: the numbers are those of the lamps on its front. */
export const readIo = (m: Machine) => {
  const on = m.running && m.cover
  const filling = on && m.way > 0.25 && m.way < 0.8
  return {
    in: { bottle: m.running ? m.way > 0.12 && m.way < 0.86 : m.way > 0.12, cover: m.cover, tankLow: m.tank < 0.3 },
    out: { belt: on && !filling, valve: filling, pump: m.refill, green: on, red: !on },
  }
}

const TICK = 250
let watchers = 0
let timer = 0

/** Runs the machine while something that shows it is in sight. */
export function useMachineClock(seen: boolean) {
  useEffect(() => {
    if (!seen) return
    if (!watchers++)
      timer = window.setInterval(() => {
        if (!document.hidden) useMachine.getState().tick(TICK / 1000)
      }, TICK)
    return () => {
      if (!--watchers) clearInterval(timer)
    }
  }, [seen])
}
