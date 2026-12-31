import { Matrix4 } from 'three'
import { cloth, crystal, MOUNTAIN, steel, type Drawing } from './materials.ts'
import type { Model } from './models.ts'
import { noise } from './noise.ts'
import { gem, sheet } from './parts.ts'
import { Piece } from './sculpture.ts'
import {
  arch, archStones, at, barrel, beam, between, door, gable, log, pole, rivet, Site, slope, thatch, tiles, window,
} from './shapes.ts'
import { ball, box, cone, egg, limb, ring, rock, Solid, trail } from './solid.ts'
import {
  BEAM, black, BLUE, BLUE_TILE, boards, brass, coals, DARK_STONE, GLASS, glossy, GREY, HOT, LEAF, lift, LINEN, lit, LOG, made, masonry, OAK, plaster,
  RED_TILE, rocky, rope, SACK, soft, straw, striped, tiled, timber, WINE, type Rows,
} from './surfaces.ts'

/**
 * The buildings of the city, the tower of the island and the core of the
 * territory. Three metres of the game are one here. Who plays sees the sides
 * that look at +x and +z, and the roofs.
 */

const oak = timber(OAK, 3)
const dark = timber(BEAM, 5)
const bark = timber(BEAM, 9)
const cut = made({
  colors: LOG,
  over: (color, { x, z }) => {
    const age = 0.5 + 0.5 * Math.sin(Math.hypot(x, z) * 420)
    return [color[0] * (0.78 + 0.22 * age), color[1] * (0.74 + 0.26 * age), color[2] * (0.7 + 0.3 * age)]
  },
})
const footing = masonry({ colors: GREY, w: 0.15, h: 0.075, moss: 0.55 })
const chimneyStone = masonry({ colors: DARK_STONE, w: 0.1, h: 0.058, seed: 23 })
const stone = rocky(GREY)
const darkStone = rocky(DARK_STONE)
const glow = lit(HOT, 0.42)

/** Corners, sills and braces of the walls of a house, `half` wide and `deep` long. */
function timbers(site: Site, half: number, deep: number, low: number, eave: number, braces: boolean): void {
  let seed = 40
  for (const x of [1, -1]) {
    for (const z of [1, -1]) beam(site, [x * half, low, z * deep], [x * (half + 0.006), eave + 0.03, z * deep], 0.082, 0.082, dark, seed++)
  }
  for (const side of [1, -1]) {
    for (const y of [low + 0.03, eave - 0.01]) {
      beam(site, [-half, y, side * deep], [half, y + 0.008, side * deep], 0.062, 0.066, dark, seed++)
      beam(site, [side * half, y, -deep], [side * half, y - 0.006, deep], 0.066, 0.062, dark, seed++)
    }
  }
  if (!braces) return
  beam(site, [half + 0.004, low + 0.06, -deep + 0.05], [half + 0.004, eave - 0.04, -deep + 0.21], 0.045, 0.045, dark, seed++)
  beam(site, [half + 0.004, low + 0.06, deep - 0.05], [half + 0.004, eave - 0.04, deep - 0.2], 0.045, 0.045, dark, seed++)
}

/** The boards along the edges of a gable, that cross over the ridge like horns. */
function horns(site: Site, x: number, eave: number, ridge: number, z: number): void {
  const [dx, dy] = [x / Math.hypot(x, ridge - eave), (ridge - eave) / Math.hypot(x, ridge - eave)]
  for (const end of [1, -1]) {
    for (const side of [1, -1]) {
      const out = z * end + side * 0.012
      beam(site, [side * (x + 0.03 * dx), eave - 0.03 * dy + 0.012, out], [-side * 0.085 * dx, ridge + 0.085 * dy + 0.035, out], 0.066, 0.05, oak, side + end * 3 + 60)
    }
    site.put(rivet(0.02), black, at(0, ridge + 0.03, z * end + end * 0.034))
  }
}

function chimney(site: Site, x: number, z: number, low: number, high: number, r: number): void {
  const body = box(r, (high - low) / 2, r, 0.014).at(0, (high + low) / 2, 0)
    .bend((a, y, c) => [a + 0.02 * noise(y * 4, 0, 0, 5), y, c + 0.02 * noise(y * 4, 1, 0, 5)], 0.9, 0.02)
  const place = site.from(at(x, 0, z, 4))
  place.put(body, chimneyStone)
  place.put(box(r * 1.28, 0.024, r * 1.28, 0.011).cut(box(r * 0.62, 0.1, r * 0.62)), stone, at(0, high, 0, 3))
  place.put(box(r * 0.7, 0.012, r * 0.7), coals, at(0, high - 0.02, 0))
}

