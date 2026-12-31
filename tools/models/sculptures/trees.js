/**
 * The other trees, by the hand that made the maple (`../maple.js`): trunks of wound cords,
 * roots that hold stones, a few large leaves. They are told apart by their outline: the
 * birch is tall and golden, the pine a pile of heavy boughs, the dead ones claws.
 */
import { Statue, clamp, dice, dot, egg, melt, mix, mul, noise, place, smooth } from '../sculpt.js'
import { stone } from '../stone.js'
import { LEAF, Leaves, UP, V, chain, clump, coat, model, ramp, rosette, room, splinters, stops, thicket, timber } from './growth.js'
import { tuft } from './plants.js'

const BARK = stops([0, 0x1c1019], [0.35, 0x3d2630], [0.7, 0x6d4a4c], [1, 0xb07d68])
const RUST = stops([0, 0x1e0f16], [0.35, 0x4a2628], [0.7, 0x86503c], [1, 0xc88a5c])
const GREY = stops([0, 0x1a131d], [0.3, 0x3c3040], [0.6, 0x6c5a62], [0.85, 0xa48a82], [1, 0xd4b89c])
const PALE = stops([0, 0x3a2c38], [0.3, 0x85747a], [0.6, 0xcabbb0], [0.85, 0xf0e2ca], [1, 0xfff4dc])
const HEART = stops([0, 0x5a3224], [0.4, 0xa8683c], [0.75, 0xe0a562], [1, 0xffd596])
const AMBER = stops([0, 0x4a2014], [0.22, 0x8a4216], [0.42, 0xc4741e], [0.62, 0xe8a02c], [0.82, 0xfac648], [1, 0xffe88a])
const RUSTY = stops([0, 0x4a2014], [0.4, 0xb8501e], [0.8, 0xee8434], [1, 0xffb05a])
const PINE = stops([0, 0x0c141e], [0.22, 0x122a32], [0.42, 0x1d4642], [0.62, 0x3a6a48], [0.82, 0x7c9450], [1, 0xc6bd68])

const { sign } = Math
const lerp = (a, b, t) => a + (b - a) * t

function dicer(seed) {
  const random = dice(seed * 7919 + 13)
  for (let i = 0; i < 5; i++) random()
  return random
}

// ---------------------------------------------------------------- birches

