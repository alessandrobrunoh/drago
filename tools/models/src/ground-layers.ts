/** The twenty ground and wall layers of drago, in the exact order Bevy reads them. */
import {
  GroundCanvas,
  blend,
  clamp,
  dab,
  fallenLeaves,
  flowerClusters,
  grassField,
  mix,
  paintCoursedStones,
  paintUndercoat,
  paintVoronoiStones,
  ramp,
  rgb,
  rng,
  scatteredPebbles,
  step,
  strawWisps,
  tileFbm,
  tileNoise,
  tileVoronoi,
  tones,
  type Tones,
} from './ground-brushes.ts'

export interface GroundLayer {
  name: string
  /** Physical relief amplitude in metres across the 4 m tile, for normal map strength. */
  relief?: number
  paint: (canvas: GroundCanvas) => void
}

const TAU = Math.PI * 2
const LIGHT_X = -0.7071
const LIGHT_Y = -0.7071

// Calm, hand-painted palettes derived from the legacy zones, tuned to ~0.30-0.45 sRGB.
const MEADOW_GRASS = tones(0x28493b, 0x4b7447, 0x82a656)
const MEADOW_ALT = tones(0x2c4e43, 0x547d50, 0x8eb05e)
const MEADOW_SOIL = tones(0x263e34, 0x416342, 0x62824b)

const FOREST_GRASS = tones(0x1b3430, 0x31533f, 0x587a4a)
const FOREST_MOSS = tones(0x223b32, 0x3d5d3f, 0x69844c)
const LEAF_RUSSET = tones(0x4a2224, 0x854634, 0xb56d45)
const LEAF_OCHRE = tones(0x523420, 0x926836, 0xc2934e)
const LEAF_OLIVE = tones(0x303624, 0x585c38, 0x82824e)

const HIGHLAND_ROCK = tones(0x3a364a, 0x625c6c, 0x8f8792)
const HIGHLAND_ALT = tones(0x423b4a, 0x6e646c, 0x998e90)
const DRY_GRASS = tones(0x3f4230, 0x686a48, 0x928f5e)

const ASH_GROUND = tones(0x211b28, 0x3e3242, 0x604f5c)
const ASH_ALT = tones(0x281f2c, 0x483846, 0x6b5660)
const ASH_CRACK = tones(0x140e1a, 0x261c28, 0x3c2c38)
const ASH_EMBER = rgb(0xb84626)

const MEADOW_DIRT = tones(0x523a2f, 0x856448, 0xab8963)
const PEBBLE_WARM = tones(0x484044, 0x776e6a, 0xa2988e)
const FOREST_DIRT = tones(0x2b1e22, 0x4f362e, 0x735240)
const ROCKS_GRAVEL = tones(0x463b40, 0x6f605c, 0x96857b)
const ROCKS_SLAB = tones(0x4c4450, 0x786e72, 0xa19694)
const ASH_PATH = tones(0x382a38, 0x604b54, 0x886b6e)

const ARENA_SLAB = tones(0x474556, 0x73717f, 0xa19fa4)
const ARENA_WARM = tones(0x524d52, 0x817a7a, 0xafa69c)
const ARENA_MOSS = tones(0x243e33, 0x436640, 0x6c8d4f)
const DARK_MORTAR = tones(0x1e1824, 0x332a36, 0x4c404b)

const SKY_GRASS = tones(0x3e6a5e, 0x699a69, 0xa8c678)
const SKY_ALT = tones(0x487664, 0x78a66e, 0xb8d284)
const SKY_SOIL = tones(0x3a645a, 0x5c8964, 0x88b070)

const CITY_COBBLE = tones(0x6a6264, 0x958b84, 0xbdb2a2)
const CITY_WARM = tones(0x7a6859, 0xa8937c, 0xcdb99b)
const CITY_JOINT = tones(0x57493c, 0x74634e, 0x8f7d62)
const CITY_MOSS = tones(0x3f5234, 0x5d7541, 0x82994f)
const CITY_STRAW = tones(0x6b522c, 0xa88a48, 0xd4ba6e)

const FLESH = tones(0x280f20, 0x541e32, 0x843b4c)
const FLESH_VEIN = tones(0x1e0b1a, 0x3c1428, 0x642438)
const DRAGON_BONE = tones(0x443342, 0x7c676c, 0xb49f96)
const DRAGON_BONE_PALE = tones(0x4e3c4a, 0x8a7576, 0xc2aea2)

const PLANK_BLUE = tones(0x212838, 0x3f4c5e, 0x687788)
const PLANK_DRIFT = tones(0x282c38, 0x4a525e, 0x727b86)
const WET_SLAB = tones(0x20273b, 0x394560, 0x5c6d8a)
const WET_SLAB_ALT = tones(0x242c40, 0x414e68, 0x667894)
const SEA_SALT = tones(0x6a7686, 0x9aa4b0, 0xc4ccd4)

const MARBLE_DARK = tones(0x1f1d2a, 0x312e40, 0x4d495e)
const MARBLE_IVORY = tones(0x7c7584, 0xa79fa0, 0xc8c0b6)
const CARPET_RED = tones(0x3c1224, 0x691d36, 0x8d2d46)
const CARPET_GOLD = tones(0x6e4a20, 0xb28436, 0xdeb65c)

