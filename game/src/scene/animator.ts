import { AnimationMixer, type Bone, type Object3D } from 'three'
import { FLAG, type Targeting } from '../protocol'
import {
  attackOf, castOf, channelOf, DASH, FLINCH, GUARD, idleOf, isAiming, paceOf, PARRY, STAGGER, stepOf, STILL,
  type ClipName, type Gesture, type Hold,
} from './clips'
import { Layer } from './layer'
import type { Models } from './models'
import { GRIPS } from './weapons'

/** What the arms are busy with. The higher ones are not stopped by the lower. */
const enum Busy {
  Free,
  Flinch,
  Blow,
  Cast,
  Stagger,
}

/** Seconds after a shove in which a quick movement is not a dash. */
const SHOVED = 0.6
/** Seconds between two flinches, or who is in the middle of a fight trembles. */
const FLINCHES = 0.9
/** Casts longer than this are spent moving the arms, not in a still pose. */
const LONG = 0.9
/** Turns of the weapon in the hand, in a second. */
const GRIP_PACE = 11

/** How a fighter moves now, written at each step of the rules. */
export interface Going {
  flags: number
  speed: number
  along: number
  across: number
  hasWon: boolean
}

export class Animator {
  readonly going: Going = { flags: 0, speed: 0, along: 1, across: 0, hasWon: false }
  /** Fallen, and still: nothing more to move. */
  isDone = false
  private readonly mixer: AnimationMixer
  private readonly legs: Layer
  private readonly trunk: Layer
  private busy = Busy.Free
  /** The clip of the arms, when they do not follow the legs. */
  private clip: ClipName | null = null
  /** The cast that waits to go off. */
  private pending: Gesture | null = null
  /** Whether the legs take part in the gesture: only who stands does so. */
  private isWhole = false
  private isDead = false
  private blows = 0
  private sinceShove = Infinity
  private sinceFlinch = Infinity
  private use = 0

  constructor(
    root: Object3D,
    private readonly grip: Bone,
    private readonly hold: Hold,
    private readonly hasShield: boolean,
    { clips }: Models,
  ) {
    this.mixer = new AnimationMixer(root)
    this.legs = new Layer(this.mixer, (name) => clips.get(name)!.legs)
    this.trunk = new Layer(this.mixer, (name) => clips.get(name)!.trunk)
    this.legs.loop(idleOf(hold), 1)
    this.trunk.loop(idleOf(hold), 1)
    this.grip.quaternion.copy(GRIPS[hold].rest)
    // Not all in step.
    this.mixer.update(Math.random())
  }

  attack(): void {
    if (this.busy > Busy.Blow) return
    const gesture = attackOf(this.hold, this.blows++)
    this.play(Busy.Blow, gesture, gesture.ready, gesture.rate)
  }

  /** The arms get ready, and wait for the spell to go off. */
  cast(targeting: Targeting, time: number): void {
    if (this.isDead) return
    const gesture = castOf(this.hold, targeting, this.hasShield)
    this.pending = gesture
    // A bow stays drawn instead: moving it would look like shooting.
    if (time > LONG && this.hold !== 'bow') {
      this.busy = Busy.Cast
      this.clip = channelOf(this.hold)
      this.isWhole = this.going.speed < STILL
      this.trunk.loop(this.clip, 1)
      if (this.isWhole) this.legs.loop(this.clip, 1)
      return
    }
    const rate = Math.max(1, gesture.ready / Math.max(0.12, time))
    this.play(Busy.Cast, gesture, 0, rate, gesture.ready)
  }

  release(targeting: Targeting): void {
    if (this.isDead) return
    const gesture = this.pending ?? castOf(this.hold, targeting, this.hasShield)
    const isWaiting = this.pending !== null && this.clip === gesture.clip
    this.pending = null
    if (isWaiting) {
      this.trunk.resume(gesture.ready, gesture.rate)
      if (this.isWhole) this.legs.resume(gesture.ready, gesture.rate)
    } else {
      this.play(Busy.Cast, gesture, gesture.ready, gesture.rate)
    }
  }

  interrupt(): void {
    this.pending = null
    if (this.busy === Busy.Cast) this.free()
  }

  flinch(): void {
    if (this.busy !== Busy.Free || this.sinceFlinch < FLINCHES) return
    this.sinceFlinch = 0
    this.play(Busy.Flinch, FLINCH, FLINCH.ready, FLINCH.rate)
  }