const BIRCHES = [
  {
    trunk: [V(-0.06, 0.05, 0), V(-0.12, 0.7, 0.03), V(0.02, 1.4, 0.02), V(0.05, 2.05, 0), V(-0.05, 2.6, 0.02)],
    twist: 1.5,
    cords: [
      { to: 0.4, thick: 0.1, root: 0.46, branch: [[0.18, 2.75, 0.05], [0.38, 2.95, 0.08], [0.55, 3.0, 0.1]] },
      { to: 2.5, thick: 0.105, root: 0.5, branch: [[-0.1, 3.0, 0.02], [0.0, 3.5, 0.02], [0.02, 3.95, 0]] },
      { to: 4.4, thick: 0.095, root: 0.48, branch: [[-0.24, 2.75, -0.1], [-0.42, 2.95, -0.14], [-0.52, 3.1, -0.12]] },
    ],
    clumps: [
      { at: [0.02, 4.0, 0], r: 0.36, from: 1 }, { at: [0.36, 3.5, 0.18], r: 0.35, from: 1 }, { at: [-0.4, 3.45, 0.12], r: 0.36, from: 1 }, { at: [-0.02, 3.4, -0.42], r: 0.34, from: 1 },
      { at: [0.72, 2.95, 0.0], r: 0.35, from: 0 }, { at: [0.3, 2.75, 0.56], r: 0.35, from: 0 }, { at: [-0.72, 2.85, -0.12], r: 0.35, from: 2 }, { at: [-0.34, 2.62, 0.52], r: 0.34, from: 2 },
      { at: [0.34, 2.75, -0.58], r: 0.33, from: 0 }, { at: [-0.36, 2.55, -0.6], r: 0.33, from: 2 }, { at: [0.62, 2.2, 0.3], r: 0.28, from: 0 },
    ],
    stones: [[0.2, 0.24, 0.1], [-0.3, 0.16, 0.08]],
  },
  {
    trunk: [V(0.05, 0.05, 0), V(0.14, 0.62, 0), V(0.06, 1.25, 0.04), V(0.06, 1.85, 0.02), V(0.16, 2.4, 0)],
    twist: -1.4,
    cords: [
      { to: 0.2, thick: 0.1, root: 0.48, branch: [[0.36, 2.6, 0.02], [0.52, 2.85, 0], [0.62, 3.05, 0]] },
      { to: 2.3, thick: 0.105, root: 0.5, branch: [[0.12, 2.85, 0.04], [0.1, 3.4, 0.03], [0.12, 3.9, 0]] },
      { to: 3.9, thick: 0.1, root: 0.46, branch: [[-0.1, 2.5, -0.05], [-0.34, 2.68, 0.02], [-0.5, 2.75, 0.1]] },
    ],
    clumps: [
      { at: [0.12, 3.95, 0], r: 0.37, from: 1 }, { at: [0.5, 3.45, -0.12], r: 0.35, from: 1 }, { at: [-0.26, 3.4, -0.16], r: 0.35, from: 1 }, { at: [0.12, 3.35, 0.42], r: 0.36, from: 1 },
      { at: [0.84, 2.95, 0.18], r: 0.34, from: 0 }, { at: [0.5, 2.72, 0.58], r: 0.32, from: 0 }, { at: [0.46, 2.85, -0.58], r: 0.34, from: 0 },
      { at: [-0.7, 2.7, 0.12], r: 0.36, from: 2 }, { at: [-0.26, 2.75, 0.56], r: 0.33, from: 2 }, { at: [-0.3, 2.7, -0.58], r: 0.34, from: 2 }, { at: [-0.62, 2.12, -0.2], r: 0.27, from: 2 },
    ],
    stones: [[-0.16, 0.26, 0.1], [0.34, 0.12, 0.08]],
  },
]

/** A strip of bark that comes off: it follows the trunk, then curls away from it. */
function peel(bags, random, { at, r, angle, tall }) {
  const [columns, rows] = [4, 2]
  const turn = random() < 0.5 ? 1 : -1
  for (const [layer, colors] of [[0.004, PALE], [-0.004, HEART]]) {
    const [points, normals, tints, faces] = [[], [], [], []]
    for (let i = 0; i <= columns; i++) for (let j = 0; j <= rows; j++) {
      const u = i / columns
      const v = j / rows - 0.5
      // Farther from the trunk along the strip, and more at its lower end.
      const off = r + layer + 0.006 + 0.75 * r * Math.sin(u * 2.2) * u * (1.1 - v)
      const a = angle + turn * u * 1.7
      const y = at.y + v * tall * (1 - 0.7 * u * u) - 0.09 * u * u
      points.push([at.x + Math.cos(a) * off, y, at.z + Math.sin(a) * off])
      const out = sign(layer)
      normals.push([Math.cos(a - turn * 0.6 * u) * out, 0.25 * out, Math.sin(a - turn * 0.6 * u) * out])
      tints.push(ramp(colors, clamp((layer > 0 ? 0.72 : 0.62) + 0.2 * v + 0.1 * u)))
      if (i < columns && j < rows) {
        const q = i * (rows + 1) + j
        faces.push([q, q + 1, q + rows + 2], [q, q + rows + 2, q + rows + 1])
      }
    }
    bags.put('strips', points, normals, tints, faces)
  }
}

