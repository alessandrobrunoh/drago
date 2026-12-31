/** The twenty pictures of the ground and of its sides, in the order Bevy reads them. */
import {
  SIZE,
  Ground,
  around,
  blend,
  blur,
  carve,
  clamp,
  cloud,
  courses,
  cracks,
  dice,
  field,
  halves,
  hash,
  lay,
  leaf,
  light,
  mix,
  pack,
  rgb,
  rock,
  scatter,
  shade,
  shards,
  smooth,
  strokes,
  tuft,
  type Dice,
  type Field,
  type Light,
  type Pack,
  type Rgb,
} from './ground-brushes.ts'

export interface GroundLayer extends Partial<Pack> {
  name: string
  model: (ground: Ground) => void
  light?: Partial<Light>
  /** How much a stroke strays from the colour it goes over, and where all of them go. */
  stray?: number
  along?: number
}

const tones = (...list: number[]): Rgb[] => list.map(rgb)

// From the darkest to the lightest. The shadows of everything lean to violet.
const SAND = tones(0x7a5a4c, 0x987054, 0xb1875d, 0xc9a070)
const EARTH = tones(0x4d3636, 0x66473c, 0x7d5a45, 0x946d50)
const GRAVEL = tones(0x5e4b49, 0x79614f, 0x91765c, 0xa88a69)
const DUST = tones(0x54434c, 0x6d5759, 0x846b66, 0x9a8074)
const STONE = tones(0x5a4b54, 0x786660, 0x94806f, 0xb09a80)
const STONE_COLD = tones(0x4f4656, 0x6b5f68, 0x867779, 0xa3938a)
const INK = rgb(0x33232f)

const OLIVE = tones(0x4f4935, 0x675f3a, 0x7e7241, 0x97874e)
const OLIVE_TUFT = tones(0x4d4d33, 0x6a693b, 0x868043, 0xa49653)
const STRAW = tones(0x6b5636, 0x8f7440, 0xb0914c, 0xccab60)
const MOSS = tones(0x34382c, 0x4c4f31, 0x666638, 0x827c43)
const MOSS_TUFT = tones(0x3b412c, 0x5a5e35, 0x787740, 0x968c4c)
const DRY = tones(0x62523a, 0x7c6a45, 0x958152, 0xac9660)
const DRY_TUFT = tones(0x65583b, 0x807047, 0x9a8757, 0xb19d69)
const SKY = tones(0x5f6446, 0x7a7f4e, 0x959658, 0xafab69)
const SKY_TUFT = tones(0x656b45, 0x838950, 0xa2a25e, 0xbdb774)
const RUSSET = tones(0x5e2a26, 0x87392b, 0xa94d31, 0xc4683c)
const OCHRE = tones(0x7a4c28, 0x9d6a30, 0xbd873c, 0xd5a450)

const ASH = tones(0x34303f, 0x46404f, 0x59515e, 0x726770)
const ASH_WARM = tones(0x3b3240, 0x4e424c, 0x655558, 0x7d6a66)
const EMBER = tones(0x9a2f1c, 0xd1501f, 0xf08630, 0xffc45c)

const SLAB = tones(0x605158, 0x7b6a68, 0x948278, 0xab9786)
const SLAB_WARM = tones(0x67544f, 0x846d5f, 0x9e856f, 0xb79c80)
const SLAB_COLD = tones(0x574c5a, 0x70636c, 0x897a7b, 0xa08f89)
const JOINT = rgb(0x4a3a48)
const COBBLE = tones(0x6c5a5b, 0x89746c, 0xa48d7c, 0xbda48b)
const COBBLE_WARM = tones(0x735c52, 0x937761, 0xb09172, 0xc7a884)

const FLESH = tones(0x371d2c, 0x4f2d38, 0x674044, 0x845a53)
const SINEW = rgb(0x96695f)
const BONE = tones(0x6b5351, 0x8c7265, 0xaa907a, 0xc3aa8d)

const PLANK = tones(0x40404c, 0x575660, 0x6f6c70, 0x8a837f)
const PLANK_WARM = tones(0x4a4249, 0x635857, 0x7b6e67, 0x958575)
const WET = tones(0x363d50, 0x4a5265, 0x606879, 0x7b818b)
const WET_WARM = tones(0x403f4e, 0x56555f, 0x6d6a6f, 0x878180)
const SALT = rgb(0xb9b5ac)