/** A box with flowers in it, under a window. */
function flowers(site: Site, w: number): void {
  site.put(box(w, 0.026, 0.03, 0.008), oak)
  const green = soft(LEAF)
  const petals = [soft([[0.45, 0.05, 0.2], [0.9, 0.2, 0.28], [1, 0.62, 0.5]]), soft([[0.5, 0.25, 0.05], [0.98, 0.72, 0.16], [1, 0.95, 0.6]])]
  const count = Math.round(w / 0.026)
  for (let i = 0; i < count; i++) {
    const x = -w + ((i + 0.5) * 2 * w) / count
    site.put(egg(0.03, 0.026, 0.03).at(x, 0.034, 0.004 * noise(i, 0, 0, 3)), green)
    site.put(egg(0.0165, 0.014, 0.0165).at(x + 0.004, 0.058 + 0.008 * noise(i, 1, 0, 3), 0.014 + 0.01 * noise(i, 2, 0, 3)), petals[i % 2]!)
  }
}

/** Where people live: straw on the roof, light in the windows, wood for the winter. */
function house(): Piece[] {
  const site = new Site(new Piece(0.0085))
  const [half, eave, ridge, x] = [0.415, 0.77, 1.37, 0.545]
  const steep = (ridge - eave) / x
  site.put(box(0.462, 0.075, 0.462, 0.016).at(0, 0.06, 0), footing)
  site.put(gable(half, half, 0.12, ridge - 0.02, steep), plaster)
  timbers(site, half, half, 0.13, eave - 0.01, true)
  // The gable: a post, a beam and two braces that hold the ridge.
  for (const z of [half, -half]) {
    beam(site, [0, 0.8, z], [0, 1.28, z], 0.06, 0.06, dark, 71)
    beam(site, [-0.25, 0.82, z], [-0.02, 1.06, z], 0.045, 0.05, dark, 72)
    beam(site, [0.25, 0.82, z], [0.02, 1.06, z], 0.045, 0.05, dark, 73)
  }
  for (const side of [1, -1] as const) {
    const { frame, long } = slope(side, x, eave, ridge)
    site.put(thatch(0.585, long + 0.03, 4, 0.05, 0.05, 81 + side), straw, frame)
  }
  // The ridge is a roll of straw, tied with ropes.
  const top = (z: number) => ridge + 0.055 + 0.05 * (z / 0.585) ** 2
  const ends = [-0.6, -0.3, 0, 0.3, 0.6]
  for (let i = 0; i + 1 < ends.length; i++) {
    const [a, b] = [ends[i]!, ends[i + 1]!]
    const { frame, long } = between([0, top(a), a], [0, top(b), b])
    site.put(limb([0, 0, 0], [0, long, 0], 0.074, 0.074), straw, frame)
  }
  for (const z of [-0.42, -0.14, 0.14, 0.42]) site.put(ring(0.077, 0.011), rope(), at(0, top(z), z, 0, 90))
  horns(site, x, eave + 0.05, ridge + 0.09, 0.615)

  // The door, under a small roof of boards.
  const front = site.from(at(-0.14, 0.1, half + 0.012))
  door(front, 0.108, 0.44, boards(OAK, 0.046, 4))
  archStones(front, 0.108, 0.44, 0.062, 0.034, stone, 90)
  site.put(box(0.16, 0.034, 0.05, 0.014), stone, at(-0.14, 0.03, 0.448))
  window(site.from(at(0.21, 0.42, half + 0.008)), 0.078, 0.094, glow, oak)
  flowers(site.from(at(0.21, 0.29, half + 0.04)), 0.1)
  window(site.from(at(0, 0.93, half + 0.012)), 0.05, 0.05, glow, oak)
  // A larger window on the side, with its shutters.
  window(site.from(at(half + 0.008, 0.43, 0.02, 90)), 0.092, 0.108, glow, oak, boards([[0.07, 0.17, 0.25], [0.16, 0.44, 0.5], [0.55, 0.85, 0.76]], 0.03, 6))
  flowers(site.from(at(half + 0.045, 0.285, 0.02, 90)), 0.105)
  // Wood for the winter.
  let i = 0
  for (const [z, y] of [[-0.41, 0.045], [-0.325, 0.045], [-0.24, 0.045], [-0.37, 0.118], [-0.283, 0.118], [-0.327, 0.19]] as const) {
    log(site, [0.36, y, z], [0.492, y + 0.004 * (i++ % 3), z], 0.043, bark, cut)
  }
  chimney(site, 0.27, -0.24, 0.8, 1.42, 0.078)
  site.from(at(0.41, 0, 0.42)).put(rock(0.07, 0.055, 0.06, 7, 12, 0.14), stone)
  return [site.piece]
}

