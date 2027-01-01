/** The metal of the interface, computed point by point: each piece is a shape
 *  with a profile, lit from the upper left. Two points for each pixel of the
 *  interface. The places are repeated in `crates/client/src/ui/skin.rs`. */

export const WIDE = 1024
export const TALL = 512

const clamp = (x, low = 0, high = 1) => Math.min(high, Math.max(low, x))
const mix = (a, b, t) => a + (b - a) * t
const smooth = (low, high, x) => {
  const t = clamp((x - low) / (high - low))
  return t * t * (3 - 2 * t)
}
const blend = (a, b, t) => a.map((tone, index) => mix(tone, b[index], t))

/** Colours from the shadow to the brightest edge. */
const METALS = {
  bronze: {
    edge: [[14, 9, 7], [50, 35, 25], [106, 78, 51], [180, 140, 90], [250, 220, 166]],
    iron: [[12, 10, 10], [34, 29, 28], [66, 57, 52], [112, 97, 86], [178, 158, 138]],
    lit: [[60, 20, 6], [120, 48, 14], [178, 82, 24], [232, 138, 48], [255, 214, 130]],
    ground: [20, 16, 16],
  },
  iron: {
    edge: [[9, 11, 16], [40, 48, 62], [94, 108, 130], [160, 178, 202], [232, 243, 255]],
    iron: [[9, 10, 14], [27, 31, 39], [54, 61, 74], [92, 103, 121], [152, 166, 188]],
    lit: [[10, 26, 58], [22, 56, 112], [42, 94, 168], [92, 152, 226], [196, 228, 255]],
    ground: [14, 16, 22],
  },
}
const GREY = [[22, 22, 22], [84, 84, 84], [156, 156, 156], [222, 222, 222], [255, 255, 255]]

function ramp(colors, light) {
  const at = clamp(light) * (colors.length - 1)
  const index = Math.min(colors.length - 2, Math.floor(at))
  return blend(colors[index], colors[index + 1], at - index)
}

const hash = (x, y, seed) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(seed, 1442695041)
  h = Math.imul(h ^ (h >>> 13), 1274126177)
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296
}

/** Soft spots, the same again after `period` points on both axes. */
function spots(x, y, period, columns, rows, seed) {
  const [u, v] = [(x / period[0]) * columns, (y / period[1]) * rows]
  const [i, j] = [Math.floor(u), Math.floor(v)]
  const [s, t] = [smooth(0, 1, u - i), smooth(0, 1, v - j)]
  const at = (a, b) => hash(((a % columns) + columns) % columns, ((b % rows) + rows) % rows, seed)
  return mix(mix(at(i, j), at(i + 1, j), s), mix(at(i, j + 1), at(i + 1, j + 1), s), t)
}

function wear(x, y, period, seed) {
  return (
    spots(x, y, period, 5, 5, seed) * 0.5 +
    spots(x, y, period, 13, 13, seed + 1) * 0.3 +
    spots(x, y, period, 34, 34, seed + 2) * 0.2
  )
}

// Shapes: how far inside a point is.
const cutBox = (w, h, cut) => (x, y) => {
  const [a, b] = [Math.min(x, w - x), Math.min(y, h - y)]
  return Math.min(a, b, (a + b - cut) * Math.SQRT1_2)
}
/** A bar with a point at each end, `tip` long. */
const pointed = (w, h, tip) => (x, y) => {
  const [a, b] = [Math.min(x, w - x), Math.min(y, h - y)]
  const slope = h / 2 / tip
  return Math.min(b, (a * slope - (h / 2 - b)) / Math.hypot(slope, 1))
}
const disc = (w, h, radius) => (x, y) => radius - Math.hypot(x - w / 2, y - h / 2)

const LIGHT = [-0.42, -0.78, 0.46]

