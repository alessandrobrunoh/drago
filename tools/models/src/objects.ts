import { ARCANE, blend, scale, step, steel, SUN, type Drawing, type Rgb } from './materials.ts'
import type { Model } from './models.ts'
import { noise } from './noise.ts'
import { gem } from './parts.ts'
import { Piece, type Material, type Place } from './sculpture.ts'
import { arch, archStones, at, beam, between, dish, hang, pole, rivet, Site } from './shapes.ts'
import { ball, box, cone, egg, limb, ring, rock, Solid, trail } from './solid.ts'
import {
  BEAM, black, boards, brass, DARK_STONE, GLASS, glossy, GREY, joined, lift, LINEN, LOG, masonry, NIGHT, OAK, rocky, rope, SACK, soft, timber, WINE,
} from './surfaces.ts'

/** Walls of wood, chests, ways between the floors and small things. Two metres of the game are one here. */

const bark = timber(LOG, 21)
const oak = timber(OAK, 23)
const dark = timber(BEAM, 25)
const stone = rocky(GREY)
const darkStone = rocky(DARK_STONE)
const shiny = lift(steel)
/** Half a tile, where the pieces of a wall meet, and a little more to leave no line. */
const SIDE = 0.25
const MEET = SIDE + 0.004

/** A trunk with its point cut by an axe, from zero up. */
function stake(site: Site, x: number, z: number, r: number, tall: number, seed: number): void {
  const solid = new Solid((a, y, c) => {
    const wide = r * (1 + 0.06 * noise(y * 6, seed, 0, 4))
    let side = Math.hypot(a, c) - wide
    // Four blows for the point.
    for (let i = 0; i < 4; i++) {
      const angle = i * 1.571 + seed
      side = Math.max(side, (a * Math.sin(angle) + c * Math.cos(angle) + (y - tall) * 0.42) * 0.92)
    }
    return Math.max(side, -y) * 0.92
  }, tall * 0.56, 0, tall / 2, 0)
  site.put(solid, bark, at(x, 0, z, seed * 50, 1.6 * noise(seed, 0, 0, 5), 1.6 * noise(seed, 1, 0, 5)))
}

/** The two rails that hold the trunks, up to the side of the tile. */
function rails(site: Site, heights: readonly number[], from: number): void {
  for (const y of heights) {
    for (const z of [0.071, -0.071]) {
      const { frame } = between([from, y, z], [MEET, y, z])
      site.put(limb([0, -0.05, 0], [0, 0.4, 0], 0.026, 0.026).between(0, MEET - from), joined(dark, MEET - from, 'y'), frame)
    }
  }
}
/** Rope around a rail, where it meets the trunks. */
const tie = (site: Site, x: number, y: number): void => {
  for (const z of [0.071, -0.071]) for (const shift of [-0.019, 0, 0.019]) site.put(ring(0.0285, 0.0115), rope(), at(x + shift, y, z, 0, 0, 90))
}

const RAILS = [0.3, 0.68]
function palisadePost(): Piece[] {
  const site = new Site(new Piece(0.0075))
  stake(site, 0, 0, 0.068, 1.02, 1)
  for (const y of RAILS) {
    for (const dy of [-0.021, 0, 0.021]) site.put(ring(0.072, 0.0125).at(0, y + dy, 0), rope())
  }
  site.put(rock(0.062, 0.04, 0.05, 11, 12, 0.14).at(0.05, 0.016, 0.07), stone).put(rock(0.05, 0.036, 0.045, 12, 12, 0.14).at(-0.055, 0.014, -0.07), stone)
  return [site.piece]
}
function palisadeArm(): Piece[] {
  const site = new Site(new Piece(0.0075))
  stake(site, 0.1, 0.004, 0.0565, 0.93, 2)
  stake(site, 0.2, -0.004, 0.0585, 0.985, 3)
  rails(site, RAILS, 0)
  for (const y of RAILS) tie(site, 0.15, y)
  return [site.piece]
}

