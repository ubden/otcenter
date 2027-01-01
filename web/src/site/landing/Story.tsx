import { useEffect } from 'react'
import { Foot } from '../Foot'
import { BackupScene } from './BackupScene'
import { HonestScene, RunScene } from './Closing'
import { CompareScene } from './CompareScene'
import { DemoScene } from './DemoScene'
import { DownloadScene } from './DownloadScene'
import { HistoryScene } from './HistoryScene'
import { IoScene } from './IoScene'
import { IotScene } from './IotScene'
import { MakersScene } from './MakersScene'
import { PlanScene } from './PlanScene'
import { findPlace } from './place'
import { ScreenScene } from './ScreenScene'

export default function Story() {
  useEffect(() => {
    // The scenes measure their room first and stand in the next picture.
    const frame = requestAnimationFrame(findPlace)
    return () => cancelAnimationFrame(frame)
  }, [])
  return (
    <>
      <main id="anlat" tabIndex={-1} className="outline-none">
        <PlanScene />
        <HistoryScene />
        <ScreenScene />
        <IoScene />
        <IotScene />
        <BackupScene />
        <DemoScene />
        <MakersScene />
        <CompareScene />
        <HonestScene />
        <DownloadScene />
        <RunScene />
      </main>
      <Foot />
    </>
  )
}
