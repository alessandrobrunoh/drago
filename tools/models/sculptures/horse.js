/** The war horse: a neck like a tree, a chest like a door, and hair that is combed every morning. */
import { add, clamp, dice, finish, hex, melt, mix, mul, noise, onto, smooth, uniform } from '../sculpt.js'
import { Carving, Flesh, buckle, coat, strap } from './flesh.js'
import { BRONZE, IRON, LEATHER, bedroll, cloth, saddle, studs } from './tack.js'

const CHESTNUT = coat(hex(0x7e3d22), hex(0x57271c), hex(0xb06434))
const SOOT = hex(0x35201f)
const FLAX = [hex(0x8a6238), hex(0xd9b77c), hex(0xf6e3b6)]
const HORN = coat(hex(0x4b3a3c), hex(0x2c2228), hex(0x7a6258))

/** The trunk and the neck: bones and great masses. */
function trunk(flesh) {
  flesh.limb([[0, 1.03, -0.5, 0.29], [0, 1.0, -0.12, 0.335], [0, 1.02, 0.2, 0.33], [0, 1.09, 0.42, 0.29]], { k: 0.12 })
  // Withers and back.
  flesh.limb([[0, 1.35, 0.32, 0.075], [0, 1.31, 0.05, 0.07], [0, 1.27, -0.3, 0.08]], { k: 0.09 })
  // A rump like an apple cut in two.
  flesh.egg([0.135, 1.13, -0.6], [0.19, 0.255, 0.29], { turn: [14, 0, 0], k: 0.05 })
  flesh.limb([[0, 1.3, -0.72, 0.07], [0, 1.24, -0.88, 0.055]], { k: 0.05 })
  // The neck, heavy, with a crest that bends.
  flesh.limb([[0, 1.19, 0.5, 0.25], [0, 1.46, 0.66, 0.218], [0, 1.72, 0.83, 0.172], [0, 1.86, 0.94, 0.13]], { k: 0.1 })
  flesh.limb([[0, 1.34, 0.32, 0.1], [0, 1.62, 0.46, 0.105], [0, 1.88, 0.66, 0.1], [0, 1.99, 0.85, 0.085]], { k: 0.1 })
  // Its two big straps of muscle.
  flesh.limb([[0.13, 1.12, 0.6, 0.12], [0.11, 1.42, 0.74, 0.1], [0.08, 1.72, 0.92, 0.075]], { k: 0.045 })
  flesh.limb([[0.13, 1.33, 0.34, 0.1], [0.095, 1.56, 0.56, 0.095], [0.07, 1.8, 0.78, 0.08]], { k: 0.05 })
}

/** Furrows between one muscle and the next. */
function furrows(flesh) {
  for (const dots of [
    [[0.3, 1.24, 0.26, 0.012], [0.36, 1.1, 0.44, 0.02], [0.37, 0.98, 0.5, 0.012]],
    [[0.2, 1.3, 0.48, 0.012], [0.3, 1.14, 0.62, 0.02], [0.33, 0.94, 0.64, 0.012]],
    [[0.17, 1.62, 0.74, 0.01], [0.25, 1.38, 0.62, 0.02], [0.27, 1.26, 0.52, 0.012]],
    [[0.33, 1.06, -0.36, 0.012], [0.37, 0.9, -0.38, 0.02], [0.35, 0.72, -0.42, 0.01]],
    [[0.3, 1.12, -0.74, 0.012], [0.345, 0.96, -0.68, 0.02], [0.3, 0.78, -0.62, 0.012]],
    [[0.3, 0.88, 0.62, 0.01], [0.3, 0.76, 0.54, 0.014], [0.27, 0.64, 0.53, 0.008]],
  ]) flesh.furrow(dots, { k: 0.05 })
}

