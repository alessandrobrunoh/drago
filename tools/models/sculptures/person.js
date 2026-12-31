/**
 * The kit for people: the body of the hero of `docs/designs/reference-hero.png`, cut in
 * pieces that can be left out, dyed, or covered with others.
 *
 *   import { APART, person, trunk, sleeves, forearms, trousers, boots, belt, head, dye } from './person.js'
 *
 *   export const SMITH = {
 *     stance: APART,                 // or `STRAIGHT`, with the legs together, for who wears a robe
 *     shape: stout(0.5),             // optional: `(point) => point`, moves everything and the joints too
 *     sculpt(s) {
 *       trunk(s, dye(0xe8dcc0))
 *       sleeves(s, dye(0xe8dcc0))    // rolled up over the elbows; `longSleeves` go to the wrists
 *       forearms(s, 0xd9966e)
 *       trousers(s); boots(s); belt(s)
 *       head(s, { skin: 0xd9966e, hair: { style: 'bun', tones: HAIRS.black } })
 *       // Anything else, made with `sculpt.js`, in the same metres: say first what bones it follows.
 *       s.follow(['chest'], () => s.sculpt('leather', field, grid, paint))
 *     },
 *   }
 *   export const smith = () => person(SMITH)      // for `clay.html`: a THREE.Group
 *
 * In TypeScript `personModel(SMITH, { triangles, rig })` of `src/person.ts` is the model of
 * the game. The skeleton at rest stands exactly as the sculpture does: a point sculpted at
 * the elbow is at the elbow of the bones.
 *
 * +Z is forward, +Y up, the left hand is at +X; 1.9 metres with the hair, feet on y = 0.
 * What is held in the right hand is sculpted apart, with the fist at zero (see `GRIP`), or
 * in its place with `s.held('R', …)`.
 */
import * as THREE from 'three'
import {
  FINE, belt as strapped, boot, calm, chest, fist, forearm, hypot, legs, meet, model, pouch, sheet, skirt, sleeve, trunk as shirt, under, waist,
} from '../hero-body.js'
import {
  BACK_LOCKS, FACE, HAIR, SIDE_LOCKS, brow, cap, ear, eye, face, hair as tufts, mask, over, scarf as wound, skin as blush, tress,
} from '../hero-head.js'
import { HEAD, LEFT, RIGHT } from '../hero-pose.js'
import {
  C, add, across, around, blend, cast, clamp, cross, dot, egg, finish, hex, melt, mix, mul, noise, outside, paints, place, seg, smooth,
  sub, turned, uniform, unit, within, worked,
} from '../sculpt.js'
import { creased, inFold, rim } from './drape.js'
import { piping } from './forge.js'
import { Sketch } from './sketch.js'

// ---------------------------------------------------------------- where he stands


/** The left hand closed on a stick: where the stick goes through it, and its axes: x is where the palm looks, y goes to the knuckles, z along the stick, to the thumb. */
export const GRIP = (() => {
  const { at } = fist(LEFT)
  return { at: outside(at, [0.039, 0.094, 0]), x: at.x, y: at.y, z: at.z }
})()

const ANKLE = LEFT.ankle
/** Where the foot points. */
const TOWARD = unit([0.5, 0, 1])

/**
 * The joints of the left side and of the middle, and the ends of the last bones. The
 * skeleton of `src/human.ts` is made on them.
 */
export const APART = {
  joints: {
    hips: [0, 0.96, 0], spine: [0, 1.04, 0], chest: [0, 1.17, -0.01], neck: [0, 1.475, -0.01], head: [0, 1.565, 0.005],
    shoulder: [0.07, 1.42, -0.01], arm: LEFT.shoulder, forearm: LEFT.elbow, hand: LEFT.wrist,
    thigh: [0.1, 0.92, 0], calf: [0.295, 0.6, 0.045], foot: ANKLE, toes: add([ANKLE[0], 0.04, ANKLE[2]], TOWARD, 0.15),
    'cape.1': [0, 1.42, -0.16], 'cape.2': [0, 1.03, -0.24], 'cape.3': [0, 0.6, -0.3],
    'tabard.1': [0, 0.98, 0.16], 'tabard.2': [0, 0.72, 0.21],
  },
  tips: { head: [0, 1.86, 0], 'cape.3': [0, 0.14, -0.35], 'tabard.2': [0, 0.42, 0.25], hand: LEFT.fist, toes: add([ANKLE[0], 0.04, ANKLE[2]], TOWARD, 0.27) },
  toward: TOWARD,
  grip: GRIP,
  limbs: [RIGHT, LEFT],
}

const together = (side) => ({
  ...(side > 0 ? LEFT : RIGHT),
  knee: [side * 0.135, 0.57, 0.03], cuff: [side * 0.15, 0.41, 0], ankle: [side * 0.16, 0.125, -0.03],
})
/** The legs side by side: under a robe nobody sees them, and the cloth falls straight. */
export const STRAIGHT = {
  ...APART,
  joints: { ...APART.joints, calf: together(1).knee, foot: together(1).ankle, toes: add([0.16, 0.04, -0.03], TOWARD, 0.15) },
  tips: { ...APART.tips, toes: add([0.16, 0.04, -0.03], TOWARD, 0.27) },
  limbs: [together(-1), together(1)],
}

