/**
 * What the icons show: weapons, shields, hands, bottles, bones. Each stands along y with its
 * middle near zero and is about two tall, so that it fills the square when it is turned.
 */
import * as THREE from 'three'
import { blend, box, carve, egg, ring as ringField, seg, within, place } from '../sculpt.js'
import {
  M, RAD, ball, block, circle, clamp, crystal, dice, frame, gem, group, hoop, lerp, matter, mesh, mirrored, pillow, put, relief, rock, rough,
  sculpted, slab, smooth, soft, starred, taper, tube, turned,
} from './kit.js'

// ---------------------------------------------------------------- weapons

/** A straight sword, its point up. `snapped` leaves only the lower half of its blade. */
export function sword({ metal = M.steel, trim = M.gold, grip = M.leather, stone, wide = 0.17, long = 1.25, core, snapped } = {}) {
  const outline = snapped ? [
    [wide * 0.9, 0.7], [wide * 0.35, 0.44], [-wide * 0.1, 0.62], [-wide * 0.45, 0.3], [-wide * 0.86, 0.4],
    [-wide * 0.86, 0.06], [-wide * 1.35, -0.02], [-wide * 1.05, -0.16], [wide * 1.05, -0.16], [wide * 1.35, -0.02], [wide * 0.86, 0.06],
  ] : mirrored([[0, long], [wide * 0.42, long - 0.17], [wide * 0.98, long - 0.4], [wide * 0.8, 0.42], [wide * 0.86, 0.06], [wide * 1.35, -0.02], [wide * 1.05, -0.16], [0, -0.2]])
  const guard = soft(mirrored([[0, -0.1], [0.14, -0.13], [0.34, -0.06], [0.46, 0.06], [0.56, 0.16], [0.57, 0.02], [0.47, -0.16], [0.24, -0.27], [0, -0.32]]), 90)
  // Sharpened along the border, hollow in the middle, with some notches.
  const nick = (y) => 0.012 * smooth(0.97, 1, Math.sin(y * 9.7 + 1.3))
  const cut = (d, x, y) => {
    const by = Math.max(0, d - nick(y))
    const hollow = smooth(wide * 0.34, wide * 0.16, Math.abs(x)) * smooth(long - 0.34, long - 0.5, y)
    return Math.min(by * 1.5, 0.075 + by * 0.18) - 0.05 * hollow
  }
  return group(
    relief(outline, cut, metal, { cells: 190 }),
    core && relief(mirrored([[0, long - 0.42], [wide * 0.2, long - 0.6], [wide * 0.2, -0.1], [0, -0.12]]), slab(0.085, 0.02), core, { cells: 110 }),
    relief(guard, pillow(0.1, 0.09), trim, { cells: 110 }), [1, -1].map((s) => ball(0.06, trim, [s * 0.56, 0.12, 0])),
    turned([[0.055, -0.28], [0.072, -0.32], [0.056, -0.36], [0.072, -0.4], [0.056, -0.44], [0.072, -0.48], [0.056, -0.52], [0.072, -0.56], [0.06, -0.62]], grip),
    ball(0.1, trim, [0, -0.7, 0]),
    stone && put(gem(0.085, stone), { at: [0, -0.2, 0.07] }),
  )
}

/** An arrow, its point up. `head` is the matter of the point, `vane` of the feathers. */
export function arrow({ head = M.steel, shaft = M.wood, vane = M.white, band = M.gold, size = 1, wide = 0.2 } = {}) {
  const point = mirrored([[0, 1.12], [wide * 0.55, 0.78], [wide, 0.5], [wide * 0.42, 0.56], [0.045, 0.46]])
  const feather = [[0.03, -0.56], [0.17, -0.74], [0.18, -1.08], [0.03, -0.94]]
  const feathers = [0, 180, 62, -62].map((turn) => put(relief(feather, (d, x, y) => 0.012 + 0.012 * Math.sin((y - x * 0.9) * 60), vane, { cells: 50 }), { turn: [0, turn, 0] }))
  return put(group(
    tube([[0, 0.55], [0, -1.04]], 0.036, shaft, { rings: 4 }),
    relief(point, (d) => Math.min(d * 0.8, 0.09), head, { cells: 90 }),
    turned([[0.02, 0.56], [0.06, 0.52], [0.062, 0.44], [0.04, 0.4]], band),
    feathers,
  ), { size })
}

/** A flanged mace, its head up. */
export const mace = ({ metal = M.steel, trim = M.gold, grip = M.wood } = {}) => group(
  tube([[0, 0.5], [0, -1.05]], 0.06, grip, { rings: 6 }),
  turned([[0.06, 0.4], [0.14, 0.44], [0.2, 0.56], [0.22, 0.72], [0.18, 0.9], [0.08, 0.99], [0, 1.02]], metal),
  Array.from({ length: 8 }, (_, i) => put(relief([[0.12, 0.42], [0.3, 0.52], [0.42, 0.72], [0.28, 0.9], [0.1, 0.98]], slab(0.035, 0.03), metal, { cells: 40 }), { turn: [0, i * 45 + 20, 0] })),
  turned([[0.04, 1.0], [0.07, 1.03], [0.03, 1.14], [0, 1.2]], trim),
  turned([[0.075, 0.34], [0.1, 0.38], [0.075, 0.43]], trim),
  ball(0.1, trim, [0, -1.08, 0]),
)

/** A war hammer or, all of wood, a mallet. */
export function hammer({ metal = M.steel, trim = M.gold, grip = M.wood, stone, spikes = false, lines } = {}) {
  const head = mirrored([[0, 0.92], [0.36, 0.92], [0.42, 0.98], [0.6, 0.98], [0.62, 0.42], [0.42, 0.42], [0.36, 0.48], [0, 0.48]])
  return group(
    tube([[0, 1.02], [0, -1.05]], 0.066, grip, { rings: 6 }),
    relief(head, slab(0.27, 0.07), metal, { cells: 100 }),
    [0.4, -0.4].map((x) => relief([[x - 0.045, 0.4], [x + 0.045, 0.4], [x + 0.045, 1.0], [x - 0.045, 1.0]], slab(0.3, 0.03), trim, { cells: 40 })),
    relief([[-0.12, 0.44], [0.12, 0.44], [0.12, 0.96], [-0.12, 0.96]], slab(0.31, 0.04), trim, { cells: 40 }),
    stone && put(gem(0.095, stone), { at: [0, 0.7, 0.3] }),
    lines && [0.24, -0.24].map((x) => put(relief(starred(4, 0.1, 0.035), slab(0.03, 0.02), lines, { cells: 40 }), { at: [x, 0.7, 0.27] })),
    spikes && [1, -1].map((s) => put(relief(mirrored([[0, 0.24], [0.12, 0], [0, 0]]), slab(0.1, 0.08), trim, { cells: 40 }), { at: [0, 0.7 + s * 0.26, 0.02], turn: [0, 0, s > 0 ? 0 : 180], size: s > 0 ? 1 : 0.001 })),
    turned([[0.075, 0.34], [0.1, 0.38], [0.1, 0.42], [0.075, 0.46]], trim),
    turned([[0, -1.16], [0.08, -1.12], [0.1, -1.04], [0.075, -0.98]], trim),
  )
}