function limbs(flesh) {
  // Chest: two breasts with a furrow between them.
  flesh.egg([0.125, 1.03, 0.63], [0.145, 0.2, 0.15], { turn: [-14, 12, 0], k: 0.04 })
  // Shoulder, in two bands, and what moves the elbow.
  flesh.limb([[0.13, 1.33, 0.3, 0.075], [0.22, 1.16, 0.46, 0.105], [0.235, 1.0, 0.58, 0.11]], { k: 0.035 })
  flesh.egg([0.235, 0.95, 0.4], [0.105, 0.19, 0.15], { turn: [-24, 0, 0], k: 0.035 })
  // Forearm.
  flesh.limb([[0.225, 0.9, 0.5, 0.115], [0.215, 0.76, 0.49, 0.105], [0.205, 0.6, 0.5, 0.07]], { k: 0.04 })
  flesh.egg([0.205, 0.575, 0.507], [0.074, 0.085, 0.078], { k: 0.025 })
  flesh.limb([[0.205, 0.52, 0.495, 0.058], [0.205, 0.24, 0.47, 0.054]], { k: 0.03 })
  flesh.limb([[0.205, 0.5, 0.455, 0.03], [0.205, 0.24, 0.43, 0.034]], { k: 0.025 })
  flesh.egg([0.205, 0.2, 0.465], [0.07, 0.07, 0.078], { k: 0.03 })
  // Thigh, stifle, what the hamstrings do behind.
  flesh.egg([0.215, 0.98, -0.52], [0.135, 0.29, 0.22], { turn: [-22, 0, 8], k: 0.05 })
  flesh.limb([[0.16, 1.14, -0.84, 0.1], [0.195, 0.93, -0.74, 0.12], [0.205, 0.75, -0.6, 0.09]], { k: 0.035 })
  flesh.egg([0.235, 0.8, -0.4], [0.09, 0.1, 0.09], { k: 0.05 })
  // Second thigh, hock with its point, cannon.
  flesh.limb([[0.225, 0.79, -0.46, 0.115], [0.22, 0.66, -0.62, 0.09], [0.215, 0.55, -0.74, 0.064]], { k: 0.04 })
  flesh.limb([[0.215, 0.76, -0.64, 0.05], [0.213, 0.6, -0.8, 0.034]], { k: 0.05 })
  flesh.egg([0.213, 0.52, -0.765], [0.07, 0.095, 0.075], { k: 0.025 })
  flesh.limb([[0.213, 0.46, -0.76, 0.06], [0.21, 0.23, -0.715, 0.056]], { k: 0.03 })
  flesh.egg([0.21, 0.2, -0.705], [0.07, 0.07, 0.078], { k: 0.03 })
}

/** The skull, long and dry. */
function head(flesh) {
  flesh.limb([[0, 1.955, 0.95, 0.115], [0, 1.85, 1.12, 0.108], [0, 1.72, 1.29, 0.085], [0, 1.62, 1.44, 0.075]], { k: 0.06 })
  // The bone of the nose, the ring of the eye, the round cheek.
  flesh.limb([[0.035, 1.98, 1.03, 0.05], [0.03, 1.83, 1.24, 0.04], [0.02, 1.69, 1.44, 0.035]], { k: 0.035 })
  flesh.limb([[0.095, 1.965, 1.0, 0.045], [0.112, 1.945, 1.085, 0.04], [0.09, 1.88, 1.15, 0.035]], { k: 0.025 })
  flesh.egg([0.07, 1.8, 1.02], [0.075, 0.125, 0.12], { k: 0.03 })
  flesh.limb([[0.095, 1.84, 1.13, 0.022], [0.075, 1.73, 1.28, 0.02]], { k: 0.025 })
  // Muzzle and nostrils.
  flesh.egg([0.045, 1.61, 1.455], [0.065, 0.085, 0.085], { turn: [35, 0, 0], k: 0.04 })
  flesh.limb([[0.07, 1.665, 1.5, 0.026], [0.085, 1.625, 1.485, 0.024]], { k: 0.02 })
  flesh.hole([0.085, 1.632, 1.525], [0.022, 0.034, 0.024], { k: 0.015 })
  flesh.hole([0.14, 1.905, 1.105], [0.026, 0.024, 0.03], { k: 0.02 })
  // Ears that listen in front.
  flesh.lock([[0.065, 2.0, 0.94, 0.04], [0.082, 2.08, 0.95, 0.052], [0.094, 2.16, 0.97, 0.034], [0.09, 2.225, 0.985, 0.008]], [0.2, 0.1, 1], { k: 0.02, flat: 0.55, tag: 'ear' })
  flesh.cut([[0.082, 2.06, 0.995, 0.018], [0.096, 2.17, 1.002, 0.01]], { k: 0.015 })
}

const hair = ({ seed, along }, n) => {
  const t = clamp(along * 0.9 + (seed - 0.5) * 0.35 + 0.12 * n[1])
  return t < 0.45 ? mix(FLAX[0], FLAX[1], smooth(0, 0.45, t)) : mix(FLAX[1], FLAX[2], smooth(0.45, 1, t))
}

