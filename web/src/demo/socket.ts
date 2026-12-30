/** The other end of a WebSocket, in the page. */
export interface Line {
  /** Text or bytes for the page. */
  tell: (data: string | Uint8Array) => void
  /** Hangs up, with a close code of the server. */
  end: (code: number) => void
}
/** Who answers at an address. */
export type Host = (line: Line) => {
  hear?: (data: string | Uint8Array) => void
  /** The page has hung up. */
  left?: () => void
}

const [CONNECTING, OPEN, CLOSING, CLOSED] = [0, 1, 2, 3]

/**
 * What the interface gets when it opens a WebSocket to its server. noVNC looks for the properties of a real
 * one, so they are fields and not only in the type.
 */
export class PageSocket extends EventTarget {
  binaryType: BinaryType = 'blob'
  readonly protocol = ''
  readonly extensions = ''
  readonly bufferedAmount = 0
  readyState = CONNECTING
  onopen: ((e: Event) => void) | null = null
  onmessage: ((e: MessageEvent) => void) | null = null
  onerror: ((e: Event) => void) | null = null
  onclose: ((e: CloseEvent) => void) | null = null
  private host: ReturnType<Host> | undefined

  constructor(
    readonly url: string,
    host: Host,
  ) {
    super()
    setTimeout(() => {
      if (this.readyState !== CONNECTING) return
      this.readyState = OPEN
      this.fire(new Event('open'))
      this.host = host({
        tell: (data) => this.later(() => this.give(data)),
        end: (code) => this.later(() => this.hangUp(code)),
      })
    })
  }

  send(data: string | ArrayBuffer | ArrayBufferView) {
    if (this.readyState !== OPEN) return
    if (typeof data === 'string') return this.later(() => this.host?.hear?.(data))
    const bytes = ArrayBuffer.isView(data)
      ? new Uint8Array(data.buffer, data.byteOffset, data.byteLength)
      : new Uint8Array(data)
    // The sender uses its buffer again.
    const copy = bytes.slice()
    this.later(() => this.host?.hear?.(copy))
  }

  close(code = 1000) {
    if (this.readyState >= CLOSING) return
    this.readyState = CLOSING
    this.host?.left?.()
    setTimeout(() => this.shut(code))
  }

  private hangUp(code: number) {
    if (this.readyState >= CLOSING) return
    this.readyState = CLOSING
    setTimeout(() => this.shut(code))
  }

  private shut(code: number) {
    this.readyState = CLOSED
    this.fire(new CloseEvent('close', { code, wasClean: true }))
  }

  /** Messages keep their order and come after what is running now, as from a network. */
  private later(run: () => void) {
    setTimeout(run)
  }

  private give(data: string | Uint8Array) {
    if (this.readyState !== OPEN) return
    const isText = typeof data === 'string'
    const content = isText ? data : this.binaryType === 'blob' ? new Blob([data as BlobPart]) : data.slice().buffer
    this.fire(new MessageEvent('message', { data: content }))
  }

  private fire(e: Event) {
    // Those who listen come first: the page reads the old picture before noVNC removes it.
    const own = this[`on${e.type}` as 'onopen']
    this.dispatchEvent(e)
    own?.call(this, e)
  }
}
