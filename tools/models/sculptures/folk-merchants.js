/** Who sells and buys: the one with the pack, the one with the basket, the one with the beak. */
import { FACE } from '../hero-head.js'
import { C, add, blend, box, carve, clamp, egg, hex, melt, mix, mul, noise, seg, smooth } from '../sculpt.js'
import {
  BRONZE, HEAD, ROPE, apron, bag, band, bib, bosom, cast, coil, coins, hat, held, hung, hypot, mild, neckline, on, pearl, rod, sheet, span,
  stood, straps, stud, torso, tress, turnedOn, wooden,
} from './folk-kit.js'
import {
  APART, HAIRS, STRAIGHT, belt, boots, both, dye, forearms, gown, hands, head, longSleeves, mantle, sash, sleeves, slight, stout, trousers, trunk, woman,
} from './person.js'

const { PI, abs, atan2, cos, max, min, sin } = Math
const UPRIGHT = { o: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }

// ---------------------------------------------------------------- with the pack

/** Ezio, in the middle of the town: a stout man with a coat of mustard, his scales, and the shop on his back. */
export const MERCHANT = {
  stance: APART,
  shape: both(mild(0.5), stout(1)),
  sculpt(s) {
    const [coat, wine, skin] = [dye(0xb07a2a, 0.5), dye(0x5c2436, 0.6), 0xd8926a]
    openCoat(s, coat, dye(0xd6c6a4), wine, 0.085)
    longSleeves(s, coat, { wide: 0.035, end: 0.9, hem: wine })
    hands(s, skin, 'skin')
    trousers(s, dye(0x4a3830))
    boots(s, dye(0x3a2620, 0.7))
    neckline(s, dye(0xb9a684), { wide: 0.108, deep: 0.106 })
    s.loose(() => gown(s, coat, { top: 1.02, low: 0.42, wide: 0.47, deep: 0.34, open: 1.2, pleats: 10, depth: 0.03, hem: wine, hemHigh: 0.055, bones: ['hips'] }))
    sash(s, wine, { low: 0.955, high: 1.09, off: 0.036 })
    s.follow(['chest'], () => {
      for (let i = 0; i < 3; i++) stud(s, on(UPRIGHT, [0, 1.13 + i * 0.075, 0.142 + 0.012 * i], [0, 0.1, 1]), 0.017)
    })
    bag(s, -0.75, dye(0x7a4a2c, 0.9), { wide: 0.055, tall: 0.06, y: 0.93 })
    // The key of the chest.
    hung(s, 0.75, (at) => {
      cast(s, 'metal', blend(0.006, (x, y, z) => hypot(hypot(x, y + 0.03) - 0.03, z) - 0.011, seg([0, -0.06, 0], [0, -0.18, 0], 0.012), box([0.022, -0.165, 0], [0.02, 0.018, 0.01], 0.005)), [-0.05, -0.2, -0.02], [0.05, 0.02, 0.02], 0.005, BRONZE, at)
    }, { out: 0.04 })
    straps(s, dye(0x5a3422, 0.9), { x: 0.14, wide: 0.026, front: 1.12, back: 1.3, off: 0.044, lean: -0.1 })
    head(s, { skin, age: 0.4, eyes: 0x5a4a2a, hair: { style: 'short', tones: HAIRS.brown }, beard: { long: 0.05, tones: HAIRS.brown } })
    cap(s)
    pack(s)

    held(s, 'R', (at) => {
      const paint = BRONZE
      cast(s, 'metal', blend(0.012, seg([0, -0.1, 0], [0, 0.24, 0], 0.017), egg([0, -0.11, 0], [0.028, 0.026, 0.028]), egg([0, 0.27, 0], [0.026, 0.036, 0.026]),
        rod([[-0.25, 0.185, 0], [-0.12, 0.215, 0], [0, 0.2, 0], [0.12, 0.215, 0], [0.25, 0.185, 0]], 0.0145)), [-0.28, -0.15, -0.035], [0.28, 0.32, 0.035], 0.0056, paint, at)
      for (const side of [-1, 1]) {
        const dish = on(at, [side * 0.25, side * 0.02 - 0.05, 0])
        cast(s, 'metal', turnedOn([[0.04, -0.05], [0.09, -0.03], [0.118, 0.004], [0.106, 0.012], [0.08, -0.012], [0.03, -0.026]]), [-0.13, -0.06, -0.13], [0.13, 0.025, 0.13], 0.0062, paint, dish)
        for (const a of [0.5, 0.5 + PI * 2 / 3, 0.5 + PI * 4 / 3]) {
          s.loft('metal', [0, 1].map((t) => [[1, 0], [0, 1], [-1, 0], [0, -1]].map(([u, v]) => {
            const p = mix([sin(a) * 0.105, 0.005, cos(a) * 0.105], [0, 0.235 - side * 0.02, 0], t)
            return add(add(add(dish.o, dish.x, p[0] + u * 0.0065), dish.y, p[1]), dish.z, p[2] + v * 0.0065)
          })), () => mul(C.brass, 0.7))
        }
        // Gold on one side, a dark stone on the other.
        if (side < 0) coins(s, dish, [[0, 0.004, 0], [0.045, 0.006, 0.02, 0.2, 1], [-0.04, 0.006, 0.025, 0.25, 4], [0.01, 0.01, -0.045, 0.2, 3], [0.012, 0.026, 0.004, 0.3, 2], [-0.02, 0.03, -0.012, 0.35, 5]], 0.034)
        else cast(s, 'stone', (x, y, z) => egg([0, 0.02, 0], [0.055, 0.045, 0.05])(x, y, z) - 0.02 * (noise(x * 30, y * 30, z * 30) - 0.5), [0.075, 0.075, 0.075], undefined, 0.0066, dye(0x5a4a78, 0.8), dish)
      }
    })
  },
}

