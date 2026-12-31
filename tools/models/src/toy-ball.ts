import type { Matrix4 } from 'three'
import { around, beam, DARK, FRONT, laid, lying, pillow, run, spot, standing } from './toy-dungeon.ts'
import { ball, block, flat, gem, glow, lathe, plate, put, Toy, trail, type Dye, type Knot } from './toy.ts'

/** The masked ball: deep violet, red velvet and gold. */
const VIOLET = flat(0x5a3399)
const DEEP = flat(0x38206b)
const LILAC = flat(0x8a5fd0)
const VELVET = flat(0xc4264a)
const DARK_VELVET = flat(0x8c1a40)
const GOLD = flat(0xf4b53c)
const OLD_GOLD = flat(0xbf7a34)
const CREAM = flat(0xf8ebdf)
const ROSE = flat(0xf0a3b4)
const FLAME = glow(0xffc84a)
const BRIGHT = glow(0xfff2b0)

function post(): Toy {
  const toy = standing(2)
  toy.put(block(0.64, 0.24, 0.64, 0.05), DEEP, { at: put([0, 0.12, 0]) })
  toy.put(block(0.54, 1.6, 0.54, 0.05), VIOLET, { at: put([0, 1.0, 0]) })
  for (const { at, turn } of around(4, 0.27, 1)) toy.put(gem(0.11, 0.26, 0.045), GOLD, { at: put(at, [0, turn, 0]), isBare: true })
  toy.put(lathe([[0.36, 1.72], [0.46, 1.84], [0.46, 1.93], [0.3, 1.98]], { sides: 4 }), GOLD)
  return toy.put(lathe([[0.09, 1.95], [0.13, 2.04], [0.1, 2.14], [0.01, 2.18]], { sides: 8, edge: 60 }), VELVET)
}
/** Velvet hangs from one post to the next. */
function arm(): Toy {
  const toy = standing(2)
  toy.put(run(beam(0, 0.2, 0.28)), DEEP)
  toy.put(run(beam(0.1, 1.76, 0.215, 0.01)), VIOLET)
  toy.put(run(beam(1.64, 1.73, 0.26, 0.01)), GOLD)
  toy.put(run(beam(1.7, 1.84, 0.29, 0.04)), LILAC)
  for (const s of [1, -1]) {
    const swag = (drop: number, r: number): Knot[] => [[0.2, 1.62, s * 0.225, r * 0.6], [0.34, 1.62 - drop * 0.75, s * 0.235, r * 0.95], [0.5, 1.62 - drop, s * 0.24, r * 1.1], [0.56, 1.62 - drop, s * 0.235, r * 0.6]]
    toy.put(trail(swag(0.24, 0.085), { sides: 6 }), VELVET)
    toy.put(trail(swag(0.38, 0.035), { sides: 5 }), GOLD)
  }
  return toy
}

/** White marble, with a ribbon of velvet around it. */
function column(): Toy {
  const toy = standing(2, 0.8)
  toy.put(block(0.78, 0.17, 0.78, 0.05), VIOLET, { at: put([0, 0.085, 0]) })
  toy.put(lathe([[0.34, 0.16], [0.36, 0.23], [0.29, 0.31]], { sides: 12 }), GOLD)
  toy.put(lathe([[0.265, 0.28], [0.24, 1.0], [0.225, 1.76]], { sides: 12 }), CREAM)
  toy.put(lathe([[0.23, 1.7], [0.27, 1.8], [0.34, 1.94], [0.34, 1.99]], { sides: 12 }), GOLD)
  toy.put(block(0.66, 0.16, 0.66, 0.05), VIOLET, { at: put([0, 2.06, 0]) })
  const ribbon = Array.from({ length: 15 }, (_, i): Knot => {
    const a = i * 0.72 + 0.2
    return [Math.sin(a) * 0.262, 0.42 + i * 0.083, Math.cos(a) * 0.262, 0.045]
  })
  toy.put(trail(ribbon, { sides: 6, up: [0, 1, 0], wide: 0.6 }), VELVET)
  // Its bow, on the side of who plays.
  const bow = [FRONT, put([0, 1.3, 0.3])]
  for (const s of [1, -1]) {
    toy.put(plate([[0, 0], [s * 0.2, 0.13], [s * 0.23, -0.07]], 0.07), VELVET, { at: bow })
    toy.put(plate([[0, 0], [s * 0.16, -0.32], [s * 0.05, -0.3]], 0.05), DARK_VELVET, { at: [...bow, put([0, 0, -0.015])] })
  }
  return toy.put(ball(0.06, 0.06, 0.06, 8), GOLD, { at: [...bow, put([0, 0, 0.03])] })
}