/** The tools share a handle. The edge looks to the right. */
const haft = (grip, trim) => group(
  tube([[0.02, 1.08], [-0.02, 0.4], [0.03, -0.2], [0, -0.72]], 0.075, grip, { rings: 24 }),
  turned([[0, -0.86], [0.09, -0.82], [0.11, -0.73], [0.085, -0.64]], trim),
  [-0.1, -0.2, -0.3].map((y) => turned([[0.07, y - 0.045], [0.098, y], [0.07, y + 0.045]], M.leather)),
)
export function axe({ metal = M.steel, trim = M.gold, grip = M.wood, stone, edge, twin = false } = {}) {
  const blade = soft([[0.02, 0.5], [0.2, 0.52], [0.42, 0.3], [0.56, 0.14], [0.7, 0.42], [0.74, 0.7], [0.66, 0.98], [0.5, 1.2], [0.38, 1.0], [0.2, 0.86], [0.02, 0.88]], 90)
  const wing = () => group(
    relief(blade, (d, x) => Math.min(0.15 - 0.13 * smooth(0.1, 0.6, x) , 0.012 + d * 0.55), metal),
    edge && relief(blade, (d, x, y) => (x > 0.36 && d < 0.075 ? 0.05 + 0.02 * smooth(0, 0.03, d) : -0.05), edge, { holes: [soft(blade.filter((_, i) => i % 6 === 0).map(([x, y]) => [x - 0.07, lerp(y, 0.68, 0.12)]), 60)], cells: 150 }),
  )
  return group(
    haft(grip, trim), wing(), twin && put(wing(), { turn: [0, 180, 0], size: [0.62, 1, 1] }),
    !twin && relief([[-0.04, 0.54], [-0.3, 0.6], [-0.2, 0.7], [-0.32, 0.82], [-0.04, 0.84]], slab(0.09, 0.06), metal, { cells: 50 }),
    relief([[-0.11, 0.46], [0.13, 0.46], [0.13, 0.92], [-0.11, 0.92]], slab(0.15, 0.05), trim, { cells: 50 }),
    stone && put(gem(0.09, stone), { at: [0.01, 0.69, 0.14] }),
  )
}
export function pickaxe({ metal = M.steel, trim = M.gold, grip = M.wood, stone, tips } = {}) {
  const head = [[0, 1.02], [0.26, 0.98], [0.54, 0.82], [0.78, 0.52], [0.86, 0.28], [0.68, 0.48], [0.44, 0.66], [0.2, 0.74], [0, 0.75]]
  const both = mirrored(head)
  return group(
    haft(grip, trim), relief(both, (d) => Math.min(d * 0.85, 0.1), metal),
    tips && [1, -1].map((s) => relief([[0.86, 0.28], [0.78, 0.52], [0.66, 0.68], [0.55, 0.6], [0.68, 0.47]].map(([x, y]) => [x * s, y]), (d) => Math.min(d * 0.9, 0.09) + 0.02, tips, { cells: 60 })),
    relief([[-0.14, 0.66], [0.14, 0.66], [0.14, 1.1], [-0.14, 1.1]], slab(0.17, 0.05), trim, { cells: 50 }),
    stone && put(gem(0.09, stone), { at: [0, 0.88, 0.16] }),
  )
}

// ---------------------------------------------------------------- armour

const HEATER = mirrored([[0, 0.98], [0.3, 0.86], [0.76, 0.86], [0.78, 0.3], [0.62, -0.32], [0.32, -0.78], [0, -1.02]])
const TOWER = mirrored([[0, 1.0], [0.5, 0.9], [0.72, 0.6], [0.72, -0.62], [0.46, -0.9], [0, -1.02]])
const ROUND = circle(0.95, 60)
/** A shield. `half` paints its right side; `sign` is an outline that stands on it. */
export function shield({ shape = 'heater', face = M.blue, half, rim = M.steel, sign, signPaint = M.gold, wide = 0.12, bosses = true } = {}) {
  const outline = { heater: HEATER, tower: TOWER, round: ROUND }[shape]
  const bend = (x, y) => 0.26 - 0.3 * x * x - 0.08 * y * y
  const plate = (paint, holes) => relief(outline, (d, x) => 0.05 * clamp(d / 0.05) + 0.03 * smooth(0.05, 0, Math.abs(x)), paint, { bend, back: 0, holes })
  return group(
    plate(face), half && relief(outline.map(([x, y]) => [Math.max(x, 0), y]), (d) => 0.075 * clamp((d + 0.02) / 0.03), half, { bend, back: 0 }),
    frame(outline, wide, 0.12, rim, { bend, back: 0, cells: 150 }),
    sign && relief(sign, slab(0.13, 0.05), signPaint, { bend, back: 0 }),
    bosses && outline.length < 20 && [[0.62, 0.72], [-0.62, 0.72], [0, -0.86]].map(([x, y]) => ball(0.055, signPaint, [x, y, bend(x, y) + 0.12])),
  )
}

