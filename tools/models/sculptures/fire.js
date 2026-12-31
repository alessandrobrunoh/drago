/**
 * Fire: quick and light. A hood with a deep cowl and a mask, leather over leather with straps,
 * vials and pouches, a coat that opens in tails, one shoulder where coals burn, and a scarf
 * whose ends are on fire.
 */
import { hypot } from '../hero-body.js'
import { HEAD } from '../hero-pose.js'
import { add, around, blend, box, clamp, egg, hex, mix, mul, noise, outside, place, seg, smooth, sub, uniform, unit, worked } from '../sculpt.js'
import { bell, cloth, gathers, inFold, onShoulders, over, strip, swags, torn } from './drape.js'
import { LIGHT, METAL, battered, crystal, cut, edge, gem, piping, rivets, shine } from './forge.js'
import { APART, BONES, belt, boots, chest, dye, forearms, head, hood, ofSide, person, slight, sleeves, trousers, trunk, under, within } from './person.js'

const LEATHER = worked(hex(0x9a5a34), hex(0x4a2418), hex(0xd8965a), 22)
const DARK = worked(hex(0x5c382c), hex(0x2a181a), hex(0x96604a), 22)
const TAN = worked(hex(0xb88250), hex(0x6a4028), hex(0xe8bc84), 26)
const SHIRT = dye(0x564866)
const RAG = dye(0xc8481f, 0.6)

/** On the breast, whatever is worn under it: the shape of the jerkin. */
const body = blend(0.03, (x, y, z) => chest(x, y, z) - 0.014, egg([0, 1.1, 0.004], [0.2, 0.09, 0.15]))
const sheetOn = (off) => (x, y, z) => { const d = body(x, y, z) - off; return Math.max(d, -d - 0.03) }

/** A jerkin of leather over the shirt, laced in front, with a second layer on the breast and two straps. */
function jerkin(s) {
  s.follow(['chest', 'spine', 'hips'], () => {
    const region = (x, y, z) => Math.max(1.04 - y, y - 1.46 + (z > 0 ? 0.9 : 0.3) * Math.max(0, 0.15 - Math.abs(x)), Math.abs(x) - 0.185 - 0.2 * Math.max(0, y - 1.36),
      z > 0 ? 0.016 + 0.05 * smooth(1.25, 1.42, y) - Math.abs(x) : -1)
    const seams = (x, y, z) => body(x, y, z) + 0.006 * smooth(0.008, 0, Math.abs(Math.abs(x) - 0.1 - 0.03 * Math.sin(y * 9)))
    const grid = uniform([-0.24, 1.03, -0.19], [0.24, 1.49, 0.19], 0.0074)
    s.sculpt('leather', cut(battered(seams, 0.006), region, 0.01), grid, LEATHER)
    s.sculpt('leather', edge(seams, region, 0.022, 0.006), grid, DARK)
    // The second layer: two plates of hard leather that end in a point, darker, with a light border.
    const plate = (x, y, z) => Math.max(1.2 - y + 0.55 * Math.abs(Math.abs(x) - 0.105), y - 1.4 + 0.25 * Math.max(0, 0.16 - Math.abs(x)), Math.abs(x) - 0.182, 0.034 - Math.abs(x), z < 0 ? 0.04 - z : -1)
    s.sculpt('leather', cut(sheetOn(0.014), plate, 0.008), uniform([-0.22, 1.18, 0.02], [0.22, 1.42, 0.2], 0.0074), DARK)
    s.sculpt('leather', edge(sheetOn(0.014), plate, 0.02, 0.006), uniform([-0.22, 1.17, 0.02], [0.22, 1.43, 0.2], 0.0066), TAN)
    for (const y of [1.1, 1.155]) piping(s, 'leather', [[-0.05, y, 0.16], [0, y + 0.018, 0.172], [0.05, y + 0.035, 0.162]], 0.01, TAN, { sides: 5, rows: 4 })

    // From the left shoulder to the right hip, and a thinner one the other way.
    for (const [side, y, wide, off, paint] of [[-1, 1.215, 0.018, 0.022, TAN], [1, 1.235, 0.033, 0.03, DARK]]) {
      const across = under([0, y, 0], [side * 0.62, 0.78, 0])
      const strap = (x, yy, z) => Math.max(Math.abs(across(x, yy, z)) - wide, 1.05 - yy, Math.abs(x) - 0.19)
      s.sculpt('leather', cut(sheetOn(off), strap), uniform([-0.26, 1.02, -0.21], [0.26, 1.5, 0.22], 0.0072), paint)
    }
    const buckle = { o: [-0.115, 1.327, 0.178], x: [0.78, -0.62, 0], y: [0.62, 0.78, 0], z: [0, 0, 1] }
    s.sculpt('metal', within(buckle, (x, y, z) => Math.max(box([0, 0, 0], [0.03, 0.043, 0.012], 0.01)(x, y, z), 0.026 - Math.max(Math.abs(x) * 1.6, Math.abs(y)))), around([buckle.o], 0.06, 0.0058), METAL.bronze)
  })
  s.keep(['chest', 'spine'], () => {
    for (const [x, y] of [[-0.02, 1.25], [0.055, 1.19], [0.125, 1.135]]) {
      const at = { o: [x, y, 0.2 - Math.abs(x) * 0.36], x: [0.78, -0.62, 0], y: [0.62, 0.78, 0], z: [0, 0, 1] }
      const rings = (list) => list.map(([up, r]) => Array.from({ length: 6 }, (_, i) => outside(at, [Math.sin((i / 6) * Math.PI * 2) * r, up, Math.cos((i / 6) * Math.PI * 2) * r])))
      s.loft('glow', rings([[-0.034, 0.018], [-0.02, 0.023], [0.022, 0.023], [0.034, 0.014]]), (u, v) => shine(LIGHT.fire, 0.3 + 0.65 * Math.abs(Math.cos(v * Math.PI)) * (1 - u * 0.5)))
      s.loft('metal', rings([[0.03, 0.017], [0.046, 0.019], [0.056, 0.012], [0.057, 0.001]]), (u, v, p) => METAL.bronze(p, [0, 1, 1]))
      s.loft('metal', rings([[-0.052, 0.001], [-0.05, 0.022], [-0.032, 0.024], [-0.028, 0.02]]), (u, v, p) => METAL.bronze(p, [0, 0, 1]))
    }
  })
}

