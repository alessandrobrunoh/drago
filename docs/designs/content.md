# Contenuti e struttura del codice

* **Autore:** Alessandro Bruno
* **Data:** 2026-12-25
* **Stato:** realizzato

## Il problema

Per aggiungere una spell si toccavano sette punti in quattro file, e per un
oggetto l'enum, `ALL`, la `key` e la scheda. Le immagini si cercavano con la
posizione nell'enum: una quinta arma, o un nemico messo dopo il drago, chiudeva
il gioco.

## La scelta

Oggetti, spell, stati, personaggi e artigiani sono struct con un attributo che ne
contiene i valori. L'elenco completo nasce durante la compilazione.

```rust
#[spell(
    key = "fire_breath",
    name = "Soffio di fuoco",
    cooldown = 25.0,
    cast_time = SLOW,
    mana = 40.0,
    school = Magic,
    targeting = Direction,
    look = Fire,
    steps = repeat::<4>(0.4, cone(8.0, 60.0), &[damage(90.0), inflict(Burning)]),
)]
pub struct FireBreath {}
```

Chi lancia la spell non compare: giocatore, nemici e drago usano la stessa.

I campi che si possono scrivere, quelli facoltativi e `impl Action`, per le poche
spell che la scheda non basta a descrivere, sono in
[combattimento.md](combattimento.md), "Come si scrive una spell" e "Buff e debuff".

### Gli attributi

| Attributo | Che cosa descrive | Elenco |
|---|---|---|
| `#[spell]` | Una spell | `SpellId` |
| `#[buff]`, `#[debuff]` | Uno stato | `StatusId` |
| `#[item]` | Ciò che si impugna, si indossa o si cavalca | `ItemId` |
| `#[material]` | Ciò che serve solo per creare. Non si indossa e si somma in mucchi | `ItemId` |
| `#[tool]` | Un attrezzo, che fa raccogliere più in fretta. Occupa da solo il posto `Tool` | `ItemId` |
| `#[npc]` | Chi abita in città: nome, mestiere, se crea gratis, se porta nei dungeon, quale mercato apre o che cosa vende a prezzo fisso | `NpcId` |
| `#[market]` | Un mercato: nome e fee | `MarketId` |
| `#[player]`, `#[enemy]` | Un personaggio | `ActorKind` |
| `#[dungeon]` | Un dungeon: nome, frase del caricamento, mappa, boss e stanza del boss | `DungeonId` |
| `#[map]` | La mappa di un dungeon, disegnata a lettere: vedi [dungeon.md](dungeon.md) | `MapId` |

### Tier e ricette

```rust
#[tool(
    key = "axe",
    name = "Ascia",
    tier = 1,
    gathers = Wood,
    recipe = [(Wood, 3), (Stone, 3)],
)]
pub struct Axe {}

#[tool(key = "axe_2", tier = 2, like = Axe)]
pub struct Axe2 {}

#[material(
    key = "copper",
    name = "Rame",
    tier = 1,
    source = Ore
)]
pub struct Copper {}
```

* Armi, vestiti e attrezzi hanno tre tier, e ogni tier è un oggetto. `like` copia
  dal primo ciò che non si scrive. Gli animali non hanno tier.
* `source` dice da dove si raccoglie un materiale, `gathers` che cosa raccoglie più in
  fretta un attrezzo. I valori sono `Wood`, `Stone` e `Ore`.
* `recipe` sta solo sul primo tier. `Wood`, `Stone` e `Ore` valgono per il materiale
  dello stesso tier dell'oggetto: `(Wood, 3)` è legno chiaro per `Axe` e legno scuro
  per `Axe2`. Ogni altro nome è un materiale preciso, come `DragonScale`.
* Chi non ha `recipe` non si può creare.

Il perché di materiali, attrezzi e ricette è in [city.md](city.md).

### Bottino di un nemico

```rust
#[enemy(
    key = "goblin",
    name = "Goblin",
    // vita, attacco e spell
    gold = between(4, 8),
    fame = 100,
    loot = [
        any_of(PLATE, 15.0),
        drop(DragonScale, 5.0).times(1, 3),
        drop(FrostWolf, 1.0),
    ],
)]
```

* `gold` dice quanti Gold lascia, estremi compresi.
* `fame` dice quanta Fama vale in tutto, da dividere tra chi l'ha sconfitto. Va scritta
  insieme a `gold`: o ci sono tutti e due o nessuno.
* Ogni riga di `loot` si estrae per conto suo, con una probabilità su cento.
  `drop` è un oggetto, `any_of` uno a caso di un gruppo di `ItemId`, `times` la quantità.
* Senza questi campi il nemico non lascia niente.

Il perché è in [loot.md](loot.md).

### Mercati

