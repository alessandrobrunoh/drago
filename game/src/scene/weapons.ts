/**
 * The six weapons, in the space of the hand that holds them: `+y` goes from the
 * hand to the point. Sabre, flamberge and rod start from the pack, the bows and
 * the crook are made here, because the pack has none.
 */

import {
  BoxGeometry,
  CatmullRomCurve3,
  CylinderGeometry,
  ExtrudeGeometry,
  IcosahedronGeometry,
  Matrix4,
  Quaternion,
  Shape as Outline,
  TorusGeometry,
  TubeGeometry,
  Vector3,
  type BufferGeometry,
} from 'three'
import type { WeaponKind } from '../protocol'
import type { Hold } from './clips'
import type { Models } from './models'
import { cell, plain, type Dye, type Paint } from './paint'

export interface Piece {
  geometry: BufferGeometry
  matrix: Matrix4
  paint: Paint
}

const WOOD = 0x6b4630
const PALE_WOOD = 0xc9a878
const STRING = 0xe8dcc0
const GOLD = 0xd9a441

const NONE = new Quaternion()
const X = new Vector3(1, 0, 0)
const Y = new Vector3(0, 1, 0)
const Z = new Vector3(0, 0, 1)

/** How the weapon turns in the hand: at rest, and when it is used. */
export const GRIPS: Record<Hold, { rest: Quaternion; use: Quaternion }> = {
  blade: { rest: NONE, use: NONE },
  great: { rest: NONE, use: NONE },
  // Upright beside the body, and not pointed forward like a spear.
  staff: { rest: new Quaternion().setFromAxisAngle(Z, Math.PI / 2), use: NONE },
  bow: {
    // Along the hip, with the string up.
    rest: new Quaternion().setFromAxisAngle(Y, -Math.PI / 2),
    // Undoes the turn of the left hand while it aims: read from the clip.
    use: new Quaternion(0.703, 0.078, 0.078, 0.703).normalize(),
  },
}

export const holdOf = (weapon: WeaponKind, hasShield: boolean): Hold => {
  if (weapon === 'recurve' || weapon === 'longbow') return 'bow'
  if (weapon === 'crook' || weapon === 'rod') return 'staff'
  return weapon === 'flamberge' && !hasShield ? 'great' : 'blade'
}

export function forge(kind: WeaponKind, rune: number, models: Models): Piece[] {
  switch (kind) {
    case 'sabre':
      return sabre(rune, models)
    case 'flamberge':
      return flamberge(rune, models)
    case 'recurve':
      return bow(RECURVE, 0.045, rune)
    case 'longbow':
      return bow(LONGBOW, 0.04, rune)
    case 'crook':
      return crook(rune)
    case 'rod':
      return rod(rune, models)
  }
}

const piece = (geometry: BufferGeometry, paint: Paint, matrix = new Matrix4()): Piece => ({ geometry, matrix, paint })

const at = (x: number, y: number, z: number) => new Matrix4().makeTranslation(x, y, z)

/** A weapon of a character, as the file puts it in the hand. */
function fromPack(models: Models, body: 'knight' | 'mage' | 'rogue', name: string, dyes: [number, Dye][], change: Matrix4): Piece {
  const { meshes, palette } = models.bodies[body]
  const mesh = meshes.get(name)
  if (!mesh) throw new Error(`The ${body} has no ${name}`)
  mesh.updateMatrix()
  return {
    geometry: mesh.geometry,
    matrix: change.multiply(mesh.matrix),
    paint: { palette, base: { color: 0xffffff }, dyes: new Map(dyes) },
  }
}

/** A curved blade, all of the colour of the rune. */
const sabre = (rune: number, models: Models): Piece[] => [
  fromPack(models, 'rogue', 'Knife', [[cell(3, 1), { color: rune, glow: 0.45 }]], new Matrix4().makeScale(1.35, 1.55, 1.2)),
]