function goblet(toy: Toy, at: Matrix4 | readonly Matrix4[], size: number, wine: Dye): void {
  const s = size
  toy.put(lathe([[0.3 * s, 0], [0.26 * s, 0.07 * s], [0.08 * s, 0.14 * s], [0.07 * s, 0.4 * s], [0.27 * s, 0.55 * s], [0.31 * s, 0.78 * s], [0.27 * s, s]], { sides: 9 }), GOLD, { at })
  toy.put(lathe([[0.22 * s, 0.97 * s], [0.2 * s, 1.025 * s]], { sides: 9 }), wine, { at, isBare: true })
}

function candle(toy: Toy, at: readonly Matrix4[], tall: number, r: number): void {
  toy.put(lathe([[r, 0], [r * 0.95, tall]], { sides: 6 }), CREAM, { at })
  toy.put(lathe([[r * 0.35, 0], [r * 0.95, r * 1.2], [r * 0.6, r * 2.5], [0.001, r * 4.2]], { sides: 6, edge: 60 }), FLAME, { at: [...at, put([0, tall + 0.01, 0])], isBare: true })
  toy.put(ball(r * 0.5, r * 0.85, r * 0.5, 6), BRIGHT, { at: [...at, put([r * 0.42, tall + r * 1.5, r * 0.42])], isBare: true })
}

/** A cloth down to the ground, and what is left of the feast. */
function table(): Toy {
  const toy = standing(0.9, 0.76)
  toy.put(lathe([[0.47, 0], [0.41, 0.35], [0.39, 0.68]], { sides: 12 }), VELVET)
  toy.put(lathe([[0.42, 0.66], [0.445, 0.69], [0.42, 0.72]], { sides: 12 }), GOLD, { isBare: true })
  // The white cloth over it ends in points.
  toy.put(lathe([[0.42, 0.6], [0.43, 0.69], [0.4, 0.73]], { sides: 12 }), CREAM)
  for (const { at, turn } of around(6, 0.415, 0.63, 15)) toy.put(plate([[-0.2, 0.04], [0.2, 0.04], [0, -0.22]], 0.035), CREAM, { at: put(at, [-5, turn, 0]) })
  toy.put(lathe([[0.2, 0.73], [0.21, 0.76]], { sides: 12 }), GOLD, { at: put([-0.04, 0, -0.04]) })
  toy.put(lathe([[0.175, 0.75], [0.17, 0.9]], { sides: 10 }), ROSE, { at: put([-0.04, 0, -0.04]) })
  toy.put(lathe([[0.115, 0.89], [0.105, 1.02]], { sides: 10 }), CREAM, { at: put([-0.04, 0, -0.04]) })
  toy.put(ball(0.052, 0.052, 0.052, 8), VELVET, { at: put([-0.04, 1.06, -0.04]) })
  goblet(toy, put([0.23, 0.73, 0.14]), 0.24, VELVET)
  goblet(toy, put([-0.02, 0.73, 0.28]), 0.2, VELVET)
  return toy
}

