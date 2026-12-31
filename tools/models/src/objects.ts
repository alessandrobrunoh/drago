import {
  archway, BEAM, box, DARK_STONE, disc, FLAT, GOLD, IRON, LAMP, LINEN, mix, NIGHT, PALE_STONE, PALE_WOOD, Pit, rising, Site, STONE, tint, WOOD,
} from './joinery.ts'
import type { ToyModel } from './models.ts'
import { ball, block, flat, gem, glow, lathe, plate, put, random, ring, rock, spike, trail, type Dye, type Knot } from './toy.ts'

/** Walls of wood, chests, ways between the floors and small things. */

const LINE = 0.015
const LOG = flat(0x9a5f45)
const ROPE = flat(0xf0c479)
const VIOLET = glow(0xc07bff)
const ICE = glow(0x62dcff)
/** Half a tile, where the pieces of a wall meet, and a little more to leave no line. */
const MEET = 0.508

// ---- Walls --------------------------------------------------------------------

/** A trunk with a point, paler where the axe cut it. */
function stake(site: Site, x: number, r: number, tall: number, turn: number): void {
  const at = put([x, 0, 0], [0, turn, 0])
  site.put(lathe([[r * 1.08, 0], [r * 0.98, tall * 0.5], [r, tall - r * 1.9]], { sides: 7 }), LOG, { at })
  site.put(lathe([[r * 1.0, tall - r * 1.9], [r * 0.001, tall]], { sides: 7, edge: 20 }), PALE_WOOD, { at })
}
const RAILS = [0.6, 1.34]

/** A beam up to the side of the tile. The last bit covers the dark line of the one that it meets. */
function rail(site: Site, y: number, z: number, tall: number, deep: number, dye: Dye): void {
  site.beam([0, y, z], [MEET, y, z], tall, deep, dye)
  site.beam([MEET - 0.05, y, z], [MEET, y, z], tall + 0.02, deep + 0.02, dye, { isBare: true })
}

function palisadePost(): Site {
  const site = new Site({ line: LINE, shade: rising(2) })
  stake(site, 0, 0.2, 2.02, 10)
  for (const y of RAILS) site.put(lathe([[0.23, y - 0.1], [0.25, y], [0.23, y + 0.1]], { sides: 7, edge: 20 }), ROPE, { at: put([0, 0, 0], [0, 10, 0]) })
  return site
}
function palisadeArm(): Site {
  const site = new Site({ line: LINE, shade: rising(2) })
  // The trunks of a run are all a third of a tile apart.
  stake(site, 0.335, 0.165, 1.84, 30)
  for (const y of RAILS) for (const z of [0.18, -0.18]) rail(site, y, z, 0.17, 0.09, BEAM)
  return site
}

/** Squared and capped with gold: nobody takes it for the wall. */
function gatePost(): Site {
  const site = new Site({ line: LINE, shade: rising(2) })
  site.put(box(0.34, 0.24, 0.34), DARK_STONE)
  site.put(box(0.27, 1.5, 0.27), WOOD, { at: put([0, 0.22, 0]) })
  site.put(box(0.33, 0.17, 0.33), IRON, { at: put([0, 0.86, 0]) })
  site.put(block(0.34, 0.18, 0.34, 0.04), IRON, { at: put([0, 1.74, 0]) })
  site.put(gem(0.15, 0.2, 0.15), GOLD, { at: put([0, 1.81, 0]) })
  return site
}
function gateArm(): Site {
  const site = new Site({ line: LINE, shade: rising(1.8) })
  const board = flat(0xf0ad3e)
  // The second board goes on in the next tile.
  site.beam([0.14, 0.16, 0], [0.14, 1.6, 0], 0.215, 0.1, tint(board, 0.93))
  site.beam([0.385, 0.16, 0], [0.385, 1.72, 0], 0.246, 0.1, board)
  for (const y of [0.38, 1.3]) rail(site, y, 0, 0.2, 0.19, IRON)
  for (const z of [1, -1]) for (const y of [0.38, 1.3]) site.put(ball(0.055, 0.055, 0.03, 6), GOLD, { at: put([0.26, y, z * 0.1]), isBare: true })
  return site
}

// ---- Chests -------------------------------------------------------------------

