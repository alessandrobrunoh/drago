import { describe, expect, it } from 'vitest'
import { Pool, Ring } from './pool'

describe('Pool', () => {
  it('gives no more than it has', () => {
    const pool = new Pool(2, () => ({ id: 0 }))
    expect(pool.take()).not.toBeNull()
    expect(pool.isFull).toBe(false)
    expect(pool.take()).not.toBeNull()
    expect(pool.isFull).toBe(true)
    expect(pool.take()).toBeNull()
  })

  it('keeps those in use together and never loses an object', () => {
    const pool = new Pool(3, () => ({ id: 0 }))
    const made = new Set<object>()
    for (let id = 1; id <= 3; id++) {
      const item = pool.take()!
      item.id = id
      made.add(item)
    }
    pool.release(0)
    expect([pool.at(0).id, pool.at(1).id]).toEqual([3, 2])
    expect(made.has(pool.take()!)).toBe(true)
    expect(new Set([pool.at(0), pool.at(1), pool.at(2)]).size).toBe(3)
  })

  it('ignores what is not in use', () => {
    const pool = new Pool(2, () => ({ id: 0 }))
    pool.take()
    pool.release(1)
    pool.release(-1)
    expect(pool.count).toBe(1)
  })
})

describe('Ring', () => {
  it('starts over and forgets the oldest', () => {
    const ring = new Ring(3)
    const first = ring.take()
    for (let i = 0; i < 2; i++) ring.take()
    expect(ring.holds(first)).toBe(true)
    const fourth = ring.take()
    expect(ring.slot(fourth)).toBe(ring.slot(first))
    expect(ring.holds(first)).toBe(false)
    expect(ring.holds(fourth)).toBe(true)
  })

  it('does not hold what was never written', () => {
    expect(new Ring(3).holds(0)).toBe(false)
  })
})
