/**
 * A battle without rules, to work on the drawing without Rust: everybody walks
 * around the middle, casts at random and falls in the end. It only has the right
 * shapes and every kind of event. Its numbers mean nothing.
 */

import {
  FLAG,
  STEPS,
  STRIDE,
  type ArmorKind,
  type BattleInfo,
  type BattleOptions,
  type Command,
  type FighterInfo,
  type FighterScore,
  type Frame,
  type Look,
  type Point,
  type Role,
  type RuneKey,
  type Shape,
  type Side,
  type SimEvent,
  type Simulation,
  type Slot,
  type SpellInfo,
  type StatusInfo,
  type Targeting,
  type WeaponKind,
} from '../protocol'

const STEP = 1 / STEPS
const CENTER: Point = [352, 352]
const DEPTH = 25
const WIDTH = 23
const LINEUP = 3
/** Tiles in a second. */
const PACE = 3.2
/** Seconds between two automatic attacks. */
const ATTACK_EVERY = 1.4
/** From the blue side to the red one, and along the lines. */
const AXIS: Point = [Math.SQRT1_2, -Math.SQRT1_2]
const LINE: Point = [Math.SQRT1_2, Math.SQRT1_2]

/** What a spell does when it leaves. */
type Deed = 'strike' | 'missile' | 'zone' | 'dash'

interface Template {
  name: string
  deed: Deed
  castTime: number
  cooldown: number
  range: number
  targeting: Targeting
  shape: Shape
}

const spell = (
  name: string,
  deed: Deed,
  castTime: number,
  cooldown: number,
  range: number,
  targeting: Targeting,
  shape: Shape,
): Template => ({ name, deed, castTime, cooldown, range, targeting, shape })

const circle = (radius: number): Shape => ({ kind: 'circle', radius })
const line = (length: number, width: number): Shape => ({ kind: 'line', length, width })

const TEMPLATES = {
  runic_slice: spell('Fendente', 'strike', 0, 3, 0, 'direction', { kind: 'cone', length: 3, angle: 90 }),
  runic_wave: spell('Onda', 'strike', 0.4, 9, 0, 'direction', line(7, 2)),
  runic_dance: spell('Danza', 'zone', 0, 18, 0, 'caster', circle(3)),
  runic_tidal_pull: spell('Risucchio', 'strike', 0.6, 20, 0, 'caster', circle(5)),
  runic_arrow: spell('Freccia', 'missile', 0, 3, 11, 'direction', line(11, 0.6)),
  runic_fan: spell('Ventaglio', 'missile', 0.3, 10, 9, 'direction', { kind: 'cone', length: 9, angle: 40 }),
  runic_sky_rain: spell('Pioggia', 'zone', 0.9, 20, 9, 'ground', circle(3)),
  runic_spark: spell('Scintilla', 'missile', 0.3, 3, 9, 'direction', line(9, 0.6)),
  runic_leap: spell('Balzo', 'dash', 0, 12, 6, 'direction', circle(2.5)),
  runic_grip: spell('Morsa', 'strike', 1, 20, 9, 'ground', circle(4)),
  runic_barrier: spell('Barriera', 'zone', 0.3, 14, 8, 'twoPoints', { kind: 'wall', length: 7, width: 1 }),
  runic_cataclysm: spell('Cataclisma', 'zone', 1.1, 22, 9, 'twoPoints', line(10, 3)),
} satisfies Record<string, Template>

/** Those of the armour, without a rune. */
const WORN = {
  purify: spell('Purifica', 'strike', 0, 15, 8, 'ally', { kind: 'unit' }),
  bulwark: spell('Baluardo', 'strike', 0, 20, 0, 'caster', circle(3)),
  dodge: spell('Schivata', 'dash', 0, 10, 4, 'direction', { kind: 'unit' }),
} satisfies Record<string, Template>

type WeaponSpell = keyof typeof TEMPLATES