const CLIFF_ROCK = tones(0x2a273a, 0x575466, 0x8b8892)
const CLIFF_WARM = tones(0x332c3b, 0x645b64, 0x948b8c)
const CLIFF_DARK = tones(0x191224, 0x392a42, 0x665068)
const CLIFF_DARK_ALT = tones(0x221626, 0x463042, 0x735664)
const MASONRY_STONE = tones(0x302e40, 0x5c5966, 0x8f8a8e)
const MASONRY_WARM = tones(0x3a3442, 0x6b6368, 0x9b928e)

/** 0: Fresh green grass of a cold spring, small tufts, few tiny flowers. */
function paintMeadow(canvas: GroundCanvas): void {
  paintUndercoat(canvas, MEADOW_SOIL, 101, { baseH: 0.28, rough: 0.9, contrast: 0.14 })
  grassField(canvas, {
    palette: MEADOW_GRASS,
    altPalette: MEADOW_ALT,
    seed: 109,
    looseBlades: 4200,
    tufts: 240,
    bladesPerTuft: [7, 12],
    lengthMeters: [0.065, 0.135],
    widthMeters: [0.015, 0.026],
    hLow: 0.32,
    hHigh: 0.88,
  })
  flowerClusters(
    canvas,
    [rgb(0xd8c96c), rgb(0xdad8c8), rgb(0x94abd0)],
    rgb(0xc89a38),
    15,
    131,
    0.022,
  )
}

/** 1: Darker mossy grass, fallen leaves, roots. */
function paintForest(canvas: GroundCanvas): void {
  paintUndercoat(canvas, FOREST_MOSS, 201, {
    baseH: 0.26,
    rough: 0.9,
    contrast: 0.16,
    warmTint: rgb(0x3a2b28),
  })
  // Velvety dark moss dabs before grass tufts.
  const rand = rng(211)
  for (let i = 0; i < 180; i++) {
    dab(canvas, rand(), rand(), 0.014 + rand() * 0.022, 0.012 + rand() * 0.018, rand() * TAU, ramp(FOREST_MOSS, 0.28 + rand() * 0.45), 0.26, {
      h: 0.38 + rand() * 0.12,
      rough: 0.92,
      ao: 0.72,
      softness: 0.65,
    })
  }
  grassField(canvas, {
    palette: FOREST_GRASS,
    altPalette: FOREST_MOSS,
    seed: 223,
    looseBlades: 3200,
    tufts: 190,
    bladesPerTuft: [6, 10],
    lengthMeters: [0.055, 0.115],
    widthMeters: [0.016, 0.028],
    hLow: 0.3,
    hHigh: 0.8,
  })
  fallenLeaves(canvas, [LEAF_RUSSET, LEAF_OCHRE, LEAF_OLIVE], 130, 263, {
    sizeMeters: [0.065, 0.12],
    baseH: 0.68,
    rough: 0.76,
  })
}

/** 2: Dry grass and stone of the highlands. */
function paintRocks(canvas: GroundCanvas): void {
  paintUndercoat(canvas, DRY_GRASS, 301, { baseH: 0.26, rough: 0.9, contrast: 0.15, warmTint: HIGHLAND_ROCK[1] })
  // Exposed angular highland bedrock plates poking through the turf.
  paintVoronoiStones(canvas, {
    cols: 6,
    rows: 6,
    seed: 313,
    stone: HIGHLAND_ROCK,
    altStone: HIGHLAND_ALT,
    mortar: tones(0x2c2b26, 0x484638, 0x66624a),
    warp: 0.024,
    warpFreq: 5,
    gap: 0.045,
    bevel: 0.15,
    mortarH: 0.22,
    stoneH: 0.8,
    rough: 0.82,
    mask: (u, v, hit) => {
      const rockPatch = tileFbm(u, v, 3, 3, 3, 331) * 0.5 + 0.5
      const cellBias = hit.id * 0.32
      return step(0.44, 0.64, rockPatch + cellBias - 0.12) * step(0.03, 0.14, hit.edge)
    },
  })
  // Dry highland grass tufts growing around and between rock outcrops.
  grassField(canvas, {
    palette: DRY_GRASS,
    seed: 349,
    looseBlades: 2600,
    tufts: 170,
    bladesPerTuft: [5, 10],
    lengthMeters: [0.055, 0.115],
    widthMeters: [0.015, 0.026],
    hLow: 0.3,
    hHigh: 0.72,
    mask: (u, v) => {
      const rockPatch = tileFbm(u, v, 3, 3, 3, 331) * 0.5 + 0.5
      return 1 - step(0.54, 0.72, rockPatch)
    },
  })
  scatteredPebbles(canvas, HIGHLAND_ROCK, 65, 367, { sizeMeters: [0.035, 0.085], baseH: 0.66 })
}

/** 3: Burnt ground, dark grey-purple, cracks with a very faint ember colour. */
function paintAsh(canvas: GroundCanvas): void {
  paintVoronoiStones(canvas, {
    cols: 7,
    rows: 7,
    seed: 401,
    stone: ASH_GROUND,
    altStone: ASH_ALT,
    mortar: ASH_CRACK,
    warp: 0.028,
    warpFreq: 6,
    jitter: 0.86,
    gap: 0.042,
    bevel: 0.11,
    mortarH: 0.08,
    stoneH: 0.72,
    rough: 0.9,
    mortarRough: 0.96,
    ember: ASH_EMBER,
    emberStrength: 0.42,
  })
  // Soft ash drifts softening parts of the cracked crust.
  const rand = rng(421)
  for (let i = 0; i < 160; i++) {
    const u = rand()
    const v = rand()
    const tone = 0.38 + rand() * 0.42
    dab(canvas, u, v, 0.02 + rand() * 0.035, 0.012 + rand() * 0.02, rand() * TAU, ramp(ASH_GROUND, tone), 0.16, {
      h: 0.58,
      rough: 0.94,
      softness: 0.78,
    })
  }
  scatteredPebbles(canvas, ASH_ALT, 45, 439, { sizeMeters: [0.03, 0.07], baseH: 0.64, rough: 0.9 })
}

