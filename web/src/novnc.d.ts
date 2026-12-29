/** The part of noVNC that OTCenter uses; the package has no types of its own. */
declare module '@novnc/novnc' {
  export default class RFB extends EventTarget {
    constructor(target: HTMLElement, channel: WebSocket, options?: { shared?: boolean })
    viewOnly: boolean
    scaleViewport: boolean
    clipViewport: boolean
    dragViewport: boolean
    showDotCursor: boolean
    background: string
    focus(): void
    disconnect(): void
    sendCtrlAltDel(): void
    toBlob(done: (picture: Blob | null) => void, type?: string): void
  }
}
