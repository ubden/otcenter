/** Names of the operands that Logix writes without a name, as its editor shows them. */
const LOGIX: Record<string, string[]> = {
  TON: ['Timer', 'Preset', 'Accum'],
  TOF: ['Timer', 'Preset', 'Accum'],
  RTO: ['Timer', 'Preset', 'Accum'],
  CTU: ['Counter', 'Preset', 'Accum'],
  CTD: ['Counter', 'Preset', 'Accum'],
  MOV: ['Source', 'Dest'],
  ABS: ['Source', 'Dest'],
  NEG: ['Source', 'Dest'],
  SQR: ['Source', 'Dest'],
  CLR: ['Dest'],
  CPT: ['Dest', 'Expression'],
  CMP: ['Expression'],
  ADD: ['Source A', 'Source B', 'Dest'],
  SUB: ['Source A', 'Source B', 'Dest'],
  MUL: ['Source A', 'Source B', 'Dest'],
  DIV: ['Source A', 'Source B', 'Dest'],
  EQU: ['Source A', 'Source B'],
  NEQ: ['Source A', 'Source B'],
  GRT: ['Source A', 'Source B'],
  GEQ: ['Source A', 'Source B'],
  LES: ['Source A', 'Source B'],
  LEQ: ['Source A', 'Source B'],
  LIM: ['Low Limit', 'Test', 'High Limit'],
  COP: ['Source', 'Dest', 'Length'],
  JSR: ['Routine'],
}

/**
 * Name and value of an operand. Most brands write `PT := T#5s` or `Q -> rung`; `logix` tells
 * that the names follow from the place, as in Rockwell's notation.
 */
export function operand(op: string, arg: string, place: number, logix: boolean): [string, string] {
  const named = arg.match(/^([\w.]+)\s*(?::=|<-|->|=)\s*(.+)$/s)
  if (named) return [named[1]!, named[2]!]
  return [(logix && LOGIX[op]?.[place]) || '', arg]
}

/** Whether an operand names something that may be used elsewhere, unlike a number or a `?`. */
export const isTag = (arg: string) => /^["#%]?[\p{L}_%]/u.test(arg) && !/^(true|false|rung|[a-z]+#.*)$/i.test(arg)