/** 4: Beaten earth, light brown, few pebbles, wheel marks not directional. */
function paintMeadowPath(canvas: GroundCanvas): void {
  paintUndercoat(canvas, MEADOW_DIRT, 501, { baseH: 0.48, rough: 0.86, contrast: 0.16, dabs: 520 })
  // Gentle winding non-directional wheel/cart depressions (swirling arcs across the torus).
  const s = canvas.size
  const inv = 1 / s
  for (let py = 0; py < s; py++) {
    const v = (py + 0.5) * inv
    for (let px = 0; px < s; px++) {
      const u = (px + 0.5) * inv
      const swirl = tileFbm(u, v, 2, 2, 3, 521)
      const rutWave = Math.sin((swirl * 3.4 + tileNoise(u, v, 3, 3, 533) * 0.7) * Math.PI)
      const rut = step(0.68, 0.96, Math.abs(rutWave))
      const shoulder = step(0.45, 0.72, Math.abs(rutWave)) * (1 - rut)
      // Fading in and out: closed rings would look like a map.
      const seen = step(0.42, 0.7, tileNoise(u, v, 5, 5, 541))
      if (rut > 0.01) {
        canvas.blendAt(px, py, MEADOW_DIRT[0], rut * seen * 0.13, 0.36, 0.82, 0.84)
      } else if (shoulder > 0.01) {
        canvas.blendAt(px, py, MEADOW_DIRT[2], shoulder * seen * 0.07, 0.54, 0.88, 0.96)
      }
    }
  }
  // Dusty compacted soil dabs and a few rounded pebbles.
  const rand = rng(547)
  for (let i = 0; i < 180; i++) {
    dab(canvas, rand(), rand(), 0.012 + rand() * 0.025, 0.008 + rand() * 0.016, rand() * TAU, ramp(MEADOW_DIRT, 0.28 + rand() * 0.5), 0.18, {
      softness: 0.68,
    })
  }
  scatteredPebbles(canvas, PEBBLE_WARM, 42, 563, { sizeMeters: [0.032, 0.075], baseH: 0.62, rough: 0.76 })
}

/** 5: Damp dark earth with leaves. */
function paintForestPath(canvas: GroundCanvas): void {
  paintUndercoat(canvas, FOREST_DIRT, 601, { baseH: 0.44, rough: 0.82, contrast: 0.18, dabs: 460 })
  // Damp muddy depressions with glossy wet sheen (lower roughness).
  const s = canvas.size
  const inv = 1 / s
  for (let py = 0; py < s; py++) {
    const v = (py + 0.5) * inv
    for (let px = 0; px < s; px++) {
      const u = (px + 0.5) * inv
      const damp = step(0.16, 0.55, tileFbm(u, v, 4, 4, 3, 619))
      if (damp > 0.01) {
        canvas.blendAt(px, py, FOREST_DIRT[0], damp * 0.34, 0.24, 0.36, 0.68)
      }
    }
  }
  scatteredPebbles(canvas, tones(0x30262a, 0x564848, 0x7a6c68), 38, 631, { sizeMeters: [0.03, 0.068], baseH: 0.56, rough: 0.65 })
  fallenLeaves(canvas, [LEAF_RUSSET, LEAF_OCHRE, LEAF_OLIVE], 185, 647, {
    sizeMeters: [0.06, 0.115],
    baseH: 0.62,
    rough: 0.62,
  })
}

/** 6: Gravel and flat stones. */
function paintRocksPath(canvas: GroundCanvas): void {
  paintUndercoat(canvas, ROCKS_GRAVEL, 701, { baseH: 0.32, rough: 0.9, contrast: 0.14, dabs: 360 })
  // Fine gravel bed made of small angular Voronoi grit.
  paintVoronoiStones(canvas, {
    cols: 20,
    rows: 20,
    seed: 719,
    stone: ROCKS_GRAVEL,
    altStone: PEBBLE_WARM,
    mortar: tones(0x2d262b, 0x433a3d, 0x5a4f50),
    warp: 0.008,
    warpFreq: 12,
    gap: 0.05,
    bevel: 0.18,
    mortarH: 0.22,
    stoneH: 0.48,
    rough: 0.88,
  })
  // Larger flat worn stepping stones embedded into the gravel.
  paintVoronoiStones(canvas, {
    cols: 8,
    rows: 8,
    seed: 733,
    stone: ROCKS_SLAB,
    altStone: PEBBLE_WARM,
    mortar: tones(0x2d262b, 0x433a3d, 0x5a4f50),
    warp: 0.016,
    warpFreq: 6,
    jitter: 0.8,
    gap: 0.09,
    bevel: 0.13,
    mortarH: 0.35,
    stoneH: 0.82,
    rough: 0.74,
    mask: (_u, _v, hit) => (hit.id > 0.42 ? step(0.08, 0.16, hit.edge) : 0),
  })
  scatteredPebbles(canvas, PEBBLE_WARM, 75, 751, { sizeMeters: [0.03, 0.07], baseH: 0.54, rough: 0.8, flatness: 0.38 })
}