/** Larger shoulders, `by` metres on each side; the arms go with them. */
export const broad = (by) => ([x, y, z]) => {
  const out = smooth(0.06, 0.2, Math.abs(x)) * smooth(0.62, 0.84, y)
  return [x + Math.sign(x) * by * out, y, z * (1 + by * 1.6 * smooth(0.9, 1.15, y) * smooth(1.5, 1.38, y) * smooth(0.3, 0.2, Math.abs(x)))]
}
/** A belly, `by` from 0 to 1. The arms open to leave it room. */
export const stout = (by) => ([x, y, z]) => {
  const round = smooth(0.72, 1.02, y) * smooth(1.42, 1.12, y)
  const middle = smooth(0.34, 0.2, Math.abs(x))
  const arms = smooth(0.2, 0.34, Math.abs(x)) * smooth(0.62, 0.84, y)
  return [x * (1 + by * 0.32 * round * middle) + Math.sign(x) * by * 0.06 * arms, y, z * (1 + by * (z > 0 ? 0.62 : 0.2) * round * middle)]
}
/** Narrow shoulders and a thin waist, `by` from 0 to 1; for women and for the thin. */
export const slight = (by) => ([x, y, z]) => {
  const high = smooth(0.62, 0.84, y)
  const side = Math.abs(x)
  const pinch = 0.16 * smooth(0.95, 1.08, y) * smooth(1.24, 1.12, y) * smooth(0.3, 0.2, side)
  return [x * (1 - by * pinch) - Math.sign(x) * by * 0.03 * high * smooth(0.12, 0.22, side) * smooth(1.52, 1.46, y), y, z * (1 - by * pinch * 0.7)]
}
const ARM = [LEFT.shoulder, LEFT.elbow, LEFT.wrist, LEFT.fist]
/**
 * The build of a woman, `by` from 0 to 1: narrow shoulders that slope, slim arms, a finer neck
 * and jaw, a thin waist over wider hips. Goes in the `shape`, so that the clothes follow it.
 */
export const woman = (by) => ([x, y, z]) => {
  const side = Math.abs(x)
  const sign = Math.sign(x)
  let p = [side, y, z]
  // The arms are thinner around their own line, the hands only a little.
  if (side > 0.18 && y > 0.6) {
    let [best, o, thin] = [0.17, p, 0]
    for (let i = 1; i < ARM.length; i++) {
      const [a, b] = [ARM[i - 1], ARM[i]]
      const along = sub(b, a)
      const on = add(a, along, clamp(dot(sub(p, a), along) / dot(along, along)))
      const d = hypot(...sub(p, on))
      if (d < best) [best, o, thin] = [d, on, i === 3 ? 0.1 : 0.2]
    }
    p = mix(p, o, by * thin * smooth(0.18, 0.26, side) * smooth(0.17, 0.12, best))
  }
  const middle = smooth(0.32, 0.2, side)
  const waisted = 0.17 * smooth(0.98, 1.1, y) * smooth(1.26, 1.13, y) - 0.05 * smooth(0.82, 0.92, y) * smooth(1.06, 0.98, y)
  const breast = 0.05 * smooth(1.2, 1.32, y) * smooth(1.5, 1.44, y)
  const neck = 0.2 * smooth(1.69, 1.58, y) * smooth(1.45, 1.52, y) * smooth(0.17, 0.1, side)
  const shoulder = smooth(0.62, 0.84, y) * smooth(1.53, 1.47, y) * smooth(0.1, 0.23, side)
  const front = smooth(1.63, 1.57, y) * smooth(0.03, 0.1, z) * smooth(1.5, 1.55, y) * smooth(0.2, 0.15, z)
  return [
    sign * (p[0] * (1 - by * ((waisted + breast) * middle + neck)) - by * 0.05 * shoulder),
    p[1] - by * 0.014 * smooth(0.08, 0.2, side) * smooth(1.3, 1.42, y) * smooth(1.62, 1.5, y),
    p[2] * (1 - by * middle * (waisted * 0.7 + breast)) - 0.007 * by * front,
  ]
}
/** One after the other. */
export const both = (...shapes) => (p) => shapes.reduce((at, shape) => shape(at), p)

/** The joints where `shape` has moved them. */
export function stanceOf({ stance = APART, shape = (p) => p }) {
  const move = (list) => Object.fromEntries(Object.entries(list).map(([name, p]) => [name, shape(p)]))
  return { ...stance, joints: move(stance.joints), tips: move(stance.tips), grip: { ...stance.grip, at: shape(stance.grip.at) } }
}

// ---------------------------------------------------------------- the statue

const pair = (...names) => names.flatMap((name) => [`${name}.L`, `${name}.R`])
/** Bones that go together. */
export const BONES = {
  trunk: ['hips', 'spine', 'chest', ...pair('shoulder', 'arm')],
  legs: ['hips', ...pair('thigh', 'calf')],
  skirt: ['hips', ...pair('thigh')],
  feet: pair('calf', 'foot', 'toes'),
  arms: ['chest', ...pair('shoulder', 'arm', 'forearm')],
  hands: pair('arm', 'forearm', 'hand'),
  head: ['chest', 'neck', 'head'],
  collar: ['chest', 'neck'],
  cape: ['cape.1', 'cape.2', 'cape.3'],
  tabard: ['hips', 'tabard.1', 'tabard.2'],
}

/** The finished person: one mesh for each piece and matter. Their names are `matter@piece`, `userData.bones` says what each follows. */
export function person({ stance = APART, shape, rough, sculpt }) {
  const sketch = new Sketch(stance, rough)
  sculpt(sketch)
  const group = new THREE.Group()
  const bones = {}
  sketch.pieces.forEach((piece, i) => {
    finish({ bags: piece.bags, near: sketch.nearFor(piece) })
    // What moves points goes after: `finish` drops those that are under the surface.
    for (const change of piece.after) change(piece.bags)
    if (shape && !piece.apart?.isRigid) for (const bag of Object.values(piece.bags)) bend(bag, shape)
    // The feet are on the ground already: nothing has to be moved.
    for (const [matter, bag] of Object.entries(piece.bags)) {
      if (!bag.i.length) continue
      const mesh = asIs(matter, bag)
      mesh.name = `${matter}@${i}`
      mesh.userData.purse = piece.purse
      bones[mesh.name] = piece.bones
      group.add(mesh)
    }
  })
  group.userData.bones = bones
  return group
}

