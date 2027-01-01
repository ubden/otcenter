import type { Model } from '../../api/types'

const NONE = {
  order_code: null,
  screen: null,
  digital_inputs: null,
  digital_outputs: null,
  supply: null,
  chip: null,
  memory: null,
  radio: null,
  pins: [],
  io: [],
  failsafe: false,
  note: { tr: '', en: '' },
}

/**
 * Devices for the stage of the entry. The library can only be asked after signing in, so
 * these are copies; a test compares them with it.
 */
export const DEVICES = {
  tp900: {
    ...NONE,
    id: 'siemens.comfort.tp900',
    name: 'TP900 Comfort',
    order_code: '6AV2124-0JC01-0AX0',
    size: { width: 274, height: 190, depth: 63, confirmed: true },
    screen: { inches: 9, px_width: 800, px_height: 480 },
    ports: [
      { kind: 'profibus', count: 1, label: 'X2' },
      { kind: 'usb_a', count: 2, label: 'X61/X62' },
      { kind: 'ethernet', count: 2, label: 'X1' },
      { kind: 'audio', count: 1, label: 'X90' },
      { kind: 'usb_mini', count: 1, label: 'X60' },
      { kind: 'sd', count: 1, label: 'X51' },
      { kind: 'sd', count: 1, label: 'X50' },
    ],
    supply: '24 V DC',
    drawing: {
      template: 'siemens-comfort',
      params: { touch: true, f_left: 0, f_right: 0, f_bottom: 0, keypad: 'none' },
    },
  },
  s7315: {
    ...NONE,
    id: 'siemens.s7-300.cpu-315-2-pn-dp',
    name: 'CPU 315-2 PN/DP',
    order_code: '6ES7315-2EH14-0AB0',
    size: { width: 40, height: 125, depth: 130, confirmed: true },
    ports: [
      { kind: 'mpi', count: 1, label: 'X1 MPI/DP' },
      { kind: 'ethernet', count: 2, label: 'X2 P1 / P2' },
    ],
    supply: '24 V DC',
    drawing: {
      template: 'siemens-s7-300',
      params: { leds: ['SF', 'BF1', 'BF2', 'MAINT', 'DC5V', 'FRCE', 'RUN', 'STOP'], compact: false },
    },
  },
  s7317: {
    ...NONE,
    id: 'siemens.s7-300.cpu-317-2-pn-dp',
    name: 'CPU 317-2 PN/DP',
    order_code: '6ES7317-2EK14-0AB0',
    size: { width: 40, height: 125, depth: 130, confirmed: true },
    ports: [
      { kind: 'mpi', count: 1, label: 'X1 MPI/DP' },
      { kind: 'ethernet', count: 2, label: 'X2 P1 / P2' },
    ],
    supply: '24 V DC',
    drawing: {
      template: 'siemens-s7-300',
      params: { leds: ['SF', 'BF1', 'BF2', 'MAINT', 'DC5V', 'FRCE', 'RUN', 'STOP'], compact: false },
    },
  },
  s71516: {
    ...NONE,
    id: 'siemens.s7-1500.cpu-1516-3',
    name: 'CPU 1516-3 PN/DP',
    order_code: '6ES7516-3AP03-0AB0',
    size: { width: 70, height: 147, depth: 129, confirmed: true },
    ports: [
      { kind: 'ethernet', count: 2, label: 'X1 P1R / P2R' },
      { kind: 'ethernet', count: 1, label: 'X2 P1' },
      { kind: 'profibus', count: 1, label: 'X3' },
      { kind: 'sd', count: 1, label: 'SMC' },
    ],
    supply: '24 V DC',
    drawing: { template: 'siemens-s7-1500', params: { leds: ['RUN/STOP', 'ERROR', 'MAINT'], display: 'large' } },
  },
  s71214: {
    ...NONE,
    id: 'siemens.s7-1200.cpu-1214c',
    name: 'CPU 1214C',
    order_code: '6ES7214-1AG40-0XB0',
    size: { width: 110, height: 100, depth: 75, confirmed: true },
    ports: [
      { kind: 'ethernet', count: 1, label: 'X1 P1' },
      { kind: 'sd', count: 1, label: '' },
    ],
    digital_inputs: 14,
    digital_outputs: 10,
    supply: '24 V DC',
    drawing: { template: 'siemens-s7-1200', params: { analogOut: false } },
  },
  m340: {
    ...NONE,
    id: 'schneider.m340.bmxp342020',
    name: 'BMX P34 2020',
    order_code: 'BMXP342020',
    size: { width: 33, height: 100, confirmed: false, depth: null },
    ports: [
      { kind: 'usb_mini', count: 1, label: '' },
      { kind: 'rs485', count: 1, label: '' },
      { kind: 'ethernet', count: 1, label: '' },
    ],
    drawing: {
      template: 'schneider-m340',
      params: { leds: ['RUN', 'ERR', 'I/O', 'SER COM', 'CARD ERR', 'ETH ACT', 'ETH STS', 'ETH 100'] },
    },
  },
  m580: {
    ...NONE,
    id: 'schneider.m580.bmep582040',
    name: 'BME P58 2040',
    order_code: 'BMEP582040',
    size: { width: 64, height: 130, depth: 135, confirmed: true },
    ports: [
      { kind: 'usb_mini', count: 1, label: '' },
      { kind: 'ethernet', count: 1, label: 'Service' },
      { kind: 'ethernet', count: 2, label: 'Device Network' },
      { kind: 'sd', count: 1, label: '' },
    ],
    drawing: {
      template: 'schneider-m580',
      params: { variant: 'standard', leds: ['RUN', 'ERR', 'I/O', 'DL', 'BACKUP', 'ETH MS', 'ETH NS'] },
    },
  },
  dvp32: {
    ...NONE,
    id: 'delta.dvp-es2.dvp32es200r',
    name: 'DVP32ES200R',
    order_code: 'DVP32ES200R',
    size: { width: 145, height: 90, depth: 78, confirmed: true },
    ports: [
      { kind: 'rs232', count: 1, label: 'COM1' },
      { kind: 'rs485', count: 2, label: 'COM2/COM3' },
    ],
    digital_inputs: 16,
    digital_outputs: 16,
    supply: '100-240 VAC',
    drawing: { template: 'delta-dvp-es2', params: { variant: 'standard', output_letter: 'R' } },
  },
  gateway: {
    ...NONE,
    id: 'generic.gateway.din',
    name: 'Ray tipi ağ geçidi',
    name_en: 'DIN rail gateway',
    size: { width: 30, height: 115, depth: 85, confirmed: true },
    ports: [
      { kind: 'ethernet', count: 1, label: 'LAN' },
      { kind: 'rs485', count: 1, label: 'RS-485' },
    ],
    drawing: { template: 'generic-gateway', params: {} },
  },
} satisfies Record<string, Model>
