/** The size in pixels of what a panel shows. */
export interface PictureSize {
  w: number
  h: number
}

/** Reports the size of a canvas now and whenever it changes. Returns the way to stop. */
export function watchSize(canvas: HTMLCanvasElement, tell: (size: PictureSize) => void) {
  const report = () => canvas.width && tell({ w: canvas.width, h: canvas.height })
  report()
  const watcher = new MutationObserver(report)
  watcher.observe(canvas, { attributeFilter: ['width', 'height'] })
  return () => watcher.disconnect()
}

/** A copy of what is on a canvas, because noVNC takes its own away with the connection. */
export function copyOf(canvas: HTMLCanvasElement | null | undefined): HTMLCanvasElement | undefined {
  if (!canvas?.width || !canvas.height) return
  const copy = document.createElement('canvas')
  copy.width = canvas.width
  copy.height = canvas.height
  copy.getContext('2d')?.drawImage(canvas, 0, 0)
  return copy
}
