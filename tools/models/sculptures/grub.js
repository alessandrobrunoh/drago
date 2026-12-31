/**
 * The larva of embers: fat rings of pale flesh with fire between one and the next, plates
 * of burnt shell on its back, a helmet and two jaws.
 */
import { Statue, blend, carve, clamp, dice, egg, hex, melt, mix, noise, onto, seg, smooth, uniform } from '../sculpt.js'
import { done, fang, heat, pair, patches, ramp, thread } from './tissue.js'

const FLESH = [[0, hex(0x6e2c2a)], [0.35, hex(0xb06a4c)], [0.65, hex(0xe0ab7c)], [1, hex(0xf6d9ae)]]
const SHELL = [[0, hex(0x1e0a12)], [0.4, hex(0x521722)], [0.75, hex(0x90322a)], [1, hex(0xc9653c)]]
const HORN = [hex(0x1c0d14), hex(0xa56a48)]

/** Each ring: where it is along z, how high, how thick. */
const RINGS = [
  [-0.69, 0.15, 0.115], [-0.52, 0.195, 0.175], [-0.32, 0.235, 0.225], [-0.1, 0.262, 0.255], [0.13, 0.275, 0.262], [0.35, 0.28, 0.246], [0.53, 0.29, 0.2],
]

export function grub() {
  const statue = new Statue()
  const random = dice(5)
  const rings = RINGS.map(([z, y, r], i) => {
    const deep = i ? (z - RINGS[i - 1][0]) * 0.72 : 0.14
    return blend(0.05, egg([0, y, z], [r * 1.04, r * 0.97, deep]),
      // Low on its sides it has pads, that it walks on.
      egg([r * 0.72, y - r * 0.62, z], [0.075, 0.07, 0.07]), egg([-r * 0.72, y - r * 0.62, z], [0.075, 0.07, 0.07]))
  })
  const flesh = (x, y, z) => {
    let d = 9
    for (let i = 0; i < rings.length; i++) if (Math.abs(z - RINGS[i][0]) < 0.36) d = melt(d, rings[i](x, y, z), 0.008)
    return d === 9 ? Math.max(z - 0.7, -0.8 - z) : d
  }
  const skin = (x, y, z) => {
    const d = flesh(x, y, z)
    // One more fold in the middle of each ring, along the sides.
    return d > 0.06 ? d : Math.max(d + 0.008 * Math.sin(z * 58 + 2 * noise(x * 8, y * 8, 1)) * smooth(0.12, 0.2, Math.abs(x)), -y + 0.004)
  }
  statue.sculpt('body', skin, uniform([-0.34, -0.02, -0.86], [0.34, 0.58, 0.74], 0.0165), (p, n) =>
    ramp(FLESH, 0.55 + 0.4 * (patches(p, 8) - 0.5) + 0.22 * n[1] - 0.35 * Math.abs(n[2]) - 0.25 * smooth(0.16, 0.03, p[1])))

  // The fire, higher than the bottom of the folds.
  const inside = thread([[0, 0.155, -0.72, 0.07], [0, 0.2, -0.5, 0.147], [0, 0.243, -0.26, 0.203], [0, 0.268, 0.02, 0.228], [0, 0.279, 0.26, 0.226], [0, 0.287, 0.5, 0.188]], 14)
  statue.loft('glow', inside.map(([, y, z, r]) => Array.from({ length: 14 }, (_, n) => {
    const turn = (n / 14) * Math.PI * 2
    return [Math.cos(turn) * r * 1.03, y + Math.sin(turn) * r * 0.97, z]
  })), (u, v) => heat(0.56 + 0.2 * Math.sin(v * Math.PI * 2) + 0.1 * random(-1, 1)))

  // A plate on each ring, over the next one as the tiles of a roof, with a thorn that looks back.
  RINGS.slice(0, 6).forEach(([z, y, r], i) => {
    const out = egg([0, y + 0.008, z - 0.012], [r * 1.1, r * 1.08, (i ? z - RINGS[i - 1][0] : 0.2) * 0.62])
    const low = y + r * 0.42
    const plate = (x, py, pz) => {
      const d = out(x, py, pz)
      if (d > 0.1) return d
      const notch = low + 0.035 * Math.cos((pz - z) * 30) + 0.05 * smooth(0, 0.1, pz - z)
      const ridge = 0.018 * smooth(0.05, 0, Math.abs(x)) + 0.007 * Math.abs(Math.sin(x * 34))
      return Math.max(-melt(-(d - ridge), py - notch, 0.02), -d - 0.05, z - 0.12 - pz + 0.4 * Math.abs(x))
    }
    statue.sculpt('shell', plate, uniform([-r * 1.25, low - 0.07, z - 0.2], [r * 1.25, y + r * 1.25, z + 0.17], 0.0155), (p, n) => {
      const worn = smooth(low + 0.03, low - 0.02, p[1])
      return ramp(SHELL, 0.26 + 0.4 * patches(p, 11) + 0.18 * n[1] + 0.35 * worn + 0.3 * smooth(0.05, 0, Math.abs(p[0])))
    })
    const top = y + r * 1.07
    const tall = 0.075 + 0.05 * smooth(0, 3, i)
    fang(statue, 'shell', [[0, top - 0.035, z + 0.03, 0.042], [0, top + tall * 0.55, z - 0.025, 0.026], [0, top + tall * 0.85, z - 0.1, 0.002]], (u) => ramp(SHELL, 0.3 + 0.7 * u), { sides: 5, up: [1, 0, 0] })
  })
  // The horn of the tail.
  fang(statue, 'shell', [[0, 0.17, -0.68, 0.085], [0, 0.21, -0.79, 0.055], [0, 0.29, -0.88, 0.028], [0, 0.39, -0.91, 0.003]], (u) => ramp(SHELL, 0.2 + 0.8 * u), { sides: 7 })

  pair(statue, (half) => {
    for (const [z, y, r] of RINGS.slice(3, 6)) {
      fang(half, 'claws', [[r * 0.72, y - 0.1, z, 0.045], [r * 1.18, y - 0.13, z + 0.03, 0.03], [r * 1.22, 0.05, z + 0.07, 0.017], [r * 1.12, 0.005, z + 0.1, 0.003]], (u) => mix(HORN[1], HORN[0], smooth(0, 0.6, u)), { sides: 5, up: [0, 0, 1] })
    }
  })

  // The helmet: a crest in the middle, two brows, and the neck covered by its border.
  const skull = blend(0.045, egg([0, 0.315, 0.66], [0.225, 0.205, 0.2]), egg([0, 0.25, 0.76], [0.16, 0.12, 0.1]),
    egg([0.15, 0.22, 0.72], [0.085, 0.085, 0.09]), egg([-0.15, 0.22, 0.72], [0.085, 0.085, 0.09]))
  const brows = [1, -1].map((s) => seg([s * 0.045, 0.42, 0.79], [s * 0.2, 0.46, 0.66], 0.03, 0.036))
  const crest = seg([0, 0.5, 0.52], [0, 0.45, 0.78], 0.052, 0.03)
  const eyes = [[0.115, 0.375, 0.8, 0.045], [0.185, 0.32, 0.77, 0.03]]
  const helmet = carve(0.012, blend(0.028, skull, ...brows, crest),
    ...[1, -1].flatMap((s) => eyes.map(([x, y, z, r]) => egg([s * x, y, z + 0.02], [r * 1.15, r * 0.95, r]))),
    ...[1, -1].map((s) => seg([s * 0.075, 0.55, 0.5], [s * 0.05, 0.33, 0.86], 0.012)),
    seg([-0.1, 0.17, 0.87], [0.1, 0.17, 0.87], 0.035))
  statue.sculpt('head', helmet, uniform([-0.28, 0.1, 0.44], [0.28, 0.6, 0.9], 0.0135), (p, n) =>
    ramp(SHELL, 0.36 + 0.38 * patches(p, 10) + 0.22 * n[1] + 0.3 * smooth(0.02, -0.01, crest(...p)) + 0.2 * smooth(0.02, -0.01, Math.min(brows[0](...p), brows[1](...p)))))
  pair(statue, (half) => {
    for (const [x, y, z, r] of eyes) half.dome('glow', onto(skull, [x, y, z], [0, 1, 0], -0.008), r, r * 0.7, (k) => heat(1 - 0.55 * k * k), { sides: 8, rows: 3 })
    // A jaw as long as the head, with two teeth on its inner side.
    fang(half, 'jaws', thread([[0.1, 0.22, 0.75, 0.06], [0.215, 0.2, 0.88, 0.062], [0.215, 0.185, 1.02, 0.045], [0.06, 0.185, 1.125, 0.003]], 7), (u) => mix(ramp(SHELL, 0.35), HORN[0], smooth(0.2, 0.9, u)), { sides: 7, flat: 0.8 })
    for (const [x, z, far] of [[0.19, 0.93, 0.075], [0.17, 1.03, 0.055]]) {
      fang(half, 'jaws', [[x, 0.19, z, 0.03], [x - far * 0.6, 0.188, z + 0.015, 0.018], [x - far, 0.186, z + 0.03, 0.002]], (u) => mix(HORN[0], HORN[1], u), { sides: 5 })
    }
  })
  return done(statue, 'grub', {
    edges: { shell: 'leather', head: 'leather', jaws: 'leather', claws: 'leather' },
    warmth: ([x, y, z], part) => {
      if (part !== 'body') return 0
      const near = Math.min(...RINGS.slice(1).map(([at], i) => Math.abs(z - (at + RINGS[i][0]) / 2)))
      return 0.55 * smooth(0.05, 0.012, near) * clamp(y * 4)
    },
  })
}
