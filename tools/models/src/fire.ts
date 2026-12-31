import { Human, LIGHT } from './human.ts'
import { blade, carvedGold, carvedIron, cloth, COAL, crystal, darkLeather, ember, FIRE, FLAME, gold, iron, leather, skin, type Drawing } from './materials.ts'
import { noise } from './noise.ts'
import { endOf, fist, folds, move, nail, sheet, shield, sign, spin, tube, type Side } from './parts.ts'
import { Piece } from './sculpture.ts'
import { box, cone, egg, limb, ring, Solid, trail } from './solid.ts'

/**
 * The one of the fire rune: a duellist. Slim and pointed: a hood with a beak, a mask,
 * one shoulder of flames, a scarf with two long tails, a sabre with the edge red hot.
 */

const human = new Human(LIGHT)
const flame = (tall: number, x = 0, y = 0): Drawing => sign(FLAME, tall, x, y)

function torso(body: Piece): void {
  body.put(
    egg(0.155, 0.19, 0.115).at(0, 1.07, 0).add(egg(0.122, 0.16, 0.1).at(0, 0.9, 0), 0.07).add(egg(0.152, 0.115, 0.13).at(0, 0.755, 0), 0.07),
    cloth({ colors: COAL }), ['hips', 'spine', 'chest'],
  )
  const chest = egg(0.205, 0.17, 0.145).at(0, 1.17, 0)
    .add(egg(0.105, 0.085, 0.07).at(0.08, 1.185, 0.085), 0.04)
    .add(egg(0.105, 0.085, 0.07).at(-0.08, 1.185, 0.085), 0.04)
    .add(egg(0.14, 0.1, 0.115).at(0, 1.03, 0.008), 0.05)
  // The jacket is open in a point at the neck.
  const neck = egg(0.1, 0.17, 0.2).at(0, 1.4, 0.1)
  body.put(chest.cut(neck, 0.012).between(0.985, 1.42, 0.012), darkLeather, 'chest')
  body.put(chest.grow(0.011).cut(neck.grow(-0.003), 0.006).keep(neck.grow(0.017), 0.006), gold, 'chest')
  body.put(chest.grow(0.012).keep(box(0.024, 0.5, 0.5, 0.006).turn(0, 0, 40).at(0, 1.13, 0), 0.008).between(1.0, 1.36, 0.01), leather, 'chest')
  const brooch = move(0, 1.135, 0.158).multiply(spin(-4, 0, 0))
  body.put(egg(0.07, 0.078, 0.028), carvedGold({ drawing: flame(0.105), wide: 0.0062, light: FIRE }), 'chest', brooch)

  // A stiff belt around the belly, with three straps.
  body.put(cone(0.862, 1.0, 0.14, 0.158, 0.115, 0.132).hollow(0.03).grow(0.006), darkLeather, ['spine', 'hips'])
  for (let i = 0; i < 3; i++) {
    const y = 0.885 + i * 0.043
    body.put(tube(y - 0.0125, y + 0.0125, 0.156 + i * 0.006, 0.157 + i * 0.006, 0.018, 0.131 + i * 0.006, 0.132 + i * 0.006).grow(0.002), leather, ['spine', 'hips'])
    body.put(box(0.017, 0.017, 0.01, 0.004).at(0.03, y, 0.13 + i * 0.006), gold, ['spine', 'hips'])
  }
  body.put(cone(0.79, 0.85, 0.182, 0.164, 0.158, 0.142).hollow(0.03).grow(0.008), leather, 'hips')
  body.put(egg(0.052, 0.05, 0.03).at(0, 0.82, 0.162), carvedGold({ drawing: flame(0.066, 0, 0.82), wide: 0.0048, light: FIRE }), 'hips')
  for (const [x, z, turn] of [[-0.165, 0.075, -62], [0.178, -0.05, 105]] as const) {
    const pouch = move(x, 0.775, z).multiply(spin(0, turn, 0))
    body.put(box(0.044, 0.05, 0.028, 0.014), leather, 'hips', pouch)
    body.put(box(0.047, 0.022, 0.033, 0.01).at(0, 0.032, 0), darkLeather, 'hips', pouch)
    body.put(nail(0.011).at(0, 0.014, 0.032), gold, 'hips', pouch)
  }
  // Flasks of oil, ready on the other side.
  for (let i = 0; i < 2; i++) {
    const flask = move(0.15 + i * 0.03, 0.78, 0.115 - i * 0.055).multiply(spin(0, 48 + i * 18, -8))
    body.put(limb([0, -0.035, 0], [0, 0.02, 0], 0.02, 0.018), crystal(FIRE), 'hips', flask)
    body.put(limb([0, 0.034, 0], [0, 0.05, 0], 0.012, 0.012), gold, 'hips', flask)
  }

  // The coat opens in front, to leave the legs free.
  const tails = folds(tube(0.44, 0.83, 0.285, 0.165, 0.02, 0.275, 0.145), 0.44, 0.83, 9, 0.08)
    .cut(egg(0.17, 0.42, 0.3).at(0, 0.44, 0.24))
  const hem: Drawing = (x, y, z) => Math.min(y - 0.44, egg(0.17, 0.42, 0.3).d(x, y - 0.44, z - 0.24))
  body.put(tails, cloth({ border: hem, trim: 0.02 }), ['hips', 'thigh.L', 'thigh.R'])
  // One guard, on the side that goes forward.
  const guard = move(-0.185, 0.66, 0.1).multiply(spin(-10, -62, 0))
  body.put(shield(0.078, 0.135, 0.014), gold, ['hips', 'thigh.R'], guard)
  body.put(shield(0.062, 0.112, 0.024).at(0, 0.004, 0), carvedIron({ drawing: flame(0.085, 0, 0.03), wide: 0.0052, light: FIRE }), ['hips', 'thigh.R'], guard)
}