/** The breast of a coat open on a shirt, `gap` on each side, with long lapels of another cloth. */
function openCoat(s, coat, shirt, lapel, gap) {
  const edge = (y) => gap * (0.75 + 0.5 * smooth(1.1, 1.45, y))
  trunk(s, (p, n) => mix(shirt(p, n), coat(p, n), p[2] < 0 ? 1 : smooth(-0.004, 0.006, abs(p[0]) - edge(p[1]))))
  for (const x of [-1, 1]) bib(s, lapel, [[x * (gap * 1.3 + 0.075), 1.485], [x * gap * 1.05, 1.5], [x * gap * 0.75, 1.27], [x * gap * 0.62, 1.05], [x * (gap * 0.62 + 0.042), 1.05], [x * (gap + 0.045), 1.24], [x * (gap + 0.1), 1.33], [x * (gap + 0.055), 1.36], [x * (gap + 0.095), 1.4]], { matter: 'cloth', off: 0.034, thick: 0.034 })
}

/** Soft, of wine velvet, on a band of bronze, with a feather. */
function cap(s) {
  const at = stood(HEAD, [0, 0.095, -0.03], [0.12, 1, -0.14])
  s.follow(['head'], () => {
    const cloth = (x, y, z) => blend(0.03, egg([0.03, 0.066, -0.01], [0.178, 0.062, 0.168]), egg([0, 0.035, 0], [0.124, 0.08, 0.134]))(x, y, z) - 0.006 * sin(atan2(x - 0.03, z) * 9) * smooth(0.03, 0.14, hypot(x, z))
    cast(s, 'cloth', cloth, [-0.17, -0.06, -0.2], [0.24, 0.15, 0.18], 0.007, dye(0x6a2238, 0.7), at)
    cast(s, 'metal', (x, y, z) => max(abs((hypot(x / 0.124, z / 0.134) - 1) * 0.128) - 0.012, abs(y - 0.002) - 0.018), [-0.145, -0.03, -0.155], [0.145, 0.03, 0.155], 0.006, BRONZE, at)
    const quill = [[0.11, 0.02, 0.085], [0.2, 0.13, 0.05], [0.25, 0.23, -0.06], [0.23, 0.25, -0.2]]
    tress(s, quill, 0.042, { tones: [hex(0x8a7a60), hex(0xe0d2b4), hex(0xfff6e0)], out: [0.7, 0.4, 0.3], thick: 0.28, root: 0.25, peak: 0.55, groove: 0.3, rows: 16, at })
    s.dome('metal', on(at, [0.105, 0.012, 0.09], [0.75, 0.1, 0.65]), 0.026, 0.016, (r) => mix(C.brassLight, C.brassDark, r), { sides: 8, rows: 3 })
  })
}