const WEAPONS: Record<WeaponKind, [WeaponSpell, WeaponSpell, WeaponSpell]> = {
  sabre: ['runic_slice', 'runic_wave', 'runic_dance'],
  flamberge: ['runic_slice', 'runic_wave', 'runic_tidal_pull'],
  recurve: ['runic_arrow', 'runic_fan', 'runic_sky_rain'],
  longbow: ['runic_arrow', 'runic_fan', 'runic_sky_rain'],
  crook: ['runic_spark', 'runic_leap', 'runic_grip'],
  rod: ['runic_spark', 'runic_barrier', 'runic_cataclysm'],
}

interface Kit {
  rune: RuneKey
  armor: ArmorKind
  weapons: WeaponKind[]
  health: number
  /** Tiles behind the front. */
  depth: number
}

const KITS: Record<Role, Kit> = {
  tank: { rune: 'stone', armor: 'plate', weapons: ['flamberge', 'crook'], health: 1800, depth: 0 },
  melee: { rune: 'fire', armor: 'leather', weapons: ['sabre', 'flamberge'], health: 1200, depth: 1.5 },
  ranged: { rune: 'fire', armor: 'leather', weapons: ['longbow', 'rod', 'recurve'], health: 1000, depth: 5 },
  support: { rune: 'arcane', armor: 'cloth', weapons: ['crook', 'rod', 'flamberge'], health: 1000, depth: 6 },
  healer: { rune: 'holy', armor: 'cloth', weapons: ['crook', 'rod'], health: 1000, depth: 7.5 },
}

const RUNE_LOOK: Record<RuneKey, Look> = { fire: 'fire', stone: 'stone', holy: 'light', arcane: 'arcane' }

const STATUSES: StatusInfo[] = [
  { key: 'runic_burning', name: 'Bruciatura', isDebuff: true },
  { key: 'stunned', name: 'Stordimento', isDebuff: true },
  { key: 'slowed', name: 'Rallentamento', isDebuff: true },
  { key: 'steadfast', name: 'Saldezza', isDebuff: false },
  { key: 'arcane_mark', name: 'Marchio arcano', isDebuff: true },
  { key: 'arcane_surge', name: 'Slancio arcano', isDebuff: false },
  { key: 'rooted', name: 'Radici', isDebuff: true },
  { key: 'silenced', name: 'Silenzio', isDebuff: true },
  { key: 'ice_bound', name: 'Blocco di ghiaccio', isDebuff: false },
]
const BURNING = 0
const STUNNED = 1
const SLOWED = 2
const STEADFAST = 3
const MARKED = 4
const SURGING = 5
const ROOTED = 6
const SILENCED = 7
const FROZEN = 8
const STATUS_FLAGS: Partial<Record<number, number>> = {
  [BURNING]: FLAG.burning,
  [STUNNED]: FLAG.stunned,
  [SLOWED]: FLAG.slowed,
  [MARKED]: FLAG.marked,
  [SURGING]: FLAG.surging,
  [ROOTED]: FLAG.rooted,
  [SILENCED]: FLAG.silenced,
  [FROZEN]: FLAG.untouchable,
}

/** Roles of the parties, in the order in which a side fills up. */
const LINEUPS: Record<BattleOptions['size'], Record<Role, number>> = {
  5: { tank: 1, melee: 1, ranged: 1, healer: 1, support: 1 },
  10: { tank: 3, melee: 2, ranged: 2, healer: 2, support: 1 },
  20: { tank: 5, melee: 4, ranged: 4, healer: 4, support: 3 },
}

interface Aim {
  at: Point
  dir: Point
  target: Fighter | null
}

interface Fighter {
  info: FighterInfo
  at: Point
  facing: Point
  to: Point
  health: number
  maxHealth: number
  mana: number
  shield: number
  isDead: boolean
  isMoving: boolean
  casting: { slot: Slot; left: number; total: number; aim: Aim } | null
  channel: { spell: number; left: number; total: number } | null
  /** Seconds left of each spell and of each status. */
  waits: number[]
  statuses: Map<number, { left: number; total: number }>
  attackIn: number
  castIn: number
  walkIn: number
  hunted: Fighter | null
  lastHurtBy: number | null
  score: FighterScore
}