/** Bags on the belt, stuffed below and closed by a flap. */
function pouches(s) {
  s.loose(() => s.keep(['hips'], () => {
    for (const [turn, y, wide, tall, deep, paint, dark] of [[1.45, 0.94, 0.06, 0.068, 0.034, DARK, LEATHER], [0.6, 0.94, 0.045, 0.055, 0.028, LEATHER, TAN], [-0.78, 0.935, 0.056, 0.062, 0.032, DARK, LEATHER]]) {
      const n = [Math.sin(turn), 0, Math.cos(turn)]
      const at = place([n[0] * 0.258, y, n[2] * 0.212], n)
      const square = [[-1, -0.6], [-1, 0.6], [-0.7, 1], [0.7, 1], [1, 0.6], [1, -0.6], [0, -1]]
      const rings = [[1, 0.88, 0.75, 0], [0.4, 1, 0.95, 0.1], [-0.35, 1.08, 1.15, 0.25], [-0.85, 0.95, 0.95, 0.2], [-1.05, 0.6, 0.45, 0.1], [-1.06, 0.02, 0.02, 0.1]]
        .map(([up, w, d, out]) => square.map(([a, b]) => outside(at, [a * w * wide, up * tall, (b * d + out) * deep])))
      s.loft('leather', rings, (u, v, p) => mul(paint(p, n), (v > 0.2 && v < 0.6 ? 1.1 : 0.75) * (1.1 - 0.5 * u)))
      // The flap comes over the top, and gets narrow where it is closed.
      const flap = [[0.8, -0.9, 1.04], [1.12, -0.4, 1.08], [1.1, 0.75, 1.1], [0.6, 1.25, 1.1], [0.15, 1.55, 1], [-0.12, 1.6, 0.6]]
        .map(([up, d, w]) => [[-1, 0], [-0.9, 0.16], [0.9, 0.16], [1, 0]].map(([a, high]) => outside(at, [a * w * wide, (up + high * 0.5) * tall, (d + high) * deep])))
      s.loft('leather', flap, (u, v, p) => mul(dark(p, n), 0.75 + 0.4 * u))
      s.dome('metal', { ...at, o: outside(at, [0, tall * 0.08, deep * 1.7]) }, 0.0125, 0.01, () => METAL.bronze([0, 0, 0], n), { sides: 6, rows: 1 })
    }
  }))
}

