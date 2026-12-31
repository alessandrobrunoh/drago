/** Who knows old things: the giver of presents, the guide of the dead, the seller of runes and the one of stone. */
import { FACE } from '../hero-head.js'
import { C, add, blend, box, carve, clamp, dice, egg, hex, melt, mix, mul, noise, seg, smooth, unit } from '../sculpt.js'
import {
  BRONZE, DARK_IRON, HEAD, IRON, ROPE, apron, bag, band, bosom, cast, coil, cut, full, glowing, glyph, hat, held, hung, hypot, longBeard,
  mild, neckline, on, pearl, rod, span, stole, stood, tress, turnedOn, wooden,
} from './folk-kit.js'
import {
  APART, HAIRS, STRAIGHT, belt, boots, both, broad, cape, dye, gown, hands, head, hood, longSleeves, mantle, sash, slight, trunk, woman,
} from './person.js'

const { PI, abs, atan2, cos, max, min, sin } = Math
const UPRIGHT = { o: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }

// ---------------------------------------------------------------- the giver

/** Oreste, who asks for nothing: a white beard down to the belt, a tall tired hat, and a chest with a bow. */
export const GIVER = {
  stance: STRAIGHT,
  shape: both(mild(0.8), slight(0.4)),
  sculpt(s) {
    const [robe, teal, copper, skin] = [dye(0x84735c, 0.6), dye(0x3e665a, 0.5), dye(0x9a5a2c, 0.6), 0xd99a7a]
    const bell = { low: 0.08, wide: 0.34, deep: 0.31 }
    trunk(s, robe)
    longSleeves(s, robe, { wide: 0.065, end: 0.92, hem: copper })
    hands(s, skin, 'skin')
    gown(s, robe, { ...bell, pleats: 8, depth: 0.034, hem: copper, hemHigh: 0.05 })
    boots(s, dye(0x4a3024, 0.8))
    stole(s, teal, copper, { over: bell, low: 0.24, half: 0.3 })
    full(s, robe)
    sash(s, teal, { low: 0.98, high: 1.06, off: 0.03 })
    s.follow(['hips', 'spine'], () => cast(s, 'cloth', (x, y, z) => coil(1, 0.115, 34)(x / 0.215, z / 0.17, (y - 1.02) / 0.17) * 0.17, [-0.27, 0.98, -0.23], [0.27, 1.06, 0.23], 0.0062, ROPE))
    bag(s, -1.3, dye(0x7a4a2c, 0.9), { wide: 0.055, tall: 0.06, y: 0.93 })
    mantle(s, teal, { low: 1.22, wide: 0.31, deep: 0.21, pleats: 8, depth: 0.022, hem: copper, hemHigh: 0.03 })
    head(s, { skin, age: 1, eyes: 0x5a7a8a, hair: { style: 'long', tones: HAIRS.white }, beard: { long: 0, tones: HAIRS.white } })
    longBeard(s, HAIRS.white, [[0, 1.62, 0.1, 0.055], [0, 1.52, 0.15, 0.08], [0, 1.38, 0.185, 0.088], [0, 1.22, 0.2, 0.07], [0.012, 1.07, 0.205, 0.035]])
    s.follow(['head'], () => {
      // Brows as thick as moustaches.
      for (const x of [-1, 1]) tress(s, [[x * 0.012, 0.052, 0.112], [x * 0.045, 0.066, 0.108], [x * 0.085, 0.058, 0.078]], 0.0125, { tones: HAIRS.white, out: [x * 0.2, 0.5, 1], thick: 0.8, rows: 8, groove: 0, at: FACE })
    })
    hat(s, teal, {
      brim: 0.27, crown: [0.138, 0.12, 0.11], droop: 0.02, wave: 0.028, dent: 0, lean: [0.02, 1, -0.2], band: copper,
      tip: [[0, 0.05, 0, 0.115], [0.005, 0.17, -0.02, 0.072], [0.025, 0.27, -0.07, 0.05], [0.075, 0.32, -0.15, 0.034], [0.12, 0.29, -0.22, 0.018]],
    })

    held(s, 'R', (fist) => {
      const middle = mul(span(s), 0.5)
      const at = on(fist, add(middle, [0, -0.02, 0.05]))
      const [w, h, d] = [middle[0] - 0.045, 0.1, 0.125]
      const wood = wooden(0x8a4a2a, 0)
      const boards = (x, y, z) => box([0, 0, 0], [w, h, d], 0.018)(x, y, z) + 0.006 * smooth(0.008, 0, abs(((((y + 0.1) / 0.067) % 1) + 1) % 1 - 0.5) * 0.067)
      cast(s, 'wood', boards, [w + 0.015, h + 0.015, d + 0.015], undefined, 0.0068, wood, at)
      cast(s, 'wood', (x, y, z) => box([0, h + 0.022, 0], [w + 0.014, 0.03, d + 0.014], 0.018)(x, y, z), [-w - 0.03, h - 0.02, -d - 0.03], [w + 0.03, h + 0.066, d + 0.03], 0.0068, wooden(0x9c5630, 0), at)
      // Gold ribbon, crossed on the lid, with a large bow.
      const gold = dye(0xd9a236, 0.6)
      // Wider around the lid than around the box under it.
      const wrapped = (x, y, z) => {
        const lid = 0.014 * smooth(h - 0.02, h - 0.006, y)
        return box([0, 0.016, 0], [w + 0.004 + lid, h + 0.042, d + 0.004 + lid], 0.018)(x, y, z)
      }
      cast(s, 'cloth', (x, y, z) => max(abs(wrapped(x, y, z)) - 0.0095, min(abs(x), abs(z)) - 0.028), [-w - 0.035, -h - 0.04, -d - 0.035], [w + 0.035, h + 0.075, d + 0.035], 0.0066, gold, at)
      for (const x of [-1, 1]) {
        const loop = on(at, [x * 0.058, h + 0.098, 0.004], [0, -0.25, 1], [x * 0.55, 1, 0])
        cast(s, 'cloth', (a, b, c) => max(abs(egg([0, 0, 0], [0.062, 0.05, 0.4])(a, b, c)) - 0.0115, abs(c) - 0.03 - 0.12 * max(0, x * a)), [-0.08, -0.07, -0.05], [0.08, 0.07, 0.05], 0.0058, gold, loop)
        tress(s, [[x * 0.01, h + 0.07, 0.03], [x * 0.05, h + 0.075, 0.09], [x * 0.075, h + 0.02, d + 0.035], [x * 0.09, -0.02, d + 0.04]], 0.024, { tones: [hex(0x7a4c14), hex(0xd9a236), hex(0xffe08a)], out: [0, 0.6, 1], thick: 0.3, root: 0.6, peak: 0.8, groove: 0, rows: 12, at })
        // Bars of iron at the ends, for the hands.
        const bar = [x * middle[0], 0.02, -0.05]
        cast(s, 'metal', blend(0.008, rod([[x * (w - 0.01), 0.1, -0.04], add(bar, [0, 0.085, 0]), bar, add(bar, [0, -0.08, 0]), [x * (w - 0.01), -0.07, -0.04]], 0.0165)), [min(x * w, x * middle[0]) - 0.045, -0.1, -0.09], [max(x * w, x * middle[0]) + 0.045, 0.14, 0.0], 0.006, DARK_IRON, at)
      }
      cast(s, 'cloth', egg([0, h + 0.075, 0.008], [0.028, 0.026, 0.03]), [-0.04, h + 0.035, -0.035], [0.04, h + 0.115, 0.05], 0.0058, gold, at)
    })
  },
}

