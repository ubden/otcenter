import { queryClient } from '../../api/queries'
import { calm } from '../library/flow'

const open = () => queryClient.invalidateQueries({ queryKey: ['state'] })

/** Waits for the page beside the menu: it stays empty until its data is there. */
async function firstPage() {
  for (let i = 0; i < 16 && !document.querySelector('nav ~ main > *'); i++) await new Promise((r) => setTimeout(r, 40))
}

/** Opens the program: the stage of the entry flows into the stage of the first page. */
export async function enter() {
  if (calm()) return open()
  await document.startViewTransition(async () => {
    await open()
    await firstPage()
  }).updateCallbackDone
}
