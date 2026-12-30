import { describe, expect, it } from 'vitest'
import type { Point, Shape } from '../protocol'
import { areaOf, emptyArea, KIND, pointIn, pointOn, sizeOf, type Area } from './area'

const area = (shape: Shape): Area => {
  const out = emptyArea()
  expect(areaOf(shape, out)).toBe(true)
  return out
}

const SHAPES: Shape[] = [
  { kind: 'circle', radius: 3 },
  { kind: 'cone', length: 5, angle: 120 },
  { kind: 'line', length: 7, width: 3 },
  { kind: 'wall', length: 6, width: 0.5 },
]

/** Tiles by which a point is out of the shape, written apart from the code. */
function outside(shape: Shape, [along, aside]: Point): number {
  const away = Math.hypot(along, aside)
  switch (shape.kind) {
    case 'unit':
      return Infinity
    case 'circle':
      return away - shape.radius
    case 'cone': {
      const angle = (Math.abs(Math.atan2(aside, along)) * 180) / Math.PI
      return Math.max(away - shape.length, away < 1e-6 ? 0 : angle - shape.angle / 2)
    }
    case 'line':
      return Math.max(-along, along - shape.length, Math.abs(aside) - shape.width / 2)
    case 'wall':
      return Math.max(Math.abs(along) - shape.width / 2, Math.abs(aside) - shape.length / 2)
  }
}

describe('areas', () => {
  it('has no area for a single character', () => {
    expect(areaOf({ kind: 'unit' }, emptyArea())).toBe(false)
  })

  it.each(SHAPES)('keeps every point inside a $kind', (shape) => {
    const out: Point = [0, 0]
    for (let u = 0; u <= 1; u += 0.125) {
      for (let v = 0; v <= 1; v += 0.125) {
        expect(outside(shape, pointIn(area(shape), u, v, out))).toBeLessThan(1e-6)
      }
    }
  })

  it.each(SHAPES)('goes around the border of a $kind', (shape) => {
    const out: Point = [0, 0]
    for (let t = 0; t <= 1; t += 0.03125) {
      expect(Math.abs(outside(shape, pointOn(area(shape), t, out)))).toBeLessThan(1e-6)
    }
  })

  it('lays a wall across the direction, on both sides', () => {
    const wall = area({ kind: 'wall', length: 6, width: 0.5 })
    expect(wall).toEqual({ kind: KIND.wall, a: 0.25, b: 3 })
  })

  it('measures the shapes', () => {
    expect(sizeOf(area({ kind: 'line', length: 7, width: 3 }))).toBeCloseTo(21)
    expect(sizeOf(area({ kind: 'wall', length: 6, width: 0.5 }))).toBeCloseTo(3)
    expect(sizeOf(area({ kind: 'cone', length: 2, angle: 360 }))).toBeCloseTo(4 * Math.PI)
  })
})
