/** Chests, ways between the floors, and small things: who plays clicks on most of them. */
import { blend, crease, egg, hex, melt, mix, noise, seg, smooth } from '../sculpt.js'
import { course } from './houses.js'
import { crystal } from './strongholds.js'
import {
  BRONZE, CANVAS, cloth, COAL, DARK, GLOW, glowing, GOLD, IRON, NIGHT, PALE, PLANK, put, ROPE, shingles, STONE, TIMBER, Works,
} from './joiner.js'

const { PI, cos, sin } = Math
const TREASURE = glowing(0xa85a14, 0xf0a02c, 0xffe27a)
const RED = glowing(0x7a1024, 0xe0344a, 0xffa0a0)
const ICE = glowing(0x1c50d8, 0x35c0ff, 0xd8fbff)
const CHEST = shingles(0x44202a, 0x8a4030, 0xc87a48)
const STEEL = { ...IRON, dark: hex(0x20243a), base: hex(0x46526e), light: hex(0x8492a8) }

// ---------------------------------------------------------------- chests

/** A round lid of boards along x, and bands around it. Its back is at zero, and it goes towards +z. */
function vaulted(works, { wide, deep, tall, dye, bands, count = 6 }) {
  const at = (angle, out = 0) => [deep / 2 - cos(angle) * (deep / 2 + out), 0.03 + sin(angle) * (tall - 0.03 + out)]
  const arc = (n, x, half, thick, out, paint, chips) => {
    for (let i = 0; i < n; i++) {
      const [[z0, y0], [z1, y1]] = [at((i / n) * PI, out), at(((i + 1) / n) * PI, out)]
      works.chunk([half, thick, Math.hypot(z1 - z0, y1 - y0) / 2 + thick * 0.3], paint, {
        at: put([x, (y0 + y1) / 2, (z0 + z1) / 2], [(Math.atan2(y0 - y1, z1 - z0) * 180) / PI, 0, 0]), chips, sharp: 10, light: works.random(-0.1, 0.1),
      })
    }
  }
  arc(count, 0, wide / 2, 0.035, -0.035, dye, 3)
  for (const x of bands) arc(5, x, 0.055, 0.03, -0.004, BRONZE, 1)
  for (const x of bands) for (const i of [0.9, 2.24]) {
    const [z, y] = at(i, 0.022)
    works.stud([x, y, z], [0, sin(i), -cos(i)], 0.026, IRON)
  }
  // The two ends.
  for (const side of [1, -1]) {
    const line = Array.from({ length: 9 }, (_, i) => at((i / 8) * PI, -0.035))
    works.slab(line.reverse(), 0.05, dye, { at: put([side * (wide / 2 - 0.04), 0, 0], [0, side * 90, 0], [-side, 1, 1]), light: -0.1 })
  }
}

