/** The young of Vharok: of the family of `drake.js`, but the paws are too big and it only thinks it is terrible. */
import { add, clamp, cross, dice, finish, hex, mix, mul, noise, onto, smooth, sub, uniform, unit } from '../sculpt.js'
import { Carving, Flesh, buckle, coat, strap } from './flesh.js'
import { BRONZE, IRON, LEATHER, cloth, saddle } from './tack.js'

const IVORY = coat(hex(0xd9c3a4), hex(0xa98a7c), hex(0xf4e0bf))
const HIDE = coat(hex(0x8d5a58), hex(0x55303c), hex(0xb98a7c))
const BELLY = coat(hex(0xc99f80), hex(0x8a6468), hex(0xe6c9a2))
const RED = coat(hex(0xb8302a), hex(0x6e1a22), hex(0xe0633c))
const CREAM = hex(0xf7e6c6)
const PITCH = hex(0x1c0f16)
const FIRE = [hex(0xfff0b0), hex(0xffa22c), hex(0xe2480d)]

function trunk(flesh) {
  flesh.limb([[0, 0.89, -0.58, 0.22], [0, 0.87, -0.22, 0.28], [0, 0.88, 0.14, 0.3], [0, 0.95, 0.38, 0.245]], { k: 0.12 })
  flesh.limb([[0, 1.12, 0.3, 0.09], [0, 1.11, 0, 0.07], [0, 1.06, -0.5, 0.09]], { k: 0.1 })
  flesh.limb([[0, 0.99, 0.34, 0.23], [0, 1.22, 0.55, 0.17], [0, 1.45, 0.68, 0.145]], { k: 0.1 })
}

function limbs(flesh) {
  flesh.limb([[0.14, 1.06, 0.2, 0.09], [0.23, 0.9, 0.34, 0.125]], { k: 0.05 })
  flesh.limb([[0.235, 0.86, 0.34, 0.125], [0.27, 0.62, 0.21, 0.1]], { k: 0.05 })
  flesh.limb([[0.27, 0.58, 0.2, 0.095], [0.268, 0.42, 0.24, 0.09], [0.26, 0.2, 0.3, 0.078]], { k: 0.04 })
  flesh.egg([0.215, 0.8, -0.42], [0.14, 0.25, 0.225], { turn: [-26, 0, 6], k: 0.06 })
  flesh.limb([[0.28, 0.63, -0.3, 0.125], [0.272, 0.5, -0.45, 0.095], [0.265, 0.38, -0.58, 0.066]], { k: 0.04 })
  flesh.limb([[0.265, 0.37, -0.6, 0.062], [0.265, 0.24, -0.57, 0.062], [0.265, 0.13, -0.53, 0.07]], { k: 0.03 })
  flesh.limb([[0.265, 0.4, -0.62, 0.04], [0.265, 0.44, -0.7, 0.012]], { k: 0.03, tag: 'horn' })
  for (const [x, z] of [[0.26, 0.33], [0.265, -0.5]]) {
    flesh.egg([x, 0.09, z + 0.02], [0.105, 0.085, 0.115], { k: 0.04 })
    for (const side of [-1, 0, 1]) {
      const turn = side * 0.42
      const [s, c] = [Math.sin(turn), Math.cos(turn)]
      const from = [x + s * 0.06, 0.1, z + 0.05 + c * 0.03]
      flesh.limb([[...from, 0.05], [x + s * 0.17, 0.085, z + 0.04 + c * 0.13, 0.052], [x + s * 0.22, 0.05, z + 0.04 + c * 0.19, 0.045]], { k: 0.015, tag: 'toe' })
      flesh.limb([[x + s * 0.24, 0.062, z + 0.04 + c * 0.215, 0.032], [x + s * 0.3, 0.05, z + 0.04 + c * 0.275, 0.022], [x + s * 0.34, 0.012, z + 0.04 + c * 0.315, 0.006]], { k: 0.008, tag: 'horn' })
    }
  }
}

function tail(flesh) {
  flesh.limb([[0, 0.93, -0.6, 0.18], [0, 0.76, -1.0, 0.125], [0, 0.52, -1.33, 0.088], [0, 0.41, -1.62, 0.06], [0, 0.45, -1.82, 0.045]], { k: 0.08 })
}