/** A round lid with few sides, or a band around it (`grow` larger). Its back is at zero, and it goes towards +z. */
function barrel(site: Site, x: number, wide: number, deep: number, tall: number, dye: Dye, grow = 0): void {
  const sides = 6
  const line = Array.from({ length: sides + 1 }, (_, i): [number, number] => {
    const angle = (i / sides) * Math.PI
    return [Math.cos(angle) * (deep / 2 + grow), 0.07 + Math.sin(angle) * (tall - 0.07 + grow)]
  })
  // A band goes a little lower than the wood: two faces in the same place flicker.
  const low = -0.3 * grow
  // Turned so that the drawing goes along z.
  site.put(plate([[deep / 2 + grow, low], ...line, [-deep / 2 - grow, low]], wide, { cut: 0 }), dye, { at: put([x, 0, deep / 2], [0, -90, 0]) })
}

/** Where the hinge is on the chest, in metres of the game. */
export const HINGE = [0, 0.4, -0.29] as const
const CHEST_WOOD = flat(0xd9613a)

function chest(): Site {
  const site = new Site({ line: LINE, shade: rising(0.45, 0.82) })
  const [w, deep, tall] = [0.86, 0.58, 0.4]
  site.put(box(w - 0.04, 0.3, deep - 0.04), CHEST_WOOD)
  // The rim stands around the gold.
  for (const z of [1, -1]) site.beam([-w / 2, tall - 0.06, z * (deep / 2 - 0.04)], [w / 2, tall - 0.06, z * (deep / 2 - 0.04)], 0.12, 0.08, GOLD)
  for (const x of [1, -1]) {
    site.beam([x * (w / 2 - 0.04), tall - 0.06, 0.08 - deep / 2], [x * (w / 2 - 0.04), tall - 0.06, deep / 2 - 0.08], 0.08, 0.12, GOLD, { face: [0, 1, 0] })
    for (const z of [1, -1]) site.put(box(0.13, 0.32, 0.13), GOLD, { at: put([x * (w / 2 - 0.05), 0, z * (deep / 2 - 0.05)]) })
    site.put(ring(0.08, 0.026, 8, 5), IRON, { at: put([x * (w / 2 + 0.02), 0.2, 0], [0, 90, 0]) })
  }
  site.put(ball(0.35, 0.16, 0.2, 9), glow(0xffcf3f), { at: put([0, 0.32, 0]), isBare: true })
  for (const [x, z, turn] of [[-0.2, 0.06, 20], [0.02, 0.11, -25], [0.2, -0.03, 15]] as const) site.put(disc(0.075, 0.03, 8), glow(0xffef9a), { at: put([x, 0.43, z], [turn, 0, turn]), isBare: true })
  site.put(gem(0.075, 0.085), glow(0xff5f8a), { at: put([0.12, 0.45, 0.07], [0, 20, 15]) })
  site.put(gem(0.065, 0.075), ICE, { at: put([-0.1, 0.45, -0.05], [0, 0, -15]) })
  site.put(box(0.24, 0.24, 0.06), GOLD, { at: put([0, 0.13, deep / 2]) })
  site.put(box(0.06, 0.12, 0.03), NIGHT, { at: put([0, 0.17, deep / 2 + 0.03]), isBare: true })
  return site
}
/** Its zero is the hinge: it goes from there towards +z. */
function chestLid(): Site {
  const site = new Site({ line: LINE, shade: ({ y }) => 0.95 + 0.4 * Math.max(0, y) })
  barrel(site, 0, 0.82, 0.58, 0.24, CHEST_WOOD)
  for (const x of [0.38, -0.38]) barrel(site, x, 0.13, 0.58, 0.24, GOLD, 0.025)
  site.put(box(0.6, 0.02, 0.46), NIGHT, { at: put([0, -0.012, 0.29]), isBare: true })
  site.put(box(0.17, 0.2, 0.06), GOLD, { at: put([0, -0.06, 0.6]) })
  return site
}