/** Boards between corners of bronze. Its lid is another model, and turns where the back of the rim is. */
export function chest() {
  const works = new Works(41)
  const { random } = works
  const [w, deep, tall] = [0.86, 0.58, 0.4]
  works.chunk([w / 2 - 0.05, 0.13, deep / 2 - 0.05], CHEST, { at: put([0, 0.15, 0]), chips: 0, light: -0.4 })
  for (const [turn, across, far] of [[0, w, deep], [90, deep, w], [-90, deep, w], [180, w, deep]]) works.from(put([0, 0, 0], [0, turn, 0]), () => {
    for (let i = 0; i < 2; i++) works.beam([-across / 2 + 0.05, 0.11 + i * 0.145, far / 2 - 0.045], [across / 2 - 0.05, 0.11 + i * 0.145, far / 2 - 0.045], 0.14, 0.06, CHEST, { splits: 2, light: random(-0.12, 0.08) })
    works.beam([-across / 2 + 0.03, tall - 0.045, far / 2 - 0.035], [across / 2 - 0.03, tall - 0.045, far / 2 - 0.035], 0.085, 0.085, BRONZE, { splits: 0, ends: BRONZE, even: true })
  })
  for (const x of [1, -1]) {
    for (const z of [1, -1]) {
      works.chunk([0.065, 0.185, 0.065], BRONZE, { at: put([x * (w / 2 - 0.045), 0.185, z * (deep / 2 - 0.045)]), chips: 4, sharp: 9 })
      works.chunk([0.075, 0.04, 0.075], IRON, { at: put([x * (w / 2 - 0.045), 0.035, z * (deep / 2 - 0.045)]), chips: 2, sharp: 9 })
      works.stud([x * (w / 2 - 0.045), 0.27, z * (deep / 2 + 0.02)], [0, 0, z], 0.026, IRON)
    }
    works.hoop(0.07, 0.02, IRON, { at: put([x * (w / 2 + 0.015), 0.18, 0], [0, 0, 90]), count: 10, sides: 5 })
    works.chunk([0.02, 0.03, 0.045], BRONZE, { at: put([x * (w / 2 - 0.01), 0.245, 0]), chips: 0 })
  }
  // The gold: a heap, and coins that slid from it.
  works.sheet((u, v) => {
    const [x, z] = [u * (w / 2 - 0.07), (v - 0.5) * (deep - 0.15)]
    return [x, 0.33 + 0.13 * (1 - u * u) * (1 - (v * 2 - 1) ** 2) + 0.03 * noise(x * 16, z * 16, 3), z]
  }, 8, 6, 0.02, TREASURE, (u, v, [x, , z]) => 0.1 + 0.8 * noise(x * 16, z * 16, 3))
  for (let i = 0; i < 13; i++) {
    const [x, z] = [random(-0.3, 0.3), random(-0.17, 0.17)]
    works.turn([[0.05, -0.01], [0.055, 0], [0.05, 0.01]], TREASURE, { at: put([x, 0.42 - x * x * 0.5 - z * z, z], [random(-35, 35), 0, random(-35, 35)]), sides: 8, light: random(0, 0.4) })
  }
  crystal(works, 0.045, 0.13, RED, put([0.14, 0.41, 0.07], [30, 0, -30]))
  crystal(works, 0.04, 0.12, ICE, put([-0.13, 0.42, -0.02], [-10, 0, 35]))
  works.lamp([0, 0.5, 0], 0.5, 0.35)
  works.chunk([0.105, 0.11, 0.035], IRON, { at: put([0, 0.25, deep / 2 + 0.005]), chips: 3, sharp: 9 })
  works.chunk([0.08, 0.085, 0.03], BRONZE, { at: put([0, 0.25, deep / 2 + 0.02]), chips: 2, sharp: 6 })
  works.chunk([0.018, 0.04, 0.012], NIGHT, { at: put([0, 0.24, deep / 2 + 0.045]), chips: 0, sharp: 5 })
  return works.finish('chest', { foot: 0.25 })
}

/** Its zero is the hinge: it goes from there towards +z. */
export function chestLid() {
  const works = new Works(42)
  vaulted(works, { wide: 0.84, deep: 0.58, tall: 0.25, dye: CHEST, bands: [0.375, -0.375, 0] })
  for (const z of [0.03, 0.55]) works.beam([-0.42, 0.02, z], [0.42, 0.02, z], 0.05, 0.06, BRONZE, { splits: 0, ends: BRONZE, even: true })
  works.sheet((u, v) => [u * 0.38, 0.0, 0.05 + v * 0.48], 8, 6, 0.02, cloth(0x24100f, 0x5a221c, 0x8a3a2a), (u, v) => 0.45 + 0.25 * Math.sin(u * 9 + v * 6) * Math.sin(u * 9 - v * 6) - 0.4 * Math.max(Math.abs(u), Math.abs(v * 2 - 1)) ** 4)
  works.chunk([0.075, 0.09, 0.03], BRONZE, { at: put([0, 0.02, 0.6]), chips: 2, sharp: 7 })
  works.stud([0, 0.03, 0.625], [0, 0, 1], 0.03, IRON)
  return works.finish('chest-lid', { ground: false })
}