/** The smithy: a forge as large as the house, its chimney, an anvil in the yard. */
function shop(): Piece[] {
  const site = new Site(new Piece(0.0085))
  // The house is on the side that is seen less, and the yard before it.
  const home = site.from(at(-0.165, 0, 0))
  const [half, deep, eave, ridge, x] = [0.27, 0.42, 0.66, 1.2, 0.43]
  const rows: Rows = { wide: 0.128, tall: Math.hypot(x, ridge - eave) / 6, seed: 301 }
  site.put(box(0.492, 0.032, 0.492, 0.014).at(0, 0.022, 0), masonry({ colors: DARK_STONE, w: 0.17, h: 0.17, seed: 17, moss: 0.3 }))
  home.put(gable(half, deep, 0.02, ridge - 0.02, (ridge - eave) / x), masonry({ colors: GREY, w: 0.15, h: 0.088, seed: 31, moss: 0.35 }))
  timbers(home, half, deep, 0.03, eave, false)
  beam(home, [-half, 0.73, deep], [half, 0.735, deep], 0.07, 0.075, dark, 101)
  for (const side of [1, -1] as const) {
    const { frame } = slope(side, x, eave, ridge)
    home.put(tiles(0.55, 6, { ...rows, seed: rows.seed + side }, 0.026, 0.045), tiled(RED_TILE, { ...rows, seed: rows.seed + side }), frame)
  }
  const top = (z: number) => ridge + 0.03 + 0.045 * (z / 0.55) ** 2
  for (let i = 0; i < 7; i++) {
    const [a, b] = [-0.56 + i * 0.16, -0.56 + (i + 1) * 0.16]
    const { frame, long } = between([0, top(a) + 0.008, a], [0, top(b), b + 0.012])
    home.put(cone(0, long, 0.062, 0.05), tiled(RED_TILE, { wide: 9, tall: 9, seed: 330 + i }), frame)
  }
  horns(home, x, eave, ridge, 0.555)

  // Its door and its sign: an anvil in a ring of gold.
  const front = home.from(at(0, 0.05, deep + 0.012))
  door(front, 0.11, 0.42, boards(OAK, 0.05, 8))
  archStones(front, 0.11, 0.42, 0.062, 0.036, darkStone, 110)
  // It hangs from the horns, where the roof does not hide it.
  const plate = home.from(at(0, 1.03, 0.6))
  plate.put(cone(-0.02, 0.02, 0.115, 0.115), dark, at(0, 0, 0, 0, 90)).put(ring(0.112, 0.017), brass, at(0, 0, 0.012, 0, 90))
  anvil(plate.from(at(0, -0.062, 0.03)).from(new Matrix4()), 0.62, 0.02, brass)

  // The forge: a hearth, its hood and the chimney over it.
  const forge = site.from(at(0.27, 0, -0.2))
  const brick = masonry({ colors: DARK_STONE, w: 0.115, h: 0.07, seed: 37 })
  const mouth = arch(0.108, 0.25, 0.17).at(0, 0.17, 0.2)
  const side = arch(0.09, 0.22, 0.1).turn(0, 90, 0).at(0.2, 0.17, 0.02)
  forge.put(box(0.2, 0.26, 0.21, 0.018).at(0, 0.26, 0).cut(mouth, 0.008).cut(side, 0.008), brick)
  forge.put(new Solid((a, y, c) => {
    const t = Math.max(0, Math.min(1, (y - 0.5) / 0.24))
    const wide = 0.205 - 0.095 * t * (2 - t)
    return Math.max(Math.abs(a) - wide, Math.abs(c) - wide, Math.abs(y - 0.63) - 0.14) * 0.75
  }, 0.33, 0, 0.63, 0).grow(-0.01).grow(0.01), brick)
  forge.put(box(0.222, 0.026, 0.232, 0.011).at(0, 0.505, 0), darkStone)
  forge.put(box(0.108, 0.31, 0.108, 0.014).at(0, 1.05, 0).bend((a, y, c) => [a + 0.012 * Math.sin(y * 9), y, c], 0.9, 0.02), brick)
  forge.put(box(0.142, 0.03, 0.142, 0.013).cut(box(0.07, 0.1, 0.07)).at(0, 1.35, 0), darkStone, at(0, 0, 0, 3))
  forge.put(box(0.12, 0.022, 0.12, 0.01).at(0, 1.13, 0), darkStone)
  forge.put(box(0.078, 0.01, 0.078), coals, at(0, 1.33, 0))
  archStones(forge.from(at(0, 0.17, 0.2)), 0.108, 0.25, 0.048, 0.034, darkStone, 120, 1, 5)
  archStones(forge.from(at(0.19, 0.17, 0.02, 90)), 0.09, 0.22, 0.044, 0.034, darkStone, 130, 1, 5)
  // Coals up to the mouth: the fire has to be seen from above.
  forge.put(egg(0.155, 0.075, 0.17).at(0.03, 0.18, 0.05), coals)
  forge.put(box(0.13, 0.12, 0.012), lit(HOT, 0.6), at(0.01, 0.29, -0.0))

  // The yard: the anvil on its stump, the water, what is ready.
  const stump = site.from(at(0.235, 0.045, 0.235, 32))
  log(stump, [0, 0, 0], [0, 0.14, 0], 0.084, bark, cut)
  stump.put(ring(0.085, 0.008), black, at(0, 0.1, 0))
  anvil(stump.from(at(0, 0.14, 0)), 1.25, 0.06, lift(steel))
  hammer(stump.from(at(0.0, 0.31, 0.0, 60, 0, 90)))
  const tub = site.from(at(0.42, 0.045, 0.42))
  barrel(tub, 0.066, 0.14, boards(OAK, 0.022, 12))
  tub.put(cone(0.1, 0.135, 0.052, 0.052), glossy(GLASS))
  for (const [x, z, lean] of [[0.42, 0.13, -9], [0.445, 0.09, 6]] as const) {
    const blade = site.from(at(x, 0.05, z, 70, lean))
    blade.put(box(0.02, 0.14, 0.006, 0.004).at(0, 0.14, 0), black).put(box(0.045, 0.009, 0.012, 0.004).at(0, 0.27, 0), brass)
    blade.put(cone(0.27, 0.34, 0.009, 0.009), oak).put(ball(0.014).at(0, 0.345, 0), brass)
  }
  return [site.piece]
}

