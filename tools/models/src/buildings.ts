import { Matrix4, Vector3 } from 'three'
import {
  archway, BEAM, box, CREAM, DARK_STONE, disc, door, FLAT, GOLD, IRON, LAMP, LINEN, NIGHT, PALE_STONE, PALE_WOOD, pane, rising, shard, Site, STONE, tint, WOOD,
} from './joinery.ts'
import type { ToyModel } from './models.ts'
import { ball, block, flat, glow, lathe, plate, put, random, ring, rock, sheet, spike, team, trail, type Dye, type Point } from './toy.ts'

/**
 * The buildings of the city, the tower of the island, the flag of a base and the
 * core of the territory. Who plays sees them from above: a house is its roof, and
 * then its door.
 */

const LINE = 0.018
const FIRE = glow(0xff9a2e)
const HOT = glow(0xffd84f)

/** Wider at the top, turned a little and leaning: built by somebody in a hurry. */
const crooked = (lean: number, twist: number, grow = 0.02) => (p: Vector3): void => {
  const [x, z] = [p.x, p.z]
  const [sin, cos] = [Math.sin(twist * p.y), Math.cos(twist * p.y)]
  const wide = 1 + grow * (p.y - 1.5)
  p.x = (x * cos + z * sin) * wide + lean * p.y * p.y
  p.z = (z * cos - x * sin) * wide
}

interface Roof {
  /** From the ridge to the eaves, across. */
  half: number
  /** Half the length of the ridge, along z. */
  deep: number
  eave: number
  ridge: number
  rows: number
  columns: number
  tiles: Dye
  seed: number
}

/** Two slopes of very large shingles, a ridge that sags and thick boards at its ends. */
function roof(site: Site, { half, deep, eave, ridge, rows, columns, tiles, seed }: Roof): void {
  const spot = (side: number, t: number, z: number) => new Vector3(
    side * half * t,
    // Steep at the ridge and flatter at the eaves, also a little beyond them.
    eave + (ridge - eave) * (t < 1 ? (1 - t) ** 1.22 : (1 - t) * 0.7) + 0.2 * (z / deep) ** 2 * (1 - 0.6 * t),
    z,
  )
  for (const side of [1, -1]) {
    // What is under the shingles, and closes the gaps.
    site.put(sheet((u, t) => spot(side, t, u * deep * 0.97).toArray(), 4, 3, side * 0.12), tint(tiles, 0.62))
    const long = (Math.hypot(half, ridge - eave) / rows) * 1.32
    for (let row = rows - 1; row >= 0; row--) {
      const shift = row % 2 ? 0.5 : 0
      for (let column = 0; column < columns + (shift ? 1 : 0); column++) {
        const n = seed + side * 50 + row * 11 + column
        const isEnd = shift > 0 && (column === 0 || column === columns)
        const middle = shift ? (isEnd ? (column ? columns - 0.25 : 0.25) : column) : column + 0.5
        const wide = ((deep * 2) / columns) * (isEnd ? 0.5 : 1) / 2
        const z = -deep + (middle * deep * 2) / columns
        const [low, high] = [spot(side, (row + 1.06) / rows, z), spot(side, (row + 0.1) / rows, z)]
        const up = high.clone().sub(low).normalize()
        const across = new Vector3(0, 0, -side)
        const out = across.clone().cross(up).normalize()
        const at = new Matrix4().makeBasis(across, up, out).setPosition(low.addScaledVector(out, 0.1 + 0.03 * random(n + 7)))
        const w = wide * 0.97
        const shape = plate([[-w, long], [w, long], [w, long * 0.2], [w * 0.55, 0], [-w * 0.55, 0], [-w, long * 0.2]], 0.12, { cut: 0 })
        // The lower end lies over the row below it.
        const dye = tint(tiles, (row % 2 ? 0.84 : 1.0) + 0.1 * random(n))
        site.put(shape, dye, { at: [at, put([0, 0, 0], [-5 - 2 * random(n + 3), 0, 5 * (random(n + 5) - 0.5)])] })
      }
    }
    for (const end of [1, -1]) {
      const [a, b, c] = [spot(side, 0, end * (deep + 0.02)), spot(side, 0.5, end * (deep + 0.02)), spot(side, 1.07, end * (deep + 0.02))]
      // They cross over the ridge, like horns.
      const top = a.clone().add(a.clone().sub(b).multiplyScalar(0.22))
      site.beam(b.toArray(), top.toArray(), 0.3, 0.17, BEAM, { thin: 0.75 })
      site.beam(b.toArray(), c.toArray(), 0.3, 0.16, BEAM)
    }
  }
  for (const end of [1, -1]) {
    const [a, b] = [spot(1, 0, 0), spot(1, 0, end * (deep - 0.06))]
    site.beam([0, a.y + 0.1, 0], [0, b.y + 0.12, b.z], 0.3, 0.26, tint(tiles, 0.8), { face: [0, 1, 0] })
  }
}

