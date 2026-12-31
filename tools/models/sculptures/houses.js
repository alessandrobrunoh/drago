/**
 * The houses of the city. Who plays sees them from above, so a house is its roof, and
 * then its door: large shingles split by hand, on a frame of timber as thick as a leg,
 * over walls whose plaster falls. The door is on the side of +Z, and nobody sees the back.
 */
import { add, clamp, cross, dot, mix, noise, smooth, sub, unit } from '../sculpt.js'
import {
  axes, BRONZE, CANVAS, cloth, COAL, cutIn, DARK, FRESH, GLOW, glowing, GOLD, IRON, LINEN, LOG, NIGHT, PALE, PLANK, PLASTER, put, shingles, STONE, TIMBER, Works,
} from './joiner.js'

const RUST = shingles(0x381a24, 0x74382e, 0xb86a44)
const VIOLET = shingles(0x241c34, 0x46395a, 0x84698a)
const MOSS = shingles(0x20282a, 0x3e4d3c, 0x868552)
const TEAL = shingles(0x1c3038, 0x3a625f, 0x7a9c82)
/** The bottom of a sign: it lets the bronze over it be seen. */
const FIELD = cloth(0x1c1628, 0x2e2438, 0x54424e)

/** Wider at the top, turned a little and leaning: built by somebody in a hurry. */
export const crooked = (lean, twist, grow = 0.02) => (p) => {
  const { x, z } = p
  const [sin, cos] = [Math.sin(twist * p.y), Math.cos(twist * p.y)]
  const wide = 1 + grow * (p.y - 1.5)
  p.x = (x * cos + z * sin) * wide + lean * p.y * p.y
  p.z = (z * cos - x * sin) * wide
}

// ---------------------------------------------------------------- the roof

/**
 * Two slopes along z. The shingles of a row are never as wide as the ones beside them,
 * some are broken and a few are newer than the others.
 */
export function roof(works, { half, deep, eave, ridge, rows, columns, dye, sag = 0.2, cap = TIMBER, trim = 1 }) {
  const { random } = works
  const spot = (side, t, z) => [
    side * half * t,
    // Steep at the ridge and flatter at the eaves, also a little beyond them.
    eave + (ridge - eave) * (t < 1 ? (1 - t) ** 1.18 : (1 - t) * 0.7) + sag * (z / deep) ** 2 * (1 - 0.6 * t) - 0.035 * Math.sin(z * 2.3 + side),
    z,
  ]
  for (const side of [1, -1]) {
    // What is under the shingles, and closes the gaps.
    works.sheet((u, v) => add(spot(side, v * 1.02, side * -u * deep * 0.97), [0, -0.03, 0]), 4, 4, 0.1, dye, () => 0.16)
    for (let row = rows - 1; row >= 0; row--) {
      const widths = Array.from({ length: columns + (row % 2) }, () => random(0.72, 1.32))
      const all = widths.reduce((a, b) => a + b)
      let z = -deep
      for (const part of widths) {
        const wide = (part / all) * deep * 2
        const middle = z + wide / 2
        z += wide
        const low = spot(side, (row + 1.14 + random(-0.07, 0.07)) / rows, middle)
        const high = spot(side, Math.max(0, row - 0.12) / rows, middle)
        const along = [0, 0, -side]
        const lift = random(0.075, 0.12)
        const out = unit(cross(along, unit(sub(high, low))))
        const [a, b] = [add(low, out, lift), add(high, out, 0.02)]
        const up = unit(sub(b, a))
        const turn = random(-0.045, 0.045)
        const x = unit(add(along, up, turn))
        const y = unit(add(up, along, -turn))
        const long = Math.sqrt(dot(sub(b, a), sub(b, a))) / 2
        const w = (wide / 2) * 0.99
        // The lower corners are cut, and now and then one is lost.
        const cuts = [1, -1].map((s) => {
          const n = unit([s, -random(0.5, 1.3), 0])
          return [n, n[0] * s * w - n[1] * long - (random() < 0.16 ? random(0.12, 0.2) : random(0.02, 0.07))]
        })
        const isNew = random() < 0.08
        works.chunk([w, long, random(0.034, 0.05)], dye, {
          at: axes(add(a, up, long), x, y, cross(x, y)), cuts, chips: 1, deep: 1.2, sharp: 13, lines: [cutIn(2), cutIn(2), [-1, 1]],
          light: (isNew ? 0.26 : random(-0.17, 0.13)) - 0.05 * (row % 2), wear: 1.15,
        })
      }
    }
    // Boards along the two ends; they cross over the ridge, like horns.
    for (const end of [1, -1]) {
      const [a, b, c] = [0, 0.52, 1.09].map((t) => add(spot(side, t, end * (deep + 0.03)), [0, 0.03, side * end * 0.012]))
      const top = add(a, sub(a, b), 0.2)
      works.beam(b, top, 0.27 * trim, 0.15, cap, { thin: 0.72, splits: 2 })
      works.beam(c, add(b, sub(b, c), 0.04), 0.27 * trim, 0.16, cap, { splits: 2 })
      if (trim < 1) continue
      const way = unit(sub(b, c))
      if (end > 0) for (const at of [0.12, 0.88]) works.stud(add(add(c, sub(b, c), at), [0, 0, 0.09]), [0, 0, 1], 0.045, BRONZE)
      // An iron shoe where they meet.
      if (end > 0) works.chunk([0.17, 0.1, 0.105], IRON, { at: axes(add(b, way, -0.02), cross(way, [0, 0, 1]), way, [0, 0, 1]), chips: 2 })
    }
  }
  // The ridge: short logs split in two, one over the end of the other.
  const count = Math.round(deep * 3)
  for (let i = 0; i < count; i++) {
    const [a, b] = [-deep + (i * 2 * deep) / count - 0.05, -deep + ((i + 1) * 2 * deep) / count + 0.05].map((z) => spot(1, 0, z))
    const middle = mix(a, b, 0.5)
    const along = unit(sub(add(b, [0, 0.05, 0]), a))
    works.chunk([random(0.16, 0.2) * trim, 0.085 * trim,(deep / count) * 1.12], dye, {
      at: axes(add(middle, [0, 0.07, 0]), [1, 0, 0], cross(along, [1, 0, 0]), along), chips: 3, deep: 0.5, sharp: 7, light: random(-0.12, 0.05) - 0.08,
    })
  }
  return spot
}