/** Along x, with the horn towards +x. `deep` is half its depth. */
function anvil(site: Site, size: number, deep: number, material: typeof black): void {
  const s = size
  site.put(box(0.075 * s, 0.017 * s, deep * 0.95, 0.007 * s).at(0, 0.017 * s, 0), material)
  site.put(box(0.04 * s, 0.03 * s, deep * 0.6, 0.007 * s).at(0, 0.05 * s, 0), material)
  site.put(box(0.078 * s, 0.024 * s, deep, 0.007 * s).at(-0.012 * s, 0.092 * s, 0).add(limb([0.05 * s, 0.096 * s, 0], [0.142 * s, 0.108 * s, 0], Math.min(0.026 * s, deep), 0.006 * s), 0.012), material)
}

function hammer(site: Site): void {
  site.put(cone(-0.07, 0.09, 0.0085, 0.0085), oak).put(box(0.042, 0.021, 0.021, 0.006).at(0, 0.09, 0), black)
}

/** The workshop of who asks for nothing: a counter open to all, under an awning. */
function freeShop(): Piece[] {
  // Its gable looks at +x: everything is turned.
  const site = new Site(new Piece(0.0085), at(0, 0, 0, 90))
  const [half, eave, ridge, x] = [0.41, 0.78, 1.34, 0.6]
  const rows: Rows = { wide: 0.142, tall: Math.hypot(x, ridge - eave) / 6, seed: 401 }
  site.put(box(0.47, 0.06, 0.47, 0.016).at(0, 0.05, 0), footing)
  // The room of the counter is cut out of the front.
  const room = box(0.31, 0.2, 0.2, 0.01).at(0, 0.51, half - 0.02)
  site.put(gable(half, half, 0.1, ridge - 0.02, (ridge - eave) / x).cut(room), plaster)
  site.put(box(0.3, 0.19, 0.008).at(0, 0.5, half - 0.212), boards(OAK, 0.06, 13))
  timbers(site, half, half, 0.11, eave - 0.01, true)
  beam(site, [0, 0.83, half], [0, 1.27, half], 0.06, 0.06, dark, 141)
  for (const side of [1, -1] as const) {
    const { frame } = slope(side, x, eave, ridge)
    const mine = { ...rows, seed: rows.seed + side }
    site.put(tiles(0.575, 6, mine, 0.028, 0.05), tiled(BLUE_TILE, mine), frame)
  }
  const top = (z: number) => ridge + 0.035 + 0.05 * (z / 0.575) ** 2
  for (let i = 0; i < 7; i++) {
    const [a, b] = [-0.585 + i * 0.167, -0.585 + (i + 1) * 0.167]
    const { frame, long } = between([0, top(a) + 0.008, a], [0, top(b), b + 0.012])
    site.put(cone(0, long, 0.066, 0.053), tiled(BLUE_TILE, { wide: 9, tall: 9, seed: 430 + i }), frame)
  }
  horns(site, x, eave, ridge, 0.58)

  // The counter, with what was made today.
  site.put(box(0.335, 0.105, 0.045, 0.01).at(0, 0.2, half + 0.012), boards(OAK, 0.055, 14))
  beam(site, [-0.37, 0.325, half + 0.012], [0.37, 0.33, half + 0.012], 0.12, 0.042, oak, 142, 0.01)
  for (const s of [1, -1]) beam(site, [s * 0.335, 0.31, half + 0.004], [s * 0.335, 0.72, half + 0.004], 0.06, 0.07, dark, 143 + s)
  beam(site, [-0.37, 0.725, half + 0.004], [0.37, 0.72, half + 0.004], 0.06, 0.075, dark, 146)
  const goods = site.from(at(0, 0.35, half + 0.016))
  goods.put(egg(0.05, 0.046, 0.045).at(-0.24, 0.03, 0).add(cone(0.06, 0.09, 0.02, 0.03).at(-0.24, 0, 0), 0.02), soft(SACK))
  goods.put(cone(0, 0.07, 0.028, 0.036), glossy(GLASS), at(-0.13, 0, 0.005)).put(cone(0.07, 0.1, 0.014, 0.014), glossy(GLASS), at(-0.13, 0, 0.005))
  goods.put(egg(0.05, 0.042, 0.045).between(0, 0.06, 0.006), black, at(0, 0, 0)).put(ring(0.049, 0.008), brass, at(0, 0.006, 0))
  goods.put(box(0.055, 0.03, 0.036, 0.008).at(0.13, 0.03, 0), soft(WINE)).put(box(0.012, 0.032, 0.038, 0.004).at(0.13, 0.03, 0), brass)
  goods.put(cone(0, 0.06, 0.032, 0.026), glossy([[0.4, 0.1, 0.05], [0.85, 0.35, 0.12], [1, 0.8, 0.4]]), at(0.25, 0, 0))
  // The awning: stripes, and scallops along its edge.
  const [aw, ah] = [0.4, 0.07]
  const awning = new Solid((a, y, c) => {
    const fold = 0.006 * Math.cos((a / 0.1) * Math.PI * 2)
    const t = c / 0.15
    const roof = Math.max(Math.abs(y + 0.1 * t + 0.03 * t * (1 - t) - fold) - 0.0125, Math.abs(a) - aw, -c, c - 0.15)
    const low = 0.1 + ah * (0.55 + 0.45 * Math.sqrt(Math.max(0, 1 - ((Math.abs((a / 0.1) % 1) - 0.5) * 2) ** 2)))
    const hem = Math.max(Math.abs(c - 0.15 - fold) - 0.0125, Math.abs(a) - aw, y + 0.095, -low - y)
    return Math.min(roof, hem) * 0.7
  }, 0.45, 0, -0.08, 0.12)
  site.put(awning, striped(BLUE_TILE, LINEN, (a) => a / 0.2 + 0.25), at(0, 0.89, half + 0.02))
  for (const s of [1, -1]) pole(site, [s * 0.385, 0.62, half + 0.03], [s * 0.385, 0.78, half + 0.15], 0.013, 0.013, dark)
  // Its sign: a chest with a ribbon.
  const plate = site.from(at(0, 1.16, 0.625))
  plate.put(cone(-0.022, 0.022, 0.12, 0.12), dark, at(0, 0, 0, 0, 90)).put(ring(0.117, 0.018), brass, at(0, 0, 0.014, 0, 90))
  plate.put(box(0.055, 0.04, 0.026, 0.01).at(0, -0.018, 0.022), soft(WINE)).put(box(0.0135, 0.042, 0.029, 0.005).at(0, -0.018, 0.022), brass)
  for (const s of [1, -1]) plate.put(ring(0.019, 0.0085).turn(90, 0, 0), brass, at(s * 0.022, 0.04, 0.03, 0, 0, s * 25))
  // Behind the corner: a barrel and a sack, on the side of +z.
  const yard = site.from(at(-half - 0.012, 0, -0.03, -90))
  window(yard.from(at(0, 0.46, 0)), 0.085, 0.1, glow, oak, boards([[0.2, 0.06, 0.1], [0.62, 0.2, 0.18], [0.98, 0.6, 0.4]], 0.03, 15))
  barrel(site.from(at(-0.43, 0, 0.33)), 0.066, 0.19, boards(OAK, 0.024, 16))
  site.put(egg(0.062, 0.075, 0.055).at(-0.44, 0.06, -0.33).add(egg(0.022, 0.03, 0.022).at(-0.44, 0.145, -0.33), 0.03), soft(SACK))
  site.put(ring(0.02, 0.008).at(-0.44, 0.128, -0.33), rope())
  return [site.piece]
}

