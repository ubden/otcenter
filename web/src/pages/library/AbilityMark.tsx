import { cx } from '../../ui/base'
import type { AbilityState } from './facts'

/** Full: OTCenter does it. Half: a person does it. Ring: only the way is known. Line: no way is known, or OTCenter refuses. */
export function AbilityMark({ state, className }: { state: AbilityState; className?: string }) {
  const isLine = state === 'none' || state === 'refused'
  return (
    <svg
      viewBox="0 0 16 16"
      width={15}
      height={15}
      aria-hidden="true"
      className={cx('shrink-0', isLine || state === 'known' ? 'text-ink-3' : 'text-ink', className)}
    >
      {isLine ? (
        <path d="M4 8h8" stroke="currentColor" strokeWidth="1.8" />
      ) : (
        <circle
          cx="8"
          cy="8"
          r="5.6"
          fill={state === 'ready' ? 'currentColor' : 'none'}
          stroke="currentColor"
          strokeWidth="1.7"
          strokeDasharray={state === 'known' ? '2.4 1.9' : undefined}
        />
      )}
      {state === 'guided' && <path d="M8 2.4a5.6 5.6 0 0 1 0 11.2Z" fill="currentColor" />}
    </svg>
  )
}
