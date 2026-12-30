import { Matrix4 } from 'three'
import { limbFrame, PALM, rest } from './human.ts'
import { blade, cloth, ember, fur, gold, iron, leather, MOUNTAIN, shadow, steel, stone, type Drawing } from './materials.ts'
import { noise } from './noise.ts'
import { Piece } from './sculpture.ts'
import { ball, box, cone, egg, limb, ring, rock, Solid, trail } from './solid.ts'

/**
 * The tank of the stone rune. Few big shapes that can be read from afar: boulders
 * on the shoulders, horns, a slab that burns on the chest, a sword as tall as him.
 */

/** The sign, `tall` metres high, on the side of a shape that looks along +z. */
const sign = (tall: number, x = 0, y = 0): Drawing => (a, b, c) => (c > 0 ? MOUNTAIN((a - x) / tall, (b - y) / tall) * tall : 1)
const move = (x: number, y: number, z: number) => new Matrix4().makeTranslation(x, y, z)
const spin = (x: number, y: number, z: number) => {
  const k = Math.PI / 180
  return new Matrix4().makeRotationY(y * k).multiply(new Matrix4().makeRotationX(x * k)).multiply(new Matrix4().makeRotationZ(z * k))
}
/** A big nail with a round head, that looks along +z. */
const nail = (r: number) => egg(r, r, r * 0.75)

/** A plate that ends with a point, curved around the body. */
function shield(w: number, h: number, thick: number): Solid {
  return box(w, h, thick, Math.min(thick * 0.9, 0.012))
    .cut(box(w * 2, h, 0.2).turn(0, 0, 32).at(w * 1.05, -h * 1.75, 0))
    .cut(box(w * 2, h, 0.2).turn(0, 0, -32).at(-w * 1.05, -h * 1.75, 0))
    .bend((x, y, z) => [x, y, z + x * x * 2.2], 0.85, 0.05)
}

function torso(body: Piece): void {
  body.put(
    egg(0.2, 0.2, 0.15).at(0, 1.05, 0).add(egg(0.16, 0.18, 0.13).at(0, 0.88, 0), 0.08).add(egg(0.2, 0.13, 0.17).at(0, 0.74, 0), 0.08),
    leather, ['hips', 'spine', 'chest'],
  )
  // A chest like a barrel, that goes in towards the belly.
  const chest = egg(0.29, 0.2, 0.2).at(0, 1.17, 0.0)
    .add(egg(0.15, 0.115, 0.1).at(0.115, 1.185, 0.125), 0.045)
    .add(egg(0.15, 0.115, 0.1).at(-0.115, 1.185, 0.125), 0.045)
    .add(egg(0.2, 0.1, 0.165).at(0, 1.03, 0.012), 0.06)
  const neck = egg(0.15, 0.13, 0.15).at(0, 1.4, 0.03)
  const plate = chest.cut(neck, 0.012).between(0.975, 1.5, 0.014)
  body.put(plate, steel, 'chest')
  body.put(chest.grow(0.016).cut(neck.grow(-0.004), 0.008).keep(neck.grow(0.026), 0.008), gold, 'chest')
  body.put(chest.grow(0.016).between(0.968, 1.008, 0.012), gold, 'chest')
  // The slab of the rune: it holds the two halves together.
  const slab = move(0, 1.145, 0.226).multiply(spin(-6, 0, 0))
  body.put(rock(0.122, 0.132, 0.052, 5, 16, 0.12), stone({ drawing: sign(0.135), wide: 0.0088 }), 'chest', slab)
  for (const [x, y] of [[0.092, 0.085], [-0.092, 0.085], [0.088, -0.092], [-0.088, -0.092]] as const) {
    body.put(limb([x, y, 0.018], [x * 1.22, y * 1.2, -0.03], 0.024, 0.018), gold, 'chest', slab)
  }

  // Two hoops on the belly, and the belt with its boulder.
  for (let i = 0; i < 2; i++) {
    const y = 0.985 - i * 0.056
    body.put(
      cone(y - 0.07, y, 0.196 - i * 0.004, 0.182 - i * 0.004, 0.172, 0.158).hollow(0.03).grow(0.006),
      i ? steel : iron, i ? ['spine', 'hips'] : ['spine'],
    )
  }
  body.put(cone(0.792, 0.862, 0.232, 0.218, 0.202, 0.19).hollow(0.04).grow(0.008), leather, 'hips')
  body.put(rock(0.082, 0.078, 0.05, 12, 14, 0.1).at(0, 0.828, 0.215), stone({ drawing: sign(0.078, 0, 0.828), wide: 0.0068 }), 'hips')
  body.put(egg(0.098, 0.094, 0.034).cut(egg(0.07, 0.066, 0.2)).at(0, 0.828, 0.212), gold, 'hips')
  for (const side of [1, -1]) body.put(nail(0.02).turn(0, side * 48, 0).at(side * 0.168, 0.828, 0.152), gold, 'hips')

  // A short skirt of the colour of the side, under plates of rock and gold.
  const skirt = cone(0.5, 0.82, 0.31, 0.2, 0.29, 0.18).hollow(0.02)
    .bend((x, y, z) => {
      const open = Math.max(0, 1 - (y - 0.5) / 0.32)
      const wave = 1 - 0.07 * open * Math.sin(Math.atan2(x, z) * 10)
      return [x * wave, y, z * wave]
    }, 0.8, 0.03)
  body.put(skirt, cloth({ border: (_, y) => y - 0.5, trim: 0.024 }), ['hips', 'thigh.L', 'thigh.R'])
  for (const side of [1, -1] as const) {
    const bone = side === 1 ? 'thigh.L' : 'thigh.R'
    for (const [angle, w, h, x, z] of [[36, 0.092, 0.142, 0.152, 0.205], [88, 0.088, 0.125, 0.25, 0.02]] as const) {
      const at = move(side * x, 0.69, z).multiply(spin(-15, side * angle, 0))
      body.put(shield(w, h, 0.016), gold, ['hips', bone], at)
      body.put(shield(w * 0.79, h * 0.82, 0.029).at(0, 0.004, 0), angle < 50 ? steel : iron, ['hips', bone], at)
      if (angle < 50) body.put(rock(0.036, 0.044, 0.026, 40, 12, 0.1).at(0, 0.02, 0.024), stone(), ['hips', bone], at)
    }
  }
}