/** The right shoulder: three leaves of dark leather, and coals that glow between them. */
function pauldron(s) {
  const down = unit([-0.62, -0.78, 0])
  const out = unit([-0.78, 0.62, 0])
  const spot = (along, away) => add(add([-0.245, 1.42, -0.015], down, along), out, away)
  s.follow(['shoulder.R', 'arm.R'], () => {
    for (const [along, r, high] of [[0.1, 0.108, 0.0], [0.045, 0.128, 0.008], [-0.012, 0.145, 0.018]]) {
      const at = place(spot(along, high), [0, 0, 1], out)
      const field = within(at, (x, y, z) => egg([0, 0, 0], [r * 0.9, r * 0.92, r])(x, y, z) - 0.01 * Math.max(0, 1 - Math.abs(z) / 0.03))
      const by = under(spot(along + 0.056, 0), add(down, out, -0.2))
      s.sculpt('leather', cut(battered(field, 0.007, r * 90), by, 0.01), around([at.o], r + 0.03, 0.0076), r < 0.12 ? DARK : LEATHER)
      s.sculpt('metal', edge(field, by, 0.022, 0.007), around([at.o], r + 0.035, 0.007), METAL.bronze)
      if (r < 0.14) continue
      // On the top the leather is burnt through, and the coals are seen.
      const coals = (x, y, z) => field(x, y, z) - 0.012 * noise(x * 42, y * 42, z * 42) - 0.004
      const hole = place(spot(-0.03, 0.15), out, [0, 0, 1])
      s.sculpt('glow', cut(coals, within(hole, (x, y) => hypot(x * 1.05, y * 0.75) - 0.062 - 0.012 * Math.sin(Math.atan2(x, y) * 5)), 0.004), around([hole.o], 0.13, 0.0066), ([x, y, z]) => shine(LIGHT.fire, clamp(noise(x * 42, y * 42, z * 42) * 1.3 - 0.1)))
      for (const [x, y, tall] of [[0.0, 0.03, 0.12], [0.03, -0.03, 0.09], [-0.028, -0.02, 0.1]]) {
        const root = outside(hole, [x, y, 0.005])
        crystal(s, { ...place(root, [0, 0, 1], add(out, [0, 0.2, -0.35])) }, 0.024, tall, LIGHT.fire, { sides: 4 })
      }
    }
  })
}

/** Two strips around the neck and down the back; their ends burn. */
function tails(s) {
  const paint = ofSide(0.95)
  s.follow(BONES.cape, () => {
    for (const [side, long, turn] of [[-1, 0.78, 0], [1, 1.02, 1.4]]) {
      const rows = 13
      const fold = (u, t) => Math.cos(u * 5 + turn + t * 2)
      const rings = Array.from({ length: rows + 1 }, (_, i) => {
        const t = i / rows
        const half = 0.06 + 0.05 * smooth(0, 0.6, t) - (t > 0.99 ? 0.03 : 0)
        const x = side * (0.05 + 0.13 * t) + 0.03 * Math.sin(t * 6 + turn)
        const z = -0.2 - 0.24 * t - 0.035 * Math.sin(t * 8 + turn)
        const line = [-1, -0.67, -0.33, 0, 0.33, 0.67, 1].map((u) => [x + u * half, 1.48 - long * t + 0.03 * u * side + (i === rows ? 0.05 * Math.sin(u * 9) : 0), z - 0.016 * fold(u, t) + 0.02 * u * side])
        return [...line, ...line.map(([a, b, c]) => [a, b, c + 0.018]).reverse()]
      })
      const cutAt = rows - 2
      s.loft('team', rings.slice(0, cutAt + 1), (u, v, p) => {
        const across = v < 0.5 ? v * 4 - 1 : 3 - v * 4
        return mix(inFold(paint(p), 0.1 + 0.8 * fold(across, u * 0.85), u, [1, 0.8], p), [0.12, 0.06, 0.05], 0.8 * smooth(0.86, 1, u))
      })
      s.loft('glow', rings.slice(cutAt), (u, v) => shine(LIGHT.fire, clamp(0.25 + u * 0.7 + 0.2 * Math.sin(v * 30))))
    }
  })
}

/** The face is hidden up to the nose. */
function mask(s) {
  s.follow(['head', 'neck'], () => {
    const at = HEAD
    const shape = blend(0.02, egg([0, -0.045, 0.026], [0.082, 0.072, 0.092]), seg([0, -0.02, 0.09], [0, -0.05, 0.1], 0.024, 0.026))
    // It is pulled from the nose to the ears.
    const wave = (x, y) => Math.sin(y * 170 - Math.abs(x) * 95 + 0.6)
    s.sculpt('cloth', cut((x, y, z) => shape(x, y, z) - 0.0055 * wave(x, y), (x, y, z) => Math.max(y - 0.012 + 0.32 * Math.abs(x), -0.02 - z), 0.008), uniform([-0.1, -0.13, -0.03], [0.1, 0.04, 0.14], 0.006),
      (p, n) => inFold(RAG(p, n), 0.35 + 0.6 * wave(p[0], p[1]), 0, [1.05, 1, 0.3], p), at)
  })
}