function head(flesh) {
  flesh.egg([0, 1.645, 0.86], [0.215, 0.185, 0.225], { k: 0.06 })
  flesh.limb([[0, 1.62, 1.0, 0.145], [0, 1.585, 1.2, 0.115], [0, 1.565, 1.34, 0.085]], { k: 0.06, tag: 'muzzle' })
  flesh.limb([[0.075, 1.56, 1.04, 0.09], [0.07, 1.54, 1.26, 0.07], [0.035, 1.53, 1.37, 0.055]], { k: 0.03, tag: 'muzzle' })
  // The bone of the nose, nostrils, a small horn on them.
  flesh.limb([[0.035, 1.735, 1.02, 0.035], [0.04, 1.68, 1.2, 0.03], [0.055, 1.63, 1.36, 0.036]], { k: 0.03 })
  flesh.hole([0.062, 1.625, 1.405], [0.018, 0.016, 0.022], { k: 0.012 })
  flesh.limb([[0, 1.66, 1.27, 0.04], [0, 1.735, 1.3, 0.024], [0, 1.79, 1.27, 0.005]], { k: 0.02, tag: 'horn' })
  // Brows of bone over large eyes, cheeks.
  flesh.limb([[0.06, 1.745, 1.1, 0.036], [0.145, 1.79, 1.03, 0.05], [0.215, 1.775, 0.9, 0.045]], { k: 0.02, tag: 'plate' })
  flesh.limb([[0.13, 1.6, 1.08, 0.045], [0.195, 1.62, 0.95, 0.055]], { k: 0.03 })
  flesh.hole([0.15, 1.695, 1.06], [0.055, 0.045, 0.05], { k: 0.02 })
  // Horns: two that bend back, two smaller, and points on the cheeks.
  flesh.limb([[0.105, 1.8, 0.84, 0.07], [0.155, 1.905, 0.73, 0.055], [0.185, 1.985, 0.57, 0.036], [0.175, 2.06, 0.42, 0.005]], { k: 0.02, tag: 'horn' })
  flesh.limb([[0.185, 1.72, 0.82, 0.05], [0.245, 1.765, 0.7, 0.032], [0.27, 1.815, 0.58, 0.005]], { k: 0.02, tag: 'horn' })
  flesh.limb([[0.185, 1.565, 0.9, 0.04], [0.245, 1.545, 0.8, 0.025], [0.275, 1.55, 0.7, 0.005]], { k: 0.02, tag: 'horn' })
}