function arm(body: Piece, side: 1 | -1): void {
  const end = side === 1 ? 'L' : 'R'
  const [shoulder, upper, fore, hand] = [`shoulder.${end}`, `arm.${end}`, `forearm.${end}`, `hand.${end}`] as const
  const [u, f, h] = [limbFrame(upper), limbFrame(fore), limbFrame(hand)]
  const at = (name: string) => rest(name).toArray()
  /** Away from the body, along the x of the limbs. */
  const out = -side

  body.put(limb([side * 0.16, 1.24, -0.01], at(upper), 0.1, 0.098).add(limb(at(upper), at(fore), 0.09, 0.076), 0.03), leather, ['chest', upper, fore])
  body.put(limb(at(fore), at(hand), 0.074, 0.055), leather, [upper, fore, hand])

  // The boulder of the shoulder, on a rim of gold and two plates.
  const cap = move(side * 0.325, 1.335, -0.012).multiply(spin(0, 0, -side * 17))
  const top: Drawing = (x, y, z) => (y > 0 ? MOUNTAIN((x * side - 0.03) / 0.17, -(z - 0.01) / 0.17) * 0.17 : 1)
  body.put(rock(0.2, 0.158, 0.205, side === 1 ? 21 : 34, 20, 0.18, 0.018).between(-0.03, 0.4, 0.02), stone({ drawing: top, wide: 0.0105 }), [shoulder, upper], cap)
  body.put(egg(0.2, 0.13, 0.206).hollow(0.05).between(-0.066, -0.012, 0.014), gold, [shoulder, upper], cap)
  body.put(egg(0.182, 0.15, 0.188).hollow(0.04).between(-0.115, -0.05, 0.012), steel, [shoulder, upper], cap)
  for (const [x, y, z, r, tilt, lean] of [
    [0.15, 0.115, 0.085, 0.056, -38, 26], [0.175, 0.105, -0.055, 0.062, -46, -18], [0.075, 0.15, -0.095, 0.045, -16, -30],
  ] as const) {
    const tooth = rock(r * 0.72, r * 2.1, r * 0.72, Math.round(x * 900), 13, 0.12, 0.008).turn(lean, 0, side * tilt).at(side * x, y, z)
    body.put(tooth, stone(), [shoulder, upper], cap)
  }
  body.put(cone(0.13, 0.215, 0.098, 0.112, 0.1, 0.114).hollow(0.026).grow(0.006), iron, upper, u)
  body.put(ring(0.112, 0.013).at(0, 0.212, 0), gold, upper, u)

  // The elbow, and a bracer as big as a bucket.
  body.put(rock(0.05, 0.062, 0.05, 55, 12, 0.12).at(out * 0.076, 0.0, -0.02), stone(), fore, f)
  const bracer = cone(0.035, 0.225, 0.096, 0.124, 0.096, 0.124).hollow(0.034).grow(0.006)
  body.put(bracer, steel, fore, f)
  body.put(ring(0.1, 0.0165).at(0, 0.036, 0), gold, fore, f)
  body.put(ring(0.127, 0.0185).at(0, 0.222, 0), gold, fore, f)
  const slab = f.clone().multiply(spin(0, out * 62, 0)).multiply(move(0, 0.13, 0.108)).multiply(spin(8, 0, 0))
  body.put(rock(0.062, 0.088, 0.038, side === 1 ? 51 : 52, 14, 0.12), stone({ drawing: sign(0.078), wide: 0.0066 }), fore, slab)

  // A big glove, closed on a stick that goes along z.
  body.put(box(0.042, 0.05, 0.066, 0.026).at(out * 0.03, 0.058, 0).add(limb([0, -0.02, 0], [out * 0.012, 0.04, 0], 0.056, 0.05), 0.03), leather, hand, h)
  body.put(box(0.017, 0.05, 0.066, 0.015).at(out * 0.072, 0.058, 0).bend((x, y, z) => [x + out * z * z * 4, y, z], 0.85, 0.03), steel, hand, h)
  for (let i = 0; i < 4; i++) {
    const z = 0.052 - i * 0.0345
    const r = 0.0185 - Math.abs(i - 1.3) * 0.0012
    const around = (angle: number, big: number): [number, number, number] => {
      const a = (angle * Math.PI) / 180
      return [out * Math.cos(a) * big, PALM + Math.sin(a) * big, z]
    }
    const [a, b, c, d] = [around(8, 0.05), around(80, 0.049), around(160, 0.046), around(228, 0.041)]
    body.put(trail([[...a, r], [...b, r], [...c, r], [...d, r * 0.9]], 0.006), leather, hand, h)
    body.put(limb(around(8, 0.061), around(68, 0.06), 0.0178, 0.0168), steel, hand, h)
    body.put(ball(0.0215).at(...around(6, 0.061)), gold, hand, h)
  }
  body.put(
    trail([[out * 0.014, 0.05, 0.056, 0.025], [-out * 0.034, 0.08, 0.072, 0.0215], [-out * 0.05, 0.125, 0.045, 0.0185]], 0.008), leather, hand, h,
  )
}