/** Squared, with a cap of iron: nobody takes it for the wall. */
function gatePost(): Piece[] {
  const site = new Site(new Piece(0.0075))
  site.put(box(0.066, 0.43, 0.066, 0.014).at(0, 0.43, 0), oak)
  site.put(box(0.079, 0.045, 0.079, 0.012).at(0, 0.045, 0), darkStone)
  for (const y of [0.24, 0.62]) site.put(box(0.074, 0.026, 0.074, 0.009).at(0, y, 0), black)
  site.put(box(0.08, 0.026, 0.08, 0.01).at(0, 0.855, 0), black)
  site.put(gem(0.062, 0.125, 0.062).turn(0, 45, 0).at(0, 0.885, 0), black).put(ring(0.05, 0.012).at(0, 0.89, 0), brass)
  for (const turn of [0, 90, 180, 270]) {
    for (const y of [0.24, 0.62]) site.put(rivet(0.0145), brass, at(0, y, 0, turn).multiply(at(0, 0, 0.073)))
  }
  return [site.piece]
}
function gateArm(): Piece[] {
  const site = new Site(new Piece(0.0075))
  const end = MEET
  site.put(box(0.2, 0.33, 0.026, 0.004).at(0.06, 0.4, 0).keep(box(end, 1, 1)), joined(boards(OAK, 0.0835, 27), end))
  // The beams and the iron go on in the next tile at the same height.
  const across = (y: number, tall: number, deep: number, material: Material) => {
    const { frame } = between([0, y, 0], [1, y, 0])
    site.put(box(tall, 0.3, deep, 0.01).at(0, 0.3, 0).keep(box(1, end, 1)), joined(material, end, 'y'), frame)
  }
  across(0.1, 0.036, 0.046, dark)
  across(0.74, 0.036, 0.046, dark)
  across(0.43, 0.026, 0.037, black)
  for (const z of [1, -1]) {
    beam(site, [0.05, 0.13, z * 0.034], [0.215, 0.7, z * 0.034], 0.05, 0.026, dark, 29)
    for (const [x, y] of [[0.105, 0.43], [0.19, 0.43], [0.105, 0.1], [0.19, 0.1], [0.105, 0.74], [0.19, 0.74]] as const) {
      site.put(rivet(0.0155), y === 0.43 ? brass : black, at(x, y, z * (y === 0.43 ? 0.036 : 0.045), z > 0 ? 0 : 180))
    }
  }
  // Points of iron on the top.
  for (const x of [0.105, 0.19]) site.put(gem(0.024, 0.085, 0.018).at(x, 0.795, 0), black)
  return [site.piece]
}

/** Half a barrel along x, with the hinge at zero: it goes from there towards +z. */
const vaultLid = (w: number, deep: number, tall: number) => new Solid((x, y, z) => {
  const [a, b] = [(z - deep) / deep, Math.max(y, 0) / tall]
  const near = Math.hypot(a, b)
  const round = (near - 1) * Math.min(deep, tall) * (near > 1 ? 1 : 1)
  return Math.max(round * 0.9, Math.abs(x) - w, -y)
}, Math.hypot(w, deep, tall), 0, tall / 2, deep)

interface Chest {
  w: number
  /** Half the depth. */
  deep: number
  tall: number
  round: number
  wood: Material
  iron: Material
  gold: Material
}
/** The body, from zero up. Its inside is `hollow` when somebody opens it. */
function coffer(site: Site, { w, deep, tall, wood, iron, gold }: Chest, isOpen: boolean): void {
  let body = box(w, tall / 2, deep, 0.01).at(0, tall / 2, 0)
  if (isOpen) body = body.cut(box(w - 0.028, tall / 2, deep - 0.028, 0.006).at(0, tall / 2 + 0.05, 0))
  site.put(body, wood)
  const rim = box(w + 0.009, 0.017, deep + 0.009, 0.006).at(0, tall - 0.017, 0)
  site.put(isOpen ? rim.cut(box(w - 0.02, 1, deep - 0.02)) : rim, iron)
  site.put(box(w + 0.011, 0.02, deep + 0.011, 0.007).at(0, 0.02, 0), iron)
  for (const x of [1, -1]) {
    for (const z of [1, -1]) {
      site.put(box(0.03, tall / 2, 0.03, 0.009).cut(box(0.03, 1, 0.03).at(-x * 0.022, 0, -z * 0.022)).at(x * (w - 0.017), tall / 2, z * (deep - 0.017)), iron)
      site.put(rock(0.034, 0.026, 0.034, 40, 10, 0.08).at(x * (w - 0.012), 0.012, z * (deep - 0.012)), gold)
    }
    // Handles on the sides.
    site.put(ring(0.032, 0.0085).keep(box(1, 1, 0.032).at(0, 0, 0.024)), gold, at(x * (w + 0.008), tall * 0.62, 0, 90, 0).multiply(at(0, 0, 0, 0, 90)))
  }
  for (const x of [w * 0.5, -w * 0.5]) {
    const band = box(0.02, tall / 2, deep + 0.007, 0.005).at(x, tall / 2, 0)
    site.put(isOpen ? band.cut(box(1, 1, deep - 0.02)) : band, iron)
    for (const y of [0.3, 0.65]) site.put(rivet(0.0115), gold, at(x, tall * y, deep + 0.008))
  }
}
function lid(site: Site, { w, deep, round, wood, iron, gold }: Chest): void {
  const inside = vaultLid(w - 0.026, deep - 0.026, round - 0.026).at(0, -0.002, 0.026)
  site.put(vaultLid(w, deep, round).cut(inside), wood)
  for (const x of [w - 0.018, w * 0.5, -w * 0.5, 0.018 - w]) {
    const isEnd = Math.abs(x) > w * 0.6
    site.put(vaultLid(isEnd ? 0.026 : 0.02, deep + 0.009, round + 0.009).at(x, 0, -0.009).cut(vaultLid(w, deep - 0.012, round - 0.012).at(0, -0.002, 0.012)), iron)
    for (const angle of [28, 62]) {
      const k = (angle * Math.PI) / 180
      site.put(rivet(0.0115), gold, at(x, Math.sin(k) * (round + 0.008), deep + Math.cos(k) * (deep + 0.008), 0, -angle))
    }
  }
  site.put(box(w + 0.009, 0.014, deep + 0.009, 0.005).at(0, 0.014, deep).cut(box(w - 0.02, 1, deep - 0.02).at(0, 0, deep)), iron)
  // The hasp comes down over the lock.
  site.put(box(0.03, 0.045, 0.012, 0.006).at(0, 0.01, deep * 2 + 0.014), gold)
}