// ---------------------------------------------------------------- the guide

const GHOST = 0x7dffd8

/** Caronte, who brings into the dungeons: a skull in a hood, a robe in rags, an oar and a lantern of cold light. */
export const GUIDE = {
  stance: STRAIGHT,
  shape: slight(0.3),
  sculpt(s) {
    const [robe, dark, trim] = [dye(0x37304a, 0.55), dye(0x241f30, 0.55), dye(0x6a5a78, 0.5)]
    trunk(s, robe)
    longSleeves(s, robe, { wide: 0.085, end: 0.9, hem: trim })
    hands(s, 0xcdbf9e, 'skin')
    const bell = { low: 0.05, wide: 0.36, deep: 0.33 }
    gown(s, robe, { ...bell, pleats: 11, depth: 0.036, hem: trim, hemHigh: 0.05 })
    stole(s, dark, trim, { over: bell, low: 0.2, half: 0.3 })
    signs(s, bell, [0.78, 0.6, 0.42], glowing(GHOST), 'glow')
    cape(s, dark, { top: 1.44, low: 0.1, wide: [0.2, 0.42], folds: 5, depth: 0.042, torn: 0.14 })
    full(s, robe)
    s.follow(['hips', 'spine'], () => cast(s, 'metal', (x, y, z) => coil(1, 0.125, 24)(x / 0.194, z / 0.15, (y - 1.03) / 0.15) * 0.15, [-0.25, 0.99, -0.21], [0.25, 1.07, 0.21], 0.0062, DARK_IRON))
    // The coins that he is paid with hang on a chain.
    hung(s, 0.7, (at) => {
      cast(s, 'metal', rod([[0, 0.02, 0], [0.01, -0.1, 0.01], [0, -0.22, 0]], 0.011), [-0.03, -0.25, -0.03], [0.04, 0.04, 0.04], 0.0052, DARK_IRON, at)
      for (const [x, y] of [[0.0, -0.24], [0.022, -0.17], [-0.018, -0.12]]) s.dome('metal', on(at, [x, y, 0.012]), 0.03, 0.01, (r) => mix(C.brassLight, C.brassDark, r), { sides: 8, rows: 2 })
    }, { out: 0.05 })
    skull(s)
    hood(s, robe, { deep: 0.035, tail: 0.17, low: 1.27, lining: dye(0x0f0c14) })

    held(s, 'L', (at) => {
      const foot = -s.grasp.L.world[1] + 0.02
      const wood = wooden(0x5e4a3e)
      cast(s, 'wood', (x, y, z) => seg([0, foot, 0], [0, 0.72, 0], 0.021, 0.023)(x, y, z) - 0.003 * sin(y * 27 + 2 * sin(y * 8)), [-0.04, foot - 0.03, -0.04], [0.04, 0.75, 0.04], 0.0066, wood, at)
      const blade = [[-0.03, 0.6], [0.03, 0.6], [0.085, 0.72], [0.115, 0.95], [0.1, 1.08], [0.045, 1.13], [0.0, 1.1], [-0.03, 1.14], [-0.1, 1.07], [-0.115, 0.93], [-0.085, 0.72]]
      cast(s, 'wood', (x, y, z) => blend(0.02, cut(blade, 0.02, 0.012), seg([0, 0.6, 0], [0, 1.02, 0], 0.03, 0.02))(x, y, z) + 0.006 * smooth(0.006, 0, abs(abs(x) - 0.055 - 0.02 * sin(y * 9))), [-0.13, 0.56, -0.045], [0.13, 1.16, 0.045], 0.0068, wood, at)
      cast(s, 'metal', (x, y, z) => max(hypot(x, z) - 0.036, abs(y - 0.63) - 0.03), [-0.05, 0.59, -0.05], [0.05, 0.67, 0.05], 0.006, DARK_IRON, at)
      cast(s, 'cloth', (x, y, z) => hypot(x, z) - 0.03 - 0.004 * sin(y * 210) + max(0, abs(y) - 0.13) * 3, [-0.045, -0.15, -0.045], [0.045, 0.15, 0.045], 0.006, dye(0x6a5a48, 0.8), at)
    })
    held(s, 'R', (at) => lantern(s, on(at, [0, 0, 0]), GHOST))
  },
}