/** The chest of the bank: iron, and a lock like a sun. */
export function vault() {
  const works = new Works(43)
  const { random } = works
  const [w, deep] = [0.9, 0.66]
  for (const x of [-0.26, 0.24]) works.chunk([0.25, 0.065, 0.385], DARK, { at: put([x, 0.06, 0], [0, random(-2, 2), 0]), chips: 6, deep: 0.8, sharp: 9 })
  works.chunk([w / 2 - 0.02, 0.21, deep / 2 - 0.02], STEEL, { at: put([0, 0.32, 0]), chips: 0, light: -0.2 })
  for (const [turn, across, far] of [[0, w, deep], [90, deep, w], [-90, deep, w]]) works.from(put([0, 0, 0], [0, turn, 0]), () => {
    const n = turn ? 2 : 3
    for (let i = 0; i < n; i++) works.chunk([across / n / 2 - 0.012, 0.16, 0.025], STEEL, { at: put([across * ((i + 0.5) / n - 0.5), 0.32, far / 2 - 0.005]), chips: 3, deep: 0.8, sharp: 12, light: random(-0.08, 0.1) })
    for (const y of [0.15, 0.5]) {
      works.beam([-across / 2 - 0.02, y, far / 2], [across / 2 + 0.02, y, far / 2], 0.09, 0.085, IRON, { splits: 0, ends: IRON, even: true })
      for (let i = 0; i < 4; i++) works.stud([across * ((i + 0.5) / 4 - 0.5), y, far / 2 + 0.045], [0, 0, 1], 0.024, BRONZE)
    }
  })
  for (const x of [1, -1]) for (const z of [1, -1]) works.chunk([0.07, 0.24, 0.07], BRONZE, { at: put([x * (w / 2 - 0.02), 0.32, z * (deep / 2 - 0.02)]), chips: 4, sharp: 9 })
  works.from(put([0, 0.52, -deep / 2]), () => vaulted(works, { wide: w, deep, tall: 0.31, dye: STEEL, bands: [0.38, 0, -0.38] }))
  works.from(put([0, 0.42, deep / 2 + 0.04]), () => {
    for (let i = 0; i < 8; i++) works.from(put([0, 0, 0], [0, 0, i * 45]), () => works.slab([[-0.045, 0.1], [0.045, 0.1], [0, i % 2 ? 0.2 : 0.235]], 0.05, BRONZE, { light: 0.1 }))
    works.keep(() => {
      works.turn([[0.155, -0.04], [0.165, 0.02], [0.13, 0.05], [0.1, 0.035]], BRONZE, { at: put([0, 0, 0], [90, 0, 0]), sides: 14, light: 0.08 })
      works.turn([[0.1, 0.03], [0.001, 0.035]], NIGHT, { at: put([0, 0, 0], [90, 0, 0]), sides: 12 })
      crystal(works, 0.05, 0.08, ICE, put([0, 0, 0.03], [90, 0, 0]))
    })
    works.lamp([0, 0, 0.12], 0.3, 0.6, [0.35, 1.1, 2])
  })
  return works.finish('vault', { foot: 0.5 })
}

// ---------------------------------------------------------------- ways

/** Metres along x, and along z, that the look of the camera goes for each metre down: 54° from above. */
const LOOK = Math.SQRT1_2 / Math.tan((54 * PI) / 180)
/** Metres over the ground of what is under it: the ground cannot be cut, and would hide it. */
const OVER = 0.05

/**
 * What is under the ground. The camera never turns: each point goes up along its look
 * until it is just over the ground, a little higher the less deep it was, and what is
 * out of the mouth is cut away. `mouth` is convex and goes from +z to +x, as `[x, z]`.
 */
function sunk(group, mouth, deep) {
  const eye = [LOOK, 1, LOOK]
  const night = hex(0x0d0914)
  const under = new Works()
  group.traverse((mesh) => {
    if (!mesh.isMesh) return
    const [points, normals, colors] = ['position', 'normal', 'color'].map((name) => mesh.geometry.getAttribute(name))
    const index = mesh.geometry.getIndex().array
    const out = [[], [], [], []]
    for (let f = 0; f < index.length; f += 3) {
      let line = [0, 1, 2].map((e) => {
        const i = index[f + e]
        const [x, y, z] = [points.getX(i), Math.min(0, points.getY(i)), points.getZ(i)]
        const dark = smooth(0, 1, -y / deep)
        return {
          p: [x - y * LOOK, OVER + (y / deep) * OVER * 0.5, z - y * LOOK],
          n: [normals.getX(i), normals.getY(i), normals.getZ(i)],
          c: mix([colors.getX(i), colors.getY(i), colors.getZ(i)], night, mesh.name === 'glow' ? 0 : dark),
        }
      })
      if (line.every(({ n }) => n[0] * eye[0] + n[1] * eye[1] + n[2] * eye[2] < 0)) continue
      mouth.forEach(([ax, az], i) => {
        const [bx, bz] = mouth[(i + 1) % mouth.length]
        const side = ({ p }) => (p[0] - ax) * (bz - az) - (p[2] - az) * (bx - ax)
        line = line.flatMap((a, k) => {
          const b = line[(k + 1) % line.length]
          const [s, t] = [side(a), side(b)]
          const cut = s * t < 0 ? [{ p: mix(a.p, b.p, s / (s - t)), n: mix(a.n, b.n, s / (s - t)), c: mix(a.c, b.c, s / (s - t)) }] : []
          return s >= 0 ? [a, ...cut] : cut
        })
      })
      if (line.length < 3) continue
      const first = out[0].length
      for (const { p, n, c } of line) {
        out[0].push(p)
        out[1].push(n)
        out[2].push(c)
      }
      for (let k = 2; k < line.length; k++) out[3].push([first, first + k - 1, first + k])
    }
    // They look up, whatever they were.
    under.keep(() => under.put(mesh.name, out[0], out[1].map((n) => (n[1] < 0.05 ? [n[0], 0.05, n[2]] : n)), out[2], out[3]))
  })
  return under
}

/** The things under the ground, whose shade is already there, and the ones over it. */
function joined(under, group) {
  group.add(...under.cast('under').children)
  return group
}

