/**
 * The leech: a wet sock of muscle that stands up from its tail, with rings all along it and
 * a mouth instead of a face.
 */
import { Statue, clamp, dice, hex, melt, mix, onto, outside, place, smooth } from '../sculpt.js'
import { done, fang, pair, patches, ramp, rope, thread } from './tissue.js'

const BACK = [[0, hex(0x071d22)], [0.35, hex(0x0f3c40)], [0.7, hex(0x1f6a66)], [1, hex(0x5aa890)]]
const BELLY = [[0, hex(0x3f3238)], [0.5, hex(0x86705c)], [1, hex(0xc2a47c)]]
const GUMS = [[0, hex(0x3a0a1c)], [0.45, hex(0x98243c)], [0.8, hex(0xd8545a)], [1, hex(0xf49a88)]]
const SPOT = hex(0xd9822e)
const IVORY = [hex(0x8d6a4a), hex(0xf6e8c8)]
const NIGHT = hex(0x100610)

/** From the tip of the tail to the lip. */
const SPINE = [
  [0, 0.05, -0.95, 0.025], [0, 0.09, -0.74, 0.075], [0, 0.125, -0.52, 0.12], [0, 0.18, -0.3, 0.175], [0, 0.3, -0.12, 0.225], [0, 0.52, -0.13, 0.205],
  [0, 0.76, -0.1, 0.18], [0, 0.97, 0.0, 0.185], [0, 1.12, 0.14, 0.225], [0, 1.2, 0.27, 0.265],
]
/** Rings from one end to the other. */
const RINGS = 25
/** The mouth looks forward and a little up. */
const LIP = place([0, 1.245, 0.36], [0, 0.42, 0.91])

