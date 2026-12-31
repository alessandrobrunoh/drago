/**
 * What people fight for: the tower of the island, the flag of a base, the core of the
 * territory, and the arch that takes to a dungeon. Large parts of the first two have the
 * colour of who holds them.
 */
import { add, cross, dot, mix, noise, smooth, sub, unit } from '../sculpt.js'
import { crooked, door, lantern, pane } from './houses.js'
import { axes, BRONZE, cutIn, DARK, glowing, IRON, LINEN, PALE, PLANK, put, ROPE, SIDE, STONE, TIMBER, tone, Works } from './joiner.js'

const { PI, cos, sin } = Math
const VIOLET = glowing(0x6a28c8, 0xb070ff, 0xf0d8ff)

// ---------------------------------------------------------------- shared pieces

/** A round of uneven stones: `r` is where their middle is. */
function round(works, r, y, tall, deep, count, dye, { light = 0, chips = 4, shift = 0, gap = 0 } = {}) {
  const { random } = works
  const widths = Array.from({ length: count }, () => random(0.75, 1.3))
  const all = widths.reduce((a, b) => a + b)
  let angle = shift
  for (const part of widths) {
    const turn = (part / all) * PI * 2
    const at = angle + turn / 2
    angle += turn
    // Nothing in front of the door.
    if (gap && Math.abs(Math.atan2(sin(at), cos(at))) < gap) continue
    works.chunk([Math.tan(turn / 2) * (r + deep * 0.3) - 0.004, (tall / 2) * random(0.94, 1.03), deep / 2], random() < 0.2 ? PALE : dye, {
      at: put([sin(at) * (r + random(-0.012, 0.022)), y + tall / 2, cos(at) * r], [random(-2, 2), (at * 180) / PI, random(-2, 2)]),
      chips, deep: 0.45, sharp: 10, light: light + random(-0.13, 0.12), rough: 0.05,
    })
  }
}

/** The mountain of the game, sewn on the cloth of a side. It looks at z. */
function mountain(works, large) {
  works.slab([[-0.5, -0.33], [0.52, -0.35], [0.14, 0.4], [0.05, 0.36], [-0.05, 0.13], [-0.17, 0.27], [-0.24, 0.22]].map(([x, y]) => [x * large, y * large]), 0.045, LINEN, { light: 0.05 })
  works.slab([[-0.62, -0.5], [0.62, -0.51], [0.6, -0.42], [-0.6, -0.41]].map(([x, y]) => [x * large, y * large]), 0.045, LINEN)
}

/**
 * Six sides and a point, with a light of its own: each side has its tone, and a pale
 * border as if light ran along the edges. From zero up.
 */
export function crystal(works, wide, tall, dye, at, neck = 0.66) {
  const ring = (r, y, bend) => Array.from({ length: 6 }, (_, i) => [sin((i * PI) / 3 + 0.2) * r * (1 + 0.13 * sin(i * 2.4 + wide * 40)) + bend, y, cos((i * PI) / 3 + 0.2) * r])
  const rows = [ring(wide * 0.6, 0, 0), ring(wide, tall * neck * 0.5, 0), ring(wide * 0.78, tall * neck, wide * 0.1)]
  const tip = [wide * 0.28, tall, 0]
  const light = [0.5, 0.26, 0.06, 0, 0.22, 0.78]
  works.from(at, () => {
    for (let i = 0; i < 6; i++) {
      const j = (i + 1) % 6
      const faces = [[rows[0][i], rows[0][j], rows[1][j], rows[1][i]], [rows[1][i], rows[1][j], rows[2][j], rows[2][i]], [rows[2][i], rows[2][j], tip]]
      faces.forEach((face, row) => {
        const middle = face.reduce((a, b) => add(a, b)).map((v) => v / face.length)
        const n = face.length
        const points = [...face, ...face.map((p) => mix(p, middle, 0.24))]
        const way = unit(cross(sub(face[1], face[0]), sub(face[2], face[0])))
        const t = Math.min(1, light[i] + row * 0.1)
        const out = dot(way, [middle[0], 0, middle[2]]) < 0 ? way.map((v) => -v) : way
        works.put('glow', points, points.map(() => out), points.map((p, k) => tone(dye, k < n ? Math.min(1, t * 0.7 + 0.42) : t + 0.4 * (p[1] / tall - 0.45))), [
          ...face.flatMap((_, k) => [[k, (k + 1) % n, ((k + 1) % n) + n], [k, ((k + 1) % n) + n, k + n]]),
          ...(n === 4 ? [[4, 5, 6], [4, 6, 7]] : [[3, 4, 5]]),
        ])
      })
    }
  })
}

