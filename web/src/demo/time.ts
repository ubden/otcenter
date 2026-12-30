const DAY = 86_400_000
/** Only what happened around the recording is moved: a firmware keeps its birthday. */
const NEAR = 20 * DAY

const two = (n: number) => String(n).padStart(2, '0')
const parts = (at: number) => {
  const d = new Date(at)
  return {
    y: String(d.getUTCFullYear()),
    m: two(d.getUTCMonth() + 1),
    d: two(d.getUTCDate()),
    time: [d.getUTCHours(), d.getUTCMinutes(), d.getUTCSeconds()].map(two).join(':'),
  }
}

/** `30.12.2026 07:15:30`, as devices write it in Turkish. The other order also has a `T` in the middle. */
const TURKISH = /\b(\d\d)\.(\d\d)\.(20\d\d) (\d\d:\d\d:\d\d)\b/g
const ENGLISH = /\b(20\d\d)-(\d\d)-(\d\d)([ T])(\d\d:\d\d:\d\d)\b/g
/** `20261230`, in the names and lines of log files. */
const DAYS = /\b(20\d\d)(\d\d)(\d\d)\b/g
/** `Dec 30`, in a listing of files. */
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']
const LISTED = new RegExp(`\\b(${MONTHS.join('|')}) ( \\d|\\d\\d) (?=\\d\\d:\\d\\d)`, 'g')

/** Moves everything that was recorded at `recorded` so that it was recorded now. */
export function mover(recorded: number, now: number) {
  const by = now - recorded
  const whole = Math.round(by / DAY) * DAY
  const moved = (whole: string, at: number, step: number, write: (p: ReturnType<typeof parts>) => string) =>
    Math.abs(at - recorded) < NEAR ? write(parts(at + step)) : whole
  const text = (s: string) =>
    /\d\d/.test(s)
      ? s
          .replace(TURKISH, (all, d, m, y, time) =>
            moved(all, Date.parse(`${y}-${m}-${d}T${time}Z`), by, (p) => `${p.d}.${p.m}.${p.y} ${p.time}`),
          )
          .replace(ENGLISH, (all, y, m, d, between, time) =>
            moved(all, Date.parse(`${y}-${m}-${d}T${time}Z`), by, (p) => `${p.y}-${p.m}-${p.d}${between}${p.time}`),
          )
          .replace(DAYS, (all, y, m, d) =>
            moved(all, Date.parse(`${y}-${m}-${d}T12:00:00Z`), whole, (p) => `${p.y}${p.m}${p.d}`),
          )
          .replace(LISTED, (all, month, day) => {
            const year = new Date(recorded).getUTCFullYear()
            const at = Date.UTC(year, MONTHS.indexOf(month), Number(day), 12)
            return moved(all, at, whole, (p) => `${MONTHS[Number(p.m) - 1]} ${p.d} `)
          })
      : s
  const move = (value: unknown): unknown => {
    if (typeof value === 'number')
      return Number.isInteger(value) && Math.abs(value - recorded) < NEAR ? value + by : value
    if (typeof value === 'string') return text(value)
    if (Array.isArray(value)) return value.map(move)
    if (value && typeof value === 'object')
      return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, move(v)]))
    return value
  }
  return move as <T>(value: T) => T
}