/** Runes one over the other on the stole of a robe, at some heights. */
function signs(s, { low, deep }, heights, paint, matter, size = 0.05) {
  s.follow(['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'], () => heights.forEach((y, i) => {
    const far = 0.14 + (deep - 0.14) * ((1.02 - y) / (1.02 - low)) ** 1.25
    glyph(s, on(UPRIGHT, [0, y, far + 0.043], [0, 0.22, 1]), i + 1, size, paint, matter, { deep: 0.012 })
  }))
}

/** It hangs under the fist from its ring. */
function lantern(s, at, light) {
  cast(s, 'metal', blend(0.006, rod([[0.075, -0.13, 0], [0.085, -0.05, 0], [0.045, 0, 0], [-0.045, 0, 0], [-0.085, -0.05, 0], [-0.075, -0.13, 0]], 0.0145)), [-0.11, -0.16, -0.025], [0.11, 0.025, 0.025], 0.0055, DARK_IRON, at)
  const roof = turnedOn([[0.075, -0.212], [0.132, -0.216], [0.134, -0.192], [0.07, -0.135], [0.036, -0.112], [0.04, -0.094], [0.014, -0.076]])
  const foot = turnedOn([[0.07, -0.48], [0.122, -0.472], [0.124, -0.425], [0.085, -0.4]])
  const bars = (x, y, z) => {
    const [r, a] = [hypot(x, z), atan2(x, z)]
    const near = ((a / (PI / 3)) % 1 + 1) % 1 - 0.5
    return max(hypot(r - 0.098, near * (PI / 3) * r) - 0.0145, abs(y + 0.3) - 0.12)
  }
  cast(s, 'metal', blend(0.006, roof, foot, bars), [-0.15, -0.495, -0.15], [0.15, -0.06, 0.15], 0.0064, BRONZE, at)
  s.dome('glow', on(at, [0, -0.415, 0], [0, 1, 0], [0, 0, 1]), 0.076, 0.215, (r) => mix(hex(light), hex(0xf0fff8), smooth(0.9, 0.2, r) * 0.8), { sides: 10, rows: 6 })
}