// ---------------------------------------------------------------- the tower

export function tower() {
  const works = new Works(5, crooked(0.006, 0.02, 0))
  const { random } = works
  works.turn([[0.8, 0], [0.62, 0.5], [0.5, 1.6], [0.47, 2.9], [0.66, 3.3], [0.7, 3.6], [0.5, 3.9]], DARK, { sides: 12, light: -0.3 })
  round(works, 0.8, 0, 0.34, 0.34, 8, DARK, { chips: 6, shift: 0.42, gap: 0.5 })
  round(works, 0.72, 0.31, 0.22, 0.28, 8, STONE, { shift: 0.42, gap: 0.5 })
  const rows = 9
  for (let i = 0; i < rows; i++) {
    const t = i / (rows - 1)
    round(works, 0.57 - 0.07 * t + 0.05 * (1 - t) ** 3, 0.52 + i * 0.275, 0.275, 0.2, 7 + (i % 2), STONE, { shift: i * 1.3, light: 0.06 * t })
  }
  // The crown leans out over blocks of stone and a ring of bronze.
  for (let i = 0; i < 10; i++) {
    const angle = (i / 10) * PI * 2
    works.chunk([0.075, 0.13, 0.14], DARK, { at: put([sin(angle) * 0.62, 3.08, cos(angle) * 0.62], [-18, (angle * 180) / PI, 0]), chips: 2, sharp: 9 })
  }
  round(works, 0.7, 3.2, 0.2, 0.32, 9, STONE, { light: 0.05 })
  works.keep(() => works.turn([[0.86, 3.39], [0.9, 3.41], [0.9, 3.47], [0.86, 3.5]], BRONZE, { sides: 18 }))
  for (let i = 0; i < 8; i++) {
    const angle = ((i + 0.5) / 8) * PI * 2
    works.chunk([0.185, random(0.17, 0.22), 0.12], i % 3 ? STONE : PALE, { at: put([sin(angle) * 0.76, 3.66, cos(angle) * 0.76], [random(-4, 4), (angle * 180) / PI, random(-4, 4)]), chips: 5, deep: 0.6, sharp: 9, light: 0.05 })
  }
  // A hat in the colour of who holds it: it is what is seen from above.
  works.turn([[0.6, 3.6], [0.6, 3.86]], TIMBER, { sides: 10 })
  works.turn([[0.8, 3.9], [0.4, 4.3], [0.04, 4.8]], SIDE, { sides: 10, light: -0.28 })
  const slope = (t) => [0.86 * (1 - t) ** 1.12 + 0.03, 3.86 + 0.96 * t ** 0.92 + (t < 0.12 ? 0.02 : 0)]
  const hat = 4
  for (let row = 0; row < hat; row++) {
    const count = [11, 10, 8, 6][row]
    const [low, high] = [slope(Math.max(0, (row - 0.16) / hat)), slope(Math.min(1, (row + 1.12) / hat))]
    for (let i = 0; i < count; i++) {
      const angle = ((i + (row % 2) / 2 + random(-0.08, 0.08)) / count) * PI * 2
      const out = [sin(angle), 0, cos(angle)]
      const [a, b] = [low, high].map(([r, y], k) => add([0, y + (k ? 0.01 : 0.075), 0], out, r + (k ? 0 : 0.02)))
      const up = unit(sub(b, a))
      const x = [cos(angle), 0, -sin(angle)]
      const long = Math.hypot(...sub(b, a)) / 2
      const w = Math.tan(PI / count) * low[0] * random(0.94, 1.08)
      const narrow = [1, -1].map((s) => {
        const n = unit([s, (w * 0.75 * (1 - high[0] / low[0])) / long / 2, 0])
        return [n, n[0] * s * w * 0.86 + 0.012]
      })
      const lost = [1, -1].map((s) => {
        const n = unit([s, -random(0.6, 1.2), 0])
        return [n, n[0] * s * w - n[1] * long - random(0.03, 0.08)]
      })
      works.chunk([w, long, 0.036], SIDE, { at: axes(mix(a, b, 0.5), x, up, cross(x, up)), cuts: [...narrow, ...lost], chips: 1, sharp: 13, lines: [cutIn(2), cutIn(2), [-1, 1]], light: random(-0.36, 0.06), wear: 1.5 })
    }
  }
  works.keep(() => works.turn([[0.12, 4.74], [0.14, 4.8], [0.06, 4.85], [0.09, 4.9], [0.05, 4.96], [0.001, 4.99]], BRONZE, { sides: 9 }))

  works.from(put([0, 0.16, 0.76], [-6, 0, 0]), () => {
    door(works, 0.25, 0.92, PLANK)
    // Stones that hold it on both sides.
    for (const side of [1, -1]) for (const [y, w] of [[0.13, 0.13], [0.4, 0.1], [0.66, 0.12]]) works.chunk([w, 0.13, 0.16], y === 0.4 ? PALE : DARK, { at: put([side * 0.5, y - 0.05, -0.1], [0, side * 14, random(-3, 3)]), chips: 5, deep: 0.5, sharp: 9 })
  })
  works.chunk([0.34, 0.08, 0.16], PALE, { at: put([0, 0.07, 0.96], [0, 3, 0]), chips: 5, deep: 0.8, sharp: 8 })
  works.from(put([0.6, 1.95, 0], [0, 90, 0]), () => pane(works, 0.2, 0.42, { reach: 0.8 }))
  works.from(put([0, 2.5, 0.58], [0, 0, 0]), () => pane(works, 0.17, 0.34, { reach: 0.7 }))
  works.from(put([0.36, 1.18, 0.86], [0, 0, 0]), () => {
    works.beam([0, 0.3, -0.28], [0, 0.32, 0.03], 0.05, 0.05, IRON, { face: [1, 0, 0], splits: 0, ends: IRON, even: true })
    lantern(works, 0.8)
  })
  // A great cloth looks at who plays.
  works.from(put([0, 3.3, 0], [0, 45, 0]), () => {
    works.beam([-0.48, 0.02, 0.97], [0.48, 0, 0.97], 0.09, 0.09, BRONZE, { splits: 0, ends: BRONZE })
    for (const side of [1, -1]) works.stud([side * 0.5, 0.01, 0.97], [side, 0, 0], 0.075, BRONZE, 1)
    hanging(works, { wide: 0.72, long: 1.95, at: 0.99, lean: 0.2, seed: 2 })
    works.from(put([0, -0.78, 0.99], [5, 0, 0]), () => mountain(works, 0.5))
  })
  return works.finish('tower')
}

