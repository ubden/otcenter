import { FolderFields, KindPicker } from '../copies/fields'
import { type Trial, TrialLines } from '../copies/Trial'
import type { Answers } from './answers'

/** The place of the second copy. Nothing is stored before it has been tried. */
export function CopyStep({
  copy,
  change,
  trial,
}: {
  copy: Answers['copy']
  change: (c: Partial<Answers['copy']>) => void
  trial: Trial
}) {
  return (
    <>
      <KindPicker small value={copy.kind} onChange={(kind) => change({ kind })} />
      <FolderFields tall kind={copy.kind} value={copy} onChange={change} />
      {trial.isAbout(copy) && <TrialLines trial={trial} />}
    </>
  )
}