const TREASURE: Chest = { w: 0.215, deep: 0.145, tall: 0.2, round: 0.125, wood: boards(OAK, 0.055, 31), iron: brass, gold: brass }
/** Where the hinge is on the chest, in metres of the game. */
export const HINGE = [0, TREASURE.tall * 2, -TREASURE.deep * 2] as const

function chest(): Piece[] {
  const site = new Site(new Piece(0.0068))
  coffer(site, { ...TREASURE, iron: black }, true)
  // Gold up to the border.
  const heap = new Solid((x, y, z) => {
    const hill = 0.155 + 0.03 * Math.cos(x * 9) * Math.cos(z * 12) + 0.008 * noise(x * 40, 0, z * 40, 5)
    return Math.max((y - hill) * 0.7, Math.abs(x) - 0.19, Math.abs(z) - 0.12, 0.04 - y)
  }, 0.25, 0, 0.1, 0)
  site.put(heap, brass)
  for (let i = 0; i < 16; i++) {
    const [x, z] = [0.155 * noise(i, 0, 0, 77), 0.09 * noise(i, 1, 0, 77)]
    site.put(cone(-0.005, 0.005, 0.0215, 0.0215).grow(0.001), brass, at(x, 0.166 + 0.025 * Math.cos(x * 9) * Math.cos(z * 12), z, i * 40, 30 * noise(i, 2, 0, 77), 30 * noise(i, 3, 0, 77)))
  }
  site.put(gem(0.032, 0.036).at(0.09, 0.188, 0.03), glossy(WINE)).put(gem(0.027, 0.033).at(-0.1, 0.186, 0.05), glossy(GLASS))
  // The lock.
  site.put(box(0.038, 0.04, 0.014, 0.009).at(0, 0.142, 0.156), brass).put(box(0.0075, 0.017, 0.017, 0.003).at(0, 0.137, 0.156), black)
  return [site.piece]
}
function chestLid(): Piece[] {
  const site = new Site(new Piece(0.0068))
  lid(site, { ...TREASURE, iron: black })
  return [site.piece]
}

/** The chest of the bank: iron, more than wood. */
function vault(): Piece[] {
  const site = new Site(new Piece(0.0072))
  const strong: Chest = { w: 0.225, deep: 0.17, tall: 0.24, round: 0.14, wood: boards([[0.12, 0.08, 0.2], [0.24, 0.3, 0.46], [0.6, 0.72, 0.84]], 0.07, 33), iron: shiny, gold: brass }
  site.put(box(0.248, 0.022, 0.2, 0.01).at(0, 0.022, 0), darkStone)
  const body = site.from(at(0, 0.04, 0))
  coffer(body, strong, false)
  lid(body.from(at(0, strong.tall, -strong.deep)), strong)
  // A great lock like a sun, and two more chains.
  const lock = body.from(at(0, 0.165, strong.deep + 0.012))
  lock.put(cone(-0.012, 0.016, 0.068, 0.062), brass, at(0, 0, 0, 0, 90))
  for (let i = 0; i < 8; i++) lock.put(gem(0.0175, 0.04, 0.012).at(0, 0.071, 0), brass, at(0, 0, 0, 0, 0, i * 45))
  lock.put(cone(-0.012, 0.02, 0.042, 0.04), black, at(0, 0, 0, 0, 90)).put(ball(0.014).add(box(0.0065, 0.018, 0.014).at(0, -0.016, 0), 0.004), brass, at(0, 0.004, 0.014))
  return [site.piece]
}

