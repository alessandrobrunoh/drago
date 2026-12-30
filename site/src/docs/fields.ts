// What each field of the public answers means. They follow the types of the
// answers: a field that is added or taken away there is an error here until the
// documentation says the same. Words between backquotes are shown as code.

import type {
  Actor, Attack, Bucket, Dungeon, Item, Market, MarketDetail, MarketHistory, MarketOverview, MarketSummary, Named, Npc,
  Offer, Price, Rune, Sales, Spell, Stat, Status, Wiki,
} from "../data/types";

export type Fields<T> = { [Key in keyof Required<T>]: [kind: string, text: string] };

const KEY: [string, string] = ["testo", "Il nome che non cambia, da usare negli indirizzi e per collegare le cose tra loro."];
const NAME: [string, string] = ["testo", "Il nome da mostrare, come si legge nel gioco."];

// The wiki ------------------------------------------------------------------------

export const wiki: Fields<Wiki> = {
  version: ["testo", "Cambia quando cambiano i valori del gioco."],
  slots: ["lista", "I posti dove si mette l'equipaggiamento: `key` e `name`."],
  sources: ["lista", "Da dove si raccolgono i materiali: `key` e `name`."],
  rarities: ["lista", "Le rarità, dalla più comune: `key` e `name`."],
  categories: ["lista", "Le famiglie di armi: `key` e `name`."],
  items: ["lista", "Gli oggetti."],
  spells: ["lista", "Le abilità."],
  actors: ["lista", "I nemici e gli altri combattenti."],
  runes: ["lista", "Le rune."],
  statuses: ["lista", "Gli effetti, buoni e cattivi."],
  dungeons: ["lista", "I dungeon."],
  npcs: ["lista", "I personaggi della città."],
  markets: ["lista", "I mercati."],
};

export const item: Fields<Item> = {
  key: KEY,
  name: ["testo", "Il nome senza il tier: «Sciabola»."],
  full_name: ["testo", "Il nome con il tier: «Sciabola 1»."],
  category: ["testo o null", "La `key` in `categories`."],
  slot: ["testo o null", "La `key` in `slots`. È `null` se non si indossa."],
  tier: ["numero o null", "Il tier, da 1 a 3."],
  tiers: ["lista di testi", "Le `key` dello stesso oggetto in ogni tier."],
  stats: ["lista", "I bonus che dà. Vedi «Valore»."],
  attack: ["oggetto o null", "L'attacco automatico. Vedi «Attacco»."],
  mount: ["oggetto o null", "Per le cavalcature: `speed` è la velocità in più (0.7 è +70%), `health` la vita, `call` i secondi per chiamarla."],
  spells: ["lista di liste", "Le `key` delle abilità, un gruppo per ogni posto: da ogni gruppo se ne sceglie una."],
  source: ["testo o null", "Per i materiali: la `key` in `sources`."],
  gathers: ["testo o null", "Per gli attrezzi: la `key` in `sources` di quello che raccolgono."],
  needs_tool: ["numero o null", "Per i materiali: il tier minimo dell'attrezzo."],
  gives: ["testo o null", "La `key` dell'effetto che dà quando lo usi."],
  recipe: ["lista", "I materiali per crearlo: `item` e `count`. Vuota se non si crea."],
  crafted_by: ["lista di testi", "Le `key` dei personaggi che lo creano."],
  sold_by: ["lista", "I personaggi che lo vendono: `npc` e `price`."],
  dropped_by: ["lista", "Chi lo lascia cadere: `actor`, `chance` da 0 a 100, e quanti pezzi, da `least` a `most`."],
  tradable: ["sì o no", "Se si può vendere al mercato."],
  bound: ["sì o no", "Se resta legato a chi lo ha."],
  runic: ["sì o no", "Se ci si monta una runa."],
  rune: ["testo o null", "Se l'oggetto è una runa, la sua `key` in `runes`."],
};