export function stairsDown() {
  const [a, b, count] = [0.76, 0.53, 6]
  const [run, drop] = [(a * 2) / count, 0.15]
  const deep = drop * (count + 1)
  const pit = new Works(51)
  const { random } = pit
  for (let i = 0; i < count; i++) {
    const y = -drop * (i + 0.4)
    const x = a - (i + 0.5) * run
    const split = random(-0.2, 0.2)
    for (const [z0, z1] of [[-b - 0.05, split], [split, b + 0.05]]) pit.chunk([run / 2 + 0.03, 0.09, (z1 - z0) / 2 - 0.006], i % 3 === 1 ? PALE : STONE, {
      at: put([x, y - 0.09, (z0 + z1) / 2], [random(-2, 2), 0, random(-1, 2)]), chips: 4, deep: 0.5, sharp: 11, light: random(-0.1, 0.12),
    })
  }
  for (let row = 0; row < 4; row++) course(pit, [-a - 0.1, -0.26 * (row + 1), -b - 0.08], [a, -0.26 * (row + 1), -b - 0.08], 0.26, 0.14, DARK, { wide: 0.36 })
  for (let row = 0; row < 4; row++) course(pit, [-a - 0.08, -0.26 * (row + 1), b], [-a - 0.08, -0.26 * (row + 1), -b], 0.26, 0.14, DARK, { wide: 0.36 })
  pit.sheet((u, v) => [u * 2, -deep - 0.05, (v - 0.5) * 3], 4, 4, 0.01, NIGHT)
  pit.lamp([-0.5, -0.75, 0.1], 0.6, 0.35)
  const under = sunk(pit.finish('pit', { ground: false }), [[-a, b], [a, b], [a, -b], [-a, -b]], deep)

  const works = new Works(52)
  // The border: long stones, higher behind.
  course(works, [-0.96, 0, -b - 0.14], [0.96, 0, -b - 0.14], 0.24, 0.26, STONE, { wide: 0.5, chips: 6 })
  course(works, [-a - 0.11, 0, b + 0.24], [-a - 0.11, 0, -b - 0.02], 0.21, 0.22, STONE, { wide: 0.44, chips: 6 })
  course(works, [-0.72, 0, b + 0.13], [0.72, 0, b + 0.13], 0.14, 0.24, DARK, { wide: 0.46, chips: 6 })
  works.chunk([0.1, 0.05, b], PALE, { at: put([a + 0.1, 0.02, 0]), chips: 5, deep: 0.8, sharp: 9 })
  for (const z of [1, -1]) works.from(put([a + 0.09, 0, z * (b + 0.13)]), () => lampPost(works, z))
  return joined(under, works.finish('stairs-down', { foot: 0.3 }))
}

/** A low post of stone with a light on it. */
function lampPost(works, turn = 1) {
  works.chunk([0.14, 0.11, 0.14], DARK, { at: put([0, 0.1, 0], [0, turn * 4, 0]), chips: 6, deep: 0.5, sharp: 9 })
  works.chunk([0.11, 0.1, 0.11], STONE, { at: put([0, 0.29, 0], [0, turn * -3, 0]), chips: 5, deep: 0.5, sharp: 9 })
  works.chunk([0.13, 0.03, 0.13], BRONZE, { at: put([0, 0.4, 0]), chips: 2 })
  works.keep(() => {
    works.turn([[0.075, 0.42], [0.095, 0.5], [0.075, 0.58]], GLOW, { sides: 7, light: 0.2 })
    for (const [x, z] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) works.chunk([0.014, 0.09, 0.014], IRON, { at: put([x * 0.075, 0.5, z * 0.075]), chips: 0, lines: [[-1, 1], [-1, 1], [-1, 1]] })
    works.turn([[0.11, 0.58], [0.06, 0.65], [0.02, 0.71]], IRON, { sides: 8 })
  })
  works.lamp([0, 0.5, 0], 0.7, 0.8)
}