/** The chest of the bank: iron, and a lock like a sun. */
function vault(): Site {
  const site = new Site({ line: LINE, shade: rising(0.8, 0.82) })
  const steel = flat(0x5d86c9)
  const [w, deep] = [0.9, 0.68]
  site.put(box(1.0, 0.12, 0.8, 0.96), DARK_STONE)
  site.put(box(w, 0.42, deep), steel, { at: put([0, 0.1, 0]) })
  site.from(put([0, 0.54, -deep / 2]), () => {
    barrel(site, 0, w, deep, 0.29, steel)
    for (const x of [0.36, -0.36]) barrel(site, x, 0.17, deep, 0.29, GOLD, 0.03)
  })
  site.put(box(w + 0.05, 0.1, deep + 0.05), IRON, { at: put([0, 0.46, 0]) })
  for (const x of [0.36, -0.36]) site.put(box(0.17, 0.37, deep + 0.06), GOLD, { at: put([x, 0.1, 0]) })
  site.from(put([0, 0.44, deep / 2 + 0.05]), () => {
    for (let i = 0; i < 8; i++) site.put(spike(0.065, 0.13, 4), GOLD, { at: [put([0, 0, 0], [0, 0, i * 45]), put([0, 0.13, 0], [0, 0, 0], [1, 1, 0.5])], isBare: true })
    site.put(disc(0.17, 0.1, 12), GOLD, { at: FLAT })
    site.put(disc(0.105, 0.04, 10), NIGHT, { at: [put([0, 0, 0.05]), FLAT], isBare: true })
    site.put(gem(0.05, 0.075, 0.03), ICE, { at: put([0, 0, 0.07]), isBare: true })
  })
  return site
}

// ---- Ways ---------------------------------------------------------------------

/** The arch of a dungeon. The magic in it is of the game. */
function portal(): Site {
  const site = new Site({ line: LINE, shade: rising(2.4) })
  site.put(box(1.94, 0.13, 0.8, 0.97), DARK_STONE)
  site.put(box(1.66, 0.12, 0.58, 0.97), STONE, { at: put([0, 0.12, 0]) })
  const rune = (at: readonly Parameters<typeof put>[]) => {
    const list = at.map((one) => put(...one))
    for (const z of [1, -1]) site.put(gem(0.1, 0.16, 0.05), VIOLET, { at: [...list, put([0, 0, z * 0.215])], isBare: true })
  }
  for (const side of [1, -1]) {
    site.put(block(0.4, 0.62, 0.5, 0.06), DARK_STONE, { at: put([side * 0.77, 0.5, 0], [0, 0, side * 1.5]) })
    site.put(block(0.34, 0.6, 0.42, 0.06), STONE, { at: put([side * 0.77, 1.08, 0], [0, side * 3, -side * 2]) })
    rune([[[side * 0.77, 1.08, 0]]])
  }
  const count = 5
  for (let i = 0; i < count; i++) {
    const angle = ((i + 0.5) / count) * Math.PI
    const isKey = i === 2
    const at: Parameters<typeof put> = [[Math.cos(angle) * 0.78, 1.38 + Math.sin(angle) * 0.78, 0], [0, 0, (angle * 180) / Math.PI - 90]]
    const [a, b] = [0.6, 0.6 + (isKey ? 0.42 : 0.34)].map((r) => Math.tan(Math.PI / count / 2) * r)
    const [low, high] = [-0.16, isKey ? 0.28 : 0.18]
    site.put(plate([[-a!, low], [a!, low], [b!, high], [-b!, high]], isKey ? 0.54 : 0.42, { cut: 0.03 }), isKey ? GOLD : i % 2 ? PALE_STONE : STONE, { at: put(...at) })
    if (isKey) {
      for (const z of [1, -1]) site.put(gem(0.13, 0.17, 0.08), VIOLET, { at: [put(...at), put([0, 0.06, z * 0.27])] })
    } else rune([at])
  }
  for (const side of [1, -1]) site.put(trail([[side * 0.36, 2.02, 0, 0.14], [side * 0.5, 2.26, 0, 0.11], [side * 0.46, 2.56, 0, 0.01]], { steps: 2, sides: 6 }), LINEN)
  return site
}

const LAMP_POST = (site: Site, x: number, z: number, tall: number): void => {
  site.put(box(0.25, tall, 0.25, 0.9), DARK_STONE, { at: put([x, 0, z]) })
  site.put(box(0.31, 0.09, 0.31), GOLD, { at: put([x, tall, z]) })
  site.put(gem(0.11, 0.15), LAMP, { at: put([x, tall + 0.2, z]) })
}

