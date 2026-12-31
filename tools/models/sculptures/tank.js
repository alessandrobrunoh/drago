/**
 * Stone: a wall with legs. Dark plates with edges of bronze, two great pauldrons and a crest
 * in the colour of the side, the rune of stone that burns on the breast and on the shoulders.
 */
import { hypot } from '../hero-body.js'
import { HEAD } from '../hero-pose.js'
import { add, around, blend, box, carve, clamp, egg, hex, mix, mul, noise, outside, place, seg, smooth, sub, uniform, unit, worked } from '../sculpt.js'
import { bell, cloth, down, fur, gathers, strip, torn } from './drape.js'
import { LIGHT, METAL, battered, brand, chipped, cut, edge, rivets, worn } from './forge.js'
import { APART, BONES, belt, boots, broad, chest, dye, hands, longSleeves, meet, ofSide, person, trousers, under, within } from './person.js'

const MAIL = dye(0x2c2c3c, 0.9)
const PADDED = dye(0x7a4a3c, 0.5)
const FUR = [hex(0x2e2226), hex(0x74594a), hex(0xae9274)]
const steel = METAL.dark
/** What looks up under other plates: the sun does not whiten it. */
const shaded = (p, n) => mul(steel(p, n), 0.72)
/** Steel of the colour of the side: light, with its scratches; the lower bands are in the shade. */
const strokes = worked([0.8, 0.8, 0.82], [0.3, 0.3, 0.36], [1, 1, 1], 17)
const painted = (p, n) => mul(strokes(p, n), 0.34 + 0.75 * smooth(-0.35, 0.75, n[1]))
const lower = (p, n) => mul(painted(p, n), 0.7)
const FRONT = strip({ top: 1.0, low: 0.42, wide: 0.11, out: 0.185, away: 0.13 })

/** A plate that stands on something, and its edge of bronze. */
function plate(s, field, by, grid, { matter = 'metal', paint = steel, wide = 0.024, high = 0.007, k = 0.008, dents = 0.006, chips = 0 } = {}) {
  const [beaten, line] = [battered(field, dents, by(0.1, 1, 0.1)), chips ? chipped(by, chips) : by]
  s.sculpt(matter, cut(beaten, line, k), grid, worn(paint, line, { rim: wide }))
  s.sculpt('metal', edge(beaten, line, wide, high), grid, METAL.bronze)
}

