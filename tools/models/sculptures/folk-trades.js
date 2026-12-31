/** Who works with the hands in the town: the smith, the stableman, the repairer. */
import { FACE, SKULL } from '../hero-head.js'
import { add, blend, box, carve, clamp, dice, egg, hex, mix, mul, noise, seg, smooth } from '../sculpt.js'
import {
  BRONZE, DARK_IRON, HEAD, IRON, ROPE, apron, bag, bib, bosom, bracers, cast, coil, cut, hat, hay, held, hung, hypot, inlaid,
  mild, neckline, on, polygon, rod, straps, straw, stud, tress, wooden,
} from './folk-kit.js'
import { APART, HAIRS, belt, boots, both, broad, dye, forearms, head, sleeves, stout, trousers, trunk, woman } from './person.js'

const { PI, abs, atan2, cos, max, min, sin } = Math

/** Leather that has seen fire: burnt towards its lower end. */
const burnt = (color, low, high) => {
  const [paint, dark] = [dye(color, 0.9), mul(hex(color), 0.35)]
  return (p, n) => mix(paint(p, n), dark, 0.6 * smooth(high, low, p[1] + 0.12 * noise(p[0] * 14, p[1] * 14, p[2] * 14)))
}

// ---------------------------------------------------------------- the smith

const EMBER = 0xd9642a

/** Bruna, who asks for materials: a strong woman with a leather apron and the hammer on her shoulder. */
export const SMITH = {
  stance: APART,
  shape: both(mild(0.75), bosom(0.8), stout(0.3), woman(0.7)),
  sculpt(s) {
    const [shirt, skin, hide] = [dye(0xcdb795), 0xc27a52, 0x7c4626]
    trunk(s, shirt)
    neckline(s, dye(0xb39a78))
    sleeves(s, shirt)
    forearms(s, skin)
    bracers(s, dye(0x4a2c20, 0.8), { from: 0.3, to: 0.95 })
    trousers(s, dye(0x4c4440))
    boots(s)
    apron(s, burnt(hide, 0.45, 0.95), { low: 0.44, wide: 0.4, deep: 0.33, half: 1.0, hem: dye(0x4c2a1a, 0.7) })
    bib(s, burnt(hide, 0.9, 1.2), [[-0.115, 1.385], [0.115, 1.385], [0.15, 1.22], [0.19, 1.05], [-0.19, 1.05], [-0.15, 1.22]])
    straps(s, dye(0x4c2a1a, 0.7), { x: 0.1, wide: 0.024, front: 1.34, back: 1.05, off: 0.036 })
    belt(s, { sash: dye(0x4c2a1a) })
    s.follow(['chest'], () => {
      for (const x of [-0.095, 0.095]) stud(s, on({ o: [x, 1.355, 0.152], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }, [0, 0, 0]), 0.019)
    })
    // The tongs, and a pocket for the nails.
    hung(s, 1.35, (at) => {
      for (const x of [-1, 1]) cast(s, 'metal', rod([[x * 0.022, 0.05, 0], [x * 0.028, -0.09, 0.015], [-x * 0.022, -0.19, 0.035 + 0.004 * x], [-x * 0.05, -0.25, 0.045], [-x * 0.014, -0.31, 0.05]], 0.0145),
        [-0.08, -0.34, -0.03], [0.08, 0.08, 0.08], 0.0056, DARK_IRON, at)
    }, { y: 1.0, out: 0.055 })
    head(s, { skin, soft: 0.2, eyes: 0x4a7a4a, hair: { style: 'bun', tones: HAIRS.black } })
    kerchief(s, EMBER)

    held(s, 'R', (_, at) => {
      // On its end the head, wider at the faces, held by two bands.
      cast(s, 'wood', (x, y, z) => blend(0.01, seg([0, 0, -0.22], [0, 0, 0.5], 0.021, 0.024), seg([0, 0, -0.225], [0, 0, -0.2], 0.027))(x, y, z),
        [-0.04, -0.04, -0.27], [0.04, 0.04, 0.5], 0.0062, wooden(0x80502e, 2), at)
      const face = (x, y, z) => box([0, 0, 0.56], [0.19, 0.086 + 0.014 * smooth(0.1, 0.17, abs(x)), 0.086 + 0.014 * smooth(0.1, 0.17, abs(x))], 0.02)(x, y, z)
      cast(s, 'metal', carve(0.008, face, (x, y, z) => abs(abs(x) - 0.112) - 0.006 + max(0, 0.074 - max(abs(y), abs(z - 0.56))) * 3), [-0.21, -0.12, 0.44], [0.21, 0.12, 0.68], 0.0068, IRON, at)
      cast(s, 'metal', box([0, 0, 0.56], [0.055, 0.1, 0.1], 0.014), [-0.07, -0.115, 0.445], [0.07, 0.115, 0.675], 0.0066, BRONZE, at)
      cast(s, 'metal', box([0, 0, 0.675], [0.032, 0.03, 0.02], 0.01), [-0.045, -0.045, 0.64], [0.045, 0.045, 0.71], 0.0055, DARK_IRON, at)
    })
  },
}

