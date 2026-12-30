/**
 * What travels between the rules and the drawing. `apps/arena` writes it, so a
 * change here needs the same change there.
 *
 * Points are tiles of the rules, `[x, y]`. In the scene they are `(x, 0, y)`.
 * Times are in seconds. Directions are unit vectors.
 */

export type Point = [x: number, y: number]

export type RuneKey = 'fire' | 'stone' | 'holy' | 'arcane'
export type Role = 'tank' | 'melee' | 'ranged' | 'healer' | 'support'
/** 0 is the blue side, on the left of the screen. 1 is the red one. */
export type Side = 0 | 1
export type WeaponKind = 'sabre' | 'flamberge' | 'recurve' | 'longbow' | 'crook' | 'rod'
export type ArmorKind = 'plate' | 'leather' | 'cloth'

/** The keys that cast, in the order of [`SpellKey::ALL`] of the rules. */
export const SLOTS = ['Q', 'W', 'E', 'R', 'D', 'F'] as const
export type Slot = 0 | 1 | 2 | 3 | 4 | 5

/** Numbers of each fighter in `Frame.fighters`, one after the other. */
export const FIELD = {
  x: 0,
  y: 1,
  facingX: 2,
  facingY: 3,
  health: 4,
  maxHealth: 5,
  mana: 6,
  maxMana: 7,
  shield: 8,
  /** A sum of `FLAG`. */
  flags: 9,
  /** Index in `BattleInfo.spells` of what it casts or channels, or -1. */
  spell: 10,
  /** From 0 to 1, of the cast or of the channel. */
  progress: 11,
} as const
export const STRIDE = 12

export const FLAG = {
  dead: 1 << 0,
  moving: 1 << 1,
  casting: 1 << 2,
  channelling: 1 << 3,
  stunned: 1 << 4,
  rooted: 1 << 5,
  silenced: 1 << 6,
  slowed: 1 << 7,
  /** In a block of ice. */
  untouchable: 1 << 8,
  burning: 1 << 9,
  marked: 1 << 10,
  surging: 1 << 11,
} as const

export interface FighterInfo {
  /** The place in `BattleInfo.fighters` and in `Frame.fighters`. */
  id: number
  side: Side
  role: Role
  rune: RuneKey
  weapon: WeaponKind
  armor: ArmorKind
  /** Party of five, the same number for its members. */
  party: number
  /** Indexes in `BattleInfo.spells`, by slot. */
  spells: [number, number, number, number, number, number]
  isHero: boolean
}

export type Targeting = 'caster' | 'enemy' | 'ally' | 'ground' | 'direction' | 'twoPoints'

export type Shape =
  /** Only who is hit. */
  | { kind: 'unit' }
  | { kind: 'circle'; radius: number }
  /** `angle` is the full opening, in degrees. */
  | { kind: 'cone'; length: number; angle: number }
  /** From the origin along the direction. */
  | { kind: 'line'; length: number; width: number }
  /** Centered on the origin, `length` across the direction. */
  | { kind: 'wall'; length: number; width: number }

export type Look =
  | 'slash' | 'arrow' | 'light' | 'fire' | 'frost' | 'dark' | 'stone' | 'rage' | 'leaf' | 'arcane'

/** One spell with one rune. The spells of the armour have no rune. */
export interface SpellInfo {
  key: string
  name: string
  description: string
  rune: RuneKey | null
  look: Look
  mana: number
  cooldown: number
  castTime: number
  range: number
  targeting: Targeting
  /** Shape of the first step, to preview it. */
  shape: Shape
  /** Whether it helps friends, harms enemies, or both. */
  helps: boolean
  harms: boolean
}

export interface StatusInfo {
  key: string
  name: string
  isDebuff: boolean
}