/** Cloth of a side that hangs from y = 0, at `at` along z: folds, a hem of bronze thread and a ragged end. */
function hanging(works, { wide, long, at, lean = 0, seed = 1, hem = true }) {
  const end = (u) => {
    // Two tails, and some threads that are gone.
    const tear = 0.09 * noise(u * 7 + seed * 5, seed, 1) + 0.12 * smooth(0.62, 0.8, noise(u * 4 + seed, seed * 3, 7))
    return long * (1 - 0.2 * (1 - Math.abs(u) ** 1.3) - tear)
  }
  const spot = (u, v, out = 0) => {
    const fold = 0.045 * sin(u * 5.2 + seed + v * 1.4) * (0.35 + v) + 0.03 * sin(v * 5 + seed)
    return [(u * wide * (1 + 0.07 * sin(v * 4 + seed))) / 2 + 0.03 * v * sin(seed + v * 3), -v * end(u), at + out + fold - lean * v * (1 - 0.4 * v)]
  }
  works.sheet((u, v) => spot(u, v), 12, 9, 0.035, SIDE, (u, v) => 0.5 - 0.2 * v + 0.32 * sin(u * 5.2 + seed + v * 1.4 + 0.7) -(hem && Math.abs(u) > 0.8 ? 0.3 : 0))
  // Rings of rope hold it.
  for (const u of [-0.8, -0.27, 0.27, 0.8]) works.chunk([0.045, 0.075, 0.065], ROPE, { at: put([(u * wide) / 2, 0.01, at - 0.012]), chips: 0, sharp: 5 })
}

