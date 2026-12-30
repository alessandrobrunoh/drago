/**
 * What each fighter looks like: the role gives the body, the rune the colour of
 * weapon and accents, the side the cloth.
 */

import { Bone, Matrix4, Skeleton, SkinnedMesh, Sphere, TorusGeometry, Vector3, type BufferGeometry } from 'three'
import { RUNE_COLORS } from '../contracts'
import type { FighterInfo, RuneKey, Side } from '../protocol'
import type { Hold } from './clips'
import { MATERIALS } from './materials'
import { BONES, type BodyKind, type Models } from './models'
import { cell, plain, type Dye } from './paint'
import { Shape } from './shape'
import { forge, holdOf, shieldRune, type Piece } from './weapons'

/** Tiles for each unit of the models, which are a little over two units tall. */
const SCALE = 0.78
/** Tanks are larger, to be found in the crowd. */
const TANK = 1.12

/** Darker than the rings: large surfaces must not cover the warnings. */
const CLOTHS: Record<Side, number> = { 0: 0x2f78c4, 1: 0xbf3535 }

/** Robe, hat and trimmings of who casts, by rune. */
const ROBES: Record<RuneKey, { robe: number; hat: number; hair: number | null }> = {
  fire: { robe: 0x6e2f22, hat: 0x55241d, hair: null },
  stone: { robe: 0x6f5a45, hat: 0x54432f, hair: null },
  holy: { robe: 0xf3ead2, hat: 0xf3ead2, hair: 0xe3cf9a },
  arcane: { robe: 0x3b2465, hat: 0x2a184c, hair: null },
}
const ASH = 0x3d3733

export interface Look {
  key: string
  body: BodyKind
  hold: Hold
  hand: 'l' | 'r'
  shield: 'none' | 'hand' | 'back'
  hasHalo: boolean
  hasGlyphs: boolean
  scale: number
  /** Top of the head, in tiles. */
  height: number
}

function bodyOf({ role, weapon }: FighterInfo): BodyKind {
  if (role === 'tank') return 'knight'
  if (role === 'melee') return 'barbarian'
  if (role === 'ranged') return weapon === 'rod' || weapon === 'crook' ? 'mage' : 'rogue'
  return 'mage'
}

export function lookOf(fighter: FighterInfo): Look {
  const { role, rune, weapon, side } = fighter
  const body = bodyOf(fighter)
  const isBow = holdOf(weapon, false) === 'bow'
  // Who shoots needs both hands: the shield goes on the back.
  const shield = role !== 'tank' ? 'none' : isBow ? 'back' : 'hand'
  const scale = SCALE * (role === 'tank' ? TANK : 1)
  const hasHat = body === 'mage' && rune !== 'holy'
  return {
    key: [body, weapon, rune, side, shield].join(),
    body,
    hold: holdOf(weapon, shield === 'hand'),
    hand: isBow ? 'l' : 'r',
    shield,
    hasHalo: rune === 'holy',
    hasGlyphs: rune === 'arcane',
    scale,
    height: scale * (hasHat ? 2.75 : 2.4),
  }
}

/** Colours that change on each body. The cells are those of its palette. */
function dyesOf(body: BodyKind, rune: RuneKey, side: Side): Map<number, Dye> {
  const cloth: Dye = { color: CLOTHS[side] }
  const accent: Dye = { color: RUNE_COLORS[rune], glow: 0.25 }
  const { robe, hat, hair } = ROBES[rune]
  switch (body) {
    case 'knight':
      return new Map([[cell(0, 1), cloth]])
    case 'barbarian':
      return new Map([[cell(0, 1), cloth], [cell(1, 1), cloth], [cell(6, 0), accent]])
    case 'rogue':
      return new Map([[cell(1, 1), cloth], [cell(0, 1), { color: ASH }], [cell(5, 2), accent]])
    case 'mage': {
      const dyes = new Map<number, Dye>([
        [cell(0, 1), { color: robe }],
        [cell(1, 1), { color: hat }],
        [cell(2, 1), cloth],
        [cell(4, 0), accent],
        [cell(5, 0), accent],
      ])
      if (hair !== null) dyes.set(cell(1, 0), { color: hair })
      return dyes
    }
  }
}

const SKINS: Record<BodyKind, readonly string[]> = {
  knight: ['Knight_ArmLeft', 'Knight_ArmRight', 'Knight_Body', 'Knight_Head', 'Knight_LegLeft', 'Knight_LegRight'],
  barbarian: ['Barbarian_ArmLeft', 'Barbarian_ArmRight', 'Barbarian_Body', 'Barbarian_Head', 'Barbarian_LegLeft', 'Barbarian_LegRight'],
  mage: ['Mage_ArmLeft', 'Mage_ArmRight', 'Mage_Body', 'Mage_Head', 'Mage_LegLeft', 'Mage_LegRight'],
  rogue: ['Rogue_ArmLeft', 'Rogue_ArmRight', 'Rogue_Body', 'Rogue_Head_Hooded', 'Rogue_LegLeft', 'Rogue_LegRight'],
}

const HEAD = BONES.indexOf('head')
const CHEST = BONES.indexOf('chest')
/** The weapon has a bone of its own, after all the others, to turn in the hand. */
const GRIP = BONES.length
const slotOf = (hand: 'l' | 'r') => BONES.indexOf(`handslot.${hand}`)