/** A closed helmet that looks to the right of the picture. */
export function helmet({ metal = M.steel, trim = M.gold, plume = M.red, stone, lines, tier = 1 } = {}) {
  const skull = blend(0.08, egg([0, 0.12, -0.02], [0.54, 0.62, 0.6]), seg([0, -0.1, 0.02], [0, -0.42, 0.06], 0.5, 0.46))
  const outside = (x, y, z) => Math.max(skull(x, y, z), -(y + 0.62 + 0.12 * smooth(0, 0.6, z)), -Math.max(skull(x, y, z) + 0.06, -(y + 0.3)) * 0 - 9)
  const eyes = [1, -1].map((s) => within(place([s * 0.23, 0.05, 0.5], [s * 0.35, 0, 1], [s * 0.28, 1, 0]), box([0, 0, 0], [0.17, 0.045, 0.3], 0.03)))
  const slot = box([0, -0.32, 0.6], [0.035, 0.3, 0.3], 0.02)
  const holes = [1, -1].flatMap((s) => [0, 1, 2].map((i) => within(place([s * (0.17 + i * 0.09), -0.3 - (i % 2) * 0.08, 0.5], [s * 0.5, 0, 1]), seg([0, 0, -0.3], [0, 0, 0.3], 0.026))))
  const shell = carve(0.02, outside, ...eyes, slot, ...holes)
  const brow = (x, y, z) => Math.max(Math.abs(skull(x, y, z) - 0.02) - 0.045, Math.abs(y - 0.17 + 0.25 * smooth(0.35, 0, Math.abs(x)) * smooth(0, 0.4, z) - 0.05 * Math.abs(x)) - 0.055)
  const nose = (x, y, z) => Math.max(Math.abs(skull(x, y, z) - 0.03) - 0.05, Math.abs(x) - 0.06 - 0.03 * smooth(-0.1, 0.5, y), z < 0 ? 0.2 : -9, y - 0.72)
  const neck = (x, y, z) => Math.max(Math.abs(skull(x, y, z) - 0.02) - 0.05, Math.abs(y + 0.58 + 0.1 * smooth(0, 0.6, z)) - 0.055)
  const box3 = [[-0.7, -0.8, -0.72], [0.7, 0.86, 0.72]]
  const crest = tier === 1
    ? relief(soft([[-0.42, 0.1], [-0.52, 0.5], [-0.26, 0.82], [0.12, 0.86], [0.36, 0.68], [0.26, 0.6], [0, 0.66], [-0.3, 0.5]], 60), pillow(0.09, 0.08), plume, { cells: 80 })
    : Array.from({ length: 15 }, (_, i) => {
      const u = i / 14
      const a = lerp(38, 178, u) * RAD
      const from = [Math.cos(a) * 0.5, 0.12 + Math.sin(a) * 0.62, 0]
      const reach = 0.34 + 0.3 * Math.sin(u * 2.6)
      return tube([from, [from[0] * 1.35 - 0.06, from[1] + reach * 0.75, i % 2 ? 0.07 : -0.07], [from[0] * 1.5 - 0.34 - 0.2 * u, from[1] + reach * (0.72 - u * 0.75), i % 2 ? 0.1 : -0.1]], (v) => 0.115 * Math.sin(Math.PI * clamp(0.18 + v * 0.8)) + 0.004, plume, { rings: 16, sides: 8, flat: 0.6 })
    })
  const horn = (s) => tier === 3 && tube([[s * 0.5, 0.2, 0], [s * 0.82, 0.3, 0.02], [s * 1.0, 0.62, 0.02], [s * 0.92, 0.98, 0]], taper(0.13, 0.01, 0.7), trim, { ridge: 0.05 })
  return group(
    sculpted(shell, ...box3, 0.022, metal), sculpted(brow, ...box3, 0.02, trim), sculpted(neck, ...box3, 0.022, trim),
    tier > 1 && sculpted(nose, ...box3, 0.02, trim),
    ball(0.44, lines ?? M.ink, [0, -0.02, 0.02], [1, 1.15, 1]),
    put(crest, { turn: [0, -90, 0] }), horn(1), horn(-1),
    stone && put(gem(0.1, stone, { tall: 1.3 }), { at: [0, 0.27, 0.6], turn: [-20, 0, 0] }),
  )
}

/** The plates of the chest, with the shoulders. */
export function cuirass({ metal = M.steel, trim = M.gold, cloth = M.leather, stone, lines, tier = 1 } = {}) {
  const chest = blend(0.12,
    egg([0.22, 0.28, 0.1], [0.34, 0.36, 0.3]), egg([-0.22, 0.28, 0.1], [0.34, 0.36, 0.3]),
    seg([0, 0.1, 0], [0, -0.5, 0], 0.42, 0.36), egg([0, 0.5, -0.02], [0.52, 0.2, 0.26]))
  const neck = egg([0, 0.82, 0.05], [0.27, 0.26, 0.4])
  const cut = (x, y, z) => Math.max(chest(x, y, z), -(y + 0.66 + 0.1 * Math.abs(x)), -neck(x, y, z))
  const ab = (x, y, z) => cut(x, y, z) + 0.022 * smooth(0.02, 0, Math.abs(((y + 0.7) % 0.19) - 0.095)) * smooth(0.05, -0.05, y) * smooth(-0.02, -0.06, y + 0.02) + 0.02 * smooth(0.03, 0, Math.abs(x)) * smooth(0.5, 0.3, y)
  const band = (from, wide, high) => (x, y, z) => Math.max(Math.abs(chest(x, y, z) - 0.02) - 0.04, from(x, y, z) - wide, -neck(x, y, z) - high)
  const low = [[-0.75, -0.85, -0.5], [0.75, 0.86, 0.55]]
  const pauldron = (s) => {
    const shells = Array.from({ length: tier + 1 }, (_, i) => {
      const dome = egg([s * (0.66 + i * 0.05), 0.4 - i * 0.17, 0.02], [0.31 - i * 0.015, 0.27, 0.33])
      const open = (x, y, z) => Math.max(dome(x, y, z), -(y - 0.36 + i * 0.19), -dome(x, y, z) - 0.07)
      const rim = (x, y, z) => Math.max(Math.abs(dome(x, y, z) - 0.012) - 0.032, Math.abs(y - 0.37 + i * 0.19) - 0.035)
      const at = [[s > 0 ? 0.3 : -1.1, 0.05 - i * 0.19, -0.4], [s > 0 ? 1.1 : -0.3, 0.75 - i * 0.15, 0.42]]
      return [sculpted(open, ...at, 0.021, metal), sculpted(rim, ...at, 0.018, trim)]
    })
    return [shells, tier === 3 && [0, 1].map((k) => tube([[s * (0.66 + k * 0.17), 0.6 - k * 0.1, 0.04], [s * (0.8 + k * 0.24), 0.86 - k * 0.1, 0.04], [s * (0.84 + k * 0.3), 1.08 - k * 0.14, 0]], taper(0.09, 0.008), trim))]
  }
  return group(
    sculpted(ab, ...low, 0.02, metal),
    sculpted(band((x, y, z) => Math.abs(neck(x, y, z)) , 0.045, 0.05), ...low, 0.02, trim),
    sculpted(band((x, y) => Math.abs(y + 0.62 + 0.1 * Math.abs(x)), 0.055, 9), ...low, 0.02, trim),
    tier > 1 && sculpted(band((x, y) => Math.abs(y - 0.02 - 0.55 * Math.abs(x) + 0.1), 0.035, 9), ...low, 0.02, trim),
    pauldron(1), pauldron(-1),
    [-0.42, 0.42, -0.2, 0.2, 0].map((x) => put(relief([[-0.17, 0.14], [0.17, 0.14], [0.16, -0.18], [0, -0.3], [-0.16, -0.18]], pillow(0.05, 0.05), cloth, { cells: 50 }), { at: [x, -0.76 - (x ? 0 : 0.05), 0.38 - Math.abs(x) * 0.42], turn: [0, x * 70, 0] })),
    stone && put(gem(0.12, stone, { tall: 1.2 }), { at: [0, 0.22, 0.38] }),
    lines && [[0.24, 0.3], [-0.24, 0.3]].map(([x, y]) => put(relief(starred(4, 0.13, 0.03), slab(0.03, 0.02), lines, { cells: 40 }), { at: [x, y, 0.4], turn: [0, x * 60, 0] })),
  )
}

