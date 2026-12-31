import { around, DARK, FRONT, laid, lying, run, spot, standing } from './toy-dungeon.ts'
import { ball, flat, glow, lathe, plate, put, ring, rock, sheet, Toy, trail, type Dye, type Knot } from './toy.ts'

/** The belly of the dead dragon: wine red flesh, white bones, and embers that do not go out. */
const FLESH = flat(0x9c2747)
const MEAT = flat(0x661a3c)
const PINK = flat(0xd9566a)
const BONE = flat(0xf6e8cc)
const OLD_BONE = flat(0xd3b195)
const SILK = flat(0xe3a99c)
const EMBER = glow(0xff7a1f)
const HOT = glow(0xffc84a)

/** Flesh around the foot of what comes out of it. */
function gum(toy: Toy, r: number, tall: number, dye: Dye = FLESH, lumps = 5): Toy {
  toy.put(lathe([[r * 0.92, 0], [r * 0.95, tall * 0.4], [r * 0.5, tall]], { sides: 10 }), dye)
  for (const { at, turn } of around(lumps, r * 0.72, tall * 0.1, 20)) toy.put(ball(r * 0.36, tall * 0.62, r * 0.3, 6), MEAT, { at: put(at, [0, turn, 0]), isBare: true })
  return toy
}

/** A vertebra: along a wall they make the back of the dragon. */
function post(): Toy {
  const toy = standing(2.1)
  toy.put(lathe([[0.31, 0], [0.27, 0.3], [0.25, 1.45], [0.29, 1.78]], { sides: 8 }), FLESH)
  for (const { turn } of around(4, 1, 0, 45)) {
    toy.put(trail([[0, 1.02, 0.29, 0.008], [0, 1.4, 0.32, 0.055], [0, 1.8, 0.24, 0.085]], { sides: 6 }), OLD_BONE, { at: put([0, 0, 0], [0, turn, 0]) })
  }
  toy.put(lathe([[0.2, 1.74], [0.32, 1.82], [0.32, 1.92], [0.17, 1.98]], { sides: 8 }), BONE)
  return toy.put(lathe([[0.15, 1.95], [0.13, 2.03], [0.02, 2.15]], { sides: 6 }), OLD_BONE)
}
/** Muscles between two vertebrae. */
function arm(): Toy {
  const toy = standing(1.9)
  toy.put(run([1, -1].flatMap((s): [number, number][] => [[0, s * 0.27], [0.4, s * 0.23], [1.3, s * 0.2], [1.72, s * 0.17]])), FLESH)
  for (const s of [1, -1]) {
    const cord = (y: number, out: number, r: number): Knot[] => [[0.1, y + 0.06, s * out, r], [0.3, y + 0.03, s * out, r], [0.5, y, s * out, r * 1.1], [0.55, y, s * out, r * 0.5]]
    toy.put(trail(cord(1.18, 0.2, 0.06), { sides: 6 }), PINK)
    toy.put(trail(cord(0.42, 0.225, 0.07), { sides: 6 }), MEAT)
  }
  return toy.put(trail([[0.05, 1.8, 0, 0.13], [0.3, 1.77, 0, 0.13], [0.5, 1.74, 0, 0.14], [0.56, 1.74, 0, 0.09]], { sides: 8, wide: 1.45 }), PINK)
}

/** A rib as wide as its tile, that bends over who hides behind it, and one that broke. */
function rib(): Toy {
  const toy = gum(standing(1.8, 0.8), 0.4, 0.26)
  toy.put(trail([[-0.1, 0.05, 0, 0.17], [-0.24, 0.7, 0, 0.165], [-0.22, 1.35, 0, 0.135], [0, 1.9, 0, 0.09], [0.36, 2.24, 0, 0.015]], { steps: 2 }), BONE)
  toy.put(trail([[0.14, 0.08, 0.16, 0.11], [0.13, 0.4, 0.2, 0.1], [0.19, 0.66, 0.22, 0.085]], { sides: 7 }), BONE)
  toy.put(ball(0.062, 0.03, 0.062, 7), OLD_BONE, { at: put([0.194, 0.67, 0.222], [10, 0, -10]), isBare: true })
  // Flesh that still climbs on it.
  toy.put(trail([[-0.08, 0.1, 0.17, 0.09], [-0.16, 0.4, 0.15, 0.06], [-0.22, 0.72, 0.13, 0.008]], { sides: 6 }), PINK)
  return toy.put(trail([[0.06, 0.1, -0.1, 0.09], [-0.03, 0.36, -0.1, 0.06], [-0.1, 0.58, -0.08, 0.008]], { sides: 6 }), PINK)
}