function leg(body: Piece, side: 1 | -1): void {
  const end = side === 1 ? 'L' : 'R'
  const [thigh, calf, foot, toes] = [`thigh.${end}`, `calf.${end}`, `foot.${end}`, `toes.${end}`] as const
  const [t, c] = [limbFrame(thigh), limbFrame(calf)]
  const at = (name: string) => rest(name).toArray()
  body.put(limb(at(thigh), at(calf), 0.125, 0.09), leather, ['hips', thigh, calf])
  body.put(limb(at(calf), at(foot), 0.09, 0.075), leather, [thigh, calf, foot])
  body.put(cone(0.13, 0.25, 0.136, 0.118, 0.14, 0.122).hollow(0.03).grow(0.006), iron, thigh, t)
  body.put(ring(0.124, 0.0155).at(0, 0.25, 0.002), gold, thigh, t)

  // A boulder on the knee, and greaves that open towards the ground.
  body.put(rock(0.09, 0.098, 0.07, side === 1 ? 61 : 62, 14, 0.12).at(0, 0.0, 0.072), stone(), calf, c)
  const greave = cone(0.055, 0.3, 0.108, 0.138, 0.112, 0.146)
    .bend((x, y, z) => [x, y, z - (z > 0 ? 0.026 * Math.exp(-Math.abs(x) * 16) : 0)], 0.85, 0.03).between(0.056, 0.3, 0.012)
  body.put(greave, steel, calf, c)
  body.put(ring(0.114, 0.0165).at(0, 0.062, 0.002), gold, calf, c)
  body.put(cone(0.268, 0.302, 0.136, 0.142, 0.146, 0.152).grow(0.012), gold, calf, c)
  body.put(rock(0.062, 0.084, 0.036, side === 1 ? 71 : 72, 14, 0.1).at(0, 0.172, 0.142), stone({ drawing: sign(0.076, 0, 0.172), wide: 0.0064 }), calf, c)

  // Boots like anvils.
  const frame = move(side * 0.19, 0, 0.03).multiply(spin(0, side * 6, 0))
  const boot = egg(0.112, 0.15, 0.215).at(0, 0.0, 0.035).add(limb([0, 0.06, -0.045], [0, 0.14, -0.05], 0.1, 0.092), 0.05)
  body.put(boot.keep(box(0.3, 0.15, 0.4).at(0, 0.178, 0), 0.014), leather, [foot, toes], frame)
  body.put(egg(0.124, 0.2, 0.228).at(0, 0, 0.035).keep(box(0.3, 0.018, 0.4, 0.004).at(0, 0.02, 0), 0.01), iron, [foot, toes], frame)
  for (let i = 0; i < 3; i++) {
    const z = 0.178 - i * 0.068
    const lame = egg(0.124 + i * 0.001, 0.158 + i * 0.012, 0.226).at(0, 0.0, 0.035)
      .keep(box(0.3, 0.3, 0.043, 0.01).turn(-24, 0, 0).at(0, 0.1, z), 0.01).keep(box(0.3, 0.15, 0.4).at(0, 0.186, 0), 0.01)
    body.put(lame.grow(0.004 + i * 0.003), i === 1 ? iron : steel, i === 0 ? toes : foot, frame)
  }
  body.put(rock(0.058, 0.05, 0.05, 77, 12, 0.12).at(0, 0.09, 0.215), stone(), toes, frame)
}

