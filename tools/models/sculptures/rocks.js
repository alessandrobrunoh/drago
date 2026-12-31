/**
 * Rocks, ores and crystals, and what the ancients left: pillars, walls, bones. All are cut
 * with planes and then worn, as `stone.js` does. They stand on y = 0, in metres of the game.
 */
import { ROCK, frame, rocky, together } from '../stone.js'
import { Statue, add, box, clamp, cross, dice, dot, egg, hex, melt, mix, mul, noise, place, ring, smooth, sub, unit, within } from '../sculpt.js'
import { Leaves, V, chain, coat, model, stops, thicket } from './growth.js'
import { tuft } from './plants.js'

const DARK = stops([0, 0x17121f], [0.3, 0x383044], [0.55, 0x5c5162], [0.8, 0x8a7a80], [1, 0xb8a596])
const MARBLE = stops([0, 0x2a2230], [0.28, 0x5d4e5c], [0.55, 0x9a8782], [0.8, 0xc8b39e], [1, 0xf0dcbe])
const BONE = stops([0, 0x2e2028], [0.3, 0x6e5650], [0.55, 0xb09a84], [0.8, 0xdccbaa], [1, 0xf8edd4])
const COPPER = stops([0, 0x3a1418], [0.3, 0x8a3a20], [0.55, 0xd06a30], [0.8, 0xf59a50], [1, 0xffd090])
const IRON = stops([0, 0x20263c], [0.3, 0x58688c], [0.55, 0x94a8cc], [0.8, 0xcadaf0], [1, 0xffffff])
const BRONZE = stops([0, 0x2c1518], [0.3, 0x6e4020], [0.6, 0xb67a36], [1, 0xf2c078])

/** Stones that lie together, sculpted as one. */
function heap(statue, name, random, list, colors, { step = 0.024, by = [0.62, 0.75, 0.62], ...paint } = {}) {
  const field = together(list.map((one) => rocky(random, one)), 0.02)
  statue.sculpt(name, field, frame([0, by[1] - 0.05, 0], by, step), coat(field, colors, { base: 0.56, up: 0.34, worn: 0.45, wide: 0.022, brush: [6, 5, 6], ...paint }))
}

/** Blades that grew at the foot of a rock. */
function grown(random, list) {
  const leaves = new Leaves()
  for (const [x, z, size] of list) tuft(leaves, random, { at: V(x, 0, z), size, blades: 7 })
  return leaves
}

// ---------------------------------------------------------------- boulders

/** The stones, then the tufts at their foot. */
const BOULDERS = [
  [[
    { at: [-0.05, 0.46, -0.06], r: [0.46, 0.8, 0.42], cuts: 11, cracks: 1, lean: [0.1, -0.04] },
    { at: [0.24, 0.17, 0.22], r: [0.27, 0.4, 0.25], cuts: 10 },
    { at: [-0.28, 0.08, 0.28], r: [0.19, 0.22, 0.18], cuts: 9, round: 0.014 },
  ], [[0.02, 0.44, 0.24], [0.46, 0.02, 0.2], [-0.45, 0.05, 0.22]]],
  [[
    { at: [0.13, 0.5, -0.08], r: [0.34, 0.84, 0.34], cuts: 10, cracks: 1, lean: [-0.12, 0.05] },
    { at: [-0.19, 0.28, 0.06], r: [0.31, 0.56, 0.34], cuts: 11, cracks: 1, lean: [0.12, 0] },
    { at: [0.17, 0.12, 0.3], r: [0.24, 0.27, 0.2], cuts: 9 },
  ], [[-0.12, 0.45, 0.24], [0.42, 0.18, 0.22]]],
  [[
    { at: [-0.02, 0.28, 0], r: [0.5, 0.46, 0.47], cuts: 12, cracks: 1 },
    { at: [0.05, 0.8, -0.06], r: [0.39, 0.48, 0.38], cuts: 11, cracks: 1, lean: [0.14, 0.08] },
    { at: [-0.31, 0.08, 0.33], r: [0.19, 0.22, 0.18], cuts: 9, round: 0.014 },
  ], [[0.22, 0.45, 0.24], [-0.48, -0.02, 0.2]]],
]