/** In place of a face. */
function skull(s) {
  const bone = (p, n) => mix(hex(0x8a7658), hex(0xe4d8b8), clamp(0.45 + 0.4 * n[1] + 0.4 * (noise(p[0] * 45, p[1] * 45, p[2] * 45) - 0.3)))
  s.follow(['head'], () => {
    const both = (field) => (x, y, z) => field(abs(x), y, z)
    const mass = blend(0.022, egg([0, 0.05, -0.012], [0.086, 0.098, 0.108]), both(egg([0.052, -0.004, 0.062], [0.026, 0.018, 0.03])), both(seg([0.0, 0.052, 0.092], [0.055, 0.056, 0.076], 0.014)),
      box([0, -0.036, 0.062], [0.04, 0.03, 0.034], 0.022), egg([0, -0.09, 0.05], [0.05, 0.024, 0.042]), both(seg([0.056, -0.03, 0.01], [0.044, -0.086, 0.04], 0.015)))
    const field = carve(0.007, mass, both(egg([0.036, 0.026, 0.1], [0.0255, 0.024, 0.042])), both(seg([0.004, -0.004, 0.11], [0.011, -0.022, 0.108], 0.009)),
      (x, y, z) => max(abs(y + 0.063 - 3 * x * x) - 0.0045, 0.06 - z), both((x, y, z) => max(abs(((x / 0.0165) % 1) - 0.5) * 0.0165 - 0.003, abs(y + 0.062) - 0.02, 0.075 - z)))
    cast(s, 'stone', field, [-0.1, -0.125, -0.12], [0.1, 0.155, 0.13], [0.0056][0], (p, n) => (p[2] > 0 && hypot(abs(p[0]) - 0.036, p[1] - 0.026) < 0.021 ? hex(0x100c12) : bone(p, n)), FACE)
    for (const x of [-1, 1]) s.dome('glow', on(FACE, [x * 0.036, 0.026, 0.073], [x * 0.1, 0.05, 1]), 0.0125, 0.012, (r) => mix(C.white, hex(GHOST), smooth(0.1, 0.8, r)), { sides: 8, rows: 3 })
  })
}

// ---------------------------------------------------------------- the seller of runes

const ROSE = 0xb8567a
const LIGHTS = [0xff8a2a, 0xffc45e, 0x9af06a, 0xc78aff]