export function birch(form) {
  const random = dicer(form + 20)
  const { clumps: list, stones, ...rest } = BIRCHES[form - 1]
  const clumps = list.map(({ at, r, from }) => ({ at: V(...at).add(V(random(-0.05, 0.05), random(-0.05, 0.05), random(-0.05, 0.05))), r: r * random(0.95, 1.08), from }))
  const statue = new Statue()
  const { chains } = timber(random, { ...rest, clumps, off: [0.085, 0.06], vines: 0, core: 0.1, thin: 0.5, soft: 0.06, arch: 0.8 })
  const whole = thicket(chains)
  // The black marks: short, lying around the trunk, each cut a little into it.
  const marks = Array.from({ length: 20 }, (_, i) => {
    const y = 0.32 + i * 0.125 + random(-0.04, 0.04)
    return { y, angle: i * 2.39996 + random(-0.4, 0.4), long: random(0.45, 0.95), high: random(0.018, 0.034) }
  })
  const middle = chain(rest.trunk, () => 0, 1).curve
  const heart = (y) => middle.getPoint(clamp((y - 0.05) / (rest.trunk.at(-1).y - 0.05)))
  const spots = marks.map((one) => ({ ...one, at: heart(one.y) }))
  const mark = (x, y, z) => {
    let most = 0
    for (const { at, y: high, angle, long, high: half } of spots) {
      const dy = Math.abs(y - high) / half
      if (dy > 1.4) continue
      let turn = Math.abs(Math.atan2(z - at.z, x - at.x) - angle) % (Math.PI * 2)
      turn = Math.min(turn, Math.PI * 2 - turn) / long
      most = Math.max(most, smooth(1.15, 0.75, Math.hypot(dy, turn)))
    }
    return most
  }
  const field = (x, y, z) => {
    const d = whole(x, y, z)
    return d > 0.04 ? d : d + 0.014 * mark(x, y, z)
  }
  const pale = coat(whole, PALE, { base: 0.62, up: 0.16, deep: 0.5, brush: [7, 13, 7], foot: 0.1 })
  const dark = coat(whole, BARK, { base: 0.5, brush: [12, 5, 12] })
  statue.sculpt('wood', field, room(chains, 0.018), (p, n) => {
    // The foot and the thin boughs have dark bark.
    const old = Math.max(smooth(0.42, 0.12, p[1] + 0.25 * (noise(p[0] * 9, p[1] * 3, p[2] * 9) - 0.5)), smooth(2.5, 3.1, p[1]) * 0.7)
    return mix(pale(p, n), dark(p, n), Math.max(old, mark(...p) * 0.92))
  })
  for (const [x, z, r] of stones) stone(statue, random, x, z, r)
  for (const [y, angle, tall] of [[0.72, 0.9, 0.24], [1.1, 3.2, 0.2], [1.42, 0.3, 0.26], [1.8, 2.0, 0.2], [2.1, 4.9, 0.2]]) peel(statue, random, { at: heart(y), r: 0.165 - 0.012 * y, angle: angle + form, tall })
  const { strips, ...bags } = statue.bags

  const leaves = new Leaves()
  const look = { leaf: LEAF.oval, colors: AMBER, gold: RUSTY, wide: 1, size: 1.12, ring: 9, heart: 5, around: 3, tall: 4.1, tone: 0.72 }
  for (const one of clumps) clump(leaves, random, clumps, one, look)
  for (const [x, z] of [[0.24, -0.2], [-0.22, 0.24]]) tuft(leaves, random, { at: V(x, 0, z), size: 0.24, blades: 6 })
  return model(`birch-${form}`, { ...bags, leaves, strips })
}

// ---------------------------------------------------------------- pines