const MARBLE_DARK = tones(0x27212d, 0x352d39, 0x453b46, 0x5b4e55)
const MARBLE_PALE = tones(0x443944, 0x574a50, 0x6a5b5b, 0x806f69)
const BRONZE = tones(0x4e382c, 0x6f5035, 0x957046, 0xb98f5a)
const VELVET = tones(0x3d1a26, 0x54242d, 0x693035, 0x81453f)

const CLIFF = tones(0x51454f, 0x6f5f61, 0x8d7a70, 0xaa9580)
const CLIFF_WARM = tones(0x574545, 0x785f53, 0x977b64, 0xb39576)
const BURNT = tones(0x3b3042, 0x524250, 0x69565e, 0x836d6d)
const BURNT_WARM = tones(0x44323f, 0x5d484d, 0x765b57, 0x907164)
const BLOCK = tones(0x584a55, 0x736266, 0x8d7a75, 0xa69183)
const BLOCK_WARM = tones(0x5f4d4c, 0x7e685d, 0x99806c, 0xb1977c)

const anywhere = (random: Dice, count: number, where?: (i: number) => number) => scatter(count, SIZE / Math.sqrt(count) / 1.7, random, where)

/** Trodden earth: wide patches, soft waves that the feet have left, and dry crust. */
function trodden(ground: Ground, seed: number, colors: readonly Rgb[], { waves = 1, dry = 0.5, deep = 2.6 } = {}): void {
  const [wide, small, bump, lump] = [cloud(seed, 3, 3, 4), cloud(seed + 1, 9, 9, 3), cloud(seed + 2, 5, 5, 2), cloud(seed + 3, 16, 16, 2)]
  ground.fill((i) => shade(colors, 0.56 + wide[i]! * 0.42 + small[i]! * 0.2))
  // Short ridges of dust, one after the other, that die away.
  const [sway, some] = [cloud(seed + 4, 3, 3, 2), cloud(seed + 5, 5, 5, 2)]
  ground.raise((i, x, y) => {
    const phase = ((x * 3 + y * 8) / SIZE) * Math.PI * 2 + sway[i]! * 7
    const ridge = (1 - Math.abs(Math.sin(phase / 2))) ** 2
    return bump[i]! * 9 + lump[i]! * 2 + ridge * smooth(0, 0.5, some[i]!) * 5 * waves
  })
  const random = dice(seed + 6)
  const crust = cloud(seed + 7, 3, 3, 2)
  const cut = cracks(random, scatter(Math.round(9 * dry), 50, random, (i) => smooth(0, 0.3, crust[i]!)), 75, 2.6)
  carve(ground, cut, deep, blend(colors[0]!, INK, 0.35), 0.6)
}

/** Stones of three sizes, the small ones around the large ones. */
function pebbles(ground: Ground, seed: number, colors: readonly (readonly Rgb[])[], [large, middle, small]: readonly [number, number, number], buried = 0.5): void {
  const random = dice(seed)
  const pick = (): readonly Rgb[] => colors[Math.floor(random(0, colors.length))]!
  const main = anywhere(random, large)
  for (const [x, y] of main) rock(ground, x, y, random(13, 21), pick(), random, buried)
  const beside = (from: readonly [number, number][], near: number, far: number): [number, number] => {
    const [x, y] = from[Math.floor(random(0, from.length))] ?? [random(0, SIZE), random(0, SIZE)]
    const [way, away] = [random(0, Math.PI * 2), random(near, far)]
    return [(x + Math.cos(way) * away + SIZE) % SIZE, (y + Math.sin(way) * away + SIZE) % SIZE]
  }
  for (let k = 0; k < middle; k++) rock(ground, ...(k % 3 ? beside(main, 20, 60) : ([random(0, SIZE), random(0, SIZE)] as [number, number])), random(6, 10), pick(), random, buried)
  for (let k = 0; k < small; k++) rock(ground, ...(k % 2 ? beside(main, 16, 75) : ([random(0, SIZE), random(0, SIZE)] as [number, number])), random(3, 5), pick(), random, buried * 0.6)
}