/** One mesh, where it was sculpted. */
function asIs(matter, bag) {
  const [low, high] = [1, 0].map((most) => bag.p.reduce((best, v, i) => (i % 3 === 1 && (most ? v < best : v > best) ? v : best), most ? Infinity : -Infinity))
  const mesh = cast({ bags: { [matter]: bag } }, matter, high - low || 1).children[0]
  mesh.geometry.translate(0, low, 0)
  return mesh
}

/** Moves the points of a bag, and turns their normals with the surface. */
function bend({ p, n }, shape) {
  const e = 0.004
  for (let i = 0; i < p.length; i += 3) {
    const at = [p[i], p[i + 1], p[i + 2]]
    const up = [n[i], n[i + 1], n[i + 2]]
    const side = across(Math.abs(up[1]) < 0.8 ? [0, 1, 0] : [1, 0, 0], up)
    const other = cross(up, side)
    const o = shape(at)
    const now = cross(sub(shape(add(at, side, e)), o), sub(shape(add(at, other, e)), o))
    const way = unit(now)
    const sign = dot(way, up) < 0 ? -1 : 1
    for (let k = 0; k < 3; k++) {
      p[i + k] = o[k]
      n[i + k] = way[k] * sign
    }
  }
}

// ---------------------------------------------------------------- colours

const tone = (color) => (Array.isArray(color) ? color : hex(color))
/** A paint of one colour, with the stains of the brush held back: 0 is flat, 1 is stained. */
export const dye = (color, stains = 0.35) => {
  const base = tone(color)
  const paint = worked(base, mul(base, 0.42), mix(mul(base, 1.7), C.white, 0.08))
  return (p) => mix(base, paint(p), stains)
}
/** Cloth or metal of the colour of the side, `light` from 0 to 1: goes on the matter `team`. */
export const ofSide = (light = 0.9) => dye([light, light, light * 0.98], 0.3)
export { paints }

/** For the hair: the root, most of it, the ridges of the locks. */
export const HAIRS = {
  red: HAIR,
  black: [hex(0x120c12), hex(0x2c2028), hex(0x5a4652)], brown: [hex(0x23130d), hex(0x54301c), hex(0x94613a)],
  blond: [hex(0x6b431c), hex(0xc08b3c), hex(0xf0cf80)], grey: [hex(0x4a444c), hex(0x8f8890), hex(0xcfc8cc)],
  white: [hex(0x8c8590), hex(0xd8d2cc), hex(0xfffaf0)], violet: [hex(0x2a1540), hex(0x6a3fa0), hex(0xb48ae0)],
}

const SKIN = 0xdf9a72
/** From the colours of the hero to those of another skin. */
const tinted = (skin) => {
  const by = tone(skin).map((v, i) => v / C.skin[i])
  return (c) => c.map((v, i) => clamp(v * by[i]))
}

// ---------------------------------------------------------------- the body

/** The tunic, from the belt to the neck. */
export function trunk(s, paint) {
  s.follow(BONES.trunk, () => shirt(s, paint))
}

/** Rolled up over the elbows. */
export function sleeves(s, paint, turned = paint && ((p, n) => mix(paint(p, n), C.white, 0.08))) {
  s.follow(BONES.arms, () => s.stance.limbs.forEach((limb) => sleeve(s, limb, paint, turned)))
}

/**
 * Down to the wrists. `wide` is how much larger than the arm the cloth is at its end: 0.012
 * for a shirt, 0.07 for a robe. The hem can have its own paint and matter.
 */
export function longSleeves(s, paint, { wide = 0.012, end = 0.96, matter = 'cloth', hem, hemMatter = matter, high = true } = {}) {
  s.stance.limbs.forEach(({ side, shoulder, elbow, wrist }) => {
    const at = (t) => (t < 0 ? mix(elbow, shoulder, -t) : mix(elbow, wrist, t))
    const along = unit(sub(wrist, elbow))
    const down = across([0, -1, 0], along)
    // A wide sleeve hangs under the wrist.
    const last = add(at(end), down, wide * 0.7)
    const outer = blend(0.045,
      high ? egg([side * 0.244, 1.408, -0.018], [0.079, 0.09, 0.08]) : seg(at(-0.5), at(-0.4), 0.06),
      seg(at(high ? -0.85 : -0.5), at(0), high ? 0.074 : 0.062, 0.066),
      seg(at(0), last, 0.062, 0.046 + wide))
    const wavy = (x, y, z) => {
      const d = outer(x, y, z)
      if (Math.abs(d) > 0.04) return d
      const t = dot(sub([x, y, z], elbow), along) * 42
      // The cloth gathers at the elbow, and lies flat elsewhere.
      const near = Math.exp(-((t / 4.6) ** 2)) + 0.35
      return d + 0.0052 * near * Math.sin(t + 2.2 * Math.sin(x * 31 + z * 23) + side)
    }
    const cut = under(at(end), along)
    const hollow = wide > 0.03 ? seg(at(0.35), add(at(end + 0.12), down, wide * 0.75), 0.026, 0.034 + wide) : undefined
    const field = (x, y, z) => {
      let d = -melt(-wavy(x, y, z), -cut(x, y, z), 0.008)
      if (hollow) d = -melt(-d, hollow(x, y, z), 0.008)
      return d
    }
    const grid = around([high ? shoulder : at(-0.5), elbow, last], 0.1 + wide * 0.5, 0.0072)
    s.follow(BONES.arms, () => model(s, FINE, matter, field, grid, paint))
    if (!hem) return
    const band = (x, y, z) => Math.abs(cut(x, y, z) + 0.016) - 0.02
    s.follow(pair('forearm'), () => model(s, FINE, hemMatter, meet(0.006, (x, y, z) => Math.abs(outer(x, y, z) + 0.001) - 0.013, band),
      around([at(end - 0.06), last], 0.07 + wide, 0.0058), hem))
  })
}

