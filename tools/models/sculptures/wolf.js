/** The wolf of the frozen peaks: its fur is long, heavy, and has frost on every tip. */
import { add, dice, finish, hex, mix, mul, onto, smooth, uniform } from '../sculpt.js'
import { Carving, Flesh, buckle, coat, grown, strap } from './flesh.js'
import { BRONZE, IRON, LEATHER, cloth, saddle } from './tack.js'

const SLATE = coat(hex(0x48587f), hex(0x2a3250), hex(0x7088b8))
const FROST = hex(0xa8cdf0)
const SNOW = coat(hex(0xc3d3ee), hex(0x8497c6), hex(0xf0f7ff))
/** The head is larger than its bones say. */
const BIG = [1.2, [0, 1.5, 0.84]]
const NIGHT = hex(0x1b1a26)
const ICE = [hex(0x2fb4e8), hex(0xb9f6ff)]

function trunk(flesh) {
  flesh.limb([[0, 1.0, -0.56, 0.2], [0, 0.98, -0.2, 0.25], [0, 0.95, 0.16, 0.3], [0, 0.98, 0.38, 0.28]], { k: 0.12 })
  flesh.limb([[0, 1.18, 0.28, 0.085], [0, 1.16, 0, 0.07], [0, 1.14, -0.5, 0.08]], { k: 0.1 })
  flesh.limb([[0, 1.04, 0.36, 0.27], [0, 1.24, 0.58, 0.235], [0, 1.43, 0.78, 0.195]], { k: 0.1 })
}

function limbs(flesh) {
  // Shoulder, arm, forearm.
  flesh.limb([[0.14, 1.14, 0.2, 0.1], [0.225, 0.94, 0.4, 0.13]], { k: 0.05 })
  flesh.limb([[0.225, 0.92, 0.38, 0.13], [0.23, 0.68, 0.24, 0.118]], { k: 0.05 })
  flesh.limb([[0.228, 0.64, 0.235, 0.112], [0.224, 0.5, 0.265, 0.104], [0.217, 0.32, 0.3, 0.08], [0.215, 0.14, 0.33, 0.078]], { k: 0.04 })
  // Haunch, second thigh, hock.
  flesh.egg([0.18, 0.88, -0.48], [0.125, 0.27, 0.215], { turn: [-24, 0, 6], k: 0.06 })
  flesh.limb([[0.23, 0.69, -0.36, 0.135], [0.226, 0.56, -0.52, 0.105], [0.22, 0.43, -0.69, 0.072]], { k: 0.04 })
  flesh.limb([[0.215, 0.7, -0.6, 0.05], [0.218, 0.47, -0.755, 0.034]], { k: 0.05 })
  flesh.limb([[0.22, 0.42, -0.715, 0.07], [0.217, 0.26, -0.685, 0.066], [0.215, 0.13, -0.645, 0.072]], { k: 0.03 })
  // Paws: four toes and the pad behind them.
  for (const [x, z] of [[0.215, 0.36], [0.215, -0.61]]) {
    flesh.egg([x, 0.08, z + 0.02], [0.104, 0.082, 0.112], { k: 0.04 })
    for (const [i, side] of [-1.5, -0.5, 0.5, 1.5].entries()) {
      const out = i === 0 || i === 3 ? 0 : 0.035
      flesh.limb([[x + side * 0.046, 0.092, z + 0.05, 0.042], [x + side * 0.062, 0.058, z + 0.13 + out, 0.048]], { k: 0.012, tag: 'paw' })
    }
  }
}