// ---------------------------------------------------------------- the flag of a base

export function banner() {
  const works = new Works(9)
  const { random } = works
  for (const [x, z, w, h, turn] of [[0.17, 0.12, 0.15, 0.15, 20], [-0.17, 0.12, 0.14, 0.12, -30], [0.02, -0.19, 0.17, 0.14, 80], [0.02, 0.24, 0.1, 0.09, 10], [-0.22, -0.08, 0.1, 0.1, 50]]) {
    works.chunk([w, h, w * 0.85], random() < 0.4 ? PALE : STONE, { at: put([x, h * 0.75, z], [random(-9, 9), turn, random(-9, 9)]), chips: 9, deep: 0.8, sharp: 8, light: random(-0.1, 0.1) })
  }
  works.from(put([0, 0, 0], [0, 45, 0]), () => {
    works.beam([0, 0, 0], [0.02, 3.5, 0], 0.17, 0.17, TIMBER, { splits: 3, thin: 0.82 })
    works.beam([-0.36, 2.98, 0.09], [1.2, 3.12, 0.09], 0.13, 0.12, TIMBER, { splits: 2 })
    works.beam([-0.2, 3.28, 0.06], [0.34, 3.31, 0.06], 0.1, 0.1, TIMBER, { splits: 1 })
    works.beam([0.03, 2.42, 0.03], [0.5, 3.02, 0.05], 0.09, 0.08, TIMBER, { splits: 1 })
    for (const [x, y, w] of [[-0.31, 2.98, 0.08], [1.13, 3.11, 0.08], [0.01, 3.03, 0.12]]) works.chunk([w, 0.085, 0.09], w > 0.1 ? IRON : BRONZE, { at: put([x, y, 0.08], [0, 0, 5]), chips: 2, sharp: 9 })
    for (const y of [0.42, 1.6, 2.3]) works.chunk([0.105, 0.055, 0.105], y > 2 ? BRONZE : IRON, { at: put([0.01, y, 0]), chips: 2 })
    works.keep(() => works.turn([[0.05, 3.46], [0.1, 3.5], [0.07, 3.54], [0.001, 3.6]], BRONZE, { sides: 8 }))
    works.from(put([0.66, 3.02, 0], [0, 0, 5]), () => {
      hanging(works, { wide: 0.92, long: 1.95, at: 0.11, seed: 4 })
      works.from(put([0.0, -0.72, 0.17], [0, 0, -4]), () => mountain(works, 0.62))
    })
    // A lantern on the short side.
    works.from(put([-0.27, 2.6, 0.09]), () => {
      works.tube([[0, 0.36, 0, 0.014], [0, 0.26, 0, 0.014]], IRON, { sides: 5, steps: 1 })
      lantern(works, 0.85, 0.9)
    })
  })
  return works.finish('banner', { foot: 0.6 })
}

// ---------------------------------------------------------------- the core

const ICE = glowing(0x1840c0, 0x2aa2f4, 0xa8f0ff)
const COLD = [0.35, 1.1, 2]