export function stairsUp() {
  const works = new Works(53)
  const { random } = works
  const count = 5
  const [run, rise] = [0.27, 0.2]
  for (let i = 0; i < count; i++) {
    const front = 0.96 - i * run
    works.chunk([0.7, (rise * (i + 1) - 0.08) / 2, run / 2], DARK, { at: put([0, (rise * (i + 1) - 0.08) / 2, front - run / 2 - 0.03]), chips: 0, light: -0.12 })
    const split = random(-0.3, 0.3)
    for (const [x0, x1] of [[-0.7, split], [split, 0.7]]) works.chunk([(x1 - x0) / 2 - 0.006, 0.065, run / 2 + 0.04], i % 2 ? STONE : PALE, {
      at: put([(x0 + x1) / 2, (i + 1) * rise - 0.065, front - run / 2 + 0.02], [random(-1, 1.5), 0, random(-1, 1)]), chips: 5, deep: 0.6, sharp: 11, light: random(-0.08, 0.08),
    })
  }
  const top = count * rise
  works.chunk([0.7, 0.05, 0.2], STONE, { at: put([0, top - 0.05, -0.5]), chips: 2 })
  // The wall, with the door where they go: there is light behind it.
  works.chunk([0.845, 1.2, 0.1], DARK, { at: put([0, 1.2, -0.87]), chips: 0, light: 0.05 })
  for (let row = 0; row < 8; row++) {
    const y = row * 0.3
    // The stones stop where the arch begins.
    const open = y > top - 0.2 && row < 7 ? 0.5 : 0
    if (!open) course(works, [-0.86, y, -0.78], [0.86, y, -0.78], 0.3, 0.34, STONE, { wide: 0.46 })
    else for (const side of [1, -1]) works.chunk([(0.86 - open) / 2, 0.146, 0.17], random() < 0.3 ? PALE : STONE, { at: put([side * (open + (0.86 - open) / 2), y + 0.15, -0.78], [0, random(-2, 2), 0]), chips: 5, deep: 0.4, sharp: 9, light: random(-0.12, 0.1) })
  }
  works.from(put([0, top, -0.62]), () => {
    works.sheet((u, v) => {
      const y = 1.12 * (1 - v)
      return [u * (y > 0.7 ? Math.sqrt(Math.max(0, 1 - ((y - 0.7) / 0.44) ** 2)) : 1) * 0.42, y, -0.03]
    }, 4, 8, 0.02, GLOW, (u, v) => 1.0 - 0.4 * Math.abs(u) - 0.35 * (1 - v))
    for (const side of [1, -1]) for (const [y, tall] of [[0, 0.36], [0.36, 0.34]]) works.chunk([0.09, tall / 2 - 0.004, 0.15], PALE, { at: put([side * 0.48, y + tall / 2, 0.03], [0, side * 2, 0]), chips: 4, deep: 0.5, sharp: 9 })
    for (let i = 0; i < 7; i++) {
      const angle = ((i + 0.5) / 7) * PI
      const isKey = i === 3
      works.chunk([0.105, isKey ? 0.17 : 0.11, isKey ? 0.2 : 0.16], isKey ? BRONZE : i % 2 ? STONE : PALE, { at: put([cos(angle) * 0.49, 0.7 + sin(angle) * 0.49, 0.03], [0, 0, (angle * 180) / PI - 90]), chips: 4, deep: 0.4, sharp: 9 })
    }
    works.lamp([0, 0.5, 0.15], 1.3, 0.8)
  })
  works.chunk([0.94, 0.1, 0.24], DARK, { at: put([0, 2.46, -0.77], [0, 0, 0.8]), chips: 7, deep: 0.6, sharp: 11 })
  for (const x of [-0.68, 0.02, 0.7]) works.chunk([0.2, 0.12, 0.19], STONE, { at: put([x, 2.64, -0.77], [0, random(-5, 5), random(-3, 3)]), chips: 6, deep: 0.5, sharp: 9 })
  for (const side of [1, -1]) {
    // A wall comes down on both sides, in two large steps.
    for (const [z, y, tall, half] of [[0.62, 0, 0.44, 0.29], [0.1, 0, 0.46, 0.24], [0.12, 0.46, 0.44, 0.25], [-0.38, 0, 0.46, 0.25], [-0.38, 0.46, 0.44, 0.25]]) {
      works.chunk([0.125, tall / 2 - 0.004, half - 0.005], random() < 0.3 ? STONE : DARK, { at: put([side * 0.83, y + tall / 2, z], [0, random(-1.5, 1.5), 0]), chips: 6, deep: 0.6, sharp: 10, light: random(-0.05, 0.12) })
    }
    works.chunk([0.145, 0.045, 0.3], BRONZE, { at: put([side * 0.83, 0.475, 0.65]), chips: 4, sharp: 10 })
    works.chunk([0.145, 0.045, 0.48], BRONZE, { at: put([side * 0.83, 0.935, -0.13]), chips: 4, sharp: 10 })
    works.from(put([side * 0.83, 0.5, 0.78], [0, 0, 0], 0.72), () => lampPost(works, side))
  }
  return works.finish('stairs-up', { foot: 0.6 })
}