interface Flying {
  id: number
  owner: Fighter
  spell: number
  at: Point
  dir: Point
  left: number
  hit: Set<number>
}

interface Ground {
  id: number
  owner: Fighter
  spell: number
  at: Point
  dir: Point
  shape: Shape
  left: number
  pulseIn: number
  follows: boolean
}

const MISSILE_SPEED = 14
const MISSILE_WIDTH = 0.6

const add = (a: Point, b: Point, by = 1): Point => [a[0] + b[0] * by, a[1] + b[1] * by]
const distance = (a: Point, b: Point) => Math.hypot(a[0] - b[0], a[1] - b[1])
const turned = ([x, y]: Point, angle: number): Point => [
  x * Math.cos(angle) - y * Math.sin(angle),
  x * Math.sin(angle) + y * Math.cos(angle),
]

function towards(from: Point, to: Point, otherwise: Point): Point {
  const length = distance(from, to)
  return length < 0.01 ? otherwise : [(to[0] - from[0]) / length, (to[1] - from[1]) / length]
}

/** The same seed gives the same battle. */
function createRandom(seed: number) {
  let state = (seed + 1) * 0x9e3779b1
  return () => {
    state = (state + 0x6d2b79f5) | 0
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state)
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 2 ** 32
  }
}

function covers(shape: Shape, origin: Point, dir: Point, at: Point): boolean {
  const away = distance(origin, at)
  const along = (at[0] - origin[0]) * dir[0] + (at[1] - origin[1]) * dir[1]
  const aside = Math.abs((at[1] - origin[1]) * dir[0] - (at[0] - origin[0]) * dir[1])
  switch (shape.kind) {
    case 'unit':
      return away < 0.6
    case 'circle':
      return away <= shape.radius
    case 'cone':
      return away <= shape.length && along >= away * Math.cos((shape.angle * Math.PI) / 360)
    case 'line':
      return along >= 0 && along <= shape.length && aside <= shape.width / 2
    case 'wall':
      return Math.abs(along) <= shape.width / 2 + 0.3 && aside <= shape.length / 2
  }
}

export function createFake(): Simulation {
  let battle: ReturnType<typeof createBattle> | null = null
  const running = () => {
    if (!battle) throw new Error('no battle has started')
    return battle
  }
  return {
    start(options) {
      battle = createBattle(options)
      return battle.info
    },
    step: () => running().step(),
    command: (command) => running().command(command),
    scores: () => running().scores(),
  }
}

