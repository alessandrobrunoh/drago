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

Oggetti, spell, stati e personaggi sono struct con un attributo che ne contiene
i valori. L'elenco completo nasce durante la compilazione.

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

### Come nasce l'elenco

1. `crates/content/build.rs` legge le cartelle dei contenuti e trova gli
   attributi.
2. Scrive gli enum `SpellId`, `StatusId`, `ItemId` e `ActorKind`, con `ALL`,
   `def()`, `key()` e `from_key()`, in ordine alfabetico di `key`.
3. L'attributo, in `crates/macros`, crea la scheda e la controlla.

Il resto del gioco usa `SpellId::FireBreath` come un enum normale.

### Cosa blocca la compilazione

| Errore | Messaggio |
|---|---|
| Riga `mod` dimenticata | `` `pub mod slash;` is missing in crates/content/src/spells/sword/mod.rs `` |
| Due contenuti con la stessa `key` | ``the key `heal` in src/spells/sword/slash.rs is already used`` |
| Campo obbligatorio mancante | ``missing `cooldown` `` |
| Campo scritto male | ``struct `ActorDef` has no field named `sped` `` |
| Gruppi di spell sbagliati | `a weapon needs three groups of spells, helmet, armor and shoes one, a mount three or none` |
| Arma senza attacco automatico | ``weapons and animals that fight need an `attack`, and nothing else has one`` |
| Oggetto al posto di una spell | ``no variant … named `Sword` found for enum `SpellId` `` |
| Spell senza passi né movimento | `a spell needs at least one step` |
| Danno senza tipo | ``a spell that deals damage needs a `school` `` |
| Spell mirata senza `range` | ``a spell has a `range` only if it aims at a unit or at the ground, or flies`` |
| Stordimento troppo lungo | `a stun lasts at most 1.8 seconds` |
| Spell o effetto senza suono o icona | ``non-exhaustive patterns: `SpellId::Spin` not covered`` |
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

* Le `key` degli oggetti e gli slot pubblicati non cambiano, e nemmeno le `key`
  delle spell che si possono scegliere: la scelta è salvata per nome. L'ordine
  invece è libero. Lo controlla `crates/content/tests/published.rs`.
* Una spell tolta da un oggetto non blocca nessuno: chi l'aveva scelta trova la
  prima del gruppo.
* Le posizioni negli enum possono cambiare: viaggiano in rete, ma non si
  salvano.
* Client e server confrontano un'impronta di tutte le schede. Se i valori sono
  diversi il collegamento è rifiutato, perché il client calcola da solo tempi e
  aree.

## Limiti accettati

* Il generatore legge il testo dei file: un contenuto creato da un'altra macro o
  acceso con `#[cfg]` non viene visto.
* Fasi, arena e seconda metà dello scontro con il drago restano codice suo.
* Il bottino resta un solo tiro uguale per tutti i nemici: una probabilità per
  ogni nemico cambierebbe il gioco.
* Un tipo nuovo di effetto richiede codice nuovo in `rules`. Scatti, spinte,
  proiettili e canalizzazioni ci sono già.

## Alternative scartate

* **Registrazione automatica all'avvio.** Un contenuto poteva sparire senza
  errori, e chi lo possedeva non sarebbe più entrato.
* **Costanti e un enum con una derive macro.** L'elenco restava scritto a mano.
* **File RON o JSON.** I controlli arriverebbero solo all'avvio.
* **Una crate per ogni gruppo di regole.** Non compila finché ci sono dipendenze
  in cerchio.