/** All he owns: a sack on a frame of wood, with carpets on the top and pans on the sides. */
function pack(s) {
  const [canvas, hide, wood] = [dye(0x6d6a4a, 0.8), dye(0x5a3422, 0.9), wooden(0x7a4c2c)]
  s.follow(['chest'], () => {
    const sack = (x, y, z) => box([0, 1.2, -0.335], [0.205 + 0.02 * sin(y * 9), 0.26, 0.125], 0.08)(x, y, z) - 0.009 * sin(x * 26 + 2.5 * sin(y * 13)) * smooth(-0.3, -0.4, z) - 0.006 * sin(y * 40 + x * 12)
    cast(s, 'cloth', sack, [-0.25, 0.92, -0.49], [0.25, 1.49, -0.18], 0.0078, canvas)
    // Its lid, and the straps that close it.
    const shut = (x, y, z) => max(abs(box([0, 1.2, -0.335], [0.212, 0.262, 0.13], 0.08)(x, y, z) - 0.012) - 0.013, 1.32 + 0.05 * (x / 0.2) ** 2 - y)
    cast(s, 'leather', shut, [-0.26, 1.29, -0.51], [0.26, 1.51, -0.17], 0.0072, hide)
    for (const x of [-0.105, 0.105]) {
      cast(s, 'leather', (a, y, z) => max(abs(sack(a, y, z) - 0.016) - 0.014, abs(a - x) - 0.022, z + 0.4), [x - 0.035, 0.93, -0.52], [x + 0.035, 1.42, -0.38], 0.0066, dye(0x8a5a34, 0.9))
      cast(s, 'metal', carve(0.003, box([x, 1.24, -0.493], [0.036, 0.034, 0.013], 0.007), box([x, 1.24, -0.493], [0.02, 0.017, 0.05], 0.004)), [x - 0.045, 1.195, -0.515], [x + 0.045, 1.285, -0.47], 0.005, BRONZE)
    }
    for (const x of [-1, 1]) {
      cast(s, 'wood', rod([[x * 0.235, 0.86, -0.25], [x * 0.232, 1.2, -0.24], [x * 0.2, 1.6, -0.27]], 0.0215), [x * 0.22 - 0.06, 0.82, -0.31], [x * 0.22 + 0.06, 1.64, -0.2], 0.0066, wood)
    }
    cast(s, 'wood', seg([-0.24, 0.9, -0.26], [0.24, 0.9, -0.26], 0.021), [-0.28, 0.87, -0.29], [0.28, 0.93, -0.23], 0.0066, wood)
    // Rolled: carpets and a blanket. Every stripe is a drum of its own, so that its border is sharp.
    const roll = (y, z, half, radius, tones) => {
      const drum = (from, to, r, tone) => s.loft('cloth', [from, to].map((x) => Array.from({ length: 12 }, (_, j) => {
        const a = (j / 12) * 2 * PI
        // The free edge of the cloth makes a step.
        const far = r * (1 + 0.07 * (j / 12))
        return [x, y + cos(a) * far, z + sin(a) * far]
      })), (_, v) => mul(tone, 0.92 + 0.16 * cos(v * 2 * PI)))
      const count = 2 * Math.round(half / 0.1) + 1
      for (let i = 0; i < count; i++) {
        const [a, b] = [i, i + 1].map((k) => -half + (2 * half * k) / count)
        const k = abs(i - (count >> 1))
        drum(a - 0.001, b + 0.001, radius + 0.004 * (k % 2), tones[k % tones.length])
      }
      // The turns of the roll, at both ends: each a little farther out.
      for (const side of [-1, 1]) for (let k = 1; k < 4; k++) {
        drum(side * (half - 0.02), side * (half + 0.004 * k), radius * (1 - 0.26 * k), mul(tones[(k + (count >> 1)) % tones.length], 0.85))
      }
      for (const x of [-half * 0.55, half * 0.55]) cast(s, 'leather', (a, yy, zz) => max(abs(hypot(yy - y, zz - z) - radius) - 0.014, abs(a - x) - 0.016), [x - 0.028, y - radius - 0.025, z - radius - 0.025], [x + 0.028, y + radius + 0.025, z + radius + 0.025], 0.0064, hide)
    }
    roll(1.55, -0.32, 0.37, 0.09, [hex(0x7a2a30), hex(0xc49a50), hex(0x7a2a30), hex(0x2f4a48)])
    roll(1.7, -0.36, 0.27, 0.062, [hex(0x4a6a58), hex(0xc9b48a), hex(0x4a6a58)])
    roll(0.86, -0.36, 0.23, 0.07, [hex(0x8a6a44), hex(0xb49468)])
    // A pan and a jug on the sides, and scrolls that stick out.
    const pan = on(UPRIGHT, [0.275, 1.2, -0.335], [1, 0, 0.1])
    cast(s, 'metal', blend(0.01, (x, y, z) => max(hypot(x, y) - 0.105, abs(z - 0.45 * max(0, hypot(x, y) - 0.06)) - 0.013), (x, y, z) => seg([0, 0.1, 0.015], [0, 0.24, 0.01], 0.014)(x, y, z)), [-0.12, -0.12, -0.03], [0.12, 0.27, 0.05], 0.0062, dye(0xa0562c, 0.8), pan)
    cast(s, 'metal', blend(0.012, turnedOn([[0.04, -0.09], [0.07, -0.05], [0.074, 0], [0.034, 0.055], [0.03, 0.08], [0.042, 0.1]]), rod([[0, 0.085, 0.035], [0, 0.07, 0.09], [0, -0.02, 0.07]], 0.011)), [-0.09, -0.1, -0.09], [0.09, 0.12, 0.115], 0.006, BRONZE, on(UPRIGHT, [-0.285, 1.12, -0.335]))
    for (const [x, z, tall, lean] of [[-0.15, -0.44, 0.24, -0.25], [-0.09, -0.46, 0.17, -0.05]]) {
      cast(s, 'cloth', (a, y, b) => max(hypot(a, b) - 0.027 + 0.004 * sin(y * 40), abs(y) - tall) , [-0.04, -tall - 0.01, -0.04], [0.04, tall + 0.01, 0.04], 0.0062, dye(0xcdb88a, 0.8), stood(UPRIGHT, [x, 1.46, z], [lean, 1, -0.2]))
    }
  })
}

