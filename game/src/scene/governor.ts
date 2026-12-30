/** Lowers the pixel ratio while the frames are late, and raises it again. */

/** Frames of each measure. */
const FRAMES = 45
const LATE = 1 / 52
const GOOD = 1 / 58
const LEAST = 0.75
/** Good measures in a row before trying a sharper picture. */
const PATIENCE = 12
/** Measures after a raise within which being late means that it was too much. */
const TRIAL = 4
/** A pause of the page is not a slow frame. */
const PAUSE = 0.25

export class Governor {
  ratio: number
  /** Late even at the lowest ratio: something else must go. */
  isExhausted = false
  private ceiling: number
  private count = 0
  private time = 0
  private calm = 0
  private sinceRaise = Infinity

  constructor(most: number) {
    this.ratio = this.ceiling = most
  }

  /** Whether the ratio has changed with this frame. */
  sample(delta: number): boolean {
    if (delta > PAUSE) return false
    this.time += delta
    this.count += 1
    if (this.count < FRAMES) return false
    const mean = this.time / this.count
    this.time = this.count = 0
    this.sinceRaise += 1

    const before = this.ratio
    if (mean > LATE) {
      this.calm = 0
      if (this.ratio <= LEAST) this.isExhausted = true
      this.ratio = Math.max(LEAST, this.ratio * 0.85)
      if (this.sinceRaise <= TRIAL) this.ceiling = this.ratio
    } else if (mean < GOOD && this.ratio < this.ceiling) {
      this.calm += 1
      if (this.calm >= PATIENCE) {
        this.calm = 0
        this.sinceRaise = 0
        this.ratio = Math.min(this.ceiling, this.ratio * 1.12)
      }
    }
    return this.ratio !== before
  }
}