// ---------------------------------------------------------------- the walls

/** Uneven stones side by side from `a` to `b`. */
export function course(works, a, b, tall, deep, dye, { wide = 0.42, light = 0, chips = 5, gap = -0.012 } = {}) {
  const { random } = works
  const way = sub(b, a)
  const long = Math.hypot(...way)
  const x = unit(way)
  const count = Math.max(1, Math.round(long / wide))
  const widths = Array.from({ length: count }, () => random(0.7, 1.35))
  const all = widths.reduce((p, q) => p + q)
  let far = 0
  for (const part of widths) {
    const w = (part / all) * long
    const h = tall * random(0.88, 1.1)
    const d = deep * random(0.88, 1.16)
    works.chunk([w / 2 - gap, h / 2, d / 2], random() < 0.25 ? PALE : dye, {
      at: put(add(add(a, x, far + w / 2), [0, h / 2, 0]), [random(-3, 3), (Math.atan2(-x[2], x[0]) * 180) / Math.PI + random(-3, 3), random(-3, 3)]),
      chips, deep: 0.6, sharp: 11, light: light + random(-0.14, 0.12), rough: 0.1,
    })
    far += w
  }
}

/** Stones where the plaster fell: they lie in the plane of x and y, and look at z. */
function bared(works, spots, dye = STONE) {
  for (const [x, y, w, h] of spots) {
    works.chunk([w / 2, h / 2, 0.075], dye, { at: put([x, y, 0], [0, 0, works.random(-4, 4)]), chips: 4, deep: 0.5, sharp: 7, light: works.random(-0.08, 0.14) })
  }
}

/** A room with its gables along z, on a foot of stone and between four posts. */
function walls(works, { half, deep, eave, ridge, gap }) {
  const top = ridge - 0.12
  for (const side of [1, -1]) {
    works.sheet((u, v) => {
      const y = top + (0.1 - top) * v
      const w = half * clamp((ridge - y) / (ridge - eave))
      return [side * u * w, y, side * (deep + 0.02 * (noise(u * 3, v * 5, side) - 0.5))]
    }, 6, 10, 0.1, PLASTER, (u, v) => 0.66 - 0.4 * v * v - 0.12 * Math.abs(u))
    works.sheet((u, v) => [side * (half + 0.02 * (noise(u * 4, v * 3, side) - 0.5)), eave + 0.12 - v * (eave + 0.02), -side * u * deep], 8, 5, 0.1, PLASTER, (u, v) => 0.6 - 0.36 * v * v)
    for (const z of [1, -1]) works.beam([side * half, 0.14, z * deep], [side * half, eave + 0.16, z * deep], 0.3, 0.3, TIMBER, { splits: z > 0 ? 3 : 1 })
    course(works, [side * (half + 0.03), 0, -side * deep], [side * (half + 0.03), 0, side * deep].map((v, i) => (i === 2 ? side * deep : v)), 0.4, 0.3, STONE)
    works.beam([side * half, 0.46, -deep], [side * half, 0.46, deep], 0.16, 0.22, TIMBER, { face: [side, 0, 0], splits: 2 })
  }
  const [from, to] = gap
  if (from > -half + 0.2) course(works, [-half - 0.08, 0, deep + 0.05], [from, 0, deep + 0.05], 0.42, 0.3, STONE)
  if (to < half - 0.2) course(works, [to, 0, deep + 0.05], [half + 0.08, 0, deep + 0.05], 0.42, 0.3, STONE)
  course(works, [half, 0, -deep], [-half, 0, -deep], 0.4, 0.2, DARK, { wide: 1.4, chips: 0 })
}

// ---------------------------------------------------------------- doors, windows, lamps