function breast(s) {
  // Two flat faces that meet in the middle, and end in a point over the belly.
  const swell = blend(0.05, (x, y, z) => chest(x, y, z) - 0.024, egg([-0.082, 1.335, 0.075], [0.115, 0.115, 0.085]), egg([0.082, 1.335, 0.075], [0.115, 0.115, 0.085]))
  const body = (x, y, z) => swell(x, y, z) - 0.014 * Math.max(0, 1 - Math.abs(x) / 0.05) * smooth(0, 0.06, z) + 0.006 * smooth(0.007, 0, Math.abs(Math.abs(x) - 0.105 - (1.36 - y) * 0.12)) * smooth(0, 0.05, z)
  const region = (x, y, z) => Math.max(
    1.14 - y + (z > 0 ? -0.35 * Math.max(0, 0.13 - Math.abs(x)) : 0), y - 1.475 + 0.55 * Math.max(0, 0.13 - Math.abs(x)),
    (Math.abs(x) - 0.2 - 0.25 * Math.max(0, y - 1.36)) * 0.9)
  s.follow(['chest'], () => {
    const grid = uniform([-0.255, 1.06, -0.19], [0.255, 1.5, 0.225], 0.0074)
    s.finer(0.8, () => plate(s, body, region, grid))
    // The rune of stone, in the middle of the breast.
    const at = place([0, 1.315, 0.19], [0, 0.1, 1])
    s.sculpt('metal', within(at, meet(0.006, (x, y, z) => hypot(x, y) - 0.076, (x, y, z) => Math.abs(z) - 0.02)), around([at.o], 0.09, 0.006), METAL.bronze)
    s.sculpt('metal', within(at, meet(0.004, (x, y, z) => hypot(x, y) - 0.06, (x, y, z) => Math.abs(z) - 0.024)), around([at.o], 0.075, 0.006), dye(0x241c22))
    brand(s, within(at, (x, y, z) => z - 0.024), at, 'stone', 0.047, LIGHT.stone, { wide: 0.017 })
  })
  // The belly: three bands that slide on each other, then the skirt of plates.
  s.follow(['spine', 'hips', 'chest'], () => {
    for (const [i, y] of [1.135, 1.09].entries()) {
      const r = (x, yy, z) => (hypot(x / (0.196 + i * 0.004), z / 0.15) - 1) * 0.16
      plate(s, r, (x, yy, z) => Math.abs(yy - y) - 0.034, uniform([-0.225, y - 0.05, -0.18], [0.225, y + 0.05, 0.18], 0.0072), { wide: 0.014, high: 0.004 })
    }
  })
  s.follow(BONES.skirt, () => {
    // Under them the padded skirt, sewn in long tubes.
    const padded = Array.from({ length: 22 }, (_, i) => (i + 0.5) / 22)
    cloth(s, 'cloth', bell({ top: 0.93, low: 0.63, wide: 0.3, deep: 0.235, waist: [0.235, 0.175], round: 1 }), {
      around: true, rows: 7, columns: 66, tall: 0.3, high: 0.014, hem: 0.011, paint: PADDED, light: [0.9, 0.95],
      lift: (u, v) => 1.6 * Math.max(0, 1 - Math.min(...padded.map((at) => Math.abs(u - at))) * 22 * 1.9) ** 0.5 - 0.7 - 0.5 * smooth(0.03, 0, Math.abs(v - 0.55)),
    })
    for (const [i, y] of BANDS.entries()) {
      const [a, b] = girth(i)
      const front = 0.3 + i * 0.03
      // Open in front, where the tabard hangs, and each band comes to a corner at the side.
      const shape = bell({ top: y + 0.045, low: y - 0.045, waist: [a - 0.02, b - 0.016], wide: a + 0.02, deep: b + 0.016, round: 1, from: front, to: Math.PI * 2 - front })
      const corner = (u) => -0.02 * Math.max(0, 1 - Math.abs(Math.abs(u - 0.5) - 0.26) / 0.16)
      cloth(s, 'metal', shape, {
        rows: 3, columns: 38, tall: 0.09, wide: 1.2, high: 0.004, hem: 0.008, torn: corner, light: [0.7, 1.05], paint: shaded,
        lift: (u, v) => 0.62 - 0.9 * smooth(0.6, 0.85, noise(u * 24, v * 2, i * 7)), border: { paint: METAL.bronze, wide: 0.02 },
      })
    }
  })
  s.keep(BONES.skirt, () => {
    for (const i of BANDS.keys()) for (const angle of [0.62, 1.15, 1.95, 2.6]) for (const side of [1, -1]) {
      const [a, b] = girth(i)
      rivets(s, belly(i), [[side * Math.sin(angle) * a, BANDS[i] + 0.006, Math.cos(angle) * b]], 0.0095)
    }
  })
  s.keep(['chest'], () => {
    for (const side of [1, -1]) rivets(s, body, [[0.165, 1.41, 0.09], [0.172, 1.3, 0.1], [0.165, 1.2, 0.1]].map(([x, y, z]) => [x * side, y, z]), 0.011)
  })
}
/** The bands of the skirt of plates: their heights, their half axes, their fields. */
const BANDS = [0.975, 0.912, 0.845]
const girth = (i) => [0.215 + i * 0.036, 0.166 + i * 0.027]
const belly = (i) => {
  const [a, b] = girth(i)
  return (x, y, z) => (hypot(x / (a + (BANDS[i] - y) * 0.45), z / (b + (BANDS[i] - y) * 0.35)) - 1) * b
}