function arm(body: Piece, side: Side): void {
  const end = endOf(side)
  const [shoulder, upper, fore, hand] = [`shoulder.${end}`, `arm.${end}`, `forearm.${end}`, `hand.${end}`] as const
  const [u, f] = [human.frame(upper), human.frame(fore)]
  const at = (name: string) => human.rest(name).toArray()
  const out = -side

  // Bare arms, with the muscles of someone who trains.
  body.put(
    limb([side * 0.12, 1.24, -0.005], at(upper), 0.085, 0.076).add(limb(at(upper), at(fore), 0.066, 0.052), 0.03)
      .add(egg(0.056, 0.082, 0.062).place(u).at(side * 0.09, -0.085, 0.006), 0.03),
    skin, ['chest', upper, fore],
  )
  body.put(limb(at(fore), at(hand), 0.054, 0.04), skin, [upper, fore, hand])

  // Strips of cloth above the elbow.
  for (let i = 0; i < 3; i++) {
    body.put(ring(0.0655 - i * 0.002, 0.0125).turn(i % 2 ? 9 : -7, 0, 5).at(0, 0.165 + i * 0.022, 0), cloth(), upper, u)
  }
  const bracer = cone(0.03, 0.225, 0.062, 0.08, 0.062, 0.08).hollow(0.03).grow(0.006)
  body.put(bracer, darkLeather, fore, f)
  body.put(ring(0.067, 0.011).at(0, 0.034, 0), gold, fore, f)
  body.put(ring(0.084, 0.0125).at(0, 0.222, 0), gold, fore, f)
  // A plate with three blades that sweep back, like fire in the wind.
  const plate = f.clone().multiply(spin(0, out * 70, 0)).multiply(move(0, 0.128, 0.077))
  body.put(egg(0.044, 0.09, 0.02), carvedIron({ drawing: flame(0.09), wide: 0.0048, light: FIRE }), fore, plate)
  for (let i = 0; i < 3; i++) {
    const y = 0.185 - i * 0.052
    body.put(trail([[0, y, 0.0, 0.017], [0, y - 0.035, 0.034, 0.014], [0, y - 0.085, 0.052, 0.003]], 0.008).at(0, -0.128, 0), gold, fore, plate)
  }
  fist(body, human, side, { skin: darkLeather, knuckle: iron })

  if (side === -1) {
    // Only a strap and a small cap on the arm of the sword.
    const cap = move(-0.235, 1.3, -0.008).multiply(spin(0, 0, 24))
    body.put(egg(0.094, 0.072, 0.1).hollow(0.03).between(-0.03, 0.2, 0.01), darkLeather, [shoulder, upper], cap)
    body.put(egg(0.097, 0.075, 0.103).hollow(0.03).between(-0.042, -0.02, 0.006), gold, [shoulder, upper], cap)
    return
  }
  // The other shoulder is a fire: iron petals one on the other, hot at the tips.
  const cap = move(0.245, 1.32, -0.01).multiply(spin(0, 0, -20))
  body.put(egg(0.138, 0.11, 0.145).hollow(0.035).between(-0.04, 0.3, 0.014), carvedIron({
    drawing: (x, y, z) => (y > 0 ? FLAME(-(z - 0.005) / 0.13, (x - 0.02) / 0.13) * 0.13 : 1), wide: 0.0072, light: FIRE,
  }), [shoulder, upper], cap)
  body.put(egg(0.143, 0.114, 0.15).hollow(0.03).between(-0.058, -0.028, 0.008), gold, [shoulder, upper], cap)
  body.put(egg(0.127, 0.12, 0.134).hollow(0.03).between(-0.105, -0.05, 0.01), leather, [shoulder, upper], cap)
  for (const [z, tall, thick] of [[0.088, 0.13, 0.036], [0.018, 0.2, 0.044], [-0.062, 0.155, 0.039]] as const) {
    const petal: [number, number, number, number][] = [
      [0.055, 0.062, z, thick], [0.1, 0.062 + tall * 0.42, z - 0.012, thick * 0.82],
      [0.105, 0.062 + tall * 0.75, z - 0.034, thick * 0.5], [0.075, 0.062 + tall, z - 0.066, 0.004],
    ]
    body.put(trail(petal, 0.02), iron, [shoulder, upper], cap)
    body.put(trail(petal.map(([a, b, c, r]) => [a + 0.012, b + 0.006, c, r * 0.86] as const).slice(1), 0.016), ember(FIRE), [shoulder, upper], cap)
  }
}