export function boulder(form) {
  const random = dice(form * 37 + 11)
  const statue = new Statue()
  const [stones, tufts] = BOULDERS[form - 1]
  heap(statue, 'stone', random, stones, ROCK, { step: 0.02 })
  return model(`boulder-${form}`, { ...statue.bags, leaves: grown(random, tufts) })
}

export function rubble() {
  const random = dice(5)
  const statue = new Statue()
  heap(statue, 'stone', random, [
    { at: [-0.1, 0.09, -0.07], r: [0.26, 0.21, 0.23], cuts: 11, round: 0.02 },
    { at: [0.2, 0.07, 0.1], r: [0.19, 0.18, 0.18], cuts: 10, round: 0.02 },
    { at: [-0.16, 0.05, 0.24], r: [0.17, 0.14, 0.15], cuts: 10, round: 0.015 },
    { at: [0.18, 0.05, -0.24], r: [0.15, 0.13, 0.16], cuts: 9, round: 0.015 },
    { at: [0.09, 0.02, 0.33], r: [0.1, 0.09, 0.09], cuts: 9, round: 0.012 },
    { at: [-0.35, 0.02, 0.05], r: [0.09, 0.09, 0.1], cuts: 9, round: 0.012 },
  ], ROCK, { step: 0.014, by: [0.5, 0.25, 0.5], foot: 0.1, wide: 0.02, brush: [10, 8, 10] })
  return model('rubble', statue.bags)
}

export function pebbles() {
  const random = dice(9)
  const statue = new Statue()
  heap(statue, 'stone', random, [
    { at: [-0.1, 0.03, 0.0], r: [0.19, 0.14, 0.16], cuts: 13, round: 0.03 },
    { at: [0.17, 0.025, 0.12], r: [0.14, 0.1, 0.12], cuts: 12, round: 0.025 },
    { at: [0.1, 0.02, -0.19], r: [0.11, 0.08, 0.1], cuts: 11, round: 0.02 },
    { at: [-0.2, 0.01, 0.24], r: [0.08, 0.07, 0.08], cuts: 10, round: 0.015 },
  ], ROCK, { step: 0.013, by: [0.42, 0.2, 0.42], foot: 0.1, base: 0.44, wide: 0.02, brush: [10, 8, 10] })
  return model('pebbles', statue.bags)
}

// ---------------------------------------------------------------- crystals and ores

/**
 * A crystal with flat faces, a point out of the middle and bright edges. It has its own
 * light, so what the sun would do is painted: `tones` go from the darkest to the white.
 */
function shard(statue, name, random, { at, way, r, long, tones, sides = 6 }) {
  const axes = place(at, way, Math.abs(way[1]) > 0.9 ? [0, 0, 1] : [0, 1, 0])
  const sun = unit([-0.35, 0.75, 0.6])
  const to = ([a, b, h]) => add(add(add(at, axes.x, a), axes.y, b), axes.z, h)
  const [spin, tip] = [random(0, 6), [random(-0.25, 0.25) * r, random(-0.25, 0.25) * r, long]]
  // For each edge, how far it is and how high its shoulder.
  const edges = Array.from({ length: sides }, (_, i) => ({ angle: spin + ((i + random(-0.22, 0.22)) / sides) * Math.PI * 2, far: r * random(0.86, 1.08), high: long * random(0.56, 0.76) }))
  const bevel = 0.1
  const corner = (edge, by, low) => {
    const angle = edge.angle + by
    const far = edge.far * (low ? 0.72 : 1)
    return [Math.cos(angle) * far, Math.sin(angle) * far, low ? 0 : edge.high]
  }
  const plate = (corners, light) => {
    const spots = corners.map(to)
    let n = unit(cross(sub(spots[1], spots[0]), sub(spots[2], spots[0])))
    const middle = mul(spots.reduce((a, b) => add(a, b)), 1 / spots.length)
    const axis = add(at, axes.z, dot(sub(middle, at), axes.z))
    if (dot(n, sub(middle, axis)) < 0) n = mul(n, -1)
    const facing = dot(n, sun)
    const colors = corners.map(([, , h]) => ramp3(tones, clamp(0.16 + 0.3 * smooth(-0.5, 0.9, facing) + 0.32 * (h / long) + light)))
    statue.put(name, spots, spots.map(() => n), colors, spots.length === 4 ? [[0, 1, 2], [0, 2, 3]] : [[0, 1, 2]])
  }
  edges.forEach((edge, i) => {
    const next = edges[(i + 1) % sides]
    const [a, b] = [corner(edge, bevel, true), corner(next, -bevel, true)]
    const [c, d] = [corner(next, -bevel, false), corner(edge, bevel, false)]
    plate([a, b, c, d], random(-0.07, 0.07))
    plate([d, c, tip], 0.06 + random(-0.05, 0.09))
    // The edge itself: a thin face that is always bright.
    plate([corner(edge, -bevel, true), a, d, corner(edge, -bevel, false)], 0.26)
    plate([corner(edge, -bevel, false), d, tip], 0.3)
  })
}
const ramp3 = (tones, t) => {
  const at = t * (tones.length - 1)
  const i = Math.min(tones.length - 2, Math.floor(at))
  return mix(tones[i], tones[i + 1], at - i)
}
const VIOLET = [0x2a0f5c, 0x5a22b8, 0x8f48f0, 0xc08cff, 0xf6e6ff].map(hex)
const TEAL = [0x06382f, 0x0a7a64, 0x18c49a, 0x74f2cc, 0xe4fff4].map(hex)