/** An arch of wood: thick boards, bent iron and a ring. It looks at z, and stands on zero. */
export function door(works, half, tall, leaf, frame = TIMBER) {
  const { random } = works
  const count = 4
  for (let i = 0; i < count; i++) {
    const x = -half + ((i + 0.5) * 2 * half) / count
    const high = tall - half * 0.8 + Math.sqrt(half * half - (x * 0.86) ** 2) * 0.8
    works.beam([x, 0, 0.02], [x, high, 0.02], (half * 2) / count - 0.014, 0.1, leaf, { splits: 1, light: random(-0.12, 0.12), step: 0.6 })
  }
  for (const side of [1, -1]) works.beam([side * (half + 0.09), -0.04, 0.04], [side * (half + 0.09), tall - half * 0.62, 0.04], 0.2, 0.24, frame, { splits: 2 })
  // The arch, in three pieces.
  const at = (angle) => [Math.cos(angle) * (half + 0.1), tall - half * 0.72 + Math.sin(angle) * (half * 0.86 + 0.1), 0.04]
  const angles = [-0.06, 1.02, 2.12, Math.PI + 0.06]
  for (let i = 0; i < 3; i++) works.beam(at(angles[i]), at(angles[i + 1]), 0.2, i === 1 ? 0.3 : 0.25, frame, { splits: 1 })
  for (const y of [0.24, 0.62]) {
    works.chunk([half * 0.86, 0.055, 0.03], IRON, { at: put([0, tall * y, 0.085], [0, 0, random(-2, 2)]), chips: 2 })
    for (const x of [-0.66, 0, 0.66]) works.stud([half * x, tall * y, 0.11], [0, 0, 1], 0.032, BRONZE)
  }
  works.hoop(0.075, 0.02, BRONZE, { at: put([half * 0.62, tall * 0.45, 0.12], [90, 0, 0]), count: 10, sides: 5 })
}

/** A light behind iron bars. It looks at z, and zero is its middle. */
export function pane(works, wide, tall, { frame = TIMBER, shutter, reach = 1.1 } = {}) {
  works.sheet((u, v) => [(u * wide) / 2, tall / 2 - v * tall, 0.03], 4, 4, 0.02, GLOW, (u, v) => 0.86 - 0.55 * Math.hypot(u, v * 1.6 - 1.05))
  const [x, y] = [wide / 2 + 0.05, tall / 2 + 0.05]
  works.beam([-x - 0.09, y, 0.04], [x + 0.09, y, 0.04], 0.14, 0.17, frame, { splits: 1 })
  works.beam([-x - 0.12, -y, 0.06], [x + 0.12, -y, 0.06], 0.15, 0.24, frame, { splits: 1 })
  for (const side of [1, -1]) works.beam([side * x, -y, 0.03], [side * x, y, 0.03], 0.13, 0.15, frame, { splits: 1 })
  works.chunk([0.022, tall / 2, 0.022], IRON, { at: put([0, 0, 0.06]), chips: 0 })
  works.chunk([wide / 2, 0.022, 0.022], IRON, { at: put([0, 0.03, 0.065]), chips: 0 })
  if (shutter) for (const side of [1, -1]) {
    works.from(put([side * (x + 0.08), 0, 0.09], [0, -side * works.random(8, 24), side * works.random(0, 4)]), () => {
      for (const i of [0, 1]) works.beam([side * (0.09 + i * 0.165), -y, 0], [side * (0.09 + i * 0.165), y + 0.02, 0], 0.155, 0.055, shutter, { splits: 1, step: 0.5, light: works.random(-0.1, 0.1) })
      works.chunk([0.15, 0.035, 0.02], IRON, { at: put([side * 0.17, y * 0.5, 0.04]), chips: 1 })
    })
  }
  works.lamp([0, 0, 0.3], reach, 0.55)
}

/** A lantern of iron, with fire behind it: zero is its middle. */
export function lantern(works, large = 1, reach = 1.3) {
  works.keep(() => works.from(put([0, 0, 0], [0, 0, 0], large), () => {
    works.turn([[0.075, -0.13], [0.092, 0], [0.075, 0.13]], GLOW, { sides: 8, light: 0.2 })
    works.turn([[0.05, -0.23], [0.13, -0.19], [0.13, -0.13], [0.09, -0.12]], IRON, { sides: 8 })
    works.turn([[0.12, 0.12], [0.145, 0.14], [0.12, 0.19], [0.05, 0.25], [0.03, 0.3]], IRON, { sides: 8 })
    for (let i = 0; i < 4; i++) {
      const angle = (i + 0.5) * (Math.PI / 2)
      works.chunk([0.017, 0.14, 0.017], BRONZE, { at: put([Math.sin(angle) * 0.105, 0, Math.cos(angle) * 0.105]), chips: 0, lines: [[-1, 1], [-1, 1], [-1, 1]] })
    }
  }))
  works.lamp([0, 0, 0], reach, 0.9)
}

