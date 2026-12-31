import type { Matrix4 } from 'three'
import { around, beam, DARK, FRONT, laid, lying, run, spot, standing } from './toy-dungeon.ts'
import { ball, block, flat, gem, glow, lathe, plate, put, ring, rock, Toy, trail, type Dye, type Knot } from './toy.ts'

/** The tower of light: stone as blue as the night, brass, and a pale yellow glow. */
const NIGHT = flat(0x2d3b78)
const STONE = flat(0x4a5fa6)
const PALE_STONE = flat(0x7489cc)
const TIMBER = flat(0x6d5470)
const BRASS = flat(0xe0a63c)
const OLD_BRASS = flat(0xa86f38)
const ROPE = flat(0xd8bd85)
const WOOL = flat(0xe9dfe6)
const GREY_WOOL = flat(0xb0a5c8)
const LAMP = glow(0xfff0a0)
const AMBER = glow(0xffd35c)

function post(): Toy {
  const toy = standing(1.95)
  toy.put(block(0.62, 0.24, 0.62, 0.04), NIGHT, { at: put([0, 0.12, 0]) })
  toy.put(block(0.52, 1.6, 0.52, 0.05), STONE, { at: put([0, 0.98, 0]) })
  toy.put(block(0.58, 0.13, 0.58, 0.03), BRASS, { at: put([0, 1.42, 0]) })
  toy.put(block(0.66, 0.2, 0.66, 0.05), PALE_STONE, { at: put([0, 1.84, 0]) })
  return toy.put(lathe([[0.27, 1.9], [0.24, 1.96], [0.02, 2.04]], { sides: 4 }), NIGHT, { at: put([0, 0, 0], [0, 0, 0]) })
}
/** A few large stones come out of it, under a beam taken from a ship. */
function arm(): Toy {
  const toy = standing(1.95)
  toy.put(run(beam(0, 0.17, 0.3)), NIGHT)
  toy.put(run(beam(0.1, 1.68, 0.24, 0.01)), STONE)
  toy.put(run(beam(1.64, 1.82, 0.29, 0.04)), TIMBER)
  for (const [x, y, s, w] of [[0.37, 0.52, 1, 0.21], [0.36, 1.14, 1, 0.17], [0.36, 0.86, -1, 0.21], [0.37, 1.38, -1, 0.17]] as const) {
    toy.put(block(w, 0.2, 0.08, 0.025), PALE_STONE, { at: put([x, y, s * 0.24], [0, 0, s * 2]), isBare: true })
  }
  return toy
}

/** Links of a chain through some points, one flat and one standing. */
function chain(toy: Toy, points: readonly (readonly [number, number, number])[], r: number): void {
  points.forEach(([x, y, z], i) => {
    const turn = (Math.atan2(x, z) * 180) / Math.PI
    toy.put(ring(r, r * 0.38, 6, 4), BRASS, { at: put([x, y, z], [i % 2 ? 65 : 0, turn, -14], [1.35, 1, 1]) })
  })
}

function column(): Toy {
  const toy = standing(2)
  toy.put(block(0.8, 0.18, 0.8, 0.05), NIGHT, { at: put([0, 0.09, 0]) })
  toy.put(lathe([[0.37, 0.16], [0.35, 0.3], [0.28, 0.36], [0.25, 1.0], [0.265, 1.68], [0.34, 1.88]], { sides: 10 }), STONE)
  toy.put(ring(0.27, 0.05, 12, 5), BRASS, { at: put([0, 1.66, 0], [90, 0, 0]) })
  toy.put(block(0.68, 0.2, 0.68, 0.06), PALE_STONE, { at: put([0, 1.97, 0]) })
  toy.put(gem(0.2, 0.1, 0.2), NIGHT, { at: put([0, 2.07, 0]) })
  chain(toy, around(8, 0.3, 0, -20).map(({ at: [x, , z] }, i) => [x, 0.9 + 0.2 * Math.cos((i / 8) * Math.PI * 2), z] as const), 0.084)
  // A small window of the tower.
  return toy.put(gem(0.075, 0.13, 0.04), LAMP, { at: [FRONT, put([0, 1.34, 0.262])] })
}