/** 7: Trodden ash, lighter. */
function paintAshPath(canvas: GroundCanvas): void {
  paintUndercoat(canvas, ASH_PATH, 801, { baseH: 0.44, rough: 0.88, contrast: 0.15, dabs: 500 })
  // Faint compacted flat cinder crust islands with shallow dusty grooves.
  paintVoronoiStones(canvas, {
    cols: 9,
    rows: 9,
    seed: 821,
    stone: ASH_PATH,
    altStone: tones(0x423240, 0x6b565c, 0x917678),
    mortar: tones(0x281e2c, 0x443440, 0x5f4a54),
    warp: 0.022,
    warpFreq: 6,
    gap: 0.06,
    bevel: 0.18,
    mortarH: 0.32,
    stoneH: 0.64,
    rough: 0.86,
    mask: (u, v) => step(0.28, 0.72, tileFbm(u, v, 4, 4, 2, 839) * 0.5 + 0.5) * 0.72,
  })
  scatteredPebbles(canvas, ASH_PATH, 55, 853, { sizeMeters: [0.028, 0.065], baseH: 0.6, rough: 0.86 })
}

/** 8: Big old slabs of stone, worn, cracks, moss between them. */
function paintArena(canvas: GroundCanvas): void {
  paintCoursedStones(canvas, {
    rows: 4,
    cols: 4,
    seed: 901,
    stone: ARENA_SLAB,
    altStone: ARENA_WARM,
    mortar: DARK_MORTAR,
    stagger: 0.42,
    widthVar: 0.3,
    cornerRound: 0.1,
    warp: 0.008,
    gap: 0.042,
    bevel: 0.095,
    mortarH: 0.12,
    stoneH: 0.8,
    rough: 0.76,
    cracks: 0.55,
    moss: ARENA_MOSS,
    mossAmount: 0.68,
  })
  // Worn smooth pale centers and subtle battle-scuff brush strokes.
  const rand = rng(929)
  for (let i = 0; i < 140; i++) {
    dab(canvas, rand(), rand(), 0.015 + rand() * 0.03, 0.009 + rand() * 0.016, rand() * TAU, ramp(ARENA_SLAB, 0.55 + rand() * 0.3), 0.12, {
      rough: 0.64,
      softness: 0.75,
    })
  }
}

/** 9: Light, warm grass of the floating island. */
function paintSky(canvas: GroundCanvas): void {
  paintUndercoat(canvas, SKY_SOIL, 1001, {
    baseH: 0.3,
    rough: 0.88,
    contrast: 0.13,
    warmTint: rgb(0xa8c274),
  })
  grassField(canvas, {
    palette: SKY_GRASS,
    altPalette: SKY_ALT,
    seed: 1013,
    looseBlades: 4200,
    tufts: 230,
    bladesPerTuft: [7, 12],
    lengthMeters: [0.07, 0.14],
    widthMeters: [0.016, 0.027],
    hLow: 0.34,
    hHigh: 0.88,
  })
  flowerClusters(
    canvas,
    [rgb(0xe8dea0), rgb(0xf0eedc), rgb(0xbad8cc)],
    rgb(0xdeb44a),
    14,
    1031,
    0.022,
  )
}

/** 10: Neat cobblestones, warm grey, some straw. */
function paintCity(canvas: GroundCanvas): void {
  paintCoursedStones(canvas, {
    rows: 9,
    cols: 7,
    seed: 1101,
    stone: CITY_COBBLE,
    altStone: CITY_WARM,
    mortar: CITY_JOINT,
    stagger: 0.5,
    widthVar: 0.4,
    cornerRound: 0.26,
    warp: 0.014,
    gap: 0.05,
    bevel: 0.13,
    mortarH: 0.42,
    stoneH: 0.74,
    rough: 0.78,
    cracks: 0.14,
    moss: CITY_MOSS,
    mossAmount: 0.4,
  })
  strawWisps(canvas, CITY_STRAW, 16, 1129)
}

/** 11: Floor of flesh and bone inside a dead dragon, dark red. */
function paintDeadDragon(canvas: GroundCanvas): void {
  canvas.fill((u, v) => {
    // Organic undulating muscle fibers & sinew folds on the torus.
    const warpU = tileFbm(u, v, 3, 3, 3, 1201) * 0.16
    const warpV = tileFbm(u, v, 3, 3, 3, 1217) * 0.16
    const wave = Math.sin(((v + warpV) * 5 + Math.sin((u + warpU) * TAU * 2) * 0.45) * TAU)
    const cross = tileFbm(u + warpU, v + warpV, 6, 6, 3, 1231)
    const ridge = Math.pow(wave * 0.5 + 0.5, 0.75)

    // Subtle dark veins branching beneath the tissue.
    const veinCell = tileVoronoi(u + warpU * 0.5, v + warpV * 0.5, 5, 5, 1249, 0.85)
    const vein = 1 - step(0.012, 0.048, veinCell.edge)

    const slope = Math.cos(((v + warpV) * 5 + Math.sin((u + warpU) * TAU * 2) * 0.45) * TAU)
    const toneT = clamp(0.32 + ridge * 0.42 + cross * 0.14 - slope * 0.16)
    let color = ramp(FLESH, toneT)
    color = blend(color, ramp(FLESH_VEIN, 0.45), vein * 0.52)

    // Occasional half-buried bone/cartilage ridges peeking through the tissue.
    const boneMask = step(0.56, 0.74, tileFbm(u, v, 4, 4, 2, 1277) * 0.5 + 0.5) * step(0.55, 0.82, ridge)
    if (boneMask > 0.01) {
      color = blend(color, ramp(DRAGON_BONE, clamp(0.45 + cross * 0.25)), boneMask * 0.58)
    }

    return {
      color,
      h: clamp(0.22 + ridge * 0.52 + cross * 0.1 - vein * 0.08 + boneMask * 0.14),
      rough: clamp(0.42 + (1 - ridge) * 0.18 + boneMask * 0.3),
      ao: clamp(0.48 + ridge * 0.45 - vein * 0.15),
    }
  })

  // Glossy fleshy sinew highlights & dark wet pores.
  const rand = rng(1291)
  for (let i = 0; i < 90; i++) {
    dab(canvas, rand(), rand(), 0.012 + rand() * 0.028, 0.005 + rand() * 0.01, rand() * TAU, FLESH[2], 0.18, {
      rough: 0.3,
      softness: 0.65,
    })
  }
}