/** Plates that cover each other from the head to the tail, and the red blades between them. */
function armour(pelt, skin, spikes) {
  const random = dice(9)
  const lay = (list, options = {}) => list.forEach(([x, y, z, long, wide, flow]) => pelt.lay(skin, [x, y, z], flow, long, wide, {
    k: 0.008, flat: 0.32, lift: 0.028, tip: 0.3, sink: 0.4, tag: 'plate', seed: random(0, 1), ...options,
  }))
  // Neck.
  lay([
    [0, 1.7, 0.62, 0.17, 0.085, [0, -0.8, -1]], [0.12, 1.6, 0.62, 0.17, 0.085, [0.2, -1, -0.8]], [0.16, 1.45, 0.66, 0.17, 0.075, [0, -1, -0.6]],
    [0, 1.56, 0.52, 0.19, 0.1, [0, -0.9, -1]], [0.14, 1.46, 0.52, 0.19, 0.095, [0.2, -1, -0.8]], [0.19, 1.3, 0.55, 0.18, 0.085, [0.1, -1, -0.5]],
    [0, 1.4, 0.42, 0.21, 0.11, [0, -0.8, -1]], [0.17, 1.32, 0.42, 0.21, 0.105, [0.3, -1, -0.8]], [0.23, 1.16, 0.46, 0.18, 0.09, [0.1, -1, -0.5]],
  ])
  // Shoulder, elbow, forearm.
  lay([
    [0.28, 1.08, 0.32, 0.2, 0.105, [0.3, -1, -0.3]], [0.34, 0.95, 0.36, 0.19, 0.1, [0.1, -1, -0.3]], [0.36, 0.82, 0.33, 0.17, 0.09, [0, -1, -0.45]],
    [0.36, 0.7, 0.27, 0.15, 0.078, [0, -1, -0.5]], [0.36, 0.54, 0.25, 0.14, 0.068, [0, -1, 0.1]], [0.35, 0.42, 0.28, 0.13, 0.062, [0, -1, 0.2]],
  ])
  // Rump and thigh.
  lay([
    [0, 1.13, -0.55, 0.18, 0.1, [0, -0.3, -1]], [0.14, 1.06, -0.55, 0.18, 0.1, [0.2, -0.6, -1]],
    [0, 1.1, -0.64, 0.2, 0.095, [0, -0.5, -1]], [0.13, 1.03, -0.64, 0.2, 0.095, [0.1, -0.7, -1]], 
    [0.26, 0.9, -0.62, 0.18, 0.085, [0, -1, -0.7]], [0.38, 0.7, -0.36, 0.17, 0.088, [0, -1, -0.6]], [0.35, 0.6, -0.44, 0.15, 0.07, [0, -1, -0.8]],
  ])
  // Tail, in rings of three.
  for (let i = 0; i < 6; i++) {
    const t = i / 6
    const [y, z] = [0.94 - 0.52 * t ** 0.92, -0.78 - 0.84 * t]
    const r = 0.15 - 0.09 * t
    const w = 0.092 - 0.045 * t
    lay([[0, y + r + 0.03, z, 0.2 - 0.05 * t, w, [0, -0.55 + 0.4 * t, -1]], [r * 0.95, y + r * 0.4, z - 0.04, 0.19 - 0.05 * t, w * 0.95, [0, -0.6 + 0.4 * t, -1]]])
  }
  // The crest: tall on the shoulders and the rump, none where there is the saddle.
  for (const [y, z, tall, lean] of [
    [1.74, 0.68, 0.12, 0.7], [1.66, 0.56, 0.16, 0.7], [1.53, 0.45, 0.2, 0.7], [1.38, 0.36, 0.2, 0.75],
    [1.17, -0.62, 0.2, 0.8], [1.04, -0.8, 0.19, 0.9], [0.91, -0.97, 0.16, 1], [0.78, -1.13, 0.14, 1.1], [0.66, -1.29, 0.115, 1.2], [0.56, -1.45, 0.09, 1.3],
  ]) {
    spikes.lock([[0, y - 0.07, z + 0.02, tall * 0.42], [0, y + tall * 0.3, z - tall * lean * 0.35, tall * 0.3], [0, y + tall * 0.95, z - tall * lean, 0.005]], [1, 0, 0], { alone: true, flat: 0.4, k: 0.01 })
  }
  // A red blade on the elbow.
  spikes.limb([[0.32, 0.66, 0.15, 0.04], [0.36, 0.68, 0.06, 0.026], [0.37, 0.72, -0.02, 0.004]], { k: 0.01 })
}

/** Skin, fingers and arm of a wing, open as the skeleton has them at rest. */
function wings(carving, { arm, fingers, root }) {
  const flesh = new Flesh(0.03)
  const [shoulder, elbow, wrist] = arm
  flesh.limb([[...shoulder, 0.095], [...elbow, 0.062]], { k: 0.03 })
  flesh.limb([[...elbow, 0.062], [...wrist, 0.05]], { k: 0.03 })
  flesh.egg(elbow, [0.075, 0.075, 0.075], { k: 0.02 })
  flesh.limb([[...wrist, 0.055], [...add(wrist, [0.03, 0.09, 0.07]), 0.034], [...add(wrist, [0.01, 0.17, 0.2]), 0.004]], { k: 0.015, tag: 'horn' })
  fingers.forEach(([middle, tip], i) => {
    const thick = 0.036 - i * 0.003
    flesh.limb([[...wrist, thick * 1.15], [...middle, thick * 0.85], [...add(tip, unit(sub(tip, middle)), 0.05), 0.006]], { k: 0.012, tag: 'finger' })
    flesh.egg(middle, [thick * 1.15, thick * 1.15, thick * 1.15], { k: 0.012, tag: 'finger' })
  })
  const low = [0, 1, 2].map((i) => Math.min(...[...arm, ...fingers.flat()].map((p) => p[i])) - 0.08)
  const high = [0, 1, 2].map((i) => Math.max(...[...arm, ...fingers.flat()].map((p) => p[i])) + 0.1)
  high[1] += 0.1
  high[2] += 0.14
  for (const side of [1, -1]) {
    const name = side > 0 ? 'L' : 'R'
    const names = ['wing.1', 'wing.2', ...fingers.flatMap((_, i) => [`finger.${i + 1}`, `tip.${i + 1}`])].map((bone) => `${bone}.${name}`)
    const piece = carving.piece(620, ['spine', ...names])
    const grid = side > 0 ? uniform([0.06, low[1], low[2]], high, 0.019) : uniform([-high[0], low[1], low[2]], [-0.06, high[1], high[2]], 0.019)
    piece.sculpt('plain', flesh.field, grid, (p, n) => {
      const { tag, along } = flesh.owner(p)
      if (tag === 'finger') return mul(RED(p, n), 0.85)
      return tag === 'horn' ? mix(RED(p, n), CREAM, along) : mix(IVORY(p, n), RED(p, n), smooth(0.45, 1.0, Math.abs(p[0])))
    })
    skins(piece, side, [...fingers.map(([middle, tip]) => [wrist, middle, tip]), [elbow, mix(shoulder, root, 0.5), root]])
  }
}