// ---------------------------------------------------------------- with the basket

const COPPER = [hex(0x5e2412), hex(0xa8501f), hex(0xe59a55)]

/** Livia, next to the south gate: a scarf on her red hair, a braid, bread and apples in a basket. */
export const GATE_MERCHANT = {
  stance: STRAIGHT,
  shape: both(mild(0.95), bosom(1), woman(1)),
  sculpt(s) {
    const [blouse, dress, linen, skin] = [dye(0xd4c4a2), dye(0x6b7338, 0.55), dye(0xcdbb98, 0.5), 0xe6a27c]
    const bell = { low: 0.1, wide: 0.34, deep: 0.31 }
    trunk(s, blouse)
    neckline(s, dye(0xe0a85a, 0.4), { y: 1.496, lean: 0.4 })
    sleeves(s, blouse)
    forearms(s, skin)
    gown(s, dress, { ...bell, pleats: 9, hem: dye(0x3f4a24, 0.5), hemHigh: 0.07 })
    boots(s)
    apron(s, linen, { matter: 'cloth', low: 0.3, half: 0.74, over: bell, off: 0.028, folds: 0.014, hem: dye(0xa8482a, 0.5), hemHigh: 0.03 })
    // The bodice, laced in front.
    s.follow(['spine', 'chest'], () => {
      // A border raised on both sides of the lace, and along the top.
      const top = (x) => 1.27 - 0.035 * smooth(0.07, 0, abs(x))
      const border = (x, y) => 0.007 * max(smooth(0.014, 0.004, abs(abs(x) - 0.05)), smooth(0.02, 0.01, top(x) - y))
      cast(s, 'leather', sheet((a, b, c) => torso(a, b, c) - border(a, b), (a, b) => max(b - top(a), 1.025 - b), 0.028, 0.034, 0.01),
        [-0.24, 1.0, -0.2], [0.24, 1.31, 0.2], 0.0068, dye(0x5f3a22, 0.8))
      for (let i = 0; i < 4; i++) for (const x of [-1, 1]) {
        const y = 1.06 + i * 0.045
        s.loft('cloth', [[-0.042, y], [0.042, y + 0.034]].map(([a, b]) => [[0, 1], [1, 0], [0, -1], [-1, 0]].map(([u, v]) => [a * x, b + u * 0.0075, 0.176 + 0.02 * (b - 1.06) + v * 0.006])), () => hex(0xd9b070))
      }
    })
    sash(s, dye(0xa8482a, 0.5), { low: 0.985, high: 1.045, off: 0.04 })
    bag(s, 1.5, dye(0x7a4a2c, 0.9), { wide: 0.05, tall: 0.055, y: 0.94 })
    head(s, { skin, soft: 0.3, eyes: 0x4a7a3a, hair: { style: 'short', tones: COPPER } })
    // Parted in the middle, it comes out of the scarf.
    s.follow(['head'], () => {
      for (const x of [-1, 1]) for (const [i, low] of [0, 0.022].entries()) {
        tress(s, [[x * 0.004, 0.152 - low, 0.07], [x * 0.046, 0.138 - low, 0.082], [x * 0.088, 0.092 - low, 0.048], [x * 0.1, 0.03 - low, 0.012]], 0.024 - 0.004 * i, { tones: COPPER, out: [x * 0.4, 0.5, 1], thick: 0.7, root: 0.75, peak: 0.5, rows: 12, at: HEAD })
      }
    })
    headscarf(s, dye(0xb84a26, 0.55), dye(0xe0a85a, 0.4))
    braid(s, COPPER)

    held(s, 'R', (at) => basket(s, at, mul(span(s), 0.5)))
  },
}