/** 12: Floor of flesh and bone with ribs and a paler way. */
function paintDeadDragonPath(canvas: GroundCanvas): void {
  // Deep crimson flesh underneath and in the gaps between ribs.
  paintDeadDragon(canvas)
  const s = canvas.size
  const inv = 1 / s
  // Interlocking worn ribs & pale bone vertebrae plates forming a walkable way.
  for (let py = 0; py < s; py++) {
    const v = (py + 0.5) * inv
    for (let px = 0; px < s; px++) {
      const u = (px + 0.5) * inv
      const warpU = tileFbm(u, v, 4, 4, 2, 1301) * 0.032
      const warpV = tileFbm(u, v, 4, 4, 2, 1319) * 0.032
      // Ribbed bone plates arranged in slightly curved interlocking courses.
      const curve = Math.sin((u + warpU) * TAU * 2) * 0.035
      const hit = tileVoronoi(u + warpU, v + warpV + curve, 5, 9, 1331, 0.55)
      const tex = tileFbm(u, v, 10, 10, 3, 1361)

      const boneCover = step(0.065, 0.145, hit.edge)
      if (boneCover <= 0.001) continue

      const rimZone = step(0.065, 0.13, hit.edge) * (1 - step(0.11, 0.24, hit.edge))
      const dirLight = hit.ex * LIGHT_X + hit.ey * LIGHT_Y
      const pal = hit.id2 > 0.45 ? DRAGON_BONE_PALE : DRAGON_BONE
      const marrow = (1 - step(0.08, 0.16, hit.dist)) * step(0.65, 0.95, hit.id)
      const toneT = clamp(0.52 + (hit.id - 0.5) * 0.2 + tex * 0.14 + dirLight * rimZone * 0.42 - marrow * 0.35)
      let col = ramp(pal, toneT)
      if (dirLight > 0.1) col = blend(col, pal[2], rimZone * (dirLight - 0.1) * 0.5)
      else if (dirLight < -0.1) col = blend(col, pal[0], rimZone * (-dirLight - 0.1) * 0.48)

      const boneH = clamp(0.68 + (hit.id - 0.5) * 0.1 + tex * 0.05 - marrow * 0.16)
      canvas.blendAt(px, py, col, boneCover * 0.96, boneH, 0.68 + marrow * 0.2, clamp(0.86 - marrow * 0.3))
    }
  }
}

/** 13: Wet planks, blue-grey. */
function paintLighthouse(canvas: GroundCanvas): void {
  const rows = 14
  const cols = 3
  canvas.fill((u, v) => {
    const vy = v * rows
    const row = Math.floor(vy)
    const fy = vy - row
    const shift = ((row * 37) % 100) / 100
    const ux = (u + shift - Math.floor(u + shift)) * cols
    const col = Math.floor(ux)
    const fx = ux - col

    const id = tileNoise((col + 0.5) / cols, (row + 0.5) / rows, cols, rows, 1401) * 0.5 + 0.5
    const id2 = tileNoise((col + 0.5) / cols, (row + 0.5) / rows, cols, rows, 1423) * 0.5 + 0.5

    // Plank seams: long seam along u, butt joint along v.
    const seamY = Math.min(fy, 1 - fy)
    const seamX = Math.min(fx, 1 - fx) * (rows / cols)
    const seam = Math.min(seamY, seamX)
    const inside = step(0.045, 0.11, seam)
    const topLip = step(0.05, 0.13, fy) * (1 - step(0.11, 0.24, fy))
    const botLip = step(0.05, 0.13, 1 - fy) * (1 - step(0.11, 0.24, 1 - fy))

    // Painted wood grain stretched along plank length.
    const warp = tileFbm(u, v, 4, 12, 2, 1439) * 0.18
    const grain = tileFbm(u, v + warp * 0.08, 4, 48, 3, 1451)
    const ring = Math.sin((fy * 3.5 + grain * 2.2) * Math.PI) * 0.5 + 0.5

    const pal = id2 > 0.5 ? PLANK_BLUE : PLANK_DRIFT
    const wetPatch = step(0.05, 0.55, tileFbm(u, v, 3, 3, 3, 1471))
    let tone = clamp(0.46 + (id - 0.5) * 0.24 + grain * 0.14 + (ring - 0.5) * 0.12 + topLip * 0.26 - botLip * 0.26 - wetPatch * 0.12)
    let color = ramp(pal, tone)

    // Iron nail heads near each plank butt joint.
    const nailX = Math.min(fx, 1 - fx) * (rows / cols)
    const nailY1 = Math.abs(fy - 0.28)
    const nailY2 = Math.abs(fy - 0.72)
    const nailD = Math.min(Math.hypot(nailX - 0.16, nailY1), Math.hypot(nailX - 0.16, nailY2))
    const nail = (1 - step(0.035, 0.065, nailD)) * inside
    color = blend(color, rgb(0x1a1e2c), nail * 0.85)

    const gapCol = rgb(0x141926)
    const finalCol = blend(gapCol, color, inside)
    const h = mix(0.08, clamp(0.68 + (id - 0.5) * 0.1 + grain * 0.05 - nail * 0.08), inside)
    const rough = mix(0.92, clamp(0.54 - wetPatch * 0.26 + (1 - ring) * 0.08), inside)
    const ao = mix(0.28, clamp(0.86 + topLip * 0.08 - botLip * 0.1 - nail * 0.2), inside)
    return { color: finalCol, h, rough, ao }
  })
}