/** The skin between each finger and the next hangs like a sail, and its border is a deep arc. */
function skins(piece, side, ribs) {
  const [ROWS, ACROSS] = [6, 5]
  const at = ([a, b, c], t) => (t < 0.52 ? mix(a, b, t / 0.52) : mix(b, c, (t - 0.52) / 0.48))
  for (let i = 0; i + 1 < ribs.length; i++) {
    const [points, colors, faces] = [[], [], []]
    for (let row = 0; row <= ROWS; row++) for (let j = 0; j <= ACROSS; j++) {
      const u = j / ACROSS
      const belly = 4 * u * (1 - u)
      const t = (row / ROWS) * (1 - 0.3 * belly)
      const p = mix(at(ribs[i], t), at(ribs[i + 1], t), u)
      points.push([p[0] * side, p[1] - 0.075 * belly * smooth(0, 0.6, t), p[2]])
      // Dark near the arm, embers where the light passes through it, veins, a pale torn border.
      const vein = smooth(0.1, 0.02, Math.abs(Math.sin(u * 9 + t * 4 + i)))
      let c = mix(hex(0x8a2226), hex(0xe8603a), smooth(0.1, 0.8, t) * (0.55 + 0.45 * belly))
      c = mix(c, hex(0x4c1420), 0.4 * vein)
      colors.push(mix(c, hex(0xf09a58), 0.6 * smooth(0.82, 1, row / ROWS)))
    }
    const wide = ACROSS + 1
    for (let row = 0; row < ROWS; row++) for (let j = 0; j < ACROSS; j++) {
      const a = row * wide + j
      faces.push([a, a + 1, a + wide + 1], [a, a + wide + 1, a + wide])
    }
    const normals = points.map(() => [0, 0, 0])
    for (const [a, b, c] of faces) {
      let n = cross(sub(points[b], points[a]), sub(points[c], points[a]))
      if (n[1] < 0) n = mul(n, -1)
      for (const k of [a, b, c]) normals[k] = add(normals[k], n)
    }
    // It has two faces: light falls on each in its own way.
    for (const way of [1, -1]) {
      piece.put('cloth', points.map((p, k) => add(p, unit(normals[k]), way * 0.007)), normals.map((n) => mul(unit(n), way)), colors.map((c) => mul(c, way > 0 ? 1 : 0.7)), faces)
    }
  }
}