/** Tied under the hair behind, with two ends. */
function headscarf(s, paint, border) {
  s.follow(['head'], () => {
    const over = blend(0.03, egg([0, 0.075, -0.035], [0.122, 0.147, 0.135]), egg([0, 0.0, -0.095], [0.085, 0.085, 0.07]))
    // The edge goes from the top of the forehead behind the ears.
    const edge = (y, z) => (z - 0.012) * 0.86 - (y - 0.09) * 0.5
    const cloth = (x, y, z) => {
      const e = edge(y, z)
      const fold = 0.006 * sin(e * 75 + 1.2 * sin(x * 20)) * smooth(0, -0.08, e) + 0.006 * smooth(-0.03, -0.022, e)
      return -melt(-(over(x, y, z) - fold), -e, 0.012)
    }
    cast(s, 'cloth', cloth, [-0.14, -0.1, -0.2], [0.14, 0.24, 0.13], 0.0068, (p, n) => (edge(p[1], p[2]) > -0.024 ? border : paint)(p, n), HEAD)
    cast(s, 'cloth', egg([0, -0.05, -0.17], [0.04, 0.03, 0.03]), [-0.055, -0.09, -0.21], [0.055, -0.01, -0.13], 0.006, paint, HEAD)
    for (const x of [1, -1]) tress(s, [[x * 0.01, -0.05, -0.18], [x * 0.05, -0.08, -0.215], [x * 0.075, -0.16, -0.21], [x * 0.09, -0.23, -0.2]], 0.036, { tones: [mul(hex(0xb84a26), 0.5), hex(0xb84a26), hex(0xe08050)], out: [x * 0.2, 0.2, -1], thick: 0.35, root: 0.3, peak: 0.75, rows: 12 })
  })
}

/** Over her left shoulder, down on the breast. */
function braid(s, tones) {
  const line = [[0.075, 1.6, -0.075], [0.115, 1.535, -0.03], [0.135, 1.475, 0.055], [0.12, 1.41, 0.125], [0.105, 1.34, 0.15], [0.098, 1.27, 0.165], [0.095, 1.2, 0.175]]
  s.follow(['neck', 'chest'], () => {
    line.slice(1).forEach((b, i) => {
      const a = line[i]
      for (const x of [-1, 1]) {
        const [from, to] = [add(a, [x * 0.02, 0.012, 0]), add(b, [-x * 0.012, -0.012, 0.004])]
        tress(s, [from, add(mix(from, to, 0.45), [x * 0.014, 0, 0.012]), to], 0.026 - 0.0016 * i, { tones, out: [0.25, 0.3, 1], thick: 0.85, root: 0.5, peak: 0.45, rows: 8, at: UPRIGHT })
      }
    })
    const end = line.at(-1)
    cast(s, 'cloth', egg(end, [0.024, 0.016, 0.024]), add(end, [-0.034, -0.026, -0.034]), add(end, [0.034, 0.026, 0.034]), 0.0055, dye(0xe0a85a))
    tress(s, [end, add(end, [0, -0.05, 0.008]), add(end, [0.006, -0.1, 0])], 0.024, { tones, out: [0, 0, 1], thick: 0.8, root: 0.6, rows: 8, at: UPRIGHT })
  })
}