interface Walls {
  half: number
  deep: number
  eave: number
  ridge: number
  dye: Dye
}
/** A room with its gables, on a foot of stone and between four posts. */
function walls(site: Site, { half, deep, eave, ridge, dye }: Walls): void {
  site.put(box(half * 2 + 0.34, 0.34, deep * 2 + 0.34, 0.95), STONE)
  site.put(plate([[-half, 0.2], [half, 0.2], [half, eave], [0, ridge], [-half, eave]], deep * 2, { cut: 0 }), dye)
  for (const x of [1, -1]) for (const z of [1, -1]) site.beam([x * half, 0.2, z * deep], [x * half, eave + 0.1, z * deep], 0.3, 0.3, BEAM)
}

function chimney(site: Site, x: number, z: number, low: number, high: number, wide = 0.62): void {
  site.beam([x, low, z], [x + 0.05, high - 0.16, z], wide, wide, DARK_STONE, { thin: 0.88 })
  site.put(block(wide * 1.26, 0.26, wide * 1.26, 0.06), STONE, { at: put([x + 0.05, high - 0.13, z], [0, 7, 3]) })
  site.put(box(wide * 0.66, 0.03, wide * 0.66), NIGHT, { at: put([x + 0.05, high, z], [0, 7, 3]), isBare: true })
}

function flowers(site: Site, wide: number): void {
  site.put(box(wide, 0.2, 0.26, 1.1), WOOD)
  const colors = [flat(0xff7a9c), flat(0xffd65a), flat(0xff7a9c)]
  colors.forEach((dye, i) => {
    const x = (i - 1) * wide * 0.32
    site.put(rock(0.15, 0.12, 0.13, i + 3), flat(0x4f9a4c), { at: put([x, 0.24, 0]), isBare: true })
    site.put(ball(0.085, 0.07, 0.085, 5), dye, { at: put([x + 0.03, 0.35, 0.05]), isBare: true })
  })
}

function house(): Site {
  const site = new Site({ line: LINE, shade: rising(4.2) }, crooked(0.012, 0.022))
  const [half, deep, eave, ridge] = [1.36, 1.5, 1.75, 3.6]
  walls(site, { half, deep, eave, ridge, dye: flat(0xf2c766) })
  roof(site, { half: 1.72, deep: 1.78, eave: 1.62, ridge: 3.95, rows: 3, columns: 3, tiles: flat(0xb9653f), seed: 3 })
  site.beam([-half, 1.86, deep], [half, 1.8, deep], 0.24, 0.24, BEAM)
  site.beam([0, 1.85, deep], [0, 3.3, deep], 0.22, 0.2, BEAM)
  chimney(site, 0.95, -0.75, 2.2, 4.62)
  site.from(put([-0.5, 0.18, deep + 0.05]), () => door(site, 0.4, 1.38, flat(0x4d9a94), BEAM))
  site.put(block(1.1, 0.2, 0.42, 0.05), PALE_STONE, { at: put([-0.5, 0.1, deep + 0.3], [0, -3, 0]) })
  site.from(put([0.66, 1.08, deep + 0.05], [0, 0, 2]), () => pane(site, 0.46, 0.5, BEAM))
  site.from(put([0.66, 0.56, deep + 0.2]), () => flowers(site, 0.78))
  for (const side of [1, -1]) {
    site.from(put([side * (half + 0.05), 1.0, 0.1], [0, side * 90, side * 2]), () => pane(site, 0.62, 0.56, BEAM, flat(0x4d9a94)))
  }
  // Wood for the winter.
  for (const [z, y] of [[-1.05, 0.2], [-0.67, 0.2], [-0.86, 0.52]] as const) {
    site.beam([half + 0.1, y, z], [half + 0.5, y, z], 0.3, 0.3, WOOD)
    site.put(box(0.2, 0.02, 0.2), PALE_WOOD, { at: put([half + 0.5, y, z], [0, 0, -90]), isBare: true })
  }
  return site
}

