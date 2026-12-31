/**
 * What the heroes hold. The middle of the fist is at zero and the weapon stands along y; +x
 * looks away from the wrist: the edge of a blade, the way of an arrow. They are larger than
 * true ones: a blow has to be seen from the other side of a battle.
 */
import { hypot } from '../hero-body.js'
import { WORLD, blend, clamp, egg, hex, melt, mix, noise, place, seg, smooth, uniform, way, worked } from '../sculpt.js'
import { LIGHT, METAL, blade, brand, crystal, gem, handle, piping, rune, shine } from './forge.js'
import { person } from './person.js'

const wood = worked(hex(0x74452c), hex(0x3a2018), hex(0xb4763f), 20)
const leather = worked(hex(0x4a2a20), hex(0x241414), hex(0x7a4a30), 30)
const tanned = worked(hex(0x9a6238), hex(0x4a2818), hex(0xd09a60), 30)

const mirrored = (points, side) => points.map(([x, y, z = 0]) => [x, y * side, z])

/** A line through points, as a distance on x and y. */
function drawn(points) {
  const line = way(points.map(([x, y]) => [x, y, 0]), points.length * 3).map(({ p }) => p)
  return (x, y) => {
    let best = Infinity
    for (let i = 1; i < line.length; i++) {
      const [a, b] = [line[i - 1], line[i]]
      const [ex, ey, wx, wy] = [b[0] - a[0], b[1] - a[1], x - a[0], y - a[1]]
      const t = clamp((wx * ex + wy * ey) / (ex * ex + ey * ey))
      best = Math.min(best, hypot(wx - ex * t, wy - ey * t))
    }
    return best
  }
}

/** The runic sabre: a heavy curved blade, wide near its point, with a river of fire in the middle. */
export const sabre = () => person({
  rough: 1.5,
  sculpt(s) {
    const back = [[-0.045, 0.13], [-0.05, 0.36], [-0.036, 0.62], [-0.005, 0.86], [0.012, 0.94], [-0.03, 1.0]]
    const front = [[-0.09, 1.42], [0.035, 1.3], [0.13, 1.13], [0.172, 0.93], [0.165, 0.72], [0.128, 0.5], [0.09, 0.3], [0.075, 0.13]]
    const round = way([...front].map(([x, y]) => [x, y, 0]), 22).map(({ p }) => [p[0], p[1]])
    const river = drawn([[0.014, 0.16], [0.018, 0.38], [0.05, 0.62], [0.082, 0.84], [0.075, 1.02], [0.03, 1.18]])
    const signs = [[0.022, 0.34], [0.062, 0.66]].map((at, i) => rune('fire', 0.062, at, -0.08 - i * 0.12))
    const line = (x, y) => Math.min(river(x, y) + 0.003 + 0.004 * Math.sin(y * 40), ...signs.map((sign) => sign(x, y) + 0.008))
    blade(s, [...back, ...round], { thick: 0.044, bevel: 0.055, line, wide: 0.023, light: LIGHT.fire, paint: METAL.steel })
    // The guard: two horns of bronze, one down over the knuckles.
    const guard = blend(0.02,
      egg([0.012, 0.105, 0], [0.085, 0.04, 0.042]),
      seg([0.05, 0.095, 0], [0.125, 0.06, 0], 0.027, 0.022), seg([0.125, 0.06, 0], [0.142, -0.02, 0], 0.022, 0.018),
      seg([0.142, -0.02, 0], [0.12, -0.1, 0], 0.018, 0.013), seg([0.12, -0.1, 0], [0.03, -0.155, 0], 0.013, 0.017),
      seg([-0.04, 0.11, 0], [-0.105, 0.15, 0], 0.026, 0.018), seg([-0.105, 0.15, 0], [-0.13, 0.215, 0], 0.018, 0.006))
    s.sculpt('metal', guard, uniform([-0.15, -0.18, -0.055], [0.175, 0.23, 0.055], 0.0062), METAL.bronze)
    for (const z of [1, -1]) gem(s, place([0.012, 0.108, z * 0.038], [0, 0, z]), 0.024, LIGHT.fire)
    handle(s, -0.15, 0.08, 0.023, leather)
    s.sculpt('metal', egg([0, -0.17, 0], [0.036, 0.034, 0.036]), uniform([-0.045, -0.215, -0.045], [0.045, -0.125, 0.045], 0.006), METAL.bronze)
  },
})

