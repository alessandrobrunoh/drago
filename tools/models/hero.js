/** The hero of `docs/designs/reference-hero.png`: a body in plain clothes, to be armed and dressed later. */
import { body } from './hero-body.js'
import { head } from './hero-head.js'
import { HEIGHT } from './hero-pose.js'
import { Statue, cast, finish } from './sculpt.js'

export function hero() {
  const statue = new Statue()
  head(statue)
  body(statue)
  finish(statue)
  return cast(statue, 'hero', HEIGHT)
}
