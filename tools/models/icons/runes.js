/**
 * The runes, and the seals behind the weapons. Each has its own outline, so that nobody needs
 * the colours to tell them apart: a diamond with a flame, a square with a mountain, a circle
 * with a sun, a triangle with an eye. The outlines are those that `render/atlas.rs` expects.
 */
import { M, ball, circle, frame, group, matter, put, relief, rock, slab, soft } from './kit.js'
import { FLAME } from './things.js'

const cornered = (r, cut) => [[-r + cut, -r], [r - cut, -r], [r, -r + cut], [r, r - cut], [r - cut, r], [-r + cut, r], [-r, r - cut], [-r, -r + cut]]
const OUTLINES = [
  [[0, 0.95], [0.95, 0], [0, -0.95], [-0.95, 0]],
  cornered(0.84, 0.13),
  circle(0.92, 60),
  [[0, 0.88], [0.96, -0.87], [-0.96, -0.87]],
  cornered(0.84, 0.42),
]
const MOUNTAIN = [[-0.74, -0.42], [-0.3, 0.3], [-0.12, 0.06], [0.2, 0.62], [0.74, -0.42]]
const EYE = soft([[-0.62, 0], [-0.3, 0.27], [0, 0.35], [0.3, 0.27], [0.62, 0], [0.3, -0.27], [0, -0.35], [-0.3, -0.27]], 70)

const LOOKS = [
  { stone: 0x6a1a1c, metal: M.copper, light: 0xff8a1c, seal: 0x4a1016 },
  { stone: 0x6b4a34, metal: () => matter(0xc9a070, { dark: 0x70503a, light: 0xf6dcae, metal: 0.4, gloss: 0.5 }), light: 0xffd898, seal: 0x40281e },
  { stone: 0xa86a18, metal: M.gold, light: 0xfff0a0, seal: 0x54340e },
  { stone: 0x45209a, metal: () => matter(0x9a78e8, { dark: 0x3a2480, light: 0xe0ccff, metal: 0.7, gloss: 0.8 }), light: 0xd49cff, seal: 0x26124e },
  { stone: 0x343040, metal: M.dark, light: 0x8a90a8, seal: 0x1d1a26 },
]
const grey = (dark) => () => matter(dark ? 0x4c4a54 : 0x85838e, { dark: dark ? 0x26242c : 0x48464f, light: dark ? 0x74727c : 0xb8b6bf, gloss: 0.15, grain: 6 })

/** Where a broken one has split, and the corner that it has lost. */
const CRACK = [[-0.14, 1.2], [-0.27, 0.62], [0.06, 0.2], [-0.16, -0.24], [0.1, -0.6], [-0.1, -1.2], [0.0, -1.2], [0.19, -0.6], [-0.06, -0.24], [0.16, 0.2], [-0.17, 0.6], [-0.03, 1.2]]
const SPLIT = [[0.1, 0.17], [0.42, 0.46], [0.46, 0.4], [0.14, 0.09]]
const LOST = [[1.2, 0.1], [0.78, 0.0], [0.62, -0.26], [0.36, -0.42], [0.26, -0.7], [0.06, -1.2], [1.2, -1.2]]

function signOf(kind, paint, size, holes) {
  const put_ = (outline, options = {}) => relief(outline.map(([x, y]) => [x * size, y * size]), slab(0.07, 0.05), paint, { cells: 90, holes, ...options })
  const low = kind === 3 ? -0.22 : 0
  const made = [
    () => put_(FLAME.map(([x, y]) => [x * 0.95, y])),
    () => put_(MOUNTAIN.map(([x, y]) => [x, y - 0.08])),
    () => group(put_(circle(0.36, 40)), Array.from({ length: 8 }, (_, i) => put_([[-0.12, 0.48], [0.12, 0.48], [0, i % 2 ? 0.8 : 1.0]].map(([u, v]) => {
      const a = (i / 8) * Math.PI * 2
      return [u * Math.cos(a) - v * Math.sin(a), u * Math.sin(a) + v * Math.cos(a)]
    }), { cells: 34 }))),
    () => group(put_(EYE.map(([x, y]) => [x, y + low]), { holes: [...(holes ?? []), circle(0.2 * size, 30, [0, low * size])] }), put_(circle(0.12, 24, [0, low]), { cells: 30 })),
  ][kind]
  return made?.()
}

/** A rune: a cut stone in a frame, with its sign lit from the inside. */
export function token(p, kind, broken = false) {
  const look = LOOKS[kind]
  const outline = OUTLINES[kind]
  const holes = broken ? [CRACK, SPLIT, LOST] : []
  const stone = broken ? grey(true) : () => matter(look.stone, { gloss: 0.5, grain: 4 })
  p.isWhole = false
  p.add(group(
    relief(outline, slab(0.14, 0.07), stone, { holes }), frame(outline, 0.17, 0.25, broken ? grey(false) : look.metal, { holes, cells: 150 }),
    put(signOf(kind, broken ? grey(false) : () => M.light(look.light, 1.35), kind === 1 ? 0.72 : 0.64, holes), { at: [0, 0, 0.12] }),
    broken && put(rock(5, grey(false), { size: [0.13, 0.1, 0.1] }), { at: [0.62, -0.66, 0.1], turn: [0, 0, 30] }),
  ), { turn: [0, 0, 0], size: kind === 0 ? 1.02 : 1 })
  if (!broken) p.glow(['fire', 'gold', 'holy', 'arcane'][kind], [0, 0, 0.5], 0.6, 0.35)
}

/** What lies behind a weapon in the windows: calm, so that the weapon is seen. */
function seal(p, kind, broken = false) {
  const look = LOOKS[kind]
  const outline = OUTLINES[kind]
  const holes = broken ? [CRACK, SPLIT, LOST] : []
  const plate = broken ? grey(true) : () => matter(look.seal, { gloss: 0.25, grain: 5 })
  const metal = broken ? grey(false) : look.metal
  const inner = outline.map(([x, y]) => [x * 0.62, y * 0.62 - (kind === 3 ? 0.11 : 0)])
  p.brush = 5
  p.isWhole = false
  p.add(group(
    relief(outline, slab(0.06, 0.04), plate, { holes, cells: 200 }), frame(outline, 0.1, 0.14, metal, { holes, cells: 230 }),
    frame(inner, 0.028, 0.085, broken ? grey(false) : kind === 4 ? M.dark : () => matter(look.light, { dark: look.stone, gloss: 0.4 }), { holes, cells: 230 }),
    kind < 4 && !broken && (kind === 1 ? [[0, 0.84], [0.84, 0], [0, -0.84], [-0.84, 0]] : outline.filter((_, i) => kind !== 2 || i % 15 === 0)).map(([x, y]) => {
      const u = kind === 2 ? 0.945 : 0.93
      return ball(0.055, () => M.light(look.light, 1.1), [x * u, y * u - (kind === 3 ? 0.02 : 0), 0.13])
    }),
  ))
  p.light.power = 1.6
}

const NAMES = ['Fire', 'Stone', 'Holy', 'Arcane']
export const RUNES = Object.fromEntries([
  ...NAMES.flatMap((name, i) => [[name, (p) => token(p, i)], [`${name}Broken`, (p) => token(p, i, true)]]),
  ...NAMES.flatMap((name, i) => [[`seal${name}`, (p) => seal(p, i)], [`seal${name}Broken`, (p) => seal(p, i, true)]]),
  ['sealNone', (p) => seal(p, 4)],
])