const PINES = [
  {
    trunk: [V(0, 0.05, 0), V(0.07, 0.8, 0.02), V(-0.04, 1.8, 0), V(0.03, 3.2, 0), V(0, 5.0, 0)],
    /** Rows of boughs from the lowest: how high, how long, how many. */
    rows: [[1.62, 1.42, 8], [2.2, 1.3, 7], [2.68, 1.14, 7], [3.14, 0.98, 6], [3.58, 0.82, 6], [4.0, 0.66, 5], [4.4, 0.5, 5], [4.75, 0.35, 5]],
    tall: 5.45,
    stones: [[0.24, 0.32, 0.13], [-0.36, 0.2, 0.1], [0.2, -0.36, 0.1]],
  },
  {
    trunk: [V(0.06, 0.05, 0), V(-0.05, 0.8, 0), V(0.06, 1.8, 0.03), V(-0.08, 3.2, 0), V(-0.12, 4.9, 0)],
    rows: [[1.9, 1.2, 6], [2.42, 1.12, 6], [2.92, 0.98, 6], [3.4, 0.82, 6], [3.86, 0.64, 5], [4.28, 0.48, 5], [4.65, 0.34, 5]],
    tall: 5.3,
    stones: [[-0.26, 0.3, 0.13], [0.34, 0.22, 0.09]],
    // Two boughs that broke, bare.
    stubs: [[1.3, 0.6], [1.05, 3.9]],
  },
]

/**
 * The needles of a bough, in thick blades along both sides of it: a dark layer that hangs,
 * one that opens, and a lighter one over them.
 */
function bough(leaves, random, { from, way, long, tone, droop }) {
  const side = V(0, 0, 0).crossVectors(way, UP).normalize()
  const spine = (t) => from.clone().addScaledVector(way, long * t).addScaledVector(UP, long * (0.2 * Math.sin(t * Math.PI * 0.8) - droop * t * t))
  const pairs = long > 0.8 ? 4 : 3
  for (const { count, high, rise, fall, light, wide, size } of [
    { count: 2, high: -0.03, rise: -0.5, fall: 1.25, light: -0.26, wide: 1.9, size: 0.9 },
    { count: pairs, high: 0, rise: 0.08, fall: 0.8, light: -0.1, wide: 1.5, size: 1 },
    { count: pairs - 1, high: 0.055, rise: 0.36, fall: 0.62, light: 0.08, wide: 1.45, size: 0.88 },
  ]) {
    for (let i = 0; i < count; i++) {
      const t = lerp(0.12, 0.84, (i + (light > 0 ? 0.4 : 0)) / Math.max(count - 1, 1))
      const at = spine(Math.min(t, 0.92))
      at.y += high * (0.6 + long * 0.4)
      for (const hand of [1, -1]) {
        const open = lerp(1.05, 0.5, t) * (light > 0 ? 0.78 : 1) + random(-0.1, 0.1)
        const out = way.clone().multiplyScalar(Math.cos(open)).addScaledVector(side, Math.sin(open) * hand)
        leaves.add({
          at, way: out, leaf: LEAF.needle, rise, fall: fall + droop * 0.5 + random(-0.1, 0.15),
          long: (0.2 + long * 0.36) * (1 - 0.28 * t) * size * random(0.88, 1.12), wide,
          tone: tone + light + 0.12 * t + random(-0.07, 0.07), root: 0.28, tip: 0.3, vein: -0.05, colors: PINE, spread: 0.35, dome: UP,
        })
      }
    }
  }
  const [near, end] = [spine(0.8), spine(1)]
  for (const [at, size, light] of [[near, 0.4, 0.06], [near.clone().addScaledVector(UP, 0.05), 0.3, 0.2]]) {
    leaves.add({ at, way: end.clone().sub(spine(0.7)).setY(0).normalize(), leaf: LEAF.needle, rise: 0.05, fall: 0.6, long: 0.12 + long * size, wide: 1.4, tone: tone + light, root: 0.2, tip: 0.22, vein: -0.05, colors: PINE, spread: 0.35 })
  }
}

