import { carvedIron, crystal, darkLeather, ember, FIRE, FLAME, gold, iron, wood, type Drawing } from './materials.ts'
import { gem, move, spin } from './parts.ts'
import { Piece } from './sculpture.ts'
import { cone, egg, limb, ring, trail } from './solid.ts'

/** The bows. The fist is at zero, the bow stands along y, and the arrow leaves towards +x. */

type Point = readonly [x: number, y: number, z: number, r: number]

function grip(piece: Piece): void {
  piece.put(cone(-0.075, 0.075, 0.0215, 0.0215).bend((x, y, z) => {
    const twist = 1 - 0.1 * Math.sin(y * 200 + Math.atan2(x, z))
    return [x * twist, y, z * twist]
  }, 0.82, 0.01), darkLeather, 'weapon')
  for (const y of [-0.08, 0.08]) piece.put(ring(0.023, 0.0105).at(0, y, 0), gold, 'weapon')
}

/** Points along one arm of the bow, mirrored below. */
const arm = (points: readonly Point[], side: number) => points.map(([x, y, z, r]) => [x, y * side, z, r] as const)

/** The long bow: as tall as who holds it, wood and iron, with a flame at each end. */
export function longbow(): Piece[] {
  const piece = new Piece(0.0052)
  grip(piece)
  const points: Point[] = [
    [0, 0.07, 0, 0.024], [0.032, 0.17, 0, 0.03], [0.036, 0.3, 0, 0.027], [0.01, 0.45, 0, 0.0235], [-0.05, 0.6, 0, 0.0195], [-0.135, 0.735, 0, 0.0155], [-0.15, 0.8, 0, 0.011],
  ]
  for (const side of [1, -1]) {
    piece.put(trail(arm(points, side), 0.03), wood, 'weapon')
    // Iron on the back of the wood, with a flame.
    const plate = move(0.052, 0.235 * side, 0).multiply(spin(0, 90, 0))
    const sign: Drawing = (x, y, z) => (z > 0 ? FLAME(x / 0.052, (y * side) / 0.085) * 0.052 : 1)
    piece.put(egg(0.029, 0.095, 0.017), carvedIron({ drawing: sign, wide: 0.0046, light: FIRE }), 'weapon', plate)
    for (const [x, y, r] of [[0.034, 0.135, 0.031], [0.03, 0.345, 0.0285], [-0.052, 0.605, 0.0215]] as const) {
      piece.put(ring(r, 0.0085).turn(0, 0, side * (y > 0.5 ? 26 : 4)).at(x, y * side, 0), gold, 'weapon')
    }
    piece.put(trail(arm([[-0.12, 0.72, 0, 0.019], [-0.14, 0.79, 0, 0.018], [-0.115, 0.86, 0, 0.012], [-0.06, 0.9, 0, 0.002]], side), 0.014), gold, 'weapon')
    piece.put(trail(arm([[-0.14, 0.77, 0, 0.012], [-0.185, 0.815, 0, 0.008], [-0.19, 0.86, 0, 0.002]], side), 0.01), gold, 'weapon')
    // Teeth of iron, as if the wood was burning.
    for (let i = 0; i < 3; i++) {
      const y = 0.42 + i * 0.075
      piece.put(trail(arm([[0.02 - i * 0.03, y, 0, 0.014], [0.05 - i * 0.032, y + 0.035, 0, 0.01], [0.052 - i * 0.034, y + 0.08, 0, 0.002]], side), 0.01), iron, 'weapon')
    }
  }
  piece.put(limb([-0.148, -0.785, 0], [-0.148, 0.785, 0], 0.0042, 0.0042), ember(FIRE), 'weapon')
  return [piece]
}

/** The short bow: two horns that turn back, joined by a burning stone. */
export function recurve(): Piece[] {
  const piece = new Piece(0.0048)
  grip(piece)
  const points: Point[] = [
    [0.004, 0.07, 0, 0.026], [0.05, 0.13, 0, 0.034], [0.06, 0.22, 0, 0.033], [0.022, 0.32, 0, 0.028], [-0.05, 0.4, 0, 0.0235], [-0.115, 0.465, 0, 0.0185], [-0.125, 0.53, 0, 0.0135], [-0.075, 0.585, 0, 0.0075], [-0.03, 0.59, 0, 0.002],
  ]
  for (const side of [1, -1]) {
    piece.put(trail(arm(points, side), 0.03), iron, 'weapon')
    for (const [x, y, r, turn] of [[0.045, 0.12, 0.035, -20], [0.03, 0.305, 0.0315, 22], [-0.11, 0.455, 0.0225, 42]] as const) {
      piece.put(ring(r, 0.0095).turn(0, 0, side * turn).at(x, y * side, 0), gold, 'weapon')
    }
    piece.put(gem(0.021, 0.056, 0.03).at(0.082, 0.205 * side, 0), crystal(FIRE), 'weapon')
    // Two flames of gold outwards.
    piece.put(trail(arm([[0.06, 0.26, 0, 0.017], [0.1, 0.31, 0, 0.013], [0.1, 0.37, 0, 0.002]], side), 0.012), gold, 'weapon')
    piece.put(trail(arm([[0.012, 0.35, 0, 0.015], [0.04, 0.405, 0, 0.011], [0.032, 0.46, 0, 0.002]], side), 0.012), gold, 'weapon')
  }
  piece.put(limb([-0.124, -0.5, 0], [-0.124, 0.5, 0], 0.0042, 0.0042), ember(FIRE), 'weapon')
  piece.put(gem(0.02, 0.036, 0.024).at(0.03, 0, 0), crystal(FIRE), 'weapon')
  return [piece]
}
