/** Works at the panel of the virtual plant for a while, as a person does in the browser. */
export function useScreen(port, cookie, device, reason) {
  const socket = new WebSocket(`ws://127.0.0.1:${port}/api/v1/devices/${device}/screen/live`, {
    headers: { cookie, origin: `http://127.0.0.1:${port}` },
  })
  socket.binaryType = 'arraybuffer'
  const click = (x, y) => {
    for (const buttons of [0, 1, 0]) {
      const m = new DataView(new ArrayBuffer(6))
      m.setUint8(0, 5)
      m.setUint8(1, buttons)
      m.setUint16(2, x)
      m.setUint16(4, y)
      socket.send(m.buffer)
    }
  }
  const everything = () => {
    const m = new DataView(new ArrayBuffer(10))
    m.setUint8(0, 3)
    m.setUint16(6, 800)
    m.setUint16(8, 480)
    socket.send(m.buffer)
  }
  // The greeting of the browser: the version, no password, the panel stays open for others.
  const answers = [new TextEncoder().encode('RFB 003.008\n'), new Uint8Array([1]), new Uint8Array([1])]
  return new Promise((done, failed) => {
    socket.onopen = () => socket.send(JSON.stringify({ control: true, reason }))
    // The server may also end the line without a word when the session is over.
    let opened = false
    socket.onerror = ({ message }) => opened || failed(new Error(`the screen did not open: ${message}`))
    socket.onclose = () => done()
    socket.onmessage = ({ data }) => {
      if (typeof data === 'string') {
        const m = JSON.parse(data)
        opened ||= m.type === 'open'
        if (m.type === 'failed' || m.type === 'denied') failed(new Error(data))
        return
      }
      if (!answers.length) return
      socket.send(answers.shift())
      if (answers.length) return
      setTimeout(everything, 300)
      for (const at of [4000, 6000, 15_000]) setTimeout(() => click(735, 175), at)
      setTimeout(() => socket.close(), 40_000)
    }
  })
}