export function pine(form) {
  const random = dicer(form + 40)
  const { trunk, rows, tall, stones, stubs = [] } = PINES[form - 1]
  const statue = new Statue()
  const curve = chain(trunk, () => 0, 1).curve
  const heart = (y) => {
    let t = clamp(y / trunk.at(-1).y)
    for (let i = 0; i < 4; i++) t = clamp(t + (y - curve.getPoint(t).y) / trunk.at(-1).y)
    return curve.getPoint(t)
  }
  // The cords go up to where the needles begin to hide them.
  const low = [0.05, 0.5, 0.95, 1.4, 1.85, 2.2].map(heart)
  const { chains } = timber(random, {
    trunk: low, twist: form === 1 ? 2.4 : -2.4, off: [0.15, 0.09], vines: 3, vine: 0.045, core: 0.13, soft: 0.025, thin: 0.5,
    cords: [0.3, 1.5, 2.8, 4.1, 5.3].map((to) => ({ to, thick: random(0.085, 0.105), root: random(0.5, 0.64), branch: [2.5, 2.9, 3.4].map((y) => heart(y).add(V(Math.cos(to) * 0.03, 0, Math.sin(to) * 0.03)).toArray()) })),
  })
  chains.push(chain([3.2, 4, 4.8, tall - 0.2].map(heart), (t) => lerp(0.085, 0.02, t), 8))
  for (const [y, angle] of stubs) {
    const at = heart(y)
    const way = V(Math.cos(angle), 0.35, Math.sin(angle)).normalize()
    const end = at.clone().addScaledVector(way, 0.42)
    chains.push(chain([at, at.clone().addScaledVector(way, 0.2).setY(at.y + 0.04), end], (t) => lerp(0.075, 0.048, t), 5), ...splinters(random, end, way, 0.048))
  }
  const field = thicket(chains)
  statue.sculpt('wood', field, [
    [-0.75, 0.022, 0.75], [-0.06, 0.022, 1.9, 0.034, tall], [-0.75, 0.022, 0.75],
  ], coat(field, RUST, { base: 0.54, deep: 0.62, brush: [16, 5, 16] }))
  for (const [x, z, r] of stones) stone(statue, random, x, z, r)

  const leaves = new Leaves()
  rows.forEach(([y, long, many], row) => {
    const spin = row * 0.43 + random(-0.1, 0.1)
    for (let i = 0; i < many; i++) {
      const angle = spin + ((i + random(-0.16, 0.16)) / many) * Math.PI * 2
      const from = heart(y + random(-0.08, 0.08))
      bough(leaves, random, { from, way: V(Math.cos(angle), 0, Math.sin(angle)), long: long * random(0.74, 0.9), tone: 0.42 + 0.14 * (row / rows.length), droop: lerp(0.36, 0.56, row / rows.length) })
    }
  })
  // The top: blades that hang close to it, the last ones straight up.
  const top = heart(tall - 0.4)
  for (let i = 0; i < 14; i++) {
    const angle = i * 2.39996
    const isTip = i > 9
    leaves.add({
      at: top.clone().setY(top.y + (isTip ? 0.05 : -0.22 + i * 0.045)), way: V(Math.cos(angle), 0, Math.sin(angle)), leaf: LEAF.needle, dome: V(-0.3, 1, 0.4).normalize(), spread: 0.7,
      rise: isTip ? 1.2 : 0.3, fall: isTip ? -1.35 : 1.1, long: isTip ? 0.36 : 0.34 - i * 0.012, wide: 1.5, tone: 0.5 + i * 0.012, root: 0.24, tip: 0.3, vein: -0.05, colors: PINE,
    })
  }
  return model(`pine-${form}`, { ...statue.bags, leaves })
}

// ---------------------------------------------------------------- dead trees

