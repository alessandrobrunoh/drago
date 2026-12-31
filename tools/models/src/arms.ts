import { DARK_STEEL, GOLD, IVORY, LEATHER, LIGHTS } from './heroes.ts'
import { ball, flat, gem, glow, lathe, plate, put, ring, rock, spike, Toy, trail, type Knot } from './toy.ts'

/**
 * What the four hold. The fist is at zero and the weapon stands along y. They are
 * larger than they could be: a blow has to be seen from the other side of a battle.
 */
const LINE = 0.011
const WOOD = flat(0xa2623a)
const BLADE = flat(0xe6eeff)
const BACK = flat(0x8fa0dc)

type Corner = readonly [number, number]
const flip = (points: readonly Corner[]): Corner[] => [...points, ...points.map(([x, y]): Corner => [-x, y]).reverse()]

const grip = (toy: Toy, low: number, high: number, r = 0.026): Toy =>
  toy.put(lathe([[r * 0.9, low], [r, (low + high) / 2], [r * 0.9, high]], { sides: 8 }), LEATHER)

/** A slab of steel, wider at its end, with waves on the edges. */
export function flamberge(): Toy {
  const toy = new Toy({ line: LINE })
  toy.put(plate(flip([[0.085, 0.16], [0.105, 0.34], [0.088, 0.42], [0.122, 0.62], [0.1, 0.7], [0.14, 0.92], [0.116, 1.0], [0.158, 1.2], [0, 1.52]]), 0.056, { cut: 0.024 }), BLADE)
  toy.put(plate(flip([[0.034, 0.2], [0.046, 0.9], [0.05, 1.12], [0, 1.26]]), 0.074, { cut: 0.012 }), BACK, { isBare: true })
  for (const y of [0.44, 0.7, 0.96]) toy.put(gem(0.026, 0.06, 0.05), glow(LIGHTS.stone), { at: put([0, y, 0]), isBare: true })
  for (const side of [1, -1]) {
    toy.put(trail([[0, 0.135, 0, 0.044], [side * 0.13, 0.13, 0, 0.044], [side * 0.22, 0.17, 0, 0.034], [side * 0.255, 0.27, 0, 0.004]], { steps: 2 }), GOLD)
  }
  toy.put(rock(0.085, 0.085, 0.07, 3), DARK_STEEL, { at: put([0, 0.15, 0]) })
  toy.put(gem(0.04, 0.05, 0.09), glow(LIGHTS.stone), { at: put([0, 0.15, 0]), isBare: true })
  grip(toy, -0.35, 0.11)
  return toy.put(rock(0.062, 0.06, 0.062, 5), GOLD, { at: put([0, -0.38, 0]) })
}

/** A wide moon with the edge red hot, on +x. */
export function sabre(): Toy {
  const toy = new Toy({ line: LINE })
  toy.put(plate([[-0.03, 0.08], [0.05, 0.08], [0.125, 0.36], [0.135, 0.66], [0.075, 0.92], [-0.09, 1.16], [-0.045, 0.94], [-0.095, 0.9], [-0.035, 0.74], [-0.075, 0.68], [-0.02, 0.5], [-0.028, 0.28]], 0.042, { cut: 0.016 }), BLADE)
  toy.put(plate([[0.052, 0.12], [0.075, 0.12], [0.15, 0.36], [0.162, 0.67], [0.1, 0.94], [-0.1, 1.2], [0.05, 0.9], [0.105, 0.65], [0.098, 0.37]], 0.03, { cut: 0.01 }), glow(LIGHTS.fire))
  toy.put(trail([[0, 0.07, 0, 0.036], [0.075, 0.06, 0, 0.03], [0.125, 0, 0, 0.026], [0.11, -0.09, 0, 0.022], [0.04, -0.135, 0, 0.014]], { steps: 2 }), GOLD)
  toy.put(trail([[0, 0.07, 0, 0.034], [-0.06, 0.085, 0, 0.028], [-0.105, 0.16, 0, 0.004]], { steps: 2 }), GOLD)
  toy.put(ball(0.042, 0.042, 0.05, 8), glow(LIGHTS.fire), { at: put([0, 0.075, 0]) })
  grip(toy, -0.13, 0.05, 0.024)
  return toy.put(ball(0.036, 0.036, 0.036, 8), GOLD, { at: put([0, -0.145, 0]) })
}

function pole(toy: Toy, dye: typeof IVORY, low: number, high: number): void {
  toy.put(lathe([[0.02, low], [0.026, 0], [0.028, high]], { sides: 8 }), dye)
  toy.put(lathe([[0.001, low - 0.1], [0.035, low - 0.02], [0.03, low + 0.03]], { sides: 8 }), GOLD)
  grip(toy, -0.1, 0.1, 0.034)
  for (const y of [-0.11, 0.11]) toy.put(ring(0.032, 0.013, 10, 5), GOLD, { at: put([0, y, 0], [90, 0, 0]) })
}

