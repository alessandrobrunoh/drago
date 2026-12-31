import { Human, LIGHT } from './human.ts'
import { carvedGold, cloth, crystal, ember, gold, HOLY, IVORY, leather, shadow, SUN, type Drawing } from './materials.ts'
import { endOf, feather, fist, folds, gem, move, sheet, sign, spike, spin, tube, type Side } from './parts.ts'
import { Piece } from './sculpture.ts'
import { box, cone, egg, limb, ring, Solid, trail } from './solid.ts'

/**
 * The healer of the holy rune. Tall and bright: an ivory robe down to the ground,
 * wings of gold on the shoulders, a calm mask, and a sun behind the head.
 */

const human = new Human(LIGHT)
const ivory = cloth({ colors: IVORY })

function robe(body: Piece): void {
  body.put(
    egg(0.185, 0.17, 0.135).at(0, 1.17, 0).add(egg(0.135, 0.16, 0.112).at(0, 0.96, 0.002), 0.07).add(egg(0.15, 0.11, 0.125).at(0, 0.8, 0), 0.06),
    ivory, ['hips', 'spine', 'chest'],
  )
  // Wide folds, and a hem of gold.
  const skirt = folds(tube(0.035, 0.87, 0.335, 0.145, 0.024, 0.295, 0.125), 0.035, 0.87, 11, 0.075)
  body.put(skirt, cloth({ colors: IVORY, border: (_, y) => y - 0.035, trim: 0.036 }), ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'])
  // A second skirt of the colour of the side, open in front.
  const open = egg(0.2, 0.62, 0.3).at(0, 0.3, 0.33)
  const over = folds(tube(0.3, 0.88, 0.312, 0.158, 0.02, 0.302, 0.138), 0.3, 0.88, 11, 0.075).grow(0.006).cut(open)
  body.put(over, cloth({ border: (x, y, z) => Math.min(y - 0.3, open.d(x, y, z)), trim: 0.022 }), ['hips', 'thigh.L', 'thigh.R'])

  // A tall belt of gold, with the sun.
  body.put(cone(0.86, 0.96, 0.152, 0.145, 0.134, 0.126).hollow(0.03).grow(0.008), leather, ['hips', 'spine'])
  for (const y of [0.862, 0.96]) body.put(tube(y - 0.011, y + 0.011, 0.17, 0.168, 0.026, 0.15, 0.148).grow(0.004), gold, ['hips', 'spine'])
  body.put(egg(0.07, 0.07, 0.028).at(0, 0.912, 0.143), carvedGold({ drawing: sign(SUN, 0.108, 0, 0.912), wide: 0.0054, light: HOLY }), ['hips', 'spine'])

  // The chest: a plate like an open book.
  const chest = egg(0.192, 0.165, 0.142).at(0, 1.17, 0)
  body.put(chest.grow(0.012).keep(box(0.115, 0.135, 0.3, 0.02).turn(0, 0, 45).at(0, 1.18, 0.2), 0.012), gold, 'chest')
  body.put(gem(0.036, 0.058, 0.026).at(0, 1.165, 0.152), crystal(HOLY), 'chest')
}

function arm(body: Piece, side: Side): void {
  const end = endOf(side)
  const [shoulder, upper, fore, hand] = [`shoulder.${end}`, `arm.${end}`, `forearm.${end}`, `hand.${end}`] as const
  const f = human.frame(fore)
  const at = (name: string) => human.rest(name).toArray()
  body.put(limb([side * 0.12, 1.24, -0.005], at(upper), 0.09, 0.08).add(limb(at(upper), at(fore), 0.074, 0.07), 0.03), ivory, ['chest', upper, fore])
  body.put(limb(at(fore), at(hand), 0.05, 0.04), leather, [upper, fore, hand])
  // Sleeves like bells, longer below.
  const bell = folds(tube(-0.03, 0.235, 0.092, 0.155, 0.022, 0.092, 0.165), 0.235, -0.03, 7, 0.07)
    .bend((x, y, z) => [x, y - (y > 0 ? 0.35 * y * Math.max(-0.12, -z) : 0), z], 0.9, 0.04)
  body.put(bell, cloth({ colors: IVORY, border: (_, y, z) => 0.235 - y + (y > 0 ? 0.35 * y * Math.max(-0.12, -z) : 0), trim: 0.026 }), [upper, fore], f)
  body.put(ring(0.054, 0.012).at(0, 0.222, 0), gold, fore, f)
  body.put(cone(0.13, 0.22, 0.05, 0.056).grow(0.004), gold, fore, f)
  fist(body, human, side, { skin: ivory, plate: gold })

  // The wings: feathers of gold one above the other, that open outwards.
  const cap = move(side * 0.225, 1.33, -0.01).multiply(spin(0, 0, -side * 22))
  body.put(egg(0.122, 0.088, 0.13).hollow(0.03).between(-0.035, 0.3, 0.012), carvedGold({
    drawing: (x, y, z) => (y > 0 ? SUN((x * side - 0.01) / 0.12, z / 0.12) * 0.12 : 1), wide: 0.006, light: HOLY,
  }), [shoulder, upper], cap)
  // Two rows, large as a hand: seen from above they are what tells the healer.
  for (let row = 0; row < 2; row++) {
    for (let i = 0; i < 4; i++) {
      const long = (row ? 0.2 : 0.32) - i * (row ? 0.022 : 0.038)
      const root = cap.clone().multiply(move(side * (0.05 + row * 0.012), 0.05 + row * 0.022, 0.062 - i * 0.042))
        .multiply(spin(0, side * (74 + i * 12), 0)).multiply(spin(62 - i * 12 - row * 12, 0, 0))
      body.put(feather(row ? 0.034 : 0.043, long, 0.0085), row ? ivory : gold, [shoulder, upper], root)
    }
  }
}

function feet(body: Piece, side: Side): void {
  const end = endOf(side)
  const frame = move(side * 0.15, 0, 0.02).multiply(spin(0, side * 6, 0))
  const at = (name: string) => human.rest(name).toArray()
  body.put(limb(at(`thigh.${end}`), at(`calf.${end}`), 0.09, 0.062).add(limb(at(`calf.${end}`), at(`foot.${end}`), 0.062, 0.05), 0.02), leather, [`thigh.${end}`, `calf.${end}`, `foot.${end}`])
  const shoe = egg(0.066, 0.095, 0.16).at(0, 0, 0.05).add(limb([0, 0.05, -0.04], [0, 0.12, -0.042], 0.06, 0.056), 0.04)
  body.put(shoe.keep(box(0.3, 0.15, 0.4).at(0, 0.156, 0), 0.01), leather, [`foot.${end}`, `toes.${end}`], frame)
  body.put(egg(0.071, 0.1, 0.167).at(0, 0, 0.05).keep(box(0.3, 0.2, 0.06, 0.01).at(0, 0.206, 0.2), 0.008), gold, `toes.${end}`, frame)
}

function head(body: Piece): void {
  const HEAD = 'head'
  // The mantle on the shoulders, with its points.
  const drop = (x: number, z: number) => 0.028 * Math.abs(Math.sin(Math.atan2(x, z) * 4))
  const mantle = tube(1.09, 1.39, 0.292, 0.09, 0.022, 0.232, 0.085)
  const cloak = new Solid((x, y, z) => mantle.d(x, y - drop(x, z) * Math.max(0, (1.39 - y) / 0.3), z) * 0.85, mantle.r + 0.03, 0, mantle.cy, 0)
  body.put(cloak, cloth({ border: (x, y, z) => y - 1.09 - drop(x, z) * Math.max(0, (1.39 - y) / 0.3), trim: 0.024 }), ['chest', 'shoulder.L', 'shoulder.R', 'arm.L', 'arm.R'])
  body.put(ring(0.112, 0.02).at(0, 1.375, 0.004), gold, ['chest', 'neck'])
  body.put(limb([0, 1.3, 0], [0, 1.45, 0], 0.075, 0.07), ivory, ['chest', 'neck', 'head'])

  // A mask of gold with the eyes closed: light comes out of the lids.
  const face = egg(0.112, 0.145, 0.122).at(0, 1.575, 0.015).add(limb([0, 1.52, 0.05], [0, 1.458, 0.074], 0.08, 0.042), 0.05)
    .add(trail([[0, 1.622, 0.125, 0.013], [0, 1.57, 0.146, 0.0165], [0, 1.548, 0.148, 0.0195]], 0.02), 0.022)
    .add(egg(0.031, 0.0085, 0.013).at(0, 1.5, 0.133), 0.012)
  const lids: Drawing = (x, y, z) => {
    if (z < 0) return 1
    const u = Math.abs(x) - 0.05
    const curve = 1.584 + 5.2 * u * u
    return Math.hypot(Math.max(0, Math.abs(u) - 0.03), y - curve)
  }
  const tear: Drawing = (x, y, z) => (z > 0 ? Math.hypot(Math.abs(x) - 0.05, Math.max(0, Math.abs(y - 1.535) - 0.022)) + 0.0018 : 1)
  body.put(face, carvedGold({ drawing: (x, y, z) => Math.min(lids(x, y, z), tear(x, y, z)), wide: 0.0052, light: HOLY }), HEAD)

  // A tall hood, like a bud.
  const outside = egg(0.16, 0.18, 0.17).at(0, 1.585, -0.018)
    .add(trail([[0, 1.68, -0.02, 0.115], [0, 1.79, -0.04, 0.06], [0, 1.875, -0.065, 0.008]], 0.05), 0.07)
    .add(egg(0.145, 0.13, 0.13).at(0, 1.43, -0.03), 0.05)
  const hole = egg(0.106, 0.178, 0.24).at(0, 1.56, 0.19)
  body.put(outside.cut(outside.grow(-0.022)).cut(hole, 0.012).between(1.345, 2, 0.01), cloth({ colors: IVORY, border: hole.d, trim: 0.018 }), ['head', 'neck'])
  body.put(egg(0.13, 0.15, 0.12).at(0, 1.58, -0.02), shadow, HEAD)
  // The crown.
  for (const [angle, tall] of [[0, 0.085], [34, 0.06], [-34, 0.06], [64, 0.045], [-64, 0.045]] as const) {
    const a = (angle * Math.PI) / 180
    const root = move(Math.sin(a) * 0.15, 1.69, Math.cos(a) * 0.155 - 0.012).multiply(spin(-14, angle, 0))
    body.put(spike(0.034, tall * 1.7, 0.011), gold, HEAD, root)
    if (angle === 0) body.put(gem(0.015, 0.027, 0.012).at(0, 0.035, 0.012), crystal(HOLY), HEAD, root)
  }
  const band = outside.grow(0.01).between(1.672, 1.7, 0.008)
  body.put(band, gold, HEAD)

  // The sun behind the head.
  const sun = move(0, 1.665, -0.215).multiply(spin(-8, 0, 0))
  body.put(ring(0.215, 0.0165).turn(90, 0, 0), gold, HEAD, sun)
  body.put(ring(0.18, 0.0088).turn(90, 0, 0), ember(HOLY), HEAD, sun)
  for (let i = 0; i < 12; i++) {
    const long = i % 2 ? 0.055 : 0.1
    body.put(spike(0.024, long, 0.011), gold, HEAD,sun.clone().multiply(spin(0, 0, i * 30)).multiply(move(0, 0.222, 0)))
  }
  body.put(limb([0, 1.62, -0.15], [0, 1.45, -0.21], 0.014, 0.014), gold, HEAD)
  body.put(limb([0, 1.45, -0.208], [0, 1.46, -0.21], 0.02, 0.02), gold, HEAD)
}

function cape(): Piece {
  const [low, high] = [0.07, 1.34]
  const fall = (y: number) => Math.max(0, (high - y) / (high - low))
  const half = (y: number) => 0.17 + 0.17 * fall(y) ** 0.8
  const depth = (x: number, y: number) => {
    const t = fall(y)
    return -0.17 - 0.24 * t ** 0.85 + (1 - 0.6 * t) * x * x + 0.032 * t ** 0.7 * Math.sin(x * 32 + 0.6)
  }
  const hem = (x: number) => Math.max(0, 0.13 - Math.abs(x) * 0.6)
  const border: Drawing = (x, y) => Math.min(half(y) - Math.abs(x), y - low - hem(x))
  return new Piece(0.0085).put(sheet(low, high, 0.01, depth, half, hem, -0.3), cloth({
    border, trim: 0.03, emblem: { drawing: (x, y) => SUN(x / 0.36, (y - 0.78) / 0.36) * 0.36, wide: 0.0125 },
  }), ['chest', 'cape.1', 'cape.2', 'cape.3'])
}

function stole(): Piece {
  const [low, high] = [0.17, 0.875]
  const half = (y: number) => 0.066 + 0.032 * ((high - y) / (high - low))
  const depth = (x: number, y: number) => {
    const t = (high - y) / (high - low)
    return 0.166 + 0.25 * t ** 0.8 - 1.4 * x * x
  }
  const hem = (x: number) => Math.abs(x) * 0.8
  return new Piece(0.0075).put(sheet(low, high, 0.009, depth, half, hem, 0.27), cloth({
    border: (x, y) => Math.min(half(y) - Math.abs(x), (y - low - hem(x)) * 0.76), trim: 0.017,
    emblem: { drawing: (x, y) => Math.min(SUN(x / 0.12, (y - 0.42) / 0.12), SUN(x / 0.12, (y - 0.64) / 0.12)) * 0.12, wide: 0.006 },
  }), ['hips', 'tabard.1', 'tabard.2'])
}

export function holy(): Piece[] {
  const body = new Piece(0.0072)
  robe(body)
  for (const side of [1, -1] as const) {
    arm(body, side)
    feet(body, side)
  }
  head(body)
  return [body, cape(), stole()]
}

/** The rod: a small sun, with two wings, on a stick of ivory. The fist is at zero. */
export function rod(): Piece[] {
  const piece = new Piece(0.0052)
  piece.put(cone(-0.9, 0.56, 0.0175, 0.0215), ivory, 'weapon')
  piece.put(cone(-0.09, 0.09, 0.0225, 0.0235).bend((x, y, z) => {
    const twist = 1 - 0.1 * Math.sin(y * 200 + Math.atan2(x, z))
    return [x * twist, y, z * twist]
  }, 0.82, 0.01), leather, 'weapon')
  for (const y of [-0.62, -0.105, 0.105, 0.36]) piece.put(ring(0.0225, 0.0105).at(0, y, 0), gold, 'weapon')
  piece.put(trail([[0, -0.84, 0, 0.026], [0, -0.9, 0, 0.02], [0, -0.955, 0, 0.003]], 0.012), gold, 'weapon')
  piece.put(trail([[0, 0.5, 0, 0.026], [0, 0.55, 0, 0.038], [0, 0.6, 0, 0.022]], 0.014), gold, 'weapon')
  const sun = move(0, 0.755, 0)
  piece.put(ring(0.142, 0.0185).turn(90, 0, 0), gold, 'weapon', sun)
  piece.put(gem(0.062, 0.1, 0.052), crystal(HOLY), 'weapon', sun)
  for (let i = 0; i < 12; i++) {
    if (i === 6) continue
    const long = i % 2 ? 0.055 : i === 0 ? 0.15 : 0.095
    piece.put(spike(0.024, long, 0.013), gold, 'weapon',sun.clone().multiply(spin(0, 0, i * 30)).multiply(move(0, 0.15, 0)))
  }
  for (const side of [1, -1]) {
    for (let i = 0; i < 3; i++) {
      const long = 0.2 - i * 0.045
      const root = move(side * 0.02, 0.575 - i * 0.03, 0).multiply(spin(0, 0, -side * (58 + i * 20)))
      piece.put(feather(0.032, long * 1.2, 0.008), i % 2 ? ivory : gold, 'weapon', root)
    }
  }
  return [piece]
}