function shoulders(s) {
  s.sides((side, name) => {
    const down = unit([side * 0.66, -0.75, 0])
    const out = unit([side * 0.75, 0.66, 0])
    const spot = (along, away) => add(add([side * 0.262, 1.415, -0.012], down, along), out, away)
    const bones = [`shoulder.${name}`, `arm.${name}`]
    const at = place(spot(-0.012, 0.03), [0, 0, 1], out)
    const dome = within(at, (x, y, z) => {
      const d = egg([0, 0, 0], [0.138, 0.146, 0.164])(x, y, z)
      // A ridge from front to back, where a blow slides away, and a step around it.
      return d - 0.02 * Math.max(0, 1 - Math.abs(x) / 0.032) * smooth(-0.02, 0.06, y) - 0.009 * smooth(0.005, -0.005, hypot(x * 1.1, z) - 0.092)
    })
    // Bands that slide one under the other, from the lowest to the great one, that covers them all.
    const bands = [[0.142, 0.112, 0.0], [0.1, 0.13, 0.006], [0.056, 0.148, 0.014]].map(([along, r, high], i) => {
      const field = within(place(spot(along, high), [0, 0, 1], out), egg([0, 0, 0], [r * 0.9, r * 0.92, r]))
      // They end in a corner, outside.
      const flat = under(spot(along + 0.05, 0), add(down, out, -0.12))
      return { field, by: (x, y, z) => flat(x, y, z) + 0.28 * Math.abs(z + 0.012) - 0.022, o: spot(along, high), r, isSteel: i === 0 }
    })
    s.follow(bones, () => {
      for (const { field, by, o, r, isSteel } of bands) {
        plate(s, field, by, around([o], r + 0.04, 0.0074), { matter: isSteel ? 'metal' : 'team', paint: isSteel ? steel : lower, wide: 0.015, high: 0.006, chips: 0.012 })
      }
      // Lower outside than towards the neck.
      const flat = under(spot(0.03, 0), add(down, out, -0.34))
      const by = (x, y, z) => flat(x, y, z) + 0.2 * Math.abs(z + 0.012) - 0.018
      s.finer(0.85, () => plate(s, dome, by, around([at.o], 0.2, 0.0076), { matter: 'team', paint: painted, wide: 0.03, high: 0.011, chips: 0.014, dents: 0.009 }))
      // A guard for the neck stands on it.
      const guard = place(add(spot(-0.085, 0.13), [0, 0, 0]), unit([-side, 0.25, 0]), [0, 1, 0])
      const wall = within(guard, meet(0.008, (x, y, z) => hypot(x, (y + 0.12) * 0.9) - 0.172, (x, y, z) => Math.abs(z - 0.9 * x * x) - 0.012, (x, y) => -y - 0.05))
      s.sculpt('metal', wall, around([guard.o], 0.17, 0.0064), METAL.bronze)
      const seal = place(outside(at, [side * 0.045, 0.15, 0.0]), unit([side * 0.42, 1, 0.25]), [-side * 0.3, 0, -1])
      brand(s, dome, seal, 'stone', 0.062, LIGHT.stone, { wide: 0.022, off: 0.006 })
    })
    s.keep(bones, () => {
      for (const { field, o, r } of bands) rivets(s, field, [-0.075, 0.05].map((z) => add(add(add(o, out, r * 0.6), down, r * 0.42), [0, 0, 1], z)), 0.0095)
      rivets(s, dome, [-0.115, -0.04, 0.035, 0.11].map((z) => add(add(add(at.o, out, 0.1), down, 0.005), [0, 0, 1], z)), 0.0115)
    })
  })
}

/** Fur around the neck, on the plates: rows of tufts, that hide where the cape is tied. */
function mantle(s) {
  s.follow(['chest'], () => {
    for (const [a, b, y, count, long, seed] of [[0.192, 0.154, 1.462, 34, 0.1, 5], [0.17, 0.14, 1.495, 31, 0.1, 8], [0.142, 0.122, 1.525, 26, 0.09, 11]]) {
      fur(s, 'cloth', Array.from({ length: count }, (_, i) => {
        const angle = ((i + 0.5 + (seed % 2) * 0.3) / count) * Math.PI * 2
        // Less in front, where the breast has its point.
        const low = 0.03 * smooth(0.5, 1, Math.cos(angle))
        return [[Math.sin(angle) * a, y - low - 0.016 * Math.abs(Math.sin(angle)), Math.cos(angle) * b - 0.012], unit([Math.sin(angle), 0.35, Math.cos(angle)])]
      }), FUR, { long, wide: 0.028, seed, fall: 0.75 })
    }
  })
}