/** The face of a mask that looks along +z, `1` from side to side. */
function mask(toy: Toy, at: readonly Matrix4[], size: number, skin: Dye, rim?: Dye): void {
  const s = size
  const half = [[0, 0.17], [0.22, 0.24], [0.5, 0.33], [0.46, 0.02], [0.3, -0.2], [0.1, -0.13]] as const
  const line = (k: number) => [...half, ...half.slice(1).reverse().map(([x, y]) => [-x, y] as const)].map(([x, y]) => [x * s * k, y * s * k] as const)
  if (rim) toy.put(plate(line(1.12), 0.07 * s), rim, { at: [...at, put([0, -0.005 * s, -0.04 * s])] })
  toy.put(plate(line(1), 0.12 * s, { cut: 0.045 * s }), skin, { at })
  for (const side of [1, -1]) {
    toy.put(plate([[0.09, 0.0], [0.2, 0.1], [0.36, 0.13], [0.33, 0.0], [0.2, -0.07]].map(([x, y]) => [side * x! * s, y! * s] as const), 0.05 * s, { cut: 0.01 * s }), DARK, { at: [...at, put([0, 0.01 * s, 0.05 * s])], isBare: true })
  }
}

/** A feather from zero along +y. */
const feather = (wide: number, tall: number) => plate([[0, 0], [wide * 0.45, tall * 0.3], [wide * 0.5, tall * 0.7], [0, tall], [-wide * 0.5, tall * 0.75], [-wide * 0.4, tall * 0.3]], 0.026, { cut: 0.008 })

/** As tall as a person. What it shows is not always who stands there. */
function mirror(): Toy {
  const toy = standing(2, 0.8)
  const glass = [FRONT, put([0, 1.08, 0], [-7, 0, 0])]
  const oval = (a: number, b: number) => Array.from({ length: 16 }, (_, i) => {
    const t = (i / 16) * Math.PI * 2
    return [Math.cos(t) * a, Math.sin(t) * b] as const
  })
  toy.put(plate(oval(0.42, 0.82), 0.15, { cut: 0.05 }), GOLD, { at: glass })
  toy.put(plate(oval(0.31, 0.7), 0.06, { cut: 0.01 }), flat(0x6d7fe0), { at: [...glass, put([0, 0, 0.06])], isBare: true })
  // Two gleams, and a white face deep in the glass.
  for (const [y, wide] of [[0.4, 0.1], [-0.42, 0.06]] as const) toy.put(plate([[-0.2, y - 0.12], [0.2, y + 0.08], [0.2, y + 0.08 + wide], [-0.2, y - 0.12 + wide]], 0.03, { cut: 0 }), flat(0xb9d2ff), { at: [...glass, put([0, 0, 0.082])], isBare: true })
  mask(toy, [...glass, put([0, 0.02, 0.1])], 0.4, CREAM)
  for (const s of [1, -1]) {
    toy.put(trail([[0, 0.84, 0, 0.075], [s * 0.2, 0.86, 0, 0.065], [s * 0.34, 0.72, 0, 0.055], [s * 0.45, 0.76, 0, 0.045], [s * 0.42, 0.88, 0, 0.02]], { sides: 6 }), GOLD, { at: glass })
    toy.put(trail([[s * 0.2, 0.42, -0.02, 0.07], [s * 0.36, 0.22, 0, 0.065], [s * 0.42, 0.06, 0.12, 0.065], [s * 0.42, 0.05, 0.2, 0.03]], { sides: 6 }), OLD_GOLD, { at: FRONT })
    toy.put(trail([[s * 0.3, 0.3, 0, 0.055], [s * 0.34, 0.05, -0.22, 0.05]], { sides: 6 }), OLD_GOLD, { at: FRONT })
  }
  return toy.put(gem(0.1, 0.13, 0.08), VELVET, { at: [...glass, put([0, 0.89, 0.05])] })
}

function candelabrum(): Toy {
  const toy = standing(1.7, 0.8)
  for (const { turn } of around(3, 1, 0, 45)) toy.put(trail([[0, 0.2, 0.02, 0.07], [0, 0.13, 0.2, 0.06], [0, 0.05, 0.37, 0.055]], { sides: 6 }), OLD_GOLD, { at: put([0, 0, 0], [0, turn, 0]) })
  toy.put(lathe([[0.13, 0.1], [0.15, 0.2], [0.05, 0.34], [0.05, 0.62], [0.11, 0.72], [0.05, 0.82], [0.045, 1.3], [0.1, 1.42]], { sides: 8, edge: 60 }), GOLD)
  const cup = lathe([[0.03, -0.06], [0.1, 0.02], [0.095, 0.05]], { sides: 8 })
  for (const { turn } of around(4, 1, 0, 0)) {
    const at = put([0, 0, 0], [0, turn, 0])
    toy.put(trail([[0, 1.12, 0, 0.045], [0, 1.0, 0.18, 0.045], [0, 1.13, 0.33, 0.04], [0, 1.3, 0.33, 0.035]], { sides: 5 }), GOLD, { at })
    toy.put(cup, GOLD, { at: [at, put([0, 1.32, 0.33])], isBare: true })
    candle(toy, [at, put([0, 1.36, 0.33])], 0.17, 0.05)
  }
  candle(toy, [put([0, 1.4, 0])], 0.24, 0.058)
  return toy
}

