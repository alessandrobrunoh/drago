/** Colours as the screen shows them: the shaders do not convert them. */

import { RUNE_COLORS, SIDE_COLORS } from '../contracts'
import type { Look, RuneKey, Side } from '../protocol'

export type Tint = readonly [red: number, green: number, blue: number]

export const tint = (hex: number): Tint => [(hex >> 16) / 255, ((hex >> 8) & 255) / 255, (hex & 255) / 255]

const mixed = (from: Tint, to: Tint, share: number): Tint => [
  from[0] + (to[0] - from[0]) * share,
  from[1] + (to[1] - from[1]) * share,
  from[2] + (to[2] - from[2]) * share,
]

export const WHITE = tint(0xffffff)
/** Purer than the red of the side, which is also on rings and cloaks. */
export const DANGER = tint(0xff2418)
export const RUNES: Record<RuneKey, Tint> = {
  fire: tint(RUNE_COLORS.fire),
  stone: tint(RUNE_COLORS.stone),
  holy: tint(RUNE_COLORS.holy),
  arcane: tint(RUNE_COLORS.arcane),
}
export const SIDES: Record<Side, Tint> = { 0: tint(SIDE_COLORS[0]), 1: tint(SIDE_COLORS[1]) }

export const HOT = tint(0xffc25a)
export const DUST = tint(0xb79a74)
export const ROCK = tint(0x8d7a66)
export const PALE_GOLD = mixed(RUNES.holy, WHITE, 0.45)
export const PALE_VIOLET = mixed(RUNES.arcane, WHITE, 0.4)
export const HEAL = tint(0x8dff9a)
export const SHIELD = tint(0xbfe2ff)
export const ICE = tint(0x9fdcff)
export const STUN = tint(0xffe27a)
export const ROOTS = tint(0xa98454)

/** The spells of the armour borrow the movement of a rune, with their own colour. */
export const LOOKS: Record<Look, { rune: RuneKey; tint: Tint }> = {
  slash: { rune: 'stone', tint: tint(0xd5dbe4) },
  arrow: { rune: 'stone', tint: tint(0xd6c59c) },
  light: { rune: 'holy', tint: tint(0xfff0b8) },
  fire: { rune: 'fire', tint: RUNES.fire },
  frost: { rune: 'stone', tint: ICE },
  dark: { rune: 'arcane', tint: tint(0x8250b4) },
  stone: { rune: 'stone', tint: RUNES.stone },
  rage: { rune: 'fire', tint: tint(0xff4836) },
  leaf: { rune: 'holy', tint: tint(0x9be27a) },
  arcane: { rune: 'arcane', tint: RUNES.arcane },
}