/** `[x, y, z]`, where it leans, its radius and its length. */
const grow = (statue, name, random, list, tones) => {
  for (const [at, [x, z], r, long] of list) shard(statue, name, random, { at, way: unit([x, 1, z]), r, long, tones })
}

export function crystal() {
  const random = dice(21)
  const statue = new Statue()
  heap(statue, 'stone', random, [
    { at: [0, 0.06, 0], r: [0.48, 0.28, 0.46], cuts: 13, cracks: 1 },
    { at: [0.3, 0.08, 0.24], r: [0.22, 0.22, 0.2], cuts: 9 },
    { at: [-0.34, 0.06, 0.16], r: [0.18, 0.2, 0.18], cuts: 9 },
  ], DARK, { step: 0.021, by: [0.6, 0.28, 0.6] })
  grow(statue, 'glow', random, [
    [[0, 0.1, -0.04], [0.04, 0.03], 0.16, 1.4], [[0.14, 0.1, 0.03], [0.48, 0.12], 0.115, 0.86], [[-0.14, 0.1, 0.05], [-0.52, 0.2], 0.11, 0.72],
    [[0.02, 0.1, 0.16], [0.1, 0.62], 0.1, 0.58], [[-0.02, 0.1, -0.18], [-0.2, -0.6], 0.1, 0.66], [[0.26, 0.1, -0.14], [0.8, -0.3], 0.07, 0.42], [[-0.27, 0.1, -0.1], [-0.7, -0.4], 0.07, 0.4],
  ], VIOLET)
  return model('crystal', statue.bags)
}

/** The rock of each ore; `metal` are nuggets, `glow` crystals. */
const ORES = [
  {
    rock: [{ at: [-0.02, 0.26, -0.04], r: [0.47, 0.6, 0.45], cuts: 13, cracks: 2 }, { at: [0.27, 0.1, 0.27], r: [0.22, 0.24, 0.2], cuts: 10 }],
    colors: COPPER,
    metal: [[-0.06, 0.72, -0.06, 0.2], [0.14, 0.62, 0.1, 0.15], [-0.22, 0.52, 0.16, 0.15], [0.02, 0.42, 0.3, 0.14], [0.27, 0.4, -0.06, 0.15], [-0.3, 0.24, -0.02, 0.12], [0.26, 0.24, 0.32, 0.1], [-0.12, 0.16, 0.36, 0.11], [0.12, 0.9, -0.1, 0.11]],
  },
  {
    rock: [{ at: [0.04, 0.3, -0.06], r: [0.45, 0.66, 0.42], cuts: 12, cracks: 2, lean: [-0.1, 0] }, { at: [-0.28, 0.12, 0.25], r: [0.22, 0.28, 0.2], cuts: 10 }],
    colors: IRON,
    metal: [[0.0, 0.84, -0.06, 0.18], [0.2, 0.68, 0.06, 0.16], [-0.18, 0.62, 0.02, 0.15], [0.08, 0.5, 0.26, 0.15], [0.34, 0.4, 0.06, 0.13], [-0.27, 0.3, 0.32, 0.12], [0.02, 0.24, 0.35, 0.11], [-0.34, 0.36, -0.06, 0.12]],
    cuts: 7,
  },
  {
    rock: [{ at: [0, 0.22, -0.02], r: [0.48, 0.5, 0.46], cuts: 13, cracks: 2 }, { at: [0.26, 0.1, -0.27], r: [0.22, 0.24, 0.2], cuts: 10 }],
    glow: [
      [[0, 0.4, -0.05], [0.05, 0], 0.13, 0.72], [[0.15, 0.36, 0], [0.62, 0.1], 0.105, 0.5], [[-0.15, 0.36, 0], [-0.6, 0.15], 0.105, 0.52],
      [[0.02, 0.3, 0.17], [0.05, 0.9], 0.1, 0.42], [[0.2, 0.2, 0.26], [0.7, 0.9], 0.075, 0.3], [[-0.24, 0.2, 0.22], [-0.9, 0.7], 0.07, 0.3], [[0, 0.36, -0.2], [0, -0.7], 0.09, 0.44],
    ],
  },
]

