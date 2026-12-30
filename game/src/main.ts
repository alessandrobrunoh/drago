import { Vector3 } from 'three'
import type { Effects, Fighters, Hud, Moment, Stage } from './contracts'
import { createHud } from './hud'
import { listen } from './input'
import { FIELD, FLAG, STEPS, STRIDE, type BattleInfo, type Frame, type Point, type Simulation } from './protocol'
import { createFighters, createStage, loadModels } from './scene'
import { loadSimulation } from './sim'
import { createEffects } from './vfx'

const STEP = 1 / STEPS
/** After a pause of the page the time lost is not made up. */
const MOST_STEPS = 5
/** Seconds in which the end of the battle stays on the screen. */
const FAREWELL = 2.5
/** Tiles from the hero beyond which a blow does not shake the camera. */
const FELT = 9

async function main() {
  const canvas = document.querySelector<HTMLCanvasElement>('#scene')!
  const stage = createStage(canvas)
  let fighters: Fighters | null = null
  let press: (slot: 0 | 1 | 2 | 3 | 4 | 5) => void = () => {}
  const hud = createHud(document.querySelector<HTMLElement>('#hud')!, {
    toScreen: (point) => stage.toScreen(point),
    anchor: (id, part, out) => fighters?.anchor(id, part, out) ?? out.set(0, 0, 0),
    press: (slot) => press(slot),
  })

  hud.loading('Carico il campo di battaglia')
  const [simulation, models] = await Promise.all([loadSimulation(), loadModels()])
  hud.loading(null)

  let options = await hud.choose()
  for (;;) {
    const info = simulation.start(options)
    stage.setField(info)
    fighters = createFighters(info, models)
    stage.scene.add(fighters.root)
    const effects = createEffects({
      info,
      scene: stage.scene,
      camera: stage.camera,
      anchor: fighters.anchor.bind(fighters),
      shakeAt: (at, strength) => shake(stage, hud, fighters!, info, at, strength),
    })
    stage.scene.add(effects.root)
    hud.start(info)

    const last = await play({ canvas, simulation, stage, fighters, effects, hud, info, setPress: (to) => (press = to) })
    const next = await hud.finish(last, simulation.scores())

    press = () => {}
    stage.scene.remove(fighters.root, effects.root)
    effects.dispose()
    fighters.dispose()
    fighters = null
    options = next === 'again' ? { ...options, seed: options.seed + 1 } : await hud.choose()
  }
}

function shake(stage: Stage, hud: Hud, fighters: Fighters, info: BattleInfo, at: Point, strength: number) {
  if (info.hero === null || !hud.settings.shakes) return
  const hero = fighters.anchor(info.hero, 'feet', scratch)
  const distance = Math.hypot(hero.x - at[0], hero.z - at[1])
  if (distance < FELT) stage.shake(strength * (1 - distance / FELT))
}
const scratch = new Vector3()

interface Playing {
  canvas: HTMLCanvasElement
  simulation: Simulation
  stage: Stage
  fighters: Fighters
  effects: Effects
  hud: Hud
  info: BattleInfo
  setPress: (press: (slot: 0 | 1 | 2 | 3 | 4 | 5) => void) => void
}

/** Draws a battle up to its end, and gives back the last step. */
function play({ canvas, simulation, stage, fighters, effects, hud, info, setPress }: Playing): Promise<Frame> {
  const first = simulation.step()
  const moment: Moment = { previous: first, next: first, alpha: 1, delta: 0 }
  const input = listen({ canvas, simulation, stage, fighters, effects, hud, info, now: () => moment.next })
  setPress(input.press)

  return new Promise((resolve) => {
    let before = performance.now()
    let owed = 0
    let overFor = 0
    const draw = (now: number) => {
      const delta = Math.min((now - before) / 1000, 0.25)
      before = now
      owed = Math.min(owed + delta, MOST_STEPS * STEP)
      input.update()
      while (owed >= STEP) {
        owed -= STEP
        moment.previous = moment.next
        moment.next = simulation.step()
        // Before the effects, which ask where the hands are.
        fighters.handle(moment.next)
        effects.handle(moment.next)
        hud.handle(moment.next)
      }
      moment.alpha = owed / STEP
      moment.delta = delta
      fighters.update(moment)
      effects.update(moment)

      const [x, y] = watched(info, moment.next)
      stage.follow(x, y, delta)
      // After the camera, or what is written over the heads would lag behind.
      hud.update(moment)
      stage.render()

      if (moment.next.score.winner !== undefined) overFor += delta
      if (overFor > FAREWELL) {
        input.stop()
        resolve(moment.next)
      } else {
        requestAnimationFrame(draw)
      }
    }
    requestAnimationFrame(draw)
  })
}

/** The hero, or the middle of the living for who only watches or has fallen. */
function watched(info: BattleInfo, frame: Frame): Point {
  const at = (id: number, field: number) => frame.fighters[id * STRIDE + field]!
  const isAlive = (id: number) => !(at(id, FIELD.flags) & FLAG.dead)
  if (info.hero !== null && isAlive(info.hero)) return [at(info.hero, FIELD.x), at(info.hero, FIELD.y)]
  let [x, y, count] = [0, 0, 0]
  for (const { id } of info.fighters) {
    if (!isAlive(id)) continue
    x += at(id, FIELD.x)
    y += at(id, FIELD.y)
    count += 1
  }
  return count ? [x / count, y / count] : info.center
}

main().catch((problem: unknown) => {
  console.error(problem)
  const hud = document.querySelector<HTMLElement>('#hud')!
  hud.textContent = 'Il gioco non è partito. Ricarica la pagina.'
})

