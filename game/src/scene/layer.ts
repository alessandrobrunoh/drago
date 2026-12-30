import { LoopOnce, LoopRepeat, type AnimationAction, type AnimationClip, type AnimationMixer } from 'three'
import type { ClipName } from './clips'

interface Track {
  name: ClipName
  action: AnimationAction
  weight: number
}

/** Seconds to go from an animation to another. */
const FADE = 0.12

/**
 * One half of the body, that plays a clip at a time and blends it with the ones
 * before. The weights always sum to one: with less the arms would open towards
 * the pose at rest.
 */
export class Layer {
  private readonly tracks = new Map<ClipName, Track>()
  private readonly active: Track[] = []
  private current: Track | null = null
  /** Second at which the clip waits, if any. */
  private hold = Infinity

  constructor(
    private readonly mixer: AnimationMixer,
    private readonly clipOf: (name: ClipName) => AnimationClip,
  ) {}

  /** Repeats a clip. Asked again, it only changes the pace. */
  loop(name: ClipName, rate: number): void {
    if (this.current?.name !== name || this.current.action.loop !== LoopRepeat) {
      this.begin(name, 0).setLoop(LoopRepeat, Infinity)
      this.hold = Infinity
    }
    this.current!.action.timeScale = rate
  }

  /** Plays a clip once, up to `hold` if given, and stays on the last pose. */
  once(name: ClipName, from: number, rate: number, hold = Infinity): void {
    const action = this.begin(name, from).setLoop(LoopOnce, 1)
    action.clampWhenFinished = true
    action.timeScale = rate
    this.hold = hold
  }

  /** Plays a clip once and keeps its last pose for as long as it is asked. */
  lunge(name: ClipName): void {
    if (this.current?.name !== name) this.once(name, 0, 1.6)
  }

  /** Goes on after the pause, or from there if it had not come so far. */
  resume(from: number, rate: number): void {
    this.hold = Infinity
    if (!this.current) return
    const { action } = this.current
    action.time = Math.max(action.time, from)
    action.paused = false
    action.timeScale = rate
  }

  /** Whether a clip played once has reached its end. */
  get isOver(): boolean {
    return !this.current || (this.current.action.paused && this.hold === Infinity)
  }

  /** Moves the weights. The mixer comes after. */
  update(delta: number): void {
    const { current, active } = this
    if (!current) return
    if (current.action.time >= this.hold) {
      current.action.time = this.hold
      current.action.paused = true
    }
    let sum = 0
    for (let i = active.length - 1; i >= 0; i--) {
      const track = active[i]!
      track.weight += (track === current ? delta : -delta) / FADE
      if (track.weight > 1) track.weight = 1
      if (track.weight <= 0 && track !== current) {
        track.weight = 0
        track.action.stop()
        active[i] = active[active.length - 1]!
        active.pop()
      }
      sum += track.weight
    }
    if (sum <= 0) sum = current.weight = 1
    for (let i = 0; i < active.length; i++) active[i]!.action.weight = active[i]!.weight / sum
  }

  private begin(name: ClipName, from: number): AnimationAction {
    let track = this.tracks.get(name)
    if (!track) {
      track = { name, action: this.mixer.clipAction(this.clipOf(name)), weight: 0 }
      this.tracks.set(name, track)
    }
    if (!this.active.includes(track)) {
      // The very first one starts whole.
      track.weight = this.active.length ? 0 : 1
      this.active.push(track)
    }
    this.current = track
    const { action } = track
    action.reset().play()
    action.time = from
    return action
  }
}