/** Agata, who sells runes: a great turban, a robe with signs of gold, and stones that shine around her. */
export const RUNE_MERCHANT = {
  stance: STRAIGHT,
  shape: both(mild(0.8), bosom(0.7), woman(1)),
  sculpt(s) {
    const [robe, rose, gold, skin] = [dye(0x4e2f66, 0.55), dye(ROSE, 0.5), dye(0xc08a34, 0.7), 0x7c4a30]
    const bell = { low: 0.07, wide: 0.34, deep: 0.31 }
    trunk(s, robe)
    longSleeves(s, robe, { wide: 0.075, end: 0.88, hem: gold, hemMatter: 'metal' })
    hands(s, skin, 'skin')
    gown(s, robe, { ...bell, pleats: 9, hem: gold, hemMatter: 'metal', hemHigh: 0.045 })
    boots(s, dye(0x6a3a4a, 0.6))
    // Signs of gold all around, above the hem.
    s.follow(['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'], () => {
      for (let i = 0; i < 11; i++) {
        const a = (i / 11) * PI * 2 + 0.28
        const t = (1.02 - 0.27) / 0.95
        const [w, d] = [0.182 + (bell.wide - 0.182) * t ** 1.25, 0.135 + (bell.deep - 0.135) * t ** 1.25]
        const n = [sin(a) / w, 0, cos(a) / d]
        const far = 1 / hypot(n[0], n[2])
        if (abs(atan2(n[0], n[2])) < 0.42) continue
        glyph(s, on(UPRIGHT, [sin(a) * far * 1.045, 0.27, cos(a) * far * 1.045], unit([n[0], 0.7, n[2]])), i, 0.05, gold, 'metal', { deep: 0.012 })
      }
    })
    stole(s, rose, gold, { over: bell, low: 0.2, half: 0.3, matter: 'metal' })
    signs(s, bell, [0.76, 0.58, 0.4], gold, 'metal')
    full(s, robe)
    sash(s, gold, { low: 0.985, high: 1.06, off: 0.03, matter: 'metal' })
    s.follow(['hips'], () => s.dome('glow', on(UPRIGHT, [0, 1.022, 0.166]), 0.03, 0.02, (r) => mix(C.white, hex(LIGHTS[3]), smooth(0, 0.7, r)), { sides: 8, rows: 3, tall: 1.2 }))
    mantle(s, rose, { low: 1.2, wide: 0.31, deep: 0.21, pleats: 11, depth: 0.03, point: 0.05, hem: gold, hemMatter: 'metal', hemHigh: 0.022 })
    // A necklace of beads.
    s.follow(['chest'], () => {
      for (let i = -4; i <= 4; i++) {
        const a = i * 0.2
        pearl(s, i % 2 ? 'metal' : 'stone', on(UPRIGHT, [sin(a) * 0.165, 1.43 - 0.08 * cos(a * 1.4), 0.03 + 0.16 * cos(a)]), i ? 0.023 : 0.034, i % 2 ? gold : dye(0x3a8a78), { sides: 7, rows: 4 })
      }
    })
    neckline(s, gold, { wide: 0.084, deep: 0.086, y: 1.548, thick: 0.014, lean: 0.12, matter: 'metal' })
    head(s, { skin, soft: 0.2, eyes: 0xa070d0 })
    turban(s, rose, gold)
    for (const x of [-1, 1]) s.follow(['head'], () => {
      cast(s, 'metal', (a, b, c) => hypot(hypot(a, b) - 0.026, c) - 0.0085, [-0.04, -0.04, -0.013], [0.04, 0.04, 0.013], 0.0048, gold, on(HEAD, [x * 0.094, -0.062, 0.0], [1, 0, 0.35 * x]))
    })
    // They turn slowly in the air behind her: the bone of the cape sways them.
    LIGHTS.forEach((light, i) => s.follow(['cape.1'], () => {
      const a = [-2.1, -2.75, 2.75, 2.1][i]
      runeStone(s, on(UPRIGHT, [sin(a) * 0.52, [1.42, 1.72, 1.78, 1.48][i], cos(a) * 0.36], [sin(a) * 0.35, 0.5, 1], [sin(a) * 0.25, 1, 0]), i, light)
    }))

    held(s, 'R', (at) => {
      // A sceptre with claws that hold a stone.
      cast(s, 'metal', blend(0.008, seg([0, -0.17, 0], [0, 0.13, 0], 0.0175), egg([0, -0.18, 0], [0.028, 0.03, 0.028]), egg([0, 0.1, 0], [0.034, 0.018, 0.034]),
        ...[-1, 1].map((x) => rod([[0, 0.12, 0], [x * 0.075, 0.15, 0], [x * 0.095, 0.24, 0], [x * 0.062, 0.31, 0]], 0.0155, 0.009))), [-0.12, -0.22, -0.045], [0.12, 0.33, 0.045], 0.0055, gold, at)
      runeStone(s, on(at, [0, 0.245, 0]), 4, LIGHTS[3], 0.82)
    })
    held(s, 'L', (at) => {
      // The purse where the stones are kept.
      cast(s, 'leather', (x, y, z) => blend(0.03, egg([0, -0.15, 0], [0.085, 0.085, 0.075]), seg([0, -0.09, 0], [0, 0.03, 0], 0.04, 0.02), seg([0, 0.03, 0], [0, 0.075, 0], 0.02, 0.046))(x, y, z) - 0.006 * sin(atan2(x, z) * 7 + 2 * sin(y * 18)), [-0.1, -0.25, -0.09], [0.1, 0.1, 0.09], 0.0064, dye(0x7a4a5a, 0.8), at)
      for (const [x, z, light] of [[-0.016, 0.012, LIGHTS[0]], [0.018, 0.0, LIGHTS[2]], [-0.002, -0.02, LIGHTS[1]]]) s.dome('glow', on(at, [x, 0.075, z], [x * 6, 1, z * 6], [0, 0, 1]), 0.02, 0.04, (r) => mix(mix(hex(light), C.white, 0.5), hex(light), r), { sides: 6, rows: 3 })
    })
  },
}

/** A tablet with one sign that shines. */
function runeStone(s, at, kind, light, size = 1) {
  const shape = [[-0.055, -0.095], [0.05, -0.1], [0.075, -0.01], [0.05, 0.085], [-0.01, 0.112], [-0.066, 0.07], [-0.078, -0.02]].map((p) => p.map((v) => v * size))
  const slab = cut(shape, 0.026 * size, 0.014)
  cast(s, 'stone', (x, y, z) => slab(x, y, z) - 0.008 * (noise(x * 30 + kind * 7, y * 30, z * 30) - 0.5), [-0.1 * size, -0.12 * size, -0.05], [0.1 * size, 0.13 * size, 0.05], 0.0066, dye(0x4a4258, 0.9), at)
  for (const z of [1, -1]) glyph(s, on(at, [0, 0, z * 0.03 * size], [0, 0, z]), kind, 0.058 * size, glowing(light), 'glow', { wide: 0.0115 * size, deep: 0.007 })
}