/** A tall sheet that hangs from zero down, with a point at the bottom. */
function pennon(site: Site, half: number, long: number, wave: number): void {
  const hem = (x: number) => Math.abs(x) * 0.75
  const wide = (y: number) => half * (1 + 0.1 * Math.min(1, -y / long))
  const depth = (x: number, y: number) => {
    const t = -y / long
    return wave * t * Math.sin(x * 26 + t * 5) + 0.02 * Math.sin(t * 6)
  }
  const border: Drawing = (x, y) => Math.min(wide(y) - Math.abs(x), (y + long - hem(x)) * 0.8)
  const emblem: Drawing = (x, y) => MOUNTAIN(x / (half * 1.25), (y + long * 0.42) / (half * 1.25)) * half * 1.25
  site.put(sheet(-long, 0, 0.0075, depth, wide, hem, 0), lift2(cloth({ border, trim: half * 0.14, emblem: { drawing: emblem, wide: half * 0.085 } })))
}
/** Cloth as bright below as above. */
const lift2 = (material: ReturnType<typeof cloth>): ReturnType<typeof cloth> => ({
  relief: material.relief, paint: (place) => material.paint({ ...place, tall: 1 + place.tall * 0.2 }),
})

function tower(): Piece[] {
  const site = new Site(new Piece(0.0085))
  const wall = masonry({ colors: GREY, w: 0.105, h: 0.076, seed: 51, moss: 0.5, round: 0.19 })
  const wide = (y: number) => 0.186 - 0.035 * Math.min(1, y / 0.9)
  site.put(cone(0, 0.055, 0.264, 0.258).grow(-0.006).grow(0.006), masonry({ colors: DARK_STONE, w: 0.12, h: 0.06, seed: 53, moss: 0.5, round: 0.26 }))
  site.put(cone(0.05, 0.12, 0.228, 0.218), masonry({ colors: GREY, w: 0.12, h: 0.07, seed: 54, moss: 0.4, round: 0.22 }))
  site.put(cone(0.1, 1.08, wide(0.1), wide(1.1)).bend((x, y, z) => [x + 0.008 * Math.sin(y * 5), y, z], 0.95, 0.01), wall)
  site.put(ring(wide(0.62) + 0.004, 0.017).at(0, 0.62, 0), stone)
  // The crown is larger than the shaft, on corbels.
  for (let i = 0; i < 10; i++) {
    const turn = i * 36 + 9
    site.put(box(0.026, 0.055, 0.045, 0.01).cut(ball(0.05).at(0, -0.05, 0.05), 0.006), stone, at(0, 1.075, 0, turn).multiply(at(0, 0, 0.185)))
  }
  site.put(cone(1.12, 1.2, 0.238, 0.246), masonry({ colors: GREY, w: 0.12, h: 0.08, seed: 55, round: 0.24 }))
  site.put(cone(1.18, 1.215, 0.256, 0.256), darkStone)
  site.put(cone(1.2, 1.27, 0.24, 0.24).cut(cone(1.1, 1.4, 0.178, 0.178)), wall)
  for (let i = 0; i < 7; i++) {
    const turn = (i * 360) / 7 + 45
    site.put(box(0.064, 0.062, 0.036, 0.013), i % 3 ? stone : darkStone, at(0, 1.305 + 0.01 * noise(i, 0, 0, 5), 0, turn).multiply(at(0, 0, 0.21, 0, 0, 3 * noise(i, 1, 0, 5))))
  }
  site.put(cone(1.19, 1.235, 0.19, 0.19), boards(OAK, 0.05, 17))
  // The door, the slits and the light in them.
  const front = site.from(at(0, 0.1, 0, 0)).from(at(0, 0, 0.178))
  door(front, 0.068, 0.24, boards(OAK, 0.032, 18))
  archStones(front, 0.068, 0.24, 0.042, 0.03, darkStone, 160, 2, 5)
  for (const [turn, y] of [[90, 0.42], [90, 0.85], [0, 0.85], [180, 0.7], [270, 0.6]] as const) {
    const slit = site.from(at(0, y, 0, turn)).from(at(0, 0, wide(y) + 0.002))
    slit.put(box(0.034, 0.066, 0.014, 0.008), darkStone).put(box(0.0125, 0.046, 0.017, 0.004), glow)
  }
  // The pole with a point of gold.
  site.put(cone(1.2, 1.6, 0.016, 0.0125), dark).put(gem(0.026, 0.05, 0.026).at(0, 1.625, 0), brass).put(ring(0.018, 0.009).at(0, 1.585, 0), brass)
  for (let i = 0; i < 3; i++) site.put(rock(0.04, 0.03, 0.035, 170 + i, 12, 0.14), stone, at([-0.2, 0.2, 0.19][i]!, 0.06, [0.14, 0.12, -0.13][i]!))

  // The great cloth of the owner looks at who plays, and a smaller one flies on the top.
  const cloths = new Piece(0.0075)
  for (const turn of [45, 225]) {
    const side = new Site(cloths, at(0, 1.16, 0, turn)).from(at(0, 0, 0.272))
    pennon(side, 0.112, 0.66, 0.014)
    const arm = site.from(at(0, 1.16, 0, turn)).from(at(0, 0, 0.272))
    pole(arm, [-0.142, 0, 0], [0.142, 0, 0], 0.0135, 0.0135, brass)
    for (const x of [-0.15, 0.15]) arm.put(ball(0.0215).at(x, 0, 0), brass)
    for (const x of [-0.075, 0.075]) pole(arm, [x, 0.01, -0.06], [x, 0, 0.002], 0.012, 0.012, black)
  }
  flag(new Site(cloths, at(0, 1.47, 0, 45)), 0.225, 0.082)
  return [site.piece, cloths]
}