/** Mane, forelock, tail, and the feathers over the hooves. */
function tresses(carving, skin) {
  const random = dice(11)
  const mane = new Flesh(0.012)
  // Down the crest, one lock on each side in turn, blown back.
  const crest = [[2.06, 0.9], [2.06, 0.74], [1.98, 0.6], [1.84, 0.46], [1.7, 0.37], [1.56, 0.29]]
    .map(([y, z]) => onto(skin, [0, y, z], [0, 1, 0], 0.012).o.slice(1))
  mane.limb(crest.map(([y, z]) => [0, y - 0.01, z, 0.055]), { k: 0.03, seed: 0.55 })
  crest.forEach(([y, z], i) => {
    for (const side of [-1, 1]) {
      const long = random(0.92, 1.12) * (i > 4 ? 0.7 : 1) * (side === (i % 2 ? 1 : -1) ? 1.15 : 0.85)
      const back = random(0.07, 0.13)
      const dz = side > 0 ? 0.03 : -0.02
      mane.lock([
        [side * -0.01, y + 0.015, z + 0.05 + dz, 0.045], [side * 0.085, y + 0.03, z + dz, 0.078],
        [side * 0.17, y - 0.1 * long, z - 0.01 + dz, 0.082], [side * (0.2 + 0.02 * long), y - 0.27 * long, z - back * 0.7 + dz, 0.058],
        [side * (0.225 + 0.03 * long), y - 0.42 * long, z - back * 2.1 + dz, 0.005],
      ], [side, 0.45, 0], { alone: true, flat: 0.42, seed: random(0, 1) })
    }
  })
  for (const [x, long, turn] of [[0.03, 1, 0.5], [-0.045, 0.85, 0.9], [0.085, 0.72, 0.2]]) {
    mane.lock([[x * 0.4, 2.06, 0.9, 0.045], [x, 2.085, 1.0, 0.055], [x * 1.4, 2.03, 1.09, 0.048], [x * 1.3, 2.03 - 0.13 * long, 1.09 + 0.07 * long, 0.006]], [0, 1, 0.6], { alone: true, flat: 0.5, seed: turn })
  }
  const top = carving.piece(1100, ['head', 'neck.2', 'neck.1', 'chest'])
  top.sculpt('hair', mane.field, uniform([-0.27, 1.0, 0.08], [0.27, 2.16, 1.2], 0.015), (p, n) => hair(mane.owner(p), n))

  const tail = new Flesh(0.012)
  tail.limb([[0, 1.25, -0.82, 0.07], [0, 1.27, -0.95, 0.07], [0, 1.12, -1.1, 0.075], [0, 0.85, -1.15, 0.06]], { k: 0.03, seed: 0.2 })
  for (let i = 0; i < 9; i++) {
    const a = (i / 9) * Math.PI * 2 + 0.2
    const [c, s] = [Math.cos(a), Math.sin(a)]
    const long = random(0.82, 1.08)
    const sway = random(-0.03, 0.05)
    tail.lock([
      [c * 0.03, 1.29 + s * 0.02, -0.88, 0.04], [c * 0.075, 1.28 + s * 0.05, -1.02, 0.06], [c * 0.115, 1.05 + s * 0.03, -1.15 - s * 0.075, 0.075],
      [c * 0.12 + sway, 0.74, -1.18 - s * 0.085, 0.07], [c * 0.07 + sway * 2, 0.74 - 0.38 * long, -1.13 - s * 0.05, 0.007],
    ], [c, 0.1, -s], { alone: true, flat: 0.55, seed: random(0, 1) })
  }
  carving.piece(450, ['hips', 'tail.1', 'tail.2', 'tail.3']).sculpt('hair', tail.field, uniform([-0.24, 0.3, -1.36], [0.26, 1.4, -0.76], 0.0165), (p, n) => hair(tail.owner(p), n))

  for (const [bone, x, z] of [['fore', 0.205, 0.465], ['hind', 0.21, -0.705]]) {
    const tuft = new Flesh(0.012)
    tuft.limb([[x, 0.3, z, 0.06], [x, 0.16, z + 0.01, 0.085]], { k: 0.02, seed: 0.35 })
    for (let i = 0; i < 9; i++) {
      const a = (i / 9) * Math.PI * 2 + 0.35
      const [c, s] = [Math.sin(a), Math.cos(a)]
      // Longest behind.
      const behind = smooth(0.4, -1, s)
      const top = 0.31 + 0.09 * behind + random(-0.02, 0.02)
      tuft.lock([
        [x + c * 0.045, top, z + s * 0.045, 0.026], [x + c * 0.09, top - 0.1, z + s * 0.09, 0.046],
        [x + c * 0.13, 0.13, z + 0.015 + s * 0.13, 0.05], [x + c * (0.15 + 0.03 * behind), 0.035, z + 0.02 + s * (0.155 + 0.05 * behind), 0.012],
      ], [c, 0.35, s], { flat: 0.55, seed: random(0, 1) })
    }
    for (const side of [1, -1]) {
      const bones = [`${bone}.${bone === 'fore' ? 2 : 3}.${side > 0 ? 'L' : 'R'}`, `${bone}.${bone === 'fore' ? 3 : 4}.${side > 0 ? 'L' : 'R'}`]
      const piece = carving.piece(190, bones)
      const grid = side > 0 ? uniform([0.015, 0, z - 0.25], [0.42, 0.45, z + 0.22], 0.0165) : uniform([-0.42, 0, z - 0.25], [-0.015, 0.45, z + 0.22], 0.0165)
      piece.sculpt('hair', tuft.field, grid, (p, n) => hair(tuft.owner(p), n))
      const hoof = (px, y, pz) => {
        const k = 1.12 - 0.36 * clamp(y / 0.17)
        const d = Math.sqrt((Math.abs(px) - x) ** 2 + ((pz - z - 0.045 + y * 0.16) * 0.9) ** 2) - 0.125 * k
        return -melt(-melt(d * 0.9, 9, 0.01), -(Math.abs(y - 0.082) - 0.082), 0.02)
      }
      const low = side > 0 ? uniform([0.04, -0.02, z - 0.16], [0.38, 0.19, z + 0.24], 0.018) : uniform([-0.38, -0.02, z - 0.16], [-0.04, 0.19, z + 0.24], 0.018)
      carving.piece(50, [bones[1]]).sculpt('plain', hoof, low, HORN)
    }
  }
}