function helm(body: Piece): void {
  const HEAD = 'head'
  const skull = egg(0.158, 0.185, 0.175).at(0, 1.575, 0.005)
    .add(limb([0, 1.56, 0.045], [0, 1.45, 0.07], 0.13, 0.1), 0.06)
    .bend((x, y, z) => [x, y, z - (z > 0 ? 0.034 * Math.exp(-Math.abs(x) * 15) : 0)], 0.85, 0.04)
  // Two angry eyes and a slit down to the chin.
  const gaps = box(0.112, 0.0185, 0.2, 0.008).at(0, 1.552, 0.2)
    .bend((x, y, z) => [x, y - Math.abs(x) * 0.42, z], 0.88, 0.05)
    .add(box(0.0125, 0.075, 0.2, 0.008).at(0, 1.47, 0.2), 0.012)
  const face = skull.between(1.36, 1.9, 0.014)
  body.put(face.hollow(0.026).cut(gaps, 0.006), steel, HEAD)
  body.put(egg(0.132, 0.155, 0.145).at(0, 1.55, 0.01), shadow, HEAD)
  for (const side of [1, -1]) {
    body.put(egg(0.034, 0.0165, 0.018).turn(0, side * 20, side * 24).at(side * 0.056, 1.576, 0.146), ember, HEAD)
  }
  // Gold around the face: the brow comes down between the eyes.
  body.put(
    skull.grow(0.017).cut(gaps.grow(0.008), 0.006).bend((x, y, z) => [x, y - Math.abs(x) * 0.42 * (z > 0 ? 1 : 0.25), z], 0.85, 0.04).between(1.578, 1.625, 0.012),
    gold, HEAD,
  )
  body.put(skull.grow(0.015).cut(gaps.grow(0.01), 0.006).between(1.355, 1.392, 0.012), gold, HEAD)
  body.put(skull.grow(0.02).keep(box(0.026, 0.3, 0.4, 0.004).at(0, 1.9, -0.06), 0.01), iron, HEAD)

  // A crest of rock, and horns that go forward like those of a bull.
  for (let i = 0; i < 5; i++) {
    const angle = 0.62 - i * 0.5
    const tall = 0.062 + 0.034 * Math.sin(((i + 0.6) / 5) * Math.PI)
    const tooth = rock(0.03, tall, 0.05, 80 + i, 12, 0.12, 0.008).turn(((angle - 0.4) * 180) / Math.PI, 0, 0)
      .at(0, 1.575 + Math.cos(angle) * 0.198, Math.sin(angle) * 0.185)
    body.put(tooth, stone(), HEAD)
  }
  for (const side of [1, -1]) {
    const horn = trail([
      [side * 0.13, 1.635, -0.005, 0.056], [side * 0.205, 1.648, 0.0, 0.054], [side * 0.275, 1.69, 0.035, 0.046],
      [side * 0.312, 1.765, 0.09, 0.034], [side * 0.305, 1.845, 0.145, 0.019], [side * 0.285, 1.9, 0.18, 0.004],
    ], 0.02)
    body.put(horn, stone(), HEAD)
    body.put(ring(0.058, 0.0165).turn(0, 0, side * 82).at(side * 0.158, 1.638, -0.003), gold, HEAD)
    body.put(ring(0.0505, 0.01).turn(0, side * -18, side * 64).at(side * 0.246, 1.668, 0.018), gold, HEAD)
  }
  // The collar: two big hoops, no neck to be seen.
  body.put(cone(1.285, 1.36, 0.165, 0.14, 0.16, 0.145).hollow(0.03).grow(0.008).at(0, 0, 0.022), iron, ['chest', 'neck'])
  body.put(ring(0.147, 0.0155).at(0, 1.362, 0.022), gold, ['chest', 'neck'])
}