export function ore(tier) {
  const random = dice(tier * 53 + 4)
  const statue = new Statue()
  const { rock, metal = [], colors, cuts = 10, glow = [] } = ORES[tier - 1]
  heap(statue, 'stone', random, rock, DARK, { step: 0.021, by: [0.62, 0.55, 0.62] })
  if (metal.length) {
    const nuggets = metal.map(([x, y, z, r]) => ({ at: [x, y, z], r: [r, r * random(0.85, 1.15), r], cuts, round: r * 0.12, rough: 0.006 }))
    heap(statue, 'metal', random, nuggets, colors, { step: 0.015, base: 0.52, worn: 0.45, up: 0.26, wide: 0.022, by: [0.56, 0.58, 0.56], foot: 0, brush: [14, 14, 14] })
  }
  grow(statue, 'glow', random, glow, TEAL)
  return model(`ore-${tier}`, statue.bags)
}

// ---------------------------------------------------------------- pillars

const meet = (a, b, k) => -melt(-a, -b, k)
/** Between two heights. */
const slice = (low, high) => (x, y) => Math.max(low - y, y - high)
/** What time took away: dents, deeper where the noise says. */
const dented = (field, deep = 0.035, scale = 5) => (x, y, z) => {
  const d = field(x, y, z)
  if (d > 0.12) return d
  return d + deep * smooth(0.56, 0.86, noise(x * scale + 7, y * scale, z * scale + 3)) + 0.01 * (noise(x * 11, y * 11, z * 11) - 0.5)
}
/** A round drum with twelve hollows along it. */
const fluted = (r, low, high, { narrow = 0.04, round = 0.03 } = {}) => (x, y, z) => {
  const long = Math.sqrt(x * x + z * z)
  const side = long - r * (1 - narrow * (y - low)) + 0.03 * Math.abs(Math.sin(Math.atan2(z, x) * 6)) ** 0.8
  return meet(side, Math.max(low - y, y - high), round)
}
const disc = (r, low, high, round = 0.025) => (x, y, z) => meet(Math.sqrt(x * x + z * z) - r, slice(low, high)(x, y), round)
const FOOT = [box([0, 0.08, 0], [0.45, 0.13, 0.45], 0.035), disc(0.405, 0.2, 0.295, 0.05), disc(0.355, 0.29, 0.36, 0.03)]