/** Stones in rings around nothing: a chimney. `x`, `z` is its middle. */
function chimney(works, x, z, low, high, wide, { dye = STONE, fire = false } = {}) {
  const { random } = works
  const rows = Math.round((high - low - 0.2) / 0.27)
  const tall = (high - low - 0.2) / rows
  for (let row = 0; row < rows; row++) {
    const w = wide * (1 - 0.13 * (row / rows))
    const y = low + tall * (row + 0.5)
    const split = random(-0.12, 0.12) * w
    for (const side of [1, -1]) {
      const half = [w / 4 - (side * split) / 2 - 0.008, tall / 2 - 0.006, w / 2 + random(-0.02, 0.03)]
      const off = side * (w / 4) + split / 2
      works.chunk(row % 2 ? [half[2], half[1], half[0]] : half, random() < 0.22 ? PALE : dye, {
        at: put([x + (row % 2 ? 0 : off), y, z + (row % 2 ? off : 0)], [0, random(-3, 3), random(-1.5, 1.5)]), chips: 4, deep: 0.4, sharp: 9, light: random(-0.14, 0.1),
      })
    }
  }
  const top = wide * 0.62
  for (const [dx, dz, a, b] of [[0, 1, 1, 0.3], [0, -1, 1, 0.3], [1, 0, 0.3, 0.72], [-1, 0, 0.3, 0.72]]) {
    works.chunk([top * a, 0.1, top * b], DARK, { at: put([x + dx * top * 0.76, high - 0.09, z + dz * top * 0.76], [random(-3, 3), random(-3, 3), random(-3, 3)]), chips: 4, deep: 0.5, sharp: 9 })
  }
  works.sheet((u, v) => [x + u * top * 0.6, high - 0.08, z + (v - 0.5) * top * 1.2], 2, 2, 0.02, fire ? GLOW : NIGHT, (u, v) => 0.9 - 0.5 * Math.hypot(u, v * 2 - 1))
  if (fire) works.lamp([x, high + 0.05, z], 0.9, 0.9)
}

/** Heavy cloth in stripes, from a wall at zero towards z, held by two poles; its hem is torn. */
function awning(works, wide, out, drop, stripes, dyes) {
  const { random } = works
  const one = wide / stripes
  for (let i = 0; i < stripes; i++) {
    const middle = -wide / 2 + one * (i + 0.5)
    const [long, tilt] = [random(0.2, 0.32), random(-0.07, 0.07)]
    works.sheet((u, v) => {
      const x = middle + (u * one) / 2
      const hang = 0.07 * Math.sin(((x + wide / 2) / wide) * Math.PI * 3) ** 2
      if (v < 0.61) {
        const t = v / 0.6
        return [x, -drop * t - hang * Math.sin(t * Math.PI) - 0.02 * Math.cos(u * 2.4), out * t]
      }
      const t = (v - 0.6) / 0.4
      return [x, -drop - t * (long + tilt * u + 0.07 * (1 - u * u)), out + 0.03 + 0.05 * Math.sin(t * 2.4 + i) * t]
    }, 2, 5, 0.045, dyes[i % 2], (u, v) => 0.62 - 0.24 * smooth(0.55, 0.66, v) - 0.1 * Math.abs(u))
  }
  works.beam([-wide * 0.52, -drop - 0.03, out - 0.03], [wide * 0.52, -drop - 0.03, out - 0.03], 0.1, 0.1, TIMBER, { splits: 1 })
  for (const side of [1, -1]) works.beam([side * wide * 0.45, -2.2, out - 0.14], [side * wide * 0.47, -drop, out - 0.05], 0.15, 0.15, TIMBER, { splits: 2 })
}

/** A shield of dark iron with a rim of bronze: what is made here. It looks at z. */
function sign(works, r, field, symbol) {
  const lay = put([0, 0, 0], [90, 0, 0])
  works.keep(() => {
    works.turn([[r * 0.97, -0.08], [r, 0.0], [r * 0.97, 0.07], [r * 0.87, 0.09], [r * 0.82, 0.03]], BRONZE, { at: lay, sides: 22, uneven: 0.012 })
    works.turn([[r * 0.84, 0.035], [r * 0.45, 0.045], [0.001, 0.05]], field, { at: lay, sides: 16 })
  })
  // Boards behind it, that stick out.
  for (const [x, long] of [[-0.42, 1.08], [0, 1.2], [0.42, 1.08]]) works.beam([x * r * 1.05, -r * long, -0.1], [x * r * 1.05, r * long, -0.1], r * 0.4, 0.09, TIMBER, { splits: 1 })
  for (let i = 0; i < 8; i++) {
    const angle = ((i + 0.5) / 8) * Math.PI * 2
    works.stud([Math.cos(angle) * r * 0.92, Math.sin(angle) * r * 0.92, 0.075], [0, 0, 1], 0.05, IRON)
  }
  works.from(put([0, 0, 0.09]), symbol)
}

