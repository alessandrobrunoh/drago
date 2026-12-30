/** What the effects need to know of each spell and of each side, found once. */

import type { BattleInfo, RuneKey, SpellInfo } from '../protocol'
import { DANGER, LOOKS, RUNES, SIDES, type Tint } from './palette'
import { arcane } from './runes/arcane'
import { fire } from './runes/fire'
import { holy } from './runes/holy'
import type { Language, Weight } from './runes/language'
import { stone } from './runes/stone'

export const LANGUAGES: Record<RuneKey, Language> = { fire, stone, holy, arcane }

export interface Style {
  info: SpellInfo
  rune: RuneKey
  language: Language
  color: Tint
  weight: Weight
  /** On the key E of somebody: only these shake the camera. */
  isGreat: boolean
}

export function styleOf(info: SpellInfo, number: number, battle: BattleInfo): Style {
  const { rune, look } = info
  const worn = LOOKS[look]
  const slot = Math.max(...battle.fighters.map(({ spells }) => spells.indexOf(number)))
  return {
    info,
    rune: rune ?? worn.rune,
    language: LANGUAGES[rune ?? worn.rune],
    color: rune ? RUNES[rune] : worn.tint,
    weight: slot === 2 ? 2 : slot === 1 ? 1 : 0,
    isGreat: slot === 2,
  }
}

/** How the border of a spell looks to who is playing. */
export class Eyes {
  constructor(private readonly battle: BattleInfo) {}

  /** Whether it can hurt the hero. Never, for who only watches. */
  isHostile(who: number): boolean {
    const { hero, fighters } = this.battle
    return hero !== null && fighters[who]!.side !== fighters[hero]!.side
  }

  borderColor(who: number, { color }: Style): Tint {
    if (this.battle.hero === null) return SIDES[this.battle.fighters[who]!.side]
    return this.isHostile(who) ? DANGER : color
  }

  borderStrength(who: number, { info }: Style): number {
    const { hero } = this.battle
    if (hero === null) return info.harms ? 0.75 : 0.45
    // What only helps the enemies is worth knowing, but nobody has to run.
    if (this.isHostile(who)) return info.harms ? 1 : 0.5
    return who === hero ? 0.55 : 0.32
  }
}