/** A flag with two tails that flies along +x from a pole. `tall` is half its height. */
function flag(site: Site, long: number, tall: number, sign = false): void {
  const half = (x: number) => tall * (1 - 0.18 * (x / long))
  const tails = (x: number, y: number) => (long - x - Math.max(0, 0.28 * long * (1 - Math.abs(y) / half(x)))) * 0.75
  const droop = (x: number) => 0.09 * x * (x / long)
  const inside = (x: number, y: number) => Math.min(half(x) - Math.abs(y + droop(x)), tails(x, y + droop(x)), x)
  const solid = new Solid((x, y, z) => {
    const t = x / long
    const wave = tall * 0.34 * t * Math.sin(t * 7.5 + y * 2) + tall * 0.12 * Math.sin(t * 14 + 1) * t
    return Math.hypot((z - wave) * 0.66, Math.max(0, -inside(x, y) * 0.85 + 0.0075)) - 0.0075
  }, Math.hypot(long / 2, tall * 1.5), long / 2, 0, 0)
  const border: Drawing = (x, y) => (x < tall * 0.1 ? 1 : inside(x, y))
  const drawing: Drawing = (x, y) => MOUNTAIN((x - long * 0.36) / (tall * 1.15), (y + droop(x)) / (tall * 1.15)) * tall * 1.15
  site.put(solid, lift2(cloth({ border, trim: tall * 0.13, ...(sign && { emblem: { drawing, wide: tall * 0.075 } }) })))
}

