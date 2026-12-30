/** What flies: the missiles of the spells, and the shots of the simple attacks. */

import { Vector3 } from 'three'
import type { EffectsContext } from '../contracts'
import type { SimEvent } from '../protocol'
import type { Kit } from './kit'
import { STREAK } from './layers/streaks'
import { STYLE } from './layers/warnings'
import { RUNES } from './palette'
import { Pool } from './pool'
import { LANGUAGES, type Eyes, type Style } from './spells'

interface Missile {
  id: number
  who: number
  spell: number
  born: number
  fromX: number
  fromZ: number
  dirX: number
  dirZ: number
  speed: number
  range: number
  width: number
  kind: number
  /** Tiles done when it last left something behind. */
  marked: number
}

interface Shot {
  who: number
  target: number
  born: number
  time: number
  from: Vector3
  kind: number
}

export const MISSILES_EACH = 8
export const SHOTS_EACH = 3
const HEIGHT = 0.85
/** Tiles between two things left behind. */
const EVERY = 0.55
/** Seconds of the trail. */
const TRAIL = 0.13
const SHOT_SPEED = 26
/** From nearer than this a staff strikes, and does not throw. */
export const NEAR = 2.6

export class Missiles {
  private readonly pool: Pool<Missile>
  private readonly shots: Pool<Shot>
  private readonly target = new Vector3()

  constructor(
    private readonly kit: Kit,
    private readonly context: EffectsContext,
    private readonly styles: readonly Style[],
    private readonly eyes: Eyes,
    size: number,
    shots: number,
  ) {
    this.pool = new Pool(size, () => ({
      id: 0, who: 0, spell: 0, born: 0, fromX: 0, fromZ: 0, dirX: 1, dirZ: 0,
      speed: 1, range: 1, width: 1, kind: 0, marked: 0,
    }))
    this.shots = new Pool(shots, () => ({ who: 0, target: 0, born: 0, time: 1, from: new Vector3(), kind: 0 }))
  }

  add({ id, who, spell, from, dir, speed, range, width }: Extract<SimEvent, { type: 'missile' }>): void {
    const style = this.styles[spell]
    if (!style) return
    // It is a danger as well: the oldest leaves, which is almost at its end.
    if (this.pool.isFull) this.pool.release(this.oldest())
    const missile = this.pool.take()
    if (!missile) return
    missile.id = id
    missile.who = who
    missile.spell = spell
    missile.born = this.kit.now
    missile.fromX = from[0]
    missile.fromZ = from[1]
    missile.dirX = dir[0]
    missile.dirZ = dir[1]
    missile.speed = speed
    missile.range = range
    missile.width = width
    missile.marked = 0
    missile.kind = kindOf(style, width)
  }

  end(id: number): void {
    for (let i = 0; i < this.pool.count; i++) {
      if (this.pool.at(i).id !== id) continue
      this.burst(this.pool.at(i))
      this.pool.release(i)
      return
    }
  }

  shoot(who: number, target: number, isBow: boolean): void {
    const shot = this.shots.take()
    // The blow is seen anyway, from its damage.
    if (!shot) return
    const { anchor, info } = this.context
    anchor(who, 'hand', shot.from)
    anchor(target, 'chest', this.target)
    shot.who = who
    shot.target = target
    shot.born = this.kit.now
    shot.time = Math.max(0.08, shot.from.distanceTo(this.target) / SHOT_SPEED)
    shot.kind = isBow ? STREAK.arrow : info.fighters[who]!.rune === 'stone' ? STREAK.rock : STREAK.orb
  }

  update(): void {
    const { kit, pool, styles, eyes } = this
    for (let i = pool.count - 1; i >= 0; i--) {
      const missile = pool.at(i)
      const { fromX, fromZ, dirX, dirZ, speed, range, width, kind, who } = missile
      const way = Math.max(0, kit.now - missile.born) * speed
      if (way > range + 0.5) {
        this.burst(missile)
        pool.release(i)
        continue
      }
      const done = Math.min(way, range)
      const style = styles[missile.spell]!
      const { language, color, info } = style
      const isDragon = kind === STREAK.dragon
      while (missile.marked + EVERY < done) {
        missile.marked += EVERY
        const x = fromX + dirX * missile.marked
        const z = fromZ + dirZ * missile.marked
        for (let n = isDragon ? 3 : 1; n > 0; n--) language.trail(kit, x, HEIGHT, z, isDragon ? width / 2 : 0.06, color)
      }
      const x = fromX + dirX * done
      const z = fromZ + dirZ * done
      const tail = Math.max(0, done - speed * TRAIL * (isDragon ? 1.4 : 1))
      const half = isDragon ? width / 2 : Math.max(0.24, width * 0.55)
      kit.streaks.put(kind, fromX + dirX * tail, HEIGHT, fromZ + dirZ * tail, x, HEIGHT, z, half, color, 1)
      // Its true width on the ground, for who must step aside.
      const isDanger = eyes.isHostile(who) && info.harms
      kit.warnings.circle(STYLE.staying, x, z, width / 2, eyes.borderColor(who, style), isDanger ? 0.8 : 0.2)
    }
    this.updateShots()
  }

  private updateShots(): void {
    const { kit, shots, target, context } = this
    for (let i = shots.count - 1; i >= 0; i--) {
      const shot = shots.at(i)
      const { rune } = context.info.fighters[shot.who]!
      const share = Math.max(0, (kit.now - shot.born) / shot.time)
      context.anchor(shot.target, 'chest', target)
      if (share >= 1) {
        LANGUAGES[rune].trail(kit, target.x, target.y, target.z, 0.12, RUNES[rune])
        shots.release(i)
        continue
      }
      const behind = Math.max(0, share - 0.09 / shot.time)
      const { from, kind } = shot
      kit.streaks.put(
        kind,
        from.x + (target.x - from.x) * behind, from.y + (target.y - from.y) * behind, from.z + (target.z - from.z) * behind,
        from.x + (target.x - from.x) * share, from.y + (target.y - from.y) * share, from.z + (target.z - from.z) * share,
        kind === STREAK.arrow ? 0.17 : 0.2, RUNES[rune], 0.85,
      )
    }
  }

  /** Where it stops something is left, larger the wider it is. */
  private burst({ born, speed, range, fromX, fromZ, dirX, dirZ, spell }: Missile): void {
    const done = Math.min(range, Math.max(0, this.kit.now - born) * speed)
    const { language, color } = this.styles[spell]!
    language.hit(this.kit, fromX + dirX * done, HEIGHT, fromZ + dirZ * done, color)
  }

  private oldest(): number {
    let found = 0
    for (let i = 1; i < this.pool.count; i++) if (this.pool.at(i).born < this.pool.at(found).born) found = i
    return found
  }
}

function kindOf({ info, rune }: Style, width: number): number {
  // Only the arrow of the dragon is this wide.
  if (width > 1.5) return STREAK.dragon
  if (info.look === 'arrow' || info.key.includes('arrow')) return STREAK.arrow
  return rune === 'stone' ? STREAK.rock : STREAK.orb
}