/** Grass seen from above: soft heaps, tufts of wide blades on some of them, and the earth between them. */
function turf(ground: Ground, seed: number, base: readonly Rgb[], tuftTones: readonly (readonly Rgb[])[], { count = 120, long = 36, wide = 7, bare = OLIVE, open = 0, where = () => 1 }: { count?: number; long?: number; wide?: number; bare?: readonly Rgb[]; open?: number; where?: (i: number) => number } = {}): void {
  const [patch, small, lump] = [cloud(seed, 3, 3, 3), cloud(seed + 1, 8, 8, 3), cloud(seed + 2, 7, 7, 2)]
  // Tufts stand together, with quiet grass between their groups.
  const clump = cloud(seed + 9, 7, 7, 2)
  const thick = field((_x, _y, i) => patch[i]! + small[i]! * 0.4)
  const cover = field((_x, _y, i) => smooth(open - 0.65, open - 0.2, thick[i]!) * where(i))
  ground.fill((i) => blend(shade(bare, 0.42 + small[i]! * 0.4), shade(base, 0.42 + small[i]! * 0.35 + lump[i]! * 0.25), cover[i]!))
  ground.raise((i) => lump[i]! * 12 + cover[i]! * 3)
  const random = dice(seed + 3)
  // From the farthest to the nearest, so each one covers the roots behind it.
  const inOrder = (dots: [number, number][]) => dots.sort((a, b) => a[0] + a[1] - b[0] - b[1])
  const place = (x: number, y: number) => Math.floor(y) * SIZE + Math.floor(x)
  // Short strokes everywhere, that hardly come out, then the tufts where the grass is thick.
  for (const [x, y] of inOrder(anywhere(random, count * 6, (i) => cover[i]!))) tuft(ground, x, y, long * 0.6, wide * 0.8, base, 0.47 + small[place(x, y)]! * 0.35 + lump[place(x, y)]! * 0.25, random, 3, 0.6)
  for (const [x, y] of inOrder(anywhere(random, count, (i) => cover[i]! * smooth(-0.2, 0.2, clump[i]!)))) tuft(ground, x, y, long * 0.55, wide * 0.75, base, 0.48 + small[place(x, y)]! * 0.3, random, 3, 2)
  for (const [x, y] of inOrder(anywhere(random, count, (i) => cover[i]! * smooth(-0.05, 0.3, clump[i]!)))) {
    const own = tuftTones[Math.floor(random(0, 0.999) ** 1.7 * tuftTones.length)]!
    tuft(ground, x, y, long * random(0.75, 1.2), wide * random(0.85, 1.15), own, 0.48 + small[place(x, y)]! * 0.25, random, Math.floor(random(5, 8)))
  }
}

function leaves(ground: Ground, seed: number, count: number, size: number, colors: readonly (readonly Rgb[])[] = [RUSSET, OCHRE]): void {
  const random = dice(seed)
  const heaps = cloud(seed + 1, 3, 3, 2)
  for (const [x, y] of scatter(count, size * 0.9, random, (i) => 0.12 + smooth(-0.1, 0.5, heaps[i]!))) leaf(ground, x, y, size * random(0.75, 1.25), colors[Math.floor(random(0, colors.length))]!, random)
}

/** Dirt that has gathered in the hollows and along the sides of the stones. */
function settle(ground: Ground, seed: number, color: Rgb, amount: number, height: number): void {
  const [some, wide] = [cloud(seed, 6, 6, 3), blur(ground.relief, 6)]
  for (let i = 0; i < SIZE * SIZE; i++) {
    const low = smooth(-1, 4, wide[i]! - ground.relief[i]!)
    const part = clamp(low * 0.8 + smooth(0.15, 0.55, some[i]!) * 0.75) * amount
    ground.set(i, color, part)
    ground.relief[i] = mix(ground.relief[i]!, Math.max(ground.relief[i]!, height), part * 0.7)
  }
}

function crackSome(ground: Ground, seed: number, count: number, long: number, wide: number, deep: number, color: Rgb = INK): Field {
  const random = dice(seed)
  const cut = cracks(random, scatter(count, 60, random), long, wide)
  carve(ground, cut, deep, color, 0.7)
  return cut
}

// ---------------------------------------------------------------- the land

function meadow(ground: Ground): void {
  turf(ground, 101, OLIVE, [OLIVE_TUFT, OLIVE_TUFT, STRAW])
  leaves(ground, 120, 10, 13)
}

function forest(ground: Ground): void {
  turf(ground, 201, MOSS, [MOSS_TUFT, MOSS_TUFT, OLIVE_TUFT], { bare: EARTH, open: 0.25, count: 120 })
  leaves(ground, 220, 80, 15)
}

/** Dry grass, with the bones of the mountain that come out of it. */
function rocks(ground: Ground): void {
  const [plates, some] = [shards(311, 5, 5, { bend: 14, jitter: 0.95 }), cloud(312, 3, 3, 2)]
  const stone = (i: number, name: number) => smooth(0.05, 0.3, some[i]! + (hash(name, 1, 314) - 0.5) * 0.5)
  turf(ground, 301, DRY, [DRY_TUFT, DRY_TUFT, STRAW], { count: 120, long: 30, wide: 6, bare: GRAVEL, open: 0.2, where: (i) => 1 - stone(i, plates.name[i]!) })
  lay(ground, plates, 313, { tones: [STONE, STONE_COLD], gap: 3, bevel: 13, tall: 14, lean: 2.4, cut: 17, chips: 6, where: stone })
  crackSome(ground, 320, 5, 60, 2.6, 4)
  pebbles(ground, 330, [STONE, STONE_COLD], [5, 16, 26])
}