/** The cowl of the hood on the shoulders: it falls in great folds, and its border is of leather. */
function cowl(s) {
  s.spend(1700, () => s.follow(['chest', 'neck', 'shoulder.L', 'shoulder.R'], () => cloth(s, 'team', onShoulders({ top: 1.575, low: 1.345, wide: 0.262, deep: 0.212, neck: 0.105, point: 0.06, lie: 3 }), {
    around: true, rows: 16, columns: 76, tall: 0.32, high: 0.034, paint: ofSide(1), light: [1, 0.78], hem: 0.012, border: { matter: 'leather', paint: LEATHER, wide: 0.03 },
    torn: torn([[0.13, 0.025, 0.04], [0.39, 0.02, 0.035], [0.55, 0.018, 0.03], [0.78, 0.025, 0.045]], 0.005),
    lift: over(gathers(11, { seed: 27, around: true, tight: 0, loose: 0.9 }), swags([0.02, 0.24, 0.48].map((from, i) => ({ at: 0.5 + (i % 2 ? 0.014 : -0.012), half: 0.2 + i * 0.01, from, deep: 0.2, wide: 0.11 }))),
      swags([0, 1].flatMap((at) => [0.06, 0.36].map((from) => ({ at, half: 0.2, from, deep: 0.18, wide: 0.12 }))))),
  })))
}

function sleevesAndHands(s) {
  sleeves(s, SHIRT)
  forearms(s, 0xd08a60)
  const { elbow, wrist } = APART.limbs[1]
  s.sides((side, name) => {
    const at = (t) => { const p = mix(elbow, wrist, t); return [p[0] * side, p[1], p[2]] }
    const along = unit(sub(at(1), at(0)))
    s.follow([`forearm.${name}`], () => {
      const guard = seg(at(0.2), at(1), 0.064, 0.052)
      const [top, low] = [under(at(0.3), mul(along, -1)), under(at(0.98), along)]
      const by = (x, y, z) => Math.max(top(x, y, z), low(x, y, z))
      const grid = around([at(0.2), at(1)], 0.085, 0.0068)
      s.sculpt('leather', cut(battered(guard, 0.004), by, 0.008), grid, LEATHER)
      s.sculpt('metal', edge(guard, by, 0.018, 0.005), grid, METAL.bronze)
      // Two thongs hold it.
      for (const t of [0.52, 0.74]) {
        const band = under(at(t), along)
        s.sculpt('leather', cut((x, y, z) => guard(x, y, z) - 0.007, (x, y, z) => Math.abs(band(x, y, z)) - 0.011, 0.004), around([at(t)], 0.08, 0.0062), DARK)
      }
    })
  })
  // Gloves without fingers, dark from the soot.
  s.follow(['hand.L', 'hand.R'], () => s.sides((side, name) => {
    const hand = s.stick(name)
    s.sculpt('leather', blend(0.015, box([-0.02, -0.035, 0], [0.024, 0.05, 0.064], 0.02), box([0.0, -0.075, 0.0], [0.042, 0.022, 0.052], 0.018)), uniform([-0.06, -0.11, -0.08], [0.06, 0.03, 0.08], 0.0064), DARK, hand)
  }))
}

/** Strips of cloth wound around the calves, over the boots, and tied under the knee. */
function wraps(s) {
  const { knee, cuff, ankle } = APART.limbs[1]
  s.sides((side, name) => s.follow([`calf.${name}`], () => {
    const m = ([x, y, z]) => [x * side, y, z]
    const [top, low] = [m(mix(cuff, knee, 0.3)), m(add(ankle, [0, 0.07, 0.005]))]
    const along = unit(sub(low, top))
    const by = (x, y, z) => Math.max(under(top, mul(along, -1))(x, y, z), under(low, along)(x, y, z))
    s.sculpt('cloth', cut(seg(top, low, 0.09, 0.064), by, 0.008), around([top, low], 0.11, 0.0074), dye(0x5a463a))
    const beside = place(top, along, [0, 0, 1])
    const long = Math.hypot(...sub(low, top))
    const ring = (a, down, r) => outside(beside, [Math.sin(a * side) * r, Math.cos(a) * r, down])
    s.spend(420, () => {
      // One strip goes round and round; its lower edge stands out over the next turn.
      const [turns, steps, half] = [5, 50, 0.031]
      const rag = dye(0xb89c78, 0.6)
      const rings = Array.from({ length: steps + 1 }, (_, i) => {
        const t = i / steps
        const [a, down, r] = [t * turns * Math.PI * 2, 0.02 + (long - 0.05) * t, 0.096 - 0.026 * t]
        return [ring(a, down - half, r - 0.006), ring(a, down, r + 0.004), ring(a, down + half * 0.8, r + 0.012), ring(a, down + half, r - 0.004)]
      })
      s.loft('cloth', rings, (u, v, p) => mul(rag(p), [0.45, 0.95, 1.2, 0.5][Math.round(v * 4) % 4]))
      piping(s, 'leather', Array.from({ length: 11 }, (_, i) => { const a = (i / 10) * Math.PI * 2; return ring(a, 0.02 + 0.012 * Math.sin(a), 0.106) }), 0.0135, DARK, { sides: 5, rows: 12 })
    })
  }))
}