function harness(carving, skin, hull) {
  const { lies } = cloth(carving, {
    body: hull, under: skin, from: -0.86, to: 0.3, reach: [0.52, 0.66, 1.5],
    hem: (z) => 0.84 + 0.12 * smooth(-0.1, 0.3, z) + 0.05 * smooth(-0.6, -0.86, z),
  })
  saddle(carving, { body: lies, seat: [1.405, 0.02], flap: 0.93, belly: skin })
  bedroll(carving, lies, [1.425, -0.4], 0.22, 0.062)
  const straps = carving.piece(520)
  // Around the breast, up to the saddle, with an iron shield where they meet.
  for (const side of [-1, 1]) {
    strap(straps, 'leather', skin, [[0, 1.12, 0.9], [side * 0.2, 1.13, 0.76], [side * 0.36, 1.19, 0.5], [side * 0.36, 1.22, 0.24]], 0.04, 0.016, LEATHER, { rows: 12, off: 0.006 })
    strap(straps, 'leather', skin, [[side * 0.02, 1.13, 0.9], [side * 0.16, 1.33, 0.72], [side * 0.16, 1.44, 0.46], [0, 1.52, 0.3]], 0.03, 0.014, LEATHER, { rows: 11, off: 0.006 })
    buckle(straps, onto(skin, [side * 0.33, 1.15, 0.6], [0, 1, 0], 0.024), 0.046, 0.05, 0.012, BRONZE)
    studs(straps, skin, [[side * 0.13, 1.12, 0.86], [side * 0.22, 1.13, 0.74]], 0.018)
  }
  const boss = onto(skin, [0, 1.12, 0.95], [0, 1, 0], 0.012)
  straps.dome('metal', boss, 0.1, 0.045, (r, a) => (r > 0.72 ? BRONZE([r, a, 0]) : IRON([r, a, 1])), { sides: 14, rows: 5 })
  straps.dome('metal', { ...boss, o: add(boss.o, boss.z, 0.03) }, 0.036, 0.036, (r, a) => BRONZE([r, a, 2]), { sides: 8, rows: 3 })
}