/** Between the fists, `middle` from the right one: two ears of rope to hold it. */
function basket(s, fist, middle) {
  const at = on(fist, add(middle, [0, -0.02, 0.07]))
  const [wide, low, high] = [min(middle[0] - 0.03, 0.22), -0.12, 0.055]
  const side = (y) => wide * (0.74 + 0.26 * smooth(low, high, y))
  const bowl = (x, y, z) => {
    const r = hypot(x, z)
    return max(max(r - side(y) + 0.006, low - y, y - high), min(side(y) - 0.028 - r, y - low - 0.05)) * 0.85
  }
  cast(s, 'wood', bowl, [-wide - 0.02, low - 0.015, -wide - 0.02], [wide + 0.02, high + 0.01, wide + 0.02], 0.008, dye(0x5a3a1c, 0.6), at)
  // Rows of straw, one over the other, light and dark.
  const rows = 5
  for (let i = 0; i < rows; i++) {
    const y = low + 0.018 + ((high - low - 0.036) * i) / (rows - 1)
    const r = side(y) - 0.006
    band(s, 'wood', at, [y, 0], [r, r], [0.021, 0.017], dye(i % 2 ? 0x8a5a2a : 0xb98544, 0.7), { lump: 0.22, lumps: 9, turn: i * PI, steps: 27 })
  }
  cast(s, 'wood', (x, y, z) => coil(wide + 0.004, 0.021, 22)(x, z, y - high), [-wide - 0.04, high - 0.035, -wide - 0.04], [wide + 0.04, high + 0.035, wide + 0.04], 0.0066, dye(0xa87840, 0.8), at)
  for (const x of [-1, 1]) {
    const hold = [x * middle[0], 0.02 , -0.07]
    cast(s, 'wood', rod([[x * wide * 0.96, high, 0.0], add(hold, [0, 0.085, 0]), hold, add(hold, [0, -0.08, 0]), [x * wide * 0.86, -0.07, 0.0]], 0.0195), [x > 0 ? wide * 0.6 : -middle[0] - 0.05, -0.12, -0.12], [x > 0 ? middle[0] + 0.05 : -wide * 0.6, 0.15, 0.05], 0.0064, ROPE, at)
  }
  const apple = (x, y, z, size, turn) => {
    const here = on(at, [x, y, z], [sin(turn) * 0.4, 1, cos(turn) * 0.4], [0, 0, 1])
    pearl(s, 'skin', here, size, ([a, b, r]) => mix(mix(hex(0xb8281c), hex(0xd8902c), smooth(0.2, 0.9, noise(a * 40 + turn, b * 40, r * 30))), hex(0x5a2a14), smooth(0.25, 0, r / size)), { sides: 10, rows: 6, tall: 0.9 })
    s.dome('wood', on(here, [0, 0, size * 0.8]), 0.007, 0.03, () => hex(0x3f2a18), { sides: 4, rows: 1 })
  }
  for (const [x, y, z, size] of [[-0.11, 0.065, 0.07, 0.056], [-0.015, 0.075, 0.12, 0.058], [-0.03, 0.09, 0.02, 0.056], [-0.12, 0.06, -0.04, 0.054], [0.085, 0.07, 0.1, 0.055], [-0.07, 0.06, -0.12, 0.052]]) apple(x * wide / 0.21, y, z * wide / 0.21, size, x * 40)
  const loaf = (o, way, long, fat) => {
    const here = on(at, o, way)
    cast(s, 'cloth', (x, y, z) => {
      const d = egg([0, 0, 0], [fat, fat * 0.8, long])(x, y, z)
      const slash = ((((z + x * 0.8) / 0.055) % 1) + 1) % 1 - 0.5
      return d + 0.008 * smooth(0.14, 0.03, abs(slash)) * smooth(0, fat * 0.6, y)
    }, [-fat - 0.01, -fat, -long - 0.01], [fat + 0.01, fat, long + 0.01], 0.0066, (p, n) => mix(hex(0x9a5a24), hex(0xe8b870), clamp(0.2 + 0.5 * (1 - n[1]) + 0.5 * noise(p[0] * 40, p[1] * 40, p[2] * 40))), here)
  }
  loaf([0.075, 0.1, -0.02], [0.35, 0.55, -1], 0.17, 0.05)
  loaf([0.13, 0.085, 0.01], [0.1, 0.4, -1], 0.14, 0.046)
}