function leg(body: Piece, side: Side): void {
  const end = endOf(side)
  const [thigh, calf, foot, toes] = [`thigh.${end}`, `calf.${end}`, `foot.${end}`, `toes.${end}`] as const
  const [t, c] = [human.frame(thigh), human.frame(calf)]
  const at = (name: string) => human.rest(name).toArray()
  body.put(limb(at(thigh), at(calf), 0.098, 0.066), cloth({ colors: COAL }), ['hips', thigh, calf])
  body.put(limb(at(calf), at(foot), 0.066, 0.05), cloth({ colors: COAL }), [thigh, calf, foot])
  for (const y of [0.15, 0.2]) body.put(ring(0.083 - (y - 0.15) * 0.14, 0.011).turn(side * 4, 0, side * 7).at(0, y, 0.002), leather, thigh, t)

  // High boots with the top turned down.
  body.put(cone(0.09, 0.32, 0.082, 0.062, 0.088, 0.07).hollow(0.03).grow(0.004), leather, [calf, foot], c)
  body.put(cone(0.07, 0.125, 0.1, 0.087, 0.105, 0.093).hollow(0.024).grow(0.006), darkLeather, calf, c)
  for (const y of [0.19, 0.245]) body.put(ring(0.075 - (y - 0.19) * 0.08, 0.0085).at(0, y, 0.002), darkLeather, calf, c)
  // The knee ends with a flame.
  body.put(egg(0.056, 0.062, 0.04).at(0, 0.0, 0.052), iron, calf, c)
  body.put(trail([[0, 0.02, 0.09, 0.022], [0, -0.05, 0.102, 0.018], [0, -0.115, 0.085, 0.003]], 0.012), gold, calf, c)
  const shin = c.clone().multiply(move(0, 0.2, 0.078)).multiply(spin(3, 0, 0))
  body.put(shield(0.036, 0.085, 0.012), iron, calf, shin)

  const frame = move(side * 0.15, 0, 0.02).multiply(spin(0, side * 6, 0))
  const boot = egg(0.066, 0.1, 0.155).at(0, 0.0, 0.045).add(limb([0, 0.05, -0.04], [0, 0.13, -0.042], 0.062, 0.058), 0.04)
  body.put(boot.keep(box(0.3, 0.15, 0.4).at(0, 0.17, 0), 0.01), leather, [foot, toes], frame)
  body.put(egg(0.073, 0.15, 0.165).at(0, 0, 0.045).keep(box(0.3, 0.013, 0.4, 0.004).at(0, 0.014, 0), 0.008), darkLeather, [foot, toes], frame)
  body.put(egg(0.07, 0.106, 0.162).at(0, 0, 0.045).keep(box(0.3, 0.2, 0.05, 0.01).at(0, 0.21, 0.2), 0.008), iron, toes, frame)
}