/** From the elbows to the closed fists. */
export function forearms(s, color = SKIN, gloves) {
  const tint = tinted(color)
  const own = (p, n) => tint(mix(C.skin, C.skinRed, 0.25 * smooth(0.2, -0.8, n[1])))
  s.follow(BONES.hands, () => s.stance.limbs.forEach((limb) => forearm(s, limb, own)))
  if (gloves) hands(s, gloves)
}

/** Only the fists, for who has the arms covered: in gloves, or bare. */
export function hands(s, paint, matter = 'leather') {
  s.follow(pair('hand'), () => s.stance.limbs.forEach((limb) => {
    const { at, flesh } = fist(limb)
    const wrist = blend(0.02, flesh, seg([0, -0.045, 0], [0.004, 0.03, 0], 0.034, 0.042))
    model(s, FINE * 0.8, matter, (x, y, z) => wrist(x, y, z) - (matter === 'skin' ? 0 : 0.003), uniform([-0.07, -0.085, -0.09], [0.14, 0.18, 0.118], 0.0056),
      typeof paint === 'function' ? paint : skinPaint(paint), at)
  }))
}
const skinPaint = (color) => {
  const tint = tinted(color)
  return (p, n) => tint(mix(C.skin, C.skinRed, 0.25 * smooth(0.2, -0.8, n[1])))
}

/** Wide trousers that end in a folded cuff over the boots. Only for who stands `APART`. */
export function trousers(s, paint, turned = paint && ((p, n) => mix(paint(p, n), C.white, 0.06))) {
  s.follow(BONES.legs, () => legs(s, paint, turned))
}

export function boots(s, paint) {
  s.follow(BONES.feet, () => s.stance.limbs.forEach((limb) => boot(s, limb, paint)))
}

/** The four flaps of the tunic under the belt. */
export function flaps(s, paint) {
  s.follow(BONES.skirt, () => skirt(s, paint))
}

/** The belt with its buckle and two cases; `bag` hangs from it. */
export function belt(s, { bag = false, ...paint } = {}) {
  s.follow(['hips', 'spine'], () => {
    strapped(s, paint)
    if (bag) pouch(s)
  })
}

/** A plain band around the waist: a sash, a girdle. */
export function sash(s, paint, { low = 0.98, high = 1.075, off = 0.02, matter = 'cloth' } = {}) {
  const fold = (x, y, z) => waist(x, y, z) - 0.004 * Math.sin(y * 150 + 1.3 * Math.sin(Math.atan2(x, z) * 2))
  s.follow(['hips', 'spine'], () => model(s, FINE, matter, sheet(matter === 'cloth' ? fold : waist, (_, y) => Math.abs(y - (low + high) / 2) - (high - low) / 2, off, 0.03, 0.01),
    uniform([-0.225, low - 0.02, -0.18], [0.225, high + 0.02, 0.18], 0.0066), paint))
}

// ---------------------------------------------------------------- cloth that hangs

/**
 * A bell of cloth from the waist: a robe, a long coat, a skirt. `wide` and `deep` are half its
 * size at the height `low`, where it ends. `open` is half the gap in front, in radians, at the
 * hem; at the belt it is closed. `back` is the same behind. A `hem` is a band of another paint.
 */
export function gown(s, paint, { top = 1.02, low = 0.06, wide = 0.33, deep = 0.3, pleats = 9, depth = 0.026, open = 0, back = 0, matter = 'cloth', hem, hemHigh = 0.05, hemMatter = matter, bones = BONES.legs, bell = 1.25, thick = 0.034 } = {}) {
  const long = top - low
  const isOpen = open > 0 || back > 0
  const field = (from, to, off) => (x, y, z) => {
    const above = Math.max(y - to, from - y)
    if (above > 0.06) return above
    const t = clamp((top - y) / long)
    const [a, b] = [0.182 + (wide - 0.182) * t ** bell, 0.135 + (deep - 0.135) * t ** bell]
    const far = hypot(x / a, z / b)
    if (far < 0.2) return Math.min(a, b) * (isOpen || y < from + 0.1 ? 0.7 : -0.7)
    const angle = Math.atan2(x, z)
    const r = hypot(x, z)
    const edge = r / far
    // Few pleats, crisp outside and round inside, and none like the next.
    const wave = Math.sin(angle * pleats * 0.5 + 0.9 * Math.sin(angle * 2 + 0.6) + 0.7 * Math.sin(y * 5 + angle))
    const pleat = depth * smooth(0.05, 0.6, t) * (1.2 * (1 - Math.abs(wave)) ** 1.3 - 0.5)
    const outer = (r - edge) * (0.55 + (0.45 * edge) / Math.max(a, b)) - pleat - off
    // Nobody sees the inside of a closed one: it is full, and hollow only near the ground.
    const depthOf = isOpen ? thick : thick + 0.4 * Math.max(0, y - from - 0.03)
    let d = Math.max(outer, -outer - depthOf)
    d = -melt(-d, -above, 0.008)
    if (open) d = -melt(-d, -(open * t ** 0.8 - Math.abs(angle)) * r, 0.01)
    if (back) d = -melt(-d, -(back * smooth(0.3, 1, t) - (Math.PI - Math.abs(angle))) * r, 0.01)
    return d * 0.8
  }
  const grid = (from, to) => uniform([-wide - 0.05, from - 0.02, -deep - 0.05], [wide + 0.05, to + 0.02, deep + 0.05], isOpen ? 0.0066 : 0.0076)
  s.follow(bones, () => {
    model(s, FINE * 1.2, matter, field(low, top, 0), grid(low, top), paint)
    if (hem) model(s, FINE, hemMatter, field(low - 0.008, low + hemHigh, 0.007), grid(low - 0.008, low + hemHigh), hem)
  })
}