/** The arch of a dungeon. The magic in it is of the game. */
function portal(): Piece[] {
  const site = new Site(new Piece(0.0085))
  const paving = masonry({ colors: GREY, w: 0.17, h: 0.09, seed: 81, moss: 0.5 })
  site.put(box(0.49, 0.03, 0.2, 0.014).at(0, 0.028, 0.0), paving)
  site.put(box(0.42, 0.025, 0.15, 0.012).at(0, 0.075, 0), masonry({ colors: DARK_STONE, w: 0.15, h: 0.09, seed: 82, moss: 0.3 }))
  const eye: Drawing = (x, y, z) => (Math.abs(z) > 0.03 ? SUN(x / 0.09, y / 0.09) * 0.09 : 1)
  const carved = rocky(GREY, { drawing: eye, wide: 0.0085, light: ARCANE })
  const deep = 0.095
  for (const s of [1, -1]) {
    site.put(box(0.1, 0.075, 0.13, 0.018), darkStone, at(s * 0.385, 0.155, 0, 0, 0, s))
    site.put(box(0.078, 0.115, deep, 0.018), carved, at(s * 0.385, 0.34, 0, 0, 0, -s * 1.5))
    site.put(box(0.083, 0.095, deep * 1.04, 0.018), stone, at(s * 0.387, 0.55, 0, 0, 0, s * 2))
    site.put(box(0.095, 0.034, deep * 1.18, 0.012), darkStone, at(s * 0.385, 0.675, 0, 0, 0, -s))
    site.put(rock(0.075, 0.06, 0.07, 90 + s, 13, 0.14), stone, at(s * 0.4, 0.08, 0.13)).put(rock(0.05, 0.04, 0.05, 94 + s, 12, 0.14), darkStone, at(s * 0.3, 0.115, 0.14))
  }
  const count = 7
  for (let i = 0; i < count; i++) {
    const angle = ((i + 0.5) / count) * Math.PI
    const isKey = i === 3
    const out = 0.385 + (isKey ? 0.022 : 0.006 * noise(i, 0, 0, 83))
    site.put(
      box((0.385 * Math.PI) / count / 2 + 0.004, isKey ? 0.105 : 0.08, deep * (isKey ? 1.2 : 1), 0.017), i % 2 ? carved : stone,
      at(Math.cos(angle) * out, 0.7 + Math.sin(angle) * out, 0, 0, 0, (angle * 180) / Math.PI - 90 + 2 * noise(i, 1, 0, 83)),
    )
  }
  // Two horns over the key, and ivy that has been there longer than the arch.
  for (const s of [1, -1]) site.put(trail([[s * 0.075, 1.15, 0, 0.034], [s * 0.15, 1.2, 0, 0.028], [s * 0.19, 1.275, 0, 0.006]], 0.02), darkStone)
  const ivy = soft([[0.07, 0.2, 0.17], [0.24, 0.46, 0.2], [0.68, 0.84, 0.36]])
  for (let i = 0; i < 30; i++) {
    const t = i / 29
    const angle = 0.12 + t * 1.1
    const [x, y] = t < 0.45 ? [0.42 + 0.03 * noise(i, 0, 0, 85), 0.22 + t * 1.1] : [Math.cos(angle) * 0.44, 0.7 + Math.sin(angle) * 0.44]
    site.put(gem(0.03 + 0.008 * noise(i, 3, 0, 85), 0.038, 0.014), ivy, at(x + 0.045 * noise(i, 1, 0, 85), y + 0.02 * noise(i, 4, 0, 85), deep + 0.008, 30 * noise(i, 2, 0, 85), -14, i * 70))
  }
  return [site.piece]
}

/** The way in which the camera of the game looks, that never turns. */
const [LOOK_X, LOOK_Y] = [-Math.cos((49 * Math.PI) / 180) * Math.SQRT1_2, -Math.sin((49 * Math.PI) / 180)]

interface Pit {
  isOut: (x: number, z: number) => boolean
  /** Height of its bottom: lower than zero. */
  bottom: (x: number, z: number) => number
  wall: Material
  floor: Material
  /** Metres after which nothing is seen. */
  dark: number
  night?: Rgb
}
/**
 * A pit on flat ground. The ground of the game cannot be cut, but its camera
 * never turns: what it would see down there is painted on the lid.
 */