/** The floor fell in: there is only night down there. */
export function hole() {
  const count = 10
  const deep = 1.5
  const mouth = Array.from({ length: count }, (_, i) => {
    const angle = (i / count) * PI * 2
    const r = 0.76 + 0.03 * sin(i * 2.6)
    return [sin(angle) * r, cos(angle) * r]
  })
  const pit = new Works(54)
  const { random } = pit
  for (let row = 0; row < 4; row++) for (let i = 0; i < 11; i++) {
    const angle = ((i + row * 0.5) / 11) * PI * 2
    // Only the far side is seen.
    if (sin(angle) + cos(angle) > 0.5) continue
    const earth = shingles(0x2e1c26, 0x6a4640, 0xa87a5c)
    pit.chunk([0.27, 0.18, 0.14], row < 1 ? STONE : row < 2 ? DARK : { ...earth, matter: 'stone' }, {
      at: put([sin(angle) * (0.86 - row * 0.03), -0.16 - row * 0.31, cos(angle) * (0.86 - row * 0.03)], [random(-9, 9), (angle * 180) / PI, random(-7, 7)]), chips: 7, deep: 0.8, sharp: 7, light: random(-0.12, 0.1), rough: 0.1,
    })
  }
  pit.sheet((u, v) => [u * 2.4, -deep, (v - 0.5) * 5], 4, 4, 0.01, NIGHT)
  // The stump of a beam, and a root.
  pit.beam([-0.9, -0.42, -0.2], [0.02, -0.62, 0.0], 0.17, 0.15, TIMBER, { face: [0, 1, 0], splits: 2 })
  const under = sunk(pit.finish('pit', { ground: false }), mouth, deep)

  const works = new Works(55)
  // Slabs that broke, tilted towards the pit.
  for (let i = 0; i < count; i++) {
    const angle = ((i + 0.5) / count) * PI * 2
    works.from(put([sin(angle) * 0.8, 0.05, cos(angle) * 0.8], [0, (angle * 180) / PI, 0]), () => {
      works.chunk([works.random(0.2, 0.27), works.random(0.05, 0.075), works.random(0.12, 0.16)], [STONE, PALE, DARK][i % 3], {
        at: put([0, 0, 0], [works.random(4, 16), works.random(-10, 10), works.random(-8, 8)]), chips: 9, deep: 1.1, sharp: 9, light: works.random(-0.1, 0.1),
      })
    })
  }
  for (const [x, z, w] of [[0.62, 0.7, 0.06], [-0.86, 0.36, 0.07], [0.88, -0.32, 0.055], [-0.4, -0.86, 0.06]]) works.chunk([w, w * 0.7, w], STONE, { at: put([x, w * 0.5, z], [0, x * 300, 0]), chips: 7, deep: 0.8, sharp: 7 })
  // Boards that did not hold.
  works.beam([-0.95, 0.14, 0.32], [-0.2, 0.09, 0.46], 0.2, 0.075, PLANK, { face: [0, 1, 0], thin: 0.7, splits: 2 })
  works.beam([0.34, 0.15, -0.93], [0.2, 0.1, -0.3], 0.19, 0.075, PLANK, { face: [0, 1, 0], thin: 0.65, splits: 2, light: -0.1 })
  return joined(under, works.finish('hole', { foot: 0.1 }))
}

/** A rope from the floor above, with knots to climb it. */
export function climbingRope() {
  const works = new Works(56)
  const { random } = works
  for (const [x, z, w, turn] of [[-0.47, 0.2, 0.17, 20], [0.44, 0.33, 0.15, 70], [0.3, -0.46, 0.18, 140], [-0.34, -0.42, 0.14, 200], [0.02, 0.58, 0.12, 10], [-0.2, 0.46, 0.08, 50], [0.55, 0.02, 0.07, 80]]) {
    works.chunk([w, w * 0.72, w * 0.85], random() < 0.3 ? PALE : STONE, { at: put([x, w * 0.5, z], [random(-10, 10), turn, random(-10, 10)]), chips: 9, deep: 0.8, sharp: 8, light: random(-0.12, 0.1) })
  }
  const line = Array.from({ length: 7 }, (_, i) => [0.06 * sin(i * 1.3), 0.1 + i * 0.545, 0.05 * cos(i * 1.7), 0.062])
  works.keep(() => works.tube(line, ROPE, { sides: 7, steps: 8, twist: 14 }))
  for (const [i, [x, y, z]] of line.slice(1, 6).entries()) {
    // A knot: two turns, one over the other.
    works.hoop(0.066, 0.055, ROPE, { at: put([x, y - 0.03, z], [22, i * 70, 0]), sides: 6, count: 9 })
    works.hoop(0.055, 0.05, ROPE, { at: put([x, y + 0.05, z], [-26, i * 70 + 40, 0]), sides: 6, count: 9, light: 0.12 })
  }
  // The rest of it lies on the ground.
  for (const [r, y, x] of [[0.32, 0.06, 0], [0.29, 0.165, 0.03], [0.2, 0.09, 0.02], [0.23, 0.26, -0.02]]) works.hoop(r, 0.058, ROPE, { at: put([x, y, 0.02], [random(-5, 5), 0, random(-5, 5)]), sides: 6, count: 11, twist: 14 })
  works.tube([[0.28, 0.2, 0.1, 0.055], [0.42, 0.08, 0.14, 0.055], [0.56, 0.06, -0.14, 0.05], [0.6, 0.06, -0.26, 0.055]], ROPE, { sides: 6, steps: 4, twist: 14 })
  return works.finish('rope', { foot: 0.3 })
}

