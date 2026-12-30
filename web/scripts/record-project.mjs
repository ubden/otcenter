/** A small project for the wrapper of the virtual plant, made up for the demo, as Studio 5000 would export it. */
const cdata = (s) => `<![CDATA[${s}]]>`
const rung = ([comment, text], i) =>
  `<Rung Number="${i}" Type="N"><Comment>${cdata(comment)}</Comment><Text>${cdata(text)}</Text></Rung>`
const tag = (name, type, what, value = '') =>
  `<Tag Name="${name}" TagType="Base" DataType="${type}" Constant="false" ExternalAccess="Read/Write">
<Description>${cdata(what)}</Description>${value}</Tag>`
const timer = (ms) =>
  `<Data Format="L5K">${cdata(`[0,${ms},0]`)}</Data><Data Format="Decorated"><Structure DataType="TIMER">
<DataValueMember Name="PRE" DataType="DINT" Radix="Decimal" Value="${ms}"/>
<DataValueMember Name="ACC" DataType="DINT" Radix="Decimal" Value="0"/></Structure></Data>`

const MAIN = [
  ['Start and stop', 'XIC(Start)XIO(Stop)XIC(Guard_Closed)OTE(Running);'],
  ['A pallet stands on the table', 'XIC(Running)XIC(Pallet_Here)TON(Settle,?,?);'],
  ['The table turns while the film is laid', 'XIC(Settle.DN)XIO(Wrapped)OTE(Table_Turns);'],
  ['Counts the turns', 'XIC(Table_Turns)XIC(Turn_Sensor)CTU(Turns,?,?);'],
  ['Enough film', 'XIC(Turns.DN)OTE(Wrapped);'],
  ['The next pallet', 'XIC(Wrapped)XIO(Pallet_Here)RES(Turns);'],
]
/** What the second version does differently. */
const LATER = [
  ...MAIN.slice(0, 2),
  ['The table turns while the film is laid', 'XIC(Settle.DN)XIO(Wrapped)XIO(Film_Empty)OTE(Table_Turns);'],
  ...MAIN.slice(3, 5),
  ['The lamp asks for a new roll', 'XIC(Film_Empty)OTE(Film_Lamp);'],
  MAIN[5],
]

export function project(later) {
  const [date, wait] = later ? ['Tue Dec 29 09:20:00 2026', 2500] : ['Mon Dec 28 14:05:00 2026', 1800]
  const tags = [
    ...['Start', 'Stop', 'Guard_Closed', 'Pallet_Here', 'Turn_Sensor'].map((n) => tag(n, 'BOOL', n.replace('_', ' '))),
    ...['Running', 'Table_Turns', 'Wrapped'].map((n) => tag(n, 'BOOL', n.replace('_', ' '))),
    ...(later ? [tag('Film_Empty', 'BOOL', 'Film empty'), tag('Film_Lamp', 'BOOL', 'Film lamp')] : []),
    tag('Settle', 'TIMER', 'The pallet comes to rest', timer(wait)),
    tag('Turns', 'COUNTER', 'Turns of the table'),
  ]
  return `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<RSLogix5000Content SchemaRevision="1.0" SoftwareRevision="33.01" TargetName="Wrapper" TargetType="Controller" ContainsContext="false" ExportDate="${date}" ExportOptions="NoRawData L5KData DecoratedData ForceProtectedEncoding AllProjDocTrans">
<Controller Use="Target" Name="Wrapper" ProcessorType="1769-L33ER" MajorRev="33" MinorRev="11" LastModifiedDate="${date}">
<Description>${cdata('Stretch wrapper')}</Description>
<Tags>
${tags.join('\n')}
</Tags>
<Programs><Program Name="MainProgram" TestEdits="false" MainRoutineName="Main" Disabled="false" UseAsFolder="false">
<Tags/><Routines><Routine Name="Main" Type="RLL"><RLLContent>
${(later ? LATER : MAIN).map(rung).join('\n')}
</RLLContent></Routine></Routines></Program></Programs>
<Tasks><Task Name="MainTask" Type="CONTINUOUS" Priority="10" Watchdog="500" DisableUpdateOutputs="false" InhibitTask="false">
<ScheduledPrograms><ScheduledProgram Name="MainProgram"/></ScheduledPrograms></Task></Tasks>
</Controller>
</RSLogix5000Content>
`
}