const pit = ({ isOut, bottom, wall, floor, dark, night = [0.025, 0.015, 0.055] }: Pit): Material => ({
  paint(place) {
    let [x, y, z] = [place.x, 0, place.z]
    const pace = 0.004
    let isFloor = false
    for (let i = 0; i < 500; i++) {
      x += LOOK_X * pace
      z += LOOK_X * pace
      y += LOOK_Y * pace
      if (y < bottom(x, z)) {
        isFloor = true
        break
      }
      if (isOut(x, z) || y < -dark * 1.2) break
    }
    // Bright on the border of a step, dark at its foot.
    const drop = isFloor ? bottom(x, z) - bottom(x - 0.014, z) : 0
    const rise = isFloor ? bottom(x + 0.03, z) - bottom(x, z) : 0
    const there: Place = { ...place, x, y, z, tall: 1, up: isFloor ? 1 : 0.05, edge: drop > 0.01 ? 0.9 : 0, hidden: rise > 0.01 ? 0.45 : 0.1 }
    const look = (isFloor ? floor : wall).paint(there)
    const deep = step(-0.02, -dark, y)
    return { color: blend(scale(look.color, 0.95), night, deep), rough: 0.9, metal: 0 }
  },
})

function stairsDown(): Piece[] {
  const site = new Site(new Piece(0.0085))
  const [a, b] = [0.385, 0.27]
  const STEP = 0.11
  site.put(box(a + 0.02, 0.006, b + 0.02, 0.002).at(0, 0.006, 0), pit({
    isOut: (x, z) => x < -a || Math.abs(z) > b,
    bottom: (x) => -0.075 * (Math.floor((a - x) / STEP) + 0.3),
    wall: masonry({ colors: GREY, w: 0.13, h: 0.075, seed: 101 }),
    floor: rocky(GREY),
    dark: 0.56,
  }))
  // The border: long stones, higher behind.
  const stones = (from: number, to: number, count: number, put: (at: number, half: number, i: number) => void) => {
    for (let i = 0; i < count; i++) put(from + ((to - from) * (i + 0.5)) / count, (to - from) / count / 2 - 0.002, i)
  }
  stones(-0.47, 0.47, 5, (x, half, i) => {
    site.put(box(half, 0.055 + 0.008 * noise(i, 0, 0, 7), 0.052, 0.015), i % 2 ? stone : darkStone, at(x, 0.045, -b - 0.052, 1.5 * noise(i, 1, 0, 7)))
    site.put(box(half, 0.03 + 0.005 * noise(i, 2, 0, 7), 0.048, 0.014), i % 2 ? darkStone : stone, at(x, 0.024, b + 0.05, 1.5 * noise(i, 3, 0, 7)))
  })
  stones(-b, b, 3, (z, half, i) => site.put(box(0.05, 0.06, half, 0.015), i % 2 ? darkStone : stone, at(-a - 0.052, 0.048, z)))
  stones(-b, b, 2, (z, half) => site.put(box(0.05, 0.014, half, 0.008), stone, at(a + 0.045, 0.012, z)))
  // Two pillars where one goes in, and two behind.
  for (const z of [1, -1]) {
    site.put(box(0.055, 0.12, 0.055, 0.016).at(a + 0.05, 0.11, z * (b + 0.055)), darkStone)
    site.put(box(0.066, 0.02, 0.066, 0.01).at(a + 0.05, 0.235, z * (b + 0.055)), stone).put(ball(0.045).at(a + 0.05, 0.285, z * (b + 0.055)), brass)
  }
  site.put(box(0.055, 0.075, 0.055, 0.016).at(-a - 0.05, 0.075, -b - 0.05), stone)
  return [site.piece]
}

function stairsUp(): Piece[] {
  const site = new Site(new Piece(0.009))
  const COUNT = 6
  const [run, rise] = [0.125, 0.088]
  for (let i = 0; i < COUNT; i++) {
    const front = 0.49 - i * run
    const tall = (i + 1) * rise
    const back = -0.3
    site.put(
      box(0.36, tall / 2, (front - back) / 2, 0.013), masonry({ colors: GREY, w: 0.2, h: rise, seed: 111 + i, moss: i < 2 ? 0.45 : 0 }),
      at(0.004 * noise(i, 0, 0, 9), tall / 2, (front + back) / 2, 0.8 * noise(i, 1, 0, 9)),
    )
    // The step comes out over the one below, worn in the middle.
    site.put(box(0.37, 0.016, 0.05, 0.01).bend((x, y, z) => [x, y + 0.009 * Math.cos(x * 5), z], 0.95, 0.01), stone, at(0, tall - 0.008, front - 0.038))
  }
  const top = COUNT * rise
  // The door where they go.
  site.put(box(0.43, 0.66, 0.08, 0.014).at(0, 0.66, -0.4).cut(arch(0.2, 0.56, 0.3).at(0, top, -0.4)), masonry({ colors: DARK_STONE, w: 0.17, h: 0.094, seed: 121 }))
  site.put(box(0.21, 0.29, 0.02).at(0, top + 0.28, -0.44), soft(NIGHT))
  archStones(site.from(at(0, top, -0.325)), 0.2, 0.56, 0.085, 0.045, stone, 130, 2, 5)
  for (let i = 0; i < 4; i++) site.put(box(0.1, 0.034 + 0.018 * noise(i, 2, 0, 9), 0.092, 0.014), i % 2 ? stone : darkStone, at(-0.33 + i * 0.22, 1.33, -0.4, 0, 0, 3 * noise(i, 3, 0, 9)))
  for (const s of [1, -1]) {
    // A wall that comes down on both sides, lower than the steps on the right.
    for (let i = 0; i < 3; i++) {
      const [z, tall] = [0.38 - i * 0.25, 0.15 + i * 0.155]
      site.put(box(0.05, tall / 2 + 0.028, 0.124, 0.016), i % 2 ? darkStone : masonry({ colors: DARK_STONE, w: 0.15, h: 0.08, seed: 125 + i }), at(s * 0.425, tall / 2 + 0.02, z))
      site.put(box(0.06, 0.018, 0.13, 0.01), stone, at(s * 0.425, tall + 0.055, z))
    }
  }
  return [site.piece]
}