/** Turns of cloth, one over the other, around a tall middle, with a jewel in front. */
function turban(s, cloth, gold) {
  s.follow(['head'], () => {
    cast(s, 'cloth', blend(0.01, egg([0, 0.15, -0.045], [0.116, 0.13, 0.12]), egg([0, 0.29, -0.055], [0.05, 0.045, 0.05])),
      [-0.14, 0.0, -0.18], [0.14, 0.35, 0.09], 0.0072, (p, n) => mul(cloth(p, n), 0.6), HEAD)
    // Bands around it, that lean to one side and to the other: each crosses that below, dark at its borders.
    for (const [middle, side, back, size, section] of [
      [[0.1, -0.035], 0.3, 0.26, [0.118, 0.126], [0.036, 0.03]],
      [[0.112, -0.035], -0.3, 0.24, [0.122, 0.13], [0.034, 0.032]],
      [[0.168, -0.045], 0.28, 0.12, [0.128, 0.133], [0.038, 0.034]],
      [[0.186, -0.045], -0.3, 0.1, [0.126, 0.13], [0.037, 0.034]],
      [[0.24, -0.05], 0.16, 0.06, [0.094, 0.098], [0.036, 0.034]],
      [[0.278, -0.055], -0.14, 0.04, [0.056, 0.058], [0.03, 0.03]],
    ]) band(s, 'cloth', HEAD, middle, size, section, cloth, { side, back, turn: side * 9 })
    const at = on(HEAD, [0, 0.16, 0.13], [0, 0.2, 1])
    cast(s, 'metal', (x, y, z) => max(abs(egg([0, 0, 0], [0.036, 0.046, 0.4])(x, y, z)) - 0.0095, abs(z) - 0.014), [-0.055, -0.065, -0.02], [0.055, 0.065, 0.02], 0.0052, gold, at)
    s.dome('glow', at, 0.031, 0.024, (r) => mix(C.white, hex(LIGHTS[3]), smooth(0, 0.7, r)), { sides: 8, rows: 3, tall: 1.3 })
    // The end of the cloth falls on the shoulder.
    tress(s, [[-0.09, 0.12, -0.12], [-0.13, 0.03, -0.14], [-0.14, -0.1, -0.12], [-0.15, -0.24, -0.1]], 0.042, { tones: [mul(hex(ROSE), 0.45), hex(ROSE), hex(0xe89ab0)], out: [-0.6, 0.2, -0.6], thick: 0.4, root: 0.6, peak: 0.7, rows: 14 })
    pearl(s, 'metal', on(HEAD, [0, 0.335, -0.056]), 0.02, gold, { sides: 8, rows: 5 })
  })
}

// ---------------------------------------------------------------- the one of stone

const AMBER = 0xffb03a