export function trapdoor() {
  const works = new Works(57)
  const { random } = works
  works.sheet((u, v) => [u * 0.74, 0.03, (v - 0.5) * 1.48], 2, 2, 0.02, NIGHT)
  for (let i = 0; i < 4; i++) works.from(put([0, 0, 0], [0, i * 90, 0]), () => {
    course(works, [-0.94, 0, 0.82], [0.7, 0, 0.82], 0.17, 0.23, STONE, { wide: 0.52, chips: 7 })
    works.chunk([0.1, 0.03, 0.12], IRON, { at: put([-0.82, 0.17, 0.82], [0, 0, 0]), chips: 2 })
    works.stud([-0.82, 0.2, 0.82], [0, 1, 0], 0.045, BRONZE)
  })
  // Two leaves of three boards: one is not quite closed.
  for (const side of [1, -1]) works.from(put([side * 0.7, 0.1, 0], [0, 0, side === 1 ? -13 : 0]), () => {
    for (let i = 0; i < 3; i++) works.beam([-side * 0.01, 0, (i - 1) * 0.475], [-side * 0.695, 0, (i - 1) * 0.475 + random(-0.01, 0.01)], 0.45, 0.1, PLANK, { face: [0, 1, 0], splits: 3, light: random(-0.12, 0.12) })
    for (const z of [0.44, -0.44]) {
      works.chunk([0.31, 0.03, 0.075], IRON, { at: put([-side * 0.33, 0.065, z]), chips: 3, sharp: 10 })
      for (const x of [0.1, 0.33, 0.56]) works.stud([-side * x, 0.095, z], [0, 1, 0], 0.034, BRONZE)
    }
    works.chunk([0.05, 0.03, 0.08], IRON, { at: put([-side * 0.6, 0.07, 0]), chips: 1 })
    works.keep(() => works.hoop(0.115, 0.03, BRONZE, { at: put([-side * 0.5, 0.1, 0], [0, 0, side * 5]), count: 14, sides: 6 }))
  })
  return works.finish('trapdoor', { foot: 0.1 })
}

// ---------------------------------------------------------------- small things

/** A bowl of coals that are out, held by three claws: the flame is of the game. */
export function brazier() {
  const works = new Works(61)
  const { random } = works
  works.turn([[0.36, 0], [0.38, 0.03], [0.35, 0.1], [0.22, 0.12]], DARK, { sides: 9, uneven: 0.04 })
  works.turn([[0.26, 0.1], [0.27, 0.13], [0.22, 0.18], [0.14, 0.2]], STONE, { sides: 9, uneven: 0.04 })
  works.turn([[0.12, 0.18], [0.075, 0.3], [0.065, 0.44], [0.11, 0.62]], IRON, { sides: 9 })
  works.turn([[0.09, 0.36], [0.115, 0.39], [0.115, 0.43], [0.09, 0.46]], BRONZE, { sides: 10 })
  works.keep(() => {
    works.turn([[0.1, 0.58], [0.23, 0.66], [0.31, 0.78], [0.33, 0.9]], IRON, { sides: 14 })
    works.turn([[0.32, 0.87], [0.365, 0.885], [0.375, 0.93], [0.35, 0.965], [0.3, 0.95], [0.29, 0.88]], BRONZE, { sides: 14, uneven: 0.012 })
    works.turn([[0.31, 0.89], [0.15, 0.92], [0.001, 0.93]], COAL, { sides: 10 })
  })
  for (let i = 0; i < 3; i++) works.from(put([0, 0, 0], [0, i * 120 + 45, 0]), () => {
    works.tube([[0, 0.12, 0.3, 0.05], [0, 0.32, 0.2, 0.038], [0, 0.56, 0.25, 0.04], [0, 0.8, 0.37, 0.036], [0, 0.98, 0.38, 0.03], [0, 1.11, 0.33, 0.006]], IRON, { sides: 6 })
    works.chunk([0.05, 0.03, 0.05], BRONZE, { at: put([0, 0.88, 0.375], [-10, 0, 0]), chips: 0 })
    works.stud([0, 0.74, 0.36], [0, -0.3, 1], 0.03, BRONZE)
  })
  for (let i = 0; i < 9; i++) {
    const [angle, r] = [i * 2.4, i ? 0.08 + 0.16 * (i / 9) ** 0.6 : 0]
    works.chunk([random(0.06, 0.085), 0.055, random(0.05, 0.07)], COAL, { at: put([sin(angle) * r, 0.95 + (r < 0.1 ? 0.05 : 0), cos(angle) * r], [random(-20, 20), random(0, 180), random(-20, 20)]), chips: 7, deep: 0.7, sharp: 7, light: random(-0.1, 0.25) })
  }
  return works.finish('brazier', { foot: 0.4 })
}