function arms(s) {
  const { elbow, wrist } = APART.limbs[1]
  const [e, w] = [elbow, wrist]
  s.sides((side, name) => {
    const at = (t, by = [0, 0, 0]) => { const p = add(mix(e, w, t), by); return [p[0] * side, p[1], p[2]] }
    const along = unit(sub(at(1), at(0)))
    s.follow([`forearm.${name}`], () => {
      const guard = (x, y, z) => seg(at(0.12), at(0.98), 0.064, 0.056)(x, y, z)
      const flared = (x, y, z) => {
        const t = clamp(((x - at(0)[0]) * along[0] + (y - at(0)[1]) * along[1] + (z - at(0)[2]) * along[2]) / 0.242)
        return guard(x, y, z) - 0.02 * smooth(0.45, 0.02, t) - 0.004 * smooth(0.006, 0, Math.abs(t - 0.62) * 0.242)
      }
      const [top, low] = [under(at(0.1), mul(along, -1)), under(at(0.93), along)]
      plate(s, flared, (x, y, z) => Math.max(top(x, y, z), low(x, y, z)), around([at(0), at(1)], 0.1, 0.0074), { wide: 0.018 })
    })
    // The elbow has its own cup, with a wing outside.
    s.follow([`forearm.${name}`, `arm.${name}`], () => {
      const back = unit([side * 0.55, 0.05, -0.8])
      const cup = blend(0.02, egg(add(at(0), back, 0.012), [0.07, 0.066, 0.07]), seg(add(at(0), back, 0.05), add(at(0, [0, 0.02, 0]), back, 0.1), 0.026, 0.008))
      s.sculpt('metal', cup, around([at(0), add(at(0), back, 0.08)], 0.09, 0.0072), METAL.bronze)
    })
    // A plate on the back of the fist.
    s.follow([`hand.${name}`], () => {
      const hand = s.stick(name)
      const plateAt = { ...hand, o: add(add(hand.o, hand.x, -0.045), hand.y, -0.015) }
      s.sculpt('metal', blend(0.012, box([-0.022, -0.03, 0], [0.018, 0.05, 0.06], 0.016), box([-0.016, 0.034, 0], [0.02, 0.02, 0.066], 0.014)), uniform([-0.055, -0.095, -0.08], [0.02, 0.07, 0.08], 0.0066), steel, plateAt)
    })
  })
}

function legs(s) {
  const { hip, knee, ankle, cuff } = APART.limbs[1]
  s.sides((side, name) => {
    const m = ([x, y, z]) => [x * side, y, z]
    s.follow([`thigh.${name}`], () => {
      const field = seg(m([0.135, 0.86, 0.012]), m([0.285, 0.67, 0.045]), 0.128, 0.108)
      const low = under(m([0.272, 0.695, 0.05]), sub(m(knee), m(hip)))
      const top = under(m([0.19, 0.8, 0]), sub(m(hip), m(knee)))
      // Only in front and outside: he has to sit.
      const inner = under([side * 0.2, 0.75, 0.0], [-side * 0.8, -0.35, -0.75])
      plate(s, field, (x, y, z) => Math.max(low(x, y, z), top(x, y, z), inner(x, y, z)), around([m([0.15, 0.84, 0]), m(knee)], 0.15, 0.0078), { wide: 0.02, paint: shaded })
    })
    s.follow([`thigh.${name}`, `calf.${name}`], () => {
      const front = unit([side * 0.4, 0.1, 1])
      const o = add(m(knee), front, 0.035)
      const cup = blend(0.018, egg(o, [0.082, 0.086, 0.08]), seg(add(o, front, 0.05), add(add(o, front, 0.085), [0, 0.03, 0]), 0.032, 0.012))
      s.sculpt('metal', cup, around([o, add(o, front, 0.05)], 0.105, 0.0074), METAL.bronze)
    })
    s.follow([`calf.${name}`], () => {
      const [top, low] = [m(add(cuff, [-0.02, 0.11, 0.015])), m(add(ankle, [0, 0.055, 0.008]))]
      const front = unit([side * 0.45, 0, 1])
      const field = (x, y, z) => {
        const t = clamp((top[1] - y) / (top[1] - low[1]))
        const c = mix(top, low, t)
        const [dx, dz] = [x - c[0], z - c[2]]
        // A keel in front, the calf behind.
        const ahead = dx * front[0] + dz * front[2]
        const beside = Math.abs(dx * front[2] - dz * front[0])
        return (hypot(dx, dz) - (0.108 - 0.03 * smooth(0, 0.75, t) + 0.014 * smooth(0.8, 1, t)) - 0.014 * Math.max(0, 1 - beside / 0.04) * smooth(0, 0.05, ahead)) * 0.9
      }
      plate(s, field, (x, y) => Math.max(y - top[1], low[1] - y), around([top, low], 0.145, 0.0076), { wide: 0.022 })
    })
  })
  s.as({ leather: 'metal' }, () => boots(s, steel))
}