/** Cloth on the shoulders, closed all around: from the neck down to `low`. */
export function mantle(s, paint, { low = 1.2, wide = 0.31, deep = 0.21, matter = 'cloth', hem, hemMatter = matter, hemHigh = 0.03, pleats = 7, depth = 0.012, point = 0 } = {}) {
  const top = 1.53
  const field = (from, off) => (x, y, z) => {
    // Lower in the middle of the breast and of the back, if it comes to a point.
    const lower = from - point * smooth(0.2, 0, Math.abs(x)) + 0.02 * smooth(0.15, 0.33, Math.abs(x))
    const above = Math.max(y - top, lower - y)
    if (above > 0.05) return above
    const t = clamp((top - y) / (top - low))
    // It lies on the shoulders, then falls.
    const over = 1 - (1 - Math.min(t * 1.25, 1)) ** 2.4
    const [a, b] = [0.085 + (wide - 0.085) * over, 0.088 + (deep - 0.088) * over]
    const far = hypot(x / a, (z + 0.012) / b)
    if (far < 0.15) return 0.05
    const angle = Math.atan2(x, z)
    const r = hypot(x, z + 0.012)
    const wave = depth * t * (1 - 2 * Math.abs(Math.sin(angle * pleats * 0.5 + 0.8 * Math.sin(angle * 2))))
    // Full inside, down to the body.
    const outer = (r - r / far) * 0.72 - wave - off
    return -melt(-Math.max(outer, -outer - 0.034), -above, 0.008) * 0.8
  }
  const grid = (to) => uniform([-wide - 0.03, low - point - 0.02, -deep - 0.045], [wide + 0.03, to + 0.015, deep + 0.035], 0.0066)
  s.follow(['chest', ...pair('shoulder', 'arm')], () => {
    model(s, FINE, matter, field(low, 0), grid(top), paint)
    if (hem) {
      const whole = field(low - 0.004, 0.004)
      const strip = (x, y, z) => y - (low - point * smooth(0.2, 0, Math.abs(x)) + 0.02 * smooth(0.15, 0.33, Math.abs(x)) + hemHigh)
      model(s, FINE, hemMatter, meet(0.004, whole, strip), grid(low + hemHigh + 0.03), hem)
    }
  })
}

/**
 * A cape: a sheet that hangs from the shoulders. `top` and `low` are its heights, `wide` half
 * its width above and below, `folds` how many. The hem can be torn: `torn` metres.
 */
export function cape(s, paint, { top = 1.46, low = 0.16, wide = [0.2, 0.4], out = 0, folds = 4, depth = 0.035, torn = 0, matter = 'cloth', thick = 0.02, rows = 14, columns = 22, bones = BONES.cape } = {}) {
  const rings = Array.from({ length: rows + 1 }, (_, i) => {
    const t = i / rows
    const half = wide[0] + (wide[1] - wide[0]) * t ** 0.8
    const line = Array.from({ length: columns + 1 }, (_, j) => {
      const u = (j / columns) * 2 - 1
      const wave = Math.cos(u * Math.PI * folds + 0.5 * Math.sin(t * 3 + u * 2))
      const ragged = torn * (noise(u * 9 + 3, 1.5, 7) - 0.5) * 2 + (torn ? 0 : 0.02 * Math.cos(u * Math.PI * folds))
      const y = top - (top - low) * t - 0.05 * (1 - u * u) * smooth(0.12, 0, t) + ragged * t ** 5
      // It goes around the shoulders above, and stands away from the heels below.
      const z = -0.125 - out - 0.23 * t - 0.055 * smooth(0, 0.25, t) + 0.1 * u ** 4 * (1 - 0.4 * t) - depth * smooth(0.05, 0.7, t) * wave
      return [u * half, y, z]
    })
    const inner = line.map(([x, y, z]) => [x * 0.985, y + 0.002, z + thick])
    return [...line, ...inner.reverse()]
  })
  s.follow(bones, () => s.loft(matter, rings, (u, v, p) => {
    const j = v * 2 * (columns + 1)
    const fold = Math.cos(((Math.min(j, 2 * columns + 1 - j) / columns) * 2 - 1) * Math.PI * folds)
    // Dark in the valleys, lighter on the ridges and towards the hem.
    return mul(paint(p, [0, 0, -1]), (0.8 + 0.24 * fold * smooth(0.05, 0.7, u)) * (0.86 + 0.2 * u))
  }))
}

/** Cloth between the legs, in front: `wide` half of it, `round` how far its sides go back. Over a robe it needs the bones of the robe. */
export function tabard(s, paint, { top = 1.0, low = 0.4, wide = 0.1, out = 0.155, away = 0.11, point = 0.07, matter = 'cloth', hem, bones = BONES.tabard, bell = 1, round = 0.05 } = {}) {
  const at = (u, t, off = 0) => [
    u * wide * (0.86 + 0.24 * t), top - (top - low) * t - (1 - Math.min(Math.abs(u), 1)) * point * t ** 3,
    out + off + away * t ** bell + 0.008 * Math.cos(u * 5) * t - round * u * u,
  ]
  const steps = (n, from, to) => Array.from({ length: n + 1 }, (_, i) => from + ((to - from) * i) / n)
  const strip = (line, thick) => [...line, ...line.map(([x, y, z]) => [x * 0.98, y, z - thick]).reverse()]
  s.follow(bones, () => {
    s.loft(matter, steps(8, 0, 1).map((t) => strip(steps(8, -1, 1).map((u) => at(u, t)), 0.02)), (u, v, p) => mul(paint(p, [0, 0, 1]), 0.82 + 0.2 * u))
    if (!hem) return
    // Only a border, a little thicker than the cloth: a whole sheet behind it would come through when it folds.
    const border = (rings) => s.loft('metal', rings, (u, v, p) => hem(p, [0, 0, 1]))
    for (const side of [-1, 1]) border(steps(8, 0, 1.02).map((t) => strip([side * 0.86, side * 1.1].map((u) => at(u, t, 0.006)), 0.032)))
    border(steps(8, -1.1, 1.1).map((u) => strip([0.94, 1.03].map((t) => at(u, t, 0.007)), 0.034)))
  })
}