function head(flesh) {
  flesh.egg([0, 1.6, 0.92], [0.18, 0.16, 0.185], { k: 0.06 })
  flesh.limb([[0, 1.585, 1.03, 0.115], [0, 1.55, 1.18, 0.09], [0, 1.54, 1.34, 0.066]], { k: 0.05, tag: 'muzzle' })
  flesh.limb([[0.045, 1.535, 1.1, 0.078], [0.04, 1.51, 1.24, 0.066], [0.026, 1.508, 1.34, 0.055]], { k: 0.03, tag: 'muzzle' })
  flesh.limb([[0, 1.61, 1.15, 0.045], [0, 1.588, 1.36, 0.036]], { k: 0.03 })
  // Brows that meet in anger, cheekbones.
  flesh.limb([[0.03, 1.655, 1.1, 0.035], [0.1, 1.705, 1.06, 0.042], [0.15, 1.7, 0.98, 0.035]], { k: 0.025 })
  flesh.limb([[0.1, 1.585, 1.07, 0.045], [0.15, 1.6, 0.95, 0.055]], { k: 0.03 })
  flesh.hole([0.092, 1.64, 1.115], [0.045, 0.026, 0.035], { k: 0.015, turn: [0, 0, 20] })
  // Ears.
  flesh.lock([[0.105, 1.66, 0.87, 0.06], [0.13, 1.76, 0.85, 0.074], [0.16, 1.88, 0.815, 0.046], [0.178, 1.965, 0.79, 0.008]], [0.25, 0.2, 1], { k: 0.02, flat: 0.5, tag: 'ear' })
  flesh.cut([[0.128, 1.72, 0.91, 0.03], [0.152, 1.84, 0.878, 0.026], [0.172, 1.92, 0.845, 0.008]], { k: 0.012 })
  // Cheeks: whiskers in three points on each side.
  for (const [y, z, long, up] of [[1.62, 0.98, 0.21, 0.25], [1.54, 1.0, 0.25, 0], [1.47, 0.98, 0.21, -0.3]]) {
    flesh.lock([[0.1, y, z, 0.04], [0.165, y + up * 0.03, z - 0.06, 0.062], [0.215, y + up * long * 0.5, z - long * 0.62, 0.042], [0.245, y + up * long, z - long, 0.006]], [1, 0, 0.45], { k: 0.012, flat: 0.5, tag: 'snow', seed: up + 0.5 })
  }
}

/** Fur in large locks: a row starts under the tips of the one in front. */
function fur(pelt, skin) {
  const random = dice(5)
  // The collar, that goes around the neck five times.
  const rows = [[1.55, 0.8, 0.22, 0.27], [1.43, 0.71, 0.25, 0.32], [1.3, 0.6, 0.28, 0.35], [1.17, 0.47, 0.3, 0.35]]
  rows.forEach(([y, z, r, long], row) => {
    const n = 6
    for (let i = 0; i < n; i++) {
      const a = ((i + (row % 2) * 0.5) / (n - 0.5)) * Math.PI * (row > 2 ? 0.8 : 1)
      const [s, c] = [Math.sin(a), Math.cos(a)]
      // Around an axis that goes up and forward.
      const from = [s * r, y + c * r * 0.72, z - c * r * 0.68]
      const front = smooth(0.2, -0.8, c)
      const flow = [s * 0.3, -0.55 - 0.7 * front, -0.8 + 0.72 * front]
      pelt.lay(skin, from, flow, long * (row > 2 && c > 0.4 ? 0.55 : 1) * random(0.9, 1.15), 0.112 * random(0.9, 1.12), {
        k: 0.01, lift: 0.085, flat: 0.45, tag: row < 1 && c > 0.3 ? 'back' : c > 0.75 ? 'back' : 'snow', seed: random(0, 1), alone: false, fall: 0.12,
      })
    }
  })
  const sow = (list, tag, options = {}) => list.forEach(([x, y, z, long, wide, flow]) =>
    pelt.lay(skin, [x, y, z], flow, long * random(0.92, 1.1), wide, { k: 0.01, lift: 0.045, tag, seed: random(0, 1), ...options }))
  // Shoulder and elbow.
  sow([
    [0.32, 0.98, 0.42, 0.26, 0.082, [0, -1, -0.45]], [0.34, 0.9, 0.24, 0.24, 0.075, [0, -1, -0.5]],
    [0.33, 0.84, 0.38, 0.24, 0.07, [0, -1, -0.4]], [0.3, 0.72, 0.2, 0.2, 0.055, [0, -0.8, -0.8]], [0.26, 0.6, 0.18, 0.17, 0.045, [0, -1, -0.6]],
  ], 'side')
  // Haunch, in arcs, then its fringe behind.
  sow([
    [0.33, 0.76, -0.36, 0.22, 0.07, [0, -1, -0.7]], [0.31, 0.74, -0.52, 0.23, 0.07, [0, -1, -0.7]], [0.22, 0.8, -0.72, 0.22, 0.06, [0, -1, -0.45]],
    [0.29, 0.64, -0.46, 0.18, 0.052, [0, -0.8, -0.9]], [0.24, 0.66, -0.66, 0.18, 0.046, [0, -1, -0.55]],
  ], 'side')
  // Rump, over the tail: it starts where the cloth ends.
  sow([[0.05, 1.14, -0.72, 0.18, 0.07, [0.15, -0.5, -1]], [0.15, 1.04, -0.72, 0.2, 0.07, [0.2, -1, -0.8]]], 'back')
  // The belly has a skirt.
  sow([[0.17, 0.74, 0.14, 0.2, 0.06, [0, -0.7, -1]], [0.16, 0.77, -0.02, 0.2, 0.06, [0, -0.7, -1]], [0.14, 0.82, -0.18, 0.18, 0.055, [0, -0.7, -1]]], 'snow', { lift: 0.075 })
  // Between the withers, in front of the saddle.
  sow([[0.05, 1.32, 0.47, 0.17, 0.075, [0.2, -0.1, -1]], [0.15, 1.26, 0.45, 0.17, 0.078, [0.4, -0.3, -1]]], 'back', { lift: 0.03 })
}

