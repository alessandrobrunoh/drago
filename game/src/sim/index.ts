import type {
  BattleInfo,
  BattleOptions,
  Command,
  FighterScore,
  Frame,
  HeroState,
  Score,
  SimEvent,
  Simulation,
} from '../protocol'

/** `Arena` of `apps/arena`. Everything but the numbers of the fighters is JSON. */
interface Arena {
  start(options: string): string
  step(): void
  clock(): number
  fighters(): Float32Array
  events(): string
  hero(): string
  score(): string
  scores(): string
  command(command: string): void
}

interface Package {
  /** Downloads and prepares the rules. */
  default: () => Promise<unknown>
  Arena: new () => Arena
}

/** The rules of the game, or the fake ones with `?fake` in the address. */
export async function loadSimulation(): Promise<Simulation> {
  if (new URLSearchParams(location.search).has('fake')) {
    const { createFake } = await import('./fake')
    return createFake()
  }
  // `npm run sim` makes the package. A plain import would stop the page, and the
  // check of the types, for who has not made it yet.
  const load = import.meta.glob<Package>('./pkg/arena.js')['./pkg/arena.js']
  if (!load) {
    throw new Error('Mancano le regole del gioco: avvia `npm run sim`, o apri la pagina con `?fake`')
  }
  const { default: prepare, Arena } = await load()
  await prepare()
  return wrap(new Arena())
}

function wrap(arena: Arena): Simulation {
  return {
    start: (options: BattleOptions) => JSON.parse(arena.start(JSON.stringify(options))) as BattleInfo,
    step(): Frame {
      arena.step()
      return {
        clock: arena.clock(),
        fighters: arena.fighters(),
        events: JSON.parse(arena.events()) as SimEvent[],
        hero: JSON.parse(arena.hero()) as HeroState | null,
        score: JSON.parse(arena.score()) as Score,
      }
    },
    command: (command: Command) => arena.command(JSON.stringify(command)),
    scores: () => JSON.parse(arena.scores()) as FighterScore[],
  }
}