/** The runic rod: old wood that opens in three claws of gold, and a stone of light held by them. */
export const rod = () => person({
  rough: 1.5,
  sculpt(s) {
    // The wood winds around itself, thicker where it was cut.
    const stick = (x, y, z) => {
      const [cx, cz] = [0.007 * Math.sin(y * 5.2), 0.007 * Math.cos(y * 4.3)]
      const angle = Math.atan2(x - cx, z - cz)
      const r = 0.033 + 0.007 * smooth(0.2, 0.75, y) + 0.0045 * Math.sin(angle * 2 + y * 26) + 0.007 * Math.exp(-(((y + 0.68) / 0.04) ** 2))
      return Math.max(hypot(x - cx, z - cz) - r, Math.abs(y + 0.13) - 0.89) * 0.85
    }
    s.sculpt('wood', stick, uniform([-0.06, -1.04, -0.06], [0.06, 0.78, 0.06], 0.0066), (p) => mix(wood(p), hex(0x2a1815), 0.4 * noise(p[0] * 90, p[1] * 9, p[2] * 90)))
    s.sculpt('metal', blend(0.012, seg([0, -0.97, 0], [0, -1.09, 0], 0.044, 0.012), egg([0, -0.94, 0], [0.052, 0.022, 0.052])), uniform([-0.06, -1.12, -0.06], [0.06, -0.91, 0.06], 0.0066), METAL.bronze)
    // Bound in leather where it is held, and again above and below, between rings of bronze.
    handle(s, -0.13, 0.13, 0.036, leather)
    for (const [low, high] of [[0.38, 0.54], [-0.52, -0.38]]) handle(s, low, high, 0.041, tanned, { turns: 46 })
    for (const y of [-0.54, -0.365, -0.145, 0.145, 0.365, 0.555]) {
      const ring = way(Array.from({ length: 9 }, (_, i) => [Math.sin((i / 8) * Math.PI * 2) * 0.043, y, Math.cos((i / 8) * Math.PI * 2) * 0.043]), 10).map(({ p }) => p)
      piping(s, 'metal', ring, 0.0155, METAL.bronze, { sides: 5, rows: 10, up: [0, 1, 0] })
    }

    // The head: a cup, a sun behind the stone, and claws that close on it.
    const top = 0.98
    const cup = blend(0.02, seg([0, 0.68, 0], [0, 0.77, 0], 0.036, 0.058), egg([0, 0.79, 0], [0.075, 0.026, 0.06]), egg([0, 0.7, 0], [0.052, 0.016, 0.052]))
    s.sculpt('metal', cup, uniform([-0.09, 0.63, -0.08], [0.09, 0.83, 0.08], 0.006), METAL.gold)
    const sun = (x, y, z) => {
      y -= top
      const angle = Math.atan2(x, y)
      const r = hypot(x, y)
      // It opens at its foot, where the claws are; the rays are long above and short at the sides.
      const ray = Math.max(0, Math.cos(angle * 4)) ** 3 * (0.045 + 0.075 * Math.exp(-((angle / 0.5) ** 2)))
      const plan = Math.max(r - 0.196 - ray, 0.146 - r)
      const thick = 0.021 - 0.013 * smooth(0.18, 0.31, r)
      return -melt(-plan * 0.75, -(Math.abs(z) - thick), 0.01)
    }
    s.sculpt('metal', sun, uniform([-0.26, top - 0.26, -0.034], [0.26, top + 0.335, 0.034], 0.0062), METAL.gold)
    for (const side of [-1, 1]) {
      piping(s, 'metal', [[side * 0.03, 0.75, 0.035], [side * 0.085, 0.83, 0.075], [side * 0.1, 0.94, 0.082], [side * 0.05, 1.04, 0.07]], (u) => 0.021 * (1 - u * 0.75), METAL.gold)
      piping(s, 'metal', [[side * 0.03, 0.75, -0.035], [side * 0.085, 0.83, -0.075], [side * 0.1, 0.94, -0.082], [side * 0.05, 1.04, -0.07]], (u) => 0.021 * (1 - u * 0.75), METAL.gold)
    }
    crystal(s, { ...WORLD, o: [0, top - 0.005, 0] }, 0.096, 0.25, LIGHT.holy, { sides: 6 })
  },
})