// ---------------------------------------------------------------- the head

/**
 * The head with its neck. `skin` and `eyes` are colours. `hair` is `{ style, tones }`:
 * tufts (the hero), short, long, tail, bun, or nothing for the bald. `beard` is
 * `{ long, tones }`, metres under the chin (0 is a short one); `moustache` alone is `{ tones }`.
 * `soft` from 0 to 1 makes the jaw of a woman or of a boy, `kind` takes the frown of a fighter
 * from the brows, `age` draws the lines of the years. `young` takes them away: large eyes, thin
 * brows, a small chin and no shadow of a beard.
 */
export function head(s, { skin = SKIN, eyes, hair, beard, moustache, soft = 0, kind = 0, age = 0, young = 0, ears = true } = {}) {
  const tint = tinted(skin)
  const lines = (p, n) => {
    const [x, y, z] = p
    let c = blush(p, n)
    if (soft) c = mix(c, C.skinLight, 0.25 * soft)
    if (young) {
      const side = Math.abs(x)
      const clean = mix(C.skin, C.skinLight, 0.35 + 0.5 * smooth(0.1, 0.9, n[1] * 0.5 + n[2] * 0.55))
      c = mix(c, clean, young * smooth(-0.112, -0.1, y) * (1 - 0.55 * smooth(0.02, 0.012, Math.abs(y - 0.036)) * smooth(0.012, 0.02, side)))
      if (z > 0.03) c = mix(c, C.skinRed, young * 0.6 * smooth(0.026, 0.006, hypot(side - 0.05, y + 0.012)))
      if (z > 0.06) c = mix(c, mix(C.lip, C.skinRed, 0.4), young * 0.9 * smooth(1, 0.7, hypot(x / 0.022, (y + 0.049) / 0.0085)))
      if (z > 0.06) c = mix(c, C.hairDark, young * 0.5 * smooth(0.0022, 0.0008, Math.abs(y + 0.0485)) * smooth(0.022, 0.016, side))
    }
    if (age && z > 0.03) {
      const side = Math.abs(x)
      const cheek = Math.exp(-(((side - 0.024 - (0.0 - y) * 0.35) / 0.004) ** 2)) * smooth(0.008, -0.01, y) * smooth(-0.055, -0.035, y)
      const wrinkle = ((((y - 0.075) * 90) % 1) + 1) % 1 - 0.5
      const brows = Math.exp(-((wrinkle / 0.16) ** 2)) * smooth(0.068, 0.076, y) * smooth(0.11, 0.1, y)
      c = mix(c, C.skinDark, age * 0.6 * clamp(cheek + brows * 0.7))
    }
    return tint(c)
  }
  const tones = hair?.tones ?? beard?.tones ?? HAIRS.brown
  s.follow(BONES.head, () => {
    const field = face(s, lines)
    for (const side of [-1, 1]) {
      eye(s, side, eyes && [mul(tone(eyes), 0.45), tone(eyes)])
      if (ears) ear(s, side, tint)
      if (young < 0.5) brow(s, field, side, tones)
    }
    s.now.after.push(({ skin, hair, eye: ball }) => {
      if (soft) narrow(skin, soft)
      if (kind) for (const bag of [skin, hair]) if (bag) smile(bag, kind)
      if (young) for (const bag of [skin, hair, ball]) if (bag) open(bag, young)
    })
  })
  if (young >= 0.5) s.follow(BONES.head, () => [-1, 1].forEach((side) => arch(s, side, tones)))
  s.follow(['head'], () => {
    if (hair) hairdo(s, hair)
    if (beard) whiskers(s, beard.tones ?? tones, beard.long ?? 0)
    if (beard || moustache) lip(s, (beard ?? moustache).tones ?? tones)
  })
}

/** A finer jaw and a thinner neck. */
function narrow({ p }, soft) {
  for (let i = 0; i < p.length; i += 3) {
    const low = smooth(1.69, 1.58, p[i + 1])
    p[i] *= 1 - 0.2 * soft * low
    p[i + 2] -= 0.007 * soft * smooth(1.63, 1.57, p[i + 1]) * smooth(0.03, 0.1, p[i + 2])
  }
}

/** The inner ends of the brows go up, and the corners of the mouth a little. */
function smile({ p }, kind) {
  for (let i = 0; i < p.length; i += 3) {
    if (p[i + 2] < 0.075) continue
    const [side, y] = [Math.abs(p[i]), p[i + 1]]
    const brow = smooth(1.712, 1.722, y) * smooth(1.752, 1.735, y) * smooth(0.05, 0.012, side)
    const lips = smooth(0.012, 0.03, side) * smooth(0.05, 0.035, side) * smooth(1.655, 1.648, y) * smooth(1.62, 1.632, y)
    p[i + 1] = y + kind * (0.009 * brow + 0.005 * lips)
  }
}

/** A thin brow, high on the eye, and long lashes: those of a face that `open` has made. */
function arch(s, side, tones) {
  const more = { thick: 0.5, groove: 0, rows: 9, solid: false, at: FACE }
  tress(s, millimetres([[side * 13, 62, 97], [side * 31, 69.5, 95], [side * 50, 69.5, 86], [side * 66, 61, 69]]), 0.0046, { ...more, thick: 0.8, tones: [tones[0], tones[1], tones[1]], out: [side * 0.3, 0.2, 1], root: 0.7, peak: 0.3 })
  tress(s, millimetres([[side * 15, 33, 72], [side * 26, 46, 80.5], [side * 42, 49.5, 81], [side * 58, 44, 73], [side * 66, 43, 65]]), 0.0024, { ...more, tones: HAIR, dark: 1, out: [0, 0, 1], root: 0.6 })
}