// ---------------------------------------------------------------- with the beak

/** Corvo, of the black market: a hat as wide as he is, a beak of bone, and phials in his long coat. */
export const SMUGGLER = {
  stance: APART,
  shape: slight(0.6),
  sculpt(s) {
    const [coat, lining, dark] = [dye(0x3e2c44, 0.5), dye(0x8f2f4c, 0.5), dye(0x241c26, 0.6)]
    openCoat(s, coat, dark, lining, 0.075)
    longSleeves(s, coat, { wide: 0.03, end: 0.9, hem: lining })
    hands(s, dye(0x4a3028, 0.8))
    trousers(s, dye(0x3a3034))
    boots(s, dye(0x3a2620, 0.8))
    s.loose(() => gown(s, coat, { top: 1.02, low: 0.2, wide: 0.47, deep: 0.38, open: 1.2, back: 0.12, pleats: 11, depth: 0.036, hem: lining, hemHigh: 0.05, bones: ['hips'] }))
    belt(s, { sash: dark, strap: dye(0x5a3626, 0.9), cases: dye(0x6a452e, 0.9) })
    // What he does not show to everybody: phials that shine.
    for (const [turn, color] of [[-0.62, 0x8ad83a], [-0.95, 0xff9a2a], [0.62, 0xc85ae0]]) hung(s, turn, (at) => {
      s.dome('glow', on(at, [0, -0.045, 0]), 0.03, 0.03, (r) => mix(mix(hex(color), C.white, 0.55), hex(color), smooth(0, 0.7, r)), { sides: 9, rows: 6, tall: 1.5, bend: PI })
      cast(s, 'leather', blend(0.006, (x, y, z) => max(hypot(x, z) - 0.024, abs(y - 0.012) - 0.026), box([0, 0.03, -0.012], [0.018, 0.035, 0.012], 0.006)), [0.035, 0.075, 0.035], undefined, 0.0056, dye(0x8a5a34, 0.9), at)
    }, { y: 0.95, out: 0.05 })
    mantle(s, coat, { low: 1.27, wide: 0.31, deep: 0.21, pleats: 9, depth: 0.022, hem: lining, hemHigh: 0.028 })
    collar(s, lining)
    mask(s)
    hat(s, dye(0x33262e, 0.6), { brim: 0.41, crown: [0.128, 0.1, 0.17], droop: 0.045, wave: 0.03, dent: 0.045, lean: [0.1, 1, -0.42], y: 0.1, z: -0.035, torn: 0.1, thick: 0.015, band: lining })
    plume(s)

    held(s, 'R', (at) => {
      // The neck of the purse is in the fist, the gold below.
      const hide = dye(0x7a4e2c, 0.9)
      const sack = blend(0.03, egg([0, -0.165, 0], [0.098, 0.1, 0.09]), seg([0, -0.1, 0], [0, 0.03, 0], 0.045, 0.021), seg([0, 0.03, 0], [0, 0.085, 0], 0.02, 0.05))
      cast(s, 'leather', (x, y, z) => sack(x, y, z) - 0.007 * sin(atan2(x, z) * 8 + 2 * sin(y * 20)) * smooth(-0.24, -0.1, y), [-0.11, -0.28, -0.105], [0.11, 0.11, 0.105], 0.0064, hide, at)
      cast(s, 'cloth', (x, y, z) => hypot(hypot(x, z) - 0.05, y + 0.075) - 0.013, [-0.075, -0.1, -0.075], [0.075, -0.05, 0.075], 0.0055, ROPE, at)
      coins(s, on(at, [0, 0.112, 0]), [[0, 0, 0], [0.028, -0.004, 0.016, 0.5, 1], [-0.026, -0.002, 0.018, 0.5, 5], [0.0, 0.0, -0.028, 0.6, 3.1], [0.005, 0.016, 0.008, 0.3, 2]], 0.03)
    })
  },
}