/** A boot seen from its side, the toe to the right. */
export function boot({ metal = M.steel, trim = M.gold, leather = M.leather, sole = M.darkLeather, stone, tier = 1, wing } = {}) {
  const leg = blend(0.14, seg([-0.3, 0.78, 0], [-0.26, -0.3, 0], 0.27, 0.22), seg([-0.28, -0.52, 0], [0.4, -0.66, 0], 0.27, 0.19), egg([0.42, -0.64, 0], [0.3, 0.2, 0.24]))
  const shape = (x, y, z) => Math.max(leg(x, y, z * 1.1), -(y + 0.82), y - 0.86)
  const low = [[-0.75, -1.02, -0.42], [0.85, 1.0, 0.42]]
  const plate = (region, high = 0.03) => (x, y, z) => Math.max(shape(x, y, z) - high, region(x, y, z), -shape(x, y, z) - 0.05)
  return group(
    sculpted(shape, ...low, 0.022, leather),
    sculpted((x, y, z) => Math.max(shape(x, y, z) - 0.045, Math.abs(y + 0.84) - 0.075), ...low, 0.022, sole),
    sculpted(plate((x, y) => -(x + 0.32 - 0.28 * smooth(-0.1, -0.5, y)) + (y < -0.46 ? 9 : 0)), ...low, 0.02, metal),
    tier > 1 && sculpted(plate((x, y) => Math.max(-(x - 0.1), -(y + 0.78))), ...low, 0.02, metal),
    tier > 1 && sculpted(plate((x, y) => Math.abs(x + y * 0.4 + 0.12) - 0.045, 0.05), [-0.2, -0.95, -0.42], [0.6, -0.25, 0.42], 0.018, trim),
    sculpted((x, y, z) => Math.max(shape(x, y, z) - 0.06, Math.abs(y - 0.78) - 0.075), ...low, 0.02, trim),
    [0.36, 0.0].map((y) => sculpted((x, y_, z) => Math.max(shape(x, y_, z) - 0.055, Math.abs(y_ - y - x * 0.15) - 0.05), [-0.75, y - 0.3, -0.42], [0.3, y + 0.3, 0.42], 0.018, tier === 3 ? trim : leather)),
    [0.36, 0.0].map((y) => put(block(0.13, 0.14, 0.06, trim, 0.02), { at: [-0.3, y - 0.04, 0.31] })),
    tier === 3 && [0, 1].map((i) => tube([[-0.02 + 0.02 * i, 0.62 - i * 0.42, 0], [0.16, 0.72 - i * 0.42, 0], [0.24, 0.94 - i * 0.42, 0]], taper(0.08, 0.006), trim)),
    stone && put(gem(0.1, stone), { at: [-0.12, 0.6, 0.24], turn: [0, 20, 0] }),
    wing && put(feathers(wing), { at: [-0.42, 0.1, 0.24], turn: [0, 0, 28], size: 0.72 }),
  )
}

/** A wing of feathers that opens to the left and up. */
export function feathers(paint = M.white, n = 7) {
  return group(Array.from({ length: n }, (_, i) => {
    const u = i / (n - 1)
    const long = lerp(1.15, 0.5, u)
    return put(relief(soft([[0, 0], [-0.4, 0.13], [-0.85, 0.12], [-1, 0], [-0.7, -0.1], [-0.3, -0.09]], 40), (d, x, y) => 0.03 + 0.03 * smooth(0.05, 0, Math.abs(y)) + 0.01 * Math.sin((x + Math.abs(y) * 1.5) * 45), paint, { cells: 60 }), { at: [0.05 * i, -0.12 * i, 0.03 * i], turn: [0, 0, lerp(-58, 14, u)], size: [long, long * 1.25, 1] })
  }), tube([[0.1, -0.7], [0.05, -0.3], [0, 0.08]], (u) => 0.09 + 0.02 * u, paint))
}

/** A wing of a dragon: fingers and skin. */
export function wing({ bone = M.bone, skin = M.red } = {}) {
  const root = [0.75, -0.7]
  const elbow = [0.35, 0.62]
  const tips = [[-0.98, 0.62], [-0.92, -0.05], [-0.52, -0.62], [0.12, -0.86]]
  const outline = [elbow, ...tips.flatMap((tip, i) => {
    const next = tips[i + 1] ?? root
    return [tip, [lerp(tip[0], next[0], 0.5) * 0.72 + root[0] * 0.12, lerp(tip[1], next[1], 0.5) * 0.72 + 0.03]]
  }).slice(0, -1), root]
  const fold = (x, y) => 0.1 * Math.sin(Math.atan2(y - elbow[1], x - elbow[0]) * 9) * Math.min(1, Math.hypot(x - elbow[0], y - elbow[1]))
  return group(
    relief(outline, (d) => 0.02 * clamp(d / 0.02), skin, { bend: fold }),
    tube([root, [0.7, 0], elbow], (u) => lerp(0.13, 0.08, u), bone),
    tips.map((tip) => tube([[...elbow, 0.04], [(elbow[0] + tip[0]) / 2 - 0.03, (elbow[1] + tip[1]) / 2 + 0.1, 0.14], [...tip, 0.02]], taper(0.062, 0.012, 0.7), bone)),
    tube([[...elbow, 0], [0.34, 0.8, 0.02], [0.2, 0.98, 0.02]], taper(0.07, 0.006), bone),
  )
}

// ---------------------------------------------------------------- bodies

/** An open hand, its palm to us, the fingers up. */
export function hand({ skin = M.skin, cuff = M.leather, trim = M.gold, glove } = {}) {
  const fingers = [[-0.27, 0.18, -0.36, 0.72, 0.085], [-0.09, 0.26, -0.12, 0.94, 0.092], [0.09, 0.26, 0.11, 0.92, 0.09], [0.25, 0.16, 0.33, 0.7, 0.08]]
  const bent = ([x0, y0, x1, y1, r]) => blend(0.02, seg([x0, y0, 0], [lerp(x0, x1, 0.45), lerp(y0, y1, 0.45), 0.03], r * 1.1, r), seg([lerp(x0, x1, 0.5), lerp(y0, y1, 0.5), 0.03], [x1, y1, 0.1], r, r * 0.86))
  const palm = blend(0.09, box([0, -0.08, 0], [0.31, 0.31, 0.12], 0.11), egg([0.2, -0.2, 0.1], [0.17, 0.24, 0.12]), egg([-0.18, -0.16, 0.08], [0.13, 0.26, 0.1]), seg([0, -0.3, 0], [0, -0.7, 0], 0.2, 0.19))
  const thumb = blend(0.03, seg([0.24, -0.16, 0.04], [0.47, 0.1, 0.12], 0.11, 0.095), seg([0.47, 0.1, 0.12], [0.55, 0.36, 0.14], 0.092, 0.078))
  const field = blend(0.035, palm, thumb, ...fingers.map(bent))
  return group(
    sculpted(field, [-0.55, -0.9, -0.3], [0.75, 1.1, 0.4], 0.021, glove ?? skin),
    turned([[0.2, -0.48], [0.27, -0.55], [0.3, -0.8], [0.32, -1.1], [0.24, -1.14]], cuff), turned([[0.22, -0.46], [0.3, -0.5], [0.3, -0.58], [0.24, -0.6]], trim),
  )
}