/** Eyes wide open, a small nose and a small chin. */
function open({ p }, young) {
  for (let i = 0; i < p.length; i += 3) {
    if (p[i + 2] < 0.05) continue
    const side = Math.sign(p[i]) || 1
    const [x, y] = [p[i] * side, p[i + 1]]
    const near = smooth(1.05, 0.45, hypot((x - 0.0385) / 0.036, (y - 1.7145) / 0.027))
    const above = smooth(1.716, 1.728, y) * smooth(1.785, 1.76, y)
    const inner = smooth(0.05, 0.01, x)
    const nose = smooth(0.03, 0.012, x) * smooth(1.655, 1.665, y) * smooth(1.71, 1.695, y) * smooth(0.095, 0.115, p[i + 2])
    const chin = smooth(1.625, 1.58, y) * smooth(1.55, 1.575, y)
    p[i] = side * (0.0385 * near + (x - 0.0385 * near) * (1 + 0.16 * young * near)) * (1 - young * (0.16 * nose + 0.16 * chin))
    p[i + 1] = y + young * ((y - 1.7145) * 0.55 * near + above * (0.004 + 0.012 * inner) + 0.003 * nose + 0.006 * chin)
    p[i + 2] -= young * 0.005 * nose
  }
}

const millimetres =(points) => points.map((p) => mul(p, 0.001))
/** Locks that lie on the head: `[wide, turn, rise, toTurn, toRise, lift]`, as in `hero-head.js`. */
const lie = (s, [wide, turn, rise, toTurn, toRise, lift], side, options) => tress(s, millimetres([0, 0.35, 0.7, 1].map((t) =>
  over(side * (turn + (toTurn - turn) * t), rise + (toRise - rise) * t, [-9, 0, 2, lift * 0.35][Math.round(t * 3)]))), wide * 0.001, options)

/** The forehead stays free: the locks go back and to the sides. */
const COMBED = [[24, 18, 58, 78, 40, 4], [24, 10, 66, 100, 62, 6], [26, 4, 72, 160, 76, 8], [22, 30, 50, 82, 14, 6]]

function hairdo(s, { style = 'short', tones = HAIRS.brown }) {
  if (style === 'tufts') return tufts(s, tones)
  cap(s, tones)
  const options = { tones, rows: 9, thick: 0.42, root: 0.8 }
  BACK_LOCKS.forEach((lock, i) => lie(s, lock, 1, { ...options, ridge: i % 2 ? 0.2 : -0.2 }))
  for (const side of [-1, 1]) {
    SIDE_LOCKS.forEach((lock) => lie(s, lock, side, options))
    COMBED.forEach((lock) => lie(s, lock, side, options))
  }
  const falling = (points, wide, more) => tress(s, millimetres(points), wide * 0.001, { tones, rows: 14, thick: 0.6, root: 0.75, peak: 0.45, ...more })
  if (style === 'long') {
    // It parts in the middle, frames the face and lies on the back.
    for (const x of [-1, 1]) {
      falling([[x * 8, 176, 34], [x * 62, 156, 58], [x * 97, 80, 48], [x * 104, -10, 30], [x * 96, -96, 34]], 27, { out: [x, 0.2, 0.6] })
      falling([[x * 78, 130, -30], [x * 112, 40, -34], [x * 116, -60, -40], [x * 98, -170, -62]], 34, { out: [x, 0, -0.4] })
      falling([[x * 40, 150, -100], [x * 62, 40, -142], [x * 60, -90, -134], [x * 52, -230, -150]], 46, { out: [x * 0.3, 0, -1] })
    }
    falling([[0, 160, -110], [0, 40, -154], [0, -100, -146], [4, -262, -162]], 48, { out: [0, 0, -1] })
  } else if (style === 'tail') {
    falling([[0, 150, -112], [0, 160, -172], [6, 60, -206], [0, -80, -190], [8, -210, -196]], 40, { out: [0, 0.4, -1], thick: 0.9, peak: 0.35 })
    falling([[-14, 146, -110], [-24, 140, -168], [-22, 40, -192], [-26, -120, -186]], 28, { out: [-0.4, 0.4, -1], thick: 0.9 })
  } else if (style === 'bun') {
    const field = (x, y, z) => egg([0, 0.196, -0.088], [0.064, 0.056, 0.062])(x, y, z) - 0.004 * Math.sin(Math.atan2(x, z + 0.088) * 5 + y * 60)
    s.sculpt('hair', field, uniform([-0.08, 0.12, -0.17], [0.08, 0.27, -0.01], 0.0066), ([x, y, z]) => mix(tones[0], tones[1], 0.5 + 0.5 * noise(x * 60, y * 90, z * 60)), HEAD)
  }
}