function createBattle(options: BattleOptions) {
  const random = createRandom(options.seed)
  const between = (low: number, high: number) => low + random() * (high - low)
  const spells: SpellInfo[] = []
  const templates: Template[] = []

  /** The number of a spell with a rune, listed the first time it is asked for. */
  function numberOf(key: string, template: Template, rune: RuneKey | null): number {
    const known = spells.findIndex((it) => it.key === key && it.rune === rune)
    if (known >= 0) return known
    const helps = rune === null || rune === 'holy' || rune === 'arcane'
    const harms = rune !== null && rune !== 'holy'
    templates.push(template)
    return (
      spells.push({
        key,
        name: template.name,
        description: 'Abilità di prova, senza le regole del gioco.',
        rune,
        look: rune ? RUNE_LOOK[rune] : 'leaf',
        mana: 20,
        cooldown: template.cooldown,
        castTime: template.castTime,
        range: template.range,
        targeting: template.targeting,
        shape: template.shape,
        helps,
        harms,
      }) - 1
    )
  }

  function createFighter(id: number, side: Side, role: Role, index: number, total: number): Fighter {
    const kit = KITS[role]
    const isHero = side === 0 && index === 0 && options.hero?.role === role
    const weapon = isHero ? options.hero!.weapon : kit.weapons[index % kit.weapons.length]!
    const [first, second, third] = WEAPONS[weapon]
    const forward: Point = side === 0 ? AXIS : [-AXIS[0], -AXIS[1]]
    const at = add(add(CENTER, forward, -9.5 - kit.depth), LINE, (index - (total - 1) / 2) * 2.2 + between(-0.2, 0.2))
    return {
      info: {
        id,
        side,
        role,
        rune: kit.rune,
        weapon,
        armor: kit.armor,
        party: (index % Math.max(1, options.size / 5)) * 2 + side + 1,
        spells: [
          numberOf(first, TEMPLATES[first], kit.rune),
          numberOf(second, TEMPLATES[second], kit.rune),
          numberOf(third, TEMPLATES[third], kit.rune),
          numberOf('purify', WORN.purify, null),
          numberOf('bulwark', WORN.bulwark, null),
          numberOf('dodge', WORN.dodge, null),
        ],
        isHero,
      },
      at,
      facing: forward,
      to: at,
      health: kit.health,
      maxHealth: kit.health,
      mana: 200,
      shield: 0,
      isDead: false,
      isMoving: false,
      casting: null,
      channel: null,
      waits: [0, 0, 0, 0, 0, 0],
      statuses: new Map(),
      attackIn: between(0, ATTACK_EVERY),
      castIn: between(0.5, 4),
      walkIn: 0,
      hunted: null,
      lastHurtBy: null,
      score: { id, kills: 0, deaths: 0, damage: 0, healing: 0, shielding: 0 },
    }
  }

  const fighters: Fighter[] = []
  for (const role of ['tank', 'melee', 'ranged', 'healer', 'support'] as const) {
    const total = LINEUPS[options.size][role]
    for (let index = 0; index < total; index++) {
      for (const side of [0, 1] as const) {
        fighters.push(createFighter(fighters.length, side, role, index, total))
      }
    }
  }
  const hero = fighters.find((it) => it.info.isHero) ?? null
  const info: BattleInfo = {
    center: CENTER,
    depth: DEPTH,
    width: WIDTH,
    lineup: LINEUP,
    fighters: fighters.map((it) => it.info),
    spells,
    statuses: STATUSES,
    hero: hero?.info.id ?? null,
  }

  let clock = 0
  let last = 0
  let winner: Side | null | undefined
  let events: SimEvent[] = []
  let refused: SimEvent[] = []
  let flying: Flying[] = []
  let grounds: Ground[] = []

  const living = (side: Side) => fighters.filter((it) => it.info.side === side && !it.isDead)
  const enemies = (of: Fighter) => living(of.info.side === 0 ? 1 : 0)
  const friends = (of: Fighter) => living(of.info.side)
  const nearest = (to: Fighter, among: Fighter[]) =>
    among.reduce<Fighter | null>(
      (best, it) => (best && distance(best.at, to.at) <= distance(it.at, to.at) ? best : it),
      null,
    )
  const has = (who: Fighter, status: number) => who.statuses.has(status)
  const isHeld = (who: Fighter) => has(who, STUNNED) || has(who, FROZEN)

  function give(target: Fighter, status: number, time: number) {
    if (target.isDead) return
    target.statuses.set(status, { left: time, total: time })
    events.push({ type: 'status', target: target.info.id, status })
    if (status === STUNNED) interrupt(target)
  }

  function interrupt(who: Fighter) {
    const casting = who.casting ? who.info.spells[who.casting.slot] : who.channel?.spell
    if (casting === undefined) return
    who.casting = null
    who.channel = null
    events.push({ type: 'interrupted', who: who.info.id, spell: casting })
  }

  function hurt(target: Fighter, amount: number, by: Fighter | null, spell: number | null) {
    if (target.isDead || has(target, FROZEN)) return
    const absorbed = Math.min(target.shield, amount)
    if (absorbed > 0) {
      target.shield -= absorbed
      target.score.shielding += absorbed
      events.push({ type: 'absorbed', target: target.info.id, amount: absorbed })
    }
    const lost = amount - absorbed
    if (lost <= 0) return
    target.health = Math.max(0, target.health - lost)
    if (by) {
      by.score.damage += lost
      target.lastHurtBy = by.info.id
    }
    events.push({ type: 'damage', who: by?.info.id ?? null, target: target.info.id, amount: lost, spell })
    if (target.health <= 0) fall(target)
  }

  function fall(who: Fighter) {
    who.isDead = true
    who.isMoving = false
    who.casting = null
    who.channel = null
    who.shield = 0
    who.statuses.clear()
    who.score.deaths++
    const by = who.lastHurtBy
    if (by !== null) fighters[by]!.score.kills++
    events.push({ type: 'died', who: who.info.id, by })
  }

  function heal(target: Fighter, amount: number, by: Fighter) {
    if (target.isDead) return
    target.health = Math.min(target.maxHealth, target.health + amount)
    by.score.healing += amount
    events.push({ type: 'heal', who: by.info.id, target: target.info.id, amount })
  }

  /** What a spell does to each one it reaches: it depends on the rune. */
  function touch(owner: Fighter, number: number, target: Fighter, strength: number) {
    const { rune } = spells[number]!
    const id = target.info.id
    const isFriend = target.info.side === owner.info.side
    switch (rune) {
      case 'fire':
        if (isFriend) return
        hurt(target, 90 * strength, owner, number)
        if (random() < 0.4) give(target, BURNING, 4)
        return
      case 'stone':
        if (isFriend) return
        hurt(target, 40 * strength, owner, number)
        if (random() < 0.15) give(target, STUNNED, 1.2)
        else if (random() < 0.15) give(target, ROOTED, 1.5)
        else if (random() < 0.4) give(target, SLOWED, 2)
        if (random() < 0.3) shove(target, owner)
        return
      case 'holy':
        if (!isFriend) return
        heal(target, 60 * strength, owner)
        if (random() < 0.3) {
          for (const [status] of target.statuses) if (STATUSES[status]!.isDebuff) target.statuses.delete(status)
          events.push({ type: 'cleansed', target: id })
        }
        return
      case 'arcane':
        if (isFriend) {
          target.mana = Math.min(200, target.mana + 15)
          events.push({ type: 'mana', target: id, amount: 15 })
          if (random() < 0.4) give(target, SURGING, 5)
          return
        }
        hurt(target, 25 * strength, owner, number)
        if (random() < 0.4) give(target, MARKED, 6)
        else if (random() < 0.15) give(target, SILENCED, 1.5)
        if (random() < 0.2) {
          target.shield = 0
          events.push({ type: 'purged', target: id })
        }
        return
      case null:
        if (!isFriend) return
        target.shield = Math.min(300, target.shield + 120)
        if (random() < 0.08) give(target, FROZEN, 2)
        else give(target, STEADFAST, 4)
    }
  }

  function shove(target: Fighter, from: Fighter) {
    if (target.isDead) return
    target.at = hold(add(target.at, towards(from.at, target.at, from.facing), 1.2))
    events.push({ type: 'shoved', target: target.info.id })
  }

  /** Kept inside the field. */
  function hold(point: Point): Point {
    const [x, y] = [point[0] - CENTER[0], point[1] - CENTER[1]]
    const forward = Math.max(-DEPTH, Math.min(DEPTH, x * AXIS[0] + y * AXIS[1]))
    const across = Math.max(-WIDTH, Math.min(WIDTH, x * LINE[0] + y * LINE[1]))
    return add(add(CENTER, AXIS, forward), LINE, across)
  }

  /** A step of a spell on its area. */
  function strike(owner: Fighter, number: number, at: Point, dir: Point, shape: Shape, strength: number) {
    events.push({ type: 'step', who: owner.info.id, spell: number, at, dir, shape })
    for (const target of fighters) {
      if (!target.isDead && covers(shape, at, dir, target.at)) touch(owner, number, target, strength)
    }
  }

  /** Where the area of a spell is, once it is aimed. */
  function placeOf(who: Fighter, number: number, aim: Aim): Point {
    const { targeting } = templates[number]!
    if (targeting === 'ally' || targeting === 'enemy') return aim.target?.at ?? who.at
    return targeting === 'ground' || targeting === 'twoPoints' ? aim.at : who.at
  }

  function begin(who: Fighter, slot: Slot, aim: Aim) {
    const number = who.info.spells[slot]
    const { castTime, shape } = templates[number]!
    who.facing = towards(who.at, aim.at, who.facing)
    if (castTime <= 0) {
      release(who, slot, aim)
      return
    }
    who.casting = { slot, left: castTime, total: castTime, aim }
    events.push({
      type: 'cast',
      who: who.info.id,
      spell: number,
      time: castTime,
      at: placeOf(who, number, aim),
      dir: aim.dir,
      shape,
    })
  }

  function release(who: Fighter, slot: Slot, aim: Aim) {
    const number = who.info.spells[slot]
    const template = templates[number]!
    who.waits[slot] = template.cooldown
    who.mana = Math.max(0, who.mana - spells[number]!.mana)
    events.push({ type: 'released', who: who.info.id, spell: number })
    const at = placeOf(who, number, aim)
    switch (template.deed) {
      case 'strike':
        strike(who, number, at, aim.dir, template.shape, 1.6)
        return
      case 'dash':
        who.at = hold(add(who.at, aim.dir, template.range))
        who.to = who.at
        strike(who, number, who.at, aim.dir, template.shape, 1)
        return
      case 'missile': {
        const angles = template.shape.kind === 'cone' ? [-20, -10, 0, 10, 20] : [0]
        for (const angle of angles) {
          const dir = turned(aim.dir, (angle * Math.PI) / 180)
          const id = ++last
          flying.push({ id, owner: who, spell: number, at: who.at, dir, left: template.range, hit: new Set() })
          events.push({
            type: 'missile',
            id,
            who: who.info.id,
            spell: number,
            from: who.at,
            dir,
            speed: MISSILE_SPEED,
            range: template.range,
            width: MISSILE_WIDTH,
          })
        }
        return
      }
      case 'zone': {
        const id = ++last
        const follows = template.targeting === 'caster'
        const time = follows ? 3 : 5
        // What goes around its caster is a channel, and ends with it.
        if (follows) who.channel = { spell: number, left: time, total: time }
        const { shape } = template
        grounds.push({ id, owner: who, spell: number, at, dir: aim.dir, shape, left: time, pulseIn: 0, follows })
        events.push({ type: 'zone', id, who: who.info.id, spell: number, at, dir: aim.dir, shape, time, follows })
      }
    }
  }

  function moveMissiles() {
    flying = flying.filter((it) => {
      const way = Math.min(MISSILE_SPEED * STEP, it.left)
      it.at = add(it.at, it.dir, way)
      it.left -= way
      const { rune, harms } = spells[it.spell]!
      const targets = harms ? enemies(it.owner) : friends(it.owner)
      const target = targets.find((who) => who !== it.owner && !it.hit.has(who.info.id) && distance(who.at, it.at) < 0.7)
      if (target) {
        it.hit.add(target.info.id)
        touch(it.owner, it.spell, target, 1)
        if (rune === 'fire') events.push({ type: 'burst', who: it.owner.info.id, at: target.at, radius: 1.5 })
      }
      const stays = !target && it.left > 0 && !it.owner.isDead
      if (!stays) events.push({ type: 'gone', id: it.id })
      return stays
    })
  }

  function pulseGrounds() {
    grounds = grounds.filter((it) => {
      it.left -= STEP
      it.pulseIn -= STEP
      if (it.follows) it.at = it.owner.at
      const isBroken = it.follows && (it.owner.isDead || it.owner.channel?.spell !== it.spell)
      const stays = it.left > 0 && !isBroken
      if (!stays) {
        events.push({ type: 'gone', id: it.id })
      } else if (it.pulseIn <= 0) {
        it.pulseIn = 1
        strike(it.owner, it.spell, it.at, it.dir, it.shape, 0.6)
      }
      return stays
    })
  }

  function passTime(who: Fighter) {
    who.mana = Math.min(200, who.mana + 6 * STEP)
    who.waits = who.waits.map((left) => Math.max(0, left - STEP))
    who.attackIn -= STEP
    who.castIn -= STEP
    who.walkIn -= STEP
    for (const [status, time] of who.statuses) {
      const before = Math.ceil(time.left)
      time.left -= STEP
      // The burn hurts on its own, once a second.
      if (status === BURNING && Math.ceil(time.left) < before) hurt(who, 12, null, null)
      if (time.left <= 0) who.statuses.delete(status)
    }
    if (who.channel && (who.channel.left -= STEP) <= 0) who.channel = null
  }

  /** Someone to aim at with a spell, at random but near. */
  function choose(who: Fighter, slot: Slot): Aim | null {
    const { helps, harms, targeting, range } = spells[who.info.spells[slot]]!
    const isForFriends = helps && (!harms || random() < 0.5)
    const reach = Math.max(range, 5)
    const near = (isForFriends ? friends(who) : enemies(who)).filter((it) => distance(it.at, who.at) <= reach)
    const target = near[Math.floor(random() * near.length)]
    if (!target) return null
    const dir = towards(who.at, target.at, who.facing)
    return { at: target.at, dir: targeting === 'twoPoints' ? turned(dir, between(-0.5, 0.5)) : dir, target }
  }

  function think(who: Fighter) {
    const { role, side } = who.info
    if (who.walkIn <= 0) {
      who.walkIn = between(1.5, 4)
      const forward: Point = side === 0 ? AXIS : [-AXIS[0], -AXIS[1]]
      const front = add(CENTER, forward, between(-3, 2) - KITS[role].depth)
      who.to = hold(add(front, LINE, between(-10, 10)))
    }
    if (who.castIn > 0 || who.casting || who.channel || has(who, SILENCED)) return
    who.castIn = between(1.2, 4)
    const slot = Math.floor(random() * 6) as Slot
    if (who.waits[slot]! > 0) return
    const aim = choose(who, slot)
    if (aim) begin(who, slot, aim)
  }

  function walk(who: Fighter) {
    if (who.hunted?.isDead) who.hunted = null
    if (who.hunted) who.to = distance(who.at, who.hunted.at) > 2 ? who.hunted.at : who.at
    const away = distance(who.at, who.to)
    who.isMoving = away > 0.05 && !who.casting && !has(who, ROOTED)
    if (!who.isMoving) return
    const pace = PACE * (has(who, SLOWED) ? 0.6 : 1) * (has(who, SURGING) ? 1.3 : 1)
    who.facing = towards(who.at, who.to, who.facing)
    who.at = add(who.at, who.facing, Math.min(away, pace * STEP))
  }

  function attack(who: Fighter) {
    if (who.attackIn > 0 || who.casting || who.channel) return
    const isFar = who.info.role !== 'tank' && who.info.role !== 'melee'
    const target = who.hunted ?? nearest(who, enemies(who))
    if (!target || distance(target.at, who.at) > (isFar ? 8 : 2.5)) return
    who.attackIn = ATTACK_EVERY
    who.facing = towards(who.at, target.at, who.facing)
    events.push({ type: 'attack', who: who.info.id, target: target.info.id })
    hurt(target, isFar ? 22 : 30, who, null)
  }

  function act(who: Fighter) {
    passTime(who)
    if (who.isDead) return
    if (isHeld(who)) {
      who.isMoving = false
      return
    }
    if (who.casting && (who.casting.left -= STEP) <= 0) {
      const { slot, aim } = who.casting
      who.casting = null
      release(who, slot, aim)
      // Its own spell may leave it dead or frozen.
      if (who.isDead) return
    }
    if (who !== hero && clock > LINEUP && winner === undefined) think(who)
    walk(who)
    if (clock > LINEUP && winner === undefined) attack(who)
  }

  function step(): Frame {
    clock += STEP
    events = refused
    refused = []
    for (const who of fighters) if (!who.isDead) act(who)
    moveMissiles()
    pulseGrounds()
    const alive: [number, number] = [living(0).length, living(1).length]
    if (winner === undefined && (alive[0] === 0 || alive[1] === 0)) {
      winner = alive[0] === alive[1] ? null : alive[0] > 0 ? 0 : 1
    }
    return {
      clock,
      fighters: numbers(),
      events,
      hero: hero && {
        slots: hero.info.spells.map((number, slot) => ({
          spell: number,
          left: hero.waits[slot]!,
          total: spells[number]!.cooldown,
          canAfford: hero.mana >= spells[number]!.mana,
          isOn: hero.channel?.spell === number,
        })),
        statuses: [...hero.statuses].map(([status, { left, total }]) => ({ status, left, total, stacks: 1 })),
      },
      score: winner === undefined ? { alive } : { alive, winner },
    }
  }

  function numbers(): Float32Array {
    const out = new Float32Array(fighters.length * STRIDE)
    for (const who of fighters) {
      let flags = 0
      if (who.isDead) flags |= FLAG.dead
      if (who.isMoving) flags |= FLAG.moving
      if (who.casting) flags |= FLAG.casting
      if (who.channel) flags |= FLAG.channelling
      for (const [status] of who.statuses) flags |= STATUS_FLAGS[status] ?? 0
      const doing = who.casting ?? who.channel
      const number = who.casting ? who.info.spells[who.casting.slot] : (who.channel?.spell ?? -1)
      // The order of `FIELD`.
      out.set(
        [
          ...who.at,
          ...who.facing,
          who.health,
          who.maxHealth,
          who.mana,
          200,
          who.shield,
          flags,
          number,
          doing ? 1 - doing.left / doing.total : 0,
        ],
        who.info.id * STRIDE,
      )
    }
    return out
  }

  function command(order: Command) {
    if (!hero || hero.isDead) return
    if (order.type === 'move') {
      if (order.held && hero.casting) return
      hero.casting = null
      hero.hunted = null
      hero.to = hold(order.to)
    } else if (order.type === 'stop') {
      hero.casting = null
      hero.channel = null
      hero.hunted = null
      hero.to = hero.at
    } else if (order.type === 'attack') {
      hero.hunted = fighters[order.target] ?? null
    } else {
      castHero(hero, order)
    }
  }

  function castHero(who: Fighter, { slot, at, second, target }: Extract<Command, { type: 'cast' }>) {
    const refuse = (text: string) => refused.push({ type: 'refused', slot, text })
    const { mana, range, targeting } = spells[who.info.spells[slot]]!
    if (isHeld(who)) return refuse('Sei stordito')
    if (has(who, SILENCED)) return refuse('Sei silenziato')
    if (who.waits[slot]! > 0) return refuse('Non è ancora pronta')
    if (who.mana < mana) return refuse('Mana insufficiente')
    if (who.casting || who.channel) return
    const away = distance(who.at, at)
    const straight = towards(who.at, at, who.facing)
    const point = range > 0 && away > range ? add(who.at, straight, range) : at
    const dir = targeting === 'twoPoints' && second ? towards(at, second, straight) : straight
    // The events of an order go out with the next step.
    events = refused
    begin(who, slot, { at: point, dir, target: target === null ? null : (fighters[target] ?? null) })
  }

  return { info, step, command, scores: () => fighters.map((it) => ({ ...it.score })) }
}