const DEAD = [
  {
    trunk: [V(-0.04, 0.05, 0), V(-0.14, 0.5, 0.04), V(0.06, 1.0, 0.02), V(0.1, 1.45, -0.03), V(0.02, 1.8, 0)],
    twist: 3.4,
    cords: [
      { to: 3.3, thick: 0.13, root: 0.62, branch: [[-0.34, 1.98, 0.08], [-0.62, 2.12, 0.14], [-0.66, 2.5, 0.08], [-0.92, 2.86, 0.14]] },
      { to: 1.9, thick: 0.11, root: 0.56, branch: [[-0.02, 2.0, 0.26], [0.1, 2.2, 0.42], [0.0, 2.5, 0.46]] },
      { to: 0.5, thick: 0.12, root: 0.62, branch: [[0.4, 1.95, 0.04], [0.62, 2.2, -0.06], [0.6, 2.5, -0.04], [0.86, 2.82, -0.16]] },
      { to: -0.7, thick: 0.14, root: 0.58, branch: [[0.08, 2.2, -0.08], [0.24, 2.65, -0.05], [0.08, 3.05, 0.04], [0.2, 3.4, 0.06]] },
      { to: -1.9, thick: 0.105, root: 0.55, branch: [[-0.08, 2.0, -0.26], [-0.22, 2.2, -0.4], [-0.2, 2.42, -0.44]] },
    ],
    twigs: [[0, 0.86, [-0.3, 0.05, -0.3]], [2, 0.88, [0.3, 0.1, 0.24]], [3, 0.88, [-0.34, 0.24, -0.08]], [3, 0.95, [0.24, 0.12, -0.1]], [0, 0.95, [0.08, 0.3, 0.1]]],
    hole: [1.02, 0.85],
    stones: [[0.26, 0.38, 0.13], [-0.4, 0.26, 0.11], [0.1, -0.42, 0.1]],
  },
  {
    trunk: [V(0.06, 0.05, 0), V(0.18, 0.48, -0.03), V(0.02, 0.92, 0.02), V(-0.12, 1.3, 0.02), V(-0.12, 1.6, 0)],
    twist: -3.0,
    cords: [
      { to: 0.1, thick: 0.13, root: 0.62, branch: [[0.26, 1.78, 0.05], [0.5, 2.0, 0.08], [0.5, 2.4, 0.12], [0.76, 2.82, 0.08]] },
      { to: 2.9, thick: 0.12, root: 0.6, branch: [[-0.44, 1.72, 0.1], [-0.72, 1.86, 0.2], [-0.8, 2.15, 0.26], [-0.98, 2.4, 0.3]] },
      { to: 4.0, thick: 0.145, root: 0.6, branch: [[-0.26, 2.0, -0.05], [-0.36, 2.45, -0.06], [-0.2, 2.85, 0], [-0.42, 3.3, 0.02]] },
      { to: 5.2, thick: 0.105, root: 0.55, branch: [[0.0, 1.82, -0.28], [0.12, 2.0, -0.42], [0.06, 2.25, -0.46]] },
      { to: 1.4, thick: 0.105, root: 0.56, branch: [[-0.05, 1.8, 0.28], [0.04, 1.95, 0.45], [0.0, 2.2, 0.52]] },
    ],
    twigs: [[0, 0.88, [0.28, 0.04, 0.26]], [1, 0.9, [-0.08, 0.34, -0.12]], [2, 0.86, [0.34, 0.24, 0.04]], [2, 0.94, [-0.28, 0.16, 0.1]], [0, 0.95, [-0.1, 0.28, -0.08]]],
    hole: [0.95, 0.7],
    stones: [[-0.22, 0.4, 0.13], [0.44, 0.24, 0.11], [-0.3, -0.3, 0.1]],
  },
]