/** Long and steel in the middle, with a wavy edge of the colour of the rune. */
function flamberge(rune: number, models: Models): Piece[] {
  const steps = 22
  const [from, to] = [0.55, 2.12]
  const thickness = 0.04
  const points: [number, number][] = []
  for (let i = 0; i <= steps; i++) {
    const share = i / steps
    const width = 0.23 * (1 - share ** 6)
    points.push([width + 0.045 * Math.sin(share * 26) * (1 - share), from + (to - from) * share])
  }
  const outline = new Outline()
  outline.moveTo(-points[0]![0], points[0]![1])
  for (const [x, y] of points) outline.lineTo(x, y)
  // The point of the blade and the first corner are already there.
  for (const [x, y] of points.slice(1, -1).reverse()) outline.lineTo(-x, y)
  const edge = new ExtrudeGeometry(outline, { depth: thickness, bevelEnabled: false })
  return [
    fromPack(models, 'knight', '2H_Sword', [[cell(2, 2), { color: rune, glow: 0.8 }]], new Matrix4()),
    piece(edge, plain(rune, 0.6), at(0, 0.03, -thickness / 2)),
  ]
}

const rod = (rune: number, models: Models): Piece[] => [
  // Higher in the hand, or upright it would go into the ground.
  fromPack(models, 'mage', '2H_Staff', [[cell(6, 2), { color: rune, glow: 0.9 }]], at(0, 0.28, 0)),
]

/** A shepherd's staff: the hook closes around a light. */
function crook(rune: number): Piece[] {
  const shaft = [new Vector3(0, -0.6, 0), new Vector3(0, 0.2, 0), new Vector3(0, 1.05, 0)]
  const [radius, turns] = [0.27, 9]
  for (let i = 0; i <= turns; i++) {
    const angle = Math.PI - (i / turns) * Math.PI * 1.45
    shaft.push(new Vector3(radius + radius * Math.cos(angle), 1.3 + radius * Math.sin(angle), 0))
  }
  const ring = new TorusGeometry(0.06, 0.025, 5, 10)
  const lying = new Matrix4().makeRotationX(Math.PI / 2)
  return [
    piece(new TubeGeometry(new CatmullRomCurve3(shaft), 36, 0.045, 6), plain(PALE_WOOD)),
    piece(ring, plain(GOLD), at(0, 0.95, 0).multiply(lying)),
    piece(ring, plain(GOLD), at(0, 0.35, 0).multiply(lying)),
    piece(new IcosahedronGeometry(0.13, 1), plain(rune, 1), at(radius, 1.3, 0)),
  ]
}

/** Half of a bow, from the grip to the tip: up, and towards who shoots. */
type Limb = readonly (readonly [up: number, back: number])[]
/** Short, with the tips that turn forward. */
const RECURVE: Limb = [[0, 0], [0.16, -0.02], [0.36, 0.1], [0.54, 0.24], [0.64, 0.24], [0.72, 0.12]]
/** Nearly as tall as who holds it, in a single curve. */
const LONGBOW: Limb = [[0, 0], [0.3, 0.03], [0.6, 0.11], [0.85, 0.23], [1.02, 0.36]]

function bow(limb: Limb, radius: number, rune: number): Piece[] {
  const curve = (shift: number, reach: number) => {
    const half = limb.filter(([up]) => up <= reach)
    const down = half.slice(1).reverse().map(([up, back]) => new Vector3(0, -up, shift - back))
    return new CatmullRomCurve3([...down, ...half.map(([up, back]) => new Vector3(0, up, shift - back))])
  }
  const farthest = Math.max(...limb.map(([, back]) => back))
  const nock = limb.findLast(([, back]) => back === farthest)![0]
  return [
    piece(new TubeGeometry(curve(0, Infinity), 28, radius, 6), plain(WOOD)),
    // The rune runs along the face that the enemy sees.
    piece(new TubeGeometry(curve(radius * 0.7, 0.9), 24, radius * 0.6, 5), plain(rune, 0.8)),
    piece(new CylinderGeometry(radius * 1.35, radius * 1.35, 0.2, 7), plain(GOLD)),
    piece(new BoxGeometry(0.014, nock * 2, 0.014), plain(STRING, 0.2), at(0, 0, -farthest)),
  ]
}

/** The stone on the shield, in the space of the shield. */
export const shieldRune = (rune: number): Piece =>
  piece(new CylinderGeometry(0.13, 0.15, 0.08, 6), plain(rune, 0.7), at(0, 0, 0.17).multiply(new Matrix4().makeRotationAxis(X, Math.PI / 2)))
