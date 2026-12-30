# Fama, scheda del personaggio e scritte sopra la testa

## Che cosa deve succedere

1. Un clic sul proprio profilo, in alto a sinistra, apre al centro la scheda del
   personaggio con statistiche, Gold e Fama.
2. La Fama parte da 0, si guadagna uccidendo nemici, non si perde mai e resta
   salvata. Per ora non serve a niente.
3. Un oggetto nuovo, gratis da Oreste, ha il pulsante **Usa** nelle sue
   informazioni: si consuma e dà +50% di Fama per un'ora.
4. Quando si guadagnano Fama o Gold, sopra la propria testa compare `+300.000`
   con un'icona. Sale per poco e svanisce.

## Decisioni prese con l'utente

- I numeri si scrivono per intero: `300.000`, mai `300k`.
- I buff che restano dopo la morte si dichiarano con `persist_death` nella loro
  scheda.
- La Fama di un nemico si **divide** tra il gruppo.
- I personaggi già salvati partono da 0 e non perdono niente.
- I test di questo lavoro si scrivono e si lanciano subito, senza aspettare un
  altro via. Si sistemano anche quelli che fallivano già.

## Regole precise

### Chi prende la Fama

- Partecipa chi è nella [`Threat`](../../crates/rules/src/actors/threat.rs#L29) del
  nemico: chi l'ha ferito, provocato, o ha curato chi lo combatteva.
- Per ogni partecipante in un gruppo contano anche i compagni con lo stesso
  `Party` entro `FAME_RANGE` (30 caselle) dal nemico, pure se non l'hanno toccato.
  Due copie di un dungeon distano almeno 32 caselle.
- Chi è morto o non è più nel mondo non conta, e non riduce la parte degli altri.
- La Fama si divide in parti uguali per testa: `fama / persone`, arrotondata per
  difetto, almeno 1. Due gruppi sullo stesso nemico si dividono la stessa somma.
- Il +50% si applica dopo, solo alla parte di chi ha il buff, arrotondato per
  difetto.
- I nemici con `Called`, da `/spawn` o chiamati da un boss, non danno niente.

### Quanta Fama

| Nemico | Fama |
|---|---|
| `Moth` | 40 |
| `Grub` | 60 |
| `Goblin`, `Snuffer` | 100 |
| `Archer`, `Bloat`, `Leech` | 150 |
| `Shaman`, `Keeper`, le cinque maschere | 250 |
| `Heart`, `GreatMoth`, `Faceless` | 5.000 |
| `Dragon` | 20.000 |
| `Reflection` | niente, come per il Gold |

### Il buff

- Dura 3600 secondi. Il tempo passa solo mentre il personaggio è nel mondo.
- Un secondo oggetto riporta il tempo a un'ora. I bonus non si sommano.
- Non si può togliere con `purge()` e resta dopo la morte, dopo una battaglia,
  uscendo dal gioco e riavviando il server.
- Si può usare anche in combattimento, mai da morti.

## Lavori

Stato della realizzazione: sezioni 1–6 implementate, test della sezione 7
scritti. Per la partecipazione si usa `Threat::of` già disponibile, senza
aggiungere un altro metodo. Il vincolo di distanza fra copie è verificato in
`dungeons/slots.rs`. La migrazione è stata provata solo sulla copia temporanea.

### 0. Punto di partenza

- [x] Commit di partenza: `884bc4c`, ramo `main`, uguale a `origin/main`.
      Cartella pulita, tranne `design_draft.md` e questo file, che non si salvano
      su git.
- [ ] Lanciare tutti i test e clippy **prima** delle modifiche e annotare che cosa
      fallisce già, per distinguerlo da ciò che si rompe dopo.

### 1. Contenuti (`crates/content`, `crates/macros`)

- [ ] [`definition/actor.rs`](../../crates/content/src/definition/actor.rs): campo
      `fame: u32` in `ActorDef`, zero di base. `check()` pretende che chi lascia
      Gold dia anche Fama, e viceversa, così nessuno può dimenticarla. Restano a
      zero il giocatore e `Reflection`, che è sempre chiamato dal suo boss.
- [ ] Le 18 schede `#[enemy]` che hanno `gold`, in
      [`actors/`](../../crates/content/src/actors/goblin.rs): `fame = N`, dalla tabella.
- [ ] [`definition/status.rs`](../../crates/content/src/definition/status.rs):
      - `fame: f32`, parte di Fama in più, contata tra i `changes` di `check()`;
      - `persist_death: bool`, falso di base. `check()` lo accetta solo su un buff
        con `cleansable = false`, senza `tick` e senza `shield`: ciò che si salva è
        solo quale buff e quanto tempo resta.
- [ ] [`definition/describe.rs`](../../crates/content/src/definition/describe.rs#L241):
      la voce «Fama guadagnata +50%».
- [ ] [`statuses/buffs/mod.rs`](../../crates/content/src/statuses/buffs/mod.rs): `Renowned`,
      «Fama dell'eroe», `key = "renowned"`, `duration = 3600.0`, `fame = 0.5`,
      `cleansable = false`, `persist_death = true`.
- [ ] [`definition/item.rs`](../../crates/content/src/definition/item.rs): campo
      `gives: Option<StatusId>` e base `CONSUMABLE`. `check()`: chi ha `gives` non
      ha `slot`, `source`, `tier`, `spells`, né ricetta.
- [ ] [`crates/macros/src/lib.rs`](../../crates/macros/src/lib.rs#L91) e
      [`build.rs`](../../crates/content/build.rs): attributo `#[consumable]` nella
      famiglia degli oggetti, con lo stesso codice degli altri.
- [ ] Nuovo `crates/content/src/items/consumables/`: `FameElixir`, «Elisir della
      Fama», `key = "fame_elixir"`, `gives = Renowned`, `tradable = false`.
- [ ] [`items/mod.rs`](../../crates/content/src/items/mod.rs#L75) `is_made_by`: chi
      crea gratis dà anche ciò che ha `gives`, come fa già con gli animali.

### 2. Regole (`crates/rules`)

- [ ] Nuovo `fame.rs`: componente `Fame(u64)` che parte da 0 e somma senza
      superare il massimo, e il sistema `earn`, che legge `Died` in un posto solo
      per nemici, boss dei dungeon e drago. Va in `GameSet::Aftermath`, prima di
      [`remove_dead`](../../crates/rules/src/actors/enemies.rs#L388). La `Threat`
      dell'ultimo colpo c'è già: `add_threat` viene
      [prima di `mark_dead`](../../crates/rules/src/combat/mod.rs#L62).
- [ ] [`config.rs`](../../crates/rules/src/config.rs): `FAME_RANGE`. Le copie dei
      dungeon stanno in posti diversi della mappa: la distanza basta a separarle,
      e un test lo verifica.
- [ ] [`actors/threat.rs`](../../crates/rules/src/actors/threat.rs): un modo per
      leggere chi c'è dentro, senza poterlo cambiare.
- [ ] [`combat/status.rs`](../../crates/rules/src/combat/status.rs#L290):
      - `clear()` conserva i buff con `persist_death`. Vale così per
        [rinascita](../../crates/rules/src/actors/player/respawn.rs#L104) e
        [battaglia](../../crates/rules/src/battle/people.rs#L161) senza toccarle;
      - `lasting()` elenca i buff da salvare con i secondi rimasti, e `restore()`
        li rimette con la durata intera, o l'icona sembrerebbe appena iniziata;
      - `fame_multiplier()`.
- [ ] [`items/inventory.rs`](../../crates/rules/src/items/inventory.rs#L323): `use_one`
      toglie **un** pezzo da un mucchio della borsa. `take_from` toglierebbe tutto
      il mucchio.
- [ ] [`items/inventory.rs`](../../crates/rules/src/items/inventory.rs#L263)
      `deposit_materials`: non porta via i consumabili, che non sono materiali.
- [ ] [`actors/player/mod.rs`](../../crates/rules/src/actors/player/mod.rs#L46):
      `PlayerCommand::Consume { place, item }`, e `Fame` con i buff salvati in
      `NewPlayer`.
- [ ] [`actors/player/commands.rs`](../../crates/rules/src/actors/player/commands.rs#L208):
      gestire `Consume` dopo il ramo dei morti. Solo da `Place::Bag`, solo se
      l'oggetto è ancora quello e ha `gives`. Pezzo tolto e buff dato nello stesso
      passo. `Statuses` va in una tupla interna: la query è già a 15 elementi.
- [ ] [`net.rs`](../../crates/rules/src/net.rs#L84): replicare `Fame` solo al suo
      proprietario. `Scope` di `Controller` ha già 10 componenti, il massimo di
      `bevy_replicon` 0.45.11: serve un secondo filtro con `SingleComponent<Fame>`,
      messo da `place_things` quando cambia il proprietario e prima dell'invio.
      `PROTOCOL` non cambia: la mappa è la stessa, e ciò che si invia e le schede
      si confrontano già da soli.

### 3. Salvataggi (`crates/server`)

- [ ] Nuova `migrations/0008_fame.sql`: `characters.fame bigint NOT NULL DEFAULT 0
      CHECK (fame >= 0)` e tabella `character_statuses (owner, kind, seconds)` con
      chiave `(owner, kind)` e `seconds > 0`.
- [ ] [`people.rs`](../../crates/server/src/people.rs#L40): `Character` porta Fama e buff
      con `persist_death`, in `of()` e `into_player()`.
- [ ] [`storage.rs`](../../crates/server/src/storage.rs#L424) `write_characters` e
      `load`: Fama e buff scritti nella stessa transazione degli oggetti. Un buff
      che il gioco non conosce più si ignora: non deve impedire l'ingresso.
- [ ] [`records.rs`](../../crates/server/src/records.rs#L181): leggere i nuovi dati, ma
      **senza** salvare a ogni uccisione. La Fama va nel salvataggio di ogni 30
      secondi e in quello dell'uscita. Usare l'oggetto cambia l'inventario, quindi
      oggetto consumato e buff si salvano subito e insieme.

### 4. Disegni (`tools/atlas`)

- [ ] [`icons.rs`](../../tools/atlas/src/icons.rs#L111) e
      [`main.rs`](../../tools/atlas/src/main.rs#L262): `FAME_ICON`, l'icona di `Renowned`
      e quella di `FameElixir`, in un elenco di consumabili dopo gli altri.
- [ ] Rigenerare le immagini e `crates/client/src/render/frames.rs`, e guardare le
      tre icone.

### 5. Interfaccia (`crates/client`)

- [ ] [`ui/mod.rs`](../../crates/client/src/ui/mod.rs#L196): `number_text(u64)`, con i
      punti delle migliaia, estratto da `gold_text`.
- [ ] [`ui/badges.rs`](../../crates/client/src/ui/badges.rs#L110): solo il **proprio**
      profilo riceve il clic, si illumina al passaggio, e apre o chiude la scheda.
      Il personaggio non deve camminare. Quello del personaggio selezionato resta
      com'è.
- [ ] [`ui/stats.rs`](../../crates/client/src/ui/stats.rs#L70): scheda al centro con
      ritratto, nome, Gold e Fama con icona, statistiche in gruppi (attacco,
      difesa, movimento) e da dove vengono. Con l'inventario aperto si sposta a
      sinistra, dove sta oggi, per confrontare l'equipaggiamento. Il pulsante «i»
      apre questa stessa finestra.
- [ ] [`ui/inventory/view.rs`](../../crates/client/src/ui/inventory/view.rs#L232) e
      [`hands.rs`](../../crates/client/src/ui/inventory/hands.rs#L83): pulsante **Usa**
      sotto le informazioni di un oggetto con `gives`, solo dalla borsa.
- [ ] [`ui/item_card.rs`](../../crates/client/src/ui/item_card.rs#L45): «Consumabile» al
      posto di «Materiale», con effetto e durata. Senza la frase «Si trova solo
      nella cassa del drago».
- [ ] [`ui/statuses.rs`](../../crates/client/src/ui/statuses.rs#L207): oltre il minuto il
      tempo si legge «59 min», non «3540,0 s».
- [ ] Nuovo `render/effects/gains.rs`, registrato in
      [`effects/mod.rs`](../../crates/client/src/render/effects/mod.rs): `+N` e icona
      sopra la propria testa.
      - Confronta Fama e Gold con quelli di prima: solo gli aumenti, mai il primo
        valore ricevuto entrando nel gioco.
      - Guadagni dello stesso tipo ravvicinati si sommano nella stessa scritta.
      - Fama e Gold insieme stanno su due righe, in colori diversi.
      - Dura 1,6 secondi. Riusa il movimento dei
        [numeri che ci sono già](../../crates/client/src/render/effects/numbers.rs), con
        una durata per scritta.
      - Non dipende dall'impostazione che nasconde i numeri dei danni.

### 6. Documenti

- [ ] [`content.md`](../../docs/designs/content.md),
      [`combattimento.md`](../../docs/designs/combattimento.md),
      [`loot.md`](../../docs/designs/loot.md),
      [`multiplayer.md`](../../docs/designs/multiplayer.md): `fame`, `persist_death`,
      `#[consumable]`, divisione nel gruppo, salvataggio.

### 7. Test nuovi

- [ ] `crates/rules/tests/fame.rs`:
      - un goblin ucciso da soli dà 100;
      - gruppo di due vicini: 50 ciascuno, anche a chi non ha colpito;
      - compagno oltre `FAME_RANGE`, morto o in un'altra copia: niente, e la parte
        degli altri non cala;
      - due persone senza gruppo si dividono la Fama; un curatore prende la sua;
      - il buff conta solo per chi lo ha;
      - un nemico `Called` non dà niente; boss e drago la danno una volta sola;
      - un nemico abbattuto con un solo colpo dà la Fama.
- [ ] `crates/rules/tests/`, uso dell'oggetto: ne consuma uno solo da un mucchio,
      il secondo riporta a un'ora, da morti e con un posto sbagliato non fa niente.
- [ ] `crates/rules/tests/status.rs`: morte, battaglia e `purge()` lasciano
      `Renowned` e tolgono gli altri buff.
- [ ] `crates/rules/tests/crafting.rs`: Oreste dà l'elisir, gli altri artigiani no.
- [ ] `crates/content/tests/published.rs`: la nuova `key` nell'elenco fisso.
- [ ] `crates/server/tests/storage.rs`: Fama e buff riletti uguali; un personaggio
      di prima della migrazione parte da 0 e conserva tutto; un buff sconosciuto
      non impedisce l'ingresso.
- [ ] `crates/client/tests/online/`: dopo un riavvio Fama e tempo del buff ci sono
      ancora; gli altri giocatori non ricevono la mia Fama.
- [ ] `crates/client/tests/interface.rs`: il clic sul profilo apre la scheda al
      centro senza muovere il personaggio; **Usa** funziona; i guadagni mostrano
      `+300.000` e non compaiono entrando nel gioco. Aggiornare i test della
      finestra che c'era.

### 8. Verifica

- [ ] Sistemare i test che fallivano già e i due errori di clippy, in
      `crates/client/src/render/harvest_label.rs` e
      `crates/client/tests/online/market.rs`. Commit separato dalla Fama.
- [ ] `cargo fmt --all --check`, clippy con `-D warnings`, tutti i test del gioco,
      più quelli di `tools/atlas`.
- [x] Migrazione su PostgreSQL temporaneo da `database-before-market.sql`:
      dopo la 0008 entrambi i personaggi hanno Fama 0 e tutte le colonne
      precedenti sono identiche. Il database vero non è stato toccato.
- [x] Scheda, elisir, icone e guadagni controllati nelle scene di `snapshot`.

## Escluso

- Usi della Fama, classifiche, livelli.
- Ricetta dell'elisir, suoni nuovi, Fama per raccolta o altri giocatori uccisi.
- L'elenco in basso a destra degli oggetti raccolti resta com'è.
- Fama degli altri: nessuno la vede, neanche ispezionando.
- Push su GitHub e aggiornamento del server: solo se richiesti.

## Rischi e assunzioni

- Il controllo iniziale ha rilevato 16 test falliti, non 15.
- `[⏳ ACK]` Chi non è nel gruppo e dà un solo colpo prende una parte intera. Se
  diventa un disturbo si passerà alla divisione secondo il contributo.
- `[⏳ ACK]` Se il server si interrompe di colpo si perdono al massimo 30 secondi
  di Fama. Oggetti e Gold restano salvati a ogni cambio.
- `[⏳ ACK]` La scheda al centro copre il gioco mentre si combatte. Si chiude con
  Esc, con la X o con un altro clic sul profilo.

---

### 🔍 Assumption Lifecycle Legend:

- `[⚠️ UNVERIFIED]`: Siloed external contract. Requires indisputable evidence to
  verify.
- `[⏳ ACK]`: Acknowledged assumption. Factual evidence unavailable; risk accepted
  and opaque-box empirical test strictly scheduled.