/** Selce, who changes the runes: a body of blocks with crystals, an apron, a chisel and a mallet. */
export const RUNE_KEEPER = {
  stance: APART,
  shape: broad(0.06),
  sculpt(s) {
    const random = dice(23)
    const moss = hex(0x5e6a34)
    const stone = (color) => {
      const paint = dye(color, 1)
      return (p, n) => mix(paint(p, n), moss, 0.75 * smooth(0.55, 0.9, n[1]) * smooth(0.42, 0.62, noise(p[0] * 13, p[1] * 13, p[2] * 13)) * smooth(1.1, 1.3, p[1]))
    }
    const [pale, dark] = [stone(0x8f8272), stone(0x5e5450)]
    /** A block with broken corners; `turn` leans it, in the plane of x and y and in that of y and z. */
    const rock = (o, half, { lean = 0, tip = 0, paint = pale, round = 0.011, cuts = 11 } = {}) => {
      const at = on({ ...UPRIGHT, o }, [0, 0, 0], [0, sin(tip), cos(tip)], [sin(lean), cos(lean), 0])
      const planes = Array.from({ length: cuts }, () => {
        const n = unit([random(-1, 1), random(-1, 1), random(-1, 1)])
        return [...n, (abs(n[0]) * half[0] + abs(n[1]) * half[1] + abs(n[2]) * half[2]) * random(0.6, 0.8)]
      })
      const seed = random(0, 50)
      const field = (x, y, z) => {
        let d = box([0, 0, 0], half, round)(x, y, z)
        for (const [a, b, c, k] of planes) d = -melt(-d, -(x * a + y * b + z * c - k), round)
        return d - 0.007 * (noise(x * 16 + seed, y * 16, z * 16) - 0.5)
      }
      cast(s, 'stone', field, half.map((v) => v + 0.012), undefined, 0.0078, (p, n) => paint(add(o, p), n), at)
      return at
    }
    const crystal = (o, up, wide, tall) => {
      const at = stood(UPRIGHT, o, up)
      const color = (u) => mix(hex(AMBER), hex(0xfff0b0), smooth(0.1, 0.9, u))
      const ring = (y, r) => Array.from({ length: 5 }, (_, i) => add(add(add(at.o, at.y, y), at.x, cos(i * PI * 0.4) * r), at.z, sin(i * PI * 0.4) * r))
      s.loft('glow', [ring(-0.02, wide * 0.8), ring(tall * 0.62, wide), ring(tall, wide * 0.06)], (u) => mul(color(u), 0.8 + 0.25 * u))
    }
    // The dark core that the blocks are on.
    s.follow(['hips', 'spine', 'chest'], () => cast(s, 'stone', blend(0.05, egg([0, 1.28, -0.01], [0.22, 0.17, 0.13]), egg([0, 1.0, 0], [0.17, 0.16, 0.12])), [-0.25, 0.82, -0.16], [0.25, 1.48, 0.16], 0.009, dark))
    s.follow(['hips'], () => {
      rock([0, 0.945, 0], [0.19, 0.1, 0.135], { paint: dark })
    })
    s.follow(['chest'], () => {
      rock([-0.115, 1.34, 0.055], [0.125, 0.1, 0.1], { lean: 0.12 })
      rock([0.12, 1.33, 0.055], [0.125, 0.105, 0.1], { lean: -0.1 })
      rock([0, 1.33, -0.105], [0.23, 0.15, 0.1], { paint: pale, tip: -0.1 })
      rock([0.02, 1.46, -0.05], [0.16, 0.06, 0.1], { paint: dark })
      crystal([-0.09, 1.45, -0.15], [-0.25, 1, -0.6], 0.048, 0.21)
      crystal([0.05, 1.47, -0.15], [0.15, 1, -0.7], 0.056, 0.27)
      crystal([0.15, 1.41, -0.16], [0.6, 1, -0.7], 0.04, 0.16)
      glyph(s, on(UPRIGHT, [-0.125, 1.345, 0.162], [-0.1, 0.12, 1]), 0, 0.048, glowing(AMBER))
    })
    s.follow(['spine'], () => {
      rock([-0.085, 1.155, 0.055], [0.095, 0.075, 0.09], { lean: -0.1, paint: dark })
      rock([0.09, 1.15, 0.05], [0.09, 0.08, 0.09], { lean: 0.12 })
    })
    s.sides((side, name) => {
      const [arm] = s.stance.limbs.filter((limb) => limb.side === side)
      const lie = (a, b) => ({ lean: atan2(a[0] - b[0], a[1] - b[1]), tip: atan2(a[2] - b[2], a[1] - b[1]) })
      const middle = (a, b, t = 0.5) => mix(a, b, t)
      s.follow([`arm.${name}`], () => {
        rock(add(arm.shoulder, [side * 0.055, 0.035, 0]), [0.125, 0.095, 0.12], { lean: side * 0.35, cuts: 9 })
        rock(middle(arm.shoulder, arm.elbow, 0.68), [0.07, 0.1, 0.07], { ...lie(arm.shoulder, arm.elbow), paint: dark })
        crystal(add(arm.shoulder, [side * 0.07, 0.095, -0.02]), [side * 0.45, 1, -0.15], 0.044, 0.18)
        if (side > 0) crystal(add(arm.shoulder, [0.12, 0.075, 0.03]), [0.9, 1, 0.2], 0.032, 0.13)
      })
      s.follow([`forearm.${name}`], () => {
        rock(middle(arm.elbow, arm.wrist, 0.48), [0.095, 0.135, 0.095], { ...lie(arm.elbow, arm.wrist), cuts: 9 })
        rock(arm.elbow, [0.06, 0.06, 0.06], { paint: dark })
      })
      const { thigh, calf, foot } = s.stance.joints
      const flat = ([x, y, z]) => [side * x, y, z]
      // Inside the blocks, so that no light passes at the joints.
      const core = (a, b, from, to) => {
        const room = [0, 1, 2].map((i) => [min(a[i], b[i]) - from - 0.01, max(a[i], b[i]) + from + 0.01])
        cast(s, 'stone', seg(a, b, from, to), room.map(([low]) => low), room.map(([, high]) => high), 0.0095, dark)
      }
      s.follow([`thigh.${name}`], () => {
        core(flat(thigh), flat(calf), 0.078, 0.066)
        rock(middle(flat(thigh), flat(calf), 0.5), [0.1, 0.175, 0.105], { ...lie(flat(thigh), flat(calf)), paint: dark })
        rock(add(flat(calf), [0, 0.01, 0.045]), [0.075, 0.07, 0.065], {})
      })
      s.follow([`calf.${name}`], () => {
        core(flat(calf), flat(foot), 0.066, 0.062)
        rock(middle(flat(calf), flat(foot), 0.52), [0.102, 0.185, 0.102], { ...lie(flat(calf), flat(foot)), cuts: 9 })
      })
      s.follow([`foot.${name}`], () => {
        const o = flat(foot)
        const [x, z] = [side * 0.447, 0.894]
        const at = on({ ...UPRIGHT, o: [o[0] + x * 0.05, 0.062, o[2] + z * 0.05] }, [0, 0, 0], [x, 0, z])
        const heel = (a, b, c) => box([0, 0, 0], [0.1, 0.062, 0.15], 0.03)(a, b, c) + 0.35 * max(0, c - 0.02) * smooth(0, 0.06, b) - 0.007 * (noise(a * 16, b * 16, c * 16 + side) - 0.5)
        cast(s, 'stone', heel, [0.115, 0.075, 0.165], undefined, 0.0078, (p, n) => dark(add(at.o, p), n), at)
      })
    })
    hands(s, pale, 'stone')
    apron(s, dye(0xb0602a, 0.7), { matter: 'cloth', low: 0.42, wide: 0.37, deep: 0.27, half: 0.85, folds: 0.018, torn: 0.09, hem: dye(0x6a3420, 0.6), hemHigh: 0.035 })
    belt(s, { sash: dye(0xb0602a, 0.6), strap: dye(0x4a2c20, 0.9), cases: dye(0x6a4028, 0.9) })
    stoneHead(s, { rock, crystal, pale, dark })

    held(s, 'R', (_, stick) => {
      cast(s, 'wood', seg([0, 0, -0.17], [0, 0, 0.32], 0.022, 0.024), [-0.035, -0.035, -0.2], [0.035, 0.035, 0.33], 0.0064, wooden(0x6a4028, 2), stick)
      // A mallet turned from one piece, with two hoops.
      const mallet = (x, y, z) => -melt(-(hypot(x, y) - 0.1 - 0.016 * smooth(0.26, 0.5, z) - 0.004 * sin(atan2(x, y) * 9) * smooth(0.06, 0.09, hypot(x, y))), 0.125 - abs(z - 0.39), 0.014)
      cast(s, 'wood', mallet, [-0.13, -0.13, 0.2], [0.13, 0.13, 0.53], 0.0074, wooden(0xa87440, 2), stick)
      for (const z of [0.305, 0.475]) cast(s, 'metal', (x, y, c) => max(abs(hypot(x, y) - 0.111 - 0.016 * smooth(0.26, 0.5, c)) - 0.012, abs(c - z) - 0.018), [-0.145, -0.145, z - 0.03], [0.145, 0.145, z + 0.03], 0.0066, DARK_IRON, stick)
    })
    held(s, 'L', (_, stick) => {
      const at = on(stick, [0, 0, 0], [0, 1, 0], [0, 0, 1])
      cast(s, 'metal', blend(0.012, seg([0, -0.1, 0], [0, 0.1, 0], 0.022), cut([[-0.024, 0.08], [0.024, 0.08], [0.05, 0.27], [-0.05, 0.27]], 0.0145, 0.008)), [-0.065, -0.15, -0.035], [0.065, 0.29, 0.035], 0.0058, IRON, at)
      cast(s, 'metal', (x, y, z) => max(hypot(x, z) - 0.036, abs(y + 0.115) - 0.024), [-0.05, -0.15, -0.05], [0.05, -0.08, 0.05], 0.006, BRONZE, at)
    })
  },
}

