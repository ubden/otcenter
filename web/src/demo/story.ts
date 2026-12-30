import type { DemoAction } from '../api/types'
import type { Server } from './server'

/** What happens in the plant while nobody presses a button: where, what, and how it ends after a while. */
const STORIES: [host: string, begins: DemoAction, seconds?: number, ends?: DemoAction][] = [
  ['127.77.0.44', 'edit_program'],
  ['127.77.0.45', 'fault', 50, 'clear'],
  ['127.77.0.42', 'disconnect', 25, 'connect'],
  ['127.77.0.28', 'edit_recipe'],
  ['127.77.0.14', 'stop', 40, 'run'],
  ['127.77.0.32', 'disconnect', 30, 'connect'],
  ['127.77.0.43', 'edit_program'],
  ['127.77.0.23', 'fault', 45, 'clear'],
]
const FIRST = 40_000
const [SHORTEST, LONGEST] = [100_000, 200_000]
/** The whole library comes when the first page is drawn and quiet, and later again when it did not come. */
const [QUIET, AGAIN] = [2500, 15_000]

/** Lets time pass in the plant. */
export function live(server: Server) {
  setInterval(() => server.plant.tick(), 250)
  const fill = () => void server.fill().catch(() => setTimeout(fill, AGAIN))
  setTimeout(fill, QUIET)

  let next = 0
  const tell = () => {
    // Nothing happens behind the back of somebody who reads another page.
    if (!document.hidden && server.world.user) {
      const [host, begins, seconds, ends] = STORIES[next++ % STORIES.length]!
      if (!server.plant.touched.has(host)) {
        void server.plant.act(host, begins).catch(() => {})
        if (seconds && ends)
          setTimeout(() => {
            if (!server.plant.touched.has(host)) void server.plant.act(host, ends).catch(() => {})
          }, seconds * 1000)
      }
    }
    setTimeout(tell, SHORTEST + Math.random() * (LONGEST - SHORTEST))
  }
  setTimeout(tell, FIRST)
}