/** Around the mouth and on the jaw; the locks go down from the chin. */
function whiskers(s, tones, long) {
  const jaw = (x, y, z) => {
    const line = y - (-0.03 + 0.95 * Math.max(Math.abs(x) - 0.036, 0))
    const mouth = 0.013 - hypot(Math.max(Math.abs(x) - 0.018, 0), y + 0.045)
    const r = Math.max(line, -0.13 - y, -0.035 - z, mouth)
    if (r > 0.05) return r
    const wave = 0.004 * Math.sin(x * 210 + 3 * Math.sin(y * 60)) * smooth(0, -0.03, r)
    return -melt(-(mask(x, y, z) - 0.013 - 0.012 * smooth(-0.05, -0.1, y) + wave), -r, 0.012)
  }
  s.sculpt('hair', jaw, uniform([-0.11, -0.14, -0.05], [0.11, 0.05, 0.14], 0.006), ([x, y, z]) =>
    mix(tones[0], tones[1], 0.45 + 0.6 * noise(x * 120, y * 30, z * 60)), FACE)
  if (!long) return
  const down = long * 1000
  const lock = (x, z, wide, share, lean = 0) => tress(s, millimetres([[x, -58, z - 22], [x * 1.12, -86 - down * 0.2 * share, z + 6], [x * 1.05 + lean, -92 - down * 0.62 * share, z + 12], [x * 0.7 + lean, -98 - down * share, z + 4]]),
    wide * 0.001, { tones, out: [x * 0.01, 0, 1], thick: 0.7, root: 0.8, peak: 0.4, at: FACE, rows: 12 })
  for (const side of [-1, 1]) {
    lock(side * 58, 34, 24, 0.55)
    lock(side * 38, 62, 27, 0.78, side * 3)
  }
  lock(-12, 82, 28, 0.94, -4)
  lock(16, 84, 27, 1, 5)
}

function lip(s, tones) {
  for (const side of [-1, 1]) {
    tress(s, millimetres([[side * 1, -26, 101], [side * 20, -28, 101], [side * 42, -40, 88], [side * 56, -52, 72]]), 0.0095,
      { tones, out: [side * 0.4, 0.3, 1], thick: 0.75, root: 0.8, peak: 0.35, groove: 0, rows: 8, at: FACE })
  }
}

/** The scarf of the hero: a loose collar and the tip of a bandana. `tones` are its shade, its colour, its light. */
export function scarf(s, tones, matter = 'cloth') {
  s.follow(BONES.collar, () => {
    wound(s, tones)
    if (matter === 'cloth') return
    s.now.bags[matter] = s.now.bags.cloth
    delete s.now.bags.cloth
  })
}

/**
 * A hood over the head and its collar on the shoulders, open in front. `deep` metres it comes
 * forward beyond the face, `tail` is how long its point is. `folds` are those of `creased`, and
 * `edge` is `{ matter, paint, r }`, a roll around the opening.
 */
export function hood(s, paint, { deep = 0.03, tail = 0.12, matter = 'cloth', lining = dye(0x15101a), low = 1.33, folds = [], edge } = {}) {
  const at = (x, y, z) => outside(HEAD, [x, y, z])
  const outer = blend(0.05,
    egg(at(0, 0.055, -0.03), [0.128, 0.158, 0.146]),
    seg(at(0, 0.13, 0.03), at(0, 0.02, 0.055 + deep), 0.095, 0.07),
    // Its point falls behind.
    seg(at(0, 0.14, -0.08), at(0, 0.1 - tail * 0.4, -0.16 - tail), 0.09, 0.022),
    seg(at(0, -0.06, -0.03), at(0, -0.14, -0.045), 0.105, 0.12))
  const cowl = (x, y, z) => {
    const t = clamp((1.555 - y) / (1.555 - low))
    const [a, b] = [0.108 + 0.17 * t ** 1.3, 0.11 + 0.09 * t ** 1.2]
    const far = hypot(x / a, (z + 0.015) / b)
    const r = hypot(x, z + 0.015)
    if (far < 0.1) return Math.max(-0.05, y - 1.6, low - y)
    const wave = 0.009 * t * Math.sin(Math.atan2(x, z) * 6 + 2 * Math.sin(y * 16))
    return Math.max((r - r / far) * 0.75 - wave, y - 1.6, low + 0.03 * smooth(0.12, 0.28, Math.abs(x)) - y)
  }
  const plain = blend(0.035, outer, cowl)
  const folded = folds.length ? creased(plain, folds) : undefined
  const whole = folded?.field ?? plain
  const wavy = (x, y, z) => {
    const d = whole(x, y, z)
    if (Math.abs(d) > 0.04) return d
    // Folds that go from the forehead to the nape, deeper at the sides of the neck.
    const side = Math.abs(x)
    return d + 0.005 * Math.sin(y * 62 + z * 46 + 1.5 * Math.sin(side * 30)) * smooth(1.76, 1.6, y) * smooth(0.02, 0.09, side)
  }
  const hole = blend(0.03,
    egg(at(0, 0.03, 0.0), [0.1, 0.13, 0.118]),
    // The edge of the opening: narrow at the chin, round above.
    seg(at(0, 0.055, 0.05), at(0, 0.02, 0.25), 0.083, 0.094), seg(at(0, -0.045, 0.05), at(0, -0.08, 0.25), 0.055, 0.06))
  const neck = seg([0, 1.62, 0], [0, 1.3, -0.01], 0.078, 0.086)
  const field = (x, y, z) => {
    const d = wavy(x, y, z)
    if (d > 0.05) return d
    return -melt(-d, Math.min(hole(x, y, z), neck(x, y, z)), 0.012)
  }
  const dyed = folded ? (p, n) => inFold(paint(p, n), 0.1 + 0.95 * folded.depth(p), 0, [1, 1], p) : paint
  const inside = (p, n) => (whole(...p) < -0.014 ? lining(p, n) : dyed(p, n))
  s.follow(['chest', 'neck', 'head'], () => {
    model(s, FINE, matter, field, uniform([-0.32, low - 0.02, -0.31 - tail], [0.32, 1.98, 0.2 + deep], 0.0082), inside)
    // Where the hood is cut, from one side of the chin to the other, over the forehead.
    if (edge) piping(s, edge.matter, rim(plain, hole, { o: at(0, 0.02, 0.1 + deep), x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }, 0.1), edge.r ?? 0.011, edge.paint, { rows: 36 })
  })
}

/** The breast of the tunic, on which armour and straps lie. */
export { chest, waist, calm, FINE, model, sheet, meet, under, hypot, place, within, turned }