/** Boards around nothing, two hoops and a lid: it stands on zero. */
export function barrel(works, r, tall) {
  works.turn([[r * 0.78, 0], [r * 0.94, tall * 0.25], [r, tall * 0.5], [r * 0.94, tall * 0.75], [r * 0.8, tall], [r * 0.7, tall], [r * 0.7, tall - 0.05], [0.001, tall - 0.05]], PLANK, { sides: 11, uneven: 0.02 })
  for (const y of [0.22, 0.78]) works.turn([[r * 0.93, tall * y - 0.045], [r * 1.0, tall * y - 0.035], [r * 1.0, tall * y + 0.035], [r * 0.93, tall * y + 0.045]], IRON, { sides: 11 })
}

/** Boards nailed on a frame: it stands on zero. */
export function crate(works, wide, tall, deep) {
  const { random } = works
  works.chunk([wide / 2 - 0.03, tall / 2 - 0.02, deep / 2 - 0.03], TIMBER, { at: put([0, tall / 2, 0]), chips: 0, light: -0.25 })
  for (const [turn, across, far] of [[0, wide, deep], [90, deep, wide], [-90, deep, wide]]) {
    works.from(put([0, 0, 0], [0, turn, 0]), () => {
      for (let i = 0; i < 3; i++) works.chunk([across / 2 - 0.05, tall / 6 - 0.008, 0.025], PLANK, { at: put([0, (tall * (i + 0.5)) / 3, far / 2 - 0.02], [0, 0, random(-1, 1)]), chips: 2, light: random(-0.12, 0.1) })
      for (const side of [1, -1]) works.beam([side * (across / 2 - 0.04), 0, far / 2], [side * (across / 2 - 0.04), tall, far / 2], 0.1, 0.06, TIMBER, { splits: 1 })
    })
  }
  for (let i = 0; i < 3; i++) works.chunk([wide / 2, 0.028, deep / 6 - 0.006], PLANK, { at: put([0, tall + 0.01, (i - 1) * (deep / 3)], [0, random(-1.5, 1.5), random(-1, 1)]), chips: 2, light: random(-0.05, 0.16) })
}

// ---------------------------------------------------------------- the three houses

/** Where somebody lives: one gable, a chimney, a light on. */
export function house() {
  const works = new Works(3, crooked(0.012, 0.022))
  const [half, deep, eave, ridge] = [1.36, 1.5, 1.75, 3.6]
  walls(works, { half, deep, eave, ridge, gap: [-1.04, 0.04] })
  roof(works, { half: 1.72, deep: 1.78, eave: 1.62, ridge: 3.9, rows: 6, columns: 6, dye: RUST })
  // The frame of the gable, with its pegs.
  const front = deep + 0.05
  works.beam([-half - 0.12, 1.86, front], [half + 0.12, 1.8, front], 0.25, 0.26, TIMBER, { splits: 3 })
  works.beam([0, 1.9, front], [0, 3.35, front], 0.22, 0.2, TIMBER)
  works.beam([-0.98, 1.95, front - 0.02], [-0.1, 2.72, front - 0.02], 0.17, 0.15, TIMBER)
  works.beam([0.98, 1.95, front - 0.02], [0.1, 2.72, front - 0.02], 0.17, 0.15, TIMBER)
  works.beam([half - 0.02, 1.08, front - 0.02], [half - 0.55, 1.74, front - 0.02], 0.15, 0.14, TIMBER, { splits: 1 })
  for (const [x, y] of [[-half, 1.86], [half, 1.8], [0, 1.96], [0, 2.7]]) works.stud([x, y, front + 0.13], [0, 0, 1], 0.05, PLANK)
  chimney(works, 0.95, -0.72, 2.2, 4.6, 0.6)

  works.from(put([-0.5, 0.2, deep + 0.05]), () => door(works, 0.38, 1.4, TEAL))
  works.chunk([0.58, 0.1, 0.26], PALE, { at: put([-0.5, 0.09, deep + 0.28], [0, -4, 1]), chips: 6, deep: 0.8, sharp: 8, rough: 0.08 })
  works.chunk([0.42, 0.055, 0.17], STONE, { at: put([-0.42, 0.04, deep + 0.42], [0, 7, 0]), chips: 5, deep: 0.8, sharp: 8 })
  works.from(put([0.66, 1.14, deep + 0.06], [0, 0, 2]), () => pane(works, 0.46, 0.52))
  works.from(put([0, 0, deep + 0.0]), () => bared(works, [[1.0, 0.58, 0.32, 0.17], [0.72, 0.57, 0.24, 0.15], [1.08, 0.76, 0.22, 0.16], [-1.18, 0.62, 0.22, 0.2], [0.34, 2.12, 0.26, 0.15], [0.56, 2.26, 0.2, 0.13]]))
  works.from(put([0.13, 1.5, deep + 0.36]), () => {
    works.beam([0, 0.3, -0.34], [0, 0.34, 0.03], 0.06, 0.06, IRON, { face: [1, 0, 0], splits: 0, ends: IRON, even: true })
    lantern(works, 0.92)
  })
  for (const side of [1, -1]) {
    works.from(put([side * (half + 0.05), 1.12, 0.15], [0, side * 90, side * 2]), () => pane(works, 0.6, 0.54, { shutter: TEAL }))
    works.beam([side * (half + 0.04), 0.5, -1.35], [side * (half + 0.04), 1.7, -0.75], 0.16, 0.12, TIMBER, { face: [side, 0, 0], splits: 1 })
    works.from(put([side * half, 0, 0], [0, side * 90, 0]), () => bared(works, [[side * 1.02, 0.7, 0.34, 0.17], [side * 0.84, 0.86, 0.26, 0.16], [side * -0.7, 0.66, 0.26, 0.15]]))
  }
  // Wood for the winter.
  for (const [z, y, r] of [[-1.2, 0.15, 0.15], [-0.88, 0.14, 0.14], [-0.57, 0.15, 0.14], [-1.04, 0.41, 0.14], [-0.73, 0.4, 0.14], [-0.89, 0.65, 0.13]]) {
    works.keep(() => works.turn([[r, 0.04], [r * 0.99, 0.35], [r * 0.9, 0.39]], LOG, { at: put([half + 0.17, y, z], [0, 0, -90 + works.random(-3, 3)]), sides: 9, uneven: 0.07, top: FRESH }))
  }
  // A room under the roof, on each side, with somebody awake in it.
  for (const side of [1, -1]) works.from(put([side * 0.62, 2.32, 0.58], [0, side * 90, 0]), () => {
    works.sheet((u, v) => [u * 0.4 * Math.min(1, v * 2.2), 0.94 - v * 0.94, 0.6], 4, 4, 0.08, PLASTER, () => 0.5)
    for (const x of [0.38, -0.38]) works.beam([x, 0, 0.58], [x, 0.56, 0.58], 0.13, 0.15, TIMBER, { splits: 1 })
    for (const x of [0.4, -0.4]) works.chunk([0.04, 0.3, 0.3], TIMBER, { at: put([x, 0.24, 0.26]), chips: 0 })
    roof(works, { half: 0.58, deep: 0.64, eave: 0.48, ridge: 1.02, rows: 2, columns: 2, dye: RUST, sag: 0.03, trim: 0.6 })
    works.from(put([0, 0.34, 0.62]), () => pane(works, 0.4, 0.4, { reach: 0.9 }))
  })
  return works.finish('house')
}