/** Burnt crust, with what still glows under it in a few places. */
function ash(ground: Ground): void {
  const [plates, warm, soot, bed] = [shards(401, 4, 4, { bend: 20, jitter: 0.95, round: 4 }), cloud(402, 2, 2, 2), cloud(403, 6, 6, 3), cloud(404, 9, 9, 2)]
  ground.fill((i) => shade(ASH, 0.12 + bed[i]! * 0.1))
  lay(ground, plates, 405, { tones: [ASH, ASH_WARM], gap: 2.6, bevel: 10, tall: 10, lean: 1.6, cut: 9, chips: 6, differ: 0.2 })
  const cut = crackSome(ground, 410, 7, 95, 4.2, 5, rgb(0x241a26))
  ground.raise((i) => soot[i]! * 3)
  pebbles(ground, 420, [ASH, ASH_WARM], [3, 12, 24])
  const deep = blur(ground.relief, 5)
  for (let i = 0; i < SIZE * SIZE; i++) {
    const place = smooth(0.12, 0.5, warm[i]!)
    const gap = Math.max(smooth(4.5, 1.5, plates.edge[i]!), smooth(0.35, 0.85, cut[i]!)) * smooth(-0.5, 2, deep[i]! - ground.relief[i]!)
    const heat = gap * place
    if (heat <= 0.02) continue
    ground.set(i, shade(EMBER, heat * 0.75 + bed[i]! * 0.25), heat)
    ground.glow[i] = heat
  }
  // The stones around take some of the light.
  const spread = blur(ground.glow, 5)
  for (let i = 0; i < SIZE * SIZE; i++) ground.set(i, rgb(0xc4562c), Math.min(0.35, spread[i]! * 1.1) * (1 - ground.glow[i]!))
}

function meadowPath(ground: Ground): void {
  const [old, some] = [shards(511, 7, 7, { bend: 5 }), cloud(512, 3, 3, 2)]
  trodden(ground, 501, SAND)
  // Old paving that shows where the earth is thin.
  lay(ground, old, 513, { tones: [DUST, GRAVEL], gap: 1.6, bevel: 5, tall: 3.4, cut: 2, chips: 6, differ: 0.2, where: (i, name) => 0.62 * smooth(0.2, 0.5, some[i]! + (hash(name, 1, 514) - 0.5) * 0.4) })
  pebbles(ground, 520, [STONE, GRAVEL], [5, 16, 34], 0.7)
}

function forestPath(ground: Ground): void {
  trodden(ground, 601, EARTH, { waves: 1.1, dry: 0.3 })
  // Roots that cross under the feet.
  const random = dice(605)
  const roots = blur(cracks(random, scatter(4, 130, random), 210, 6.5, 2), 1, 1)
  for (let i = 0; i < SIZE * SIZE; i++) {
    const up = roots[i]!
    if (up <= 0.02) continue
    ground.relief[i]! += Math.sqrt(up) * 6
    ground.set(i, shade(EARTH, 0.25 + up * 0.5), smooth(0.05, 0.4, up) * 0.8)
  }
  pebbles(ground, 610, [STONE_COLD, GRAVEL], [4, 14, 22], 0.6)
  leaves(ground, 620, 38, 14)
}

function rocksPath(ground: Ground): void {
  trodden(ground, 701, GRAVEL, { dry: 0.3 })
  const stones = shards(711, 6, 6, { bend: 7, jitter: 0.85, round: 4 })
  lay(ground, stones, 712, { tones: [STONE, STONE_COLD, GRAVEL], gap: 5, bevel: 9, tall: 8, lean: 1.4, cut: 6, chips: 6, where: (_i, name) => (hash(name, 1, 713) > 0.4 ? 1 : 0) })
  crackSome(ground, 720, 6, 50, 2.4, 3)
  settle(ground, 730, shade(GRAVEL, 0.5), 0.55, 2)
  pebbles(ground, 740, [STONE, STONE_COLD], [5, 34, 60], 0.45)
}