/** 14: Wet slabs with salt. */
function paintLighthousePath(canvas: GroundCanvas): void {
  paintCoursedStones(canvas, {
    rows: 6,
    cols: 5,
    seed: 1501,
    stone: WET_SLAB,
    altStone: WET_SLAB_ALT,
    mortar: tones(0x141828, 0x22293e, 0x343e58),
    stagger: 0.45,
    widthVar: 0.28,
    cornerRound: 0.11,
    warp: 0.007,
    gap: 0.048,
    bevel: 0.1,
    mortarH: 0.1,
    stoneH: 0.78,
    rough: 0.42,
    mortarRough: 0.65,
    cracks: 0.35,
  })
  // Glossy wet puddles and pale crusty sea-salt tide rims drying around them and along joints.
  const s = canvas.size
  const inv = 1 / s
  for (let py = 0; py < s; py++) {
    const v = (py + 0.5) * inv
    const row = py * s
    for (let px = 0; px < s; px++) {
      const u = (px + 0.5) * inv
      const at = row + px
      const pool = tileFbm(u, v, 4, 4, 3, 1523) * 0.5 + 0.5
      const saltNoise = tileFbm(u, v, 14, 14, 3, 1549) * 0.5 + 0.5
      const puddle = step(0.56, 0.72, pool)
      // Crusty salt rim rings just outside puddles and along damp edges.
      const saltRing = step(0.42, 0.54, pool) * (1 - step(0.53, 0.64, pool)) * step(0.38, 0.72, saltNoise)
      const jointSalt = step(0.15, 0.42, canvas.h[at]!) * (1 - step(0.38, 0.62, canvas.h[at]!)) * step(0.52, 0.8, saltNoise)
      const salt = clamp(saltRing * 0.82 + jointSalt * 0.55)
      if (puddle > 0.01) {
        canvas.blendAt(px, py, rgb(0x1e2840), puddle * 0.38, mix(canvas.h[at]!, 0.44, puddle * 0.5), 0.18, 0.88)
      }
      if (salt > 0.01) {
        canvas.blendAt(px, py, ramp(SEA_SALT, clamp(0.4 + saltNoise * 0.45)), salt * 0.72, canvas.h[at]! + salt * 0.04, 0.86, 0.92)
      }
    }
  }
}

/** 15: Ballroom marble, black and ivory, polished. */
function paintMasquerade(canvas: GroundCanvas): void {
  const tiles = 4// 4 diagonal repeats per 4 m = grand ~0.7 m diamond slabs.
  canvas.fill((u, v) => {
    const a = (u + v) * tiles
    const b = (u - v + 4) * tiles
    const ai = Math.floor(a)
    const bi = Math.floor(b)
    const fa = a - ai
    const fb = b - bi
    const isDark = ((ai + bi) & 1) === 0

    // Distance from grout seam in diagonal slab units.
    const edgeA = Math.min(fa, 1 - fa)
    const edgeB = Math.min(fb, 1 - fb)
    const edge = Math.min(edgeA, edgeB)
    const inside = step(0.016, 0.036, edge)
    const bevel = step(0.016, 0.032, edge) * (1 - step(0.03, 0.07, edge))

    // Outward normal in (u, v) space from diagonal tile borders.
    let ex = 0
    let ey = 0
    if (edgeA < edgeB) {
      const sign = fa < 0.5 ? -1 : 1
      ex = sign * 0.7071
      ey = sign * 0.7071
    } else {
      const sign = fb < 0.5 ? -1 : 1
      ex = sign * 0.7071
      ey = -sign * 0.7071
    }
    const dirLight = ex * LIGHT_X + ey * LIGHT_Y

    // Sweeping hand-painted marble veins (per-tile offset so veins break cleanly at seams!).
    const cellSeed = (((ai * 19) ^ (bi * 37)) & 31) * 11
    const warp = tileFbm(u, v, 5, 5, 3, 1601 + cellSeed) * 0.45
    const veinWave = Math.abs(Math.sin((u * 4 + v * 3 + warp * 2.2 + cellSeed * 0.1) * Math.PI))
    const vein = 1 - step(0.0, 0.16, veinWave)
    const cloud = tileFbm(u, v, 6, 6, 2, 1627 + cellSeed) * 0.12

    const pal = isDark ? MARBLE_DARK : MARBLE_IVORY
    let color = ramp(pal, clamp(0.48 + cloud + dirLight * bevel * 0.38))
    if (isDark) {
      color = blend(color, rgb(0x887c78), vein * 0.34)
    } else {
      color = blend(color, rgb(0x6c667c), vein * 0.32)
    }
    if (dirLight > 0.1) color = blend(color, pal[2], bevel * dirLight * 0.45)
    else if (dirLight < -0.1) color = blend(color, pal[0], bevel * -dirLight * 0.4)

    const grout = rgb(0x282432)
    return {
      color: blend(grout, color, inside),
      h: mix(0.22, clamp(0.8 + cloud * 0.08), inside),
      rough: mix(0.78, clamp(0.18 + vein * 0.06 + Math.abs(cloud) * 0.08), inside),
      ao: mix(0.45, 0.96, inside),
    }
  })
}