/** The smithy: the house on the left, and a forge as tall as it. */
export function shop() {
  const works = new Works(11, crooked(-0.008, -0.018))
  const { random } = works
  // The ridge goes along x: the slope with the sign looks at who plays.
  works.from(put([-0.62, 0, -0.35], [0, 90, 0]), () => {
    walls(works, { half: 1.02, deep: 1.12, eave: 1.8, ridge: 3.1, gap: [-1.02, 1.02] })
    roof(works, { half: 1.32, deep: 1.24, eave: 1.8, ridge: 3.45, rows: 5, columns: 4, dye: VIOLET, sag: 0.14 })
  })
  const front = 0.67
  works.from(put([-1.05, 0.18, front + 0.06]), () => door(works, 0.34, 1.3, PLANK))
  works.chunk([0.5, 0.09, 0.22], PALE, { at: put([-1.05, 0.08, front + 0.28], [0, 3, 0]), chips: 5, deep: 0.8, sharp: 8 })
  works.from(put([-0.1, 1.08, front + 0.05]), () => pane(works, 0.46, 0.5))
  works.from(put([-0.62, 1.94, front + 0.14]), () => awning(works, 2.36, 0.8, 0.42, 6, [cloth(0x5a2a1c, 0xa8622c, 0xdca052), LINEN]))
  works.from(put([-0.62, 2.86, 0.62], [-32, 4, -3]), () => sign(works, 0.66, FIELD, () => {
    // An anvil, with a hammer over it.
    works.keep(() => works.slab([[-0.09, -0.12], [-0.28, -0.22], [-0.28, -0.35], [0.28, -0.35], [0.28, -0.22], [0.09, -0.12], [0.1, -0.02], [0.26, 0.02], [0.26, 0.16], [-0.2, 0.16], [-0.46, 0.13], [-0.36, 0.06], [-0.22, 0.02], [-0.1, -0.02]], 0.13, GOLD, { light: 0.05 }))
    works.from(put([0.02, 0.33, 0.02], [0, 0, 24]), () => {
      works.beam([-0.02, 0, 0], [0.38, 0, 0], 0.07, 0.07, FRESH, { splits: 0, even: true })
      works.chunk([0.065, 0.12, 0.06], GOLD, { chips: 0, light: 0.05 })
    })
  }))
  // The forge: a tower of dark stones with the fire at its foot, open on the two sides that are seen.
  works.from(put([0.9, 0, -0.5]), () => {
    works.chunk([0.42, 0.76, 0.5], DARK, { at: put([0, 0.76, 0]), chips: 0, light: -0.15 })
    for (const [x, z, turn, wide] of [[0, 0.53, 0, 0.98], [0.46, 0, 90, 1.12], [-0.46, 0, -90, 1.12]]) works.from(put([x, 0, z], [0, turn, 0]), () => {
      for (const side of [1, -1]) for (const [y, tall] of [[0, 0.34], [0.35, 0.3], [0.66, 0.28]]) {
        works.chunk([0.12, tall / 2, 0.14], STONE, { at: put([side * (wide / 2 - 0.13), y + tall / 2, 0], [0, random(-4, 4), random(-2, 2)]), chips: 4, deep: 0.5, sharp: 9 })
      }
      for (let i = 0; i < 5; i++) {
        const angle = ((i + 0.5) / 5) * Math.PI
        works.chunk([0.1, i === 2 ? 0.17 : 0.13, 0.15], i === 2 ? PALE : STONE, { at: put([Math.cos(angle) * 0.36, 0.82 + Math.sin(angle) * 0.36, 0.02], [0, 0, (angle * 180) / Math.PI - 90]), chips: 3, deep: 0.4, sharp: 9 })
      }
      course(works, [-wide / 2, 1.24, -0.02], [wide / 2, 1.24, -0.02], 0.26, 0.26, STONE, { wide: 0.36 })
      works.sheet((u, v) => [u * 0.3, 1.1 - 1.06 * v, 0.03], 5, 5, 0.02, glowing(0x7a1c0e, 0xf0641a, 0xffd25a), (u, v) => 0.2 + 0.8 * v - 0.4 * Math.abs(u) + 0.3 * noise(u * 5, v * 5, x))
      for (let i = 0; i < 4; i++) works.chunk([0.08, 0.06, 0.07], COAL, { at: put([-0.21 + i * 0.14, 0.05, 0.1], [0, random(0, 90), 0]), chips: 4, deep: 0.5, sharp: 7 })
      works.lamp([0, 0.4, 0.25], 1.1, 0.9)
    })
    for (const [turn, x, z, wide] of [[0, 0, 0.5, 1.2], [90, 0.44, 0, 1.2], [-90, -0.44, 0, 1.2]]) works.from(put([x, 1.5, z], [0, turn, 0]), () => course(works, [-wide / 2, 0, 0], [wide / 2, 0, 0], 0.17, 0.34, DARK, { wide: 0.5 }))
    // Its hood gets narrow, with iron around it.
    for (let row = 0; row < 3; row++) {
      const w = 0.9 - row * 0.14
      for (const side of [1, -1]) works.chunk(row % 2 ? [w / 2, 0.14, w / 4 + 0.03] : [w / 4 + 0.02, 0.14, w / 2 + 0.03], STONE, { at: put(row % 2 ? [0, 1.78 + row * 0.27, (side * w) / 4] : [(side * w) / 4, 1.78 + row * 0.27, 0], [0, random(-2, 2), 0]), chips: 4, deep: 0.5, sharp: 8, light: random(-0.1, 0.1) })
    }
    works.chunk([0.4, 0.06, 0.42], IRON, { at: put([0, 2.5, 0]), chips: 1 })
    chimney(works, 0.02, 0, 2.5, 3.98, 0.62, { dye: DARK, fire: true })
  })
  // The anvil in the yard, with a blade on it.
  works.from(put([0.92, 0, 0.98], [0, 28, 0]), () => {
    works.turn([[0.36, 0], [0.34, 0.1], [0.3, 0.42], [0.28, 0.45]], LOG, { sides: 12, uneven: 0.07, top: FRESH })
    works.turn([[0.335, 0.24], [0.335, 0.32]], IRON, { sides: 10 })
    works.chunk([0.2, 0.055, 0.15], IRON, { at: put([0, 0.51, 0]), chips: 2 })
    works.chunk([0.11, 0.1, 0.09], IRON, { at: put([0, 0.64, 0]), chips: 0 })
    works.chunk([0.29, 0.085, 0.15], IRON, { at: put([-0.04, 0.8, 0]), chips: 3, light: 0.14 })
    works.tube([[0.2, 0.81, 0, 0.1], [0.38, 0.83, 0, 0.075], [0.56, 0.86, 0, 0.015]], IRON, { sides: 7, light: 0.14 })
    works.beam([-0.26, 0.905, 0.05], [0.12, 0.905, -0.04], 0.09, 0.035, glowing(0xff5a14, 0xffa02e, 0xffe08a), { face: [0, 1, 0], splits: 0, even: true })
    works.lamp([-0.05, 1.0, 0], 0.5, 0.7)
  })
  works.from(put([-1.86, 0, 0.92]), () => barrel(works, 0.22, 0.6))
  return works.finish('shop')
}