export function leech() {
  const statue = new Statue()
  const random = dice(8)
  const line = thread(SPINE, 30)
  const spine = rope(line)
  /** 1 on the back, -1 on the belly. */
  const dorsal = (x, y, z, { i, t }) => {
    const [a, b] = [line[i], line[i + 1]]
    const s = t * 30 - i
    const [dy, dz] = [b[1] - a[1], b[2] - a[2]]
    const off = ((y - a[1] - dy * s) * dz - (z - a[2] - dz * s) * dy) / Math.hypot(dy, dz)
    return clamp(off / (a[3] + (b[3] - a[3]) * s), -1, 1)
  }
  /** In the frame of the mouth: how far from its axis, how far out, around. */
  const mouth = (x, y, z) => {
    const [dy, dz] = [y - LIP.o[1], z - LIP.o[2]]
    const [v, w] = [dy * LIP.y[1] + dz * LIP.y[2], dy * LIP.z[1] + dz * LIP.z[2]]
    return [Math.sqrt(x * x + v * v), w, Math.atan2(x, v)]
  }
  const field = (x, y, z) => {
    const told = spine(x, y, z)
    if (told.d > 0.2) return told.d - 0.06
    const { t } = told
    const side = dorsal(x, y, z, told)
    // Round between one crease and the next; every third crease is deeper.
    const phase = t * RINGS
    const crease = 1 - Math.abs(Math.sin(phase * Math.PI))
    const deep = (0.013 + 0.01 * (Math.round(phase) % 3 === 0)) * smooth(0.02, 0.2, t) * smooth(0.97, 0.88, t)
    let d = told.d + deep * crease ** 2 * 1.6 - 0.006
    // Two folds of flesh along its sides, and warts in two rows on the back.
    d -= 0.045 * smooth(0.34, 0, Math.abs(side + 0.12)) * smooth(0.03, 0.25, t) * smooth(0.97, 0.8, t) * (0.6 + 0.4 * Math.cos(phase * Math.PI * 2))
    d -= 0.034 * smooth(0.26, 0.05, Math.abs(side - 0.72)) * smooth(0.12, 0.3, t) * smooth(0.95, 0.85, t) * smooth(-0.2, 0.7, -Math.cos(phase * Math.PI * 2))
    const [r, w, turn] = mouth(x, y, z)
    if (w > -0.36) {
      // Thick lips, not all the same, with creases that go into the mouth.
      const lobe = 0.014 * Math.cos(turn * 7) + 0.014 * Math.sin(turn * 3 + 1)
      const lip = Math.sqrt((r - 0.232 - lobe) ** 2 + w * w) - 0.07 - lobe * 0.6 - 0.012 * Math.abs(Math.sin(turn * 14))
      d = melt(d, lip, 0.05)
      // A funnel, with a step for each row of teeth.
      const funnel = (r - 0.075 - 0.135 * smooth(-0.32, 0.03, w) + 0.012 * Math.sin(w * 44)) * 0.85
      d = -melt(-d, Math.max(funnel, -0.3 - w), 0.02)
    }
    return y < 0.012 ? Math.max(d, 0.012 - y) : d
  }
  const paint = (p, n) => {
    const told = spine(...p)
    const side = dorsal(...p, told)
    const phase = told.t * RINGS
    const crease = 1 - Math.abs(Math.sin(phase * Math.PI))
    const [r, w, turn] = mouth(...p)
    let c = ramp(BACK, 0.28 + 0.45 * patches(p, 9) + 0.2 * n[1] - 0.35 * crease ** 3)
    c = mix(c, SPOT, 0.85 * smooth(0.3, 0.1, Math.abs(side - 0.72)) * smooth(0.0, 0.7, -Math.cos(phase * Math.PI * 2)) * smooth(0.06, 0.2, told.t))
    c = mix(c, ramp(BELLY, 0.45 + 0.4 * patches(p, 8) - 0.4 * crease ** 3), smooth(-0.25, -0.5, side))
    if (w > -0.34 && r < 0.36) {
      // Raw inside, and nearly black where the lip turns to the outside.
      const gum = ramp(GUMS, 0.34 + 0.3 * patches(p, 11) + 0.34 * Math.abs(Math.sin(turn * 14)) * smooth(0.3, 0.24, r) - 0.6 * smooth(-0.04, -0.2, w))
      const isInside = smooth(0.29, 0.25, r)
      c = mix(c, BACK[0][1], 0.7 * smooth(-0.05, 0.02, w))
      c = mix(c, gum, isInside * smooth(-0.34, -0.3, w))
      c = mix(c, NIGHT, isInside * smooth(-0.1, -0.24, w))
    }
    return c
  }
  statue.sculpt('body', field, [[-0.35, 0.0155, 0.35], [-0.01, 0.0155, 1.56], [-1.0, 0.0165, -0.36, 0.0155, 0.56]], paint)

  // Three rows of teeth, one behind the other.
  for (const [count, r, w, tall, turn] of [[13, 0.21, 0.02, 0.105, 0], [10, 0.168, -0.09, 0.085, 0.3], [7, 0.125, -0.18, 0.06, 0.1]]) {
    for (let i = 0; i < count; i++) {
      const angle = ((i + turn) / count) * Math.PI * 2
      const [s, c] = [Math.sin(angle), Math.cos(angle)]
      const long = tall * random(0.85, 1.2)
      const at = (out, up, thick) => [...outside(LIP, [s * out, c * out, up]), thick]
      fang(statue, 'teeth', [at(r + 0.02, w - 0.01, 0.026), at(r - long * 0.45, w + 0.035, 0.018), at(r - long, w + 0.012, 0.002)], (u) => mix(IVORY[0], IVORY[1], smooth(0, 0.5, u)), { sides: 5, up: LIP.z })
    }
  }
  // Its end is well inside the tip, or it would be left behind.
  const tongue = thread([[0, 1.12, 0.1, 0.05], [0, 1.17, 0.21, 0.058], [0, 1.205, 0.31, 0.052], [0, 1.225, 0.38, 0.07], [0, 1.245, 0.44, 0.045], [0, 1.25, 0.47, 0.006]], 12)
  fang(statue, 'tongue', tongue, (u, v) => ramp(GUMS, 0.5 + 0.45 * smooth(0.3, 0.9, u) + 0.12 * Math.sin(v * 12)), { sides: 8, flat: 0.72 })
  pair(statue, (half) => {
    // Hooks on the tip of the tongue.
    fang(half, 'tongue', [[0.03, 1.225, 0.4, 0.02], [0.095, 1.235, 0.38, 0.014], [0.125, 1.25, 0.32, 0.002]], (u) => mix(IVORY[0], IVORY[1], u), { sides: 5 })
    // Blind eyes, small and black, in a half moon over the lip.
    for (const [turn, out, r] of [[0.28, -0.12, 0.026], [0.75, -0.14, 0.022], [1.2, -0.17, 0.018]]) {
      const from = outside(LIP, [Math.sin(turn) * 0.4, Math.cos(turn) * 0.4, out])
      half.dome('eyes', onto(field, from, [0, 1, 0], -r * 0.25), r, r, (k) => mix(hex(0x3a1220), NIGHT, smooth(0.2, 0.6, k)), { sides: 8, rows: 3 })
    }
    // Gills behind the head: three soft leaves, that stand out from the neck.
    for (const [y, z, far] of [[1.0, -0.06, 0.24], [0.9, -0.1, 0.2], [0.8, -0.13, 0.15]]) {
      const start = [0.13, y, z]
      fang(half, 'gills', thread([[...start, 0.05], [start[0] + far * 0.4, y + 0.035, z - far * 0.3, 0.06], [start[0] + far * 0.75, y + 0.02, z - far * 0.75, 0.045], [start[0] + far * 0.85, y - 0.05, z - far * 1.2, 0.003]], 6), (u, v) => ramp(GUMS, 0.25 + 0.75 * u + 0.1 * Math.cos(v * 12)), { sides: 7, up: [0, 0.5, 1], flat: 0.35 })
    }
  })
  return done(statue, 'leech', { edges: { teeth: 'stone' } })
}
