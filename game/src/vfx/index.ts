import type { Effects, EffectsContext } from '../contracts'
import { BattleEffects } from './effects'

/** For one battle: the next one makes its own. */
export function createEffects(context: EffectsContext): Effects {
  return new BattleEffects(context)
}