/** The heart of a territory: a crystal held by claws of stone and bronze. */
export function core() {
  const works = new Works(6)
  const { random } = works
  works.turn([[0.44, 0], [0.42, 0.24], [0.3, 0.4]], DARK, { sides: 10, light: -0.25 })
  round(works, 0.42, 0, 0.2, 0.26, 7, DARK, { chips: 6 })
  round(works, 0.32, 0.18, 0.18, 0.2, 6, STONE, { chips: 5, shift: 0.5 })
  works.turn([[0.35, 0.33], [0.36, 0.38], [0.3, 0.42]], BRONZE, { sides: 14 })
  works.turn([[0.28, 0.4], [0.16, 0.46]], ICE, { sides: 10, light: 0.3 })
  for (let i = 0; i < 4; i++) works.from(put([0, 0, 0], [0, i * 90 + random(-5, 5), 0]), () => {
    // Each claw is made of three stones, the last one sharp.
    works.chunk([0.13, 0.2, 0.12], STONE, { at: put([0, 0.36, 0.42], [6, 0, random(-3, 3)]), chips: 5, deep: 0.5, sharp: 9 })
    works.chunk([0.1, 0.2, 0.09], i % 2 ? STONE : PALE, { at: put([0, 0.74, 0.43], [-3, 0, random(-3, 3)]), chips: 5, deep: 0.5, sharp: 9 })
    works.tube([[0, 0.9, 0.42, 0.095], [0, 1.14, 0.41, 0.075], [0, 1.36, 0.33, 0.045], [0, 1.52, 0.2, 0.008]], IRON, { sides: 7, wide: 1.1 })
    works.chunk([0.13, 0.05, 0.12], BRONZE, { at: put([0, 0.93, 0.425], [-4, 0, 0]), chips: 1 })
    works.chunk([0.15, 0.045, 0.14], BRONZE, { at: put([0, 0.55, 0.43]), chips: 1 })
    works.stud([0, 0.75, 0.52], [0, 0.1, 1], 0.045, ICE, 0.8)
  })
  works.keep(() => {
    crystal(works, 0.34, 2.62, ICE, put([0, 0.46, 0], [0, 12, 2]))
    crystal(works, 0.16, 1.2, ICE, put([0.17, 0.42, 0.17], [16, 45, 0]))
    crystal(works, 0.14, 0.95, ICE, put([-0.2, 0.42, 0.12], [6, 10, 17]))
    crystal(works, 0.15, 1.35, ICE, put([0.17, 0.42, -0.18], [-13, 0, -10]))
  })
  works.lamp([0, 0.8, 0], 0.95, 1.1, COLD)
  return works.finish('core', { foot: 0.4 })
}

// ---------------------------------------------------------------- the arch of a dungeon