const jagged = (angle: number, seed: number) => 1 + 0.13 * Math.sin(angle * 5 + seed) + 0.08 * Math.cos(angle * 9 + 1) + 0.05 * Math.sin(angle * 16 + seed)
function hole(): Piece[] {
  const site = new Site(new Piece(0.0085))
  const r = 0.335
  const inside = (x: number, z: number) => Math.hypot(x, z) - r * jagged(Math.atan2(x, z), 0)
  site.put(new Solid((x, y, z) => Math.max(inside(x, z) * 0.7 - 0.03, Math.abs(y - 0.007) - 0.006), 0.5), pit({
    isOut: (x, z) => inside(x, z) > 0, bottom: () => -9, wall: rocky(DARK_STONE), floor: darkStone, dark: 0.62, night: [0.05, 0.02, 0.1],
  }))
  // Slabs that broke, tilted towards the pit.
  for (let i = 0; i < 13; i++) {
    const angle = (i / 13) * Math.PI * 2 + 0.1 * noise(i, 0, 0, 13)
    const out = r * jagged(angle, 0) + 0.066
    const size = 0.085 + 0.018 * noise(i, 1, 0, 13)
    site.put(rock(size, 0.042 + 0.012 * noise(i, 2, 0, 13), 0.075, 140 + i, 12, 0.16, 0.01), i % 3 ? stone : darkStone,
      at(Math.sin(angle) * Math.min(out, 0.43), 0.014, Math.cos(angle) * Math.min(out, 0.43), (angle * 180) / Math.PI, 9 + 6 * noise(i, 3, 0, 13)))
  }
  for (const [x, z, s] of [[0.2, 0.44, 0.03], [-0.43, 0.24, 0.026], [0.45, -0.2, 0.026], [-0.2, -0.45, 0.028]] as const) site.put(rock(s, s * 0.7, s, 160, 11, 0.14).at(x, 0.012, z), stone)
  // A board that is still there.
  beam(site, [-0.46, 0.066, 0.16], [0.02, 0.055, 0.46], 0.07, 0.026, oak, 165)
  return [site.piece]
}

/** A rope from the floor above, with knots to climb it. */
function climbingRope(): Piece[] {
  const site = new Site(new Piece(0.008))
  for (let i = 0; i < 11; i++) {
    const angle = (i / 11) * Math.PI * 2
    const out = 0.33 + 0.06 * noise(i, 0, 0, 15)
    const s = 0.066 + 0.024 * noise(i, 1, 0, 15)
    site.put(rock(s, s * 0.7, s * 0.9, 170 + i, 12, 0.15), i % 3 ? stone : darkStone, at(Math.sin(angle) * out, 0.02, Math.cos(angle) * out, i * 55))
  }
  beam(site, [-0.36, 0.05, -0.22], [0.1, 0.09, -0.36], 0.07, 0.05, dark, 181)
  const path = (y: number) => [0.02 * Math.sin(y * 3.4), 0.016 * Math.cos(y * 2.8)] as const
  const strand = rope()
  let last = [0.1, 0.03, 0.06] as [number, number, number]
  for (let i = 0; i <= 9; i++) {
    const y = 0.07 + i * 0.175
    const next = [path(y)[0], y, path(y)[1]] as [number, number, number]
    pole(site, last, next, 0.0265, 0.0265, strand)
    if (i % 2) site.put(egg(0.05, 0.046, 0.05).at(...next), strand)
    last = next
  }
  // The rest of it lies on the ground.
  for (const [y, r] of [[0.024, 0.14], [0.062, 0.125], [0.096, 0.105]] as const) site.put(ring(r, 0.0245), strand, at(0.03, y, 0.02, 0, 3, 4))
  for (const s of [-1, 0, 1]) pole(site, [last[0], last[1], last[2]], [last[0] + s * 0.03, last[1] + 0.07, last[2] + 0.012 * s], 0.012, 0.005, strand)
  return [site.piece]
}

