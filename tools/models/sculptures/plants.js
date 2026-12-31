/**
 * What grows on the ground, in the colours of `docs/designs/reference.png`: dry olive tufts,
 * red shrubs. Hundreds are on the screen, so all but the mushrooms is folded, not sculpted.
 */
import { Statue, dice, egg, mix, onto, outside, place, smooth, turned as tilted, unit } from '../sculpt.js'
import { frame } from '../stone.js'
import { LEAF, Leaves, V, chain, coat, cover, model, ramp, rosette, stem, stops, thicket } from './growth.js'

const OLIVE = stops([0, 0x2c1c26], [0.25, 0x4e4a28], [0.5, 0x7f7a30], [0.75, 0xb0a044], [1, 0xe6c46c])
const DRY = stops([0, 0x34202a], [0.25, 0x6a4a2c], [0.5, 0xa07a36], [0.75, 0xcf9f4c], [1, 0xf2cd80])
const MOSS = stops([0, 0x1c1c26], [0.25, 0x33422c], [0.5, 0x566a30], [0.75, 0x86923c], [1, 0xc8bc5c])
const WINE = stops([0, 0x330a1e], [0.25, 0x640f2a], [0.5, 0xa01c30], [0.75, 0xcf3836], [1, 0xf4714e])
const TWIG = stops([0, 0x241620], [0.5, 0x553634], [1, 0x8a5c4c])

const turned = (angle) => V(Math.sin(angle), 0, Math.cos(angle))

/** Blades that open from a point, the inner ones upright. */
export function tuft(leaves, random, { at = V(0, 0, 0), size, blades, colors = OLIVE, wide = 1.15 }) {
  const spin = random(0, 6)
  for (let i = 0; i < blades; i++) {
    const inner = i / blades
    const way = turned(spin + i * 2.39996 + random(-0.3, 0.3))
    const rise = 0.75 + 0.7 * inner + random(-0.1, 0.1)
    leaves.add({
      at: at.clone().addScaledVector(way, 0.03 * (1 - inner)), way, rise, fall: 0.15 - rise * 0.7 * inner + random(-0.1, 0.25), leaf: LEAF.blade,
      long: size * random(0.8, 1.15) * (0.85 + 0.25 * inner), wide: wide * random(0.85, 1.15), twist: random(-0.3, 0.3),
      tone: 0.52 + 0.12 * inner + random(-0.12, 0.12), root: 0.42, tip: 0.26, vein: 0, colors,
    })
  }
}

/** Broad leaves lying around the foot of a plant. */
function mat(leaves, random, { many, size, colors, tone = 0.4, leaf = LEAF.oval, wide = 0.9, rise = 0.6, fall = 0.4 }) {
  const spin = random(0, 6)
  for (let i = 0; i < many; i++) {
    const way = turned(spin + ((i + random(-0.2, 0.2)) / many) * Math.PI * 2)
    leaves.add({ at: way.clone().multiplyScalar(-0.012), way, rise: rise + random(-0.15, 0.15), fall: fall + random(-0.1, 0.2), long: size * random(0.85, 1.12), wide, leaf, tone: tone + random(-0.1, 0.1), colors })
  }
}

export function grass(form) {
  const random = dice(form * 71)
  const leaves = new Leaves()
  const colors = form === 1 ? OLIVE : DRY
  tuft(leaves, random, { size: 0.36, blades: 13, colors })
  tuft(leaves, random, { at: V(0.17, 0, 0.1), size: 0.24, blades: 6, colors })
  tuft(leaves, random, { at: V(-0.14, 0, 0.16), size: 0.2, blades: 5, colors: form === 1 ? DRY : OLIVE })
  return model(`grass-${form}`, { leaves })
}

export function fern() {
  const random = dice(13)
  const leaves = new Leaves()
  mat(leaves, random, { many: 8, size: 0.66, colors: MOSS, leaf: LEAF.frond, wide: 0.84, rise: 0.95, fall: 0.62, tone: 0.5 })
  mat(leaves, random, { many: 5, size: 0.44, colors: OLIVE, leaf: LEAF.frond, wide: 0.84, rise: 1.25, fall: 0.3, tone: 0.56 })
  return model('fern', { leaves })
}