/** A closed fist, its knuckles up and to us. */
export function fist({ skin = M.stone, cuff = M.bronze, step = 0.024, chips = 0 } = {}) {
  const back = blend(0.08, box([0, 0.05, -0.06], [0.42, 0.36, 0.24], 0.16), seg([0, -0.3, -0.04], [0, -1.0, -0.04], 0.27, 0.31))
  const fingers = [-0.33, -0.11, 0.11, 0.32].map((x, i) => blend(0.03, seg([x, 0.38 - Math.abs(i - 1.3) * 0.035, 0.04], [x, 0.3, 0.3], 0.128, 0.122), seg([x, 0.28, 0.32], [x * 0.96, -0.02, 0.3], 0.12, 0.108)))
  const thumb = blend(0.03, seg([0.42, -0.22, 0.16], [0.3, -0.12, 0.4], 0.13, 0.125), seg([0.3, -0.12, 0.4], [-0.06, -0.05, 0.45], 0.12, 0.105))
  let field = (x, y, z) => Math.min(blendOf(x, y, z), fingers[0](x, y, z), fingers[1](x, y, z), fingers[2](x, y, z), fingers[3](x, y, z), thumb(x, y, z))
  const blendOf = back
  if (chips) field = rough(field, chips, 5)
  return group(sculpted(field, [-0.62, -1.05, -0.45], [0.66, 0.66, 0.66], step, skin), cuff && turned([[0.3, -0.52], [0.36, -0.58], [0.37, -0.78], [0.33, -0.84]], cuff))
}

export function skull({ paint = M.bone, eyes = M.ink, horns, teeth = true, jaw = 0 } = {}) {
  const head = blend(0.09, egg([0, 0.32, -0.08], [0.58, 0.52, 0.6]), box([0, -0.2, 0.16], [0.3, 0.26, 0.3], 0.12), ...[1, -1].flatMap((s) => [
    // The bones of the cheeks and those over the eyes, that meet lower in the middle.
    seg([s * 0.18, -0.13, 0.44], [s * 0.47, 0.0, 0.2], 0.085, 0.12), seg([s * 0.08, 0.12, 0.52], [s * 0.46, 0.27, 0.32], 0.1, 0.085),
  ]))
  const sockets = [1, -1].map((s) => within(place([s * 0.245, 0.04, 0.55], [s * 0.18, 0, 1], [s * 0.35, 1, 0]), egg([0, 0, 0], [0.185, 0.15, 0.34])))
  const nose = blend(0.02, seg([0, -0.08, 0.6], [0.075, -0.24, 0.6], 0.025, 0.055), seg([0, -0.08, 0.6], [-0.075, -0.24, 0.6], 0.025, 0.055))
  const under = [1, -1].flatMap((s) => [egg([s * 0.42, -0.32, 0.3], [0.17, 0.2, 0.3]), egg([s * 0.6, 0.22, 0.22], [0.1, 0.26, 0.2]),
    seg([s * 0.2, 0.86, 0.36], [s * 0.28, 0.6, 0.5], 0.012), seg([s * 0.28, 0.6, 0.5], [s * 0.2, 0.46, 0.56], 0.012)].slice(0, s > 0 ? 4 : 2))
  const lower = blend(0.06, seg([-0.33, -0.36 - jaw, 0.06], [-0.2, -0.62 - jaw, 0.36], 0.09, 0.1), seg([0.33, -0.36 - jaw, 0.06], [0.2, -0.62 - jaw, 0.36], 0.09, 0.1), seg([-0.18, -0.63 - jaw, 0.36], [0.18, -0.63 - jaw, 0.36], 0.12))
  const row = (y, h, n, bow) => Array.from({ length: n }, (_, i) => {
    const u = i / (n - 1) - 0.5
    return put(block(0.085, h, 0.09, paint, 0.02), { at: [u * 0.52, y, 0.47 - bow * u * u], turn: [0, u * 60, 0] })
  })
  return group(
    sculpted(carve(0.04, head, ...sockets, nose, ...under), [-0.75, -0.62, -0.75], [0.75, 0.95, 0.75], 0.024, paint),
    sculpted(lower, [-0.5, -0.85 - jaw, -0.1], [0.5, -0.2 - jaw, 0.55], 0.022, paint),
    [1, -1].map((s) => [ball(0.15, M.ink, [s * 0.245, 0.04, 0.26]), ball(0.062, eyes, [s * 0.235, 0.045, 0.4])]),
    ball(0.09, M.ink, [0, -0.16, 0.36]), teeth && [row(-0.42, 0.15, 6, 0.55), row(-0.53 - jaw, 0.12, 6, 0.55)],
    horns && [1, -1].map((s) => tube([[s * 0.42, 0.52, 0.1], [s * 0.78, 0.66, 0.16], [s * 0.98, 0.98, 0.2]], taper(0.15, 0.01), horns, { ridge: 0.06 })),
  )
}

export const HEART = soft(mirrored([[0, 0.52], [0.24, 0.8], [0.56, 0.84], [0.84, 0.58], [0.84, 0.18], [0.56, -0.3], [0, -0.86]]), 110)
export const heart = (paint = M.red, thick = 0.38) => relief(HEART, pillow(thick, 0.55), paint)
export const CROSS = [[-0.24, 0.84], [0.24, 0.84], [0.24, 0.24], [0.84, 0.24], [0.84, -0.24], [0.24, -0.24], [0.24, -0.84], [-0.24, -0.84], [-0.24, -0.24], [-0.84, -0.24], [-0.84, 0.24], [-0.24, 0.24]]
export const BOLT = [[0.18, 1.0], [-0.52, -0.02], [-0.08, 0.02], [-0.34, -1.0], [0.52, 0.2], [0.08, 0.16], [0.5, 1.0]]
export const DROP = soft([[0, 1.0], [0.18, 0.55], [0.5, 0.05], [0.58, -0.4], [0.32, -0.82], [0, -0.92], [-0.32, -0.82], [-0.58, -0.4], [-0.5, 0.05], [-0.18, 0.55]], 90)
export const drop = (paint) => relief(DROP, pillow(0.4, 0.45), paint)
export const FLAME = soft([[0, -0.9], [0.42, -0.76], [0.6, -0.4], [0.52, 0], [0.36, 0.22], [0.34, 0.44], [0.2, 0.3], [0.14, 0.6], [-0.04, 1.0], [-0.12, 0.62], [-0.3, 0.3], [-0.4, 0.46], [-0.52, 0.06], [-0.6, -0.4], [-0.42, -0.76]], 120)
export const sign = (outline, paint, thick = 0.16, bevel = 0.12, options = {}) => relief(outline, slab(thick, bevel), paint, options)