/** A sheet that hangs: `at` gives its depth and `half` its half width at each height. */
function sheet(low: number, high: number, thick: number, at: (x: number, y: number) => number, half: (y: number) => number, hem: (x: number) => number, depth: number): Solid {
  return new Solid((x, y, z) => {
    const side = (Math.abs(x) - half(y)) * 0.9
    const end = Math.max(y - high, low + hem(x) - y) * 0.85
    return Math.hypot((z - at(x, y)) * 0.68, Math.max(side + thick, end + thick, 0)) - thick
  }, Math.hypot((high - low) / 2, 0.55, 0.3), 0, (low + high) / 2, depth)
}

function cape(): Piece {
  const [low, high] = [0.13, 1.34]
  const fall = (y: number) => Math.max(0, (high - y) / (high - low))
  const half = (y: number) => 0.25 + 0.2 * fall(y) ** 0.8
  const depth = (x: number, y: number) => {
    const t = fall(y)
    // Few folds, as deep as a hand.
    return -0.235 - 0.24 * t ** 0.85 + (0.75 - 0.4 * t) * x * x + 0.05 * t ** 0.7 * Math.sin(x * 21 + 0.8) - 0.02 * Math.sin(t * 5)
  }
  // Torn in big teeth.
  const hem = (x: number) => 0.05 * Math.abs((((x * 7 + 40.2) % 1) + 1) % 1 - 0.5) + 0.03 * noise(x * 9, 3, 0, 5)
  const border: Drawing = (x, y) => Math.min(half(y) - Math.abs(x), y - low - hem(x))
  const emblem: Drawing = (x, y) => MOUNTAIN(x / 0.4, (y - 0.78) / 0.4) * 0.4
  const piece = new Piece(0.0085)
  piece.put(sheet(low, high, 0.011, depth, half, hem, -0.33), cloth({ border, trim: 0.034, emblem: { drawing: emblem, wide: 0.0155 } }), ['chest', 'cape.1', 'cape.2', 'cape.3'])
  const collar = trail([
    [0.23, 1.385, 0.035, 0.035], [0.225, 1.395, -0.03, 0.066], [0.17, 1.405, -0.125, 0.084], [0, 1.41, -0.175, 0.092],
    [-0.17, 1.405, -0.125, 0.084], [-0.225, 1.395, -0.03, 0.066], [-0.23, 1.385, 0.035, 0.035],
  ], 0.04)
  piece.put(collar, fur, ['chest'])
  return piece
}

