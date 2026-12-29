/** The part of noVNC that OTCenter uses; the package has no types of its own. */
declare module '@novnc/novnc' {
  /** What noVNC needs from a connection; a WebSocket has all of it. */
  export interface Channel {
    binaryType: string
    readonly protocol: string
    readonly readyState: string | number
    onopen: ((e: never) => void) | null
    onmessage: ((e: never) => void) | null
    onerror: ((e: never) => void) | null
    onclose: ((e: never) => void) | null
    send(data: never): void
    close(): void
  }
  export default class RFB extends EventTarget {
    constructor(target: HTMLElement, channel: Channel, options?: { shared?: boolean })
    viewOnly: boolean
    scaleViewport: boolean
    showDotCursor: boolean
    /** 0 to 9; only panels that send JPEG take notice of it. */
    qualityLevel: number
    background: string
    focus(): void
    disconnect(): void
    sendKey(keysym: number, code: string): void
    sendCtrlAltDel(): void
    toBlob(done: (picture: Blob | null) => void, type?: string): void
  }
}
