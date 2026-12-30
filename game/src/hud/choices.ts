import type { BattleOptions, Role, RuneKey, WeaponKind } from '../protocol'

export const runes: Record<RuneKey, { name: string; role: string; verb: string; does: string; never: string }> = {
  fire: { name: 'Fire', role: 'DPS', verb: 'Consuma', does: 'Infligge danni e brucia. Colpisce più forte chi già brucia.', never: 'Non aggiunge controllo, cure o scudi.' },
  stone: { name: 'Pietra', role: 'Tank', verb: 'Blocca', does: 'Stordisce, spinge, tira e si protegge.', never: 'Non cura.' },
  holy: { name: 'Holy', role: 'Healer', verb: 'Ripara', does: 'Cura e purifica gli alleati.', never: 'Non aggiunge controllo.' },
  arcane: { name: 'Arcana', role: 'Support', verb: 'Altera', does: 'Potenzia e protegge gli alleati. Marchia, silenzia e toglie i potenziamenti ai nemici.', never: 'Non cura e non stordisce.' },
}

export const roles: Record<Role, string> = {
  tank: 'Tank', melee: 'DPS da vicino', ranged: 'DPS da lontano', healer: 'Healer', support: 'Support',
}

export const weapons: Record<WeaponKind, string> = {
  sabre: 'Sciabola', flamberge: 'Flamberga', recurve: 'Arco ricurvo',
  longbow: 'Arco lungo', crook: 'Pastorale', rod: 'Verga',
}

const arsenal: Record<Role, readonly [WeaponKind, ...WeaponKind[]]> = {
  tank: ['flamberge', 'crook'], melee: ['sabre', 'flamberge'],
  ranged: ['recurve', 'longbow', 'rod'], healer: ['crook', 'rod'],
  support: ['crook', 'rod', 'longbow'],
}

export const sizes = [5, 10, 20] as const
export type Choice = NonNullable<BattleOptions['hero']> & { size: BattleOptions['size'] }

export function roleFor(rune: RuneKey, distance: 'melee' | 'ranged'): Role {
  return rune === 'fire' ? distance : rune === 'stone' ? 'tank' : rune === 'holy' ? 'healer' : 'support'
}

export function weaponOptions(role: Role) {
  return arsenal[role]
}

export function choiceFrom(value: unknown): Choice {
  const saved = value as Partial<Choice> | null
  const role = saved?.role
  const validRole = role && Object.hasOwn(arsenal, role) ? role : 'melee'
  const options = weaponOptions(validRole)
  const weapon = saved?.weapon
  const size = saved?.size
  return {
    role: validRole,
    weapon: weapon && options.includes(weapon) ? weapon : options[0],
    size: size && sizes.includes(size) ? size : 20,
  }
}