/** Turned up around the neck, with two points in front. */
function collar(s, paint) {
  const field = (x, y, z) => {
    const t = clamp((y - 1.42) / 0.2)
    const [a, b] = [0.115 + 0.045 * t, 0.115 + 0.04 * t]
    const r = hypot(x, z + 0.015)
    const far = hypot(x / a, (z + 0.015) / b)
    const angle = abs(atan2(x, z))
    const top = 1.6 - 0.045 * smooth(0.5, 1.4, angle) + 0.03 * smooth(0.75, 0.4, angle)
    const wall = abs(r - r / max(far, 0.2)) - 0.0135
    return -melt(-melt(wall, wall, 0.01), -max(y - top, 1.42 - y, (0.36 + 0.5 * t - angle) * r), 0.01) * 0.85
  }
  s.follow(['chest', 'neck'], () => cast(s, 'cloth', field, [-0.19, 1.4, -0.2], [0.19, 1.66, 0.17], 0.0064, paint))
}

/** Of dark leather, with a beak of bone and two round lenses. */
function mask(s) {
  s.follow(['head'], () => {
    const skull = blend(0.03, egg([0, 0.05, -0.022], [0.093, 0.108, 0.112]), egg([0, -0.035, 0.03], [0.074, 0.085, 0.078]), seg([0, -0.06, -0.02], [0, -0.17, -0.03], 0.066))
    cast(s, 'leather', (x, y, z) => skull(x, y, z) + 0.006 * smooth(0.006, 0, abs(y + 0.0 - 0.15 * z)), [-0.11, -0.19, -0.15], [0.11, 0.17, 0.13], 0.0072, dye(0x35262a, 0.8), HEAD)
    // The beak: high at its root, bent down, with a seam.
    const line = [[0, 0.0, 0.07, 0.055], [0, -0.004, 0.16, 0.043], [0, -0.03, 0.25, 0.028], [0, -0.075, 0.315, 0.011]]
    const beak = blend(0.02, ...line.slice(1).map((b, i) => {
      const a = line[i]
      const field = seg([0, a[1], a[2]], [0, b[1], b[2]], a[3], b[3])
      return (x, y, z) => field(x * 1.25, y, z) * 0.85
    }))
    cast(s, 'stone', carve(0.005, beak, (x, y, z) => hypot(abs(x) - 0.034 + 0.1 * max(0, z - 0.15), (y + 0.018 + 0.9 * max(0, z - 0.17) ** 1.4)) - 0.0065), [-0.065, -0.1, 0.05], [0.065, 0.065, 0.335], 0.0062, (p, n) => mix(hex(0x8c7456), hex(0xe2d2ae), clamp(0.35 + 0.5 * n[1] + 0.5 * noise(p[0] * 50, p[1] * 50, p[2] * 22))), HEAD)
    cast(s, 'metal', (x, y, z) => max(abs(beak(x, y, z) - 0.002) - 0.01, abs(z - 0.118) - 0.012), [-0.07, -0.07, 0.095], [0.07, 0.07, 0.14], 0.0056, BRONZE, HEAD)
    for (const x of [-1, 1]) {
      const at = on(FACE, [x * 0.045, 0.036, 0.083], [x * 0.42, 0.06, 1])
      cast(s, 'metal', (a, b, c) => hypot(hypot(a, b) - 0.03, c) - 0.0115, [-0.045, -0.045, -0.015], [0.045, 0.045, 0.015], 0.005, BRONZE, at)
      s.dome('glow', at, 0.027, 0.013, (r) => mix(hex(0xfff0a0), hex(0xf0a020), smooth(0.2, 1, r)), { sides: 10, rows: 3 })
    }
  })
}

/** A black feather in the band. */
function plume(s) {
  s.follow(['head'], () => {
    tress(s, [[-0.125, 0.13, 0.03], [-0.2, 0.22, -0.03], [-0.25, 0.3, -0.13], [-0.25, 0.31, -0.26]], 0.04, { tones: [hex(0x140e18), hex(0x3a2a44), hex(0x7a5a80)], out: [-0.7, 0.5, 0], thick: 0.3, root: 0.25, peak: 0.5, groove: 0.3, rows: 16 })
    stud(s, on(HEAD, [-0.125, 0.135, 0.035], [-1, 0.1, 0.3]), 0.02)
  })
}