const coin = (works, x, y, z, turn, light = 0) =>
  works.keep(() => works.turn([[0.05, -0.012], [0.054, 0.006], [0.044, 0.013]], GOLD, { at: put([x, y, z], turn), sides: 9, light }))

/** What somebody carried when they fell. */
export function sack() {
  const works = new Works(62)
  const body = blend(0.07, egg([0, 0.1, 0], [0.175, 0.125, 0.165]), egg([0.01, 0.19, 0], [0.12, 0.12, 0.115]), egg([-0.07, 0.07, 0.05], [0.12, 0.085, 0.1]))
  const mouth = seg([0.02, 0.29, 0], [0.05, 0.36, 0.01], 0.04, 0.075)
  works.carve((x, y, z) => {
    const angle = Math.atan2(z, x)
    // Folds go down from the neck, and fade.
    const fold = 0.011 * sin(angle * 7 + 2 * sin(angle * 2)) * smooth(0.05, 0.3, y)
    const d = melt(body(x, y, z) + fold, mouth(x, y, z) + 0.009 * sin(angle * 6), 0.045) - 0.004 * crease(x, y, z, y)
    const cup = seg([0.05, 0.37, 0.01], [0.055, 0.42, 0.01], 0.04, 0.06)(x, y, z)
    return Math.max(d, -y, -cup)
  }, [-0.22, -0.02, -0.2], [0.2, 0.44, 0.2], 0.0145, CANVAS, ([x, y, z]) => 0.52 + 0.5 * sin(Math.atan2(z, x) * 7 + 2 * sin(Math.atan2(z, x) * 2)) * -0.35 * smooth(0.05, 0.3, y) + 0.15 * (y - 0.15))
  works.hoop(0.052, 0.018, ROPE, { at: put([0.02, 0.29, 0], [4, 0, -12]), sides: 5, count: 10 })
  works.hoop(0.05, 0.018, ROPE, { at: put([0.025, 0.316, 0], [-4, 0, -12]), sides: 5, count: 10, light: 0.1 })
  works.tube([[0.05, 0.3, 0.045, 0.014], [0.1, 0.25, 0.085, 0.013], [0.11, 0.17, 0.12, 0.013], [0.12, 0.13, 0.15, 0.018]], ROPE, { sides: 5 })
  works.chunk([0.045, 0.04, 0.012], cloth(0x5a2a28, 0xa0483a, 0xd8785a), { at: put([-0.09, 0.13, 0.15], [-14, -28, 12]), chips: 1, sharp: 7 })
  coin(works, 0.17, 0.018, 0.13, [10, 0, 14])
  coin(works, 0.09, 0.015, 0.185, [-8, 0, -6], 0.1)
  coin(works, 0.19, 0.045, 0.1, [30, 0, 34], 0.1)
  crystal(works, 0.03, 0.09, ICE, put([0.17, 0.02, 0.02], [20, 0, -40]))
  return works.finish('sack', { foot: 0.2, cell: 0.012 })
}

/** Gold on the ground: the more there is, the larger the game draws it. */
export function pile() {
  const works = new Works(63)
  const { random } = works
  works.sheet((u, v) => {
    const [r, angle] = [v * (0.145 + 0.02 * sin(u * 9)), -u * PI]
    return [sin(angle) * r, 0.085 * (1 - v * v) + 0.012 * noise(u * 9, v * 6, 2), cos(angle) * r]
  }, 12, 4, 0.004, GOLD, () => 0.1)
  for (let i = 0; i < 13; i++) {
    const [angle, r] = [i * 2.4, 0.145 * (i / 13) ** 0.6]
    const tilt = (r / 0.15) * 30
    coin(works, sin(angle) * r, 0.1 * (1 - (r / 0.17) ** 2) + 0.016, cos(angle) * r, [cos(angle) * tilt + random(-10, 10), 0, -sin(angle) * tilt + random(-10, 10)], random(-0.1, 0.25))
  }
  crystal(works, 0.03, 0.08, RED, put([0.07, 0.06, 0.09], [38, 0, -20]))
  return works.finish('pile', { foot: 0.08, cell: 0.009 })
}