function ashPath(ground: Ground): void {
  trodden(ground, 801, DUST, { dry: 1, waves: 0.8 })
  const [crust, some] = [shards(811, 5, 5, { bend: 16 }), cloud(812, 4, 4, 2)]
  lay(ground, crust, 813, { tones: [ASH_WARM, DUST], gap: 2, bevel: 8, tall: 4, cut: 4, chips: 7, differ: 0.2, where: (i, name) => 0.55 * smooth(0.1, 0.45, some[i]! + (hash(name, 1, 814) - 0.5) * 0.4) })
  pebbles(ground, 820, [ASH, ASH_WARM], [4, 14, 34], 0.6)
}

function sky(ground: Ground): void {
  turf(ground, 1001, SKY, [SKY_TUFT, SKY_TUFT, STRAW], { bare: DRY, open: 0.05 })
}

// ---------------------------------------------------------------- what somebody has laid

/** Heavy slabs that whole teams have worn. */
function arena(ground: Ground): void {
  ground.fill(() => JOINT)
  lay(ground, courses(901, 3, 3, { uneven: 0.75, bend: 4, round: 8 }), 902, { tones: [SLAB, SLAB_WARM, SLAB_COLD], gap: 2.4, bevel: 7, tall: 9, lean: 0.7, cut: 4, chips: 7, differ: 0.18 })
  crackSome(ground, 910, 6, 130, 4.4, 5, JOINT)
  settle(ground, 920, shade(EARTH, 0.7), 0.4, 3)
  pebbles(ground, 930, [SLAB, SLAB_WARM], [0, 7, 22], 0.3)
}

function city(ground: Ground): void {
  ground.fill(() => blend(JOINT, shade(EARTH, 0.6), 0.5))
  const stones = courses(1101, 5, 7, { uneven: 0.6, bend: 6, round: 14 })
  lay(ground, stones, 1102, { tones: [COBBLE, COBBLE_WARM, SLAB_COLD], gap: 2.3, bevel: 12, tall: 8, lean: 1.1, cut: 3, chips: 4, differ: 0.26 })
  crackSome(ground, 1110, 5, 45, 2.2, 3, JOINT)
  settle(ground, 1120, shade(SAND, 0.4), 0.42, 3.5)
  const random = dice(1130)
  for (const [x, y] of scatter(7, 70, random, (i) => (stones.edge[i]! < 2 ? 1 : 0))) tuft(ground, x, y, 17, 5, OLIVE_TUFT, 0.45, random, 6, 3)
}

/** Long bundles of muscle that lie one beside the other, under a wet skin. */
function deadDragon(ground: Ground): void {
  const [bend, wander, stain, pinch] = [cloud(1201, 2, 3, 2), cloud(1202, 5, 7, 2), cloud(1203, 5, 5, 3), cloud(1204, 6, 9, 2)]
  // Which bundle, and how far from its border, from 0 to 1 in the middle.
  const line = field((x, y, i) => (y * 8 + x * 2) / SIZE + bend[i]! * 1.9 + wander[i]! * 0.7)
  const round = field((_x, _y, i) => Math.sqrt(Math.sin((line[i]! - Math.floor(line[i]!)) * Math.PI)) * smooth(-0.75, -0.2, pinch[i]!))
  const fibres = field((_x, _y, i) => Math.sin((line[i]! * 5 + stain[i]! * 0.4) * Math.PI * 2))
  ground.fill((i) => {
    const own = hash((((Math.floor(line[i]!) % 2) + 2) % 2) + 1, 3, 1205) - 0.5
    const color = shade(FLESH, 0.12 + round[i]! * 0.42 + stain[i]! * 0.24 + fibres[i]! * 0.05 * round[i]! + own * 0.1)
    // Pale skin holds them together here and there.
    return blend(color, SINEW, smooth(0.1, 0.5, stain[i]!) * smooth(0.75, 0.35, round[i]!) * 0.5)
  })
  ground.raise((i) => round[i]! * 17 + fibres[i]! * 1.1 * round[i]! + stain[i]! * 5)
  const random = dice(1210)
  const veins = blur(cracks(random, scatter(5, 120, random), 170, 6.5, 2), 1, 1)
  for (let i = 0; i < SIZE * SIZE; i++) {
    ground.relief[i]! += Math.sqrt(veins[i]!) * 3.4
    ground.set(i, rgb(0x54263a), smooth(0.1, 0.6, veins[i]!) * 0.55)
  }
}