/** Empty: whoever sat there is dancing. */
function armchair(): Toy {
  const toy = standing(1.3, 0.78)
  toy.put(block(0.62, 0.15, 0.56, 0.04), GOLD, { at: [FRONT, put([0, 0.26, 0])] })
  toy.put(block(0.52, 0.18, 0.52, 0.07), VELVET, { at: [FRONT, put([0, 0.4, 0.04])] })
  for (const s of [1, -1]) {
    for (const z of [0.23, -0.21]) toy.put(lathe([[0.045, 0], [0.07, 0.22]], { sides: 6 }), OLD_GOLD, { at: [FRONT, put([s * 0.25, 0, z])] })
    toy.put(block(0.12, 0.3, 0.46, 0.04), DARK_VELVET, { at: [FRONT, put([s * 0.29, 0.46, 0])] })
    toy.put(trail([[s * 0.29, 0.66, -0.2, 0.065], [s * 0.3, 0.63, 0.15, 0.07], [s * 0.3, 0.57, 0.29, 0.075]], { sides: 7 }), GOLD, { at: FRONT })
  }
  // A tall back, as a shield with a crown.
  const back = [FRONT, put([0, 0.42, -0.24], [-9, 0, 0])]
  const shield = (k: number, low: number) => ([[-0.27, low], [0.27, low], [0.35, 0.72], [0.2, 0.96], [0, 1.04], [-0.2, 0.96], [-0.35, 0.72]] as const).map(([x, y]) => [x * k, 0.5 + (y - 0.5) * k] as const)
  toy.put(plate(shield(1, 0), 0.13, { cut: 0.04 }), GOLD, { at: back })
  toy.put(plate(shield(0.77, 0), 0.1, { cut: 0.04 }), VELVET, { at: [...back, put([0, 0, 0.05])], isBare: true })
  for (const [x, y] of [[0, 0.72], [0.12, 0.52], [-0.12, 0.52]] as const) toy.put(ball(0.035, 0.035, 0.025, 6), GOLD, { at: [...back, put([x, y, 0.1])], isBare: true })
  toy.put(gem(0.085, 0.11, 0.07), LILAC, { at: [...back, put([0, 1.05, 0.03])] })
  mask(toy, [FRONT, put([0.03, 0.53, 0.1], [-72, 14, 0])], 0.36, CREAM)
  return toy
}

/** Low heaps to walk through. */
function cushions(): Toy {
  const toy = standing(0.35, 0.86)
  const cushion = (at: Matrix4, half: number, thick: number, cloth: Dye, button: Dye) => {
    toy.put(pillow(half, thick), cloth, { at })
    toy.put(ball(half * 0.17, 0.02, half * 0.17, 6), button, { at: [at, put([0, thick, 0])], isBare: true })
    for (const x of [1, -1]) for (const z of [1, -1]) toy.put(ball(0.038, 0.034, 0.038, 5), button, { at: [at, put([x * half * 1.04, 0, z * half * 1.04])], isBare: true })
  }
  cushion(put([-0.17, 0.09, -0.14], [0, 12, 0]), 0.2, 0.1, VIOLET, GOLD)
  cushion(put([0.2, 0.085, -0.03], [0, -24, 0]), 0.19, 0.095, GOLD, VELVET)
  cushion(put([-0.08, 0.085, 0.24], [0, 38, 0]), 0.18, 0.09, LILAC, GOLD)
  cushion(put([0.0, 0.245, 0.0], [10, 30, 7]), 0.19, 0.1, VELVET, GOLD)
  return toy
}

