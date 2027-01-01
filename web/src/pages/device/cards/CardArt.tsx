import { useId } from 'react'
import { cx } from '../../../ui/base'
import { type CellInput, cellsOf, type Kind, printedSize } from './work'

/** Outlines in tenths of a millimetre, seen from the side with the label. */
const SHAPES = {
  sd: {
    w: 240,
    h: 320,
    body: 'M12 0H196L240 44V308a12 12 0 0 1-12 12H12a12 12 0 0 1-12-12V138h7V72H0V12A12 12 0 0 1 12 0Z',
    map: { x: 24, y: 60, cols: 12, rows: 12, pitch: 16 },
    print: { x: 25, y: 294, size: 27 },
  },
  micro_sd: {
    w: 110,
    h: 150,
    body: 'M9 0H88L97 9V50l-7 6v9l20 17V141a9 9 0 0 1-9 9H9a9 9 0 0 1-9-9V9A9 9 0 0 1 9 0Z',
    map: { x: 9, y: 28, cols: 7, rows: 7, pitch: 11 },
    print: { x: 9.5, y: 131, size: 15 },
  },
  cf: {
    w: 428,
    h: 364,
    body: 'M14 0H414a14 14 0 0 1 14 14V350a14 14 0 0 1-14 14H14a14 14 0 0 1-14-14V14A14 14 0 0 1 14 0Z',
    map: { x: 38, y: 62, cols: 16, rows: 10, pitch: 22 },
    print: { x: 40, y: 332, size: 38 },
  },
  disk: {
    w: 698,
    h: 1000,
    body: 'M22 0H676a22 22 0 0 1 22 22V978a22 22 0 0 1-22 22H22a22 22 0 0 1-22-22V22A22 22 0 0 1 22 0Z',
    map: { x: 68, y: 130, cols: 15, rows: 17, pitch: 38 },
    print: { x: 68, y: 872, size: 64 },
  },
} satisfies Record<Kind, unknown>

/**
 * A memory card whose label is a map of its content: every field stands for an equal part of
 * the card, in order. `absent` is a card that is not there yet.
 */
export function CardArt({
  kind,
  absent,
  className,
  ...input
}: { kind: Kind; absent?: boolean; className?: string } & CellInput) {
  const id = useId()
  const { w, h, body, map, print } = SHAPES[kind]
  const box = { viewBox: `-2 -2 ${w + 4} ${h + 4}`, className: cx('w-auto shrink-0', className) }
  if (absent)
    return (
      <svg {...box} aria-hidden="true">
        <path
          d={body}
          fill="none"
          stroke="currentColor"
          strokeWidth="1.5"
          strokeDasharray="7 6"
          vectorEffect="non-scaling-stroke"
          opacity="0.55"
        />
      </svg>
    )
  const cells = cellsOf(map.cols * map.rows, input)
  const side = map.pitch * 0.76
  return (
    <svg {...box} className={cx('card-art', box.className)} aria-hidden="true" data-theme="dark">
      <defs>
        <linearGradient id={id} x1="0" y1="0" x2="0.35" y2="1">
          <stop offset="0" className="card-lit" />
          <stop offset="1" className="card-shade" />
        </linearGradient>
      </defs>
      <path d={body} fill={`url(#${id})`} className="card-edge" vectorEffect="non-scaling-stroke" />
      {kind === 'sd' && <rect x="0.5" y="76" width="6" height="26" rx="2" className="card-print" />}
      {kind === 'micro_sd' && <path d="M10 143H100" className="card-edge" vectorEffect="non-scaling-stroke" />}
      {kind === 'cf' &&
        Array.from({ length: 25 }, (_, i) => (
          <rect key={i} x={46 + i * 13.6} y="12" width="7" height="13" rx="1.5" className="card-hole" />
        ))}
      {kind === 'disk' && (
        <>
          {[40, 658].flatMap((x) =>
            [40, 960].map((y) => <circle key={`${x} ${y}`} cx={x} cy={y} r="13" className="card-hole" />),
          )}
          <path d="M150 1000V976H548V1000" fill="none" className="card-edge" vectorEffect="non-scaling-stroke" />
        </>
      )}
      {cells.map((cell, i) => {
        const x = map.x + (i % map.cols) * map.pitch
        const y = map.y + Math.floor(i / map.cols) * map.pitch
        return cell === 'bad' ? (
          <path
            key={i}
            d={`M${x} ${y}l${side} ${side}m0 ${-side}l${-side} ${side}`}
            className="card-bad"
            strokeWidth={map.pitch * 0.17}
          />
        ) : (
          <rect
            key={i}
            x={x}
            y={y}
            width={side}
            height={side}
            rx={map.pitch * 0.12}
            className="card-cell"
            data-cell={cell}
          />
        )
      })}
      {!!input.size && (
        <text x={print.x} y={print.y} fontSize={print.size} className="card-print font-semibold [font-stretch:112%]">
          {printedSize(input.size)}
        </text>
      )}
    </svg>
  )
}