/** A shrub: a few twisted stems, and a rosette of leaves at the end of each. */
export function bush(form) {
  const random = dice(form * 29 + 2)
  const statue = new Statue()
  const leaves = new Leaves()
  const look = form === 1
    ? { colors: WINE, leaf: LEAF.maple, wide: 1, ring: 7, heart: 3 }
    : { colors: MOSS, gold: OLIVE, leaf: LEAF.oval, wide: 0.95, ring: 8, heart: 4 }
  const heads = [[0, 0.42, -0.02, 0.3], [0.24, 0.27, 0.12, 0.27], [-0.2, 0.3, 0.16, 0.27], [-0.18, 0.24, -0.2, 0.26], [0.16, 0.3, -0.21, 0.26], [0.04, 0.16, 0.3, 0.22]]
    .map(([x, y, z, r]) => ({ at: V(x, y, z).add(V(random(-0.03, 0.03), 0, random(-0.03, 0.03))), r }))
  for (const { at, r } of heads) {
    const dome = V(at.x * 1.6, 0.5, at.z * 1.6).normalize()
    stem(statue, 'wood', [V(at.x * 0.1, -0.03, at.z * 0.1), V(at.x * 0.7, at.y * 0.4, at.z * 0.5), at], (t) => 0.032 - 0.016 * t, TWIG, { rows: 3, sides: 4 })
    rosette(leaves, random, { ...look, at, dome, size: r * 1.17, tone: 0.56 - 0.35 * cover(heads, at) + 0.3 * (at.y - 0.3), rise: 0.5, fall: 0.6 })
    if (form === 1) continue
    // A cluster of berries on some heads.
    if (at.y > 0.25) for (let i = 0; i < 3; i++) {
      const out = turned(random(0, 6)).multiplyScalar(0.07)
      berry(statue, at.clone().add(out).addScaledVector(dome, 0.085), 0.034)
    }
  }
  return model(`bush-${form}`, { ...statue.bags, leaves })
}
const BERRY = stops([0, 0x4a0a1e], [0.5, 0xc42a34], [1, 0xff9a70])
function berry(statue, at, r) {
  statue.dome('skin', place([at.x, at.y, at.z], [0, 1, 0], [0, 0, 1]), r, r, (t) => ramp(BERRY, 0.85 - 0.75 * t), { sides: 5, rows: 2, bend: 2 })
}

const PETALS = {
  red: stops([0, 0x5a0e24], [0.4, 0xb8283a], [0.75, 0xec5a44], [1, 0xffa070]),
  cream: stops([0, 0x7a5a52], [0.4, 0xc8ac90], [0.75, 0xf0dcb8], [1, 0xfff6de]),
  violet: stops([0, 0x2a1450], [0.4, 0x5c3aa0], [0.75, 0x8f70dc], [1, 0xc8b4ff]),
}
const HEART = stops([0, 0x7a3a14], [1, 0xffc24a])

/** Where, how tall, how wide, and its colour. */
const BLOOMS = [
  [[0.02, 0.0, 0.34, 0.135, 'red'], [0.21, 0.13, 0.25, 0.115, 'cream'], [-0.19, 0.13, 0.23, 0.12, 'red']],
  [[-0.04, -0.05, 0.33, 0.13, 'violet'], [0.2, -0.05, 0.25, 0.11, 'violet'], [0.02, 0.21, 0.21, 0.115, 'violet'], [-0.2, 0.12, 0.17, 0.09, 'cream']],
]
export function flowers(form) {
  const random = dice(form * 43)
  const statue = new Statue()
  const leaves = new Leaves()
  mat(leaves, random, { many: 6, size: 0.27, colors: MOSS, tone: 0.42 })
  for (const [x, z, tall, r, color] of BLOOMS[form - 1]) {
    const top = V(x, tall, z)
    stem(statue, 'cloth', [V(x * 0.3, 0, z * 0.3), V(x * 0.6, tall * 0.6, z * 0.6), top], () => 0.012, MOSS, { rows: 2, sides: 3 })
    // They look at the sky and a little to the front, where who plays sees them.
    const dome = V(x * 1.2 + 0.15, 1, z * 1.2 + 0.15).normalize()
    rosette(leaves, random, { at: top, dome, size: r, ring: 6, heart: 0, colors: PETALS[color], leaf: LEAF.petal, wide: 1.25, rise: 0.55, fall: 0.35, tone: 0.72 })
    statue.dome('cloth', place(top.toArray(), dome.toArray(), [0, 0, 1]), r * 0.27, r * 0.3, (t) => ramp(HEART, 1 - t), { sides: 5, rows: 1 })
  }
  return model(`flowers-${form}`, { ...statue.bags, leaves })
}