function trapdoor(): Piece[] {
  const site = new Site(new Piece(0.0085))
  site.put(box(0.37, 0.007, 0.37).at(0, 0.007, 0), soft(NIGHT))
  for (let i = 0; i < 12; i++) {
    const side = Math.floor(i / 3)
    const along = ((i % 3) - 1) * 0.285 + 0.05
    site.put(box(0.138, 0.036 + 0.006 * noise(i, 0, 0, 17), 0.055, 0.015), i % 2 ? stone : darkStone, at(0, 0.03, 0, side * 90).multiply(at(along, 0, 0.415, 2 * noise(i, 1, 0, 17))))
  }
  // Two leaves: one is not quite closed.
  const leaves = boards(OAK, 0.09, 35)
  for (const s of [1, -1]) {
    const leaf = site.from(at(s * 0.355, 0.058, 0, 0, 0, s === 1 ? -11 : 0)).from(at(-s * 0.177, 0, 0))
    leaf.put(box(0.174, 0.35, 0.019, 0.007), leaves, at(0, 0, 0, 0, 90))
    for (const z of [0.22, -0.22]) {
      leaf.put(box(0.165, 0.007, 0.034, 0.005).at(s * 0.008, 0.021, z), black)
      for (const x of [-0.1, 0, 0.1]) leaf.put(rivet(0.015), brass, at(x, 0.028, z, 0, -90))
    }
    leaf.put(ring(0.048, 0.0125), brass, at(-s * 0.1, 0.034, 0, 0, 8)).put(egg(0.024, 0.016, 0.018).at(-s * 0.055, 0.03, 0), black)
  }
  return [site.piece]
}

/** Iron on a plinth, with coals that are out: the flame is of the game. */
function brazier(): Piece[] {
  const site = new Site(new Piece(0.0068))
  plinth(site)
  const iron = black
  site.put(dish(0.162, 0.1, 0.02).at(0, 0.385, 0), iron)
  site.put(ring(0.16, 0.0165).at(0, 0.482, 0), brass)
  site.put(cone(0.17, 0.4, 0.034, 0.044), iron).put(ring(0.044, 0.014).at(0, 0.3, 0), brass)
  for (let i = 0; i < 4; i++) {
    const turn = at(0, 0, 0, i * 90)
    site.put(trail([[0, 0.2, 0.125, 0.02], [0, 0.29, 0.07, 0.016], [0, 0.38, 0.105, 0.015], [0, 0.47, 0.17, 0.0145], [0, 0.55, 0.188, 0.004]], 0.012), iron, turn)
    site.put(ring(0.024, 0.007).turn(0, 0, 90), brass, at(0, 0, 0, i * 90 + 45).multiply(at(0, 0.44, 0.168)))
  }
  for (let i = 0; i < 12; i++) {
    const [a, out] = [i * 2.4, 0.03 + 0.029 * Math.sqrt(i)]
    site.put(rock(0.04, 0.032, 0.036, 190 + i, 11, 0.16), rocky(i % 4 === 1 ? DARK_STONE : NIGHT), at(Math.sin(a) * out, 0.478, Math.cos(a) * out, i * 60))
  }
  return [site.piece]
}
function plinth(site: Site): void {
  const eight = (r: number, low: number, high: number) => box(r, (high - low) / 2, r, 0.014).keep(box(r, 1, r).turn(0, 45, 0), 0.01).at(0, (low + high) / 2, 0)
  site.put(eight(0.2, 0, 0.055), darkStone).put(eight(0.15, 0.04, 0.17), masonry({ colors: GREY, w: 0.12, h: 0.06, seed: 141, moss: 0.3 })).put(eight(0.172, 0.16, 0.2), stone)
}

