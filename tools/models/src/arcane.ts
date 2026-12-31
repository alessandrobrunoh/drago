import { Human, LIGHT } from './human.ts'
import { ARCANE, beard, carvedGold, cloth, crystal, darkLeather, ember, EYE, gold, leather, PLUM, skin, wood, type Drawing } from './materials.ts'
import { endOf, fist, folds, gem, move, sheet, sign, spin, tube, type Side } from './parts.ts'
import { Piece } from './sculpture.ts'
import { box, cone, egg, limb, ring, Solid, trail } from './solid.ts'

/**
 * The support of the arcane rune: an old wizard. A hat larger than his shoulders,
 * a beard, crystals that grow on him and others that float behind his back.
 */

const human = new Human(LIGHT)
const plum = cloth({ colors: PLUM })

function robe(body: Piece): void {
  body.put(
    egg(0.18, 0.17, 0.135).at(0, 1.17, 0).add(egg(0.145, 0.17, 0.125).at(0, 0.95, 0.006), 0.07).add(egg(0.16, 0.11, 0.135).at(0, 0.8, 0), 0.06),
    plum, ['hips', 'spine', 'chest'],
  )
  const under = folds(tube(0.05, 0.87, 0.285, 0.15, 0.022, 0.25, 0.13), 0.05, 0.87, 10, 0.08)
  body.put(under, cloth({ colors: PLUM, border: (_, y) => y - 0.05, trim: 0.026 }), ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'])
  // The coat: open in front from the belt to the ground, and wide.
  const open = egg(0.24, 0.8, 0.36).at(0, 0.12, 0.37)
  const points = (x: number, z: number) => 0.05 * Math.abs(Math.sin(Math.atan2(x, z) * 3.5))
  const long = folds(tube(0.1, 0.9, 0.35, 0.168, 0.022, 0.345, 0.148), 0.1, 0.9, 7, 0.09)
  const coat = new Solid((x, y, z) => Math.max(long.d(x, y, z), (0.1 + points(x, z) - y) * 0.85), long.r, 0, long.cy, 0).cut(open)
  body.put(coat, cloth({
    border: (x, y, z) => Math.min(y - 0.1 - points(x, z), open.d(x, y, z)), trim: 0.026,
    // A large eye on the back.
    emblem: { drawing: (x, y, z) => (z < 0 ? EYE(x / 0.34, (y - 0.5) / 0.34) * 0.34 : 1), wide: 0.0125 },
  }), ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'])
  const chest = egg(0.19, 0.17, 0.145).at(0, 1.17, 0).add(egg(0.155, 0.14, 0.13).at(0, 0.98, 0.004), 0.06)
  const gap = egg(0.075, 0.34, 0.3).at(0, 1.1, 0.24)
  body.put(chest.grow(0.012).cut(gap, 0.01).between(0.885, 1.38, 0.01), cloth({ border: gap.d, trim: 0.018 }), ['chest', 'spine'])

  body.put(cone(0.85, 0.905, 0.176, 0.17, 0.156, 0.15).hollow(0.03).grow(0.008), darkLeather, 'hips')
  body.put(egg(0.058, 0.058, 0.03).at(0, 0.878, 0.163), carvedGold({ drawing: sign(EYE, 0.085, 0, 0.878), wide: 0.0046, light: ARCANE }), 'hips')
  // The book of the spells, on a strap, and the scrolls on the other side.
  const book = move(0.232, 0.7, 0.085).multiply(spin(-8, 66, 6))
  body.put(box(0.072, 0.095, 0.03, 0.006), leather, ['hips', 'thigh.L'], book)
  body.put(box(0.066, 0.088, 0.024, 0.003).at(0.01, 0, 0), beard, ['hips', 'thigh.L'], book)
  body.put(egg(0.034, 0.034, 0.014).at(0, 0.005, 0.03), carvedGold({ drawing: sign(EYE, 0.05, 0, 0.005), wide: 0.0036, light: ARCANE }), ['hips', 'thigh.L'], book)
  for (const [x, y] of [[0.065, 0.088], [0.065, -0.088], [-0.065, 0.088], [-0.065, -0.088]] as const) {
    body.put(box(0.014, 0.014, 0.034, 0.005).at(x, y, 0), gold, ['hips', 'thigh.L'], book)
  }
  body.put(limb([0, 0.095, 0], [-0.01, 0.17, -0.045], 0.013, 0.013), darkLeather, 'hips', book)
  for (let i = 0; i < 2; i++) {
    const scroll = move(-0.19 - i * 0.012, 0.82, 0.07 - i * 0.055).multiply(spin(0, -50, 24 + i * 8))
    body.put(cone(-0.075, 0.075, 0.02, 0.02).grow(0.002), beard, 'hips', scroll)
    body.put(ring(0.021, 0.006), gold, 'hips', scroll)
  }
}

function arm(body: Piece, side: Side): void {
  const end = endOf(side)
  const [shoulder, upper, fore, hand] = [`shoulder.${end}`, `arm.${end}`, `forearm.${end}`, `hand.${end}`] as const
  const f = human.frame(fore)
  const at = (name: string) => human.rest(name).toArray()
  body.put(limb([side * 0.12, 1.24, -0.005], at(upper), 0.09, 0.082).add(limb(at(upper), at(fore), 0.076, 0.07), 0.03), cloth(), ['chest', upper, fore])
  body.put(limb(at(fore), at(hand), 0.058, 0.044), plum, [upper, fore, hand])
  // Sleeves that hang in a point.
  const cutBack = (y: number, z: number) => 0.2 - y + Math.max(-0.5, z) * 0.5
  const sleeve = tube(-0.03, 0.29, 0.094, 0.14, 0.022, 0.094, 0.185)
  body.put(
    new Solid((x, y, z) => Math.max(sleeve.d(x, y, z), -cutBack(y, -z) * 0.85), sleeve.r, 0, sleeve.cy, 0),
    cloth({ border: (_, y, z) => cutBack(y, -z) * 0.9, trim: 0.024 }), [upper, fore], f,
  )
  for (const y of [0.15, 0.19, 0.23]) body.put(ring(0.05, 0.0085).at(0, y, 0), y === 0.19 ? ember(ARCANE) : gold, fore, f)
  fist(body, human, side, { skin })

  // Crystals that break out of a cup of gold.
  const cap = move(side * 0.235, 1.315, -0.01).multiply(spin(0, 0, -side * 24))
  body.put(egg(0.118, 0.085, 0.125).hollow(0.03).between(-0.035, 0.04, 0.01), gold, [shoulder, upper], cap)
  body.put(egg(0.11, 0.075, 0.117).between(-0.02, 0.3, 0.01), darkLeather, [shoulder, upper], cap)
  for (const [x, z, a, b, lean, tilt] of [
    [0.02, 0.0, 0.042, 0.15, 0, -6], [0.066, 0.045, 0.03, 0.105, 24, -30], [0.05, -0.058, 0.034, 0.12, -28, -22], [-0.035, 0.055, 0.024, 0.075, 30, 14], [-0.03, -0.055, 0.026, 0.085, -26, 16],
  ] as const) {
    body.put(gem(a, b, a * 0.86), crystal(ARCANE), [shoulder, upper], cap.clone().multiply(move(side * x, 0.05, z)).multiply(spin(lean, 0, side * tilt)))
  }
}

function feet(body: Piece, side: Side): void {
  const end = endOf(side)
  const frame = move(side * 0.15, 0, 0.02).multiply(spin(0, side * 6, 0))
  const at = (name: string) => human.rest(name).toArray()
  body.put(limb(at(`thigh.${end}`), at(`calf.${end}`), 0.09, 0.062).add(limb(at(`calf.${end}`), at(`foot.${end}`), 0.062, 0.05), 0.02), darkLeather, [`thigh.${end}`, `calf.${end}`, `foot.${end}`])
  // Shoes with the point turned up.
  const shoe = egg(0.07, 0.1, 0.15).at(0, 0, 0.045).add(limb([0, 0.05, -0.04], [0, 0.12, -0.042], 0.062, 0.058), 0.04)
    .add(trail([[0, 0.035, 0.15, 0.034], [0, 0.052, 0.215, 0.022], [0, 0.1, 0.24, 0.01], [0, 0.125, 0.22, 0.006]], 0.02), 0.03)
  body.put(shoe.keep(box(0.3, 0.15, 0.4).at(0, 0.156, 0), 0.01), leather, [`foot.${end}`, `toes.${end}`], frame)
  body.put(ring(0.064, 0.012).at(0, 0.125, -0.04), gold, `foot.${end}`, frame)
}

function head(body: Piece): void {
  const HEAD = 'head'
  body.put(limb([0, 1.28, -0.01], [0, 1.45, 0], 0.07, 0.066), plum, ['chest', 'neck', 'head'])
  // A collar that stands up behind the head.
  const front = egg(0.2, 0.32, 0.3).at(0, 1.5, 0.24)
  const collar = tube(1.3, 1.6, 0.115, 0.235, 0.02, 0.11, 0.2).at(0, 0, -0.02).cut(front, 0.01)
  body.put(collar, cloth({ border: (x, y, z) => Math.min(1.6 - y, front.d(x, y, z)), trim: 0.02 }), ['chest', 'neck'])

  // The face: a big nose, big ears, the eyes full of light.
  const face = egg(0.118, 0.14, 0.125).at(0, 1.565, 0.01)
    .add(egg(0.036, 0.028, 0.03).at(0.056, 1.538, 0.098), 0.03).add(egg(0.036, 0.028, 0.03).at(-0.056, 1.538, 0.098), 0.03)
    .add(trail([[0, 1.6, 0.122, 0.015], [0, 1.555, 0.156, 0.023], [0, 1.535, 0.162, 0.0275]], 0.02), 0.02)
  body.put(face, skin, HEAD)
  for (const side of [1, -1]) {
    body.put(egg(0.016, 0.042, 0.03).turn(0, side * 24, -side * 16).at(side * 0.128, 1.56, 0.0), skin, HEAD)
    body.put(egg(0.027, 0.0155, 0.016).turn(0, side * 20, side * 8).at(side * 0.05, 1.588, 0.122), ember(ARCANE), HEAD)
    body.put(trail([[side * 0.018, 1.612, 0.142, 0.015], [side * 0.06, 1.63, 0.134, 0.0175], [side * 0.11, 1.612, 0.1, 0.012], [side * 0.14, 1.575, 0.085, 0.003]], 0.01), beard, HEAD)
    // Moustache.
    body.put(trail([[side * 0.012, 1.508, 0.148, 0.02], [side * 0.06, 1.492, 0.14, 0.02], [side * 0.1, 1.455, 0.12, 0.014], [side * 0.122, 1.41, 0.118, 0.003]], 0.012), beard, HEAD)
  }
  const long = trail([[0, 1.485, 0.075, 0.078], [0, 1.4, 0.13, 0.082], [0, 1.29, 0.172, 0.064], [0, 1.18, 0.19, 0.042], [0, 1.09, 0.19, 0.02], [0.012, 1.02, 0.182, 0.004]], 0.05)
    .add(limb([0.085, 1.52, 0.05], [0.06, 1.42, 0.09], 0.034, 0.05), 0.04).add(limb([-0.085, 1.52, 0.05], [-0.06, 1.42, 0.09], 0.034, 0.05), 0.04)
  body.put(long, beard, ['head', 'chest'])
  body.put(ring(0.04, 0.0125).turn(6, 0, 0).at(0, 1.155, 0.19), gold, 'chest')

  // The hat: a brim with waves, and a point that falls behind.
  const wave = (x: number, z: number) => {
    const far = Math.hypot(x, z)
    return 0.62 * far * far * (0.35 + 0.5 * Math.cos(Math.atan2(x, z) * 2 + 0.3)) - 0.05 * far
  }
  const hat = move(0, 1.672, -0.012).multiply(spin(-7, 0, 4))
  const brim = new Solid((x, y, z) => {
    const far = Math.hypot(x, z)
    const up = Math.abs(y + wave(x, z)) - 0.0115
    const side = far - 0.335
    return (Math.hypot(Math.max(up, 0), Math.max(side, 0)) + Math.min(Math.max(up, side), 0)) * 0.8
  }, 0.4)
  body.put(brim, cloth({ border: (x, _, z) => 0.335 - Math.hypot(x, z), trim: 0.026 }), HEAD, hat)
  const top = trail([[0, -0.01, 0, 0.142], [0, 0.09, -0.006, 0.112], [0.012, 0.19, -0.03, 0.08], [0.03, 0.275, -0.085, 0.052], [0.055, 0.31, -0.165, 0.031], [0.08, 0.28, -0.235, 0.012]], 0.05)
    .bend((x, y, z) => [x, y + 0.008 * Math.sin(y * 62 + x * 20), z], 0.85, 0.02)
  body.put(top.between(-0.012, 0.6, 0.004), cloth(), HEAD, hat)
  body.put(tube(0.0, 0.052, 0.152, 0.139, 0.03).grow(0.002), darkLeather, HEAD, hat)
  for (const y of [0.0, 0.052]) body.put(ring(0.147 - y * 0.24, 0.0085).at(0, y, 0), gold, HEAD, hat)
  body.put(egg(0.05, 0.05, 0.02).at(0, 0.036, 0.15), carvedGold({ drawing: sign(EYE, 0.075, 0, 0.036), wide: 0.0044, light: ARCANE }), HEAD, hat)
  body.put(trail([[0.08, 0.28, -0.235, 0.006], [0.085, 0.22, -0.25, 0.006]], 0.004), gold, HEAD, hat)
  body.put(gem(0.022, 0.04).at(0.086, 0.18, -0.252), crystal(ARCANE), HEAD, hat)
}

/** Stones that float in an arc behind the back. */
function stones(): Piece {
  const piece = new Piece(0.0068)
  for (const [x, y, z, a, b, tilt] of [
    [0.41, 1.5, -0.24, 0.05, 0.12, -14], [-0.41, 1.5, -0.24, 0.05, 0.12, 14], [0.5, 1.2, -0.2, 0.036, 0.085, -26], [-0.5, 1.2, -0.2, 0.036, 0.085, 26],
  ] as const) {
    const at = move(x, y, z).multiply(spin(0, 20, tilt))
    piece.put(gem(a, b, a * 0.85), crystal(ARCANE), 'chest', at)
    piece.put(ring(a * 0.8, 0.0085).at(0, 0, 0), gold, 'chest', at)
  }
  return piece
}

function tabard(): Piece {
  const [low, high] = [0.24, 0.865]
  const half = (y: number) => 0.062 + 0.034 * ((high - y) / (high - low))
  const depth = (x: number, y: number) => {
    const t = (high - y) / (high - low)
    return 0.168 + 0.215 * t ** 0.8 - 1.4 * x * x + 0.006 * t * Math.sin(x * 50)
  }
  const hem = (x: number) => 0.08 - Math.abs(x) * 0.8
  return new Piece(0.0075).put(sheet(low, high, 0.009, depth, half, hem, 0.25), cloth({
    border: (x, y) => Math.min(half(y) - Math.abs(x), (y - low - hem(x)) * 0.76), trim: 0.016,
    emblem: { drawing: (x, y) => EYE(x / 0.12, (y - 0.56) / 0.12) * 0.12, wide: 0.0062 },
  }), ['hips', 'tabard.1', 'tabard.2'])
}

export function arcane(): Piece[] {
  const body = new Piece(0.0072)
  robe(body)
  for (const side of [1, -1] as const) {
    arm(body, side)
    feet(body, side)
  }
  head(body)
  return [body, tabard(), stones()]
}

/** The crook: a branch that closes around a crystal. The fist is at zero. */
export function crook(): Piece[] {
  const piece = new Piece(0.0055)
  const stem = trail(Array.from({ length: 12 }, (_, i) => {
    const y = -0.92 + i * 0.13
    return [0.011 * Math.sin(i * 1.7), y, 0.009 * Math.cos(i * 2.1), 0.0185 + 0.0016 * Math.sin(i * 2.6) + i * 0.0005] as const
  }), 0.012)
  piece.put(stem, wood, 'weapon')
  // The hook turns inwards like a shell.
  const heart: [number, number] = [0.03, 0.72]
  const curl = Array.from({ length: 15 }, (_, i) => {
    const t = i / 14
    const angle = Math.PI * (1.36 - 1.95 * t)
    const far = 0.235 - 0.075 * t
    return [heart[0] + Math.cos(angle) * far * 0.92, heart[1] + Math.sin(angle) * far, 0, 0.034 - 0.024 * t] as const
  })
  piece.put(trail([[0.006, 0.44, 0.004, 0.026], [-0.03, 0.5, 0, 0.032], ...curl], 0.024), wood, 'weapon')
  // Twigs, and a root that holds the crystal.
  for (const [i, dx, dy, r] of [[3, -0.075, 0.035, 0.017], [6, -0.02, 0.1, 0.018], [9, 0.075, 0.06, 0.014]] as const) {
    const [x, y] = curl[i]!
    piece.put(trail([[x, y, 0, r + 0.006], [x + dx * 0.6, y + dy * 0.6, 0.012, r * 0.75], [x + dx, y + dy * 1.25, 0.004, 0.003]], 0.014), wood, 'weapon')
  }
  piece.put(gem(0.068, 0.125, 0.058).at(heart[0], heart[1], 0), crystal(ARCANE), 'weapon')
  for (const [x, y, z, a, b] of [[-0.06, 0.85, 0.05, 0.015, 0.032], [0.13, 0.66, -0.045, 0.014, 0.03], [0.11, 0.83, 0.055, 0.012, 0.026]] as const) {
    piece.put(gem(a, b).at(x, y, z), crystal(ARCANE), 'weapon')
  }
  const eye: Drawing = sign(EYE, 0.05, 0, 0.45)
  piece.put(egg(0.04, 0.046, 0.04).at(0, 0.45, 0.004), carvedGold({ drawing: eye, wide: 0.0036, light: ARCANE }), 'weapon')
  for (const y of [0.4, 0.105, -0.105]) piece.put(ring(0.0265, 0.0105).at(0, y, 0), gold, 'weapon')
  piece.put(cone(-0.1, 0.1, 0.0265, 0.0265).bend((x, y, z) => {
    const twist = 1 - 0.1 * Math.sin(y * 200 + Math.atan2(x, z))
    return [x * twist, y, z * twist]
  }, 0.82, 0.01), leather, 'weapon')
  piece.put(trail([[0.008, -0.86, 0, 0.028], [0, -0.92, 0, 0.022], [0, -0.955, 0, 0.006]], 0.012), gold, 'weapon')
  return [piece]
}