export function pillar(form) {
  const random = dice(form * 17 + 3)
  const statue = new Statue()
  const parts = [...FOOT]
  if (form === 1) {
    parts.push(fluted(0.315, 0.35, 1.08))
    // The second drum slid a little, and broke.
    const tilt = place([0.05, 1.09, -0.02], [0.02, 0.06, 1], unit([0.07, 1, -0.05]))
    const drum = fluted(0.3, 0, 1)
    parts.push(within(tilt, (x, y, z) => {
      const broken = 0.72 * x - 0.4 * z + y - 0.62 - 0.22 * (noise(x * 6, 2, z * 6) - 0.5)
      return meet(drum(x, y, z), broken / 1.3, 0.02)
    }))
    parts.push(rocky(random, { at: [0.33, 0.26, 0.31], r: [0.17, 0.15, 0.16], cuts: 9, round: 0.02 }), rocky(random, { at: [-0.35, 0.08, 0.39], r: [0.14, 0.2, 0.12], cuts: 9, round: 0.02 }))
  } else {
    parts.push(fluted(0.3, 0.35, 1.76))
    const flare = (x, y, z) => meet((Math.sqrt(x * x + z * z) - 0.28 - 0.14 * smooth(1.68, 1.9, y)) * 0.8, slice(1.68, 1.92)(x, y), 0.02)
    // The slab has a frame cut in its top, and lost a corner.
    const whole = box([0, 2.02, 0], [0.45, 0.115, 0.45], 0.03)
    const slab = (x, y, z) => meet(whole(x, y, z), -Math.max(Math.abs(Math.max(Math.abs(x), Math.abs(z)) - 0.31) - 0.02, 2.108 - y), 0.012)
    const bite = (x, y, z) => (x + 0.5 * y + 0.8 * z - 1.56 + 0.16 * (noise(x * 9, y * 9, z * 9) - 0.5)) / 1.37
    parts.push(flare, (x, y, z) => meet(slab(x, y, z), bite(x, y, z), 0.02))
  }
  const field = dented(together(parts, 0.012))
  statue.sculpt('stone', field, frame([0, 1.07, 0], [0.56, 1.14, 0.56], 0.02), coat(field, MARBLE, { base: 0.54, up: 0.28, worn: 0.4, stroke: 0.22, wide: 0.026, brush: [6, 4, 6] }))
  if (form === 2) {
    const hoops = [0.5, 1.62].map((y) => within({ o: [0, y, 0], x: [1, 0, 0], y: [0, 0, 1], z: [0, 1, 0] }, (x, y, z) => meet(ring(0.29, 0.055)(x, y, z), Math.abs(z) - 0.042, 0.015)))
    const both = together(hoops, 0.01)
    for (const y of [0.5, 1.62]) statue.sculpt('metal', both, frame([0, y, 0], [0.38, 0.09, 0.38], 0.016), coat(both, BRONZE, { up: 0.26, wide: 0.02, dim: 0.2, foot: 0 }))
  }
  return model(`pillar-${form}`, statue.bags)
}

// ---------------------------------------------------------------- the ruined wall

const WALL = { base: 0.5, up: 0.28, worn: 0.42, stroke: 0.24, wide: 0.026, brush: [6, 5, 6] }
/** Heights of the rows of a wall. The arms are lower than the posts. */
const ROWS = [-0.06, 0.54, 1.06, 1.6]
/** Each row has a light of its own. */
const TONES = [[0.86, 0.84, 0.92], [1, 0.97, 0.95], [1.08, 1.03, 0.97], [1, 1, 1]]
const toned = (paint) => (p, n) => {
  const row = ROWS.findIndex((high) => p[1] < high)
  const tone = TONES[(row < 0 ? 3 : Math.max(row - 1, 0))]
  return paint(p, n).map((v, i) => clamp(v * tone[i]))
}

export function ruinPost() {
  const statue = new Statue()
  const rows = [[2, 0.31, 0.01], [-4, 0.292, -0.012], [3, 0.305, 0.008]].map(([turn, half, off], i) => {
    const [low, high] = [ROWS[i] + 0.008, ROWS[i + 1] - 0.008]
    const angle = (turn * Math.PI) / 180
    return within(place([off, (low + high) / 2, -off], [Math.sin(angle), 0, Math.cos(angle)]), box([0, 0, 0], [half, (high - low) / 2, half], 0.035))
  })
  // Half of the last stone.
  const last = box([0, 1.7, 0], [0.29, 0.14, 0.29], 0.03)
  const broken = (x, y, z) => (0.42 * x + y + 0.2 * z - 1.66 - 0.12 * (noise(x * 7, 1, z * 7) - 0.5)) / 1.1
  const parts = [box([0, 0.8, 0], [0.255, 0.8, 0.255], 0.01), ...rows, (x, y, z) => meet(last(x, y, z), broken(x, y, z), 0.02)]
  const field = dented(together(parts, 0.008), 0.035, 4.4)
  statue.sculpt('stone', field, frame([0, 0.9, 0], [0.38, 0.96, 0.38], 0.019), toned(coat(field, MARBLE, WALL)))
  return model('ruin-post', statue.bags)
}

/**
 * From the post to the border of the tile. The next tile has the same arm, turned by half:
 * beyond the border the field is that one, so that the stones go on from one to the other.
 */