/** The flag of a base: 3.5 m, here at half its size. */
function banner(): Piece[] {
  const site = new Site(new Piece(0.0075))
  site.put(cone(0, 0.05, 0.19, 0.175), masonry({ colors: DARK_STONE, w: 0.12, h: 0.06, seed: 61, moss: 0.4, round: 0.18 }))
  for (let i = 0; i < 6; i++) site.put(rock(0.075, 0.075, 0.07, 180 + i, 13, 0.14), i % 2 ? stone : darkStone, at(Math.sin(i * 1.05) * 0.1, 0.08, Math.cos(i * 1.05) * 0.1, i * 50))
  site.put(rock(0.085, 0.09, 0.085, 190, 14, 0.12).at(0, 0.13, 0), stone)
  site.put(cone(0.1, 1.64, 0.031, 0.0235).bend((x, y, z) => [x + 0.008 * Math.sin(y * 4), y, z], 0.95, 0.01), oak)
  for (const y of [0.24, 0.62, 0.86, 1.6]) site.put(cone(y - 0.018, y + 0.018, 0.0365 - y * 0.004, 0.0365 - y * 0.004), brass)
  site.put(gem(0.05, 0.085, 0.03).at(0, 1.695, 0), brass).put(ball(0.03).at(0, 1.635, 0), brass)
  for (const s of [1, -1]) site.put(trail([[0, 1.635, 0, 0.016], [s * 0.05, 1.63, 0, 0.014], [s * 0.075, 1.665, 0, 0.005]], 0.01), brass, at(0, 0, 0, 45))
  const sail = new Piece(0.0075)
  flag(new Site(sail, at(0.012, 1.36, -0.012, 45)), 0.62, 0.2, true)
  for (const y of [1.2, 1.36, 1.52]) site.put(ring(0.034, 0.0095).at(0, y, 0), rope())
  return [site.piece, sail]
}