function flame(carving) {
  const flesh = new Flesh(0.03)
  flesh.limb([[0, 0.45, -1.79, 0.055], [0, 0.5, -1.9, 0.085], [0, 0.58, -1.98, 0.06]])
  // Five tongues, that open like a flower; the one in the middle is the tallest.
  for (const [turn, open, long] of [[0, 0, 1.25], [0.5, 1, 0.9], [1.9, 1, 0.78], [3.3, 1, 1], [4.8, 1, 0.8]]) {
    const [c, s] = [Math.sin(turn) * open, Math.cos(turn) * open]
    flesh.lock([
      [c * 0.03, 0.5, -1.9 + s * 0.03, 0.05], [c * 0.1, 0.5 + 0.12 * long, -1.97 + s * 0.09, 0.052],
      [c * 0.125, 0.5 + 0.24 * long, -2.02 + s * 0.1, 0.034], [c * 0.1, 0.5 + 0.38 * long, -2.07 + s * 0.06, 0.004],
    ], open ? [c, 0.2, s] : [0, 0, 1], { alone: true, k: 0.012, flat: 0.6 })
  }
  carving.piece(280, ['tail.4']).sculpt('glow', flesh.field, uniform([-0.2, 0.34, -2.2], [0.2, 1.02, -1.7], 0.0145), (p) => {
    const t = clamp((p[1] - 0.46) / 0.42 + (noise(p[0] * 26, p[1] * 9, p[2] * 26) - 0.5) * 0.5)
    return t < 0.4 ? mix(FIRE[0], FIRE[1], t / 0.4) : mix(FIRE[1], FIRE[2], (t - 0.4) / 0.6)
  })
}