/** A small sun on a stick of ivory. */
export function rod(): Toy {
  const toy = new Toy({ line: LINE })
  pole(toy, IVORY, -0.82, 0.58)
  toy.put(lathe([[0.03, 0.5], [0.075, 0.56], [0.04, 0.6]], { sides: 10 }), GOLD)
  toy.put(ring(0.165, 0.03, 18, 6), GOLD, { at: put([0, 0.78, 0]) })
  toy.put(ball(0.098, 0.098, 0.075, 10), glow(LIGHTS.holy), { at: put([0, 0.78, 0]) })
  for (let i = 0; i < 8; i++) {
    if (i === 4) continue
    toy.put(spike(0.045, i === 0 ? 0.22 : i % 2 ? 0.1 : 0.14, 4), GOLD, { at: [put([0, 0.78, 0], [0, 0, i * 45]), put([0, 0.18, 0], [0, 0, 0], [1, 1, 0.6])] })
  }
  for (const side of [1, -1]) {
    toy.put(plate([[0, 0], [side * 0.14, 0.03], [side * 0.27, 0.13], [side * 0.15, 0.12], [side * 0.03, 0.08]], 0.03), IVORY, { at: put([side * 0.03, 0.5, 0]) })
  }
  return toy
}

/** A branch that closes around a crystal. */
export function crook(): Toy {
  const toy = new Toy({ line: LINE })
  pole(toy, WOOD, -0.82, 0.46)
  const curl = Array.from({ length: 9 }, (_, i): Knot => {
    const t = i / 8
    const angle = Math.PI * (1.36 - 1.85 * t)
    const far = 0.25 - 0.07 * t
    return [0.03 + Math.cos(angle) * far * 0.95, 0.74 + Math.sin(angle) * far, 0, 0.046 - 0.034 * t]
  })
  toy.put(trail([[0, 0.42, 0, 0.032], [-0.04, 0.5, 0, 0.042], ...curl], { steps: 2 }), WOOD)
  for (const [i, dx, dy] of [[2, -0.1, 0.05], [5, 0.06, 0.12]] as const) {
    const [x, y] = curl[i]!
    toy.put(trail([[x, y, 0, 0.032], [x + dx * 0.6, y + dy * 0.6, 0.01, 0.024], [x + dx, y + dy * 1.2, 0, 0.003]]), WOOD)
  }
  toy.put(gem(0.095, 0.15, 0.08), glow(LIGHTS.arcane), { at: put([0.03, 0.74, 0]) })
  toy.put(gem(0.03, 0.06), glow(0xe9c9ff), { at: put([-0.1, 0.99, 0.02]) })
  toy.put(gem(0.026, 0.05), glow(0xe9c9ff), { at: put([0.27, 0.92, -0.02]) })
  return toy.put(ring(0.042, 0.018, 12, 5), GOLD, { at: put([0, 0.42, 0], [90, 0, 0]) })
}

const mirrored = (points: readonly Knot[], side: number): Knot[] => points.map(([x, y, z, r]): Knot => [x, y * side, z, r])

/** As tall as who holds it. The arrow leaves towards +x. */
export function longbow(): Toy {
  const toy = new Toy({ line: LINE })
  for (const side of [1, -1]) {
    toy.put(trail(mirrored([[0, 0.05, 0, 0.034], [0.05, 0.22, 0, 0.044], [0.03, 0.46, 0, 0.036], [-0.08, 0.68, 0, 0.028], [-0.16, 0.8, 0, 0.022]], side), { steps: 2, wide: 1.2 }), WOOD)
    toy.put(trail(mirrored([[-0.13, 0.75, 0, 0.034], [-0.16, 0.85, 0, 0.032], [-0.1, 0.95, 0, 0.004]], side), { steps: 2 }), GOLD)
    for (const [x, y] of [[0.04, 0.16], [0.035, 0.42]] as const) toy.put(ring(0.05, 0.016, 10, 5), GOLD, { at: put([x, y * side, 0], [90, 0, 0]) })
    toy.put(plate([[0.05, 0.2 * side], [0.13, 0.3 * side], [0.06, 0.36 * side]], 0.03), glow(LIGHTS.fire))
  }
  grip(toy, -0.09, 0.09, 0.036)
  return toy.put(trail([[-0.155, -0.8, 0, 0.007], [-0.155, 0.8, 0, 0.007]], { sides: 4 }), glow(0xffe0a0), { isBare: true })
}

/** Two horns that turn back, joined by a burning stone. */
export function recurve(): Toy {
  const toy = new Toy({ line: LINE })
  const horn = flat(0xc23b4a)
  for (const side of [1, -1]) {
    toy.put(trail(mirrored([[0, 0.05, 0, 0.036], [0.07, 0.16, 0, 0.052], [0.05, 0.31, 0, 0.045], [-0.06, 0.43, 0, 0.035], [-0.13, 0.53, 0, 0.028]], side), { steps: 2, wide: 1.2 }), horn)
    toy.put(trail(mirrored([[-0.115, 0.49, 0, 0.034], [-0.13, 0.58, 0, 0.03], [-0.04, 0.66, 0, 0.004]], side), { steps: 2 }), GOLD)
    toy.put(plate([[0.08, 0.15 * side], [0.18, 0.27 * side], [0.07, 0.29 * side]], 0.035), GOLD)
  }
  grip(toy, -0.08, 0.08, 0.036)
  toy.put(gem(0.05, 0.08, 0.05), glow(LIGHTS.fire), { at: put([0.05, 0, 0]) })
  return toy.put(trail([[-0.128, -0.54, 0, 0.007], [-0.128, 0.54, 0, 0.007]], { sides: 4 }), glow(0xffe0a0), { isBare: true })
}