/** Plates of bone, worn by who has walked here. */
function deadDragonPath(ground: Ground): void {
  deadDragon(ground)
  for (let i = 0; i < SIZE * SIZE; i++) ground.relief[i]! *= 0.4
  lay(ground, shards(1301, 4, 7, { bend: 9, jitter: 0.6, round: 9 }), 1302, { tones: [BONE], gap: 4, bevel: 13, tall: 13, lean: 1.5, cut: 5, chips: 6, differ: 0.3 })
  crackSome(ground, 1310, 9, 65, 2.4, 4, rgb(0x5a3a3e))
  // Pores.
  const random = dice(1320)
  for (const [x, y] of scatter(70, 14, random)) {
    const size = random(1.8, 3.6)
    around(x, y, size, (i, dx, dy) => {
      const part = clamp(size - Math.hypot(dx, dy * 1.4))
      ground.relief[i]! -= part * 2
      ground.set(i, rgb(0x6b4a48), part * 0.6)
    })
  }
}

/** Wide planks that the sea has worn. */
function lighthouse(ground: Ground): void {
  ground.fill(() => rgb(0x241f2c))
  const planks = courses(1401, 2, 9, { uneven: 0.35, bend: 1.5, round: 3 })
  lay(ground, planks, 1402, { tones: [PLANK, PLANK_WARM], gap: 2, bevel: 5, tall: 9, lean: 1, cut: 1.5, chips: 4, differ: 0.32 })
  const ends = halves(planks)
  // The grain: long grooves that go around the knots.
  const [grain, wave, wet] = [cloud(1403, 3, 40, 2), cloud(1404, 4, 14, 2), cloud(1405, 3, 3, 3)]
  const random = dice(1406)
  const knots = scatter(9, 80, random).map(([x, y]) => [x, y, random(6, 10)] as const)
  const ring = new Float32Array(SIZE * SIZE)
  for (const [x, y, size] of knots) around(x, y, size * 3, (i, dx, dy) => {
    const far = Math.hypot(dx * 0.55, dy) / size
    if (far < 1.5) ring[i] = (Math.cos(far * 9) * 0.5 + 0.5) * smooth(1.5, 1, far)
  })
  for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) {
    const inside = smooth(4, 8, planks.edge[i]!)
    const line = Math.max(smooth(0.1, 0.55, grain[i]! + wave[i]! * 0.25), ring[i]!)
    ground.relief[i]! -= line * 3 * inside
    ground.set(i, PLANK[0]!, line * 0.4 * inside)
    ground.set(i, rgb(0x3d4356), smooth(0.05, 0.5, wet[i]!) * 0.4)
    // Two nails at each end.
    const half = ends[planks.name[i]!]!
    const far = Math.hypot(half[0] - Math.abs(planks.x[i]!) - 13, Math.abs(planks.y[i]!) - 13)
    if (far < 3.4) {
      ground.relief[i]! += (1 - far / 3.4) * 4
      ground.set(i, rgb(0x3a3038), clamp(3.6 - far))
    }
  }
  crackSome(ground, 1410, 5, 40, 2.4, 3)
}

/** Slabs that never dry, with the salt that the water leaves. */
function lighthousePath(ground: Ground): void {
  ground.fill(() => rgb(0x292b3c))
  lay(ground, courses(1501, 4, 5, { uneven: 0.5, bend: 3, round: 7 }), 1502, { tones: [WET, WET_WARM], gap: 2.6, bevel: 8, tall: 9, lean: 0.9, cut: 4, chips: 6, differ: 0.24 })
  crackSome(ground, 1510, 6, 60, 2.6, 4, rgb(0x292b3c))
  const [pool, grains] = [cloud(1520, 3, 3, 3), cloud(1521, 20, 20, 2)]
  for (let i = 0; i < SIZE * SIZE; i++) {
    const wet = smooth(0.22, 0.3, pool[i]!)
    const crust = smooth(0.08, 0.2, pool[i]!) * (1 - smooth(0.22, 0.27, pool[i]!)) * smooth(-0.25, 0.35, grains[i]!)
    ground.set(i, SALT, crust * 0.42)
    ground.set(i, rgb(0x3f4a63), wet * 0.6)
    ground.relief[i] = mix(ground.relief[i]!, 9.5, wet * 0.85)
    // The sky in the water.
    ground.set(i, rgb(0x8b8fa3), wet * smooth(0.34, 0.42, pool[i]!) * 0.35)
  }
}