/** Teeth that came through the ground. */
function fangs(): Toy {
  const toy = gum(standing(1.3, 0.8), 0.42, 0.24)
  const tooth = (x: number, z: number, lean: number, tall: number, r: number) => {
    toy.put(ball(r * 1.45, 0.1, r * 1.45, 8), PINK, { at: put([x, 0.17, z]) })
    toy.put(trail([[x, 0.1, z, r], [x * 1.25, tall * 0.5, z * 1.25, r * 0.86], [x * (1.3 + lean), tall, z * (1.3 + lean), 0.006]], { sides: 7, steps: 2 }), BONE)
  }
  tooth(-0.05, -0.05, 0.2, 1.6, 0.145)
  tooth(-0.2, 0.17, 0.35, 0.95, 0.11)
  tooth(0.2, -0.17, 0.4, 1.12, 0.115)
  tooth(0.17, 0.17, 0.5, 0.66, 0.095)
  return toy
}

/** Somebody is about to come out of it. */
function cocoon(): Toy {
  const toy = gum(standing(1.7), 0.36, 0.18)
  toy.put(lathe([[0.17, 0.08], [0.33, 0.42], [0.37, 0.8], [0.27, 1.22], [0.13, 1.52], [0.07, 1.68]], { sides: 12, edge: 60 }), SILK)
  toy.put(trail([[0, 1.6, 0, 0.085], [0.05, 1.84, 0, 0.06], [0.2, 1.93, 0, 0.045], [0.29, 1.82, 0, 0.012]], { sides: 6, steps: 2 }), SILK)
  // The side that looks at who plays is thin: the light, and who is curled up in it.
  toy.put(ball(0.23, 0.33, 0.12, 12), EMBER, { at: [FRONT, put([0, 0.76, 0.275])] })
  toy.put(trail([[0.09, 0.93, 0, 0.075], [-0.02, 0.86, 0, 0.055], [-0.07, 0.72, 0, 0.06], [0, 0.61, 0, 0.04], [0.08, 0.66, 0, 0.02]], { sides: 6, steps: 2 }), MEAT, { at: [FRONT, put([0, 0, 0.385])], isBare: true })
  for (const [y, r, lean] of [[0.33, 0.315, 8], [1.2, 0.285, -9]] as const) toy.put(ring(r, 0.036, 12, 5), PINK, { at: put([0, y, 0], [90 + lean, 0, 0]), isBare: true })
  for (const { turn } of around(4, 1, 0, 0)) toy.put(trail([[0, 0.5, 0.3, 0.035], [0, 0.2, 0.38, 0.045], [0, 0.02, 0.45, 0.055]], { sides: 5 }), SILK, { at: put([0, 0, 0], [0, turn, 0]) })
  return toy
}