```rust
#[market(key = "market", name = "Mercato", fee = 3.0, order_fee = 1.0)]
pub struct Market {}

#[npc(key = "merchant", name = "Ezio", trade = "Mercato", opens = Market)]
pub struct Merchant {}
```

* `fee` è la percentuale di una vendita, `order_fee` quella per mettere un ordine. Vanno
  da 0 a 50.
* `opens` dice quale mercato apre un NPC. Più NPC possono aprire lo stesso, e vedono gli
  stessi ordini. La fee dell'NPC non si scrive: dipende da quanto è lontano dal centro.
* Un oggetto che non si può vendere ha `tradable = false`. Senza il campo si vende.
* Un NPC nuovo ha bisogno di un posto, in `crates/rules/src/world/city.rs`, e della sua
  figura, in `tools/atlas/src/characters.rs`.

Il perché è in [mercato.md](mercato.md).

### Prezzi fissi e oggetti che restano al personaggio

```rust
#[npc(key = "stableman", name = "Tullio", trade = "Stalliere", sells = [(Horse, 200)])]
pub struct Stableman {}

#[item(
    key = "wooden_sword",
    // nome, tier, attacco e spell
    tradable = false,
    bound = true,
)]
pub struct WoodenSword {}
```

* `sells` elenca ciò che un NPC vende, con il prezzo in Gold. Non finisce mai. Chi vende
  non fa altri mestieri, e non vende materiali né tier dopo il primo.
* `bound = true` vuol dire che l'oggetto non lascia mai chi lo ha. Non va nella
  sacchetta di chi muore, nella borsa, nel Deposito o in una cassa, e sparisce quando se
  ne indossa un altro. Vuole anche `tradable = false`, e non può avere una ricetta.

Il perché è in [loot.md](loot.md).

### Oggetti da usare

```rust
#[consumable(
    key = "healing_potion",
    name = "Pozione di Cura",
    slot = Potion,
    weight = 0.5,
    spells = [HealingDraught],
)]
pub struct HealingPotion {}
```

* Ha uno slot: `Potion` (Pozione) o `Food` (Cibo). Si ammucchia nella borsa fino a 99,
  in uno slot indossato ne stanno al massimo 10. Non ha tier, usura, rarità né rune.
