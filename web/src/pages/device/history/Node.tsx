import type { Nature } from './life'

/** Full: the program changed. Ring: only the file did. Half: nobody knows. Square: where it began. */
export function NatureMark({ nature, size = 14 }: { nature: Nature; size?: number }) {
  return (
    <svg viewBox="0 0 16 16" width={size} height={size} aria-hidden="true" className="block">
      {nature === 'first' && <rect x="2.5" y="2.5" width="11" height="11" rx="2" fill="currentColor" />}
      {nature === 'logic' && <circle cx="8" cy="8" r="6.5" fill="currentColor" />}
      {nature === 'same' && (
        <circle cx="8" cy="8" r="5.3" fill="var(--sheet)" stroke="currentColor" strokeWidth="2.2" />
      )}
      {nature === 'open' && (
        <>
          <circle cx="8" cy="8" r="5.3" fill="var(--sheet)" stroke="currentColor" strokeWidth="2.2" />
          <path d="M8 2.7a5.3 5.3 0 0 0 0 10.6z" fill="currentColor" />
        </>
      )}
    </svg>
  )
}
