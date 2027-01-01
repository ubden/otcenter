import type { Device, Job, Text, WriteBackInput, WriteBackLook, WriteBackWork } from '../api/types'
import { MAKER_PROGRAM } from './engineering'
import type { Archive } from './jobs'
import type { Plant } from './plant'
import { Refusal } from './refusal'
import { newId, type World } from './world'

const sleep = (ms: number) => new Promise((done) => setTimeout(done, ms))

/** What the server says before it writes the flows of a runtime. */
const FLOWS = [
  {
    tr: 'Bütün akışlar değiştirilir ve yeniden başlar. Bağlı çıkışlar hemen değişebilir.',
    en: 'All flows are replaced and start again. Connected outputs can switch at once.',
  },
  {
    tr: 'Sayaçlar, zamanlayıcılar ve bellekte tutulan değerler sıfırlanır.',
    en: 'Counters, timers and values kept in memory start from zero.',
  },
  {
    tr: 'Yedekten sonra silinmiş düğümlerin parolaları geri gelmez, yeniden yazılmalıdır.',
    en: 'Passwords of nodes that were deleted since the backup do not come back and have to be typed in again.',
  },
  {
    tr: 'Akışlar bu bilgisayarda komut çalıştırabilir. Yalnızca kaynağını bildiğiniz bir yedeği yükleyin.',
    en: 'Flows can run commands on this computer. Only load a backup whose origin you know.',
  },
]

/** The same for the files of a Schneider M241, M251 or M262. */
const FILES = [
  {
    tr: 'Dosyalar kontrolcünün kalıcı belleğine yazılır, çalışan program değişmez. Geri yüklenen program ancak kontrolcü yeniden başlatılınca geçerli olur; bunu siz yaparsınız.',
    en: 'The files go to the non-volatile memory of the controller; the running program stays as it is. The restored one takes effect when the controller is started again, which is up to you.',
  },
  {
    tr: 'O açılışta kalıcı değişkenler soğuk başlatmadaki gibi silinir. Projedeki başlangıç kipine göre makine kendiliğinden çalışmaya başlayabilir.',
    en: 'At that start, retained variables are lost as with a cold start. Depending on the starting mode in the project, the machine can begin to run by itself.',
  },
  {
    tr: 'Yazma bitene kadar kontrolcünün beslemesini kesmeyin. Yazma yarıda kalırsa önceki dosyalar geri konur ve sonuç size bildirilir.',
    en: 'Do not switch the controller off before the end. If writing breaks off, the files of before are put back, and you are told the outcome.',
  },
  {
    tr: '/usr/App içinde bu sürümde olmayan uygulama dosyaları silinir. Machine.cfg da yedekten gelir ve başka bir IP adresi taşıyabilir. Reçeteler, günlükler, güvenlik duvarı ve kullanıcılar değişmez.',
    en: 'Files of the application in /usr/App that this version does not have are removed. Machine.cfg comes from the backup as well and may hold another IP address. Recipes, logs, firewall and users stay as they are.',
  },
  {
    tr: 'Hesabın FTP için VIEW ve ADD_REMOVE hakları olmalıdır.',
    en: 'The account needs the rights VIEW and ADD_REMOVE for FTP.',
  },
]
const RESTART: Text = {
  tr: 'Program cihazda duruyor ama henüz çalışmıyor. Makine güvenliyken kontrolcüyü kapatıp açın, sonra çalışma durumunu denetleyin.',
  en: 'The program is in the device but does not run yet. Switch the controller off and on while the machine is safe, then check its operating state.',
}

/** A stored program goes back into its device, by the same rules as in the program itself. */
export class WriteBacks {
  constructor(
    private readonly world: World,
    private readonly plant: Plant,
    private readonly archive: Archive,
  ) {}