* Una pozione ha una spell, oppure `gives` (l'Elisir della Fama). La spell non costa
  mana, ha la sua ricarica e parte come le altre: un pezzo sparisce solo quando la
  spell parte davvero. Tutte le pozioni condividono la ricarica.
* Un cibo ha `gives`: un buff di 20 minuti. Si ha un cibo alla volta, mangiare di nuovo
  lo rinnova. Non si mangia in combattimento. Resta se si esce dal gioco, non dopo la
  morte (lo stato ha `persist_logout` e `meal`). Si perde anche entrando e uscendo da
  una battaglia.
* Oreste li regala tutti. Alcuni nemici li lasciano; si vendono al mercato; non hanno
  ricette.

| Oggetto | Che cosa fa |
|---|---|
| Pozione di Cura | Ridà 250 di vita. Ricarica 30 s |
| Pozione di Pietra | +50% alle due difese e -10% di danni subiti per 12 s. Ricarica 45 s |
| Fiala Incendiaria | Entro 7 caselle, 80 danni magici in un cerchio di raggio 2 e Bruciatura. Ricarica 20 s |
| Zuppa di Funghi | +8% vita massima |
| Stufato del Cacciatore | +6% danni |
| Pane di Brina | +10% rigenerazione del mana |

### Come nasce l'elenco

1. `crates/content/build.rs` legge le cartelle dei contenuti e trova gli
   attributi.
2. Scrive gli enum `SpellId`, `StatusId`, `ItemId`, `NpcId`, `MarketId` e `ActorKind`, con
   `ALL`, `def()`, `key()` e `from_key()`, in ordine alfabetico di `key`.
3. L'attributo, in `crates/macros`, crea la scheda e la controlla.

Il resto del gioco usa `SpellId::FireBreath` come un enum normale.

### Cosa blocca la compilazione

| Errore | Messaggio |
|---|---|
| Riga `mod` dimenticata | `` `pub mod strike;` is missing in crates/content/src/spells/sword/mod.rs `` |
| Due contenuti con la stessa `key` | ``the key `heal` in src/spells/sword/strike.rs is already used`` |
| Campo obbligatorio mancante | ``missing `cooldown` `` |
| Campo scritto male | ``struct `ActorDef` has no field named `sped` `` |
| Gruppi di spell sbagliati | `a weapon needs three groups of spells, helmet, armor and shoes one, a mount three or none, the rest none` |
| Arma senza attacco automatico | ``weapons and animals that fight need an `attack`, and nothing else has one`` |
| Tier mancante o di troppo | ``weapons, clothes, tools and gathered materials have a `tier` from 1 to 3, the rest none`` |
| Due materiali per la stessa origine e tier | `one material for each source and tier` |
| Ricetta scritta male | ``expected a list like `[(Ore, 8), (Wood, 2)]` `` |
| Ingrediente con quantità zero | `an ingredient with a count of zero` |
| Ingrediente ripetuto | `the same ingredient twice` |
| Più di quattro ingredienti | `too many ingredients` |
| Ricetta su un materiale | `a material cannot be crafted` |
| Ingrediente che non è un materiale | `a recipe can ask only for materials` |
| Probabilità di un bottino sbagliata | ``  `loot`: the chance goes from more than 0 to 100  `` |
| Quantità su ciò che non si somma | ``  `loot`: only materials have `times`  `` |
| Gold con il minimo sopra il massimo | ``  `gold`: the least is over the most  `` |
| Gold senza Fama, o il contrario | ``who leaves `gold` gives `fame` too, and nobody else does`` |
| `gives` su un oggetto che si indossa o si raccoglie | ``what has `gives` is neither worn nor gathered`` |
| `persist_death` su un effetto che non si può salvare | ``with `persist_death` only the time left is saved: …`` |
| Fee di un mercato sbagliata | `` `fee` is a percentage from 0 to 50 `` |
| NPC con un mercato e un altro mestiere | ``who `opens` a market does nothing else`` |
| NPC che vende e fa un altro mestiere | ``who `sells` does nothing else`` |
| Prezzo scritto male | ``expected a list like `[(Horse, 200)]` `` |
| Prezzo zero | `something on sale for nothing` |
| Oggetto che resta al personaggio ma si può vendere o creare | ``what is `bound` is worn, nobody crafts it and it needs `tradable = false` `` |
| Oggetto al posto di una spell | ``no variant … named `RunicSabre` found for enum `SpellId` `` |
| Spell senza passi né movimento | `a spell needs at least one step` |
| Danno senza tipo | ``a spell that deals damage needs a `school` `` |
| Spell mirata senza `range` | ``a spell has a `range` only if it aims at a unit or at the ground, or flies`` |
| Stordimento troppo lungo | `a stun lasts at most 2 seconds` |
| Spell o effetto senza suono o icona | ``non-exhaustive patterns: `SpellId::RunicSpin` not covered`` |
| Arma senza immagine in mano | ``a weapon is missing from `WEAPONS` in tools/atlas`` |
| Cavalcatura senza immagini | ``a mount is missing from `MOUNTS` in tools/atlas`` |

## Cartelle

```text
apps/
  client/     avvio del gioco, con assets/
  server/     avvio del server
crates/
  macros/     gli attributi
  content/    schede e contenuti
  rules/      regole del gioco, uguali per tutti
  client/     disegno, interfaccia, suoni, comandi, collegamento
  server/     accessi, personaggi salvati, PostgreSQL
tools/
  atlas/  sounds/
```

```text
macros → content → rules → crates/client → apps/client
                         → crates/server → apps/server
```

Le dipendenze vanno in una sola direzione. `rules` e `client` restano una crate
ciascuna: le loro cartelle si usano a vicenda, per esempio `combat` legge la
posizione da `actors` e `actors` chiede le spell a `combat`, e Cargo rifiuta le
dipendenze in cerchio. Si possono dividere sciogliendo prima quei legami.

## Regole per i personaggi già salvati

* Le `key` di oggetti e mercati e gli slot pubblicati non cambiano, e nemmeno le `key`
  delle spell che si possono scegliere: la scelta è salvata per nome. L'ordine
  invece è libero. Lo controlla `crates/content/tests/published.rs`.
* Una spell tolta da un oggetto non blocca nessuno: chi l'aveva scelta trova la
  prima del gruppo.
* Le posizioni negli enum possono cambiare: viaggiano in rete, ma non si
  salvano.
* Client e server confrontano un'impronta di tutte le schede, ricette comprese. Se i
  valori sono diversi il collegamento è rifiutato, perché il client calcola da solo
  tempi e aree. La mappa non è nell'impronta: chi la cambia, artigiani compresi,
  cambia `PROTOCOL` in `crates/rules/src/net.rs`.

## Limiti accettati

* Il generatore legge il testo dei file: un contenuto creato da un'altra macro o
  acceso con `#[cfg]` non viene visto.
* Fasi, arena e seconda metà dello scontro con il drago restano codice suo.
* Un tipo nuovo di effetto richiede codice nuovo in `rules`. Scatti, spinte,
  proiettili e canalizzazioni ci sono già.

## Alternative scartate

* **Registrazione automatica all'avvio.** Un contenuto poteva sparire senza
  errori, e chi lo possedeva non sarebbe più entrato.
* **Costanti e un enum con una derive macro.** L'elenco restava scritto a mano.
* **File RON o JSON.** I controlli arriverebbero solo all'avvio.
* **Una crate per ogni gruppo di regole.** Non compila finché ci sono dipendenze
  in cerchio.