function helmet(s) {
  s.follow(['chest', 'neck'], () => {
    const gorget = (x, y, z) => (hypot(x / (0.115 + (1.55 - y) * 0.55), (z + 0.01) / (0.112 + (1.55 - y) * 0.42)) - 1) * 0.12
    plate(s, gorget, (x, y) => Math.abs(y - 1.515) - 0.05, uniform([-0.2, 1.45, -0.19], [0.2, 1.585, 0.18], 0.0072), { wide: 0.016, paint: shaded })
  })
  s.follow(['head'], () => {
    const at = HEAD
    const skull = blend(0.035, egg([0, 0.055, -0.018], [0.119, 0.136, 0.136]),
      // The mask: a wedge that comes forward at the mouth.
      meet(0.02, box([0, -0.03, 0.045], [0.093, 0.095, 0.082], 0.03), under([0, 0, 0.128], [0.55, 0, 0.83]), under([0, 0, 0.128], [-0.55, 0, 0.83]), under([0, -0.11, 0.08], [0, -0.8, 0.5])),
      // The nape is covered by a tail that leans out.
      seg([0, -0.02, -0.08], [0, -0.085, -0.13], 0.09, 0.05))
    // Eyes and breath: a cross of dark.
    const slit = blend(0.004, box([0.046, 0.034, 0.13], [0.04, 0.0125, 0.08], 0.004), box([-0.046, 0.034, 0.13], [0.04, 0.0125, 0.08], 0.004), box([0, -0.04, 0.16], [0.0085, 0.068, 0.07], 0.004))
    const holes = (x, y, z) => box([0.052, -0.048 + 0.35 * (Math.abs(x) - 0.052), 0.12], [0.006, 0.034, 0.08], 0.004)(Math.abs(x), y, z)
    const inner = egg([0, 0.02, -0.005], [0.093, 0.13, 0.105])
    const dark = (p, n) => (inner(...p) < 0.008 ? hex(0x0c0a12) : steel(p, n))
    const field = carve(0.004, skull, slit, holes)
    s.sculpt('metal', (x, y, z) => Math.max(field(x, y, z), -inner(x, y, z)), uniform([-0.15, -0.16, -0.2], [0.15, 0.21, 0.16], 0.0066), dark, at)
    s.sculpt('cloth', egg([0, 0.02, -0.005], [0.09, 0.125, 0.1]), uniform([-0.1, -0.12, -0.12], [0.1, 0.16, 0.11], 0.009), () => hex(0x07060a), at)
    for (const side of [1, -1]) s.sculpt('glow', egg([side * 0.042, 0.034, 0.1], [0.024, 0.0085, 0.02]), uniform([side * 0.042 - 0.03, 0.02, 0.075], [side * 0.042 + 0.03, 0.048, 0.125], 0.005), ([x]) => mix(LIGHT.stone[2], LIGHT.stone[1], smooth(0.006, 0.02, Math.abs(Math.abs(x) - 0.042))), at)
    // Bronze: a brow that frowns, and the rail of the crest.
    const brow = (x, y, z) => Math.max(Math.abs(y - 0.062 - 0.28 * Math.abs(x)) - 0.0135, -z - 0.03)
    s.sculpt('metal', meet(0.006, (x, y, z) => skull(x, y, z) - 0.012, brow), uniform([-0.145, 0.03, -0.04], [0.145, 0.13, 0.17], 0.0058), METAL.bronze, at)
    const rail = (x, y) => Math.abs(x) - 0.021
    s.sculpt('metal', meet(0.006, (x, y, z) => skull(x, y, z) - 0.02, (x, y, z) => Math.max(rail(x, y), 0.05 - y - Math.max(0, -z) * 0.7)), uniform([-0.035, 0.0, -0.18], [0.035, 0.225, 0.15], 0.0062), METAL.bronze, at)
    // The crest: hair of the colour of the side, cut round, that falls behind.
    const line = [[0.105, 0.14], [0.06, 0.2], [-0.02, 0.215], [-0.1, 0.17], [-0.16, 0.08], [-0.185, -0.03], [-0.19, -0.13]]
    const crest = (x, y, z) => {
      let [best, t] = [Infinity, 0]
      for (let i = 1; i < line.length; i++) {
        const [a, b] = [line[i - 1], line[i]]
        const [ez, ey, wz, wy] = [b[0] - a[0], b[1] - a[1], z - a[0], y - a[1]]
        const k = clamp((wz * ez + wy * ey) / (ez * ez + ey * ey))
        const d = hypot(wz - ez * k, wy - ey * k)
        if (d < best) [best, t] = [d, (i - 1 + k) / (line.length - 1)]
      }
      const tall = 0.062 * smooth(-0.12, 0.25, t) * smooth(1.12, 0.62, t) + 0.012
      const strands = 0.009 * Math.sin(t * 46 + best * 30)
      return hypot(Math.max(best - tall - strands, 0), Math.max(Math.abs(x) - 0.019 - 0.006 * Math.sin(t * 46), 0)) - 0.011
    }
    s.sculpt('team', crest, uniform([-0.05, -0.2, -0.28], [0.05, 0.31, 0.19], 0.0066), (p, n) => mix(painted(p, n), [0.95, 0.95, 0.95], 0.5), at)
  })
}