function barrel(toy: Toy, at: Matrix4 | Matrix4[], r: number, tall: number, wood: Dye, lid: Dye): void {
  toy.put(lathe([[r * 0.8, 0], [r, tall * 0.35], [r, tall * 0.65], [r * 0.82, tall]], { sides: 10 }), wood, { at })
  for (const t of [0.2, 0.8]) toy.put(lathe([[r * 0.95, tall * (t - 0.075)], [r * 1.05, tall * t], [r * 0.95, tall * (t + 0.075)]], { sides: 10 }), BRASS, { at, isBare: true })
  toy.put(lathe([[r * 0.68, tall - 0.02], [r * 0.66, tall + 0.014]], { sides: 10 }), lid, { at, isBare: true })
}

/** Oil for the lamp: one is open and shines. */
function barrels(): Toy {
  const toy = standing(0.6, 0.78)
  barrel(toy, put([-0.18, 0, -0.18], [0, 20, 3]), 0.23, 0.6, TIMBER, AMBER)
  barrel(toy, put([0.25, 0, -0.1], [0, 50, -3]), 0.18, 0.46, STONE, NIGHT)
  barrel(toy, [put([-0.17, 0.17, 0.24], [0, 62, 0]), put([0, 0, -0.2], [90, 0, 0])], 0.17, 0.44, TIMBER, DARK)
  return toy
}

/** One of the great lenses of the lamp, in its frame. */
function lens(): Toy {
  const toy = standing(1.4)
  toy.put(block(0.78, 0.14, 0.42, 0.045), NIGHT, { at: [FRONT, put([0, 0.07, 0])] })
  toy.put(block(0.5, 0.14, 0.3, 0.04), OLD_BRASS, { at: [FRONT, put([0, 0.2, 0])] })
  for (const s of [1, -1]) toy.put(trail([[s * 0.16, 0.24, 0, 0.07], [s * 0.42, 0.46, 0, 0.06], [s * 0.53, 0.95, 0, 0.05]], { steps: 2, sides: 6 }), OLD_BRASS, { at: FRONT })
  const glass = [FRONT, put([0, 0.98, 0], [-8, 0, 0])]
  toy.put(ring(0.46, 0.062, 16, 5), BRASS, { at: glass })
  // Rings of glass, each one thicker, with the light in the middle.
  const disk = [...glass, put([0, 0, 0], [90, 0, 0])]
  const pane = (r: number, thick: number) => lathe([[r * 0.9, -thick], [r, 0], [r * 0.9, thick]], { sides: 16 })
  toy.put(pane(0.44, 0.03), flat(0x5f9fd0), { at: disk, isBare: true })
  toy.put(pane(0.33, 0.06), flat(0xa9dcf0), { at: disk, isBare: true })
  toy.put(pane(0.21, 0.09), AMBER, { at: disk, isBare: true })
  toy.put(ball(0.12, 0.12, 0.12, 10), LAMP, { at: glass, isBare: true })
  for (const s of [1, -1]) toy.put(ball(0.085, 0.085, 0.085, 8), BRASS, { at: [FRONT, put([s * 0.52, 0.98, 0])] })
  return toy
}

/** The wings of a moth, with an eye on each. The head looks at +y. */
function moth(toy: Toy, at: readonly Matrix4[], size: number, wing: Dye, low: Dye, eye: Dye, open: number): void {
  const s = size
  for (const side of [1, -1]) {
    const on = [...at, put([0, 0, 0], [0, side * open, 0])]
    toy.put(plate([[0, -0.1], [side * 0.5, -0.5], [side * 0.72, -0.25], [side * 0.4, 0.05]].map(([x, y]) => [x! * s, y! * s] as const), 0.05 * s), low, { at: [...on, put([0, 0, -0.03 * s])], isBare: true })
    toy.put(plate([[0, -0.05], [side * 0.62, -0.12], [side * 1, 0.3], [side * 0.92, 0.55], [side * 0.35, 0.36], [0, 0.18]].map(([x, y]) => [x! * s, y! * s] as const), 0.06 * s), wing, { at: on })
    toy.put(ball(0.15 * s, 0.15 * s, 0.04 * s, 8), eye, { at: [...on, put([side * 0.62 * s, 0.2 * s, 0.03 * s])], isBare: true })
    toy.put(ball(0.065 * s, 0.065 * s, 0.04 * s, 6), DARK, { at: [...on, put([side * 0.62 * s, 0.2 * s, 0.06 * s])], isBare: true })
  }
  toy.put(ball(0.11 * s, 0.36 * s, 0.12 * s, 8), low, { at: [...at, put([0, 0, 0.05 * s])] })
}