/** The magic in it is of the game: it stays inside 0.57 on the sides and 1.96 on top. */
export function portal() {
  const works = new Works(14)
  const { random } = works
  const PURPLE = [1.1, 0.35, 2]
  // Two steps of worn slabs.
  for (let i = 0; i < 3; i++) works.chunk([0.325, 0.065, 0.39], DARK, { at: put([(i - 1) * 0.64, 0.06, 0], [0, random(-1, 1), random(-1, 1)]), chips: 6, deep: 0.7, sharp: 10, light: random(-0.05, 0.12) })
  for (const x of [-0.42, 0.4]) works.chunk([0.41, 0.06, 0.28], STONE, { at: put([x, 0.18, 0], [0, 0, random(-1, 1)]), chips: 6, deep: 0.7, sharp: 10 })
  const rune = (large) => {
    // Cut in the stone, with light at the bottom.
    works.slab([[0, -0.14], [0.06, 0], [0, 0.14], [-0.06, 0]].map(([x, y]) => [x * large, y * large]), 0.03, VIOLET, { light: 0.1 })
    for (const s of [1, -1]) works.slab([[-0.015, -0.05], [0.015, -0.05], [0.015, 0.05], [-0.015, 0.05]].map(([x, y]) => [x * large + s * 0.09 * large, y * large]), 0.03, VIOLET, { light: -0.1 })
  }
  const fine = [cutIn(3), cutIn(3), cutIn(2)]
  for (const side of [1, -1]) {
    works.chunk([0.21, 0.13, 0.32], DARK, { at: put([side * 0.795, 0.34, 0], [0, side * 2, 0]), chips: 8, deep: 0.5, sharp: 11, lines: fine, rough: 0.06 })
    // Uneven stones; the ones in front hold a tall slab with the runes.
    for (let row = 0; row < 4; row++) {
      const [y, isSplit] = [0.47 + row * 0.225, row % 2]
      for (const [x, half] of isSplit ? [[0.675, 0.095], [0.88, 0.105]] : [[0.775, 0.195]]) {
        works.chunk([half, 0.109, 0.235 + random(-0.015, 0.02)], random() < 0.25 ? PALE : STONE, { at: put([side * x, y + 0.112, 0], [0, random(-3, 3), random(-1.5, 1.5)]), chips: 7, deep: 0.5, sharp: 10, lines: fine, rough: 0.08, light: random(-0.14, 0.12) })
      }
    }
    works.from(put([side * 0.775, 0.93, 0.25]), () => {
      works.chunk([0.115, 0.36, 0.04], DARK, { chips: 6, deep: 0.7, sharp: 12, light: -0.12 })
      for (const y of [0.37, -0.37]) works.chunk([0.14, 0.035, 0.055], BRONZE, { at: put([0, y, 0]), chips: 2 })
      for (const y of [0.37, -0.37]) for (const x of [0.09, -0.09]) works.stud([x, y, 0.055], [0, 0, 1], 0.022, IRON)
      for (const [y, large] of [[0.18, 0.75], [-0.05, 0.95], [-0.25, 0.6]]) works.from(put([0, y, 0.035]), () => rune(large))
    })
    works.lamp([side * 0.77, 0.95, 0.5], 0.62, 0.55, PURPLE)
    // A horn of iron on each shoulder.
    works.tube([[side * 0.84, 1.58, 0, 0.13], [side * 0.93, 1.9, 0, 0.1], [side * 0.92, 2.22, 0, 0.062], [side * 0.8, 2.48, 0, 0.008]], IRON, { sides: 8, light: 0.12 })
    for (const [y, w] of [[1.8, 0.135], [2.0, 0.11]]) works.chunk([w, 0.032, w], BRONZE, { at: put([side * (0.9 + (y - 1.8) * 0.1), y, 0], [0, 0, side * -12]), chips: 1 })
  }
  // A strip of bronze inside the arch.
  works.keep(() => works.tube(Array.from({ length: 9 }, (_, i) => [cos((i / 8) * PI) * 0.61, 1.36 + sin((i / 8) * PI) * 0.61, 0.17, 0.032]), BRONZE, { sides: 6, steps: 2 }))
  const count = 9
  for (let i = 0; i < count; i++) {
    const angle = ((i + 0.5) / count) * PI
    const isKey = i === 4
    const r = isKey ? 0.84 : 0.79 + (i % 2 ? 0.02 : -0.01)
    const narrow = [1, -1].map((s) => [unit([s, -0.2, 0]), isKey ? 0.17 : 0.128])
    works.from(put([cos(angle) * r, 1.37 + sin(angle) * r, 0], [0, 0, (angle * 180) / PI - 90]), () => {
      works.chunk([0.19, isKey ? 0.25 : 0.19 + random(-0.01, 0.015), isKey ? 0.32 : 0.235 + (i % 2) * 0.03], isKey ? DARK : i % 2 ? PALE : STONE, { cuts: narrow, chips: 7, deep: 0.45, sharp: 11, light: random(-0.12, 0.08), lines: fine, rough: 0.06 })
      if (!isKey && i % 2) works.from(put([0, 0.01, 0.262]), () => rune(0.72))
      if (!isKey) return
      works.chunk([0.2, 0.035, 0.325], BRONZE, { at: put([0, 0.16, 0]), chips: 1 })
      works.chunk([0.15, 0.03, 0.32], BRONZE, { at: put([0, -0.17, 0]), chips: 1 })
      works.keep(() => works.from(put([0, 0, 0.3]), () => {
        works.turn([[0.12, -0.02], [0.13, 0.02], [0.09, 0.045]], BRONZE, { at: put([0, 0, 0], [90, 0, 0]), sides: 12 })
        works.turn([[0.09, 0.02], [0.065, 0.07], [0.001, 0.09]], VIOLET, { at: put([0, 0, 0], [90, 0, 0]), sides: 8, light: 0.1 })
      }))
    })
  }
  works.lamp([0, 2.2, 0.6], 0.7, 0.6, PURPLE)
  // Crystals grow where the magic comes out.
  works.keep(() => {
    for (const [x, z, wide, tall, tilt] of [[0.9, 0.31, 0.055, 0.42, -12], [0.78, 0.35, 0.04, 0.26, 8], [-0.9, 0.32, 0.05, 0.34, 12], [0.95, -0.3, 0.05, 0.36, -10]]) crystal(works, wide, tall, VIOLET, put([x, 0.1, z], [8, 0, tilt]))
  })
  works.lamp([0.86, 0.3, 0.42], 0.4, 0.7, PURPLE).lamp([-0.9, 0.3, 0.42], 0.35, 0.6, PURPLE)
  return works.finish('portal', { foot: 0.5 })
}