export interface BattleInfo {
  center: Point
  /** Half sizes of the field: from one army to the other, and along the lines. */
  depth: number
  width: number
  /** Seconds before the fight starts. */
  lineup: number
  fighters: FighterInfo[]
  spells: SpellInfo[]
  statuses: StatusInfo[]
  /** Missing when one only watches. */
  hero: number | null
}

/** `spell` and `status` are indexes in `BattleInfo`, who acts is a fighter id. */
export type SimEvent =
  /** The warning on the ground of a cast that has just begun. */
  | { type: 'cast'; who: number; spell: number; time: number; at: Point; dir: Point; shape: Shape }
  | { type: 'released'; who: number; spell: number }
  | { type: 'interrupted'; who: number; spell: number }
  /** A step hits its area now. */
  | { type: 'step'; who: number; spell: number; at: Point; dir: Point; shape: Shape }
  /** Something that stays on the ground. `follows` moves with its caster. */
  | { type: 'zone'; id: number; who: number; spell: number; at: Point; dir: Point; shape: Shape; time: number; follows: boolean }
  /** Something that flies in a straight line, up to `range`. */
  | { type: 'missile'; id: number; who: number; spell: number; from: Point; dir: Point; speed: number; range: number; width: number }
  /** A zone or a missile is over, before its time or not. */
  | { type: 'gone'; id: number }
  | { type: 'burst'; who: number; at: Point; radius: number }
  /** An automatic attack. */
  | { type: 'attack'; who: number; target: number }
  | { type: 'damage'; who: number | null; target: number; amount: number; spell: number | null }
  | { type: 'absorbed'; target: number; amount: number }
  /** `who` is missing when nothing was left to heal. */
  | { type: 'heal'; who: number | null; target: number; amount: number }
  | { type: 'mana'; target: number; amount: number }
  | { type: 'shoved'; target: number }
  | { type: 'status'; target: number; status: number }
  | { type: 'cleansed'; target: number }
  | { type: 'purged'; target: number }
  | { type: 'died'; who: number; by: number | null }
  /** The rules refused an order of the hero, with the reason to show. */
  | { type: 'refused'; slot: Slot | null; text: string }

export interface SlotState {
  spell: number
  /** Seconds left of the cooldown, and how long it is in all. */
  left: number
  total: number
  canAfford: boolean
  isOn: boolean
}

export interface StatusState {
  status: number
  left: number
  total: number
  stacks: number
}

export interface HeroState {
  slots: SlotState[]
  statuses: StatusState[]
}

export interface Score {
  /** The living of each side. */
  alive: [number, number]
  /** Missing until the battle ends. `null` is a draw. */
  winner?: Side | null
}

export interface FighterScore {
  id: number
  kills: number
  deaths: number
  damage: number
  healing: number
  /** Damage stopped by the shields it gave. */
  shielding: number
}

/** The world after a step of the rules. */
export interface Frame {
  /** Seconds since the armies took their places. */
  clock: number
  /** `STRIDE` numbers for each fighter. A copy: the next step leaves it alone. */
  fighters: Float32Array
  /** What happened in this step only. */
  events: SimEvent[]
  hero: HeroState | null
  score: Score
}

export type Command =
  /** `held` when the button is still down: it never interrupts a spell. */
  | { type: 'move'; to: Point; held: boolean }
  | { type: 'cast'; slot: Slot; at: Point; second: Point | null; target: number | null }
  | { type: 'attack'; target: number }
  | { type: 'stop' }

export interface BattleOptions {
  /** Fighters of each side: 5, 10 or 20. */
  size: 5 | 10 | 20
  seed: number
  /** Missing to only watch. The hero is always on the blue side. */
  hero: { role: Role; weapon: WeaponKind } | null
}

/** Steps of the rules in a second. */
export const STEPS = 60

export interface Simulation {
  /** Sets up a battle, in place of the one before. */
  start(options: BattleOptions): BattleInfo
  /** One step of the rules. */
  step(): Frame
  command(command: Command): void
  /** The numbers of everybody, for the table at the end. */
  scores(): FighterScore[]
}
