/** Which animation to play. Only choices: `animator.ts` plays them. */

import type { Targeting } from '../protocol'

export const CLIPS = [
  'Idle',
  '2H_Melee_Idle',
  'Walking_A',
  'Walking_Backwards',
  'Running_A',
  'Running_Strafe_Left',
  'Running_Strafe_Right',
  'Dodge_Forward',
  '1H_Melee_Attack_Slice_Diagonal',
  '1H_Melee_Attack_Slice_Horizontal',
  '1H_Melee_Attack_Chop',
  '2H_Melee_Attack_Slice',
  '2H_Melee_Attack_Chop',
  '2H_Ranged_Shoot',
  '2H_Ranged_Shooting',
  'Spellcast_Shoot',
  'Spellcast_Raise',
  'Spellcasting',
  'Block',
  'Block_Hit',
  'Hit_A',
  'Hit_B',
  'Cheer',
  'Death_A',
] as const
export type ClipName = (typeof CLIPS)[number]

/** How the weapon is held. */
export type Hold = 'blade' | 'great' | 'bow' | 'staff'

export interface Gesture {
  clip: ClipName
  /** Second of the clip in which the arm is ready: a cast waits there. */
  ready: number
  /** How fast it goes from there on. */
  rate: number
}

const gesture = (clip: ClipName, ready: number, rate: number): Gesture => ({ clip, ready, rate })

// The seconds are read from the movement of the hands in the files.
const DIAGONAL = gesture('1H_Melee_Attack_Slice_Diagonal', 0.35, 1.2)
const HORIZONTAL = gesture('1H_Melee_Attack_Slice_Horizontal', 0.21, 1.2)
const CHOP = gesture('1H_Melee_Attack_Chop', 0.53, 1.2)
const GREAT_SLICE = gesture('2H_Melee_Attack_Slice', 0.3, 1.2)
const GREAT_CHOP = gesture('2H_Melee_Attack_Chop', 0.6, 1.4)
const SHOT = gesture('2H_Ranged_Shoot', 0.28, 1.1)
const THRUST = gesture('Spellcast_Shoot', 0.2, 1.1)
const RAISE = gesture('Spellcast_Raise', 0.8, 1.8)
export const GUARD = gesture('Block', 0.37, 1.2)
export const PARRY = gesture('Block_Hit', 0.05, 1.6)
export const FLINCH = gesture('Hit_A', 0.05, 1.4)
export const STAGGER = gesture('Hit_B', 0.08, 1.2)

const ATTACKS: Record<Hold, readonly [Gesture, Gesture]> = {
  blade: [DIAGONAL, HORIZONTAL],
  great: [GREAT_SLICE, GREAT_CHOP],
  bow: [SHOT, SHOT],
  staff: [THRUST, THRUST],
}

/** `count` alternates two blows, so that they do not look the same. */
export const attackOf = (hold: Hold, count: number): Gesture => ATTACKS[hold][count % 2 ? 1 : 0]

export function castOf(hold: Hold, targeting: Targeting, hasShield: boolean): Gesture {
  if (targeting === 'caster') return hasShield ? GUARD : RAISE
  const isOnGround = targeting === 'ground' || targeting === 'twoPoints'
  if (hold === 'bow') return SHOT
  if (hold === 'staff') return isOnGround || targeting === 'ally' ? RAISE : THRUST
  if (hold === 'great') return isOnGround ? GREAT_CHOP : GREAT_SLICE
  return isOnGround ? CHOP : DIAGONAL
}

/** What the arms repeat during a channel or a long cast. */
export const channelOf = (hold: Hold): ClipName => (hold === 'bow' ? '2H_Ranged_Shooting' : 'Spellcasting')

export const idleOf = (hold: Hold): ClipName => (hold === 'great' ? '2H_Melee_Idle' : 'Idle')

/** Whether the bow stands upright in front, and not along the hip. */
export const isAiming = (clip: ClipName) => clip === '2H_Ranged_Shoot' || clip === '2H_Ranged_Shooting'

/** Tiles in a second. Below the first one stands, above the last one dashes. */
export const STILL = 0.35
const RUN = 2
export const DASH = 9

/**
 * The step of the legs. `along` and `across` are the direction of the movement
 * from where one looks: forward and to its left, both from -1 to 1.
 */
export function stepOf(hold: Hold, speed: number, along: number, across: number): ClipName {
  if (speed < STILL) return idleOf(hold)
  if (speed > DASH) return 'Dodge_Forward'
  if (along < -0.6) return 'Walking_Backwards'
  if (Math.abs(across) > 0.75) return across > 0 ? 'Running_Strafe_Left' : 'Running_Strafe_Right'
  return speed < RUN ? 'Walking_A' : 'Running_A'
}

/** Tiles in a second that a clip covers at its own pace. */
const PACES: Partial<Record<ClipName, number>> = {
  Walking_A: 1.2,
  Walking_Backwards: 1.4,
  Running_A: 2.8,
  Running_Strafe_Left: 2.8,
  Running_Strafe_Right: 2.8,
}

/** How fast to play a step so that the feet do not slide too much. */
export function paceOf(clip: ClipName, speed: number): number {
  const pace = PACES[clip]
  return pace ? Math.min(1.8, Math.max(0.6, speed / pace)) : 1
}