export function deadTree(form) {
  const random = dicer(form + 60)
  const { twigs, hole, stones, ...rest } = DEAD[form - 1]
  const statue = new Statue()
  const { cords, chains } = timber(random, { ...rest, off: [0.2, 0.14], vines: 4, vine: 0.055, thin: 0.42, soft: 0.02 })
  const breaks = []
  const snap = ({ curve }, thick) => {
    const [end, way] = [curve.getPoint(1), curve.getTangent(1)]
    breaks.push([end, thick])
    chains.push(...splinters(random, end, way, thick))
  }
  cords.forEach((cord, i) => snap(cord, rest.cords[i].thick * 0.42))
  for (const [cord, t, [x, y, z]] of twigs) {
    const at = cords[cord].curve.getPoint(t)
    const twig = chain([at, at.clone().add(V(x * 0.5, y * 0.2, z * 0.5)), at.clone().add(V(x * 0.8, y * 0.8, z * 0.9)), at.clone().add(V(x, y * 1.5, z))], (s) => lerp(0.042, 0.016, s), 8, 0.05)
    chains.push(twig)
  }
  const whole = thicket(chains)
  // A hole where an owl could live, with a thick lip.
  const [high, angle] = hole
  const trunk = chain(rest.trunk, () => 0, 1).curve
  let spot = trunk.getPoint(0)
  for (let t = 0; t < 1; t += 0.02) if (Math.abs(trunk.getPoint(t).y - high) < Math.abs(spot.y - high)) spot = trunk.getPoint(t)
  const out = [Math.sin(angle), 0.1, Math.cos(angle)]
  const mouth = place(spot.clone().add(V(...mul(out, 0.24))).toArray(), out)
  const inner = egg([0, 0, 0], [0.085, 0.15, 0.17])
  const local = (x, y, z) => {
    const p = [x - mouth.o[0], y - mouth.o[1], z - mouth.o[2]]
    return [dot(p, mouth.x), dot(p, mouth.y), dot(p, mouth.z)]
  }
  const field = (x, y, z) => {
    const d = whole(x, y, z)
    if (d > 0.15) return d
    const p = local(x, y, z)
    if (Math.abs(p[1]) > 0.4 || Math.abs(p[0]) > 0.3 || p[2] < -0.3) return d
    const cut = inner(...p)
    const lip = Math.max(Math.abs(cut) - 0.045, Math.abs(p[2] + 0.06) - 0.09)
    return -melt(-melt(d, lip, 0.09), cut, 0.02)
  }
  const bark = coat(field, GREY, { base: 0.54, up: 0.22, deep: 0.62, worn: 0.32, brush: [16, 5, 16] })
  const fresh = coat(field, HEART, { base: 0.6, brush: [30, 6, 30] })
  statue.sculpt('wood', field, room(chains, 0.0185), (p, n) => {
    let raw = 0
    for (const [end, thick] of breaks) raw = Math.max(raw, smooth(thick * 1.7, thick * 0.6, Math.hypot(p[0] - end.x, p[1] - end.y, p[2] - end.z) - thick))
    const deep = smooth(0.02, -0.03, inner(...local(...p)))
    return mul(mix(bark(p, n), fresh(p, n), raw * 0.75), 1 - 0.8 * deep)
  })
  for (const [x, z, r] of stones) stone(statue, random, x, z, r)
  const leaves = new Leaves()
  for (const [x, z] of [[0.42, 0.12], [-0.2, 0.44], [-0.2, -0.42]]) tuft(leaves, random, { at: V(x, 0, z), size: 0.26, blades: 7 })
  return model(`dead-tree-${form}`, { ...statue.bags, leaves })
}

// ---------------------------------------------------------------- the stump

