import { Fragment, type ReactNode } from 'react'

/** A text whose gaps are filled with elements, such as a name that is a link. */
export const Filled = ({ text, parts }: { text: string; parts: Record<string, ReactNode> }) =>
  text.split(/\{(\w+)\}/).map((x, i) => <Fragment key={i}>{i % 2 ? parts[x] : x}</Fragment>)