/** Two lungs, and the pipe that comes out of them. */
function windpipe(): Toy {
  const toy = gum(standing(1.8), 0.34, 0.2, MEAT)
  for (const s of [1, -1]) {
    toy.put(trail([[s * 0.27, 0.12, 0, 0.13], [s * 0.29, 0.38, 0, 0.215], [s * 0.24, 0.75, 0, 0.185], [s * 0.15, 1.12, 0, 0.07]], { sides: 8, steps: 2 }), s > 0 ? PINK : FLESH, { at: FRONT })
    toy.put(trail([[0, 1.3, 0, 0.075], [s * 0.1, 1.13, 0.03, 0.07], [s * 0.2, 0.92, 0.08, 0.05]], { sides: 6 }), OLD_BONE, { at: FRONT, isBare: true })
  }
  toy.put(lathe([[0.1, 1.15], [0.115, 1.5], [0.12, 1.85], [0.16, 1.96]], { sides: 10 }), FLESH)
  for (const y of [1.32, 1.52, 1.72]) toy.put(ring(0.122, 0.042, 10, 5), BONE, { at: put([0, y, 0], [90, 0, 0]), isBare: true })
  return toy.put(ball(0.125, 0.03, 0.125, 10), EMBER, { at: put([0, 1.965, 0]), isBare: true })
}

/** One of them is already open. */
function eggs(): Toy {
  const toy = standing(0.5, 0.82)
  toy.put(spot(0.43, 0.09, 2, 0.08), MEAT, { at: laid(0, 0.045, 0), isBare: true })
  const egg = (x: number, z: number, r: number, lean: number) => {
    const at = put([x, 0.06, z], [lean, 45, -lean])
    toy.put(lathe([[r * 0.55, 0], [r, r * 0.8], [r * 0.82, r * 1.6], [r * 0.4, r * 2.15], [0.001, r * 2.3]], { sides: 9, edge: 70 }), SILK, { at })
    toy.put(ball(r * 0.52, r * 0.62, r * 0.2, 8), EMBER, { at: [at, put([0, r * 1.05, r * 0.82], [-8, 0, 0])], isBare: true })
    toy.put(ball(r * 0.2, r * 0.26, r * 0.12, 6), MEAT, { at: [at, put([r * 0.06, r * 1.0, r * 1.0], [-8, 0, 0])], isBare: true })
  }
  egg(-0.06, -0.08, 0.2, 0)
  egg(-0.22, 0.2, 0.145, 6)
  egg(0.26, -0.18, 0.15, -8)
  // The empty shell, with its teeth.
  const at = put([0.17, 0.06, 0.2])
  toy.put(lathe([[0.09, 0], [0.16, 0.12], [0.165, 0.2], [0.13, 0.2], [0.12, 0.13]], { sides: 9 }), SILK, { at })
  toy.put(ball(0.125, 0.03, 0.125, 9), HOT, { at: [at, put([0, 0.15, 0])], isBare: true })
  for (const { at: rim, turn } of around(4, 0.146, 0.19, 160)) toy.put(plate([[-0.06, 0], [0.06, 0], [0.01, 0.1]], 0.03), SILK, { at: [at, put(rim, [0, turn, 0])], isBare: true })
  return toy
}

/** Leaves of skin that part in front of who walks through them. */
function membranes(): Toy {
  const toy = standing(0.75, 0.68)
  toy.put(ball(0.3, 0.1, 0.3, 9), MEAT)
  const leaf = (turn: number, wide: number, tall: number, out: number, dye: Dye) => toy.put(sheet((u, t) => {
    const half = wide * (0.25 + 0.75 * Math.sin(t * 2.1))
    // A round rim that falls outwards, and sides that close as in a shell.
    return [u * half, 0.03 + tall * Math.sin(t * 1.75) * (1 - 0.42 * u * u * t), 0.08 + out * t * t + 0.12 * u * u * t]
  }, 4, 3, 0.035), dye, { at: put([0, 0, 0], [0, turn, 0]) })
  leaf(225, 0.26, 0.8, 0.22, PINK)
  leaf(135, 0.25, 0.62, 0.24, FLESH)
  leaf(315, 0.25, 0.66, 0.24, FLESH)
  leaf(85, 0.2, 0.42, 0.3, PINK)
  leaf(5, 0.2, 0.42, 0.3, PINK)
  leaf(45, 0.22, 0.36, 0.26, FLESH)
  return toy.put(ball(0.09, 0.13, 0.09, 8), EMBER, { at: put([0, 0.2, 0]) })
}