export const stat: Fields<Stat> = {
  key: ["testo", "Quale valore: `health`, `health_regen`, `mana`, `mana_regen`, `damage`, `healing`, `physical_defence`, `magic_defence`, `speed`, `attack_speed`, `threat` o `penetration`."],
  name: NAME,
  value: ["numero", "Il valore per fare i conti. Le percentuali sono frazioni: 0.08 è 8%."],
  text: ["testo", "Lo stesso valore già scritto per chi legge."],
};

export const attack: Fields<Attack> = {
  school: ["oggetto", "Il tipo di danni, con `key` e `name`: `physical` o `magic`."],
  damage: ["numero", "I danni di un colpo."],
  every: ["numero", "I secondi tra un colpo e l'altro."],
  range: ["numero", "La distanza, in caselle."],
  text: ["testo", "Tutto questo in una frase."],
};

export const named: Fields<Named> = { key: KEY, name: NAME };

export const spell: Fields<Spell> = {
  key: KEY,
  name: NAME,
  mana: ["numero", "Il mana che costa."],
  cooldown: ["numero", "I secondi di ricarica."],
  cast_time: ["numero", "I secondi per lanciarla. È 0 se è istantanea."],
  range: ["numero", "La distanza, in caselle."],
  channel: ["numero", "I secondi in cui va tenuta. È 0 se non si tiene."],
  text: ["testo", "La descrizione, su più righe."],
  school: ["oggetto o null", "Il tipo di danni, con `key` e `name`: `physical` o `magic`."],
  runic: ["sì o no", "Se cambia con la runa montata."],
  runes: ["lista", "La descrizione con ogni runa: `rune` e `text`."],
  statuses: ["lista di testi", "Le `key` degli effetti nominati nella descrizione, con ogni runa."],
  items: ["lista di testi", "Le `key` degli oggetti che la danno."],
  actors: ["lista di testi", "Le `key` di chi la usa."],
};

export const actor: Fields<Actor> = {
  key: KEY,
  name: NAME,
  enemy: ["sì o no", "Se è un nemico."],
  boss: ["sì o no", "Se è Vharok o il boss di un dungeon."],
  stats: ["lista", "I suoi valori. Vedi «Valore»."],
  attack: ["oggetto o null", "L'attacco automatico. Vedi «Attacco»."],
  immune_to: ["lista di testi", "Quello che non gli fa niente, in italiano: «stordimento», «radici»."],
  gold: ["oggetto o null", "Il Gold che lascia, da `least` a `most`."],
  fame: ["numero", "La Fama che dà."],
  spells: ["lista di testi", "Le `key` delle sue abilità."],
  loot: ["lista", "Quello che lascia, a gruppi: `items` sono le `key`, `chance` la probabilità di tutto il gruppo da 0 a 100, `least` e `most` i pezzi."],
  dungeons: ["lista di testi", "Le `key` dei dungeon dove si trova."],
};

export const rune: Fields<Rune> = {
  key: KEY,
  name: NAME,
  item: ["testo", "La `key` dell'oggetto da montare."],
  spells: ["lista di testi", "Le `key` delle abilità che cambia."],
};

export const status: Fields<Status> = {
  key: KEY,
  name: NAME,
  debuff: ["sì o no", "Se è un effetto cattivo."],
  duration: ["numero", "I secondi che dura."],
  text: ["testo", "Che cosa fa."],
  spells: ["lista di testi", "Le `key` delle abilità che lo nominano."],
  items: ["lista di testi", "Le `key` degli oggetti che lo danno quando li usi."],
};

export const dungeon: Fields<Dungeon> = {
  key: KEY,
  name: NAME,
  hint: ["testo", "Il consiglio per chi entra."],
  floors: ["numero", "Quanti piani ha."],
  boss: ["testo", "La `key` del boss in `actors`."],
  actors: ["lista di testi", "Le `key` di chi ci si trova, boss compreso."],
};

export const npc: Fields<Npc> = {
  key: KEY,
  name: NAME,
  trade: ["testo", "Il mestiere, in italiano."],
  market: ["testo o null", "La `key` del mercato che apre."],
  sells: ["lista", "Quello che vende: `item` e `price`."],
  crafts: ["sì o no", "Se crea oggetti."],
  service: ["testo o null", "Il servizio che offre, in italiano."],
};