/** What the great moths came out of, and one that is still there. */
function mothCocoons(): Toy {
  const toy = standing(1.8, 0.72)
  toy.put(spot(0.41, 0.07, 4, 0.1), GREY_WOOL, { at: laid(0, 0.03, 0), isBare: true })
  const nest = (x: number, z: number, r: number, tall: number, lean: number) => {
    // Threads turned many times: it swells between them.
    const knots = [[0.62, 0], [0.98, 0.16], [0.82, 0.28], [1, 0.42], [0.76, 0.54], [0.82, 0.66], [0.48, 0.78], [0.45, 0.87], [0.03, 1]] as const
    const at = put([x, 0.02, z], [0, 45, lean])
    toy.put(lathe(knots.map(([k, t]) => [k * r, t * tall] as const), { sides: 8, edge: 25 }), WOOL, { at })
    return at
  }
  const tall = nest(-0.1, -0.1, 0.3, 1.94, 2)
  const right = nest(0.27, -0.14, 0.17, 0.92, -8)
  const left = nest(-0.2, 0.25, 0.17, 0.72, 8)
  for (const [at, y] of [[right, 0.4], [left, 0.31]] as const) toy.put(ball(0.09, 0.13, 0.05, 8), AMBER, { at: [at, put([0, y, 0.145])], isBare: true })
  toy.put(ball(0.13, 0.27, 0.08, 9), DARK, { at: [tall, put([0, 0.5, 0.245])], isBare: true })
  moth(toy, [tall, put([0.05, 1.2, 0.27], [-18, 0, -42])], 0.36, GREY_WOOL, OLD_BRASS, BRASS, -14)
  return toy
}

/** What holds a brazier: its own plinth comes out of the middle of this one. */
function plinth(): Toy {
  const toy = standing(0.2, 0.85)
  toy.put(lathe([[0.46, 0], [0.475, 0.06], [0.445, 0.11]], { sides: 8 }), NIGHT)
  toy.put(lathe([[0.39, 0.08], [0.39, 0.19], [0.36, 0.225]], { sides: 8 }), STONE)
  toy.put(ring(0.4, 0.028, 8, 4), BRASS, { at: put([0, 0.15, 0], [90, 22.5, 0]), isBare: true })
  for (const { at, turn } of around(4, 0.41, 0.13, 45)) toy.put(block(0.13, 0.16, 0.09, 0.03), PALE_STONE, { at: put(at, [0, turn, 0]) })
  return toy
}

/** A heap of nets with its floats. */
function nets(): Toy {
  const toy = standing(0.45, 0.8)
  toy.put(lathe([[0.42, 0], [0.4, 0.07], [0.27, 0.22], [0.13, 0.36], [0.02, 0.4]], { sides: 10, edge: 70 }), NIGHT)
  // Large meshes, that go around the heap both ways.
  for (const way of [1, -1]) for (const { turn } of around(5, 1)) {
    const knots = ([[0.42, 0.05], [0.35, 0.16], [0.22, 0.3], [0.05, 0.41]] as const).map(([r, y], i): Knot => {
      const a = (turn * Math.PI) / 180 + way * i * 0.42
      return [Math.sin(a) * r, y, Math.cos(a) * r, 0.024]
    })
    toy.put(trail(knots, { sides: 4 }), ROPE, { isBare: true })
  }
  toy.put(ring(0.41, 0.045, 14, 5), ROPE, { at: put([0, 0.045, 0], [90, 0, 0]) })
  for (const [x, y, z, r, dye] of [[0.23, 0.2, 0.2, 0.115, AMBER], [-0.15, 0.3, 0.13, 0.1, BRASS], [0.16, 0.3, -0.12, 0.095, BRASS]] as const) {
    toy.put(ball(r, r, r, 8), dye, { at: put([x, y, z]) })
    toy.put(ring(r, 0.02, 10, 4), dye === AMBER ? ROPE : NIGHT, { at: put([x, y, z], [70, 45, 0]), isBare: true })
  }
  return toy
}

