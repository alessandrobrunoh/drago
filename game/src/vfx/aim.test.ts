import { describe, expect, it } from 'vitest'
import type { Point, Shape, Targeting } from '../protocol'
import { emptyAim, placeAim } from './aim'

const HERE: Point = [10, 10]
const FACING: Point = [0, 1]

const aim = (key: string, targeting: Targeting, range: number, shape: Shape, at: Point, second: Point | null = null) =>
  placeAim({ key, targeting, range, shape }, HERE, FACING, at, second, emptyAim())

const circle: Shape = { kind: 'circle', radius: 2 }

describe('placeAim', () => {
  it('brings a far point back to the range', () => {
    expect(aim('runic_grip', 'ground', 7, circle, [30, 10])).toEqual({ x: 17, z: 10, dirX: 1, dirZ: 0 })
  })

  it('leaves a near point where it is', () => {
    expect(aim('runic_grip', 'ground', 7, circle, [13, 10])).toMatchObject({ x: 13, z: 10 })
  })

  it('turns towards the second point', () => {
    const line: Shape = { kind: 'line', length: 7, width: 3 }
    expect(aim('runic_cataclysm', 'twoPoints', 5, line, [12, 10], [12, 4])).toEqual({ x: 12, z: 10, dirX: 0, dirZ: -1 })
  })

  it('starts a line and a fan from the caster', () => {
    const fan: Shape = { kind: 'cone', length: 6, angle: 60 }
    expect(aim('runic_fan', 'direction', 6, fan, [30, 10])).toMatchObject({ x: 10, z: 10 })
    expect(aim('runic_dance', 'direction', 3, { kind: 'line', length: 3, width: 1 }, [30, 10])).toMatchObject({ x: 10 })
  })

  it('puts the blow of a jump where it lands', () => {
    expect(aim('runic_leap', 'direction', 5, circle, [30, 10])).toMatchObject({ x: 15, z: 10 })
  })

  it('keeps the blow of a jump back where it began, the way one looks', () => {
    expect(aim('runic_backflip', 'direction', 4, circle, [30, 10])).toEqual({ x: 10, z: 10, dirX: 0, dirZ: 1 })
  })

  it('puts the barrier one tile ahead', () => {
    expect(aim('runic_barrier', 'direction', 0, { kind: 'wall', length: 6, width: 0.5 }, [30, 10])).toMatchObject({ x: 11 })
  })

  it('looks ahead with the mouse on the caster', () => {
    expect(aim('runic_slice', 'direction', 0, circle, HERE)).toMatchObject({ dirX: 0, dirZ: 1 })
  })
})