export const market: Fields<Market> = {
  key: ["testo", "Il nome da usare negli indirizzi del mercato."],
  name: NAME,
  fee: ["numero", "La percentuale su quello che vendi: 3 è 3%. Il mercante aggiunge la sua parte, che qui non c'è."],
  order_fee: ["numero", "La percentuale per lasciare un ordine in attesa."],
};

// The market ----------------------------------------------------------------------

export const overview: Fields<MarketOverview> = {
  market: ["testo", "La `key` del mercato."],
  name: NAME,
  items: ["lista", "Gli oggetti, uno per riga. Ci sono solo quelli in vendita, cercati o già venduti."],
};

export const summary: Fields<MarketSummary> = {
  item: ["testo", "La `key` dell'oggetto."],
  sell: ["oggetto o null", "L'offerta che costa meno: `price` e `quantity`."],
  buy: ["oggetto o null", "La richiesta che paga di più: `price` e `quantity`."],
  last: ["oggetto o null", "L'ultima vendita: `price` e `at`, il momento."],
  on_sale: ["numero", "Tutti i pezzi in vendita, a qualsiasi prezzo."],
  wanted: ["numero", "Tutti i pezzi cercati, a qualsiasi prezzo."],
  day: ["oggetto o null", "Le vendite delle ultime 24 ore. Vedi «Vendite»."],
  week: ["oggetto o null", "Le vendite degli ultimi 7 giorni. Vedi «Vendite»."],
  change: ["numero o null", "Di quanto è cambiato l'ultimo prezzo, in percentuale, rispetto all'ultimo di prima di 24 ore fa."],
  spark: ["lista di 7", "Il prezzo medio di ognuno degli ultimi 7 giorni, dal più vecchio. È `null` dove non si è venduto niente."],
};

export const sales: Fields<Sales> = {
  trades: ["numero", "Quante vendite."],
  quantity: ["numero", "Quanti pezzi."],
  turnover: ["numero", "Il Gold scambiato in tutto."],
  average: ["numero", "Il prezzo medio di un pezzo, con 2 decimali."],
  low: ["numero", "Il prezzo più basso."],
  high: ["numero", "Il prezzo più alto."],
};

export const detail: Fields<MarketDetail> = {
  market: ["testo", "La `key` del mercato."],
  item: ["testo", "La `key` dell'oggetto."],
  sell: ["lista", "Le offerte, dalla meno cara. Vedi «Offerta»."],
  buy: ["lista", "Le richieste, da quella che paga di più: `price` e `quantity`."],
  trades: ["lista", "Le ultime 50 vendite, dalla più recente: `price`, `quantity` e `at`, il momento."],
};

const price: Fields<Price> = {
  price: ["numero", "Il prezzo di un pezzo, in Gold."],
  quantity: ["numero", "Quanti pezzi uguali a quel prezzo."],
};

export const offer: Fields<Offer> = {
  ...price,
  rarity: ["testo", "La `key` in `rarities` della wiki."],
  durability: ["numero", "Quanto è intero, da 1 a 100."],
  rune: ["testo o null", "La `key` della runa montata."],
  rune_broken: ["sì o no", "Se la runa montata è rotta."],
};

export const history: Fields<MarketHistory> = {
  market: ["testo", "La `key` del mercato."],
  item: ["testo", "La `key` dell'oggetto."],
  hours: ["lista", "Le ore degli ultimi 7 giorni, dalla più vecchia. Vedi «Periodo»."],
  days: ["lista", "I giorni dell'ultimo anno, dal più vecchio. Vedi «Periodo»."],
};

export const bucket: Fields<Bucket> = {
  at: ["testo", "Quando comincia l'ora o il giorno."],
  high: sales.high,
  low: sales.low,
  average: sales.average,
  quantity: sales.quantity,
  trades: sales.trades,
};