/** 16: Deep red carpet with a golden pattern. */
function paintMasqueradePath(canvas: GroundCanvas): void {
  const s = canvas.size
  const reps = 4
  canvas.fill((u, v) => {
    // Rich woven velvet pile with subtle fabric sheen & broad brush shading.
    const weave = (Math.sin(u * s * 0.9) * Math.sin(v * s * 0.9)) * 0.04
    const nap = tileFbm(u, v, 10, 10, 3, 1701) * 0.14
    const broad = tileFbm(u, v, 3, 3, 2, 1721) * 0.08
    let color = ramp(CARPET_RED, clamp(0.5 + nap + broad + weave))

    // Symmetric damask/baroque golden lattice + corner fleurons + central medallion.
    const lu = (u * reps) % 1
    const lv = (v * reps) % 1
    const dx = Math.abs(lu - 0.5) * 2 // 0 at center, 1 at border
    const dy = Math.abs(lv - 0.5) * 2
    const manh = dx + dy
    const r = Math.hypot(dx, dy)
    const ang = Math.atan2(dy, dx)

    // Interlocking diamond double-band lattice.
    const bandOuter = 1 - step(0.025, 0.055, Math.abs(manh - 0.92))
    const bandInner = 1 - step(0.014, 0.036, Math.abs(manh - 0.78))
    // Ornate 8-petal medallion in the middle of each diamond.
    const petalR = 0.28 + 0.085 * Math.cos(ang * 4)
    const medallionRing = 1 - step(0.02, 0.048, Math.abs(r - petalR))
    const centerStar = 1 - step(0.08, 0.13, r + 0.03 * Math.cos(ang * 4))
    // Corner scrollwork rosette where four diamonds meet.
    const cornerR = Math.hypot(1 - dx, 1 - dy)
    const cornerAng = Math.atan2(1 - dy, 1 - dx)
    const cornerPetal = 0.24 + 0.065 * Math.cos(cornerAng * 4)
    const cornerMotif = 1 - step(0.018, 0.045, Math.abs(cornerR - cornerPetal))
    const cornerDot = 1 - step(0.06, 0.1, cornerR)

    const goldMask = clamp(Math.max(bandOuter, bandInner * 0.85, medallionRing, centerStar, cornerMotif, cornerDot))
    // Subtle dark crimson piping outlining the golden embroidery.
    const trimOutline = clamp(
      Math.max(
        1 - step(0.05, 0.095, Math.abs(manh - 0.92)),
        1 - step(0.045, 0.085, Math.abs(r - petalR)),
        1 - step(0.04, 0.08, Math.abs(cornerR - cornerPetal)),
      ) - goldMask,
    )

    color = blend(color, CARPET_RED[0], trimOutline * 0.55)
    const goldTone = clamp(0.45 + Math.cos(ang * 2) * 0.18 + nap * 0.6 + weave * 2)
    color = blend(color, ramp(CARPET_GOLD, goldTone), goldMask * 0.92)

    return {
      color,
      h: clamp(0.46 + nap * 0.08 + weave * 0.05 - trimOutline * 0.06 + goldMask * 0.22),
      rough: clamp(mix(0.9, 0.46, goldMask) + nap * 0.06),
      ao: clamp(0.86 - trimOutline * 0.24 + goldMask * 0.1),
    }
  })
}