const CAP = stops([0, 0x3a0a1c], [0.3, 0x7a1626], [0.55, 0xb8302e], [0.8, 0xe4603c], [1, 0xffa468])
const FLESH = stops([0, 0x4a2c30], [0.4, 0x9a7a68], [0.75, 0xdcc09a], [1, 0xfff0cc])

export function mushrooms() {
  const random = dice(77)
  const statue = new Statue()
  for (const [x, z, tall, r, lean] of [[-0.05, -0.05, 0.24, 0.17, 0.12], [0.15, 0.08, 0.15, 0.115, -0.25], [-0.13, 0.15, 0.1, 0.085, 0.3]]) {
    const axes = place([x, 0, z], [0, 0, 1], unit([-lean, 1, 0.1]))
    const foot = thicket([chain([V(0, -0.03, 0), V(0.01, tall * 0.5, 0), V(0, tall, 0)], (t) => r * (0.42 - 0.24 * t + 0.1 * t * t), 6)])
    const step = r * 0.1
    statue.sculpt('cloth', foot, frame([0, tall * 0.5, 0], [r * 0.6, tall * 0.62, r * 0.6], step, -0.03), coat(foot, FLESH, { base: 0.55, wide: 0.015, foot: 0.3 }), axes)
    // A bell cut under, with a thick rim that curls in.
    const bell = egg([0, tall - r * 0.1, 0], [r, r * 0.92, r])
    const under = egg([0, tall - r * 0.62, 0], [r * 0.95, r * 0.66, r * 0.95])
    const cap = (a, b, c) => Math.max(bell(a, b, c), -under(a, b, c))
    const paint = coat(cap, CAP, { base: 0.5, up: 0.3, worn: 0, wide: r * 0.12, foot: 0, dim: 0.3 })
    const pale = coat(cap, FLESH, { base: 0.7, wide: r * 0.12, foot: 0, dim: 0.2 })
    statue.sculpt('cloth', cap, frame([0, tall + r * 0.3, 0], [r * 1.12, r * 0.9, r * 1.12], step, 0), (p, n) => (
      mix(paint(p, n), pale(p, n), smooth(0.1, -0.3, n[1]))
    ), axes)
    // Warts, one on the top and the others around it. The small one has none.
    for (let i = 0; i < (r > 0.1 ? 6 : 0); i++) {
      const [turn, down] = i ? [i * 1.257 + random(-0.2, 0.2), random(0.68, 0.95)] : [0, 0.1]
      const out = unit([Math.sin(down) * Math.cos(turn), Math.cos(down), Math.sin(down) * Math.sin(turn)])
      const size = r * random(0.13, 0.22)
      const spot = onto(bell, [out[0] * r, tall - r * 0.1 + out[1] * r, out[2] * r], [0, 0, 1], -0.002)
      const spread = place(outside(axes, spot.o), tilted(axes, spot.z), [0, 0, 1])
      statue.dome('strips', spread, size, size * 0.42, (t) => ramp(FLESH, 0.95 - 0.35 * t), { sides: 5, rows: 1 })
    }
  }
  const leaves = new Leaves()
  tuft(leaves, random, { at: V(0.03, 0, 0.17), size: 0.17, blades: 5 })
  return model('mushrooms', { ...statue.bags, leaves })
}
