import { describe, expect, it } from 'vitest'
import { FIELD, FLAG, STRIDE, type FighterInfo, type Side } from '../protocol'
import { pick, placeBetween, turnBetween, type Place } from './motion'

const step = (x: number, y: number, facingX = 0, facingY = 1) => {
  const numbers = new Float32Array(STRIDE)
  numbers[FIELD.x] = x
  numbers[FIELD.y] = y
  numbers[FIELD.facingX] = facingX
  numbers[FIELD.facingY] = facingY
  return numbers
}
const place = (): Place => ({ x: 0, z: 0, yaw: 0 })

describe('placeBetween', () => {
  it('stays between the two steps', () => {
    const out = placeBetween(step(2, 4), step(3, 5, 1, 0), 0, 0.5, place())
    expect(out.x).toBeCloseTo(2.5)
    expect(out.z).toBeCloseTo(4.5)
    expect(out.yaw).toBeCloseTo(Math.PI / 4)
  })

  it('jumps to the end after a blink', () => {
    const out = placeBetween(step(2, 4), step(6, 4), 0, 0.1, place())
    expect(out.x).toBe(6)
  })
})

describe('turnBetween', () => {
  it('takes the shortest way across the back', () => {
    expect(turnBetween(3, -3)).toBeCloseTo(2 * Math.PI - 6)
    expect(turnBetween(-3, 3)).toBeCloseTo(6 - 2 * Math.PI)
  })
})

describe('pick', () => {
  const fighters = [0, 1, 1, 0].map((side, id) => ({ id, side: side as Side }) as FighterInfo)
  const places: Place[] = [0, 1, 2, 3].map((x) => ({ x, z: 0, yaw: 0 }))

  it('finds the nearest of the side', () => {
    const numbers = new Float32Array(4 * STRIDE)
    expect(pick(fighters, places, numbers, 0.4, 0, 1, 5)).toBe(1)
    expect(pick(fighters, places, numbers, 0.4, 0, 0, 5)).toBe(0)
  })

  it('skips the dead and who is too far', () => {
    const numbers = new Float32Array(4 * STRIDE)
    numbers[STRIDE + FIELD.flags] = FLAG.dead | FLAG.moving
    expect(pick(fighters, places, numbers, 0.4, 0, 1, 5)).toBe(2)
    expect(pick(fighters, places, numbers, 0.4, 0, 1, 1)).toBeNull()
  })
})