export function stump() {
  const random = dicer(80)
  const statue = new Statue()
  const cords = Array.from({ length: 9 }, (_, i) => {
    const angle = (i / 9) * Math.PI * 2 + random(-0.1, 0.1)
    const [x, z] = [Math.cos(angle), Math.sin(angle)]
    const far = 0.24 + random(-0.015, 0.02)
    const root = i % 2 ? random(0.3, 0.36) : random(0.46, 0.54)
    const turn = 0.35
    const bent = [Math.cos(angle + turn), Math.sin(angle + turn)]
    return chain([V(bent[0] * root, -0.05, bent[1] * root), V(x * (root + far) * 0.55, 0.1, z * (root + far) * 0.55), V(x * far, 0.26, z * far), V(x * far * 0.98, 0.5, z * far * 0.98), V(x * far, 0.72, z * far)],
      (t) => lerp(0.05, 0.095, smooth(0, 0.4, t)), 12, 0.018)
  })
  const body = thicket([...cords, chain([V(0, -0.05, 0), V(0, 0.8, 0)], () => 0.24, 4, 0.03)])
  // The cut leans to the front, so that its rings are seen.
  const top = (x, y, z) => (y + 0.12 * z - 0.05 * x - 0.5) / 1.01
  // A crack, and the splinters where the last wood tore.
  const split = (x, y, z) => Math.max(Math.abs(x * 0.8 - z * 0.6 + 0.012 * Math.sin((x + z) * 30)) - 0.036 * smooth(0, 0.3, x * 0.6 + z * 0.8), 0.36 - y, 0.03 - x * 0.6 - z * 0.8)
  const torn = thicket([[-0.14, -0.2, 0.17, 0.05], [-0.06, -0.23, 0.24, 0.05], [0.03, -0.24, 0.13, 0.045], [-0.21, -0.13, 0.09, 0.045]]
    .map(([x, z, tall, r]) => chain([V(x, 0.42, z), V(x * 0.96, 0.52 + tall, z * 0.94)], (t) => r * lerp(1, 0.16, t), 4, 0.012)))
  const field = (x, y, z) => {
    const d = body(x, y, z)
    if (d > 0.12) return Math.min(d, torn(x, y, z))
    const whole = -melt(-d, -top(x, y, z), 0.022)
    return melt(-melt(-whole, split(x, y, z), 0.012), torn(x, y, z), 0.015)
  }
  const bark = coat(field, BARK, { base: 0.56, deep: 0.6, brush: [16, 5, 16] })
  const fresh = coat(field, HEART, { base: 0.56, up: 0.16, wide: 0.02, brush: [9, 9, 9], stroke: 0.24 })
  statue.sculpt('wood', field, [[-0.6, 0.0165, 0.6], [-0.05, 0.0165, 0.8], [-0.6, 0.0165, 0.6]], (p, n) => {
    return mix(bark(p, n), fresh(p, n), smooth(-0.03, -0.012, top(...p)) * smooth(0.32, 0.29, Math.hypot(p[0], p[2])))
  })
  // The rings of its years, laid on the cut: painted on so few points they would be lost.
  const sides = 14
  const crack = Math.atan2(0.8, 0.6)
  const years = [[0.018, 0.5], [0.06, 0.72], [0.085, 0.34], [0.12, 0.74], [0.148, 0.38], [0.19, 0.8], [0.215, 0.42], [0.262, 0.85]]
  const [points, colors, faces] = [[], [], []]
  years.forEach(([r, light], row) => {
    for (let k = 0; k <= sides; k++) {
      const open = 0.05 + 0.012 / r
      const angle = crack + open + (k / sides) * (Math.PI * 2 - open * 2)
      const far = r * (1 + 0.1 * Math.sin(angle * 2 + 1) + 0.05 * Math.sin(angle * 5 + row * 0.4))
      const [x, z] = [Math.cos(angle) * far + 0.012, Math.sin(angle) * far - 0.008]
      points.push([x, 0.5 - 0.12 * z + 0.05 * x + 0.006, z])
      colors.push(ramp(HEART, light + 0.12 * (noise(x * 14, 3, z * 14) - 0.5)))
      const q = row * (sides + 1) + k
      if (row + 1 < years.length && k < sides) faces.push([q, q + 1, q + sides + 2], [q, q + sides + 2, q + sides + 1])
    }
  })
  statue.put('strips', points, points.map(() => [0.05, 0.99, 0.12]), colors, faces)
  for (const [x, z, r] of [[0.3, 0.34, 0.09], [-0.38, 0.22, 0.07]]) stone(statue, random, x, z, r)
  const leaves = new Leaves()
  rosette(leaves, random, { at: V(0.36, 0.12, 0.08), dome: V(0.7, 0.8, 0.2).normalize(), tone: 0.56, size: 0.2, ring: 5, heart: 0, leaf: LEAF.maple, colors: stops([0, 0x3c0b20], [0.42, 0xa3192f], [0.82, 0xf44e38], [1, 0xff7a52]) })
  tuft(leaves, random, { at: V(-0.36, 0, 0.36), size: 0.2, blades: 6 })
  return model('stump', { ...statue.bags, leaves })
}