/** A band of cloth around the forehead, knotted behind. */
function kerchief(s, color) {
  const paint = dye(color, 0.5)
  s.follow(['head'], () => {
    const around = (x, y, z) => egg([0, 0.075, -0.033], [0.113, 0.136, 0.124])(x, y, z)
    // It goes down towards the nape.
    const high = (y, z) => y - 0.108 - 0.24 * z
    cast(s, 'cloth', (x, y, z) => max(abs(around(x, y, z) - 0.003) - 0.012, abs(high(y, z)) - 0.03 + 0.006 * sin(atan2(x, z) * 7)) * 0.9,
      [-0.14, 0.0, -0.18], [0.14, 0.2, 0.12], 0.0062, paint, HEAD)
    cast(s, 'cloth', egg([0, 0.066, -0.165], [0.034, 0.028, 0.026]), [-0.045, 0.03, -0.2], [0.045, 0.1, -0.13], 0.006, paint, HEAD)
    for (const [x, long] of [[1, 0.17], [-0.7, 0.13]]) {
      const rings = [0, 0.33, 0.66, 1].map((t) => {
        const [w, y, z] = [0.016 + 0.026 * t, 0.066 - long * t * (0.5 + 0.5 * t), -0.17 - 0.075 * t]
        const m = x * (0.02 + 0.075 * t)
        return [[m - w, y + w * 0.5 * x, z], [m, y, z - 0.012], [m + w, y - w * 0.5 * x, z], [m, y, z + 0.008]].map((p) => add(add(HEAD.o, HEAD.x, p[0]), [0, p[1], p[2]]))
      })
      s.loft('cloth', rings, (u, v, p) => mul(paint(p, [0, 0, -1]), 0.75 + 0.3 * u))
    }
  })
}

// ---------------------------------------------------------------- the stableman

/** Tullio, who sells horses: a red beard, a torn straw hat and a fork full of hay. */
export const STABLEMAN = {
  stance: APART,
  shape: both(mild(0.55), stout(0.45)),
  sculpt(s) {
    const [shirt, skin, hide] = [dye(0x3b7c74), 0xd2885e, dye(0x7a4a2c, 0.9)]
    const random = dice(5)
    trunk(s, shirt)
    sleeves(s, shirt)
    forearms(s, skin)
    trousers(s, dye(0x7d6547))
    boots(s, dye(0x3c2820, 0.7))
    // Leather on the legs, for who rides and is kicked.
    apron(s, hide, { low: 0.5, wide: 0.4, deep: 0.33, half: 1.15, split: 0.045, torn: 0.05, folds: 0.016 })
    bib(s, hide, [[-0.186, 1.45], [-0.08, 1.45], [-0.05, 1.3], [-0.045, 1.05], [-0.2, 1.05], [-0.205, 1.33]], { thick: 0.03 })
    bib(s, hide, [[0.186, 1.45], [0.08, 1.45], [0.05, 1.3], [0.045, 1.05], [0.2, 1.05], [0.205, 1.33]], { thick: 0.03 })
    bib(s, hide, [[-0.18, 1.48], [0.18, 1.48], [0.21, 1.36], [0.2, 1.05], [-0.2, 1.05], [-0.21, 1.36]], { back: true, thick: 0.03 })
    straps(s, hide, { x: 0.13, wide: 0.056, front: 1.38, back: 1.42, off: 0.027 })
    neckline(s, dye(0x2f655e))
    belt(s, { sash: dye(0x6a2c22) })
    // A rope for the horses.
    hung(s, 1.45, (at) => {
      cast(s, 'cloth', blend(0.006, coil(0.115, 0.021), (x, y, z) => coil(0.1, 0.02, 22)(x - 0.012, y + 0.012, z - 0.032)), [0.16, 0.16, 0.06], undefined, 0.0062, ROPE, on(at, [0, -0.13, 0.0], [0, 0.18, 1]))
      cast(s, 'leather', box([0, 0, 0], [0.024, 0.05, 0.045], 0.014), [0.035, 0.06, 0.06], undefined, 0.006, dye(0x4c2a1a), on(at, [0, -0.02, 0]))
    }, { out: 0.075 })
    head(s, { skin, eyes: 0x4a7088, hair: { style: 'short', tones: RED }, beard: { long: 0.15, tones: RED } })
    hat(s, straw(), { brim: 0.31, crown: [0.137, 0.118, 0.148], dent: 0.018, droop: 0.035, wave: 0.03, torn: 0.14, lean: [0.07, 1, -0.16], band: dye(0x8c3a24, 0.6) })
    s.follow(['head'], () => tress(s, [[0.02, -0.052, 0.112], [0.06, -0.062, 0.16], [0.095, -0.05, 0.225]], 0.013, { tones: [hex(0x8a6a30), hex(0xc99a48), hex(0xe8c878)], out: [0, 1, 0], groove: 0, rows: 7, at: FACE }))

    held(s, 'R', (at) => {
      const foot = -s.grasp.R.world[1] + 0.02
      cast(s, 'wood', (x, y, z) => seg([-0.02, foot, 0], [0.02, 0.62, 0], 0.02, 0.022)(x, y, z) - 0.003 * sin(y * 31 + 2 * sin(y * 9)), [-0.055, foot - 0.03, -0.04], [0.055, 0.64, 0.04], 0.0064, wooden(0x8a5a34), at)
      const tines = [-1, 0, 1].map((x) => rod(x ? [[0.02, 0.64, 0], [0.02 + x * 0.09, 0.66, 0], [0.02 + x * 0.115, 0.76, 0.015], [0.02 + x * 0.105, 0.99, 0.05]] : [[0.02, 0.6, 0], [0.02, 0.8, 0.012], [0.02, 1.03, 0.055]], 0.0155, 0.009))
      cast(s, 'metal', blend(0.008, ...tines, seg([0.018, 0.56, 0], [0.02, 0.65, 0], 0.029, 0.024)), [-0.13, 0.52, -0.045], [0.17, 1.05, 0.085], 0.0054, IRON, at)
      cast(s, 'cloth', (x, y, z) => egg([0.02, 0.85, 0.02], [0.175, 0.1, 0.13])(x, y, z) - 0.03 * (noise(x * 24, y * 24, z * 24) - 0.5), [-0.19, 0.71, -0.15], [0.23, 0.99, 0.19], 0.0078, dye(0xb08236, 1), at)
      hay(s, on(at, [0.02, 0.85, 0.02]), [0.17, 0.1, 0.13], 60, 0.2, hex(0xc8993f), { random })
    })
  },
}
const RED = [hex(0x5a2010), hex(0xa8481c), hex(0xe08a48)]