function head(body: Piece): void {
  const HEAD = 'head'
  body.put(limb([0, 1.28, -0.01], [0, 1.45, 0.0], 0.066, 0.06), skin, ['chest', 'neck', 'head'])
  const face = egg(0.118, 0.142, 0.13).at(0, 1.575, 0.012).add(limb([0, 1.52, 0.05], [0, 1.462, 0.074], 0.085, 0.05), 0.05)
  body.put(face, skin, HEAD)
  // A mask from the nose down, with a ridge in the middle.
  const mask = face.grow(0.013).bend((x, y, z) => [x, y, z - (z > 0 ? 0.03 * Math.exp(-Math.abs(x) * 22) : 0)], 0.85, 0.04)
  const top = (x: number) => 1.565 - Math.abs(x) * 0.12
  const lower = new Solid((x, y, z) => Math.max(mask.d(x, y, z), (y - top(x)) * 0.95, 1.4 - y), 0.2, 0, 1.5, 0.03)
  body.put(lower, iron, HEAD)
  const rim = mask.grow(0.007)
  body.put(new Solid((x, y, z) => Math.max(rim.d(x, y, z), Math.abs(y - top(x)) * 0.95 - 0.009), 0.2, 0, 1.55, 0.02), gold, HEAD)
  for (const side of [1, -1]) {
    for (let i = 0; i < 3; i++) {
      body.put(limb([side * 0.04, 1.5 - i * 0.021, 0.139 - i * 0.005], [side * 0.073, 1.512 - i * 0.021, 0.113 - i * 0.005], 0.0052, 0.0042), ember(FIRE), HEAD)
    }
    body.put(egg(0.031, 0.0135, 0.016).turn(0, side * 22, side * 22).at(side * 0.05, 1.592, 0.129), ember(FIRE), HEAD)
    // Angry brows.
    body.put(trail([[side * 0.014, 1.6, 0.15, 0.011], [side * 0.054, 1.622, 0.139, 0.0125], [side * 0.098, 1.633, 0.098, 0.006]], 0.008), darkLeather, HEAD)
  }

  // The hood goes forward in a beak, and back in a point.
  const outside = egg(0.168, 0.185, 0.18).at(0, 1.585, -0.02)
    .add(trail([[0, 1.7, 0.02, 0.09], [0, 1.716, 0.125, 0.05], [0, 1.69, 0.22, 0.012]], 0.04), 0.06)
    .add(trail([[0, 1.67, -0.07, 0.13], [0, 1.68, -0.16, 0.098], [0, 1.645, -0.245, 0.062], [0, 1.58, -0.315, 0.032], [0, 1.51, -0.35, 0.006]], 0.05), 0.08)
    .add(egg(0.15, 0.13, 0.13).at(0, 1.44, -0.035), 0.05)
  const hole = egg(0.116, 0.152, 0.26).at(0, 1.522, 0.2)
  const hood = outside.cut(outside.grow(-0.022)).cut(hole, 0.012).between(1.355, 2, 0.01)
  body.put(hood, cloth({ border: hole.d, trim: 0.017 }), ['head', 'neck'])

  // The scarf, wound twice.
  const turns = (y: number, a: number, c: number, r: number, from: number) => {
    const points = Array.from({ length: 13 }, (_, i) => {
      const angle = from + (i / 12) * Math.PI * 2
      return [Math.sin(angle) * a, y + 0.018 * Math.cos(angle * 2 + from) - 0.028 * Math.cos(angle), Math.cos(angle) * c + 0.004, r + 0.006 * Math.sin(angle * 3)] as const
    })
    return trail(points, 0.02).bend((x, b, z) => [x, b + 0.004 * Math.sin(Math.atan2(x, z) * 11), z], 0.85, 0.02)
  }
  body.put(turns(1.352, 0.142, 0.13, 0.05, 0.4), cloth(), ['chest', 'neck'])
  body.put(turns(1.418, 0.125, 0.12, 0.041, 2.6), cloth(), ['chest', 'neck'])
}

/** The two tails of the scarf, longer than the coat. */
function tail(x: number, low: number, turn: number): Piece {
  const high = 1.36
  const fall = (y: number) => Math.max(0, (high - y) / (high - low))
  const half = (y: number) => 0.05 + 0.055 * fall(y) ** 0.7
  const depth = (a: number, y: number) => {
    const t = fall(y)
    return -0.135 - 0.2 * t ** 0.8 + 0.045 * t * Math.sin(t * 7 + turn) + 0.016 * t * Math.sin(a * 48 + turn)
  }
  // Burnt at the end.
  const hem = (a: number) => (a + 0.1) * 0.7 + 0.035 * Math.abs(noise(a * 30, turn, 0, 171))
  const border: Drawing = (a, y) => Math.min(half(y) - Math.abs(a), 1)
  const frame = move(x, 0, 0).multiply(spin(0, 0, turn * 2))
  return new Piece(0.0075).put(sheet(low, high, 0.01, depth, half, hem, -0.24), cloth({
    border, trim: 0.013, emblem: { drawing: (a, y) => FLAME(a / 0.13, (y - low - 0.26) / 0.13) * 0.13, wide: 0.0062 },
  }), ['chest', 'cape.1', 'cape.2', 'cape.3'], frame)
}