/** What somebody carried when they fell. Here as large as in the game. */
function sack(): Piece[] {
  const site = new Site(new Piece(0.0065))
  const cloth = soft(SACK)
  const body = egg(0.175, 0.15, 0.155).at(0, 0.125, 0).add(egg(0.09, 0.07, 0.085).at(0.045, 0.265, 0), 0.09)
    .bend((x, y, z) => {
      const fold = 1 + 0.045 * Math.sin(Math.atan2(x, z) * 7) * Math.min(1, Math.max(0, y * 4))
      return [x * fold, y, z * fold]
    }, 0.85, 0.02).between(0, 1, 0.02)
  site.put(body, cloth)
  const neck = site.from(at(0.06, 0.312, 0, 0, 0, -16))
  neck.put(cone(-0.03, 0.075, 0.034, 0.082).bend((x, y, z) => {
    const fold = 1 + 0.2 * Math.sin(Math.atan2(x, z) * 8) * Math.max(0, y * 12)
    return [x * fold, y, z * fold]
  }, 0.6, 0.02), cloth)
  for (const y of [-0.004, 0.017]) neck.put(ring(0.043, 0.0115).at(0, y, 0), rope())
  neck.put(hang([0.03, 0, 0.035], [0.075, -0.13, 0.095], 0.02, 0.008), rope())
  // A patch, and what comes out of it.
  site.put(box(0.05, 0.045, 0.012, 0.008), soft(WINE), at(-0.035, 0.13, 0.147, -13, -6, 12))
  for (const [x, z, t] of [[0.15, 0.12, 10], [0.115, 0.165, 24], [0.19, 0.06, -20]] as const) site.put(cone(-0.006, 0.006, 0.028, 0.028).grow(0.001), brass, at(x, 0.014, z, 0, t * 0.5, t * 0.4))
  site.put(gem(0.028, 0.034).at(0.055, 0.03, 0.185), glossy(GLASS))
  return [site.piece]
}

function pile(): Piece[] {
  const site = new Site(new Piece(0.0065))
  // A shield below, then a book, a flask, coins and a dagger.
  site.put(egg(0.17, 0.05, 0.17).between(0.005, 1, 0.008), dark, at(-0.02, 0, 0, 0, 0, 5)).put(ring(0.158, 0.0165), shiny, at(-0.02, 0.022, 0, 0, 0, 5))
  site.put(box(0.088, 0.024, 0.066, 0.008), soft(WINE), at(-0.055, 0.075, -0.03, 28, 0, 7)).put(box(0.083, 0.0165, 0.07, 0.004), soft(LINEN), at(-0.052, 0.075, -0.026, 28, 0, 7))
  site.put(box(0.014, 0.027, 0.069, 0.004), brass, at(-0.055, 0.0755, -0.03, 28, 0, 7))
  const flask = site.from(at(0.085, 0.045, -0.055, 0, 0, -8))
  flask.put(egg(0.056, 0.052, 0.056).at(0, 0.045, 0).add(cone(0.07, 0.125, 0.02, 0.018), 0.025), glossy([[0.35, 0.04, 0.12], [0.86, 0.14, 0.24], [1, 0.68, 0.6]]))
  flask.put(cone(0.118, 0.15, 0.0185, 0.021), dark).put(ring(0.021, 0.0065).at(0, 0.108, 0), brass)
  for (let i = 0; i < 9; i++) {
    const [a, out] = [i * 2.4, 0.018 * i]
    site.put(cone(-0.006, 0.006, 0.027, 0.027).grow(0.001), brass, at(0.05 + Math.sin(a) * out * 0.6, 0.068 - i * 0.004, 0.085 + Math.cos(a) * out * 0.4, i * 30, 18 * noise(i, 0, 0, 19), 18 * noise(i, 1, 0, 19)))
  }
  const dagger = site.from(at(-0.11, 0.092, 0.08, 62, 84))
  dagger.put(new Solid((x, y, z) => Math.max((Math.abs(x) - Math.min(0.0215, (0.16 - y) * 0.6)) * 0.8, (Math.abs(z) - 0.0085 + Math.abs(x) * 0.2) * 0.9, -y), 0.1, 0, 0.08, 0), shiny)
  dagger.put(box(0.043, 0.0095, 0.0135, 0.005), brass).put(cone(-0.07, 0, 0.0125, 0.0125), soft(BEAM)).put(ball(0.0185).at(0, -0.078, 0), brass)
  site.put(gem(0.032, 0.036).at(0.0, 0.118, -0.0), glossy(GLASS))
  return [site.piece]
}

const wall = (sculpt: () => Piece[]): Model => ({ sculpt, triangles: 1_400, size: 512, teams: 1, scale: 2 })
const furniture = (sculpt: () => Piece[], more: Partial<Model> = {}): Model => ({ sculpt, triangles: 2_000, size: 512, teams: 1, scale: 2, ...more })

export const OBJECTS: Record<string, Model> = {
  'palisade-post': wall(palisadePost),
  'palisade-arm': wall(palisadeArm),
  'gate-post': wall(gatePost),
  'gate-arm': wall(gateArm),
  vault: furniture(vault),
  chest: furniture(chest),
  'chest-lid': furniture(chestLid, { triangles: 1_000 }),
  portal: furniture(portal),
  'stairs-down': furniture(stairsDown),
  'stairs-up': furniture(stairsUp),
  hole: furniture(hole),
  rope: furniture(climbingRope),
  trapdoor: furniture(trapdoor),
  brazier: furniture(brazier),
  sack: furniture(sack, { scale: 1, triangles: 1_200 }),
  pile: furniture(pile, { scale: 1, triangles: 1_500 }),
}