// ---------------------------------------------------------------- the repairer

const RUST = 0xa4532a

/** Martino, who repairs: bald, with great moustaches, goggles, a wrench as long as an arm and a wheel on his back. */
export const REPAIRER = {
  stance: APART,
  shape: both(mild(0.7), stout(0.7), broad(0.02)),
  sculpt(s) {
    const [shirt, skin, overalls] = [dye(0xc2b59c), 0x8a5638, dye(RUST, 0.55)]
    trunk(s, shirt)
    neckline(s, dye(0xa39478))
    sleeves(s, shirt)
    forearms(s, skin, dye(0x5a3a28, 0.8))
    bracers(s, dye(0x5a3a28, 0.8), { from: 0.72, to: 1.02 })
    trousers(s, overalls)
    boots(s)
    bib(s, overalls, [[-0.12, 1.33], [0.12, 1.33], [0.17, 1.17], [0.21, 1.02], [-0.21, 1.02], [-0.17, 1.17]], { matter: 'cloth' })
    bib(s, overalls, [[-0.13, 1.24], [0.13, 1.24], [0.21, 1.02], [-0.21, 1.02]], { matter: 'cloth', back: true })
    bib(s, dye(0x8a4422, 0.6), [[-0.07, 1.27], [0.07, 1.27], [0.066, 1.15], [0, 1.13], [-0.066, 1.15]], { matter: 'cloth', off: 0.044, thick: 0.03 })
    straps(s, overalls, { x: 0.112, wide: 0.026, front: 1.29, back: 1.2, matter: 'cloth', off: 0.036 })
    belt(s, { sash: overalls })
    s.follow(['chest'], () => {
      for (const x of [-0.108, 0.108]) stud(s, { o: [x, 1.31, 0.158], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0.1, 1] }, 0.022)
    })
    bag(s, -1.75, dye(0x6a4028, 0.9), { wide: 0.07, tall: 0.085, deep: 0.045, y: 0.93, flap: dye(0x8a5a34, 0.9) })
    // Tools that look out of a pocket.
    hung(s, 1.6, (at) => {
      cast(s, 'leather', box([0, -0.05, 0], [0.07, 0.07, 0.03], 0.018), [0.08, 0.135, 0.045], undefined, 0.0064, dye(0x6a4028, 0.9), at)
      for (const [x, tall, paint, matter] of [[-0.04, 0.115, wooden(0x9a3c20), 'wood'], [0.002, 0.085, IRON, 'metal'], [0.042, 0.13, wooden(0xb08040), 'wood']]) {
        cast(s, matter, seg([x, 0, 0], [x, tall, 0], 0.013, 0.018), [x - 0.026, -0.01, -0.026], [x + 0.026, tall + 0.03, 0.026], 0.0056, paint, at)
      }
    }, { out: 0.045 })
    // The wheel of an engine.
    s.follow(['chest'], () => {
      const at = on({ o: [0.0, 1.24, -0.235], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }, [0, 0, 0], [0, 0.16, 1], [0.12, 1, 0])
      const wheel = (x, y, z) => {
        const [r, a] = [hypot(x, y), atan2(y, x)]
        const tooth = 0.205 + 0.03 * clamp(cos(a * 10) * 2.4, -1, 1)
        const spoke = abs((((a / (PI / 2.5)) % 1) + 1) % 1 - 0.5) * (PI / 2.5) * r
        // Between the rim and the hub only five spokes.
        const hole = min(0.158 - r, r - 0.068, 0.023 - ((PI / 5) * r - spoke) > 0 ? -1 : (PI / 5) * r - spoke - 0.023)
        return max(max(r - tooth, abs(z) - 0.028), hole) * 0.8
      }
      cast(s, 'metal', wheel, [0.245, 0.245, 0.04], undefined, 0.0066, inlaid(BRONZE, DARK_IRON, (x, y) => hypot(x, y) - 0.068), at)
      cast(s, 'metal', (x, y, z) => max(hypot(x, y) - 0.045, abs(z + 0.02) - 0.03), [0.055, 0.055, 0.06], undefined, 0.006, DARK_IRON, at)
    })
    head(s, { skin, age: 0.5, eyes: 0x5a4028 })
    s.follow(['head'], () => {
      const tones = HAIRS.black
      for (const x of [-1, 1]) {
        tress(s, [[x * 0.002, -0.022, 0.108], [x * 0.036, -0.032, 0.112], [x * 0.08, -0.03, 0.09], [x * 0.115, 0.004, 0.07], [x * 0.108, 0.03, 0.066]], 0.02, { tones, out: [x * 0.3, 0.5, 1], thick: 0.9, root: 0.7, peak: 0.35, rows: 14, at: FACE })
      }
      goggles(s)
    })

    held(s, 'R', (_, stick) => {
      const at = on(stick, [0, 0, 0], [0, 1, 0], [0, 0, 1])
      const grip = blend(0.012, seg([0, -0.2, 0], [0, 0.38, 0], 0.024, 0.026), box([0, 0.17, 0], [0.034, 0.17, 0.02], 0.012))
      const jaws = cut([[-0.05, 0.34], [0.05, 0.34], [0.125, 0.42], [0.135, 0.55], [0.07, 0.63], [0.045, 0.6], [0.058, 0.5], [0, 0.46], [-0.058, 0.5], [-0.045, 0.6], [-0.07, 0.63], [-0.135, 0.55], [-0.125, 0.42]], 0.036, 0.016)
      const loop = carve(0.01, (x, y, z) => max(hypot(x, y + 0.23) - 0.052, abs(z) - 0.026), (x, y) => hypot(x, y + 0.23) - 0.024)
      cast(s, 'metal', blend(0.012, grip, jaws, loop), [-0.15, -0.3, -0.05], [0.15, 0.65, 0.05], 0.0066, inlaid(IRON, BRONZE, (x, y) => max(abs(y - 0.33) - 0.026, abs(x) - 0.09)), at)
    })
  },
}

/** Pushed up on the forehead: two brass cups and a strap around the head. */
function goggles(s) {
  const level = (y, z) => y - 0.086 - 0.34 * z
  cast(s, 'leather', (x, y, z) => max(abs(SKULL(x, y - 0.005, z) - 0.006) - 0.009, abs(level(y, z)) - 0.015), [-0.1, 0.02, -0.14], [0.1, 0.16, 0.1], 0.0058, dye(0x3c241a), HEAD)
  for (const x of [-1, 1]) {
    const at = on(HEAD, [x * 0.041, 0.113, 0.074], [x * 0.3, 0.42, 1])
    const cup = polygon([[0.045, -0.022], [0.048, 0.012], [0.043, 0.028], [0.029, 0.028], [0.029, -0.022]])
    cast(s, 'metal', (a, b, c) => cup(hypot(a, b), c), [-0.055, -0.055, -0.03], [0.055, 0.055, 0.036], 0.0056, BRONZE, at)
    s.dome('glow', on(at, [0, 0, 0.014]), 0.031, 0.013, (r) => mix(hex(0xbff6ff), hex(0x3aa6b8), smooth(0.2, 1, r)), { sides: 10, rows: 3 })
  }
}
