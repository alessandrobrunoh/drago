/** Memory that is taken once, at the start of a battle, and used again. */

/**
 * Objects made in advance. The ones in use are always the first `count`, so a
 * loop on them never skips a hole.
 */
export class Pool<T> {
  count = 0
  private readonly items: T[]

  constructor(size: number, make: () => T) {
    this.items = Array.from({ length: size }, make)
  }

  get isFull(): boolean {
    return this.count === this.items.length
  }

  at(index: number): T {
    return this.items[index]!
  }

  /** One to fill in, with what its last user left in it. `null` when full. */
  take(): T | null {
    return this.isFull ? null : this.items[this.count++]!
  }

  /**
   * Gives one back. The last in use takes its place: a loop that releases must
   * go from the end.
   */
  release(index: number): void {
    if (index < 0 || index >= this.count) return
    this.count -= 1
    const last = this.items[this.count]!
    this.items[this.count] = this.items[index]!
    this.items[index] = last
  }
}

/**
 * Places in a buffer that starts over when it ends: the oldest is lost. Each
 * writing has a serial number, which tells later whether it is still there.
 */
export class Ring {
  /** The serial number of the next one. */
  next = 0

  constructor(readonly size: number) {}

  take(): number {
    return this.next++
  }

  slot(serial: number): number {
    return serial % this.size
  }

  holds(serial: number): boolean {
    return serial >= 0 && serial < this.next && this.next - serial <= this.size
  }
}