/** Polished marble, dark and less dark, with bronze between the slabs. */
function masquerade(ground: Ground): void {
  const veil = cloud(1601, 5, 5, 4)
  const random = dice(1602)
  const veins = [0, 1].map(() => blur(cracks(random, scatter(9, 90, random), 150, 3.2, 2), 1, 1))
  const chips = cloud(1603, 24, 24, 2)
  const wide = SIZE / 4
  for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) {
    const [a, b] = [(x + y) / wide, (x - y + SIZE) / wide]
    const [column, row] = [Math.floor(a), Math.floor(b)]
    const isDark = (column + row) % 2 === 0
    const edge = (Math.min(a - column, 1 - a + column, b - row, 1 - b + row) * wide) / Math.SQRT2 - Math.max(0, chips[i]! - 0.35) * 6
    // Each slab was cut from another place of the block.
    const vein = veins[isDark ? 0 : 1]![(i + (column % 4) * 97 + (row % 4) * 61 * SIZE) % (SIZE * SIZE)]!
    const own = hash(column % 4, (row + 8) % 4, 1604) - 0.5
    let color = shade(isDark ? MARBLE_DARK : MARBLE_PALE, 0.48 + veil[i]! * 0.4 + own * 0.24)
    color = blend(color, isDark ? rgb(0x8b7468) : rgb(0x44363f), smooth(0.1, 0.8, vein) * 0.5)
    const inside = smooth(1.5, 2.6, edge)
    ground.set(i, blend(shade(BRONZE, 0.42 + chips[i]! * 0.3), color, inside))
    ground.relief[i] = mix(0.4, 3 * Math.min(1, edge / 7) + veil[i]! * 0.8, inside)
  }
}

/** Heavy velvet with golden thread, and the waves it has made in the years. */
function masqueradePath(ground: Ground): void {
  const [nap, folds, worn] = [cloud(1701, 7, 7, 3), cloud(1702, 3, 3, 2), cloud(1703, 8, 8, 3)]
  const wide = SIZE / 3
  for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) {
    const [u, v] = [Math.abs((((x + 0.5) / wide) % 1) - 0.5) * 2, Math.abs((((y + 0.5) / wide) % 1) - 0.5) * 2]
    const line = (far: number, thick: number) => 1 - smooth(thick * 0.6, thick, Math.abs(far))
    const rose = (a: number, b: number, size: number) => {
      const turn = Math.atan2(b, a)
      const far = Math.hypot(a, b)
      const petals = size * (0.72 + 0.28 * Math.cos(turn * 4))
      return Math.max(line(far - petals, 0.05), 1 - smooth(size * 0.24, size * 0.32, far))
    }
    // Two bands that cross, a flower inside, and another where they meet.
    const net = Math.max(line(u + v - 1, 0.055), line(u + v - 0.84, 0.028) * 0.8)
    const gold = Math.max(net * smooth(0.3, 0.36, Math.min(Math.hypot(1 - u, v), Math.hypot(u, 1 - v))), rose(u, v, 0.4), rose(1 - u, 1 - v, 0.4), rose(1 - u, v, 0.24), rose(u, 1 - v, 0.24))
    const thread = gold * (0.85 - smooth(0.05, 0.5, worn[i]!) * 0.6)
    ground.set(i, blend(shade(VELVET, 0.45 + nap[i]! * 0.35), shade(BRONZE, 0.42 + nap[i]! * 0.3), thread))
    ground.relief[i] = folds[i]! * 13 + nap[i]! * 1.2 + thread * 2.4
  }
}

// ---------------------------------------------------------------- the sides of the ground

/** Rock in large planes, one shelf over the other, with a few deep splits. */
function cliff(ground: Ground, seed: number, [cold, warm]: readonly [readonly Rgb[], readonly Rgb[]], dark: Rgb): void {
  const [shelves, faces] = [shards(seed, 3, 6, { bend: 22, jitter: 0.95, round: 2 }), shards(seed + 1, 6, 6, { bend: 10, jitter: 0.95, round: 2 })]
  const [stain, small, open] = [cloud(seed + 2, 3, 6, 3), cloud(seed + 3, 9, 9, 3), cloud(seed + 4, 5, 5, 2)]
  const own = (pieces: typeof faces, i: number, salt: number) => hash(pieces.name[i]!, salt, seed)
  ground.fill((i) => {
    const tone = 0.5 + (own(shelves, i, 1) - 0.5) * 0.2 + (own(faces, i, 2) - 0.5) * 0.22 + small[i]! * 0.16
    return blend(shade(cold, tone), shade(warm, tone), smooth(-0.25, 0.35, stain[i]!))
  })
  ground.raise((i) => {
    const plane = (pieces: typeof faces, salt: number, steep: number) => {
      const way = own(pieces, i, salt) * Math.PI * 2
      return (pieces.x[i]! * Math.cos(way) + pieces.y[i]! * Math.sin(way)) * steep * (0.4 + own(pieces, i, salt + 1))
    }
    // Each shelf hangs a little over the next one.
    const shelf = own(shelves, i, 3) * 13 - shelves.y[i]! * 0.14 + plane(shelves, 4, 0.16)
    const split = smooth(-0.1, 0.35, open[i]!) * (1 - smooth(1, 4.5, shelves.edge[i]!)) * 12
    return shelf + own(faces, i, 6) * 3 + plane(faces, 7, 0.3) + small[i]! * 1.5 - split
  })
  for (let i = 0; i < SIZE * SIZE; i++) ground.set(i, dark, smooth(0, 0.35, open[i]!) * (1 - smooth(1, 3.5, shelves.edge[i]!)) * 0.8)
  crackSome(ground, seed + 10, 3, 110, 4.6, 6, dark)
}