function stairsDown(): Site {
  const site = new Site({ line: LINE, shade: rising(0.5, 0.9) })
  const [a, b, count] = [0.76, 0.53, 6]
  const [run, drop] = [(a * 2) / count, 0.125]
  const pit = new Pit(site, [[-a, b], [a, b], [a, -b], [-a, -b]], drop * (count + 1.5))
  const deepest = -drop * (count + 1.5)
  for (let i = 0; i < count; i++) {
    const [right, left, y] = [a - i * run, a - (i + 1) * run, -drop * (i + 0.6)]
    const night = i / (count - 0.4)
    pit.face([[left, y, b], [right, y, b], [right, y, -b], [left, y, -b]], mix(PALE_STONE, NIGHT, night))
    pit.face([[left, y, -b], [right, y, -b], [right, 0, -b], [left, 0, -b]], mix(DARK_STONE, NIGHT, 0.2 + night * 0.7))
  }
  pit.face([[-a, deepest, b], [-a, deepest, -b], [-a, 0, -b], [-a, 0, b]], NIGHT)
  // The border: long stones, higher behind.
  site.beam([-0.94, 0.09, -b - 0.12], [0.96, 0.09, -b - 0.12], 0.26, 0.24, STONE)
  site.beam([-a - 0.1, 0.1, -b - 0.2], [-a - 0.1, 0.1, b + 0.2], 0.22, 0.28, tint(STONE, 0.92), { face: [0, 1, 0] })
  site.beam([-0.94, 0.04, b + 0.12], [0.96, 0.04, b + 0.12], 0.14, 0.23, STONE)
  site.beam([a + 0.1, 0.02, -b], [a + 0.1, 0.02, b], 0.22, 0.07, PALE_STONE, { face: [0, 1, 0] })
  for (const z of [1, -1]) LAMP_POST(site, a + 0.1, z * (b + 0.12), 0.36)
  return site
}

function stairsUp(): Site {
  const site = new Site({ line: LINE, shade: rising(2.4) })
  const count = 5
  const [run, rise] = [0.27, 0.2]
  for (let i = 0; i < count; i++) {
    const front = 0.96 - i * run
    // The step is paler than what is under it.
    site.put(box(1.42, rise * i + rise - 0.09, front + 0.62), DARK_STONE, { at: put([0, 0, (front - 0.62) / 2]), isBare: true })
    site.put(box(1.4, 0.11, run + 0.08), PALE_STONE, { at: put([0, (i + 1) * rise - 0.11, front - run / 2 + 0.02], [0, 1.5 * (random(i) - 0.5), 0]) })
  }
  const top = count * rise
  // The door where they go, with light behind it.
  site.put(box(1.72, 1.86, 0.34, 0.95), STONE, { at: put([0, 0.0, -0.8]) })
  site.put(box(1.72, 0.55, 0.34), STONE, { at: put([0, 1.84, -0.8]) })
  site.from(put([0, top, -0.62]), () => {
    site.put(plate(archway(0.56, 1.28, 6), 0.14, { cut: 0 }), DARK_STONE)
    site.put(plate(archway(0.4, 1.1, 6), 0.08, { cut: 0 }), LAMP, { at: put([0, 0, 0.05]), isBare: true })
    site.put(plate(archway(0.24, 0.8, 6), 0.04, { cut: 0 }), glow(0xfff2b8), { at: put([0, 0, 0.09]), isBare: true })
  })
  site.put(block(1.92, 0.22, 0.5, 0.05), PALE_STONE, { at: put([0, 2.48, -0.76], [0, 0, 1]) })
  for (const x of [-0.7, 0, 0.7]) site.put(box(0.36, 0.24, 0.4, 0.85), STONE, { at: put([x, 2.52, -0.76]) })
  for (const side of [1, -1]) {
    // A wall comes down on both sides, in two large steps.
    site.put(box(0.24, 0.46, 0.56), DARK_STONE, { at: put([side * 0.83, 0, 0.62]) })
    site.put(box(0.24, 0.94, 0.98), DARK_STONE, { at: put([side * 0.83, 0, -0.14]) })
    site.put(box(0.28, 0.1, 0.6), GOLD, { at: put([side * 0.83, 0.44, 0.64]) })
    site.put(box(0.28, 0.1, 0.92), GOLD, { at: put([side * 0.83, 0.92, -0.12]) })
  }
  return site
}