/** The heart of a territory: a crystal held by claws of stone and gold. Here at half its size. */
function core(): Piece[] {
  const site = new Site(new Piece(0.0075))
  const rune: Drawing = (x, y, z) => (z > 0 ? MOUNTAIN(x / 0.1, (y - 0.125) / 0.1) * 0.1 : 1)
  const carved = rocky(GREY, { drawing: rune, wide: 0.0085, light: BLUE })
  const eight = (r: number, low: number, high: number) => box(r, (high - low) / 2, r, 0.012).keep(box(r, 1, r).turn(0, 45, 0), 0.01).at(0, (low + high) / 2, 0)
  site.put(eight(0.246, 0, 0.055), masonry({ colors: DARK_STONE, w: 0.16, h: 0.08, seed: 71, moss: 0.45 }))
  for (let i = 0; i < 4; i++) site.put(box(0.112, 0.085, 0.05, 0.016).at(0, 0.125, 0), carved, at(0, 0, 0, i * 90).multiply(at(0, 0, 0.155, 0, -7)))
  site.put(eight(0.18, 0.04, 0.2), darkStone)
  for (let i = 0; i < 4; i++) {
    const claw = site.from(at(0, 0, 0, 45 + i * 90))
    claw.put(rock(0.062, 0.12, 0.055, 200 + i, 14, 0.12), darkStone, at(0, 0.13, 0.19, 0, -10))
    claw.put(trail([[0, 0.17, 0.2, 0.034], [0, 0.29, 0.215, 0.03], [0, 0.4, 0.185, 0.022], [0, 0.47, 0.13, 0.006]], 0.02), brass)
  }
  const light = crystal(BLUE)
  const shard = (x: number, y: number, z: number, wide: number, tall: number, turn: number, lean: number, seed: number) => {
    // Six sides and a point, never the same.
    const solid = new Solid((a, b, c) => {
      let side = -9
      for (let i = 0; i < 6; i++) {
        const angle = (i / 6) * Math.PI * 2 + 0.25 * noise(i, 0, 0, seed)
        const out = wide * (1 + 0.16 * noise(i, 1, 0, seed))
        const flat = a * Math.sin(angle) + c * Math.cos(angle)
        const point = tall * (0.9 + 0.035 * noise(i, 2, 0, seed))
        side = Math.max(side, flat - out * (0.72 + 0.28 * Math.min(1, b / (tall * 0.45) + 0.2)), (flat * 1.9 + b - point) * 0.466)
      }
      return Math.max(side, -b) - 0.004
    }, tall * 0.62, 0, tall / 2, 0)
    site.put(solid, light, at(x, y, z, turn, lean))
  }
  shard(0, 0.17, 0, 0.122, 1.55, 20, 0, 1)
  shard(0.075, 0.17, 0.06, 0.064, 0.74, 50, 15, 2)
  shard(-0.09, 0.17, 0.045, 0.058, 0.62, -60, 17, 3)
  shard(0.045, 0.17, -0.09, 0.06, 0.84, 155, 12, 4)
  shard(0.095, 0.17, -0.03, 0.044, 0.42, 100, 15, 5)
  shard(-0.03, 0.17, 0.105, 0.042, 0.38, -10, 15, 6)
  for (let i = 0; i < 9; i++) site.put(rock(0.045, 0.04, 0.045, 220 + i, 11, 0.14), darkStone, at(Math.sin(i * 0.7) * 0.13, 0.2, Math.cos(i * 0.7) * 0.13, i * 40))
  return [site.piece]
}

const building = (sculpt: () => Piece[], more: Partial<Model> = {}): Model => ({ sculpt, triangles: 9_000, size: 1024, teams: 1, scale: 3, ...more })

export const BUILDINGS: Record<string, Model> = {
  house: building(house),
  shop: building(shop),
  'free-shop': building(freeShop),
  tower: building(tower, { teams: 2 }),
  banner: building(banner, { teams: 2, triangles: 3_000, scale: 2 }),
  core: building(core, { triangles: 4_000, scale: 2 }),
}