function masonry(ground: Ground): void {
  ground.fill(() => JOINT)
  lay(ground, courses(2001, 4, 7, { uneven: 0.5, bend: 2, round: 7 }), 2002, { tones: [BLOCK, BLOCK_WARM, SLAB_COLD], gap: 2.2, bevel: 9, tall: 12, lean: 1.2, cut: 7, chips: 7, differ: 0.26 })
  crackSome(ground, 2010, 6, 55, 2.6, 4, JOINT)
}

// ---------------------------------------------------------------- all of them

/** On the ground it comes from the left of the screen, that is also where the sun is; and it stays there when the game turns a picture by a quarter. */
const LEVEL = [-1, 0] as const
/** On something upright, from above. */
const UPRIGHT = [-0.6, -0.8] as const
const WALL = { from: UPRIGHT, planes: 0.8 }

export const GROUNDS: readonly GroundLayer[] = [
  { name: 'meadow', model: meadow, contrast: 0.62, heights: [0.28, 0.7] },
  { name: 'forest', model: forest, contrast: 0.66, heights: [0.26, 0.68] },
  { name: 'rocks', model: rocks, contrast: 0.72, heights: [0.26, 0.8] },
  { name: 'ash', model: ash, contrast: 0.75, heights: [0.1, 0.72] },
  { name: 'meadow-path', model: meadowPath, contrast: 1, heights: [0.38, 0.62] },
  { name: 'forest-path', model: forestPath, contrast: 0.9, heights: [0.36, 0.62] },
  { name: 'rocks-path', model: rocksPath, contrast: 0.75, heights: [0.32, 0.78] },
  { name: 'ash-path', model: ashPath, heights: [0.36, 0.64] },
  { name: 'arena', model: arena, contrast: 0.75, heights: [0.12, 0.8] },
  { name: 'sky', model: sky, contrast: 0.6, heights: [0.3, 0.7] },
  { name: 'city', model: city, contrast: 0.6, heights: [0.4, 0.74] },
  { name: 'dead-dragon', model: deadDragon, contrast: 0.65, heights: [0.22, 0.74] },
  { name: 'dead-dragon-path', model: deadDragonPath, contrast: 0.75, heights: [0.2, 0.78] },
  { name: 'lighthouse', model: lighthouse, along: 0, contrast: 0.8, heights: [0.08, 0.72] },
  { name: 'lighthouse-path', model: lighthousePath, contrast: 0.8, heights: [0.1, 0.78] },
  { name: 'masquerade', model: masquerade, contrast: 0.7, heights: [0.4, 0.5], stray: 0.02, light: { planes: 0.6, hollows: 0.3 } },
  { name: 'masquerade-path', model: masqueradePath, contrast: 0.75, heights: [0.5, 0.7], stray: 0.02 },
  { name: 'cliff', model: (ground) => cliff(ground, 1801, [CLIFF, CLIFF_WARM], rgb(0x3b2d3a)), contrast: 0.9, light: { ...WALL, edges: 0.4 } },
  { name: 'cliff-dark', model: (ground) => cliff(ground, 1901, [BURNT, BURNT_WARM], rgb(0x2a2030)), contrast: 0.85, light: { ...WALL, edges: 0.4 } },
  { name: 'masonry', model: masonry, contrast: 0.9, light: WALL },
]

export function paintLayer({ model, light: lit, stray, along, contrast = 0.8, even = 0.6, heights = [0.2, 0.8], name }: GroundLayer): Uint8Array {
  const ground = new Ground()
  model(ground)
  light(ground, { from: LEVEL, planes: 0.75, hollows: 0.7, edges: 0.9, shadows: 0.8, ...lit })
  strokes(ground, name.length * 31, { stray, along })
  return pack(ground, { contrast, even, heights })
}
