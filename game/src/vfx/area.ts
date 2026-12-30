/**
 * The shapes on the ground, as the shaders and the particles need them. The
 * points are `along` the direction of the spell and `aside` of it.
 */

import type { Point, Shape } from '../protocol'

/** The kinds in the shaders: see `SHAPES` in `glsl.ts`. */
export const KIND = { circle: 0, cone: 1, line: 2, wall: 3 } as const

/**
 * A shape in three numbers. A circle has its radius in `a`; a cone its length
 * and half its angle in radians; a line its length and half its width; a wall
 * its half sizes, along the direction and across it.
 */
export interface Area {
  kind: number
  a: number
  b: number
}

export const emptyArea = (): Area => ({ kind: KIND.circle, a: 0, b: 0 })

/** False for `unit`, which has no place on the ground. */
export function areaOf(shape: Shape, out: Area): boolean {
  switch (shape.kind) {
    case 'unit':
      return false
    case 'circle':
      return set(out, KIND.circle, shape.radius, 0)
    case 'cone':
      return set(out, KIND.cone, shape.length, (shape.angle * Math.PI) / 360)
    case 'line':
      return set(out, KIND.line, shape.length, shape.width / 2)
    case 'wall':
      return set(out, KIND.wall, shape.width / 2, shape.length / 2)
  }
}

function set(out: Area, kind: number, a: number, b: number): true {
  out.kind = kind
  out.a = a
  out.b = b
  return true
}

/** Square tiles, to know how many particles fill it. */
export function sizeOf({ kind, a, b }: Area): number {
  if (kind === KIND.circle) return Math.PI * a * a
  if (kind === KIND.cone) return a * a * b
  return kind === KIND.line ? a * b * 2 : a * b * 4
}

/** Tiles from the origin to the farthest point. */
export function reachOf({ kind, a, b }: Area): number {
  return kind === KIND.circle || kind === KIND.cone ? a : Math.hypot(a, b)
}

/** `[along, aside]` of the middle, where a single column or light goes. */
export function middleOf({ kind, a }: Area, out: Point): Point {
  out[0] = kind === KIND.line ? a / 2 : kind === KIND.cone ? a * 0.6 : 0
  out[1] = 0
  return out
}

/** The point for two numbers from 0 to 1, spread evenly over the shape. */
export function pointIn({ kind, a, b }: Area, u: number, v: number, out: Point): Point {
  if (kind === KIND.circle || kind === KIND.cone) {
    // The root, or they would gather in the middle.
    const away = Math.sqrt(u) * a
    const angle = kind === KIND.circle ? v * Math.PI * 2 : (v * 2 - 1) * b
    out[0] = Math.cos(angle) * away
    out[1] = Math.sin(angle) * away
  } else {
    out[0] = kind === KIND.line ? u * a : (u * 2 - 1) * a
    out[1] = (v * 2 - 1) * b
  }
  return out
}

/** The point of the border for a number from 0 to 1, that goes all around it. */
export function pointOn({ kind, a, b }: Area, t: number, out: Point): Point {
  if (kind === KIND.circle) {
    out[0] = Math.cos(t * Math.PI * 2) * a
    out[1] = Math.sin(t * Math.PI * 2) * a
    return out
  }
  if (kind === KIND.cone) {
    const arc = 2 * a * b
    const way = t * (2 * a + arc)
    const isArc = way >= a && way <= a + arc
    const angle = isArc ? ((way - a) / arc) * 2 * b - b : way < a ? -b : b
    const away = isArc ? a : way < a ? way : 2 * a + arc - way
    out[0] = Math.cos(angle) * away
    out[1] = Math.sin(angle) * away
    return out
  }
  const start = kind === KIND.line ? 0 : -a
  const long = kind === KIND.line ? a : 2 * a
  const wide = 2 * b
  let way = t * 2 * (long + wide)
  if (way < long) return put(out, start + way, -b)
  way -= long
  if (way < wide) return put(out, start + long, way - b)
  way -= wide
  if (way < long) return put(out, start + long - way, b)
  return put(out, start, b - Math.min(wide, way - long))
}

function put(out: Point, along: number, aside: number): Point {
  out[0] = along
  out[1] = aside
  return out
}