export function fire(): Piece[] {
  const body = new Piece(0.0068)
  torso(body)
  for (const side of [1, -1] as const) {
    arm(body, side)
    leg(body, side)
  }
  head(body)
  return [body, tail(0.075, 0.36, 2.4), tail(-0.07, 0.5, -2.9)]
}

/** A big curved sabre. The edge is on +x, along the forearm, and it is red hot. */
export function sabre(): Piece[] {
  const piece = new Piece(0.005)
  const [START, TIP] = [0.075, 1.06]
  const share = (y: number) => Math.max(0, Math.min(1.05, (y - START) / (TIP - START)))
  const middle = (y: number) => 0.075 * Math.sin(share(y) * Math.PI * 0.85) - 0.13 * share(y) ** 2.4
  const wide = (y: number) => {
    const t = share(y)
    return Math.min(0.036 + 0.036 * t ** 1.3, (TIP - y) * 0.42)
  }
  const cutting: Drawing = (x, y) => (middle(y) + wide(y) - x) * 0.88
  const back: Drawing = (x, y) => {
    // Three teeth like flames near the end.
    const teeth = share(y) > 0.5 && share(y) < 0.86 ? 0.02 * (((y - START) * 8.6) % 1) : 0
    return (x - middle(y) + wide(y) + teeth) * 0.88
  }
  const inside: Drawing = (x, y, z) => Math.min(cutting(x, y, z), back(x, y, z))
  const steel = new Solid((x, y, z) => {
    const thick = 0.0028 + 0.0125 * Math.min(1, Math.max(0, cutting(x, y, 0)) / 0.05)
    return Math.max((Math.abs(z) - thick) * 0.75, -inside(x, y, 0), START - y)
  }, 0.56, 0, (START + TIP) / 2, 0)
  const signs: Drawing = (x, y) => {
    const k = Math.max(0, Math.min(3, Math.round((y - 0.24) / 0.15)))
    const at = 0.24 + k * 0.15
    return FLAME((x - middle(at) + 0.01) / 0.075, (y - at) / 0.095) * 0.075
  }
  const hot: Drawing = (x, y, z) => Math.min(signs(x, y, z), y > 0.13 ? Math.max(0, cutting(x, y, z) - 0.002) : 1)
  piece.put(steel, blade({ drawing: hot, wide: 0.0058, light: FIRE }, inside), 'weapon')

  // A guard of flames that closes on the fingers.
  piece.put(trail([[0.0, 0.062, 0, 0.028], [0.06, 0.066, 0, 0.022], [0.108, 0.04, 0, 0.018], [0.118, -0.03, 0, 0.0145], [0.098, -0.1, 0, 0.0115], [0.045, -0.132, 0, 0.01]], 0.012), gold, 'weapon')
  piece.put(trail([[0, 0.062, 0, 0.026], [-0.052, 0.075, 0, 0.02], [-0.086, 0.115, 0, 0.012], [-0.088, 0.165, 0, 0.002]], 0.012), gold, 'weapon')
  piece.put(trail([[0.108, 0.045, 0, 0.014], [0.145, 0.085, 0, 0.011], [0.148, 0.135, 0, 0.002]], 0.01), gold, 'weapon')
  piece.put(egg(0.034, 0.038, 0.032).at(0, 0.075, 0), crystal(FIRE), 'weapon')
  const grip = cone(-0.12, 0.05, 0.0205, 0.0225, 0.0195, 0.0215)
    .bend((x, y, z) => {
      const twist = 1 - 0.11 * Math.sin(y * 210 + Math.atan2(x, z))
      return [x * twist, y, z * twist]
    }, 0.82, 0.01)
  piece.put(grip, darkLeather, 'weapon')
  piece.put(ring(0.022, 0.0095).at(0, -0.118, 0), gold, 'weapon')
  piece.put(egg(0.03, 0.034, 0.03).at(-0.004, -0.148, 0), gold, 'weapon')
  piece.put(trail([[-0.006, -0.16, 0, 0.018], [-0.024, -0.2, 0, 0.011], [-0.055, -0.222, 0, 0.002]], 0.01), gold, 'weapon')
  return [piece]
}
