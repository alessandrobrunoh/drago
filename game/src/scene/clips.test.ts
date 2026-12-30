import { describe, expect, it } from 'vitest'
import { attackOf, castOf, paceOf, stepOf } from './clips'

describe('stepOf', () => {
  it('goes from standing to dashing with the speed', () => {
    expect(stepOf('blade', 0.1, 1, 0)).toBe('Idle')
    expect(stepOf('great', 0.1, 1, 0)).toBe('2H_Melee_Idle')
    expect(stepOf('blade', 1.2, 1, 0)).toBe('Walking_A')
    expect(stepOf('blade', 4, 1, 0)).toBe('Running_A')
    expect(stepOf('blade', 14, 1, 0)).toBe('Dodge_Forward')
  })

  it('follows the direction from where one looks', () => {
    expect(stepOf('bow', 4, -1, 0)).toBe('Walking_Backwards')
    expect(stepOf('bow', 4, 0, 1)).toBe('Running_Strafe_Left')
    expect(stepOf('bow', 4, 0, -1)).toBe('Running_Strafe_Right')
  })
})

describe('castOf', () => {
  it('raises the shield only where there is one', () => {
    expect(castOf('blade', 'caster', true).clip).toBe('Block')
    expect(castOf('staff', 'caster', false).clip).toBe('Spellcast_Raise')
  })

  it('changes with the weapon', () => {
    expect(castOf('bow', 'direction', false).clip).toBe('2H_Ranged_Shoot')
    expect(castOf('great', 'ground', false).clip).toBe('2H_Melee_Attack_Chop')
    expect(castOf('staff', 'enemy', false).clip).toBe('Spellcast_Shoot')
  })
})

it('alternates the blows of the blades', () => {
  expect(attackOf('blade', 0).clip).not.toBe(attackOf('blade', 1).clip)
})

it('keeps the pace of the legs within reason', () => {
  expect(paceOf('Running_A', 100)).toBe(1.8)
  expect(paceOf('Running_A', 2.8)).toBeCloseTo(1)
  expect(paceOf('Idle', 100)).toBe(1)
})