export function cub(bones) {
  const carving = new Carving()
  const [bare, body, hull, spikes] = [new Flesh(), new Flesh(), new Flesh(0.1), new Flesh(0.01)]
  for (const flesh of [bare, body]) {
    trunk(flesh)
    limbs(flesh)
    tail(flesh)
  }
  head(body)
  armour(body, bare.field, spikes)
  trunk(hull)
  hull.egg([0.2, 0.84, -0.42], [0.15, 0.25, 0.24], { k: 0.12 })
  const skin = body.field
  carving.piece(3880).sculpt('plain', skin, [
    [-0.46, 0.0175, 0.46], [-0.02, 0.0175, 1.42, 0.0145, 2.1], [-1.9, 0.0175, 0.8, 0.0145, 1.5],
  ], (p, n) => {
    const [x, y, z] = p
    const { tag, seed, along } = body.owner(p)
    const t = clamp(along)
    if (tag === 'horn') return mix(mix(hex(0x8a5a4c), IVORY(p, n), smooth(0, 0.25, t)), mix(hex(0xe0633c), CREAM, smooth(0.85, 1, t)), smooth(0.35, 0.8, t))
    if (tag === 'plate') {
      const c = mix(IVORY(p, n), CREAM, 0.35 * seed)
      const back = smooth(-0.75, -1.5, z)
      return mix(mix(mul(c, 0.62 + 0.5 * smooth(0, 0.6, t)), CREAM, 0.45 * smooth(0.75, 1, t)), RED(p, n), 0.7 * back + 0.3 * smooth(0.55, 0.42, y) * smooth(-0.8, -0.6, z))
    }
    if (tag === 'muzzle' || (y > 1.52 && z > 0.72)) return mix(IVORY(p, n), hex(0xc77a5e), 0.55 * smooth(1.28, 1.42, z))
    // Under the chin, the breast and the belly there are bands.
    const under = smooth(0.1, -0.55, n[1] - 0.6 * n[2] * smooth(0.3, 0.45, z)) * smooth(0.21, 0.13, Math.abs(x)) * smooth(-0.6, -0.45, z)
    const band = Math.abs(((z * 0.5 + y) * 11) % 1)
    let c = mix(HIDE(p, n), mul(BELLY(p, n), 1 - 0.35 * smooth(0.16, 0.05, Math.abs(band - 0.5))), under)
    c = mix(c, RED(p, n), 0.92 * smooth(0.42, 0.18, y) * smooth(-1.0, -0.85, z))
    return mix(c, RED(p, n), 0.75 * smooth(-1.0, -1.6, z))
  })
  carving.piece(420, ['neck.1', 'neck.2', 'chest', 'hips', 'tail.1', 'tail.2', 'tail.3', 'tail.4', 'spine', 'fore.1.L', 'fore.1.R', 'fore.2.L', 'fore.2.R'])
    .sculpt('plain', spikes.field, uniform([-0.42, 0.42, -1.62], [0.42, 1.92, 0.74], 0.016), (p, n) => {
      const { along } = spikes.owner(p)
      return mix(mix(hex(0x6e1a22), RED(p, n), smooth(0.05, 0.4, along)), CREAM, 0.85 * smooth(0.62, 1, along))
    })

  const jaw = new Flesh(0.03)
  jaw.limb([[0, 1.5, 0.9, 0.12], [0, 1.465, 1.12, 0.1], [0, 1.47, 1.29, 0.066]])
  jaw.limb([[0, 1.4, 1.2, 0.03], [0, 1.35, 1.22, 0.004]], { tag: 'horn' })
  carving.piece(150, ['jaw']).sculpt('plain', jaw.field, uniform([-0.15, 1.32, 0.76], [0.15, 1.64, 1.38], 0.0135), (p, n) => (p[1] > 1.53 ? hex(0x7c2430) : BELLY(p, n)))

  const face = carving.piece(330, ['head'])
  for (const side of [-1, 1]) {
    const eye = onto(skin, [side * 0.2, 1.7, 1.14], [side * -0.35, 1, 0], -0.012)
    face.dome('eye', eye, 0.056, 0.036, (r) => {
      return r > 0.88 ? hex(0x3a1a1c) : mix(hex(0xffd35c), hex(0xe86a1c), smooth(0.2, 0.9, r))
    }, { sides: 12, rows: 4 })
    face.dome('eye', { ...eye, o: add(eye.o, eye.z, 0.008) }, 0.013, 0.033, () => PITCH, { sides: 6, rows: 3, tall: 2.9 })
    for (const [x, z, long] of [[0.052, 1.36, 0.07], [0.088, 1.26, 0.09], [0.1, 1.16, 0.055]]) {
      face.loft('plain', [[0, 0.018], [0.5, 0.013], [1, 0.002]].map(([t, r]) => [0, 1, 2, 3].map((i) =>
        [side * x + Math.cos(i * 1.571) * r, 1.5 - t * long, z + Math.sin(i * 1.571) * r])), () => CREAM)
    }
  }
  // Ears: a fan of skin on each side.
  for (const [side, name] of [[1, 'L'], [-1, 'R']]) {
    const fan = new Flesh(0.012)
    for (const [dy, long] of [[0.12, 0.28], [0.02, 0.34], [-0.09, 0.27]]) {
      fan.lock([[side * 0.16, 1.63, 0.74, 0.03], [side * (0.16 + long * 0.5), 1.64 + dy * 0.6, 0.65, 0.06], [side * (0.16 + long), 1.65 + dy * 1.5, 0.52, 0.006]], [0, 0.35, 1], { alone: true, k: 0.02, flat: 0.32 })
    }
    const [a, b] = [side * 0.12, side * 0.53].sort((x, y) => x - y)
    carving.piece(90, [`ear.${name}`]).sculpt('plain', fan.field, uniform([a, 1.45, 0.46], [b, 1.9, 0.82], 0.0135), (p, n) => mix(RED(p, n), hex(0xf09a58), 0.6 * smooth(0.7, 1, fan.owner(p).along)))
  }
  flame(carving)
  wings(carving, bones)

  const { lies } = cloth(carving, {
    body: hull.field, under: bare.field, from: -0.5, to: 0.3, reach: [0.52, 0.52, 1.36], tongue: 0.2, deep: 0.09, triangles: 700, trim: 400,
    hem: (z) => 0.72 + 0.08 * smooth(0, 0.3, z) + 0.05 * smooth(-0.3, -0.5, z),
  })
  saddle(carving, { body: lies, seat: [1.285, 0.06], wide: 0.18, long: 0.13, flap: 0.78, belly: bare.field })
  const straps = carving.piece(300)
  for (const side of [-1, 1]) {
    strap(straps, 'leather', bare.field, [[side * 0.02, 0.9, 0.66], [side * 0.22, 0.93, 0.54], [side * 0.36, 0.98, 0.36], [side * 0.36, 1.0, 0.18]], 0.038, 0.016, LEATHER, { rows: 11, off: 0.045 })
    buckle(straps, onto(bare.field, [side * 0.3, 0.95, 0.46], [0, 1, 0], 0.064), 0.044, 0.048, 0.012, BRONZE)
  }
  straps.dome('metal', onto(bare.field, [0, 0.9, 0.7], [0, 1, 0], 0.05), 0.075, 0.04, (r, a) => (r > 0.7 ? BRONZE([r, a, 0]) : IRON([r, a, 1])), { sides: 12, rows: 4 })
  return carving.group('cub', finish)
}
