let count = 0

/**
 * Says that a list may have changed without a message about it: the connection was gone, or a deleted
 * device has taken its events along. What was read before that has to be read again.
 */
export const missed = () => void count++

/** As long as this stays the same, the messages have told everything. */
export const gaps = () => count
