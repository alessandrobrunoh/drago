/** All the icons, by the folder and the name of their file in `art/icons`. */
import { ITEMS } from './items.js'
import { RUNES } from './runes.js'
import { SPELLS } from './spells.js'
import { SIGNS, STATUSES } from './statuses.js'

const named = (folder, icons) => Object.entries(icons).map(([name, paint]) => [`${folder}/${name}`, paint])

export const ICONS = Object.fromEntries([
  ...named('spells', SPELLS), ...named('statuses', STATUSES), ...named('signs', SIGNS), ...named('items', ITEMS), ...named('runes', RUNES),
])
/** How large each is written: as in the sheets of `tools/atlas`. */
export const SIDES = (name) => (name.startsWith('runes/seal') ? 288 : name.startsWith('runes/') ? 108 : 128)