/** How much light a height map gets at a point. */
function lit(height, x, y) {
  const step = 0.6
  const across = (height(x + step, y) - height(x - step, y)) / (2 * step)
  const down = (height(x, y + step) - height(x, y - step)) / (2 * step)
  const long = Math.hypot(across, down, 1)
  return (-across * LIGHT[0] - down * LIGHT[1] + LIGHT[2]) / long
}

/** A rounded ridge between two distances from the edge. */
const ridge = (d, from, to, tall) => {
  const t = clamp((d - from) / (to - from))
  return tall * Math.sqrt(Math.max(0, 1 - (2 * t - 1) ** 2))
}
const step = (d, from, to, tall) => smooth(from, to, d) * tall

const bump = (x, y, cx, cy, radius, tall) => {
  const far = Math.hypot(x - cx, y - cy) / radius
  return far < 1 ? tall * Math.sqrt(1 - far * far) : 0
}

export function pieces(metal) {
  const { edge, iron, lit: ember, ground } = METALS[metal]
  /** Metal with worn edges and dirt in its hollows. */
  const forged = (colors, height, x, y, period, seed, strength = 1) => {
    const dirt = wear(x, y, period, seed)
    const light = lit(height, x, y)
    return ramp(colors, 0.1 + light * 0.72 * strength + (dirt - 0.5) * 0.34)
  }

  /** A thick border of iron with an edge of bronze and stronger corners. With
   *  `line` there is a second one inside. */
  function border(w, h, cut, { corner, inside, period, line = 0 }) {
    const thick = 16 + line
    const shape = cutBox(w, h, cut)
    const mirrored = (x, y) => [Math.min(x, w - x), Math.min(y, h - y)]
    // The corners are plates over the iron.
    const plate = (x, y) => {
      const [a, b] = mirrored(x, y)
      return corner - (a + b)
    }
    const height = (x, y) => {
      const d = shape(x, y)
      const [a, b] = mirrored(x, y)
      const over = smooth(0, 2.4, plate(x, y)) * smooth(17.5, 15.5, d)
      const base = ridge(d, 1.4, 7, 3.4) + step(d, 7.6, 10, 1.6) - step(d, 13.4, 16, 1.6) + (line && ridge(d, 16.4, 19.6, 1.5))
      const nail = bump(a, b, cut * 0.5 + 11, cut * 0.5 + 11, 3.6, 3)
      return base + over * 2.2 + nail
    }
    return (x, y) => {
      const d = shape(x, y)
      if (d <= 0) return null
      const isPlate = plate(x, y) > 0 && d < 17
      const isBronze = d < 7.2 || d > 16.2 || isPlate
      if (d < thick) {
        const shade = forged(isBronze ? edge : iron, height, x, y, period, 7, d > 16.2 && !isPlate ? 0.62 : 1)
        const dark = d < 1.6 ? 0.18 : (d > 7 && d < 8.4) || (d > 15 && d < 16.4) ? 0.4 : 1
        return [...shade.map((tone) => tone * dark), 255]
      }
      return inside(x, y, d - thick)
    }
  }

  /** Iron beaten with a hammer, with old scratches, seen over the colour of the
   *  window. It is repeated, so no mark is stronger than the others. */
  const beaten = (period) => {
    const [w, h] = period
    const scratches = Array.from({ length: 16 }, (_, index) => {
      const at = (seed) => hash(index, seed, 41)
      const angle = at(3) * 0.9 - 1.1 + (index % 4 === 0 ? 1.6 : 0)
      const long = 8 + at(4) * 22
      return { x: at(1) * w, y: at(2) * h, across: Math.cos(angle), down: Math.sin(angle), long, deep: 0.3 + at(5) * 0.7 }
    })
    const near = (delta, size) => delta - Math.round(delta / size) * size
    const scratch = (x, y) => {
      let most = 0
      for (const { x: a, y: b, across, down, long, deep } of scratches) {
        const [u, v] = [near(x - a, w), near(y - b, h)]
        const along = u * across + v * down
        const away = Math.abs(v * across - u * down)
        if (away < 0.8 && Math.abs(along) < long / 2) {
          most = Math.max(most, deep * (1 - away / 0.8) * (1 - Math.abs(along) / (long / 2)))
        }
      }
      return most
    }
    const dents = (x, y) => spots(x, y, period, 9, 9, 51) * 4.4 + spots(x, y, period, 21, 21, 52) * 1.7 + spots(x, y, period, 68, 68, 53) * 0.35
    return (x, y, d) => {
      const tone = (lit(dents, x, y) - LIGHT[2]) * 0.2 + scratch(x, y) * 0.16
      const shadow = 0.55 * (1 - smooth(0, 26, d))
      const alpha = clamp(shadow + Math.min(0.13, Math.abs(tone)))
      const light = tone > 0 ? alpha - shadow : 0
      const color = tone > 0 ? iron[4] : [6, 4, 5]
      return [...blend([6, 4, 5], color, light / (alpha || 1)), alpha * 255]
    }
  }

  /** A thin border that takes the colour of what it says, over a box. */
  function small(w, h, cut, isRaised) {
    const shape = cutBox(w, h, cut)
    const height = (x, y) => {
      const d = shape(x, y)
      return isRaised ? ridge(d, 0.8, 6.4, 2.8) : ridge(d, 0.8, 5, 2) - step(d, 5, 7, 1)
    }
    return (x, y) => {
      const d = shape(x, y)
      if (d <= 0) return null
      const [a, b] = [Math.min(x, w - x), Math.min(y, h - y)]
      const strong = a + b < cut + 11 ? 0.14 : 0
      if (d < 6) {
        const shade = forged(GREY, height, x, y, [w - 40, h - 40], 3)
        const dark = d < 1.2 ? 0.16 : d > 4.9 ? 0.34 : 1
        return [...shade.map((tone) => clamp((tone / 255 + strong) * dark) * 255), 255]
      }
      const down = y / h
      if (isRaised) {
        // Light on top, shade at the bottom, and the line where they meet.
        const gloss = y < 8 ? 0.3 : 0.17 * (1 - smooth(0.08, 0.62, down))
        const shade = 0.42 * smooth(0.45, 1, down)
        return shade > gloss ? [0, 0, 0, (shade - gloss) * 255] : [255, 255, 255, (gloss - shade) * 255]
      }
      const shade = 0.62 * (1 - smooth(0, 13, d - 6)) + 0.14 * (1 - down)
      return [0, 0, 0, shade * 255]
    }
  }

  /** What holds a bar, dark inside. */
  function track(w, h, tip, thick) {
    const shape = pointed(w, h, tip)
    const height = (x, y) => {
      const d = shape(x, y)
      return ridge(d, 1, thick - 1.2, thick * 0.42)
    }
    return (x, y) => {
      const d = shape(x, y)
      if (d <= 0) return null
      const isTip = Math.min(x, w - x) < tip + 2
      if (d < thick) {
        const shade = forged(isTip ? edge : blendRamp(edge, iron, 0.55), height, x, y, [w - 2 * tip - 8, h], 11)
        const dark = d < 1.2 ? 0.16 : d > thick - 1.4 ? 0.3 : 1
        return [...shade.map((tone) => tone * dark), 255]
      }
      const hollow = 1 - smooth(0, 7, d - thick) * 0.4
      return [ground[0] * hollow, ground[1] * hollow, ground[2] * hollow, 246]
    }
  }

  /** What fills a bar: bright, with the light on top. */
  function liquid(w, h, tip, [bright, middle, deep]) {
    const shape = pointed(w, h, tip)
    return (x, y) => {
      const d = shape(x, y)
      if (d <= 0) return null
      const down = y / h
      const grain = (wear(x, y, [w - 2 * tip, h], 41) - 0.5) * 0.22
      const t = down + grain
      let color = t < 0.34 ? blend(bright, middle, smooth(0.1, 0.34, t)) : blend(middle, deep, smooth(0.4, 1.02, t))
      if (down > 0.1 && down < 0.2) color = blend(color, [255, 255, 255], 0.3)
      if (d < 1.4) color = color.map((tone) => tone * 0.55)
      return [...color, 255]
    }
  }

  /** A square of iron and bronze with a hole for a picture. */
  function slot(w, h) {
    const [outside, hole] = [cutBox(w - 12, h - 12, 22), cutBox(w - 48, h - 48, 9)]
    const out = (x, y) => outside(x - 6, y - 6)
    const inner = (x, y) => -hole(x - 24, y - 24)
    const stud = (x, y) => {
      const near = Math.min(Math.abs(y - 5), Math.abs(h - 5 - y))
      const side = Math.min(Math.abs(x - 5), Math.abs(w - 5 - x))
      return Math.max(5 - Math.hypot((x - w / 2) * 0.55, near), 5 - Math.hypot((y - h / 2) * 0.55, side))
    }
    const claw = (x, y) => {
      const [a, b] = [Math.min(x, w - x), Math.min(y, h - y)]
      return Math.min(66 - (a + b), 11 - Math.abs(a - b) * 0.16, 4 + inner(x, y))
    }
    const height = (x, y) => {
      const [d, e] = [out(x, y), inner(x, y)]
      const body = ridge(d, 1, 8, 3.2) + step(d, 8, 11, 1.4) + ridge(e, 0.6, 5.2, 2.4)
      return body + smooth(0, 3, claw(x, y)) * 3 + smooth(0, 4, stud(x, y)) * 3
    }
    return (x, y) => {
      const [d, e, k, s] = [out(x, y), inner(x, y), claw(x, y), stud(x, y)]
      if ((d <= 0 && s <= 0) || (e <= 0 && k <= 0)) {
        // The frame throws its shadow on the picture.
        if (d > 0 && e > -9) return [0, 0, 0, 150 * (1 + e / 9) ** 1.5]
        return null
      }
      const isBronze = k > 0 || s > 0 || (e > 0.6 && e < 5.4)
      const shade = forged(isBronze ? edge : iron, height, x, y, [w, h], 17, k > 0 || s > 0 ? 1 : 0.86)
      const outline = d < 1.4 && s < 1.4 ? 0.2 : e < 0.9 && k < 1 ? 0.25 : k > 0 && k < 1 ? 0.45 : 1
      return [...shade.map((tone) => tone * outline), 255]
    }
  }

  /** The same, round. `ornate` has claws on the diagonals, for a face. */
  function ring(w, h, thick, ornate) {
    const radius = w / 2 - 6
    const out = disc(w, h, radius)
    const turn = (x, y) => Math.atan2(y - h / 2, x - w / 2)
    const stud = (x, y) => {
      const angle = turn(x, y)
      const quarter = Math.PI / 2
      const near = Math.abs(((angle % quarter) + quarter + quarter / 2) % quarter - quarter / 2) * radius
      return 5.4 - Math.hypot(near * (ornate ? 0.4 : 0.55), out(x, y) - 1.5)
    }
    const claw = (x, y) => {
      if (!ornate) return -1
      const quarter = Math.PI / 2
      const angle = Math.abs(((turn(x, y) + Math.PI / 4) % quarter + quarter + quarter / 2) % quarter - quarter / 2)
      return Math.min(13 - angle * radius * 0.8, thick - 2 - out(x, y))
    }
    const height = (x, y) => {
      const d = out(x, y)
      const body = ridge(d, 1, 7, 3) + step(d, 7, 9, 1.2) + ridge(d, thick - 5.6, thick - 0.6, 2.4)
      return body + smooth(0, 4, stud(x, y)) * 3 + smooth(0, 3, claw(x, y)) * 2
    }
    return (x, y) => {
      const [d, s, k] = [out(x, y), stud(x, y), claw(x, y)]
      if (d <= 0 && s <= 0) return null
      if (d > thick) return d < thick + 10 ? [0, 0, 0, 150 * (1 - (d - thick) / 10) ** 1.5] : null
      const isBronze = s > 0 || k > 0 || d > thick - 5.8 || (ornate && d < 7.4)
      const shade = forged(isBronze ? edge : iron, height, x, y, [w, h], 19)
      const outline = d < 1.4 && s < 1.4 ? 0.2 : d > thick - 0.9 ? 0.25 : 1
      return [...shade.map((tone) => tone * outline), 255]
    }
  }

  /** The band of a title: dark, between two lines that fade in the middle. */
  function title(w, h) {
    const shape = cutBox(w, h, 14)
    const height = (x, y) => ridge(shape(x, y), 1, 5.4, 2.4)
    return (x, y) => {
      const d = shape(x, y)
      if (d <= 0) return null
      if (d < 5.6) {
        const shade = forged(edge, height, x, y, [w - 64, h - 32], 23)
        return [...shade.map((tone) => tone * (d < 1.2 ? 0.2 : d > 4.6 ? 0.4 : 1)), 255]
      }
      // A little diamond at each end.
      const far = Math.abs(Math.min(x, w - x) - 15) + Math.abs(y - h / 2)
      if (far < 5) return [...ramp(edge, 0.9 - far * 0.08 - (y / h) * 0.3), 255]
      if (far < 7) return [8, 5, 5, 220]
      const stain = wear(x, y, [w - 64, h - 32], 25)
      const glow = 0.24 * (1 - Math.abs(y / h - 0.5) * 2) * stain
      return [...blend([5, 3, 4], ember[2], glow), 205 - 40 * stain]
    }
  }

  /** A choice that was made: metal that comes out of the fire. */
  function chosen(w, h) {
    const shape = cutBox(w, h, 8)
    const height = (x, y) => ridge(shape(x, y), 0.8, 6.4, 3)
    return (x, y) => {
      const d = shape(x, y)
      if (d <= 0) return null
      if (d < 6) {
        const shade = ramp(edge, 0.34 + lit(height, x, y) * 0.74 + (wear(x, y, [w - 40, h - 40], 5) - 0.5) * 0.2)
        return [...shade.map((tone) => tone * (d < 1.2 ? 0.2 : d > 5 ? 0.35 : 1)), 255]
      }
      const down = y / h
      const warm = ramp(ember, 0.52 - down * 0.4 + (wear(x, y, [w - 40, h - 40], 27) - 0.5) * 0.12)
      return [...(y < 8 ? blend(warm, ember[3], 0.6) : warm), 255]
    }
  }

  /** The small dark plate of a key. */
  function key(w, h) {
    const shape = cutBox(w, h, 12)
    const height = (x, y) => ridge(shape(x, y), 0.8, 4.8, 2)
    return (x, y) => {
      const d = shape(x, y)
      if (d <= 0) return null
      if (d < 4.6) {
        const shade = forged(blendRamp(edge, iron, 0.5), height, x, y, [w, h], 29)
        return [...shade.map((tone) => tone * (d < 1.2 ? 0.2 : d > 3.8 ? 0.45 : 0.95)), 255]
      }
      return [...ground.map((tone) => tone * (1.7 - y / h)), 250]
    }
  }

  const window = [256, 256]
  const life = [[198, 240, 104], [96, 190, 40], [30, 96, 22]]
  const foe = [[255, 138, 104], [218, 44, 36], [112, 12, 18]]
  const mana = [[142, 208, 255], [46, 122, 232], [18, 50, 140]]
  const mount = [[246, 190, 118], [194, 118, 52], [94, 50, 22]]
  const cast = [[255, 232, 142], [240, 146, 36], [138, 58, 10]]
  const plain = [[255, 255, 255], [214, 214, 214], [118, 118, 118]]

  return [
    { at: [4, 4], size: window, draw: border(...window, 28, { corner: 58, line: 4, period: [136, 136], inside: beaten([136, 136]) }) },
    { at: [268, 4], size: [192, 192], draw: border(192, 192, 24, { corner: 54, period: [80, 80], inside: (x, y, d) => (d < 14 ? [0, 0, 0, 170 * (1 - d / 14) ** 1.4] : null) }) },
    { at: [468, 4], size: [192, 192], draw: ring(192, 192, 22, true) },
    { at: [668, 4], size: [160, 160], draw: slot(160, 160) },
    { at: [836, 4], size: [160, 160], draw: ring(160, 160, 18, false) },
    { at: [4, 268], size: [160, 80], draw: title(160, 80) },
    { at: [172, 268], size: [64, 64], draw: chosen(64, 64) },
    { at: [244, 268], size: [64, 64], draw: small(64, 64, 8, true) },
    { at: [316, 268], size: [64, 64], draw: small(64, 64, 8, false) },
    { at: [388, 268], size: [64, 44], draw: key(64, 44) },
    { at: [460, 268], size: [128, 56], draw: track(128, 56, 24, 8) },
    ...[life, foe, mana, mount, cast, plain].map((colors, index) => ({
      at: [596 + (index % 4) * 104, 268 + Math.floor(index / 4) * 48],
      size: [96, 40],
      draw: liquid(96, 40, 15, colors),
    })),
    // Over the heads: the frame, and a piece of light for any colour.
    { at: [4, 356], size: [336, 56], draw: headBar(336, 56) },
    { at: [348, 356], size: [32, 40], draw: gloss(32, 40) },
    // White, for what has one colour only.
    { at: [388, 356], size: [16, 16], draw: () => [255, 255, 255, 255] },
  ]

  function headBar(w, h) {
    const shape = pointed(w, h, 26)
    const height = (x, y) => ridge(shape(x, y), 1.5, 9, 4)
    return (x, y) => {
      const d = shape(x, y)
      if (d <= 0) return null
      const isTip = Math.min(x, w - x) < 26
      if (d < 9) {
        const shade = forged(isTip ? edge : iron, height, x, y, [w, h], 37)
        return [...shade.map((tone) => tone * (d < 2.4 ? 0.2 : d > 7.6 ? 0.4 : 0.9)), 255]
      }
      return [...ground.map((tone) => tone * 0.7), 240]
    }
  }

  function gloss(w, h) {
    return (_, y) => {
      const down = y / h
      const tone = down < 0.3 ? mix(255, 226, down / 0.3) : mix(226, 128, smooth(0.35, 1, down))
      return [tone, tone, tone, 255]
    }
  }
}