function bridle(carving, skin) {
  const piece = carving.piece(520, ['head'])
  // A plate of iron on the face, with a rib and a border of bronze.
  const region = (x, y, z) => {
    const t = (2.03 - y) / 0.4
    const wide = 0.082 - 0.032 * smooth(0.2, 1, t) + 0.018 * smooth(0.25, 0, t)
    return Math.max(Math.abs(x) - wide, 1.665 - y + Math.abs(x) * 0.9, y - 2.04 + Math.abs(x) * 0.5, 0.93 - z)
  }
  const plate = (x, y, z) => {
    const r = region(x, y, z)
    if (r > 0.05) return r
    const s = skin(x, y, z)
    return Math.max(-melt(-r, -(s - 0.016 - 0.012 * smooth(0.02, 0, Math.abs(x))), 0.008), -s - 0.02)
  }
  carving.piece(170, ['head']).sculpt('plain', plate, uniform([-0.13, 1.62, 0.92], [0.13, 2.08, 1.55], 0.0125), IRON)
  for (const side of [-1, 1]) {
    const edge = [[0.075, 2.01, 0.99], [0.09, 1.95, 1.09], [0.07, 1.86, 1.2], [0.052, 1.77, 1.33], [0.04, 1.71, 1.42], [0, 1.675, 1.49]]
    strap(piece, 'metal', skin, edge.map(([x, y, z]) => [x * side, y, z]), 0.012, 0.012, BRONZE, { rows: 9, off: 0.014 })
  }
  piece.dome('metal', onto(skin, [0, 1.98, 1.18], [0, 1, 0]), 0.032, 0.05, (r, a) => BRONZE([r, a, 2]), { sides: 8, rows: 3 })
  for (const side of [-1, 1]) {
    const cheek = [side * 0.16, 1.83, 1.08]
    strap(piece, 'leather', skin, [[0, 1.67, 1.53], [side * 0.12, 1.68, 1.42], [side * 0.12, 1.6, 1.33], [side * 0.03, 1.55, 1.3]], 0.024, 0.012, LEATHER, { rows: 8, off: 0.004 })
    strap(piece, 'leather', skin, [[side * 0.06, 2.06, 0.95], [side * 0.15, 1.95, 0.96], cheek, [side * 0.12, 1.66, 1.38]], 0.02, 0.012, LEATHER, { rows: 9, off: 0.004 })
    const bit = onto(skin, [side * 0.13, 1.6, 1.4], [0, 1, 0], 0.014)
    buckle(piece, bit, 0.036, 0.036, 0.01, BRONZE)
    studs(piece, skin, [cheek], 0.02)
    piece.dome('eye', onto(skin, [side * 0.2, 1.905, 1.115], [0, 1, 0], -0.006), 0.029, 0.018, (r) => (r < 0.8 ? hex(0x1c1013) : hex(0x4a2415)), { sides: 10, rows: 4, tall: 0.8 })
  }
}

export function horse() {
  const carving = new Carving()
  const [body, hull] = [new Flesh(), new Flesh(0.1)]
  trunk(body)
  limbs(body)
  furrows(body)
  head(body)
  // What the cloth feels of all that: no furrows.
  trunk(hull)
  hull.egg([0.2, 1.0, -0.52], [0.16, 0.3, 0.3], { k: 0.15 })
  hull.limb([[0.13, 1.14, -0.82, 0.13], [0.16, 0.93, -0.74, 0.14]], { k: 0.12 })
  const skin = body.field
  carving.piece(2440).sculpt('plain', skin, [
    [-0.42, 0.018, 0.42], [0.1, 0.018, 1.5, 0.0145, 2.25], [-0.98, 0.018, 0.92, 0.0145, 1.58],
  ], (p, n) => {
    const [x, y, z] = p
    let c = CHESTNUT(p, n)
    // Pale rings on the rump and the shoulder, as on a horse that eats well.
    const ring = noise(x * 19 + 3, y * 19, z * 19)
    c = mix(c, hex(0xc47a44), 0.32 * smooth(0.6, 0.78, ring) * smooth(0.85, 1.1, y) * smooth(1.6, 1.35, y))
    c = mix(c, SOOT, 0.85 * smooth(0.72, 0.42, y))
    // The nose is dark; between the eyes there is a star.
    const nose = smooth(1.3, 1.46, z) * smooth(1.5, 1.6, y)
    c = mix(c, SOOT, 0.75 * nose)
    if (body.owner(p).tag === 'ear') c = mix(c, SOOT, 0.4 * smooth(2.05, 2.2, y))
    return mul(c, 1 + 0.12 * n[1])
  })
  const jaw = new Flesh(0.03)
  jaw.limb([[0, 1.72, 1.04, 0.08], [0, 1.6, 1.24, 0.06], [0, 1.53, 1.37, 0.045]])
  jaw.egg([0, 1.525, 1.4], [0.055, 0.042, 0.055], { turn: [35, 0, 0] })
  carving.piece(130, ['jaw']).sculpt('plain', jaw.field, uniform([-0.11, 1.45, 0.94], [0.11, 1.82, 1.48], 0.0135), (p, n) => mix(CHESTNUT(p, n), SOOT, 0.75 * smooth(1.2, 1.36, p[2])))
  tresses(carving, skin)
  harness(carving, skin, hull.field)
  bridle(carving, skin)
  return carving.group('horse', finish)
}