/** Stripes of cloth, from a wall at zero towards z, with a hem that hangs. */
function awning(site: Site, wide: number, out: number, drop: number, stripes: number, dyes: readonly [Dye, Dye]): void {
  const one = wide / stripes
  for (let i = 0; i < stripes; i++) {
    const middle = -wide / 2 + one * (i + 0.5)
    site.put(sheet((u, t) => {
      const x = middle + (u * one) / 2
      if (t < 0.7) return [x, -drop * (t / 0.5) * (1 - 0.12 * t), (out * t) / 0.5]
      return [x, -drop - 0.34 + 0.13 * u * u, out + 0.05]
    }, 2, 2, 0.07), dyes[i % 2]!)
  }
  for (const side of [1, -1]) site.beam([side * wide * 0.47, -drop - 0.12, out - 0.06], [side * wide * 0.45, -2.1, out - 0.18], 0.15, 0.15, BEAM)
}

/** A very large round sign that looks at who plays. */
function sign(site: Site, r: number, field: Dye, symbol: () => void): void {
  site.put(disc(r, 0.2, 16), GOLD, { at: FLAT })
  site.put(disc(r * 0.83, 0.1, 16), field, { at: [put([0, 0, 0.09]), FLAT], isBare: true })
  site.from(put([0, 0, 0.17]), symbol)
}

/** The smithy: the house on the left, and a forge as tall as it. */
function shop(): Site {
  const site = new Site({ line: LINE, shade: rising(4) }, crooked(-0.008, -0.018))
  const violet = flat(0x6d55b5)
  // The ridge goes along x: the slope with the sign looks at who plays.
  site.from(put([-0.62, 0, -0.35], [0, -90, 0]), () => {
    walls(site, { half: 1.02, deep: 1.12, eave: 1.8, ridge: 3.1, dye: CREAM })
    roof(site, { half: 1.3, deep: 1.2, eave: 1.8, ridge: 3.5, rows: 2, columns: 3, tiles: violet, seed: 20 })
  })
  const front = 0.67
  site.from(put([-1.05, 0.18, front + 0.05]), () => door(site, 0.36, 1.3, WOOD, BEAM))
  site.from(put([-0.08, 1.02, front + 0.05]), () => pane(site, 0.46, 0.5, BEAM))
  site.from(put([-0.62, 1.86, front + 0.2]), () => awning(site, 2.5, 0.84, 0.42, 6, [flat(0xffb52e), LINEN]))
  site.from(put([-0.62, 2.95, 0.62], [-30, 6, -3]), () => sign(site, 0.7, NIGHT, () => {
    // An anvil.
    site.put(plate([[-0.46, 0.26], [0.3, 0.26], [0.3, 0.1], [0.14, 0], [0.12, -0.16], [0.3, -0.24], [0.3, -0.36], [-0.3, -0.36], [-0.3, -0.24], [-0.12, -0.16], [-0.14, 0], [-0.3, 0.08]], 0.12, { cut: 0.02 }), HOT)
  }))
  // The forge.
  site.from(put([0.9, 0, -0.5]), () => {
    site.put(box(1.06, 1.5, 1.24, 0.94), DARK_STONE)
    site.put(block(1.2, 0.24, 1.36, 0.06), STONE, { at: put([0, 1.52, 0], [0, 2, -1]) })
    site.put(box(1.0, 1.0, 1.1, 0.58), DARK_STONE, { at: put([0, 1.62, 0]) })
    site.beam([0, 2.5, 0], [0.02, 3.78, 0], 0.66, 0.72, DARK_STONE, { thin: 0.94 })
    site.put(block(0.88, 0.28, 0.94, 0.07), STONE, { at: put([0.02, 3.86, 0], [0, -5, 3]) })
    site.put(box(0.5, 0.05, 0.54), FIRE, { at: put([0.02, 3.98, 0], [0, -5, 3]), isBare: true })
    for (const [x, z, turn, wide] of [[0, 0.62, 0, 0.33], [0.53, 0, 90, 0.34]] as const) {
      site.from(put([x, 0.3, z], [0, turn, 0]), () => {
        site.put(plate(archway(wide + 0.14, 1.06, 5), 0.16, { cut: 0 }), STONE)
        site.put(plate(archway(wide, 0.9, 5), 0.06, { cut: 0 }), FIRE, { at: put([0, 0.02, 0.08]), isBare: true })
        site.put(plate([[-wide * 0.7, 0], [wide * 0.7, 0], [wide * 0.55, 0.32], [wide * 0.2, 0.22], [0, 0.6], [-wide * 0.25, 0.24], [-wide * 0.55, 0.42]], 0.05, { cut: 0 }), HOT, { at: put([0, 0.03, 0.12]), isBare: true })
      })
    }
  })
  // The anvil in the yard.
  site.from(put([0.92, 0, 0.98], [0, 28, 0]), () => {
    site.put(lathe([[0.36, 0], [0.31, 0.12], [0.3, 0.44]], { sides: 8 }), WOOD)
    site.put(box(0.44, 0.12, 0.34), IRON, { at: put([0, 0.44, 0]) })
    site.put(box(0.26, 0.2, 0.2, 1.3), IRON, { at: put([0, 0.54, 0]) })
    site.put(box(0.62, 0.2, 0.32), flat(0x7e7ca8), { at: put([-0.04, 0.72, 0]) })
    site.beam([0.24, 0.84, 0], [0.62, 0.88, 0], 0.18, 0.24, flat(0x7e7ca8), { thin: 0.15 })
    site.beam([-0.22, 0.95, 0.05], [0.12, 0.95, -0.04], 0.12, 0.05, HOT, { face: [0, 1, 0] })
  })
  return site
}