/** Folds of the hood, from the opening to the nape, on one side; the other has the same. */
const HOOD = [-1, 1].flatMap((side) => [
  [[[0.05, 1.86, 0.06], [0.075, 1.86, -0.04], [0.05, 1.8, -0.18]], 0.026, 0.013],
  [[[0.1, 1.79, 0.07], [0.125, 1.78, -0.03], [0.075, 1.72, -0.18]], 0.026, 0.014],
  [[[0.1, 1.7, 0.09], [0.13, 1.69, -0.02], [0.09, 1.64, -0.14]], 0.026, 0.014],
  [[[0.08, 1.615, 0.09], [0.125, 1.61, 0.0], [0.08, 1.57, -0.12]], 0.024, 0.013],
].map(([points, wide, high]) => [points.map(([x, y, z]) => [x * side, y, z]), wide, high]))

export const FIRE = {
  stance: APART,
  shape: slight(0.45),
  rough: 2.7,
  sculpt(s) {
    trunk(s, SHIRT)
    sleevesAndHands(s)
    trousers(s, dye(0x6e5444))
    boots(s, DARK)
    wraps(s)
    jerkin(s)
    // The coat is of the side: only its tails are seen, split behind for who has to jump.
    s.loose(() => s.sides((side, name) => s.follow(['hips', `thigh.${name}`, `calf.${name}`], () => cloth(s, 'team', bell({ top: 1.02, low: 0.44, wide: 0.53, deep: 0.42, round: 0.55, waist: [0.2, 0.156], from: side * 0.95, to: side * 3.1, open: [0.3, 0.2] }), {
      rows: 10, columns: 36, tall: 0.6, wide: 0.8, high: 0.045, lift: gathers(5, { seed: 40 + side, tight: 0.75 }), paint: ofSide(0.98), light: [1.05, 0.78, 0.05], hem: 0.011,
      torn: torn([[0.3, 0.04, 0.05], [0.72, 0.05, 0.07]], 0.006), border: { matter: 'leather', paint: LEATHER, wide: 0.03 },
    }))))
    s.finer(0.7, () => belt(s, { strap: DARK, cases: LEATHER, sash: RAG }))
    pouches(s)
    s.follow(['hips'], () => gem(s, place([0.002, 1.017, 0.178], [0, 0, 1]), 0.03, LIGHT.fire, { setting: null }))
    s.follow(BONES.tabard, () => cloth(s, 'cloth', strip({ top: 1.0, low: 0.6, wide: 0.062, out: 0.172, away: 0.06, point: 0.05 }), {
      rows: 8, columns: 14, tall: 0.42, wide: 0.13, high: 0.014, lift: gathers(3, { seed: 12, tight: 1 }), paint: RAG, light: [1.05, 0.75], hem: 0.008, torn: torn([[0.3, 0.1, 0.04], [0.8, 0.1, 0.03]]),
    }))
    tails(s)
    pauldron(s)
    s.spend(750, () => head(s, { skin: 0xd99a70, eyes: 0xffa030, ears: false }))
    mask(s)
    s.spend(1500, () => hood(s, ofSide(1), { matter: 'team', deep: 0.05, tail: 0.17, lining: dye([0.1, 0.09, 0.12]), low: 1.42, folds: HOOD, edge: { matter: 'leather', paint: LEATHER, r: 0.0125 } }))
    cowl(s)
    // The rune hangs on the forehead, where the hood opens.
    s.follow(['head'], () => gem(s, place(outside(HEAD, [0, 0.128, 0.124]), [0, 0.45, 1]), 0.021, LIGHT.fire))
    s.keep(['chest'], () => rivets(s, (x, y, z) => body(x, y, z) - 0.02, [[0.16, 1.36, 0.1], [-0.16, 1.36, 0.1], [0.16, 1.27, 0.1], [-0.16, 1.27, 0.1]], 0.0105))
  },
}
export const fire = () => person(FIRE)