// ---------------------------------------------------------------- glass, food, stones

/** Bottles: `round`, `tall`, `square`. What is inside is `liquid`. */
export function bottle({ shape = 'round', liquid = 0xe02a30, glow = 0.5, trim = M.gold, cork = M.wood, sign: mark, signPaint = () => M.light(0xffd884, 1) } = {}) {
  const body = {
    round: [[0, -0.86], [0.42, -0.84], [0.64, -0.6], [0.68, -0.3], [0.56, 0], [0.3, 0.2], [0.2, 0.34]],
    tall: [[0, -0.92], [0.34, -0.9], [0.4, -0.78], [0.4, -0.2], [0.38, 0.1], [0.24, 0.3], [0.18, 0.42]],
    square: [[0, -0.86], [0.5, -0.84], [0.6, -0.74], [0.62, -0.2], [0.58, 0.02], [0.3, 0.16], [0.22, 0.34]],
    flask: [[0, -0.88], [0.6, -0.86], [0.7, -0.74], [0.6, -0.5], [0.32, 0.0], [0.2, 0.2], [0.18, 0.4]],
  }[shape]
  const juice = matter(liquid, { gloss: 1, grain: 2.4, dark: new THREE.Color(liquid).multiplyScalar(0.35), light: new THREE.Color(liquid).lerp(new THREE.Color(1, 0.95, 0.8), 0.6) })
  const top = body.at(-1)
  const wide = Math.max(...body.map(([r]) => r))
  return group(
    turned(body, juice, { sides: 64 }),
    // The surface of the liquid, that has light of its own.
    glow && ball(wide * 0.5, M.light(liquid, 0.9 + glow), [0, -0.42, wide * 0.52], [1, 0.8, 0.2]),
    turned([[top[0], top[1] - 0.04], [top[0] * 1.02, top[1] + 0.16], [top[0] * 1.5, top[1] + 0.2], [top[0] * 1.5, top[1] + 0.28], [top[0], top[1] + 0.3]], matter(0xb8d4e4, { gloss: 1, metal: 0.4, grain: 2 })),
    turned([[top[0] * 1.02, top[1] - 0.08], [top[0] * 1.42, top[1] - 0.03], [top[0] * 1.3, top[1] + 0.05], [top[0], top[1] + 0.08]], trim),
    turned([[top[0] * 0.92, top[1] + 0.2], [top[0] * 0.98, top[1] + 0.4], [top[0] * 0.8, top[1] + 0.47], [0, top[1] + 0.48]], cork),
    turned([[wide * 0.7, -0.92], [wide * 0.9, -0.9], [wide * 0.92, -0.8], [wide * 0.76, -0.76]], trim),
    mark && put(relief(mark, slab(0.07, 0.04), signPaint, { cells: 70 }), { at: [0, -0.36, wide * 0.97], size: 0.4 }),
  )
}

/** A log with its cut end to us. */
export function log({ bark = M.wood, heartwood = 0xe8b878, rings = 0xa86a38, ember } = {}) {
  const face = matter(heartwood, { gloss: 0.1, grain: 8 })
  const line = matter(rings, { gloss: 0.1, grain: 8 })
  const skin = (x, y, z) => {
    const a = Math.atan2(y, x)
    const r = Math.hypot(x, y)
    return Math.max(r - 0.44 - 0.03 * Math.sin(a * 9 + z * 1.5) - 0.018 * Math.sin(a * 23 + z * 4) , Math.abs(z) - 1.0) * 0.8
  }
  return group(
    sculpted(skin, [-0.55, -0.55, -1.05], [0.55, 0.55, 1.05], 0.03, bark),
    put(relief(circle(0.4, 50), slab(0.05, 0.02), face, { back: 0 }), { at: [0, 0, 0.985] }),
    [0.31, 0.21, 0.11].map((r) => put(hoop(r, 0.013, line), { at: [0.01, -0.01, 1.04] })),
    ember && [put(relief(circle(0.27, 40), slab(0.06, 0.05), ember, { back: 0 }), { at: [0, 0, 1.0] }), [0, 1, 2, 3].map((i) => {
      const a = 0.4 + i * 0.75
      return tube([[Math.cos(a) * 0.46, Math.sin(a) * 0.46, 0.9], [Math.cos(a + 0.16) * 0.47, Math.sin(a + 0.16) * 0.47, 0.35], [Math.cos(a - 0.05) * 0.46, Math.sin(a - 0.05) * 0.46, -0.2], [Math.cos(a + 0.1) * 0.46, Math.sin(a + 0.1) * 0.46, -0.8]], (u) => 0.035 * Math.sin(Math.PI * clamp(u, 0.03, 0.97)), ember)
    })],
    // A branch that was cut.
    put(turned([[0.13, 0], [0.11, 0.2], [0.1, 0.22], [0, 0.22]], bark), { at: [0.12, 0.38, -0.1], turn: [10, 0, -14] }),
  )
}

/** A heap of stones. */
export const heap = (paint, seed = 1, size = 1) => group(
  put(rock(seed, paint, { size: [0.74, 0.62, 0.55], points: 46, rough: 0.2 }), { at: [-0.08, 0.1, 0], turn: [10, 20, -12] }),
  put(rock(seed + 1, paint, { size: [0.5, 0.4, 0.42], points: 36, rough: 0.2 }), { at: [0.48, -0.3, 0.3], turn: [0, 40, 14] }),
  put(rock(seed + 2, paint, { size: [0.48, 0.36, 0.4], points: 36, rough: 0.2 }), { at: [-0.48, -0.36, 0.34], turn: [20, 10, 0] }),
  put(rock(seed + 3, paint, { size: [0.26, 0.21, 0.22], points: 26 }), { at: [0.06, -0.5, 0.66], turn: [0, 0, 20] }),
  put(rock(seed + 4, paint, { size: [0.2, 0.16, 0.18], points: 22 }), { at: [0.62, 0.18, 0.2], turn: [0, 0, 40] }),
  put(rock(seed + 5, paint, { size: [0.13, 0.1, 0.12], points: 20 }), { at: [0.42, -0.62, 0.72], turn: [0, 30, 20] }),
)
/** Pieces of `metal` that come out of the heap. */
export function nuggets(metal, spots, seed = 5) {
  return group(spots.map(([x, y, z, r], i) => put(rock(seed + i, metal, { size: [r, r * 0.8, r * 0.8], points: 14, rough: 0.15 }), { at: [x, y, z], turn: [i * 40, i * 70, i * 25] })))
}