function brush(flesh) {
  const random = dice(23)
  const line = [[0, 1.08, -0.7, 0.085], [0, 1.09, -0.9, 0.12], [0, 1.01, -1.12, 0.15], [0, 0.88, -1.36, 0.13], [0, 0.75, -1.58, 0.05]]
  flesh.limb(line, { k: 0.03, tag: 'back', seed: 0.2 })
  // Each lock comes out from under the one before, and goes on for half the tail.
  for (let row = 0; row < 4; row++) {
    const n = row === 3 ? 5 : 6
    for (let i = 0; i < n; i++) {
      const turn = ((i + (row % 2) * 0.5) / n) * Math.PI * 2
      const [c, s] = [Math.sin(turn), Math.cos(turn)]
      const long = random(0.92, 1.12)
      const at = (t, out) => {
        const u = Math.min(row + t * long * 1.7, 4.55)
        const [a, b] = [line[Math.min(Math.floor(u), 3)], line[Math.min(Math.floor(u), 3) + 1]]
        const p = mix(a, b, u - Math.min(Math.floor(u), 3))
        const r = Math.max(a[3] + (b[3] - a[3]) * (u - Math.min(Math.floor(u), 3)), 0) + out
        return [c * r, p[1] + s * r, p[2] + s * r * 0.25]
      }
      flesh.lock([[...at(0, -0.045), 0.05], [...at(0.3, -0.01), 0.092], [...at(0.65, 0.032), 0.074], [...at(1, 0.085), 0.006]], [c, s, 0.1], {
        k: 0.01, alone: true, flat: 0.45, tag: row > 2 ? 'snow' : 'back', seed: random(0, 1),
      })
    }
  }
}

const paint = (flesh) => (p, n) => {
  const [x, y, z] = p
  const { tag, seed, along } = flesh.owner(p)
  const tip = smooth(0.35, 1, along)
  if (tag === 'snow') return mix(mix(SNOW(p, n), hex(0x7f8fbd), 0.75 * (1 - smooth(0, 0.42, along))), hex(0xf4f9ff), 0.6 * tip + 0.2 * (seed - 0.5))
  let c = mix(SLATE(p, n), hex(0x2c3049), 0.35 * smooth(1.0, 1.25, y))
  if (tag === 'side' || tag === 'back') c = mix(mul(c, 0.72 + 0.5 * smooth(0, 0.5, along) + 0.2 * (seed - 0.5)), FROST, (tag === 'side' ? 0.8 : 0.62) * tip)
  // Pale legs, chin and mask.
  c = mix(c, SNOW(p, n), 0.9 * smooth(0.52, 0.3, y))
  if (tag === 'muzzle') c = mix(c, SNOW(p, n), smooth(1.05, 1.14, z) * smooth(1.63, 1.57, y))
  if (tag === 'ear') c = mix(c, NIGHT, 0.5 * smooth(1.88, 2.02, y))
  if (tag === 'paw') c = mul(c, 1 - 0.2 * smooth(0.03, 0, y))
  return c
}