export function ruinArm() {
  const statue = new Statue()
  const EDGE = 0.5
  const rows = [
    box([0.5, (ROWS[0] + ROWS[1]) / 2, 0], [0.5, 0.292, 0.27], 0.035),
    // It ends at the border, and shows a joint.
    box([0.29, (ROWS[1] + ROWS[2]) / 2, 0], [0.202, 0.252, 0.25], 0.03),
    box([0.5, (ROWS[2] + ROWS[3]) / 2 - 0.03, 0], [0.5, 0.235, 0.265], 0.035),
  ]
  const whole = together([box([0.5, 0.75, 0], [0.5, 0.72, 0.215], 0.01), ...rows], 0.008)
  const worn = dented(whole, 0.035, 4.4)
  const half = (x, y, z) => mixed(whole(x, y, z), worn(x, y, z), smooth(EDGE, EDGE - 0.09, x))
  const field = (x, y, z) => (x > EDGE ? half(2 * EDGE - x, y, -z) : half(x, y, z))
  statue.sculpt('stone', field, [[0.13, 0.019, EDGE + 0.05], [-0.05, 0.019, 1.66], [-0.34, 0.019, 0.34]],
    toned(coat(field, MARBLE, WALL)))
  const { p } = statue.bags.stone
  for (let i = 0; i < p.length; i += 3) p[i] = Math.min(p[i], EDGE)
  return model('ruin-arm', statue.bags)
}
const mixed = (a, b, t) => a + (b - a) * t

// ---------------------------------------------------------------- bones

/** The skull of a beast with horns, and ribs that come out of the ground. */
export function bones() {
  const random = dice(3)
  const statue = new Statue()
  const thin = (from, to) => (t) => from + (to - from) * t
  const head = place([-0.17, 0.02, 0.14], [0.35, 0, 1])
  const horns = [1, -1].map((side) => chain([V(side * 0.07, 0.15, -0.05), V(side * 0.17, 0.2, -0.07), V(side * 0.25, 0.27, 0), V(side * 0.24, 0.35, 0.08)], thin(0.036, 0.008), 7, 0.02))
  const face = [
    egg([0, 0.11, -0.03], [0.105, 0.095, 0.11]), egg([0, 0.075, 0.12], [0.06, 0.055, 0.11]),
    ...[1, -1].flatMap((side) => [egg([side * 0.075, 0.07, 0.03], [0.035, 0.035, 0.08]), egg([side * 0.06, 0.15, 0.035], [0.045, 0.02, 0.03])]),
    thicket(horns),
  ]
  const holes = [...[1, -1].flatMap((side) => [egg([side * 0.063, 0.108, 0.062], [0.032, 0.034, 0.045]), egg([side * 0.02, 0.1, 0.215], [0.014, 0.022, 0.03])])]
  const [solid, gone] = [together(face, 0.035), together(holes, 0.004)]
  const skull = (x, y, z) => meet(solid(x, y, z), -gone(x, y, z), 0.012)
  const step = 0.012
  statue.sculpt('stone', skull, [[-0.3, step, 0.3], [-0.03, step, 0.4], [-0.18, step, 0.26]], coat(skull, BONE, { base: 0.72, wide: 0.016, dim: 0.6, foot: 0.25, brush: [16, 16, 16] }), head)
  // As in the picture: large, and one after the other.
  const ribs = [0.02, 0.14, 0.26, 0.36].map((x, i) => {
    const size = [0.96, 1.1, 1, 0.74][i]
    const z = -0.24 + random(-0.02, 0.02)
    return chain([V(x - 0.02, -0.05, z), V(x - 0.03, 0.2 * size, z - 0.07), V(x, 0.4 * size, z + 0.05), V(x + 0.05, 0.42 * size, z + 0.2 * size), V(x + 0.08, 0.3 * size, z + 0.34 * size)],
      (t) => 0.043 * (1 - 0.8 * t * t) * (1 + 0.1 * Math.sin(t * 23)), 14, 0.01)
  })
  const cage = thicket(ribs)
  statue.sculpt('stone', cage, [[-0.08, 0.017, 0.52], [-0.04, 0.017, 0.52], [-0.4, 0.017, 0.22]], coat(cage, BONE, { base: 0.72, wide: 0.02, foot: 0.4, brush: [10, 10, 10] }))
  return model('bones', statue.bags)
}