function blendRamp(a, b, t) {
  return a.map((color, index) => blend(color, b[index], t))
}

/** Each point is the middle of nine. */
export function draw(canvas, metal) {
  const context = canvas.getContext('2d')
  const picture = context.createImageData(WIDE, TALL)
  const TIMES = 3
  for (const { at, size, draw } of pieces(metal)) {
    for (let y = 0; y < size[1]; y++) {
      for (let x = 0; x < size[0]; x++) {
        const sum = [0, 0, 0, 0]
        for (let j = 0; j < TIMES; j++) {
          for (let i = 0; i < TIMES; i++) {
            const color = draw(x + (i + 0.5) / TIMES, y + (j + 0.5) / TIMES)
            if (!color) continue
            const alpha = clamp(color[3], 0, 255)
            for (let channel = 0; channel < 3; channel++) sum[channel] += clamp(color[channel], 0, 255) * alpha
            sum[3] += alpha
          }
        }
        const index = ((at[1] + y) * WIDE + at[0] + x) * 4
        for (let channel = 0; channel < 3; channel++) picture.data[index + channel] = sum[3] ? sum[channel] / sum[3] : 0
        picture.data[index + 3] = sum[3] / (TIMES * TIMES)
      }
    }
  }
  context.putImageData(picture, 0, 0)
}