/** The floor fell in: there is only night down there. */
function hole(): Site {
  const site = new Site({ line: LINE, shade: rising(0.3, 0.88) })
  const count = 9
  const mouth = Array.from({ length: count }, (_, i): [number, number] => {
    const angle = (i / count) * Math.PI * 2
    const r = 0.77 + 0.03 * Math.sin(i * 2.6)
    return [Math.sin(angle) * r, Math.cos(angle) * r]
  })
  const pit = new Pit(site, mouth, 3)
  const night = flat(0x1a1236)
  for (const [low, high, dye] of [[-0.3, 0, flat(0x8a5a55)], [-0.72, -0.3, flat(0x5b3a5c)], [-3, -0.72, night]] as const) {
    mouth.forEach(([x, z], i) => {
      const [nx, nz] = mouth[(i + 1) % count]!
      // It looks inwards.
      pit.face([[nx, low, nz], [x, low, z], [x, high, z], [nx, high, nz]], tint(dye, i % 2 ? 1 : 0.88))
    })
  }
  // Slabs that broke, tilted towards the pit.
  for (let i = 0; i < count; i++) {
    const angle = ((i + 0.5) / count) * Math.PI * 2
    const at = [put([Math.sin(angle) * 0.79, 0.04, Math.cos(angle) * 0.79], [0, (angle * 180) / Math.PI, 0]), put([0, 0, 0], [8 + 8 * random(i), 14 * (random(i + 20) - 0.5), 0])]
    site.put(box(0.5 + 0.1 * random(i + 9), 0.13, 0.3, 0.9), [STONE, PALE_STONE, DARK_STONE][i % 3]!, { at })
  }
  // Boards that did not hold.
  site.beam([-0.92, 0.17, 0.3], [-0.12, 0.13, 0.42], 0.2, 0.08, PALE_WOOD, { face: [0, 1, 0], thin: 0.7 })
  site.beam([0.3, 0.17, -0.9], [0.16, 0.12, -0.22], 0.2, 0.08, WOOD, { face: [0, 1, 0], thin: 0.6 })
  return site
}

/** A rope from the floor above, with knots to climb it. */
function climbingRope(): Site {
  const site = new Site({ line: LINE, shade: rising(1.5, 0.88) })
  for (const [x, z, s, seed] of [[-0.5, 0.2, 0.22, 1], [0.46, 0.34, 0.2, 2], [0.3, -0.5, 0.24, 3], [-0.36, -0.46, 0.2, 4], [0.02, 0.6, 0.16, 5]] as const) site.put(rock(s, s * 0.75, s, seed, 0.22, 0), seed % 2 ? STONE : DARK_STONE, { at: put([x, s * 0.4, z]) })
  const line = Array.from({ length: 7 }, (_, i): Knot => [0.06 * Math.sin(i * 1.3), 0.1 + i * 0.545, 0.05 * Math.cos(i * 1.7), 0.075])
  site.put(trail(line, { sides: 6 }), ROPE)
  for (const [x, y, z] of line.slice(1, 6)) site.put(ball(0.145, 0.12, 0.145, 6), GOLD, { at: put([x, y, z]) })
  // The rest of it lies on the ground.
  for (const [r, y] of [[0.32, 0.08], [0.25, 0.2]] as const) site.put(ring(r, 0.078, 10, 5), ROPE, { at: put([0.02, y, 0.02], [90, 0, 0]) })
  return site
}

function trapdoor(): Site {
  const site = new Site({ line: LINE, shade: rising(0.35, 0.86) })
  site.put(box(1.5, 0.03, 1.5), NIGHT, { isBare: true })
  for (let i = 0; i < 4; i++) {
    site.from(put([0, 0, 0], [0, i * 90, 0]), () => {
      site.put(box(0.8, 0.15, 0.22, 0.94), STONE, { at: put([-0.32, 0, 0.83]) })
      site.put(box(0.84, 0.18, 0.22, 0.94), DARK_STONE, { at: put([0.52, 0, 0.83]) })
    })
  }
  // Two leaves of three boards: one is not quite closed.
  for (const side of [1, -1]) {
    site.from(put([side * 0.7, 0.1, 0], [0, 0, side === 1 ? -13 : 0]), () => {
      for (let i = 0; i < 3; i++) site.put(box(0.7, 0.08, 0.45), tint(flat(0xe0913f), [1, 0.88, 0.96][i]!), { at: put([-side * 0.355, 0, (i - 1) * 0.475]) })
      for (const z of [0.42, -0.42]) site.put(box(0.6, 0.05, 0.15), IRON, { at: put([-side * 0.32, 0.075, z]) })
      site.put(ring(0.13, 0.036, 10, 5), GOLD, { at: put([-side * 0.52, 0.12, 0], [90, 0, 0]) })
    })
  }
  return site
}

// ---- Small things -------------------------------------------------------------