/** Hairs that swept the throat, with a spark at the tip of a few of them. */
function hairs(): Toy {
  const toy = standing(0.7, 0.72)
  toy.put(ball(0.4, 0.1, 0.38, 10), MEAT)
  for (const [i, [turn, far, tall, r]] of ([
    [20, 0.02, 0.7, 0.07], [225, 0.18, 0.62, 0.062], [100, 0.2, 0.54, 0.062], [345, 0.2, 0.54, 0.062], [165, 0.24, 0.38, 0.055], [285, 0.24, 0.42, 0.055], [45, 0.25, 0.36, 0.055],
  ] as const).entries()) {
    const at = put([0, 0, 0], [0, turn, 0])
    toy.put(trail([[0, 0.03, far, r], [0, tall * 0.6, far + 0.02, r * 0.8], [0, tall * 0.95, far + 0.09, r * 0.6], [0, tall * 0.92, far + 0.17, r * 0.5]], { sides: 5, steps: 2 }), i % 2 ? PINK : FLESH, { at })
    if (i % 2 === 0) toy.put(ball(0.068, 0.068, 0.068, 7), i ? EMBER : HOT, { at: [at, put([0, tall * 0.92, far + 0.17])], isBare: true })
  }
  return toy
}

/** What is left of who was here before. People walk over it. */
function bones(): Toy {
  const toy = lying()
  const long = (x: number, z: number, turn: number, half: number, r: number, y = r) => {
    const at = put([x, y, z], [0, turn, 0])
    toy.put(trail([[-half, 0, 0, r], [0, 0, 0, r * 0.72], [half, 0, 0, r]], { sides: 6 }), OLD_BONE, { at })
    for (const s of [1, -1]) for (const c of [1, -1]) toy.put(ball(r * 1.35, r * 1.1, r * 1.25, 6), OLD_BONE, { at: [at, put([s * half, 0, c * r * 0.95])] })
  }
  long(-0.14, 0.18, 30, 0.24, 0.036)
  long(-0.12, -0.12, -48, 0.22, 0.034)
  // It looks up at who plays.
  const at = put([0.16, 0.085, -0.02], [-32, 38, 6])
  toy.put(ball(0.15, 0.115, 0.15, 10), BONE, { at })
  toy.put(trail([[-0.075, -0.05, 0.11, 0.04], [0, -0.055, 0.15, 0.042], [0.075, -0.05, 0.11, 0.04]], { sides: 6 }), BONE, { at })
  for (const s of [1, -1]) toy.put(ball(0.043, 0.047, 0.03, 7), DARK, { at: [at, put([s * 0.062, 0.015, 0.132], [0, s * 24, 0])], isBare: true })
  return toy.put(ball(0.016, 0.024, 0.02, 5), DARK, { at: [at, put([0, -0.03, 0.155])], isBare: true })
}

/** Embers in a hollow of the flesh. */
function emberPool(): Toy {
  const toy = lying()
  toy.put(spot(0.4, 0.05, 2, 0.12), MEAT, { at: laid(0, 0.015, 0) })
  toy.put(spot(0.32, 0.03, 2, 0.13), glow(0xa8361c), { at: laid(0, 0.032, 0), isBare: true })
  toy.put(spot(0.2, 0.03, 2, 0.16), glow(0xdc6c22), { at: laid(0.02, 0.038, 0.01), isBare: true })
  for (const [x, z, r] of [[0.14, 0.1, 0.085], [-0.15, -0.06, 0.075], [0.04, -0.17, 0.055]] as const) toy.put(rock(r, 0.032, r * 0.8, 4, 0.2, 0), MEAT, { at: put([x, 0.045, z], [0, x * 300, 0]), isBare: true })
  return toy
}

export const DRAGON = {
  'dragon-post': post, 'dragon-arm': arm,
  'dragon-1': rib, 'dragon-2': fangs, 'dragon-3': cocoon, 'dragon-4': windpipe, 'dragon-5': eggs,
  'dragon-6': membranes, 'dragon-7': hairs, 'dragon-8': bones, 'dragon-9': emberPool,
} satisfies Record<string, () => Toy>