/** What was drunk, and who did not carry it back. */
function goblets(): Toy {
  const toy = standing(0.55, 0.85)
  const tray = put([-0.08, 0, -0.08])
  toy.put(lathe([[0.28, 0], [0.34, 0.045], [0.29, 0.03]], { sides: 12 }), OLD_GOLD, { at: tray })
  const bottle = [tray, put([-0.1, 0.03, -0.09], [0, 45, 0])]
  toy.put(lathe([[0.12, 0], [0.125, 0.25], [0.05, 0.36], [0.048, 0.47]], { sides: 9 }), VIOLET, { at: bottle })
  toy.put(lathe([[0.062, 0.45], [0.055, 0.55]], { sides: 8 }), VELVET, { at: bottle })
  toy.put(block(0.13, 0.13, 0.03, 0.01), CREAM, { at: [...bottle, put([0, 0.14, 0.115])], isBare: true })
  goblet(toy, [tray, put([0.15, 0.03, -0.06])], 0.34, VELVET)
  goblet(toy, [tray, put([-0.03, 0.03, 0.17])], 0.3, VELVET)
  // One fell, with its wine.
  toy.put(spot(0.12, 0.03, 3), DARK_VELVET, { at: laid(0.32, 0.012, 0.3), isBare: true })
  goblet(toy, [put([0.3, 0.085, 0.04], [0, 12, 0]), put([0, 0, 0], [88, 0, 0])], 0.27, VELVET)
  return toy
}

/** Flat on the ground, with the feathers of who wore them. */
function masks(): Toy {
  const toy = lying()
  const gold = laid(-0.12, 0.05, 0.24, 52)
  for (const [turn, tall, dye] of [[-34, 0.34, VIOLET], [0, 0.4, VELVET], [34, 0.34, LILAC]] as const) {
    toy.put(feather(0.14, tall), dye, { at: [...gold, put([0, 0.04, -0.022 + turn * 0.0002], [0, 0, -turn])] })
  }
  mask(toy, gold, 0.42, GOLD)
  mask(toy, laid(0.2, 0.045, -0.13, 28), 0.4, CREAM, VELVET)
  return toy
}

/** Paper, thinly spread: large pieces, and few. */
function confetti(): Toy {
  const toy = new Toy()
  const colors = [DARK_VELVET, OLD_GOLD, VIOLET, flat(0xc98a9c), VIOLET, OLD_GOLD, DARK_VELVET, flat(0xb8a6c8), VIOLET] as const
  const square = [[-0.065, -0.045], [0.065, -0.045], [0.065, 0.045], [-0.065, 0.045]] as const
  const corner = [[-0.07, -0.05], [0.07, -0.05], [0, 0.075]] as const
  for (const [i, [x, z]] of ([[-0.05, 0.02], [0.2, -0.05], [-0.26, 0.1], [0.05, -0.27], [0.28, 0.19], [-0.24, -0.2], [0.03, 0.3], [-0.38, -0.06], [0.33, -0.26]] as const).entries()) {
    toy.put(plate(i % 2 ? corner : square, 0.014, { cut: 0 }), colors[i]!, { at: laid(x, 0.012, z, i * 77) })
  }
  // Two streamers that unrolled.
  for (const [x, z, turn, dye] of [[-0.14, 0.24, 25, DARK_VELVET], [0.14, -0.14, 200, OLD_GOLD]] as const) {
    const curl = Array.from({ length: 6 }, (_, i): Knot => [-0.17 + i * 0.068, 0, i % 2 ? 0.045 : -0.045, 0.014])
    toy.put(trail(curl, { sides: 4, steps: 2, wide: 1.5, up: [0, 1, 0] }), dye, { at: put([x, 0.016, z], [0, turn, 0]) })
  }
  return toy
}

export const BALL = {
  'ball-post': post, 'ball-arm': arm,
  'ball-1': column, 'ball-2': table, 'ball-3': mirror, 'ball-4': candelabrum, 'ball-5': armchair,
  'ball-6': cushions, 'ball-7': goblets, 'ball-8': masks, 'ball-9': confetti,
} satisfies Record<string, () => Toy>