export const TANK = {
  stance: APART,
  shape: broad(0.045),
  // So many plates: each can be a little simpler.
  rough: 2.9,
  sculpt(s) {
    s.follow(BONES.trunk, () => s.sculpt('cloth', meet(0.01, chest, (x, y) => 1.05 - y), uniform([-0.33, 1.04, -0.16], [0.33, 1.53, 0.16], 0.0082), MAIL))
    longSleeves(s, PADDED, { end: 0.4 })
    hands(s, dye(0x4a3230, 0.6))
    trousers(s, dye(0x3f3a56))
    breast(s)
    legs(s)
    s.finer(0.55, () => belt(s, { strap: dye(0x7a4a2c, 0.6), cases: dye(0x94603a, 0.6), sash: dye(0x2c2838) }))
    s.follow(BONES.tabard, () => cloth(s, 'team', FRONT, {
      rows: 12, columns: 22, tall: 0.6, wide: 0.22, high: 0.02, lift: gathers(5, { seed: 4, tight: 1, loose: 0.7 }), paint: ofSide(0.98), light: [1, 0.72],
      torn: torn([[0.3, 0.05, 0.03], [0.82, 0.06, 0.04]]), border: { matter: 'metal', paint: METAL.bronze, wide: 0.05 },
    }))
    s.follow(BONES.cape, () => cloth(s, 'team', down({ low: 0.16, wide: [0.23, 0.45], out: 0.05 }), {
      rows: 18, columns: 72, tall: 1.31, wide: 0.75, high: 0.036, lift: gathers(9, { seed: 8, tight: 0.9 }), paint: ofSide(0.98), light: [0.92, 0.66], hem: 0.011, out: () => [0, 0, -1],
      torn: torn([[0.12, 0.03, 0.09], [0.31, 0.025, 0.05], [0.52, 0.035, 0.11], [0.74, 0.02, 0.06], [0.9, 0.03, 0.08]], 0.012), border: { paint: ofSide(0.5), wide: 0.075 },
    }))
    shoulders(s)
    arms(s)
    s.finer(0.75, () => helmet(s))
    mantle(s)
  },
}
export const tank = () => person(TANK)