/** A bowl with something in it. */
export const bowl = ({ paint = M.wood, trim = M.copper, inside = 0xb8763a, tilt = 24 } = {}) => put(group(
  turned([[0, -0.62], [0.34, -0.6], [0.4, -0.52], [0.66, -0.3], [0.84, 0.06], [0.9, 0.16], [0.84, 0.2], [0.76, 0.08]], paint, { sides: 64 }),
  turned([[0.82, 0.08], [0.93, 0.1], [0.94, 0.2], [0.84, 0.22]], trim, { sides: 64 }),
  mesh(new THREE.CircleGeometry(0.8, 60).rotateX(-Math.PI / 2).translate(0, 0.1, 0), matter(inside, { gloss: 0.8, grain: 5 })),
), { turn: [tilt, 0, 0] })

export const STAR = starred(5, 0.95, 0.42)
export const SHIELD = HEATER

/** A leg of meat on its bone. */
export const meat = () => group(
  sculpted(rough(blend(0.12, egg([0, 0.28, 0], [0.5, 0.56, 0.44]), seg([0, 0, 0], [0, -0.42, 0], 0.3, 0.13)), 0.06, 4), [-0.62, -0.66, -0.56], [0.62, 0.95, 0.56], 0.026, matter(0x9a4a22, { dark: 0x4a1a12, light: 0xe89a4c, gloss: 0.7, grain: 5 })),
  tube([[0, -0.3], [0, -0.95]], 0.08, M.bone), ball(0.11, M.bone, [-0.08, -1.0, 0]), ball(0.11, M.bone, [0.08, -1.0, 0]),
)
/** A round loaf with cuts, white on top. */
export function bread() {
  const loaf = egg([0, 0, 0], [0.92, 0.5, 0.62])
  const cuts = [-0.42, 0, 0.42].map((x) => seg([x - 0.12, 0.52, 0.42], [x + 0.12, 0.54, -0.42], 0.075))
  const shape = carve(0.05, (x, y, z) => Math.max(loaf(x, y, z), -(y + 0.32)), ...cuts)
  const top = (x, y, z) => Math.max(shape(x, y, z) - 0.04, -(y - 0.2 - 0.12 * Math.sin(Math.atan2(z, x) * 7) - 0.05 * Math.sin(Math.atan2(z, x) * 13)))
  return group(
    sculpted(shape, [-1, -0.5, -0.7], [1, 0.6, 0.7], 0.026, matter(0xc87a34, { dark: 0x7a3c18, light: 0xf4bc6c, gloss: 0.3, grain: 5 })),
    sculpted(top, [-1, -0.1, -0.72], [1, 0.65, 0.72], 0.024, matter(0xd8f0ff, { dark: 0x7cb0e0, light: 0xffffff, gloss: 0.7, grain: 5 })),
  )
}

/** A mushroom, its foot at zero. */
export const mushroom = ({ cap = M.red, foot = M.bone, spots = M.white, size = 1 } = {}) => put(group(
  turned([[0, 0], [0.24, 0.02], [0.19, 0.2], [0.15, 0.5], [0.18, 0.72], [0, 0.74]], foot),
  turned([[0.1, 0.64], [0.42, 0.56], [0.62, 0.6], [0.6, 0.76], [0.42, 1.0], [0.16, 1.14], [0, 1.16]], cap),
  spots && [[0, 0.42], [50, 0.3], [-55, 0.34], [18, 0.82], [-24, 0.78], [85, 0.7], [-88, 0.66]].map(([a, u]) => {
    const [r, y] = [lerp(0.58, 0.2, u), lerp(0.74, 1.1, u)]
    return ball(0.085, spots, [Math.sin(a * RAD) * r, y, Math.cos(a * RAD) * r], [1, 0.9, 0.9])
  }),
), { size })

export function link(paint = M.iron, { long = 0.34, wide = 0.22, thick = 0.075 } = {}) {
  const points = Array.from({ length: 33 }, (_, i) => {
    const a = (i / 32) * Math.PI * 2
    return [Math.cos(a) * wide, Math.sin(a) * wide + (Math.sin(a) >= 0 ? 1 : -1) * (long - wide), 0]
  })
  return tube(points, thick, paint, { rings: 60 })
}
/** A chain along some points. */
export function chain(points, paint = M.iron, { size = 1, gap = 0.42 } = {}) {
  const curve = new THREE.CatmullRomCurve3(points.map(([x, y, z = 0]) => new THREE.Vector3(x, y, z)), false, 'centripetal')
  const n = Math.round(curve.getLength() / (gap * size))
  return group(Array.from({ length: n }, (_, i) => {
    const [p, t] = [curve.getPointAt((i + 0.5) / n), curve.getTangentAt((i + 0.5) / n)]
    return put(put(link(paint), { turn: [0, i % 2 ? 72 : 12, 0] }), { at: p.toArray(), turn: [0, 0, Math.atan2(t.y, t.x) / RAD - 90], size })
  }))
}

/** A stone that burns: dark, with cracks of light. */
export function meteorite({ stone = M.black, core = M.light(0xff6a14, 1.8), seed = 3, r = 0.6 } = {}) {
  const roll = dice(seed * 71)
  return group(ball(r * 0.86, core), Array.from({ length: 30 }, (_, i) => {
    const y = 1 - (2 * (i + 0.5)) / 30
    const a = i * 2.39996
    const s = Math.sqrt(1 - y * y)
    const [x, z] = [Math.cos(a) * s, Math.sin(a) * s]
    return put(rock(seed + i, stone, { size: [r * 0.3, r * 0.3, r * 0.26], points: 12, rough: 0.2 }), { at: [x * r * 0.8, y * r * 0.8, z * r * 0.8], turn: [roll(0, 360), roll(0, 360), 0] })
  }))
}

export const claw = (paint = M.bone, wide = 0.15) => tube([[0, -0.9, 0], [0.12, -0.3, 0.1], [0.1, 0.3, 0.1], [-0.14, 0.9, 0]], taper(wide, 0.005, 0.7), paint, { flat: 0.8 })
export const horseshoeStar = (paint, points = 5) => relief(starred(points, 1, 0.45), (d) => d * 0.75, paint)
export const crystals = (paint, seed = 1) => group(
  put(crystal(1.7, 0.27, paint, { seed }), { at: [0, -0.9, 0], turn: [0, 0, 4] }), put(crystal(1.2, 0.2, paint, { seed: seed + 1 }), { at: [0.24, -0.9, 0.1], turn: [0, 0, -24] }),
  put(crystal(1.15, 0.2, paint, { seed: seed + 2 }), { at: [-0.24, -0.9, 0.12], turn: [0, 0, 27] }), put(crystal(0.7, 0.15, paint, { seed: seed + 3 }), { at: [0.12, -0.9, 0.3], turn: [24, 0, -8] }),
)