/** The runic longbow, as tall as who holds it: carved limbs that bend forward, horns of bronze, a string of light. */
export const longbow = () => person({
  rough: 1.5,
  sculpt(s) {
    for (const side of [1, -1]) {
      const spine = way(mirrored([[0.0, 0.06], [0.055, 0.25], [0.05, 0.52], [-0.06, 0.82], [-0.17, 0.99], [-0.19, 1.08]], side), 13)
      const limb = (x, y, z) => {
        let [best, on] = [Infinity, 0]
        for (let i = 1; i < spine.length; i++) {
          const [a, b] = [spine[i - 1].p, spine[i].p]
          const [ex, ey, wx, wy] = [b[0] - a[0], b[1] - a[1], x - a[0], y - a[1]]
          const t = clamp((wx * ex + wy * ey) / (ex * ex + ey * ey))
          const d = hypot(wx - ex * t, wy - ey * t)
          if (d < best) [best, on] = [d, (i - 1 + t) / (spine.length - 1)]
        }
        // Flat towards the string, wide in the first half, thin at the end.
        const thick = 0.034 - 0.017 * on + 0.014 * Math.exp(-(((on - 0.22) / 0.13) ** 2))
        const wide = 0.036 + 0.016 * Math.exp(-(((on - 0.3) / 0.2) ** 2)) - 0.018 * on
        return (hypot(best / thick, z / wide) - 1) * Math.min(thick, wide) * 0.8
      }
      const [low, high] = side > 0 ? [0.03, 1.12] : [-1.12, -0.03]
      s.sculpt('wood', limb, [[-0.235, 0.0062, 0.115], [low, 0.0078, high], [-0.062, 0.0062, 0.062]], wood)
      // Bronze where the limb is born and where the string is tied.
      const clasp = (y, x, r) => egg([x, y * side, 0], [r, 0.022, r * 1.12])
      s.sculpt('metal', blend(0.008, clasp(0.13, 0.026, 0.05), clasp(0.175, 0.04, 0.045)), uniform([-0.04, side * 0.155 - 0.06, -0.065], [0.1, side * 0.155 + 0.06, 0.065], 0.006), METAL.bronze)
      s.sculpt('metal', blend(0.012, seg([-0.165, 0.97 * side, 0], [-0.192, 1.08 * side, 0], 0.028, 0.025), seg([-0.192, 1.08 * side, 0], [-0.12, 1.2 * side, 0], 0.024, 0.004)),
        uniform([-0.23, side * 1.075 - 0.15, -0.036], [-0.09, side * 1.075 + 0.15, 0.036], 0.006), METAL.bronze)
      // A fin of bronze in front, as sharp as an axe, and the rune in the wood.
      const fin = blend(0.01, seg([0.075, 0.24 * side, 0], [0.13, 0.33 * side, 0], 0.024, 0.014), seg([0.13, 0.33 * side, 0], [0.118, 0.44 * side, 0], 0.014, 0.004))
      s.sculpt('metal', fin, uniform([0.04, side * 0.34 - 0.13, -0.034], [0.15, side * 0.34 + 0.13, 0.034], 0.006), METAL.bronze)
      for (const z of [1, -1]) brand(s, limb, place([0.056, 0.43 * side, z * 0.04], [0, 0, z], [0.02, 1, 0]), 'fire', 0.072, LIGHT.fire, { wide: 0.02 })
    }
    handle(s, -0.115, 0.115, 0.032, leather)
    gem(s, place([0.036, 0.155, 0], [1, 0, 0]), 0.026, LIGHT.fire)
    piping(s, 'glow', [[-0.186, -1.06, 0], [-0.186, 0, 0], [-0.186, 1.06, 0]], 0.0075, () => shine(LIGHT.stone, 0.8), { sides: 4, rows: 2 })
  },
})
