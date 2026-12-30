import { describe, expect, it } from 'vitest'
import { choiceFrom, roleFor, weaponOptions } from './choices'
import { clockText, secondsText, sortScores } from './format'

describe('time text', () => {
  it('formats the battle clock in whole seconds', () => {
    expect(clockText(65.9)).toBe('1:05')
    expect(clockText(-1)).toBe('0:00')
  })

  it('rounds time remaining up without displaying a premature zero', () => {
    expect(secondsText(0.01)).toBe('0,1 s')
    expect(secondsText(5)).toBe('5 s')
  })
})

describe('battle choices', () => {
  it('selects only the weapons for the chosen role', () => {
    expect(weaponOptions(roleFor('fire', 'melee'))).toEqual(['sabre', 'flamberge'])
    expect(weaponOptions(roleFor('fire', 'ranged'))).toEqual(['recurve', 'longbow', 'rod'])
    expect(weaponOptions(roleFor('stone', 'ranged'))).toEqual(['flamberge', 'crook'])
    expect(weaponOptions(roleFor('holy', 'melee'))).toEqual(['crook', 'rod'])
    expect(weaponOptions(roleFor('arcane', 'melee'))).toEqual(['crook', 'rod', 'longbow'])
  })

  it('keeps valid selections and repairs invalid saved values', () => {
    const saved = { role: 'support', weapon: 'longbow', size: 10 }
    expect(choiceFrom(saved)).toEqual(saved)
    expect(choiceFrom({ role: 'tank', weapon: 'rod', size: 8 })).toEqual({ role: 'tank', weapon: 'flamberge', size: 20 })
    expect(choiceFrom({ role: 'constructor' })).toEqual(choiceFrom(null))
  })
})

describe('sorting results', () => {
  it('sorts in both directions, breaks ties by fighter id and keeps the original order', () => {
    const scores = [2, 1, 0].map((id) => ({ id, kills: id === 1 ? 2 : 1, damage: 0, deaths: 0, healing: 0, shielding: 0 }))
    expect(sortScores(scores, 'kills', false).map(({ id }) => id)).toEqual([1, 0, 2])
    expect(sortScores(scores, 'kills', true).map(({ id }) => id)).toEqual([0, 2, 1])
    expect(scores.map(({ id }) => id)).toEqual([2, 1, 0])
  })
})