/** A hand mirror without a handle: an oval of glass in a rich frame. */
export function mirror({ trim = M.gold, glass = 0x7ad0f0, glow = 0.9, stone = 0xb050ff } = {}) {
  const oval = circle(0.62, 70, [0, 0], 1.38)
  return group(
    relief(oval, slab(0.05, 0.05), matter(glass, { glow, dark: new THREE.Color(glass).multiplyScalar(0.18), light: 0xffffff, grain: 1.6, long: 0.6 }), { back: 0 }),
    frame(circle(0.76, 80, [0, 0], 1.3), 0.17, 0.13, trim), Array.from({ length: 12 }, (_, i) => {
      const a = (i / 12) * Math.PI * 2
      return ball(0.055, trim, [Math.cos(a) * 0.76, Math.sin(a) * 0.99, 0.02])
    }),
    relief(soft([[0, 0.9], [0.26, 0.98], [0.2, 1.12], [0.34, 1.2], [0, 1.34], [-0.34, 1.2], [-0.2, 1.12], [-0.26, 0.98]], 50), pillow(0.1, 0.1), trim, { cells: 60 }),
    put(gem(0.1, M.gem(stone)), { at: [0, 1.1, 0.1] }),
  )
}

/** A white mask of the theatre. `mood` below zero is sad. */
export function mask({ paint = M.white, trim = M.gold, eyes = M.ink, tear = M.gold, mood = -1, broken = false } = {}) {
  const outline = soft(mirrored([[0, 0.96], [0.42, 0.88], [0.66, 0.52], [0.64, 0], [0.46, -0.54], [0.2, -0.88], [0, -0.96]]), 90)
  const eye = (s) => soft([[s * 0.1, 0.14], [s * 0.24, 0.27], [s * 0.44, 0.22 + mood * 0.08], [s * 0.34, 0.07], [s * 0.2, 0.05]], 30)
  const lips = soft([[-0.26, -0.5 + mood * 0.1], [0, -0.47], [0.26, -0.5 + mood * 0.1], [0.12, -0.56 - Math.max(mood, 0) * 0.08], [0, -0.58], [-0.12, -0.56 - Math.max(mood, 0) * 0.08]], 40)
  const bend = (x, y) => 0.46 - 0.62 * x * x - 0.2 * y * y + 0.2 * smooth(0.14, 0, Math.abs(x)) * smooth(-0.32, -0.12, y) * smooth(0.5, 0.1, y) - 0.07 * smooth(0.22, 0, Math.hypot(Math.abs(x) - 0.27, y - 0.16))
  const crack = broken ? [[[0.1, 1.1], [0.02, 0.62], [0.16, 0.4], [0.02, 0.1], [0.14, -0.2], [-0.02, -0.5], [0.08, -1.1], [0.14, -1.1], [0.05, -0.5], [0.21, -0.2], [0.09, 0.1], [0.24, 0.42], [0.1, 0.62], [0.2, 1.1]]] : []
  return group(
    relief(outline, slab(0.04, 0.05), paint, { holes: [eye(1), eye(-1), lips, ...crack], bend, back: 0, cells: 170 }),
    frame(outline, 0.07, 0.07, trim, { bend, back: 0, holes: crack }),
    put(ball(0.6, eyes, [0, 0, 0], [0.8, 1.2, 0.2]), { at: [0, 0, -0.1] }),
    tear && [1, -1].map((s) => put(relief(DROP, pillow(0.3, 0.4), tear, { cells: 50 }), { at: [s * 0.3, -0.16, bend(0.3, -0.16) + 0.05], size: 0.15 })),
  )
}

/** An hourglass. */
export const hourglass = ({ trim = M.gold, glass = 0xc79aff, sand = M.light(0xffd060, 1.5) } = {}) => group(
  turned([[0.02, 0], [0.12, 0.08], [0.42, 0.36], [0.5, 0.6], [0.44, 0.76]], matter(glass, { gloss: 1, metal: 0.3, grain: 2 })), turned([[0.44, -0.76], [0.5, -0.6], [0.42, -0.36], [0.12, -0.08], [0.02, 0]], matter(glass, { gloss: 1, metal: 0.3, grain: 2 })),
  ball(0.3, sand, [0, 0.42, 0.24], [1, 0.7, 0.75]), ball(0.4, sand, [0, -0.6, 0.18], [1, 0.45, 0.9]), tube([[0, 0.2, 0.2], [0, -0.45, 0.3]], 0.025, sand),
  [1, -1].map((s) => turned([[0, s * 0.96], [0.56, s * 0.96], [0.64, s * 0.88], [0.6, s * 0.78], [0, s * 0.76]], trim)),
  [30, 150, 270].map((a) => tube([[Math.cos(a * RAD) * 0.55, -0.8, Math.sin(a * RAD) * 0.55], [Math.cos(a * RAD) * 0.55, 0.8, Math.sin(a * RAD) * 0.55]], 0.05, trim)),
)

/** A tentacle, a root, a tongue. */
export const limb = (points, wide, paint, options) => tube(points, taper(wide, 0.02, 0.75), paint, options)

export function banner({ cloth = M.red, trim = M.gold, pole = M.wood, mark = starred(4, 0.34, 0.12) } = {}) {
  const flag = [[-0.5, 0.72], [0.5, 0.72], [0.5, -0.5], [0.26, -0.86], [0.1, -0.56], [-0.02, -0.96], [-0.2, -0.6], [-0.36, -0.84], [-0.5, -0.46]]
  const wave = (x, y) => 0.07 * Math.sin(y * 5 + x * 3) * smooth(0.8, -0.4, y) + 0.05 * Math.sin(x * 9 + y * 2)
  return group(
    relief(flag, slab(0.03, 0.02), cloth, { bend: wave }), frame(flag, 0.06, 0.05, trim, { bend: wave }), relief(mark, slab(0.07, 0.04), trim, { bend: wave }),
    tube([[-0.66, 0.78], [0.66, 0.78]], 0.055, pole), tube([[0, 1.0, -0.1], [0, -1.1, -0.1]], 0.05, pole),
    [-0.68, 0.68].map((x) => ball(0.085, trim, [x, 0.78, 0])), put(turned([[0.02, 0], [0.09, 0.05], [0.06, 0.16], [0, 0.3]], trim), { at: [0, 0.96, -0.1] }),
  )
}

/** Four flat stones around a light, for what guards. */
export const slabs = (paint, spots) => group(spots.map(([x, y, z, w, h, turn = 0], i) => put(rock(40 + i, paint, { size: [w, h, 0.2], points: 22, rough: 0.12 }), { at: [x, y, z], turn: [0, 0, turn] })))
export { ringField }