  /** The shield has stopped a blow. */
  parry(): void {
    if (!this.hasShield || this.busy !== Busy.Free || this.sinceFlinch < FLINCHES) return
    this.sinceFlinch = 0
    this.play(Busy.Flinch, PARRY, PARRY.ready, PARRY.rate)
  }

  shove(): void {
    if (this.isDead) return
    this.sinceShove = 0
    this.pending = null
    this.play(Busy.Stagger, STAGGER, STAGGER.ready, STAGGER.rate)
  }

  die(): void {
    if (this.isDead) return
    this.isDead = true
    this.pending = null
    this.legs.once('Death_A', 0, 1)
    this.trunk.once('Death_A', 0, 1)
  }

  revive(): void {
    this.isDead = this.isDone = false
    this.free()
  }

  update(delta: number): void {
    if (this.isDone) return
    // Closed in the ice: not even the breath moves.
    if (!this.isDead && this.going.flags & FLAG.untouchable) return
    this.sinceShove += delta
    this.sinceFlinch += delta
    if (this.isDead) {
      if (this.legs.isOver) this.isDone = true
    } else {
      this.choose()
      this.turnGrip(delta)
    }
    this.legs.update(delta)
    this.trunk.update(delta)
    this.mixer.update(delta)
  }

  dispose(): void {
    this.mixer.stopAllAction()
    this.mixer.uncacheRoot(this.mixer.getRoot() as Object3D)
  }

  private play(busy: Busy, { clip }: Gesture, from: number, rate: number, hold?: number): void {
    if (this.isDead) return
    this.busy = busy
    this.clip = clip
    this.isWhole = this.going.speed < STILL || busy === Busy.Stagger
    this.trunk.once(clip, from, rate, hold)
    if (this.isWhole) this.legs.once(clip, from, rate, hold)
  }

  private free(): void {
    this.busy = Busy.Free
    this.clip = null
    this.isWhole = false
  }

  /** The clip of each half, for how the fighter is now. */
  private choose(): void {
    const { flags, speed, along, across, hasWon } = this.going
    // The rules gave up the cast without a word.
    if (this.pending && !(flags & FLAG.casting)) this.interrupt()
    if (this.busy !== Busy.Free && !this.pending && this.trunk.isOver) this.free()

    const isStunned = (flags & FLAG.stunned) !== 0
    if (isStunned && this.busy !== Busy.Stagger) this.free()
    if (isStunned && this.busy === Busy.Free) {
      // Sways where it stands.
      this.legs.loop(STAGGER.clip, 0.6)
      this.trunk.loop(STAGGER.clip, 0.6)
      return
    }

    let step = stepOf(this.hold, speed, along, across)
    if (step === 'Dodge_Forward' && this.sinceShove < SHOVED) step = idleOf(this.hold)
    if (speed > STILL && this.busy !== Busy.Stagger) this.isWhole = false
    if (!this.isWhole) this.walk(this.legs, step, speed)
    if (this.busy !== Busy.Free) return

    if (flags & FLAG.channelling) this.trunk.loop(channelOf(this.hold), 1)
    else if (hasWon && speed < STILL) this.trunk.loop('Cheer', 1)
    else this.walk(this.trunk, step, speed)
  }

  private walk(layer: Layer, step: ClipName, speed: number): void {
    if (step === 'Dodge_Forward') layer.lunge(step)
    else layer.loop(step, paceOf(step, Math.min(speed, DASH)))
  }

  /** Bows and staves turn in the hand when they are used. */
  private turnGrip(delta: number): void {
    const { rest, use } = GRIPS[this.hold]
    if (rest === use) return
    const isUsed =
      this.hold === 'bow'
        ? (this.clip !== null && isAiming(this.clip)) || (this.going.flags & FLAG.channelling) !== 0
        : (this.busy >= Busy.Blow && this.busy !== Busy.Stagger && this.clip !== GUARD.clip) ||
          (this.going.flags & FLAG.channelling) !== 0
    const target = isUsed ? 1 : 0
    if (this.use === target) return
    const step = delta * GRIP_PACE
    this.use = target > this.use ? Math.min(1, this.use + step) : Math.max(0, this.use - step)
    this.grip.quaternion.slerpQuaternions(rest, use, this.use)
  }
}