function tabard(): Piece {
  const [low, high] = [0.34, 0.8]
  const half = (y: number) => 0.088 + 0.03 * ((high - y) / (high - low))
  const depth = (x: number, y: number) => {
    const t = (high - y) / (high - low)
    return 0.218 + 0.105 * t ** 0.8 - 1.6 * x * x + 0.008 * t * Math.sin(x * 40 + 1)
  }
  const hem = (x: number) => Math.abs(x) * 0.85
  const border: Drawing = (x, y) => Math.min(half(y) - Math.abs(x), (y - low - hem(x)) * 0.76)
  const emblem: Drawing = (x, y) => MOUNTAIN(x / 0.12, (y - 0.57) / 0.12) * 0.12
  return new Piece(0.0075).put(
    sheet(low, high, 0.009, depth, half, hem, 0.27),
    cloth({ border, trim: 0.02, emblem: { drawing: emblem, wide: 0.0075 } }), ['hips', 'tabard.1', 'tabard.2'],
  )
}

export function tank(): Piece[] {
  const body = new Piece(0.0075)
  torso(body)
  for (const side of [1, -1] as const) {
    arm(body, side)
    leg(body, side)
  }
  helm(body)
  return [body, cape(), tabard()]
}

/** Its sword: a slab with waves on the edges. It points along +y, and the fist is at zero. */
export function flamberge(): Piece[] {
  const piece = new Piece(0.0055)
  const [START, TIP] = [0.17, 1.5]
  const wide = (y: number) => {
    const t = Math.max(0, Math.min(1, (y - START) / (TIP - START)))
    const wave = 0.017 * Math.sin((y - START) * 27) * Math.min(1, t * 5) * Math.min(1, (1 - t) * 4)
    // Larger near the end, then a point.
    return Math.min(0.088 + 0.028 * t + wave, (TIP - y) * 0.62)
  }
  const half: Drawing = (x, y) => (wide(y) - Math.abs(x)) * 0.8
  const steelBlade = new Solid((x, y, z) => {
    const inside = Math.min(1, Math.max(0, half(x, y, 0) / 0.034))
    // Thick in the middle, thin on the edge, with a canal.
    const canal = 0.007 * Math.max(0, 1 - (x / 0.026) ** 2) * (y < 1.2 ? 1 : 0)
    const thick = 0.0035 + 0.0185 * inside - canal
    return Math.max((Math.abs(z) - thick) * 0.72, -half(x, y, 0), START - y)
  }, 0.72, 0, (START + TIP) / 2, 0)
  const signs: Drawing = (x, y) => {
    const k = Math.max(0, Math.min(3, Math.round((y - 0.48) / 0.2)))
    return MOUNTAIN(x / 0.075, (y - 0.48 - k * 0.2) / 0.12) * 0.075
  }
  piece.put(steelBlade, blade({ drawing: signs, wide: 0.0062 }, half), 'weapon')
  // The guard: a boulder between two claws of gold.
  for (const side of [1, -1]) {
    piece.put(trail([
      [side * 0.04, 0.142, 0, 0.034], [side * 0.12, 0.138, 0, 0.03], [side * 0.19, 0.168, 0, 0.026], [side * 0.232, 0.23, 0, 0.018], [side * 0.236, 0.29, 0, 0.003],
    ], 0.016), gold, 'weapon')
    piece.put(rock(0.036, 0.036, 0.036, side === 1 ? 101 : 102, 12, 0.1).at(side * 0.15, 0.148, 0), stone(), 'weapon')
  }
  piece.put(rock(0.085, 0.086, 0.056, 103, 14, 0.1).at(0, 0.165, 0), stone({ drawing: (x, y) => MOUNTAIN(x / 0.082, (y - 0.165) / 0.082) * 0.082, wide: 0.0066 }), 'weapon')
  // The grip, tied with a large strap, and a boulder to balance.
  const grip = cone(-0.35, 0.1, 0.0245, 0.0265, 0.0235, 0.0255)
    .bend((x, y, z) => {
      const twist = 1 - 0.1 * Math.sin(y * 190 + Math.atan2(x, z))
      return [x * twist, y, z * twist]
    }, 0.82, 0.01)
  piece.put(grip, leather, 'weapon')
  piece.put(ring(0.0285, 0.0115).at(0, 0.096, 0), gold, 'weapon')
  piece.put(ring(0.0275, 0.0115).at(0, -0.345, 0), gold, 'weapon')
  piece.put(rock(0.058, 0.056, 0.058, 104, 14, 0.12).at(0, -0.4, 0), stone(), 'weapon')
  return [piece]
}