/** Everything a fighter wears and holds, in one geometry: one call to draw it. */
export function geometryOf(fighter: FighterInfo, look: Look, models: Models): BufferGeometry {
  const made = models.made.get(look.key)
  if (made) return made

  const { side, rune, weapon } = fighter
  const { meshes, palette, joints } = models.bodies[look.body]
  const color = RUNE_COLORS[rune]
  const paint = { palette, base: { color: 0xffffff }, dyes: dyesOf(look.body, rune, side) }
  const shape = new Shape()
  /** From a bone to the model, in the pose in which the skin was tied. */
  const from = (bone: number) => models.bones[bone]!.inverse.clone().invert()
  const mesh = (name: string) => {
    const found = meshes.get(name)
    if (!found) throw new Error(`The ${look.body} has no ${name}`)
    found.updateMatrix()
    return found
  }
  const wear = (name: string, bone: number, dyes = paint.dyes) => {
    const { geometry, matrix } = mesh(name)
    shape.rigid(geometry, from(bone).multiply(matrix), { ...paint, dyes }, bone)
  }
  const add = ({ geometry, matrix, paint }: Piece, bone: number, tied = bone) =>
    shape.rigid(geometry, from(tied).multiply(matrix), paint, bone)

  for (const name of SKINS[look.body]) shape.skinned(mesh(name).geometry, paint, joints)

  const cloth: Dye = { color: CLOTHS[side] }
  if (look.body === 'knight') {
    wear('Knight_Helmet', HEAD)
    wear('Knight_Cape', CHEST)
  } else if (look.body === 'barbarian') {
    wear('Barbarian_Hat', HEAD)
    // Its fur is also on the body: only the cape takes the colour of the side.
    wear('Barbarian_Cape', CHEST, new Map([[cell(7, 0), cloth]]))
  } else if (look.body === 'mage') {
    // Without a hat the halo can be seen, and tells the healer from the others.
    if (rune !== 'holy') wear('Mage_Hat', HEAD)
    wear('Mage_Cape', CHEST)
  } else {
    wear('Rogue_Cape', CHEST)
  }

  if (look.hasHalo) {
    const lying = new Matrix4().makeRotationX(Math.PI / 2 - 0.12)
    add({
      geometry: new TorusGeometry(0.4, 0.045, 6, 28),
      matrix: new Matrix4().makeTranslation(0, 1.2, -0.05).multiply(lying),
      paint: plain(color, 1),
    }, HEAD)
  }

  if (look.shield !== 'none') {
    const inHand = look.shield === 'hand'
    const bone = inHand ? slotOf('l') : CHEST
    const { geometry, matrix } = shieldOf(models)
    const place = inHand ? matrix.clone() : new Matrix4().makeRotationY(Math.PI).setPosition(0, 0.02, -0.46)
    const boards = new Map([[cell(5, 1), cloth]])
    add({ geometry, matrix: place, paint: { palette: models.bodies.knight.palette, base: cloth, dyes: boards } }, bone)
    const stone = shieldRune(color)
    add({ ...stone, matrix: place.clone().multiply(stone.matrix) }, bone)
  }

  if (look.hold === 'bow' && look.shield !== 'back') {
    const tilt = new Matrix4().makeRotationZ(0.45).setPosition(0.08, 0.02, -0.45)
    const feathers = new Map<number, Dye>([[cell(1, 2), { color, glow: 0.4 }]])
    add({ geometry: models.quiver.geometry, matrix: tilt, paint: { ...plain(0xffffff), palette: models.bodies.rogue.palette, dyes: feathers } }, CHEST)
  }

  for (const part of forge(weapon, color, models)) add(part, GRIP, slotOf(look.hand))

  const geometry = shape.build(true)
  models.made.set(look.key, geometry)
  return geometry
}

function shieldOf(models: Models) {
  const shield = models.bodies.knight.meshes.get('Rectangle_Shield')
  if (!shield) throw new Error('The knight has no shield')
  shield.updateMatrix()
  return shield
}

export interface Figure {
  mesh: SkinnedMesh
  /** The bone from which all the others hang. It goes beside the mesh. */
  root: Bone
  grip: Bone
  /** The bone of the hand that holds the weapon. */
  hand: Bone
}

/** A skeleton of its own, with the shared geometry on it. */
export function dress(look: Look, geometry: BufferGeometry, models: Models): Figure {
  const bones = models.bones.map(({ name, position, quaternion }) => {
    const bone = new Bone()
    bone.name = name
    bone.position.copy(position)
    bone.quaternion.copy(quaternion)
    return bone
  })
  models.bones.forEach(({ parent }, at) => bones[parent]?.add(bones[at]!))
  const slot = slotOf(look.hand)
  const hand = bones[slot]!
  const grip = new Bone()
  grip.name = 'grip'
  hand.add(grip)

  const inverses = models.bones.map(({ inverse }) => inverse)
  const mesh = new SkinnedMesh(geometry, MATERIALS.living)
  mesh.bind(new Skeleton([...bones, grip], [...inverses, inverses[slot]!]), new Matrix4())
  mesh.castShadow = true
  mesh.receiveShadow = true
  // Given, or it would be measured on every vertex. Large enough for a fall.
  mesh.boundingSphere = new Sphere(new Vector3(0, 1, 0), 2.6)
  return { mesh, root: bones[0]!, grip, hand }
}
