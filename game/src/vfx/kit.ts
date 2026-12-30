/** All the layers, with one clock. Ten calls to draw them, whatever happens. */

import { Group, type Texture } from 'three'
import { createAtlas } from './atlas'
import type { Uniforms } from './batch'
import { Bubbles } from './layers/bubbles'
import { Columns } from './layers/columns'
import { Decals } from './layers/decals'
import { Particles } from './layers/particles'
import { Solids } from './layers/solids'
import { Streaks } from './layers/streaks'
import { Warnings } from './layers/warnings'

/** How many of each may be there, from the number of fighters. */
export interface Room {
  fighters: number
  zones: number
  missiles: number
  shots: number
}

export class Kit {
  readonly root = new Group()
  readonly warnings: Warnings
  readonly decals: Decals
  readonly particles: Particles
  readonly solids: Solids
  readonly columns: Columns
  readonly streaks: Streaks
  readonly bubbles: Bubbles
  /**
   * Seconds of the battle. While a step is handled it is the time of the step,
   * while drawing the one between the last two.
   */
  now = 0
  private readonly atlas: Texture
  private readonly clock = { value: 0 }

  constructor({ fighters, zones, missiles, shots }: Room) {
    this.atlas = createAtlas()
    const uniforms: Uniforms = { uNow: this.clock, uAtlas: { value: this.atlas } }
    // A place for everything that can ask for a border: they are never dropped.
    this.warnings = new Warnings(uniforms, fighters + zones + missiles + 2)
    // Two signs at the feet of each one, besides the zones.
    this.decals = new Decals(uniforms, zones + fighters * 2)
    this.particles = new Particles(uniforms, fighters * 6)
    this.solids = new Solids(uniforms)
    this.columns = new Columns(uniforms, zones)
    this.streaks = new Streaks(uniforms, missiles + shots)
    this.bubbles = new Bubbles(uniforms, fighters * 2)
    for (const { mesh } of this.batches()) this.root.add(mesh)
    this.root.matrixAutoUpdate = false
  }

  /** Before drawing: what is written at each frame starts from nothing. */
  begin(now: number, delta: number): void {
    this.now = this.clock.value = now
    this.particles.begin(now, delta)
    this.warnings.batch.begin()
    this.decals.beds.begin()
    this.columns.curtains.begin()
    this.streaks.batch.begin()
    this.bubbles.batch.begin()
  }

  flush(): void {
    const { now } = this
    this.warnings.batch.flush()
    this.decals.beds.flush()
    this.decals.marks.flush(now)
    this.columns.curtains.flush()
    this.columns.blows.flush(now)
    this.solids.batch.flush(now)
    this.streaks.batch.flush()
    this.bubbles.batch.flush()
    this.particles.flush()
  }

  dispose(): void {
    for (const batch of this.batches()) batch.dispose()
    this.atlas.dispose()
  }

  private batches() {
    const { warnings, decals, particles, solids, columns, streaks, bubbles } = this
    return [
      warnings.batch, decals.beds, decals.marks, particles.flying, particles.signs,
      solids.batch, columns.curtains, columns.blows, streaks.batch, bubbles.batch,
    ]
  }
}