  async look(id: string): Promise<WriteBackLook> {
    const { version } = await this.archive.find(id)
    const d = this.world.device(version.device_id)
    const look: WriteBackLook = {
      number: version.number,
      way: null,
      program: '',
      computer: '',
      warnings: [],
      doubts: [],
      ask_same_device: !version.identity,
    }
    const doubt = (code: string, detail = '') => look.doubts.push({ code, detail })
    const way = d.program?.driver ?? d.driver
    if (way === MAKER_PROGRAM) {
      const { bridge, write } = d.program!.options
      const computer = this.world.base.bridges.find((b) => b.id === bridge)
      Object.assign(look, { way: 'program', program: write, computer: computer?.name })
    } else if (way === 'node-red') Object.assign(look, { way: 'protocol', warnings: FLOWS })
    else if (way === 'schneider-ftp') Object.assign(look, { way: 'protocol', warnings: FILES })
    else doubt('restore_no_way')
    if (look.way && this.plant.isAway(d.id)) doubt('restore_offline')
    if (this.archive.active(d.id)) doubt('restore_busy')
    return look
  }

  async start(id: string, input: WriteBackInput, actor: string): Promise<Job> {
    const look = await this.look(id)
    const { version } = await this.archive.find(id)
    const d = this.world.device(version.device_id)
    if (input.device_name.trim() !== d.name) throw new Refusal(422, 'restore_name_mismatch')
    if (!input.safety) throw new Refusal(422, 'restore_safety_needed')
    if (look.ask_same_device && !input.same_device) throw new Refusal(422, 'restore_model_needed')
    const [first] = look.doubts
    if (first) throw new Refusal(409, first.code, first.detail)
    const work: WriteBackWork = {
      version: id,
      number: version.number,
      way: look.way,
      before: null,
      phase: 'saving',
      writing: false,
      end: null,
      check: null,
      after: null,
      said: '',
    }
    const job: Job = {
      id: newId(),
      kind: 'restore',
      device_id: d.id,
      reason: 'manual',
      actor,
      state: 'running',
      done: 0,
      total: 0,
      step: '',
      error_kind: null,
      error_text: null,
      result: { ...work },
      created_at: Date.now(),
      finished_at: null,
    }
    this.world.jobs.unshift(job)
    this.archive.tell(job)
    const { way, program, computer } = look
    this.world.note('program.restore', d.name, { version: version.number, way, program, computer, note: input.note })
    this.work(d, job, work, input).catch(() => {
      const why = { error_kind: 'io', error_text: 'a file of the demo did not arrive' }
      const end = { ...work, end: work.writing ? 'unknown' : 'unchanged' }
      Object.assign(job, { state: 'failed', finished_at: Date.now(), result: end, ...why })
      this.archive.tell(job)
    })
    return structuredClone(job)
  }

  private async work(d: Device, job: Job, work: WriteBackWork, input: WriteBackInput) {
    const { archive, world } = this
    const say = (news: Partial<WriteBackWork>) => {
      Object.assign(work, news)
      job.result = { ...work }
      archive.tell(job)
    }
    const by = { actor: job.actor, note: input.note }
    await sleep(1400)
    if (!input.nothing_to_save) {
      await archive.store(d, { ...by, reason: 'before_restore', note: '' })
      const now = (await archive.versions(d.id)).find((v) => v.stream === 'device')
      say({ before: now?.number ?? null })
    }
    say({ phase: 'writing', writing: true })
    await sleep(2600)
    archive.load((await archive.find(work.version)).version)
    say({ phase: 'checking' })
    await sleep(1600)
    if (!archive.isThere(d)) return
    await archive.store(d, { ...by, reason: 'restore' })
    Object.assign(job, { state: 'done', finished_at: Date.now() })
    say({ end: 'done', check: 'same', after: d.program?.driver === 'schneider-ftp' ? RESTART : null })
    world.publish({ type: 'history', data: d.id })
    const { number, before: from, check, end } = work
    world.event(d.id, 'program.restored', 'info', { version: work.version, number, from, check, error: null })
    world.note('program.restored', d.name, { version: number, from, check, end, error: null, job: job.id })
  }
}