/** A bowl of coals that are out: the flame is of the game. */
function brazier(): Site {
  const site = new Site({ line: LINE, shade: rising(1, 0.8) })
  site.put(lathe([[0.38, 0], [0.36, 0.13], [0.2, 0.2]], { sides: 8 }), DARK_STONE)
  site.put(lathe([[0.16, 0.16], [0.1, 0.4], [0.13, 0.62]], { sides: 7 }), IRON)
  site.put(ring(0.12, 0.045, 8, 5), GOLD, { at: put([0, 0.42, 0], [90, 0, 0]) })
  site.put(lathe([[0.12, 0.58], [0.31, 0.72], [0.36, 0.92]], { sides: 8 }), IRON)
  site.put(ring(0.345, 0.05, 8, 5), GOLD, { at: put([0, 0.93, 0], [90, 22.5, 0]) })
  for (let i = 0; i < 4; i++) site.put(spike(0.06, 0.18, 4), GOLD, { at: [put([0, 0.93, 0], [0, i * 90, 0]), put([0, 0, 0.34], [10, 0, 0])] })
  for (const [x, z, seed] of [[0.12, 0.08, 1], [-0.13, 0.07, 2], [0, -0.14, 3], [0.0, 0.0, 4]] as const) site.put(rock(0.15, 0.11, 0.14, seed), NIGHT, { at: put([x, 0.92 + (seed === 4 ? 0.04 : 0), z]), isBare: true })
  return site
}

/** What somebody carried when they fell. */
function sack(): Site {
  const site = new Site({ line: 0.011, shade: rising(0.35, 0.82) })
  const cloth = flat(0xd9a066)
  site.put(lathe([[0.12, 0], [0.175, 0.07], [0.165, 0.17], [0.09, 0.26], [0.045, 0.29]], { sides: 9, edge: 60 }), cloth)
  site.from(put([0, 0.285, 0], [0, 0, -14]), () => {
    site.put(lathe([[0.04, 0], [0.095, 0.11], [0.05, 0.09]], { sides: 7 }), cloth)
    site.put(ring(0.05, 0.022, 8, 5), flat(0xd8434f), { at: put([0, 0.005, 0], [90, 0, 0]) })
  })
  for (const [x, z, turn] of [[0.16, 0.12, 12], [0.08, 0.17, -14]] as const) site.put(disc(0.05, 0.022, 8), GOLD, { at: put([x, 0.022, z], [turn, 0, turn]) })
  site.put(gem(0.035, 0.05), ICE, { at: put([0.16, 0.05, 0.03], [0, 0, 20]) })
  return site
}

function pile(): Site {
  const site = new Site({ line: 0.01, shade: rising(0.18, 0.88) })
  // A shield below, then a book, a flask and coins.
  site.put(lathe([[0.17, 0], [0.165, 0.03], [0.09, 0.055]], { sides: 10 }), flat(0x7f8fd0), { at: put([-0.02, 0, 0]) })
  site.from(put([-0.07, 0.05, -0.03], [0, 28, 5]), () => {
    site.put(box(0.17, 0.055, 0.12), LINEN)
    site.put(box(0.18, 0.02, 0.14), flat(0xd8434f), { at: put([0, 0.05, 0]) })
  })
  site.from(put([0.08, 0.05, -0.05], [0, 0, -8]), () => {
    site.put(ball(0.06, 0.055, 0.06, 8), glow(0xff5f8a), { at: put([0, 0.045, 0]) })
    site.put(lathe([[0.022, 0.09], [0.028, 0.145]], { sides: 6 }), WOOD)
  })
  for (const [x, y, z, turn] of [[0.03, 0.06, 0.1, 6], [0.1, 0.03, 0.09, -14], [-0.07, 0.05, 0.12, 14]] as const) site.put(disc(0.045, 0.024, 8), GOLD, { at: put([x, y, z], [turn, 0, turn]) })
  return site
}

export const OBJECTS: Record<string, ToyModel> = {
  'palisade-post': { toy: palisadePost },
  'palisade-arm': { toy: palisadeArm },
  'gate-post': { toy: gatePost },
  'gate-arm': { toy: gateArm },
  vault: { toy: vault },
  chest: { toy: chest },
  'chest-lid': { toy: chestLid },
  portal: { toy: portal },
  'stairs-down': { toy: stairsDown },
  'stairs-up': { toy: stairsUp },
  hole: { toy: hole },
  rope: { toy: climbingRope },
  trapdoor: { toy: trapdoor },
  brazier: { toy: brazier },
  sack: { toy: sack },
  pile: { toy: pile },
}
