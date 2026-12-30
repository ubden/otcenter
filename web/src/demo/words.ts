import type { Lang } from '../prefs'

const tr = {
  label: 'Demo hakkında',
  short: 'Demo',
  about: 'Sanal tesis, yalnızca tarayıcınızda çalışır. Hiçbir şey kaydedilmez.',
  brief: 'Sanal tesis, kayıt yok',
  login: 'Herhangi bir ad ve parolayla girebilirsiniz. Gerçek parolanızı yazmayın.',
  loginBrief: 'Her ad ve parola olur',
  project: 'Proje sayfası',
  source: 'GitHub',
  again: 'Baştan başla',
  noFile: 'Demoda indirilecek dosya yok. OTCenter’ı kurunca buradan indirebilirsiniz.',
  madeUp: 'Bu cihazı siz eklediniz. Demo hiçbir ağa bağlanmaz; yanıtı tarayıcınız uyduruyor.',
}

const en: typeof tr = {
  label: 'About this demo',
  short: 'Demo',
  about: 'A virtual plant that runs only in your browser. Nothing is saved.',
  brief: 'Virtual plant, not saved',
  login: 'Any name and password will do. Do not type a real password.',
  loginBrief: 'Any name and password',
  project: 'Project page',
  source: 'GitHub',
  again: 'Start again',
  noFile: 'The demo has no files to download. With OTCenter installed you get them here.',
  madeUp: 'You added this device. The demo connects to no network; your browser makes up the answer.',
}

const words: Record<Lang, typeof tr> = { tr, en }
export const wordsIn = (lang: Lang) => words[lang]