/** A boulder with a heavy brow, two lights under it, and a jaw. */
function stoneHead(s, { rock, crystal, pale, dark }) {
  const o = HEAD.o
  s.follow(['neck', 'head'], () => rock([0, 1.54, -0.02], [0.095, 0.08, 0.09], { paint: dark }))
  s.follow(['head'], () => {
    rock(add(o, [0, 0.05, -0.02]), [0.13, 0.115, 0.125], { cuts: 9 })
    rock(add(o, [0, 0.075, 0.095]), [0.125, 0.03, 0.045], { tip: 0.2, cuts: 4 })
    rock(add(o, [0, -0.075, 0.055]), [0.1, 0.05, 0.085], { cuts: 6 })
    rock(add(o, [0, 0.005, 0.11]), [0.026, 0.04, 0.03], { cuts: 3, paint: pale })
    rock(add(o, [0, 0.02, 0.06]), [0.1, 0.04, 0.045], { cuts: 2, paint: dark })
    for (const x of [-1, 1]) {
      s.dome('glow', on(UPRIGHT, add(o, [x * 0.058, 0.026, 0.103]), [x * 0.2, 0, 1]), 0.021, 0.014, (r) => mix(C.white, hex(AMBER), smooth(0, 0.6, r)), { sides: 8, rows: 3, tall: 0.7 })
    }
    crystal(add(o, [-0.02, 0.12, -0.05]), [-0.1, 1, -0.45], 0.052, 0.2)
    crystal(add(o, [0.065, 0.11, -0.06]), [0.5, 1, -0.6], 0.04, 0.15)
    crystal(add(o, [-0.085, 0.1, -0.06]), [-0.65, 1, -0.5], 0.034, 0.12)
    s.now.bones = ['head']
  })
}