/** The workshop of who asks for nothing: a counter open to all. */
export function freeShop() {
  const works = new Works(23, crooked(0.01, 0.018))
  works.from(put([0, 0, -0.3], [0, 90, 0]), () => {
    walls(works, { half: 1.15, deep: 1.55, eave: 1.85, ridge: 3.35, gap: [-1.15, 1.15] })
    roof(works, { half: 1.45, deep: 1.8, eave: 1.86, ridge: 3.75, rows: 5, columns: 6, dye: MOSS })
  })
  const front = 0.85
  // The counter goes along all of the front, and the light is on behind it.
  works.sheet((u, v) => [u * 1.18, 1.78 - v * 0.86, front + 0.04], 8, 4, 0.02, GLOW, (u, v) => 0.8 - 0.35 * Math.abs(u) - 0.35 * Math.abs(v - 0.5))
  for (const x of [-1.24, -0.42, 0.42, 1.24]) works.beam([x, 0.8, front + 0.08], [x, 1.86, front + 0.08], 0.13, 0.13, TIMBER, { splits: 1 })
  works.beam([-1.4, 1.86, front + 0.08], [1.4, 1.86, front + 0.08], 0.2, 0.2, TIMBER)
  works.chunk([1.2, 0.4, 0.2], TIMBER, { at: put([0, 0.44, front + 0.24]), chips: 0, light: -0.3 })
  for (let i = 0; i < 7; i++) works.beam([-1.08 + i * 0.36, 0.04, front + 0.46], [-1.08 + i * 0.36, 0.86, front + 0.46], 0.335, 0.08, PLANK, { splits: 1, light: works.random(-0.14, 0.1) })
  for (const y of [0.2, 0.68]) works.beam([-1.26, y, front + 0.51], [1.26, y, front + 0.51], 0.09, 0.05, IRON, { splits: 0, ends: IRON })
  works.beam([-1.42, 0.94, front + 0.44], [1.42, 0.97, front + 0.44], 0.24, 0.13, PLANK, { face: [0, 1, 0], splits: 3, light: 0.1 })
  works.beam([-1.38, 0.94, front + 0.2], [1.38, 0.96, front + 0.2], 0.22, 0.12, PLANK, { face: [0, 1, 0], splits: 2 })
  works.lamp([-0.6, 1.4, front + 0.3], 1.1, 0.6).lamp([0.6, 1.4, front + 0.3], 1.1, 0.6)
  // What lies on it: a pot, a parcel, bread.
  works.from(put([-0.85, 1.02, front + 0.4]), () => works.turn([[0.1, 0], [0.18, 0.12], [0.16, 0.24], [0.08, 0.31], [0.11, 0.37]], cloth(0x6a2430, 0xb0483c, 0xe8866a), { sides: 10 }))
  works.from(put([0.02, 1.02, front + 0.42], [0, 14, 0]), () => {
    works.chunk([0.2, 0.13, 0.15], CANVAS, { at: put([0, 0.13, 0]), chips: 3, sharp: 7 })
    works.chunk([0.205, 0.135, 0.028], BRONZE, { at: put([0, 0.13, 0]), chips: 0 })
  })
  works.chunk([0.2, 0.09, 0.12], PLANK, { at: put([0.82, 1.12, front + 0.42], [0, -18, 0]), chips: 0, sharp: 3, light: 0.14 })

  works.from(put([0, 2.04, front + 0.1]), () => awning(works, 3.1, 0.84, 0.4, 8, [cloth(0x233630, 0x46664a, 0x8fa264), LINEN]))
  works.from(put([0, 3.02, 0.82], [-34, 0, 3]), () => sign(works, 0.74, FIELD, () => {
    // A gift, with its ribbon.
    const wrap = cloth(0x7a2028, 0xc0442e, 0xf08a5a)
    works.chunk([0.31, 0.22, 0.09], wrap, { at: put([0, -0.18, 0]), chips: 0 })
    works.chunk([0.37, 0.09, 0.12], wrap, { at: put([0, 0.09, 0]), chips: 0, light: 0.1 })
    works.chunk([0.07, 0.3, 0.135], BRONZE, { at: put([0, -0.12, 0]), chips: 0, light: 0.15 })
    for (const side of [1, -1]) works.tube([[0, 0.18, 0.05, 0.035], [side * 0.2, 0.36, 0.05, 0.05], [side * 0.3, 0.25, 0.05, 0.05], [side * 0.05, 0.17, 0.05, 0.03]], BRONZE, { sides: 6, light: 0.15 })
  }))
  chimney(works, -1.1, -1.15, 2.2, 4.38, 0.52)
  for (const side of [1, -1]) {
    works.from(put([side * 1.6, 1.12, -0.35], [0, side * 90, 0]), () => pane(works, 0.56, 0.54, { shutter: MOSS }))
    works.from(put([side * 1.58, 0, -0.3], [0, side * 90, 0]), () => {
      works.beam([-1.1, 1.92, 0.05], [1.1, 1.92, 0.05], 0.22, 0.22, TIMBER)
      works.beam([0, 2.0, 0.04], [0, 3.1, 0.04], 0.2, 0.17, TIMBER)
      bared(works, [[0.78, 0.7, 0.3, 0.16], [0.62, 0.88, 0.24, 0.15], [-0.8, 0.66, 0.26, 0.18]])
    })
  }
  // Both corners have something: one of them is always seen.
  works.from(put([1.64, 0, 1.0]), () => barrel(works, 0.31, 0.74))
  works.from(put([-1.62, 0, 0.98], [0, 14, 0]), () => crate(works, 0.62, 0.52, 0.62))
  works.from(put([1.38, 1.5, front + 0.62]), () => lantern(works, 0.85))
  return works.finish('free-shop')
}