/** The workshop of who asks for nothing: a counter open to all. */
function freeShop(): Site {
  const site = new Site({ line: LINE, shade: rising(4.2) }, crooked(0.01, 0.018))
  const green = flat(0x3fa66a)
  site.from(put([0, 0, -0.3], [0, -90, 0]), () => {
    walls(site, { half: 1.15, deep: 1.55, eave: 1.85, ridge: 3.35, dye: CREAM })
    roof(site, { half: 1.45, deep: 1.78, eave: 1.88, ridge: 3.8, rows: 3, columns: 3, tiles: green, seed: 40 })
  })
  const front = 0.85
  // The counter goes along all of the front, and the light is on behind it.
  site.put(box(2.5, 0.92, 0.1), BEAM, { at: put([0, 0.88, front]) })
  site.put(box(2.3, 0.74, 0.1), LAMP, { at: put([0, 0.98, front + 0.04]), isBare: true })
  site.put(box(2.5, 0.78, 0.5), WOOD, { at: put([0, 0.1, front + 0.26]) })
  site.put(box(2.8, 0.16, 0.74), PALE_WOOD, { at: put([0, 0.88, front + 0.32], [0, 0, 1]) })
  site.from(put([-0.75, 1.03, front + 0.4]), () => {
    site.put(ball(0.19, 0.18, 0.19, 8), flat(0xff6f91), { at: put([0, 0.17, 0]) })
    site.put(lathe([[0.07, 0.3], [0.09, 0.46]], { sides: 6 }), LINEN)
  })
  site.put(block(0.44, 0.3, 0.32), flat(0x5b7fe0), { at: put([0.05, 1.2, front + 0.4], [0, 12, 0]) })
  site.put(ball(0.22, 0.2, 0.2, 8), PALE_WOOD, { at: put([0.8, 1.2, front + 0.38]) })
  site.from(put([0, 1.98, front + 0.12]), () => awning(site, 3.3, 0.88, 0.4, 8, [green, LINEN]))
  site.from(put([0, 3.1, 0.82], [-30, 0, 3]), () => sign(site, 0.78, flat(0x236b52), () => {
    // A gift, with its ribbon.
    const wrap = flat(0xff6f91)
    site.put(plate([[-0.34, -0.42], [0.34, -0.42], [0.34, 0.08], [-0.34, 0.08]], 0.12, { cut: 0 }), wrap)
    site.put(plate([[-0.41, 0.03], [0.41, 0.03], [0.41, 0.2], [-0.41, 0.2]], 0.16, { cut: 0 }), wrap)
    site.put(plate([[-0.08, -0.42], [0.08, -0.42], [0.08, 0.2], [-0.08, 0.2]], 0.2, { cut: 0 }), HOT, { isBare: true })
    for (const side of [1, -1]) site.put(plate([[0, 0.18], [side * 0.3, 0.26], [side * 0.27, 0.5], [side * 0.1, 0.46]], 0.12, { cut: 0 }), HOT)
  }))
  chimney(site, -1.1, -1.15, 2.2, 4.4, 0.54)
  for (const side of [1, -1]) {
    site.from(put([side * 1.6, 1.05, -0.45], [0, side * 90, 0]), () => pane(site, 0.6, 0.56, BEAM, green))
  }
  // Both corners have something: one of them is always seen.
  site.put(lathe([[0.25, 0], [0.33, 0.36], [0.26, 0.72]], { sides: 9 }), WOOD, { at: put([1.62, 0, 1.0]) })
  site.put(ring(0.32, 0.045, 9, 4), IRON, { at: put([1.62, 0.36, 1.0], [90, 0, 0]) })
  site.put(disc(0.2, 0.04, 9), PALE_WOOD, { at: put([1.62, 0.73, 1.0]), isBare: true })
  site.put(block(0.62, 0.56, 0.62, 0.05), PALE_WOOD, { at: put([-1.6, 0.28, 0.98], [0, 14, 0]) })
  site.beam([-1.6, 0.0, 1.3], [-1.6, 0.6, 1.3], 0.14, 0.1, WOOD, { isBare: true })
  return site
}