export function wolf() {
  const carving = new Carving()
  const [bare, body, hull] = [new Flesh(), new Flesh(), new Flesh(0.1)]
  for (const flesh of [bare, body]) {
    trunk(flesh)
    limbs(flesh)
  }
  body.larger(...BIG, () => head(body))
  fur(body, bare.field)
  trunk(hull)
  hull.egg([0.17, 0.93, -0.46], [0.135, 0.25, 0.23], { k: 0.12 })
  const skin = body.field
  carving.piece(4400).sculpt('plain', skin, [
    [-0.5, 0.0175, 0.5], [-0.02, 0.0175, 2.12], [-1.0, 0.0175, 0.95, 0.0145, 1.54],
  ], paint(body))

  const tail = new Flesh(0.02)
  brush(tail)
  carving.piece(720, ['hips', 'tail.1', 'tail.2', 'tail.3']).sculpt('plain', tail.field, uniform([-0.3, 0.5, -1.9], [0.3, 1.38, -0.6], 0.0175), paint(tail))

  const jaw = new Flesh(0.03)
  jaw.larger(...BIG, () => {
    jaw.limb([[0, 1.46, 0.98, 0.09], [0, 1.45, 1.14, 0.068], [0, 1.46, 1.29, 0.046]])
    jaw.lock([[0, 1.42, 1.08, 0.05], [0, 1.37, 1.05, 0.055], [0, 1.29, 0.98, 0.008]], [0, 0, 1], { k: 0.015, flat: 0.5 })
  })
  const chin = carving.piece(140, ['jaw'])
  chin.sculpt('plain', jaw.field, uniform([-0.13, 1.2, 0.86], [0.13, 1.6, 1.46], 0.0135), (p, n) => (p[1] > 1.492 ? mix(hex(0x6e2f42), NIGHT, 0.3) : SNOW(p, n)))

  const face = carving.piece(330, ['head'])
  const to = grown(...BIG)
  const nose = new Flesh(0.02)
  nose.larger(...BIG, () => {
    nose.egg([0, 1.582, 1.385], [0.048, 0.036, 0.036])
    nose.hole([0.025, 1.575, 1.419], [0.012, 0.012, 0.014], { k: 0.008 })
  })
  face.sculpt('plain', nose.field, uniform([-0.07, 1.54, 1.43], [0.07, 1.66, 1.56], 0.0115), () => NIGHT)
  for (const side of [-1, 1]) {
    const eye = onto(skin, to([side * 0.095, 1.638, 1.16]), [side * 0.5, 1, 0], -0.002)
    face.dome('eye', { ...eye, o: add(eye.o, eye.z, -0.004) }, 0.06, 0.014, () => NIGHT, { sides: 10, rows: 2, tall: 0.5 })
    face.dome('glow', eye, 0.046, 0.019, (r) => mix(ICE[1], ICE[0], smooth(0.2, 1, r)), { sides: 10, rows: 3, tall: 0.44 })
    for (const [x, z, long] of [[0.052, 1.31, 0.08], [0.062, 1.23, 0.045]]) {
      face.loft('plain', [[0, 0.015], [0.5, 0.011], [1, 0.002]].map(([t, r]) => [0, 1, 2, 3].map((i) =>
        to([side * x + Math.cos(i * 1.571) * r, 1.475 - t * long, z + Math.sin(i * 1.571) * r - t * 0.012]))), () => hex(0xf4ead6))
    }
  }
  for (const [name, x, z] of [['fore.3', 0.215, 0.36], ['hind.4', 0.215, -0.61]]) for (const side of [1, -1]) {
    const claws = carving.piece(48, [`${name}.${side > 0 ? 'L' : 'R'}`])
    for (const [i, toe] of [-1.5, -0.5, 0.5, 1.5].entries()) {
      const front = z + 0.165 + (i === 0 || i === 3 ? 0 : 0.035)
      claws.loft('plain', [[0, 0.056, 0.016], [0.03, 0.05, 0.014], [0.062, 0.018, 0.002]].map(([dz, y, r]) => [0, 1, 2].map((j) =>
        [side * (x + toe * 0.064) + Math.cos(j * 2.094 + 1.571) * r, y + Math.sin(j * 2.094 + 1.571) * r, front + dz])), () => NIGHT)
    }
  }

  const { lies } = cloth(carving, {
    body: hull.field, under: bare.field, from: -0.68, to: 0.24, reach: [0.46, 0.62, 1.36], tongue: 0.2, deep: 0.09,
    hem: (z) => 0.78 + 0.09 * smooth(0, 0.24, z) + 0.08 * smooth(-0.35, -0.68, z),
  })
  saddle(carving, { body: lies, seat: [1.285, -0.03], wide: 0.18, long: 0.13, flap: 0.86, belly: bare.field })
  const straps = carving.piece(420)
  for (const side of [-1, 1]) {
    strap(straps, 'leather', bare.field, [[side * 0.02, 0.93, 0.72], [side * 0.22, 0.96, 0.56], [side * 0.34, 1.02, 0.36], [side * 0.34, 1.05, 0.14]], 0.04, 0.016, LEATHER, { rows: 11, off: 0.088 })
    buckle(straps, onto(bare.field, [side * 0.31, 1.0, 0.46], [0, 1, 0], 0.108), 0.046, 0.05, 0.012, BRONZE)
  }
  const boss = onto(bare.field, [0, 0.94, 0.75], [0, 1, 0], 0.092)
  straps.dome('metal', boss, 0.08, 0.04, (r, a) => (r > 0.7 ? BRONZE([r, a, 0]) : IRON([r, a, 1])), { sides: 12, rows: 4 })
  return carving.group('wolf', finish)
}