/** A coil of rope with its anchor. */
function coil(): Toy {
  const toy = standing(0.4, 0.8)
  const rope = [ROPE, flat(0xb8976a)]
  for (const [i, [y, r]] of ([[0.075, 0.33], [0.19, 0.31], [0.29, 0.285]] as const).entries()) {
    toy.put(ring(r, 0.075, 14, 5), rope[i % 2]!, { at: put([i * 0.015, y, 0], [90, 0, 0]) })
  }
  toy.put(lathe([[0.3, 0], [0.28, 0.12]], { sides: 10 }), DARK, { isBare: true })
  // It lies on the coil, with its arms towards who plays.
  const at = [FRONT, put([0, 0.36, 0.26], [-86, 0, 0])]
  toy.put(trail([[0, 0, 0, 0.045], [0, 0.42, 0, 0.036]], { sides: 6 }), BRASS, { at })
  toy.put(trail([[-0.23, 0.16, 0, 0.012], [-0.19, 0.06, 0, 0.05], [0, 0, 0, 0.056], [0.19, 0.06, 0, 0.05], [0.23, 0.16, 0, 0.012]], { sides: 6, steps: 2 }), BRASS, { at })
  toy.put(trail([[-0.13, 0.34, 0, 0.034], [0.13, 0.34, 0, 0.034]], { sides: 6 }), OLD_BRASS, { at })
  return toy.put(ring(0.062, 0.025, 9, 4), BRASS, { at: [...at, put([0, 0.48, 0])] })
}

/** Still water, with the sky in it. */
function puddle(): Toy {
  const toy = lying()
  toy.put(spot(0.4, 0.03, 7, 0.15), NIGHT, { at: laid(0, 0.012, 0), isBare: true })
  toy.put(spot(0.33, 0.03, 7, 0.16), flat(0x3f62b4), { at: laid(0, 0.02, 0), isBare: true })
  // One large gleam on the side of the light, and a small one.
  toy.put(plate([[-0.2, 0.02], [-0.08, 0.15], [0.12, 0.17], [-0.02, 0.09], [-0.13, -0.02]], 0.01, { cut: 0, isRound: true }), flat(0x9cc4ee), { at: laid(-0.02, 0.038, 0.02, 8), isBare: true })
  toy.put(plate([[0.1, -0.16], [0.2, -0.05], [0.13, -0.07]], 0.01, { cut: 0 }), flat(0x9cc4ee), { at: laid(0, 0.038, 0), isBare: true })
  for (const [x, z, r] of [[0.38, 0.1, 0.07], [-0.3, -0.28, 0.08]] as const) toy.put(rock(r, 0.045, r * 0.8, 6, 0.2, 0), STONE, { at: put([x, 0.01, z]) })
  return toy
}

/** What the moths leave: dust, and one of them. */
function dust(): Toy {
  const toy = lying()
  toy.put(spot(0.37, 0.03, 9, 0.17), flat(0x5b5c92), { at: laid(0, 0.012, 0), isBare: true })
  toy.put(spot(0.12, 0.03, 3, 0.2), flat(0x7d7cb0), { at: laid(-0.22, 0.022, -0.1), isBare: true })
  moth(toy, [...laid(0.02, 0.07, 0.02, 20)], 0.36, GREY_WOOL, flat(0x837aa8), BRASS, 8)
  return toy
}

export const LIGHT = {
  'tower-post': post, 'tower-arm': arm,
  'light-1': column, 'light-2': barrels, 'light-3': lens, 'light-4': mothCocoons, 'light-5': plinth,
  'light-6': nets, 'light-7': coil, 'light-8': puddle, 'light-9': dust,
} satisfies Record<string, () => Toy>