/** The mountain of the game, white on the cloth of a side. */
function mountain(site: Site, size: number, thick: number): void {
  site.put(plate([[-0.5, -0.35], [0.5, -0.35], [0.12, 0.4], [-0.04, 0.14], [-0.17, 0.27]].map(([x, y]) => [x! * size, y! * size] as const), thick, { cut: 0 }), LINEN, { isBare: true })
}

function tower(): Site {
  const site = new Site({ line: LINE, shade: rising(4.6, 0.74, 1.08) }, crooked(0.006, 0.02, 0))
  site.put(lathe([[0.93, 0], [0.9, 0.3], [0.78, 0.42]], { sides: 8 }), DARK_STONE)
  site.put(lathe([[0.72, 0.36], [0.6, 1.4], [0.56, 2.9], [0.8, 3.3], [0.84, 3.62]], { sides: 8, edge: 20 }), STONE)
  // A few stones that stick out say what it is made of.
  for (const [turn, y, r] of [[8, 1.0, 0.6], [92, 1.9, 0.54], [100, 0.75, 0.62], [-6, 2.45, 0.52], [80, 2.6, 0.52], [150, 1.5, 0.56], [-60, 1.7, 0.56]] as const) {
    site.put(block(0.4, 0.24, 0.16, 0.05), PALE_STONE, { at: [put([0, y, 0], [0, turn, 0]), put([0, 0, r])], isBare: true })
  }
  site.put(lathe([[0.86, 3.55], [0.92, 3.62], [0.92, 3.8], [0.84, 3.84]], { sides: 8 }), team(0.95))
  for (let i = 0; i < 8; i++) {
    site.put(box(0.42, 0.42, 0.26, 0.86), i % 2 ? STONE : PALE_STONE, { at: [put([0, 3.8, 0], [0, i * 45, 0]), put([0, 0, 0.73], [0, 0, 5 * (random(i) - 0.5)])] })
  }
  // A hat in the colour of who holds it: it is what is seen from above.
  site.put(lathe([[0.6, 3.8], [0.56, 4.0]], { sides: 8 }), BEAM)
  site.put(lathe([[0.72, 3.92], [0.68, 4.0], [0.3, 4.42], [0.001, 4.86]], { sides: 8, edge: 20 }), team(1))
  site.put(ball(0.12, 0.12, 0.12, 7), GOLD, { at: put([0, 4.86, 0]) })
  site.from(put([0, 0.26, 0.76], [-7, 0, 0]), () => door(site, 0.27, 0.86, WOOD, BEAM))
  for (const turn of [90, 270]) {
    site.from(put([0, 0, 0], [0, turn, 0]), () => {
      site.put(plate(archway(0.19, 0.6, 4), 0.14, { cut: 0 }), BEAM, { at: put([0, 1.75, 0.53]) })
      site.put(plate(archway(0.1, 0.44, 4), 0.06, { cut: 0 }), LAMP, { at: put([0, 1.82, 0.6]), isBare: true })
    })
  }
  // A great cloth looks at who plays, and another at who comes from behind.
  for (const turn of [45, 225]) {
    site.from(put([0, 3.5, 0], [0, turn, 0]), () => {
      site.beam([-0.46, 0, 0.93], [0.46, 0, 0.93], 0.11, 0.11, GOLD)
      const cloth = (half: number, long: number, out: number) => sheet((u, t) => [
        u * half * (1 + 0.1 * t), -t * (long - 0.34 * Math.abs(u) * t), 0.93 + out - 0.05 * Math.sin(t * 5) - 0.13 * t,
      ], 4, 4, 0.05)
      site.put(cloth(0.38, 2.0, 0.03), team(1))
      site.from(put([0, -0.82, 0.9]), () => mountain(site, 0.56, 0.12))
    })
  }
  return site
}