/** Shared painter for cliff faces: horizontal rock strata with chunky chiseled faces (u along wall, v upwards). */
function paintCliff(canvas: GroundCanvas, rock: Tones, altRock: Tones, crevice: Tones, seed: number): void {
  canvas.fill((u, v) => {
    // Undulating horizontal sedimentary strata layers (v runs vertically on the wall).
    const strataWave = tileFbm(u, v, 3, 2, 2, seed) * 0.065
    const sv = v + strataWave

    // Primary chunky rock blocks stretched horizontally along the strata.
    const warpU = tileFbm(u, v, 5, 5, 2, seed + 19) * 0.024
    const warpV = tileFbm(u, v, 5, 5, 2, seed + 37) * 0.018
    const blocks = tileVoronoi(u + warpU, sv + warpV, 5, 8, seed + 53, 0.72)

    // Secondary horizontal bedding cuts carving stepped ledges.
    const strataPhase = (sv * 7) % 1
    const strataBand = Math.floor(sv * 7)
    const strataCut = Math.min(strataPhase, 1 - strataPhase)
    const ledgeDark = 1 - step(0.02, 0.13, strataPhase) // dark shadow tucked under each ledge
    const ledgeBright = (1 - step(0.03, 0.14, 1 - strataPhase)) * step(0.02, 0.08, blocks.edge) // sunlit top rim

    // Sharp chiseled sub-facets inside each rock block for painterly planes.
    const facet = tileVoronoi(u + warpU * 0.6, sv + warpV * 0.6, 10, 14, seed + 89, 0.85)
    const facetLight = (facet.id - 0.5) * 0.34 + (facet.dx * LIGHT_X + facet.dy * LIGHT_Y) * 0.22

    const inside = step(0.038, 0.105, blocks.edge) * step(0.018, 0.065, strataCut)
    const rimZone = step(0.038, 0.11, blocks.edge) * (1 - step(0.09, 0.22, blocks.edge))
    const dirLight = blocks.ex * LIGHT_X + blocks.ey * LIGHT_Y

    const tex = tileFbm(u, v, 10, 12, 3, seed + 127)
    const pal = (strataBand & 1) === 0 || blocks.id2 > 0.6 ? rock : altRock
    const blockTone = (blocks.id - 0.5) * 0.26

    let tone = clamp(0.48 + blockTone + facetLight + tex * 0.12 + dirLight * rimZone * 0.45 + ledgeBright * 0.32 - ledgeDark * 0.38)
    let color = ramp(pal, tone)
    if (dirLight > 0.15) color = blend(color, pal[2], rimZone * (dirLight - 0.15) * 0.5)
    else if (dirLight < -0.15) color = blend(color, pal[0], rimZone * (-dirLight - 0.15) * 0.55)
    color = blend(color, pal[2], ledgeBright * 0.32)
    color = blend(color, crevice[0], ledgeDark * 0.48)

    const crackCol = ramp(crevice, clamp(0.3 + tex * 0.2))
    const finalCol = blend(crackCol, color, inside)

    // Stepped blocky heightfield: deep fissures, chunky protruding rock shelves.
    const rockH = clamp(0.56 + (blocks.id - 0.5) * 0.2 + (facet.id - 0.5) * 0.14 + tex * 0.06 - ledgeDark * 0.24 + ledgeBright * 0.1)
    return {
      color: finalCol,
      h: mix(0.08, rockH, inside),
      rough: mix(0.95, clamp(0.8 + (blocks.id2 - 0.5) * 0.12 - ledgeBright * 0.06), inside),
      ao: mix(0.28, clamp(0.88 - ledgeDark * 0.36 + ledgeBright * 0.08), inside),
    }
  })
}

/** 17: Side of a cliff, seen from the front: layers of rock with chunky cut faces. */
function paintCliffLight(canvas: GroundCanvas): void {
  paintCliff(canvas, CLIFF_ROCK, CLIFF_WARM, tones(0x181524, 0x2b2738, 0x423d4f), 1801)
}

/** 18: Side of a cliff, burnt purple rock. */
function paintCliffDark(canvas: GroundCanvas): void {
  paintCliff(canvas, CLIFF_DARK, CLIFF_DARK_ALT, tones(0x110b19, 0x22172e, 0x382644), 1901)
}

/** 19: Side of a wall of big squared stones. */
function paintMasonry(canvas: GroundCanvas): void {
  paintCoursedStones(canvas, {
    rows: 7,
    cols: 5,
    seed: 2001,
    stone: MASONRY_STONE,
    altStone: MASONRY_WARM,
    mortar: tones(0x1b1826, 0x2e2a38, 0x46414e),
    stagger: 0.5,
    widthVar: 0.26,
    cornerRound: 0.065,
    warp: 0.004,
    gap: 0.04,
    bevel: 0.095,
    mortarH: 0.1,
    stoneH: 0.84,
    rough: 0.8,
    cracks: 0.25,
    moss: ARENA_MOSS,
    mossAmount: 0.28,
  })
}

export const GROUNDS: readonly GroundLayer[] = [
  { name: 'meadow', relief: 0.07, paint: paintMeadow },
  { name: 'forest', relief: 0.08, paint: paintForest },
  { name: 'rocks', relief: 0.1, paint: paintRocks },
  { name: 'ash', relief: 0.09, paint: paintAsh },
  { name: 'meadow-path', relief: 0.06, paint: paintMeadowPath },
  { name: 'forest-path', relief: 0.06, paint: paintForestPath },
  { name: 'rocks-path', relief: 0.09, paint: paintRocksPath },
  { name: 'ash-path', relief: 0.06, paint: paintAshPath },
  { name: 'arena', relief: 0.1, paint: paintArena },
  { name: 'sky', relief: 0.07, paint: paintSky },
  { name: 'city', relief: 0.09, paint: paintCity },
  { name: 'dead-dragon', relief: 0.1, paint: paintDeadDragon },
  { name: 'dead-dragon-path', relief: 0.11, paint: paintDeadDragonPath },
  { name: 'lighthouse', relief: 0.09, paint: paintLighthouse },
  { name: 'lighthouse-path', relief: 0.09, paint: paintLighthousePath },
  { name: 'masquerade', relief: 0.05, paint: paintMasquerade },
  { name: 'masquerade-path', relief: 0.04, paint: paintMasqueradePath },
  { name: 'cliff', relief: 0.14, paint: paintCliffLight },
  { name: 'cliff-dark', relief: 0.14, paint: paintCliffDark },
  { name: 'masonry', relief: 0.11, paint: paintMasonry },
]
