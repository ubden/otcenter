import type { Host } from './socket'

/** Somebody who is still on the way. What is said until then is kept. */
export const heardLater =
  (host: Promise<Host>): Host =>
  (line) => {
    let there: ReturnType<Host> | undefined
    let hasLeft = false
    const waiting: (string | Uint8Array)[] = []
    host.then(
      (answer) => {
        if (hasLeft) return
        there = answer(line)
        for (const data of waiting.splice(0)) there.hear?.(data)
      },
      () => line.end(1011),
    )
    return {
      hear: (data) => (there ? there.hear?.(data) : void waiting.push(data)),
      left: () => {
        hasLeft = true
        there?.left?.()
      },
    }
  }