/** The flag of a base. */
function banner(): Site {
  const site = new Site({ line: 0.014, shade: rising(3.5) })
  for (const [x, z, s, seed] of [[0.14, 0.12, 0.23, 1], [-0.15, 0.1, 0.21, 2], [0.02, -0.17, 0.22, 3]] as const) site.put(rock(s, s * 0.9, s, seed), seed === 1 ? STONE : DARK_STONE, { at: put([x, 0.1, z]) })
  site.put(trail([[0.03, 0, 0, 0.085], [-0.02, 1.2, 0, 0.075], [0.02, 2.4, 0, 0.07], [0, 3.3, 0, 0.06]], { sides: 6 }), WOOD)
  for (const y of [0.55, 1.95]) site.put(ring(0.085, 0.035, 8, 5), GOLD, { at: put([0, y, 0], [90, 0, 0]) })
  site.put(spike(0.12, 0.3, 4), GOLD, { at: put([0, 3.26, 0]) })
  site.put(ball(0.11, 0.08, 0.11, 7), GOLD, { at: put([0, 3.26, 0]) })
  // It flies towards the right of the screen, with two tails.
  site.from(put([0, 2.62, 0], [0, 45, 0]), () => {
    const wave = (t: number) => 0.13 * t * Math.sin(t * 6.2)
    site.put(sheet((u, t) => {
      const long = 1.24 - 0.36 * (1 - Math.abs(u))
      return [0.03 + t * long, u * 0.54 * (1 - 0.14 * t) - 0.12 * t * t, wave(t)]
    }, 4, 5, 0.05), team(1))
    site.from(put([0.5, -0.02, 0.04], [0, 4, 0]), () => mountain(site, 0.62, 0.22))
  })
  return site
}

/** The heart of a territory: a crystal held by claws of stone and gold. */
function core(): Site {
  const site = new Site({ line: 0.016, shade: rising(1.2, 0.8) })
  site.put(lathe([[0.53, 0], [0.53, 0.16], [0.46, 0.24]], { sides: 8 }), DARK_STONE)
  site.put(lathe([[0.4, 0.2], [0.34, 0.46]], { sides: 8 }), STONE)
  site.put(disc(0.31, 0.06, 8), glow(0x9ff4ff), { at: put([0, 0.47, 0]), isBare: true })
  for (let i = 0; i < 4; i++) {
    site.from(put([0, 0, 0], [0, i * 90, 0]), () => {
      const claw: readonly Point[] = [[0, 0.1, 0.36], [0, 0.6, 0.41], [0, 1.08, 0.39], [0, 1.42, 0.24]]
      site.put(trail(claw.map(([x, y, z], n) => [x, y, z, [0.14, 0.115, 0.08, 0.01][n]!] as const), { sides: 5, edge: 30 }), i % 2 ? STONE : PALE_STONE)
      site.put(ring(0.12, 0.035, 8, 4), GOLD, { at: put([0, 0.58, 0.41], [96, 0, 0]) })
    })
  }
  const blue = 0x35c8ff
  shard(site, 0.36, 2.62, blue, put([0, 0.46, 0], [0, 12, 2]))
  shard(site, 0.17, 1.15, blue, put([0.17, 0.44, 0.17], [16, 45, 0]))
  shard(site, 0.15, 0.95, blue, put([-0.2, 0.44, 0.1], [0, 10, 17]))
  shard(site, 0.16, 1.3, blue, put([0.16, 0.44, -0.18], [-13, 0, -10]))
  return site
}

export const BUILDINGS: Record<string, ToyModel> = {
  house: { toy: house },
  shop: { toy: shop },
  'free-shop': { toy: freeShop },
  tower: { toy: tower },
  banner: { toy: banner },
  core: { toy: core },
}
