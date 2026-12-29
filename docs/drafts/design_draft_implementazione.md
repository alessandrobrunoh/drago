# Piano di implementazione: armi con le rune, armature, ispezione e KO

*   **Status:** Draft
*   **Date:** 2026-12-26
*   **Fonti primarie:** [design_draft_pietre.md](design_draft_pietre.md), [design_draft_ko.md](design_draft_ko.md), [docs/designs/loot.md](../../docs/designs/loot.md), stato reale del workspace `drago`.
*   **Documenti collegati:** [design_draft_economia_rune.md](design_draft_economia_rune.md) (dettagli su economia, Gold, rarità, durabilità, prezzi NPC e mercato).

> **Perimetro e priorità:** la priorità assoluta è portare in gioco **subito** le armi con le rune accanto alle armi classiche per provarle e confrontarle. L'espansione dell'arena è **esclusa** da questo piano e non costituisce dipendenza per nessuna fase. Economia completa e KO/full-loot restano tracciati in fasi separate e non bloccano il percorso minimo giocabile delle armi.

--------------------------------------------------------------------------------

## 1. Sintesi esecutiva e Percorso Minimo Giocabile (Fast-Track Armi)

Per evitare che il confronto fra armi classiche e armi runiche resti bloccato in attesa del mercato/Gold o del sistema KO, l'implementazione è divisa in **due binari**:

1.  **Percorso Minimo Giocabile Immediato (Fasi 0 → 4A):** porta in gioco e rende provabili fianco a fianco tutte e 6 le armi runiche, le 3 rune (Fire, Pietra, Holy), le 24 spell (96 varianti inclusa `plain`), le nuove regole di scudo/penetrazione/controlli, le 9 armature a 3 spell e la leggibilità visiva di base — **senza aspettare Gold, mercato, rarità, durabilità, Agata/Selce/Martino a pagamento o KO**.
2.  **Completamento Completo (Fasi 4B → 6):** aggiunge finestra di ispezione, economia/rarità/durabilità/NPC (in raccordo con [design_draft_economia_rune.md](design_draft_economia_rune.md)) e la traccia indipendente di KO/respawn/resoconto danni/full-loot.

```mermaid
flowchart TD
    F0["Fase 0: Consolida cooldown per tasto già modificati"] --> F1["Fase 1: Catalogo u16 + macro rune/category/spell"]
    F1 --> F2["Fase 2: Motore spell, Scudo→Difese→Vita, Action, CC"]
    F2 --> F3["Fase 3: Contenuti MVP (3 rune, 6 armi, 24 spell, armature 3 spell)"]
    F3 --> F4A["Fase 4A: VFX/UI essenziali + provvista test gratuita da Oreste"]
    F4A --> MVP(["TRAGUARDO MVP: Confronto giocabile subito (Classiche vs Runiche)"])
    MVP --> F4B["Fase 4B: Finestra di Ispezione e rifinitura HUD/Audio"]
    MVP --> F5["Fase 5: Economia rune, Rarità, Durabilità, Agata/Selce/Martino"]
    F0 --> F6["Fase 6 (Indipendente): KO, Esecuzione, Respawn manuale, Resoconto, Loot"]
    MVP --> DEC["Decisione giocata → Checklist rimozione Classiche O Runiche"]
```

### Come funziona la provvista immediata di prova nel Percorso Minimo (senza Gold)

*   **Armi runiche gratis da Oreste (`FreeCrafter`):** già esistente in `crates/content/src/npcs/free_crafter.rs` e `crates/rules/src/items/crafting.rs`. Le 6 armi runiche (tier 1–3) hanno `recipe` regolare (quindi appaiono sia da Bruna con materiali sia gratis da Oreste).
*   **Rune di prova gratis da Oreste (modalità playtest temporanea):** finché non entra la Fase 5 con Gold e Agata, Oreste espone le 3 rune come oggetti ottenibili gratis, e il giocatore può incastonare la prima runa (e, solo in modalità prova pre-Selce o presso Oreste, sostituirla liberamente fuori combattimento). Quando entra la Fase 5, si rimuovono le rune dal catalogo gratuito di Oreste e restano solo da Agata/Selce.
*   **Campi su `Item` già predisposti:** in Fase 1/3 si aggiunge `rune: Option<RuneId>` su `Item` con default `None` (e `rune_broken: false`, `rarity: Rarity::Normal`, `durability_bps: 10_000` o aggiunti in Fase 5 con `#[serde(default)]` e colonne SQL con `DEFAULT`), così nessun salvataggio di test va buttato passando da MVP a Fase 5.

--------------------------------------------------------------------------------

## 2. Stato attuale del codice reale (Baseline)

Prima di scrivere nuovo codice, il workspace contiene già modifiche non committate e non testate che incidono direttamente sul piano.

### 2.1 Modifiche già presenti nel working tree (non ancora verificate)

| File reale modificato | Modifica presente | Impatto sul piano |
|---|---|---|
| `crates/rules/src/combat/cast/mod.rs` | `Cooldowns` riscritto da `HashMap<SpellId, f32>` a `{ has_keys: bool, clocks: HashMap<Owner, Clock> }` con `Owner::{Spell(SpellId), Key(Slot, u8)}`, `Clock { left, total }`, `of_keys()`, `share_left()`. | Realizza gran parte di *«L'attesa è del tasto»* (`design_draft_pietre.md`), ma **manca** ancora un metodo `start_for(spell, seconds)` necessario per `recast` (`Danza`: 14/22/30s) e per `toggle` (`Alone`: attesa alla disattivazione). |
| `crates/rules/src/combat/cast/start.rs` | `tick_cooldowns` aggiornato su `!cooldowns.clocks.is_empty()`. | Coerente; andrà esteso per `recast`, `toggle`, `even_while`, `held`, `Path`. |
| `crates/rules/src/items/inventory.rs` | Aggiunto `pub fn source_of(spell: SpellId) -> Option<(Slot, u8)>` tramite `LazyLock<HashMap<...>>` su `ItemId::ALL`. | Attenzione: oggi assume che ogni `SpellId` appartenga a un solo `(Slot, group)` in tutto il catalogo (controllato dal nuovo test `every_spell_is_always_on_the_same_key`). Le nuove spell runiche sono disgiunte dalle classiche e dai mount, quindi rispettano l'invariante; va verificato che nessuna spell venga condivisa tra slot diversi (es. mount e armi). |
| `crates/rules/src/actors/player/mod.rs` | `NewPlayer::into_bundle` imposta `actor.cooldowns = Cooldowns::of_keys()`. | Verifica che tutti gli spawn giocatore (singleplayer, server, battle, test harness) passino da `NewPlayer`. |
| `crates/client/src/ui/hud/update.rs` | `update_spells` usa `cooldowns.share_left(spell)` al posto di `seconds / spell.def().cooldown`. | Mantiene coerente la barra radiale/ombra quando si scambia spell su un tasto già in ricarica. |
| `apps/client/examples/trailer.rs` | Aggiornato `Cooldowns::of_keys()`. | Esempio allineato. |
| `crates/rules/tests/inventory.rs` | Nuovi test `a_spell_on_the_same_key_waits_for_the_one_before` e `every_spell_is_always_on_the_same_key`. | **Non ancora eseguiti** (`cargo test` da lanciare in Fase 0). |
| `crates/content/src/actors/{archer,bloat,goblin,grub,keeper,leech,masquerade,moth,shaman,snuffer}.rs`, `crates/rules/tests/balance.rs` | Ribilanciamento statistiche nemici + nuovo test esplorativo `probe()`. | Verificare se `probe()` deve restare o diventare `#[ignore]` prima di consolidare la baseline, e controllare l'impatto sui test di bilanciamento esistenti. |
| `docs/designs/combattimento.md`, `docs/designs/loot.md` | Documentazione allineata a cooldown per tasto e KO/full-loot. | Già aggiornate. |

### 2.2 Vincoli architetturali chiave nel codice reale

*   **Limite a 256 voci nei cataloghi:** `crates/content/build.rs` genera tutti e 7 gli enum (`SpellId`, `StatusId`, `ItemId`, `NpcId`, `ActorKind`, `DungeonId`, `MapId`) con `#[repr(u8)]`. Inoltre `crates/content/src/definition/item.rs` (riga 257) e `crates/content/src/items/mod.rs` (riga 116) fanno `as u8` su `ItemId`. Con 204+ spell esistenti e nuove spell/oggetti in arrivo, il tetto di 256 va portato a `#[repr(u16)]` (65.536) subito in Fase 1.
*   **Ordine attuale dei danni:** in `crates/rules/src/combat/effects.rs` (`fn damage`, righe 475–516), oggi il danno moltiplica prima `taken_multiplier`, poi `defence_multiplier`, poi focus/escalation PvP, e solo alla fine chiama `take(&mut target, amount)` che consuma lo scudo. La bozza richiede di invertire l'ordine: `colpo pieno → scudo → (resto × taken × difesa con penetrazione) → vita`.
*   **Persistenza rigorosa su PostgreSQL:** in `crates/server/src/storage.rs` (`read_item`, riga 299), un `ItemId::from_key(&kind)` sconosciuto **blocca il login** (`Err(unknown("item", kind))`) per evitare di cancellare oggetti al salvataggio successivo. Le spell mancanti invece ripiegano sulla prima del gruppo (riga 311). Questo vincolo è centrale per la checklist di rimozione senza perdita dati (§ 5).
*   **Protocollo e visibilità di rete:** `crates/rules/src/net.rs` usa `bevy_replicon` con `ProtocolHasher` + `drago_content::fingerprint()` + `PROTOCOL: u64 = 0x0D2A_7005`. Il `VisibilityFilter` di `Controller` nasconde agli altri giocatori `Inventory`, `Sheet`, `Cooldowns`, `Order`, `Calling`, `Near`, `AtCrafter`, `AtVault`; `Spot` filtra per chunk (`VIEW_RADIUS = 2`); `Veil` filtra entità per lista esplicita di client (pattern riutilizzabile per `Trappola` nascosta entro 3 caselle!).
*   **Spell classiche condivise con nemici/dungeon:** i file in `crates/content/src/actors/` riferiscono direttamente 23 spell oggi definite nelle cartelle delle armi/armature classiche (mappate esattamente in § 5.2).

--------------------------------------------------------------------------------

## 3. Piano completo e ordinato per fasi

### Fase 0 — Verifica e consolidamento della baseline (cooldown per tasto)

**Obiettivo:** validare le modifiche già nel working tree e chiudere i casi limite di `Cooldowns` prima di innestare il motore runico.

**Dipendenze:** nessuna.

**Interventi:**
1.  Eseguire la suite esistente sui cooldown e sull'inventario, verificando anche che `crates/rules/tests/balance.rs` (`probe`) e i valori aggiornati dei nemici non rompano gli invariant test.
2.  Verificare tutti i punti che creano o resettano `Cooldowns` (`NewPlayer`, `respawn.rs`, `battle/people.rs`, `crates/rules/tests/common/mod.rs`, `crates/server/src/people.rs`) per assicurare che `has_keys = true` non si perda mai dopo respawn o ingresso/uscita battaglia.
3.  Aggiungere a `Cooldowns` (in `crates/rules/src/combat/cast/mod.rs`) un metodo `start_for(&mut self, spell: SpellId, seconds: f32)` che avvia il timer sul tasto per una durata esplicita (servirà per `recast` su Danza e per `toggle` su Alone). Gestire in modo esplicito il caso `total <= 0.0` in `share_left`.
4.  Decidere (e rendere configurabile in `config.rs`) se in città i cooldown sul tasto si azzerano come mitigazione del punto debole #26 di `design_draft_pietre.md`.

**File reali vs proposti:**

| File | Tipo | Azione |
|---|---|---|
| `crates/rules/src/combat/cast/mod.rs` | Reale (già modificato) | Aggiungere `start_for`, guardia `total > 0.0` in `share_left`, verificare serializzazione `Owner`/`Clock`. |
| `crates/rules/src/combat/cast/start.rs` | Reale (già modificato) | Verificare interazione con `tick_cooldowns` e invio replicazione allo start. |
| `crates/rules/src/items/inventory.rs` | Reale (già modificato) | Verificare `source_of` su mount vs armi; aggiungere supporto futuro a `#[category]`. |
| `crates/rules/src/actors/player/mod.rs`, `respawn.rs`, `crates/rules/src/battle/people.rs` | Reali | Verificare preservazione `has_keys = true` dopo `clear()` / respawn / battaglia. |
| `crates/client/src/ui/hud/update.rs` | Reale (già modificato) | Verificare rendering ombra cooldown dopo cambio arma/spell. |
| `crates/rules/tests/inventory.rs` | Reale (già modificato) | Eseguire e integrare test per: rimozione/ri-equipaggiamento arma (attesa continua), nemici con attesa per spell (non per tasto), `start_for`. |

**Criteri verificabili:**
*   `cargo test -p drago-rules --test inventory` passa al 100%, inclusi CUJ 5l (`a_spell_on_the_same_key_waits_for_the_one_before`) ed `every_spell_is_always_on_the_same_key`.
*   `cargo test -p drago-rules` e `cargo test -p drago-client` compilano e passano senza regressioni.
*   In partita locale, lanciando una W da 12s e cambiando spell o arma dopo 2s, la barra HUD mostra 10s rimanenti con frazione `10/12` e non `10/nuovo_cooldown`.

---

### Fase 1 — Sblocco catalogo (`u16`), macro e schema definizioni (`drago-macros`, `drago-content`)

**Obiettivo:** estendere il linguaggio dichiarativo in modo retrocompatibile così che le 204 spell e le 36 armi esistenti compilino senza modifiche, mentre il compilatore impone tutte le regole delle nuove armi, rune e rami.

**Dipendenze:** Fase 0.

**Interventi:**
1.  **Limite 65.536:** in `crates/content/build.rs`, passare da `#[repr(u8)]` a `#[repr(u16)]` per tutti gli enum generati; aggiornare `as u8` → `as u16` in `crates/content/src/definition/item.rs` e `crates/content/src/items/mod.rs`; aggiungere le nuove famiglie `RuneId` (`src/runes`, attributo `#[rune]`) e `CategoryId` (`src/categories`, attributo `#[category]`).
2.  **Nuovi attributi in `crates/macros/src/lib.rs`:**
    *   `#[rune(key, name, role, color, symbol, ...)]` → `RuneDef` (e generazione oggetto runa consumabile o collegamento 1:1 tra `RuneId` e `ItemId` della runa in borsa, così le rune stanno in borsa/deposito/sacchetta come normali `Item`).
    *   `#[category(key, name, q = [...], w = [...])]` → `CategoryDef`, con controllo compile-time `q.len() <= 2` e `w.len() <= 4`, e che almeno una fra Q e W abbia `Tag::Movement` (o verifica per ramo).
    *   Estendere `#[item]` per accettare `category = Swords, e = Danza` (calcolando `spells` dal ramo + E, e marcando `accepts_rune = true`) e `penetration = 0.1` in `STATS`.
    *   Estendere `#[spell]` per accettare i campi opzionali: `most`, `recast`, `tags` (che sostituisce `is_arrow`, mantenendo alias/conversione `is_arrow` per le vecchie spell o migrando le poche occorrenze), `targeting = Path { start }`, `leap`, `waits`, `even_while`, `held`, `toggle`, `drain`, `escalation`, più i blocchi `fire`, `stone`, `holy`, `plain` e `fire_trail`, `stone_trail`, `holy_trail`, `plain_trail`.
    *   Estendere `Step` con costruttori `rune(shape)`, `rune_trail(shape, every, for_secs)`, `.ahead(tiles)`, `.at_end()` e `EffectKind::Gather(f32)`.
    *   Estendere `#[buff]`/`#[debuff]` con `aura`, `boosts`, `at_full`, `stops_projectiles`, `parries`, `rests`.
3.  **Controlli compile-time in `const fn check` e `build.rs`:**
    *   Spell con passo `rune` deve avere **tutti** gli effetti (`fire`, `stone`, `holy`, `plain`) non vuoti; spell con `rune_trail` deve avere tutti i `*_trail` non vuoti; spell senza passi `rune` non può dichiarare blocchi runa.
    *   Aggiungere una futura quarta runa (es. `Frost`) deve fallire la compilazione elencando le 24 spell incomplete.
    *   `aura` non può applicare uno status che ha a sua volta `aura` (prevenzione propagazione infinita).
    *   `toggle = true` richiede `drain` oppure un malus nel buff applicato, e rifiuta qualsiasi `immune_to` (controlli).
    *   `impl Action` ↔ `note` resta obbligatorio come oggi; estendere `build.rs` anche agli hook di status (`impl StatusAction` se adottato per `on_apply`/`on_tick`/`on_struck`/`on_leave`).
4.  **Aggiornamento `describe.rs`:** generazione automatica delle schede testo per spell runiche (parametrata per `Option<RuneId>` e `plain`), penetrazione, `drain`, `.at_end()`, `toggle`, `recast`, `most`, `escalation`.

**File reali vs proposti:**

| File | Tipo | Azione |
|---|---|---|
| `crates/content/build.rs` | Reale | `#[repr(u16)]`; aggiungere famiglie `RuneId`, `CategoryId`; validazione copertura completa rune sulle spell; hook `StatusAction` se necessario. |
| `crates/macros/src/lib.rs` | Reale | Aggiungere `#[rune]`, `#[category]`; estendere `STATS` (`penetration`), `LISTS`, `OPTIONS`, `#[item]`, `#[spell]`, `#[buff]`/`#[debuff]`. |
| `crates/content/src/definition/rune.rs` | **Proposto** | Definizione `RuneDef`, `RuneRole` (Danno/Tank/Cura), `RuneShape` (Rombo/Quadrato/Cerchio), colori e simboli. |
| `crates/content/src/definition/category.rs` | **Proposto** | Definizione `CategoryDef` (nome, `q`, `w`, validazione `<= 2` Q e `<= 4` W). |
| `crates/content/src/definition/spell.rs` | Reale | Estendere `Targeting::Path`, `SpellTag`, `Recast`, `Leap`, `Drain`, `Escalation`, `StepKind` (`Fixed`/`Rune`/`RuneTrail`), `ahead`, `at_end`, `EffectKind::Gather`, blocchi runa. |
| `crates/content/src/definition/status.rs` | Reale | Aggiungere `Aura`, `boosts: Option<SpellTag>`, `at_full: Option<StatusId>`, `stops_projectiles`, `parries`, `rests: Option<(f32, f32)>`, controlli `const fn check`. |
| `crates/content/src/definition/action.rs` | Reale | Espandere `Action` agli 8 hook (`on_cast`, `on_release`, `on_channel`, `on_step`, `on_hit`, `on_timer`, `on_kill`, `on_end`), espandere `Cast` (`rune`, `step`, `turn`, `held`, `hit`, `area`, `later`, `wake`), aggiungere `StatusAction` (`on_apply`, `on_tick`, `on_struck`, `on_leave`). |
| `crates/content/src/definition/item.rs`, `stats.rs`, `describe.rs`, `mod.rs` | Reali | `penetration` in `Stats`, `category`/`accepts_rune`/`rune_item: Option<RuneId>` in `ItemDef`, `as u16`, descrizioni dinamiche per runa. |
| `crates/content/src/items/mod.rs`, `crates/content/src/prelude.rs`, `crates/content/src/lib.rs` | Reali | `as u16`, export `RuneId`, `CategoryId`, nuovi helper di definizione e aggiornamento `fingerprint()`. |

**Criteri verificabili:**
*   Tutto il workspace compila con le 204 spell e le 36 armi classiche intatte.
*   Test compile-fail (o unit test su `check()`) confermano che: manca una runa su una spell `rune` → errore chiaro; `toggle` senza costo o con immunità → errore; `aura` ricorsiva → errore; `category` con 3 Q o 5 W → errore.
*   `SpellId` e `ItemId` hanno `size_of::<SpellId>() == 2` e `size_of::<ItemId>() == 2` (`u16`).
*   `crates/content/tests/published.rs` passa confermando che nessuna `key` esistente è cambiata.

---

### Fase 2 — Motore di combattimento e meccaniche spell (`drago-rules`)

**Obiettivo:** implementare nel motore autorevole tutte le nuove regole fisiche, di danno, controllo e ciclo di vita delle spell, mantenendo invariato il comportamento delle armi classiche dove previsto.

**Dipendenze:** Fase 1.

**Interventi (ordinati per strato interno):**

1.  **Formula Scudo → Difese (con Penetrazione) → Vita (regola globale per tutti):**
    *   In `crates/rules/src/combat/effects.rs` (`fn damage` + `take`):
        1.  `colpo_pieno = base × (1 + bonus_arrow) × strike.damage × focus_pvp × escalation`.
        2.  `allo_scudo = min(scudo_attivo, colpo_pieno)` (nessuna riduzione da difese o `taken_multiplier`).
        3.  `resto = colpo_pieno - allo_scudo`.
        4.  `difesa_rimasta = difesa × defence_multiplier × (1 - strike.penetration)`.
        5.  `alla_vita = resto × taken_multiplier × 100 / (100 + difesa_rimasta)` (mantenendo la stessa curva `defence_multiplier(difesa_rimasta)` già usata dal gioco).
    *   Propagare `penetration` in `Sheet`/`Stat` e su `Strike`.
    *   Applicare `parries = 0.6` (`Controtempo`): tracciare l'ID del `cast` nemico già ridotto o che aveva già colpito prima dell'attivazione del buff; sulla prima spell nemica nuova, applicare `−60%` a tutti gli step di quel `cast` (fino a fine cast) e concedere `In scia` per 2s, poi consumare il buff di attesa.
2.  **Snapshot della runa e risoluzione passi:**
    *   Aggiungere `rune: Option<RuneId>` su `Casting`, `Channeling`, `ActiveSpell`, `Strike` e sugli status dotati di `aura` / effetti visivi dipendenti dalla runa.
    *   Quando una spell parte (`start.rs`), il server legge la runa attiva sull'arma equipaggiata (se non rotta e durabilità > 1%) e la congela sul lancio: se la runa si rompe durante il volo o il canale, quel lancio termina con la runa originale.
    *   In `run.rs` e `projectile.rs`, risolvere `StepKind::Rune` e `StepKind::RuneTrail` selezionando il vettore di effetti della runa congelata (o `plain` se `None`).
3.  **Cap bersagli (`most`) ed `escalation`:**
    *   In `effects.rs::hit` e `projectile.rs::fly`: ordinare i bersagli validi prima di applicare gli effetti (nemici per distanza crescente dal centro/origine; alleati per frazione di vita crescente) e troncare a `most`.
    *   Implementare `Escalation::Crowd` (default per vecchie spell e nuove E ad area), `Escalation::Even` (`1.0` fisso, default per Q/W nuove), `Escalation::Order { each, rest }` (indice del bersaglio colpito per passo o per proiettile, valido anche contro mostri, mai sommato a `Crowd`).
4.  **Controlli, resistenza per cast e freno rallentamenti:**
    *   In `crates/rules/src/combat/control.rs`:
        *   Associare l'ultimo `cast: u32` alla resistenza CC così che due stordimenti dello stesso lancio (es. parte fissa + esplosione Pietra di Morsa) contino **una volta sola** nella diminishing return.
        *   Implementare finestra scorrevole **6 secondi su 10** per `Control::Slow` applicata **solo** a spell con runa / nuove armature (flag o origine della spell, così le armi classiche non cambiano).
        *   Implementare `rests = (5.0, 15.0)` sugli status (es. immunità di `Cerchio di protezione`: max 5s cumulativi continui, poi cooldown di immunità di 15s sul bersaglio mentre il bonus `+40%` difese resta attivo).
        *   Supportare `even_while = [Stun, Shove]` nel controllo di `Freedom` in `start.rs` (Purificazione utilizzabile anche da storditi/spostati, Controtempo utilizzabile mentre si viene spostati).
5.  **Nuove forme, mira, movimento e fisica:**
    *   `Targeting::Path { start }`: estendere `Aim` e `LockedAim` con un secondo punto opzionale `end: Option<Vec2>`. Il server clampa il primo punto entro `start` caselle dal caster e calcola la direzione dal primo al secondo (fallback: direzione dal caster al primo se coincidono).
    *   `EffectKind::Gather(ahead)`: calcola il punto bersaglio `area.origin + area.direction * ahead` (se `ahead == 0.0`, il centro dell'area) e genera uno `Shove` di tipo Pull verso quel punto (rispettando `Resistance` su `Control::Shove` e durata 0,3s per Mareggiata).
    *   `step.ahead(tiles)`: sposta `area.origin` lungo `aim.direction` in `step_area`.
    *   `Leap::Back` e `Leap::Walking`: separa la direzione del movimento (`Motion::Dash`/`Blink`) dalla direzione di mira del proiettile/area (`Salto indietro`, `Tiro in corsa`).
    *   `stops_projectiles` (`Muraglia`): in `projectile.rs::fly`, se un proiettile nemico tocca un bersaglio con status `stops_projectiles`, il proiettile si arresta lì (anche se `pierces = true`) senza colpire chi sta dietro.
    *   **Uno scoppio per tiro** (`Frecce esplosive` con `boosts = Arrow`): mantenere su `Missile`/gruppo di lancio `bursted: Vec<Entity>` condiviso per tutto il `cast`, in modo che una freccia perforante applichi al massimo uno scoppio per vittima.
6.  **Ciclo di vita avanzato: `recast`, `waits` (Trappola), `held`, `toggle`, `drain`, `.at_end()`, `aura`, `at_full`:**
    *   `recast` (`Danza`): nuovo componente `RecastWindow { slot_key, spell, left_secs, used, max_uses, cooldowns }` replicato al solo proprietario. Ogni pressione consuma mana/avvia scatto; allo scadere dei 4s, al 3° scatto, alla morte o al cambio arma, chiude la finestra e chiama `cooldowns.start_for(spell, cooldowns[used - 1])`.
    *   `waits` (`Trappola`): entità server `Trap` armata a terra (durata 10s), scatta sul primo bersaglio del lato compatibile (nemico per Fire/Pietra/plain, alleato per Holy). In `net.rs`, visibilità agli avversari filtrata a distanza `<= 3.0` caselle (usando il meccanismo di `Veil` già presente!).
    *   `held` (`Muro di vento`): nuovo comando client `PlayerCommand::ReleaseSpell(SpellKey)` che termina subito il `Channeling`; timeout server garantito al termine di `channel` (4s) in caso di perdita pacchetto; cooldown avviato alla pressione.
    *   `toggle` (`Alone`): nuovo componente `ActiveToggles` (lista leggera dei toggle attivi con `spell`, `slot_key`, `rune`, `elapsed`, `drain_timer`, `tick_timer`). I buff concessi al portatore da un toggle sono forzati `cleansable = false`; non si interrompe con CC/Ruggito; si spegne su seconda pressione, fine mana, cambio arma/spell (avviando cooldown sul tasto), morte/KO/uscita/arena (senza bloccare respawn). Zone/aloni della stessa runa non si sommano sullo stesso bersaglio (vince il più forte).
    *   `drain` e `.at_end()`: in `channel.rs`, scalare mana ogni `drain.every` (check preventivo sul primo battito in `start.rs`); eseguire gli step `.at_end()` al completamento naturale o rilascio `held`, mai se `Interrupted`.
    *   `aura` (`Torcia`) e `at_full` (`Sfera` Pietra): in `status.rs`, tick aura ogni `every` con deduplica per stesso `StatusId` sul bersaglio (due Torce vicine non sommano); al raggiungimento di `max_stacks` con `at_full`, sostituire gli stack con lo status indicato (`Rooted`).
7.  **Motore `Action` esteso (8 hook) + timer/colpi ritardati:**
    *   In `crates/rules/src/combat/action.rs` e nuovo modulo `crates/rules/src/combat/scheduled.rs`: coda per `cast.wake(secs, id)` e `cast.later(secs, shape, target_or_pos, effects)` con limiti rigidi (`<= 8` wake, `<= 8` later per cast, `<= 10.0s`), nessuna ricorsione su `on_hit`, `on_kill` invocato una volta per uccisione.

**File reali vs proposti:**

| File | Tipo | Azione |
|---|---|---|
| `crates/rules/src/combat/effects.rs` | Reale | Invertire Scudo→Difese→Vita; `penetration`; `most`; `escalation`; `Gather`; `parries`; deduplica zone/aure stessa runa; `bursted` per cast. |
| `crates/rules/src/combat/control.rs` | Reale | Resistenza unica per `cast`; finestra rallentamenti 6s/10s; `even_while`; supporto `rests`. |
| `crates/rules/src/combat/status.rs` | Reale | Tick `aura`, `at_full`, `rests`, `parries`, `stops_projectiles`, `boosts`, non-purgabilità toggle, hook `StatusAction`. |
| `crates/rules/src/combat/cast/mod.rs`, `start.rs`, `run.rs`, `channel.rs` | Reali | `rune` snapshot, `Aim::end` (`Path`), `RecastWindow`, `ActiveToggles`, `held`, `drain`, `.at_end()`, `Leap`, `step.ahead`, `even_while`. |
| `crates/rules/src/combat/projectile.rs` | Reale | `stops_projectiles`, `most`, `Order` escalation, tracking `bursted` per freccia perforante. |
| `crates/rules/src/combat/traps.rs` | **Proposto** | Gestione entità `Trap` (`waits`), trigger lato valido, visibilità ostile entro 3 caselle. |
| `crates/rules/src/combat/scheduled.rs` | **Proposto** | Gestione `cast.wake` (`on_timer`), `cast.later` (con tracking bersaglio) e cap anti-DoS (8/8, 10s). |
| `crates/rules/src/combat/action.rs`, `stats.rs`, `mod.rs` | Reali | Espansione `Hand`/`Cast` a 8 hook, `Stat::Penetration`, registrazione nuovi sistemi in `CombatPlugin`. |
| `crates/rules/src/actors/player/commands.rs`, `mod.rs` | Reali | Comando `ReleaseSpell`, spegnimento `ActiveToggles`/`RecastWindow` su cambio arma/spell/morte. |
| `crates/rules/src/net.rs` | Reale | Replicazione nuovi campi/componenti (`RecastWindow`, `ActiveToggles`, `Trap` con `Veil` 3 caselle), bump `PROTOCOL`. |

**Criteri verificabili:**
*   Unit test dedicati in `crates/rules/tests/` per ogni CUJ meccanico di `design_draft_pietre.md`:
    *   CUJ 5e (Scudo 100 + colpo 300 a difesa 0/50/100 → 200 / 133 / 100 vita persa).
    *   CUJ 5f (`Freccia del drago`: 320, 352, 384, 416, 320, 320).
    *   CUJ 5g (`Torcia`: danno aura a vicini entro 2 caselle, non cumulo di 2 Torce, rimozione con Purezza).
    *   CUJ 5i (`Alone` immune a Ruggito, spento al cambio arma con cooldown sul tasto).
    *   CUJ 5c (`Cerchio di protezione`: 5s immunità poi 15s di pausa immunità, difese attive).
    *   CUJ 5d (`Muro di vento`: respinge camminata, lasciato passare da `Fianco`, sparisce al rilascio tasto).
    *   CUJ 5m (interruzione `.at_end()` vs non interrompibile `Turbine`).
    *   Test Morsa Pietra (stordimento totale 1,5s, resistenza CC contata 1 sola volta), freno rallentamenti 6s/10s solo sulle armi nuove/armature, Trappola invisibile ai nemici oltre 3 caselle a livello di filtro replicazione.

---

### Fase 3 — Contenuti MVP: 3 rune, 3 rami, 6 armi, 24 spell e armature a 3 spell

**Obiettivo:** popolare tutti i contenuti giocabili isolandoli nettamente dalle armi classiche, e aggiornare i 9 pezzi di armatura alle 3 spell progettate.

**Dipendenze:** Fase 2.

**Interventi:**
1.  **Struttura isolata per facilitare la futura cancellazione (§ 5):**
    *   `crates/content/src/runes/` (`fire.rs`, `stone.rs`, `holy.rs`, `mod.rs`) + corrispondenti oggetti runa in `crates/content/src/items/runes/`.
    *   `crates/content/src/categories/` (`swords.rs`, `bows.rs`, `staves.rs`, `mod.rs`).
    *   `crates/content/src/items/runic_weapons/` (`sabre.rs`, `flamberge.rs`, `recurve_bow.rs`, `longbow.rs`, `crosier.rs`, `rod.rs` — ciascuna con tier 1/2/3, penetrazione `10/15/20%` su Sciabola e Arco ricurvo, `0` sulle altre 4).
    *   `crates/content/src/spells/runic/` divisa in `swords/` (8 spell), `bows/` (8 spell), `staves/` (8 spell), ciascuna con tutti e 4 i blocchi `fire`, `stone`, `holy`, `plain` (e `*_trail` su Cataclisma).
    *   Nuovi status dedicati in `crates/content/src/statuses/` (`Torch`, `Sheltered`, `CounterWindow`, `ShieldWall`, ecc., marcati/commentati chiaramente se usati solo da runiche o da armature).
2.  **Aggiornamento dei 9 pezzi di armatura (regola condivisa da entrambi i sistemi):**
    *   Aggiornare gli elenchi `spells = [...]` (da 5 a 3) nei 9 file reali: `cloth_hood.rs`, `leather_helmet.rs`, `plate_helmet.rs`, `cloth_robe.rs`, `leather_jacket.rs`, `plate_armor.rs`, `cloth_sandals.rs`, `leather_boots.rs`, `plate_boots.rs`.
    *   Creare le 3 nuove spell di armatura: `wind_wall.rs` (Muro di vento), `counter_beat.rs` (Controtempo), `bulwark_wall.rs` (Muraglia).
    *   Aggiornare le spell esistenti modificate: `barrier.rs` (rinomina display `"Velo"`, `key` invariata o alias + `most = 10`), `protection_circle.rs` (immunità a tutti i 5 controlli, `rests = (5.0, 15.0)`, cooldown 35s, `most = 10`), `purify.rs` (`even_while = [Stun, Shove]`, cooldown 35s), `lowered_visor.rs` (cooldown 30s), `heavy_step.rs` (durata 3s, cooldown 30s), `purity.rs` / `inspiration.rs` / `war_cry.rs` / `tailwind.rs` (`most = 10`).
    *   **Conservare i file delle 21 spell rimosse dai pezzi:** non cancellare i file in `spells/helmet/`, `spells/armor/`, `spells/shoes/` durante la prova (così il rollback richiede 9 righe e `masquerade.rs` continua a usare `Adrenaline` senza modifiche). Chi ha salvato una di quelle 21 spell su un pezzo ripiega automaticamente sulla prima del pezzo (`read_item` in `crates/server/src/storage.rs` lo fa già!).
3.  **Incastonatura MVP e provvista gratuita di prova (Fast-Track):**
    *   Aggiungere `rune: Option<RuneId>` a `Item` (`crates/rules/src/items/inventory.rs`) + comando `PlayerCommand::SocketRune { rune: Place, weapon: Place }` utilizzabile fuori combattimento.
    *   Esporre le 6 armi runiche e le 3 rune da Oreste (`FreeCrafter`) e permettere in fase MVP il cambio runa gratuito da Oreste (o su arma di test) dietro conferma, così si provano tutte le 18 combinazioni arma×runa immediatamente.

**File reali vs proposti:**

| File | Tipo | Azione |
|---|---|---|
| `crates/content/src/runes/{mod,fire,stone,holy}.rs` | **Proposti** | Le 3 rune (ruolo, forma, simbolo, colori). |
| `crates/content/src/items/runes/{mod,fire_rune,stone_rune,holy_rune}.rs` | **Proposti** | Oggetti runa conservabili in borsa/deposito. |
| `crates/content/src/categories/{mod,swords,bows,staves}.rs` | **Proposti** | I 3 rami con le 2 Q e 4 W condivise. |
| `crates/content/src/items/runic_weapons/{mod,sabre,flamberge,recurve_bow,longbow,crosier,rod}.rs` | **Proposti** | Le 6 armi runiche (tier 1–3, 18 `ItemId`). |
| `crates/content/src/spells/runic/{mod,swords/*,bows/*,staves/*}.rs` | **Proposti** | Le 24 spell runiche complete (`fire`, `stone`, `holy`, `plain`). |
| `crates/content/src/spells/armor/{wind_wall,counter_beat,bulwark_wall}.rs` | **Proposti** | Le 3 nuove spell delle armature. |
| `crates/content/src/items/{helmets,armors,shoes}/*.rs` (9 file) | Reali | Ridurre a 3 spell per pezzo (mantenendo i file delle 21 rimosse). |
| `crates/content/src/spells/{helmet,armor,shoes}/*.rs` (spell aggiornate) | Reali | Aggiornare `most`, cooldown, `even_while`, `rests`, nome `"Velo"`. |
| `crates/content/src/statuses/{buffs,debuffs}.rs` | Reali | Aggiungere `Torch`, `Sheltered`, `CounterWindow`, `ShieldWall`, `WindPushed`, ecc. |
| `crates/rules/src/items/inventory.rs`, `crafting.rs`, `crates/rules/src/actors/player/commands.rs` | Reali | Campo `rune` su `Item`, `SocketRune`, provvista MVP da Oreste. |

**Criteri verificabili:**
*   `cargo test -p drago-content` passa con tutte le 24 spell × 4 righe verificate dal compilatore.
*   Test di equilibrio automatizzati in `crates/rules/tests/`:
    *   3 Cataclismi Fire NON abbattono un giocatore tier 1 in cuoio (1.180 HP); 4 Cataclismi Fire SÌ.
    *   CUJ 5h: Verga senza runa fa 125 danni su Cataclisma.
    *   CUJ 2: due Verghe (Fire e Holy) lanciano Cataclisma identico per geometria ma con effetti opposti.
    *   CUJ 5b / 5 / 6: simulazioni Clap di gruppo e ritirata 5v5 (5 in ritirata resistono >= 20s; 1 solo viene raggiunto < 10s).
    *   Regressione Drago e dungeon con le nuove armature a 3 spell e la nuova regola scudo (`crates/rules/tests/dragon.rs`, `balance.rs`).

---

### Fase 4 — Client: VFX, Input, HUD, Audio (4A = MVP) e Finestra di Ispezione (4B)

**Obiettivo:** rendere il sistema leggibile in combattimento (anche per daltonici) e completare gli strumenti di ispezione del bersaglio.

**Dipendenze:** Fase 3 (Fase 4A è l'ultimo passo per chiudere il **Percorso Minimo Giocabile**).

#### Sottofase 4A — Essenziale per il Traguardo MVP giocabile

1.  **Leggibilità visiva di rune e aree a terra:**
    *   In `crates/client/src/render/signals/` e `crates/client/src/render/effects/`: disegnare al centro delle aree runiche il simbolo geometrico (rombo/fiamma Fire, quadrato/montagna Pietra con contorno sabbia ad alto contrasto sul terreno, cerchio/sole Holy, grigio senza simbolo per `plain`).
    *   Separare semantica bordo vs interno: **bordo rosso acceso solo se l'area è nemica e dannosa**, verde se alleata/benefica; interno col colore e simbolo della runa.
    *   In `crates/client/src/render/sprites/` e `tools/atlas/`: distinguere le 6 armi runiche equipaggiate sul personaggio con tinta/forma della runa (e spaccata/grigia per runa distrutta).
2.  **Nuovi controlli di lancio e feedback HUD:**
    *   In `crates/client/src/input.rs`:
        *   Mira `Path` a 2 punti (`Cataclisma`) in tutte e 3 le modalità (`Al rilascio`, `Al clic`, `Con conferma`) con anteprima della striscia a terra.
        *   Anteprima rotante di `Barriera` a 1 casella dal caster in `Al rilascio` / `Con conferma`.
        *   Invio `PlayerCommand::ReleaseSpell` al rilascio del tasto per `held` (`Muro di vento`).
    *   In `crates/client/src/ui/hud/update.rs` e `layout.rs`:
        *   Icona illuminata senza timer per `toggle` attivo (`Alone`).
        *   Badge scatti rimasti + barra finestra 4s per `recast` (`Danza`).
        *   Bordo distinto sulla barra di lancio per `interruptible = false`.
        *   Badge runa nell'angolo dell'icona arma (borsa, HUD, hotbar) e scheda dinamica in `crates/client/src/ui/item_card.rs` che mostra gli effetti effettivi della runa (o anteprima delle 3 rune se senza runa).
    *   Drag-and-drop in `crates/client/src/ui/inventory/` per trascinare una runa sull'arma e aprire la modale di conferma incastonatura.
    *   Cambiare il bordo di selezione casella da oro a **bianco** (`ui/mod.rs`, `ui/inventory/view.rs`) per liberare il bordo oro per Masterpiece (Fase 5).

#### Sottofase 4B — Finestra di Ispezione e rifinitura audio

1.  **Protocollo di ispezione (server + rete):**
    *   Nuovo comando `PlayerCommand::Inspect(Entity)` e risposta mirata al richiedente `InspectSnapshot` (solo se il bersaglio è nella visibilità del richiedente; rate-limit server **max 2 req/s** per client).
    *   `InspectSnapshot` include: equipaggiamento visibile (con `ItemId`, `rune`, `rune_broken`, `rarity`, **senza** durabilità precisa, borsa, Gold o cooldown) + le 6 spell scelte (o solo le spell per mostri/boss).
2.  **UI Finestra di Ispezione (`crates/client/src/ui/inspect/mod.rs`, nuovo):**
    *   Apertura cliccando sul ritratto del bersaglio selezionato (`ui/hud/` / `selection.rs`), mai col clic diretto sul nemico in mondo; non ferma il personaggio; chiusura con `Esc`.
    *   Layout centrale con personaggio + equipaggiamento attorno (arma più grande con badge runa, fascia superiore del colore runa, bordo rarità per ogni pezzo) + bottone laterale sinistro con simbolo runa e freccia.
    *   Pannello laterale sinistro espandibile con: arma su sigillo, nome runa e ruolo in evidenza, 6 spell da Q a F (bordo+simbolo runa su Q/W/E; neutro su R/D/F). Ricorda in `settings.rs` lo stato aperto/chiuso.
    *   Gestione di tutti e 4 i casi speciali: runa distrutta (sigillo grigio spaccato + «Runa distrutta»), senza runa («Senza runa»), arma classica (nessun sigillo), mostro/boss (solo spell).

**File reali vs proposti:**

| File | Tipo | Azione |
|---|---|---|
| `crates/client/src/input.rs`, `selection.rs` | Reali | Mira 2 punti (`Path`), anteprima `Barriera`, rilascio `held`, clic su ritratto per ispezione. |
| `crates/client/src/ui/hud/{layout,update}.rs` | Reali | Feedback `toggle`, `recast`, barra non interrompibile, ritratto cliccabile, badge runa su hotbar. |
| `crates/client/src/ui/item_card.rs`, `ui/inventory/{view,hands,mod}.rs`, `ui/mod.rs` | Reali | Selezione bianca, badge runa, drag-and-drop runa→arma, modale conferma incastonatura, tooltip dinamico per runa. |
| `crates/client/src/ui/inspect/mod.rs` | **Proposto** | Finestra di ispezione centrale + pannello spell espandibile a sinistra (Fase 4B). |
| `crates/client/src/settings.rs` | Reale | Salvare preferenza pannello ispezione aperto/chiuso. |
| `crates/client/src/render/signals/{mod,warnings}.rs`, `render/effects/{spells,live,mod}.rs`, `render/sprites/dress.rs` | Reali | Simboli/colori runa a terra, bordo rosso/verde, aspetto armi runiche equipaggiate, VFX Muro di vento / Cataclisma / Mareggiata / Morsa / Torcia / Alone. |
| `crates/rules/src/actors/player/commands.rs`, `crates/rules/src/net.rs` | Reali | `PlayerCommand::Inspect`, `InspectSnapshot` (rate-limit 2/s, filtro visibilità). |
| `tools/atlas/src/{icons,spells,effects,arsenal/mod}.rs`, `tools/sounds/src/effects.rs`, `crates/client/src/audio/hear.rs` | Reali | Icone 6 armi + 3 rune (intera/distrutta/sigillo/simbolo terra) + suoni rune/incastonatura. |

**Criteri verificabili:**
*   **Traguardo MVP (dopo 4A):** due giocatori in partita locale/server possono prendere da Oreste sia armi classiche sia tutte e 6 le armi runiche + le 3 rune, incastonarle, combattere tra loro e contro i mostri con VFX/HUD completi.
*   Test UI in `crates/client/tests/interface.rs`: apertura ispezione dal ritratto (CUJ 4), toggle pannello sinistro persistito, visualizzazione corretta di tutti e 4 gli stati (runa attiva, distrutta, senza runa, arma classica, mostro), verifica assenza borsa/Gold/cooldown nel pacchetto `InspectSnapshot`.
*   Test di visibilità/rate-limit: un client che richiede ispezione oltre 2 volte/s o su un'entità fuori `Spot` viene ignorato/limitato dal server.

---

### Fase 5 — Economia delle rune, Rarità, Durabilità e NPC cittadini (Agata, Selce, Martino)

**Obiettivo:** integrare il ciclo economico permanente delle armi runiche (acquisto rune, sostituzione distruttiva, rarità al crafting, usura a tempo in combattimento e riparazione) appoggiandosi ai Gold.

> **Rinvio dettagliato:** formule economiche, tariffe di riparazione/sostituzione, curve di rarità e durabilità, bilanciamento Gold sink/faucet e adattamento degli ordini del mercato sono progettati in [design_draft_economia_rune.md](design_draft_economia_rune.md). Qui si copre esclusivamente l'integrazione tecnica nel motore, database, città e UI.

**Dipendenze:** Fase 4A + sistema Gold (`docs/designs/mercato.md` / `docs/designs/loot.md` Consegna 1).

**Interventi:**
1.  **Dati su `Item` e migrazione PostgreSQL:**
    *   Completare `Item` (`crates/rules/src/items/inventory.rs`) con `rune: Option<RuneId>`, `rune_broken: bool`, `rarity: Rarity` (`Normal`/`Good`/`Outstanding`/`Excellent`/`Masterpiece`), `durability_bps: u16` (`100..=10_000`, cioè `1.00%..=100.00%`). Materiali e cavalcature restano impilabili senza questi campi attivi.
    *   Nuova migrazione additiva `crates/server/migrations/0006_runes_rarity_durability.sql` su `items`: colonne `rune text`, `rune_broken boolean NOT NULL DEFAULT false`, `rarity text NOT NULL DEFAULT 'normal'`, `durability_bps smallint NOT NULL DEFAULT 10000 CHECK (durability_bps BETWEEN 100 AND 10000)`.
    *   In `crates/server/src/storage.rs`: leggere e scrivere le 4 colonne; se una `rune` salvata non esiste più nel catalogo (`RuneId::from_key` è `None`), declassare in modo sicuro a `rune = None, rune_broken = false` **senza bloccare il login** (requisito esplicito di `design_draft_pietre.md`).
2.  **Logica di rarità e durabilità (`crates/rules/src/items/`):**
    *   Estrazione rarità al crafting da Bruna (Oreste e drop nemici sempre `Normal`); calcolo statistiche interpolate rispetto al tier successivo (per tier 3: delta tra tier 2 e tier 3), garantendo `Masterpiece(T) < Normal(T+1)`.
    *   Consumo durabilità a tempo di combattimento effettivo (arma quando colpisce, armatura quando colpita; mai in battaglia/arena; pavimento 1%):
        *   Sotto `15%`: `rune_broken = true` (permanente, spell passano a `plain` dal lancio successivo).
        *   A `1%`: oggetto disabilitato (niente statistiche, attacco automatico o spell).
        *   Notifiche client alle soglie `25%`, `15%`, `5%`.
3.  **Tre nuovi NPC in città (`crates/content/src/npcs/`, `crates/rules/src/world/city.rs`):**
    *   **Agata** (mercante di rune, 300 Gold, finestra con le 3 rune in grande e anteprima delle 3 spell sull'arma impugnata).
    *   **Selce** (custode delle rune, 150/300/600 Gold per tier 1/2/3, rifiuta sotto il 15% di durabilità, finestra a 3 colonne con pulsante **hold-to-confirm 1s**, validazione atomica server di distanza + Gold + runa in borsa + arma).
    *   **Martino** (riparatore con `fee` configurabile in `NpcDef`, ripristina durabilità al 100% lasciando `rune_broken` intatta, finestra con prezzo base + fee + totale + stato runa).
    *   Posizionare Agata, Selce e Martino vicini in `crates/rules/src/world/city.rs` e aggiornare `net::PROTOCOL`.
    *   Rimuovere le rune dal catalogo gratuito di Oreste (lasciando le armi runiche gratis in qualità Normal per le prove).

**File reali vs proposti:**

| File | Tipo | Azione |
|---|---|---|
| `crates/server/migrations/0006_runes_rarity_durability.sql` | **Proposto** | Colonne additive su `items` con default retrocompatibili. |
| `crates/server/src/storage.rs` | Reale | Persistenza `rune`, `rune_broken`, `rarity`, `durability_bps`; fallback sicuro su `rune` sconosciuta. |
| `crates/rules/src/items/durability.rs`, `rarity.rs`, `runes.rs` | **Proposti** | Estrazione rarità, scala stats, usura a tempo, rottura runa `<15%`, blocco `1%`, transazioni atomiche Agata/Selce/Martino. |
| `crates/rules/src/items/inventory.rs`, `crafting.rs`, `mod.rs` | Reali | Integrazione campi su `Item`, calcolo `stats()` con rarità e taglio a `1%`, registrazione sistemi usura. |
| `crates/content/src/npcs/{agata,selce,martino}.rs` | **Proposti** | Schede dei 3 NPC (estendendo `NpcDef` per vendita/riparazione/fee/cambio runa). |
| `crates/rules/src/world/city.rs`, `crates/rules/src/net.rs` | Reali | Posizionamento vicino in città, nuovi `AtNpc`/comandi, bump `PROTOCOL`. |
| `crates/client/src/ui/runes_npc.rs` (o `ui/selce.rs`, `ui/agata.rs`, `ui/martino.rs`) | **Proposti** | Finestra hold-1s Selce, anteprima Agata, riepilogo Martino, bordi 5 rarità + barra durabilità e avvisi 25%/15%/5%. |
| `tools/atlas/src/{characters,icons}.rs` | Reali | Sprite 3 NPC, cornici rarità (Masterpiece oro doppio con borchie). |

**Criteri verificabili:**
*   CUJ 1, 3, 3b, 3c di `design_draft_pietre.md` coperti da test automatici in `crates/rules/tests/` e `crates/server/tests/storage.rs`.
*   Nessuna arma o armatura `Masterpiece` di tier T raggiunge o supera una `Normal` di tier T+1 (test esaustivo su `ItemId::ALL`).
*   Test di persistenza: riavvio server con arma runica in borsa/equip/deposito/sacchetta conserva `rune`, `rune_broken`, `rarity`, `durability_bps`; rimozione fittizia di una `rune` dal DB non blocca `storage::load`.

---

### Fase 6 — Traccia Indipendente: KO, Morte, Respawn manuale, Resoconto danni e Full Loot

**Obiettivo:** implementare [design_draft_ko.md](design_draft_ko.md) in coerenza con [docs/designs/loot.md](../../docs/designs/loot.md). **Completamente disaccoppiata dalle armi runiche**: eseguibile prima, durante o dopo le Fasi 1–5.

**Dipendenze:** nessuna dalle armi runiche. La creazione della sacchetta alla morte si integra con `docs/designs/loot.md` (se Loot non è ancora presente, la morte avviene comunque senza drop e il collegamento alla sacchetta si attiva quando entra Loot Consegna 2).

**Interventi:**

1.  **Distinzione ultimo colpo (mostro vs giocatore) e memoria PvP (`crates/rules/src/combat/fight.rs`, `damage.rs`):**
    *   Tracciare su `Fight` (o componente dedicato `CombatHistory`):
        *   `last_fatal_author: Option<(Entity, Faction)>` risolto sull'autore reale del danno (inclusi `Cause::Status`, trappole, zone e `Cause::Reflection`, salvando la `Faction` dell'autore così funziona anche se l'autore è già morto/despawnato).
        *   `pvp_combat_left: f32` (10 secondi di finestra separata da `InCombat` generico, aggiornata solo su colpi dati o ricevuti da/contro un `Faction::Player`, inclusa l'azione di finire qualcuno).
    *   In `mark_dead` (`crates/rules/src/combat/damage.rs`): quando `health.current <= 0.0` su un `Player`:
        *   Se autore è giocatore **oppure** il giocatore è in battaglia (`Team` presente) → inserisce `Dead` + `Died(entity)` (morte immediata).
        *   Se autore è mostro/boss fuori dalla battaglia → inserisce `KnockedOut { remaining: 30.0 o 180.0 }` (deciso una volta sola in base a `pvp_combat_left > 0.0`), azzera status, spegne `ActiveToggles`, ferma `Mover`/`Order`/`Queue`/`Casting`/`Channeling`/`Shove`/`Riding`. Nessuna perdita oggetti.
2.  **Regole durante KO e rialzo (`crates/rules/src/actors/player/ko.rs`, nuovo):**
    *   Giocatore `KnockedOut` è ignorato da danni, cure, spell, target AI mostri (`threat.rs`, `ai.rs`, `effects.rs`); non può muoversi, lanciare o cambiare equipaggiamento.
    *   In dungeon (`crates/rules/src/dungeons/`): se tutti i giocatori nella stanza boss sono `Dead` o `KnockedOut`, il boss si resetta a vita piena.
    *   Alla scadenza del timer KO: rimozione `KnockedOut`, HP al `30%` di `max`, inserimento `RevivedGrace(3.0)` (mostri ignorano per 3s; giocatori possono colpire subito).
    *   **Disconnessione da KO (`crates/server/src/people.rs`):** estendere `Leaving` in modo che un giocatore scollegato mentre è `KnockedOut` resti nel mondo fino alla fine di `KnockedOut.remaining` (non solo i 20s di `LINGER`), così può essere finito.
3.  **Esecuzione di chi è a terra (`crates/rules/src/actors/player/execute.rs`, nuovo):**
    *   Nuovo comando `PlayerCommand::FinishPlayer(Entity)` + ordine `Order::Finish(Entity)` (cammina a portata, poi avvia `Executing { target, elapsed, duration: 5.0 }` replicato a tutti per barra sopra la testa).
    *   Esclusività: massimo un esecutore alla volta per vittima; vietato ai membri dello stesso `Party`.
    *   Interruzione immediata (reset a zero) se l'esecutore subisce **qualsiasi danno** (anche interamente assorbito da uno Scudo → hooking su `CombatEvent::Absorbed` e `Damaged` o in `effects.rs`), si muove, viene spostato/stordito/silenziato, o se la vittima si rialza.
    *   L'esecuzione marca l'esecutore in `pvp_combat_left = 10.0`. Al completamento dei 5s, rimuove `KnockedOut` e uccide la vittima con autore = esecutore → attiva `Dead`, `Died` e (con `loot.md`) la sacchetta full-loot.
4.  **Respawn manuale (`crates/rules/src/actors/player/respawn.rs`):**
    *   `Respawning(f32)` conta il tempo di blocco del pulsante (3s mondo aperto, 8s battaglia sull'isola) ma **non** teletrasporta più in automatico a 0s: aspetta `PlayerCommand::Respawn` (rifiutato finché `Respawning.0 > 0.0`).
    *   Chi si scollega da `Dead` rientra comunque alla partenza (comportamento già esistente in `Character::of` in `crates/server/src/people.rs`).
    *   Integrazione con `docs/designs/loot.md`: gli oggetti cadono nella sacchetta nel momento esatto della morte (mai al KO, mai differiti al clic su `Rinasci`); alla rinascita senza arma (né in mano né in borsa) si riceve la `Spada di legno` (`bound = true`), e i salvataggi di personaggi + sacchette avvengono in un'unica transazione DB per passo in `crates/server/src/storage.rs` e `records.rs`.
5.  **Resoconto danni (`crates/rules/src/combat/recap.rs`, nuovo + `crates/client/src/ui/death.rs`, nuovo):**
    *   Sul server, per ogni giocatore vivo, `DamageLedger` accumula per coppia `(author_name_or_kind, Cause)` i totali (danno totale, numero colpi, ultimi timestamp compatti per tooltip) sugli ultimi **60 secondi**; si azzera automaticamente dopo **10 secondi** senza colpi; tiene anche i 5 totali riepilogativi (danni subiti, fermati dallo scudo, fermati dalle difese, cure ricevute, danni fatti).
    *   Solo al passaggio a `KnockedOut` o `Dead`, il server compatta il `DamageRecap` (top 6 fonti per danno decrescente + aggregato «Altri», con flag `is_killing_blow`) e lo invia **esclusivamente al client del giocatore caduto**.
    *   Client: finestra `death.rs` (riducibile per osservare il campo) che mostra stato («Sei a terra» + countdown, oppure «Sei morto» + autore colpo finale), le 6+1 righe con barre e tooltip spell, i 5 totali in basso e il pulsante `Rinasci` (disabilitato in KO e durante i primi 3s/8s di morte).

**File reali vs proposti:**

| File | Tipo | Azione |
|---|---|---|
| `crates/rules/src/combat/damage.rs`, `fight.rs`, `effects.rs` | Reali | Distinzione ultimo colpo mostro/giocatore, finestra PvP 10s, tracciamento danno assorbito da scudo/difese per recap e interruzione esecuzione. |
| `crates/rules/src/combat/recap.rs` | **Proposto** | `DamageLedger` (aggregato 60s, reset 10s), costruzione `DamageRecap` (top 6 + Altri). |
| `crates/rules/src/actors/player/ko.rs`, `execute.rs` | **Proposti** | Componenti `KnockedOut`, `RevivedGrace`, `Executing`, sistemi timer/rialzo/esecuzione/interruzione. |
| `crates/rules/src/actors/player/respawn.rs`, `commands.rs`, `orders.rs`, `mod.rs` | Reali | Respawn manuale (`PlayerCommand::Respawn`), `FinishPlayer`, blocco comandi in KO. |
| `crates/rules/src/actors/ai.rs`, `threat.rs`, `crates/rules/src/dungeons/*.rs` | Reali | Ignorare `KnockedOut` e `RevivedGrace` nell'AI mostri; reset boss se tutti `Dead`/`KnockedOut`. |
| `crates/rules/src/net.rs` | Reale | Replicazione `KnockedOut`, `Executing`, messaggio privato `DamageRecap`, bump `PROTOCOL`. |
| `crates/server/src/people.rs` | Reale | `Leaving` esteso alla durata residua di `KnockedOut` su disconnessione. |
| `crates/client/src/ui/death.rs` | **Proposto** | Finestra KO/Morte + resoconto danni riducibile + pulsante `Rinasci`. |
| `crates/client/src/input.rs`, `render/names.rs`, `render/sprites/animate.rs` | Reali | Icona teschio hover su `KnockedOut` non alleato, barra canalizzazione 5s sopra esecutore, posa a terra. |
| *(Raccordo Loot)* `crates/rules/src/items/sack.rs`, `crates/server/src/sacks.rs`, `crates/server/src/storage.rs`, `records.rs` | Reali / Proposti (da `loot.md`) | Drop sacchetta solo su `Died` fuori battaglia, mai su `KnockedOut`; scrittura atomica per passo. |

**Criteri verificabili:**
*   Tutti i 5 CUJ di `design_draft_ko.md` testati in `crates/rules/tests/ko.rs` e `crates/client/tests/online/saves.rs`:
    *   CUJ 1 (solo goblin → KO 30s → rialzo 30% HP con oggetti).
    *   CUJ 2 (PvP + ultimo colpo goblin → KO 3m → esecuzione 5s → morte + sacchetta + Rinasci dopo 3s).
    *   CUJ 3 (freccia interrompe esecuzione anche se fermata da scudo).
    *   CUJ 4 (Bruciatura di giocatore uccide subito, niente KO, recap mostra Bruciatura come colpo finale).
    *   CUJ 5 (disconnessione con 2m di KO residui mantiene l'entità nel mondo per 2m eseguibile).
*   Test privacy rete: `DamageRecap` arriva solo al `ClientId` del caduto, mai agli osservatori.

--------------------------------------------------------------------------------

## 4. Coesistenza e confronto giocabile tra armi classiche e armi runiche

### 4.1 Architettura di coesistenza senza interferenze

I due sistemi convivono nello stesso binario, nello stesso mondo e sullo stesso personaggio secondo una separazione netta:

| Dimensione | Armi classiche (oggi) | Armi runiche (nuove) | Regola di coesistenza |
|---|---|---|---|
| **Chiavi e cartelle** | `crates/content/src/items/weapons/*`, `crates/content/src/spells/{sword,bow,fire_staff,...}/*` | `crates/content/src/items/runic_weapons/*`, `crates/content/src/spells/runic/*`, `runes/*`, `categories/*` | Zero chiavi condivise. Un `ItemId` è classico (`category == None`) oppure runico (`category == Some(_)`). |
| **Oggetti su `Item`** | `rune` sempre `None` (`SocketRune` rifiutato) | `rune: Option<RuneId>` | Stesso struct `Item` e stessa tabella DB `items`. |
| **Cambio in gioco** | Cambio arma/spell consentito fuori combattimento | Stessa regola | Un giocatore può tenere entrambe in borsa e alternarle in città o fra uno scontro e l'altro; l'attesa sul tasto impedisce abusi. |
| **Regole condivise (parità di campo)** | Scudo → Difese → Vita; armature a 3 spell; cooldown per tasto | Identiche | Due giocatori che si affrontano seguono sempre le stesse leggi fisiche e difensive. |
| **Regole specifiche** | `escalation = Crowd` (default); nessun freno rallentamenti; `most` illimitato | `escalation` esplicita (`Even` su Q/W, `Crowd` su E, `Order` su Freccia del drago); freno rallentamenti 6s/10s; `most` su tutte le spell | Il motore legge i campi della `SpellDef`: nessun `if is_legacy` sparso nel codice, tranne il flag/regola sul freno rallentamenti. |
| **Nemici e boss** | Continuano a usare le proprie spell (incluse le 23 spell classiche condivise) | Non usano rune | I contenuti PvE restano stabili durante la prova. |

### 4.2 Piano di confronto giocabile (come valutare i due sistemi)

Perché la prova sia equa, il confronto si svolge **a parità di tier (1 o 3), rarità Normal e stesse armature a 3 spell**, affiancando le 5 armi classiche di riferimento alle 6 armi runiche:

| Ruolo / Archetipo | Arma classica di riferimento | Controparti runiche da confrontare | Scenari di prova |
|---|---|---|---|
| **Mischia / Inseguimento** | `Spada` | `Sciabola` (Fire / Pietra) | 1v1, 5v5 ritirata/inseguimento, Goblin/Dungeon |
| **Tank / Inizio scontro** | `Mazza` | `Flamberga` (Pietra / Fire), `Pastorale` (Pietra) | 5v5 Clap + controgioco, Drago |
| **Distanza fisica** | `Arco` | `Arco ricurvo`, `Arco lungo` (Fire / Pietra) | 1v1 kiting, 5v5 ritirata, accampamenti |
| **Danni magici ad area** | `Bastone di fuoco` | `Verga` (Fire) | 5v5 burst su Clap, Drago |
| **Cura e supporto** | `Bastone sacro` | `Pastorale` (Holy), `Verga` (Holy), `Sciabola` (Holy), `Arco` (Holy) | 1v1 PvE solo (goblin), 5v5 teamfight, Drago |

**Criteri di decisione (da raccogliere nelle sessioni di playtest):**
1.  **Divertimento e identità:** scegliere *forma (arma) + effetto (runa)* offre build realmente diverse o appiattisce le armi? (In particolare verificare se `Sciabola + Holy` e `Arco + Holy` sono divertenti da giocare e leggibili da affrontare.)
2.  **Leggibilità immediata:** in uno scontro 5v5 o 10v10 si riconosce il ruolo dell'avversario da forma/colore/simbolo senza dover ispezionare ogni volta?
3.  **Ritirata e sintonia:** il combattimento in movimento (Q/W camminando, Clap + Morsa + Cataclisma) migliora il ritmo rispetto alle spell da fermo classiche?
4.  **Equilibrio ruoli:** verificare i punti critici noti di `design_draft_pietre.md` (gruppi di sole Fire grazie alle parti fisse di Mareggiata/Morsa; lentezza in solo di Holy; forza di Freccia perforante; tenuta di Drago e dungeon con le armature a 3 spell e il nuovo scudo).

--------------------------------------------------------------------------------

## 5. Checklist per eliminare facilmente l'uno O l'altro sistema senza perdita dati

Principio inderogabile: **nessun personaggio salvato può restare chiuso fuori dal login** (`crates/server/src/storage.rs::read_item` rifiuta chiavi sconosciute). Pertanto, **la migrazione SQL dei dati esistenti deve sempre girare PRIMA del riavvio col binario privato del vecchio sistema** (oppure come migrazione `sqlx` automatica allo startup del nuovo binario).

### 5.1 Opzione A — Eliminare le armi runiche (tenere le armi classiche)

**Prerequisiti:** backup del database PostgreSQL; chiusura pulita del server (tutte le code `storage::keep` drenate).

1.  **Migrazione dati senza perdita (`crates/server/migrations/000X_remove_runic_weapons.sql`):**
    *   Individuare tutti gli oggetti in `items` con `kind` appartenente alle 18 armi runiche (`sabre*`, `flamberge*`, `recurve_bow*`, `longbow*`, `crosier*`, `rod*`) o alle 3 rune (`fire_rune`, `stone_rune`, `holy_rune`).
    *   **Conversione deterministica delle armi runiche possedute** (in borsa, equipaggiamento, deposito o sacchetta) in un'arma classica equivalente dello stesso tier (conservando `id`, `owner`, `bag`/`worn`/`vault`, `created_by`, `rarity`, `durability_bps`, resettando `spells = '{}'` così `read_item` sceglie le prime spell valide e azzerando `rune = NULL, rune_broken = false`):
        *   `sabre` / `flamberge` (T1/T2/T3) → `sword` / `sword_2` / `sword_3`
        *   `recurve_bow` / `longbow` (T1/T2/T3) → `bow` / `bow_2` / `bow_3`
        *   `crosier` (T1/T2/T3) → `holy_staff` / `holy_staff_2` / `holy_staff_3` (o `mace*` se aveva runa `stone`)
        *   `rod` (T1/T2/T3) → `fire_staff` / `fire_staff_2` / `fire_staff_3`
    *   **Rimborso delle rune sciolte in borsa/deposito:** rimuovere le righe `fire_rune`, `stone_rune`, `holy_rune` da `items` (registrando `is_gain = false` in `item_log`) e accreditare `300 Gold × quantity` su `characters.gold` (se Fase 5 è attiva; per quelle in `sacks`, aggiungerli a `sacks.gold`).
    *   In caso di ordini mercato aperti su armi runiche/rune (se presenti), annullarli restituendo Gold/oggetti convertiti prima di rimuovere i tipi.
2.  **Rimozione contenuti (`crates/content/`):**
    *   Cancellare le 4 cartelle isolate: `src/runes/`, `src/categories/`, `src/items/runes/`, `src/items/runic_weapons/`, `src/spells/runic/`.
    *   Rimuovere `mod runes;`, `mod categories;` e le relative voci in `src/items/mod.rs`, `src/spells/mod.rs`, `src/prelude.rs`, `build.rs` (`RuneId`, `CategoryId`).
    *   Rimuovere `#[rune]` e `#[category]` da `crates/macros/src/lib.rs`, i file `definition/rune.rs`, `definition/category.rs` e i campi solo-runa da `definition/spell.rs` (`StepKind::Rune`, blocchi `fire`/`stone`/`holy`/`plain`) e `definition/item.rs`.
    *   Rimuovere eventuali NPC solo-runa (`agata.rs`, `selce.rs`) da `crates/content/src/npcs/` e `crates/rules/src/world/city.rs`.
3.  **Pulizia motore, server e client:**
    *   Rimuovere `rune`, `rune_broken` da `Item` (`crates/rules/src/items/inventory.rs`), `SocketRune` (`commands.rs`), `crates/rules/src/items/runes.rs`, UI di Agata/Selce e badge runa.
    *   *Cosa si può tenere anche se vincono le classiche (scelta modulare):* `#[repr(u16)]`, cooldown per tasto, finestra di ispezione (senza sigillo runa), miglioramenti a `Action`/canali/toggle, rarità/durabilità/Martino, KO/respawn/resoconto.
    *   *Ripristino opzionale delle armature a 5 spell:* se si vuole tornare anche alle vecchie armature, ripristinare i 9 array `spells = [...]` in `items/{helmets,armors,shoes}/*.rs` (le 21 spell rimosse sono ancora su disco).
    *   Aggiornare `crates/rules/src/net.rs::PROTOCOL`.
4.  **Verifica finale Opzione A:**
    *   `cargo test --workspace` compila e passa.
    *   Test di migrazione DB su un dump contenente personaggi con armi runiche in mano, borsa, deposito e rune sciolte: ogni personaggio completa `storage::load` e entra nel mondo con armi classiche funzionanti e nessun errore.

---

### 5.2 Opzione B — Eliminare le armi classiche (tenere le armi runiche)

> **Prerequisito di design (punto debole #1 di `design_draft_pietre.md`):** non cancellare le 36 armi classiche finché il catalogo runico contiene solo 3 rami / 6 armi. Prima di eseguire questa checklist, portare i rami runici alla copertura voluta (attingendo da `design_draft_rune_completo.md`).

1.  **Disaccoppiare PRIMA le 23 spell classiche usate da nemici, boss e dungeon (obbligatorio prima di toccare le cartelle armi!):**
    Dal codice reale (`crates/content/src/actors/*.rs`), ecco l'elenco esaustivo delle dipendenze da spostare in `crates/content/src/spells/enemies/` (o `crates/content/src/spells/masquerade/`), mantenendo **identiche le `key`**:

    | Attore reale | Spell da spostare / preservare | Cartella di origine attuale |
    |---|---|---|
    | `goblin.rs` | `StunningBlow`, `HeavyBlow`, `Slash` | `spells/mace/`, `spells/sword/` |
    | `archer.rs` | `QuickHand`, `TripleArrow`, `Arrow` | `spells/bow/` |
    | `shaman.rs` | `Heal`, `HolyShield`, `Curse` | `spells/holy_staff/`, `spells/shadow_staff/` |
    | `keeper.rs` | `StunningBlow`, `HeavyBlow` (`Chain` è già dungeon) | `spells/mace/`, `spells/sword/` |
    | `snuffer.rs` | `Curse` | `spells/shadow_staff/` |
    | `masquerade.rs` | `FuriousBlade`, `Cleave`, `Thrust`, `HeavyBlow`, `Stomp`, `SkyArrow`, `QuickHand`, `TripleArrow`, `PiercingArrow`, `Meteor`, `FireTongue`, `FirePool`, `Fireball`, `HolyShield`, `HolyCircle`, `HolyTouch`, `Light` + `Adrenaline` (tra le 21 spell armatura rimosse!) + `StoneSkin`, `Charge` (armature mantenute) | `spells/sword/`, `mace/`, `bow/`, `fire_staff/`, `holy_staff/`, `armor/` |

    *(Nota: `dragon.rs`, `great_moth.rs`, `heart.rs`, `bloat.rs`, `grub.rs`, `leech.rs`, `moth.rs` usano già spell proprie in `spells/dragon/`, `spells/lighthouse/`, `spells/dead_dragon/`, `spells/enemies/`.)*

2.  **Migrazione dati senza perdita (`crates/server/migrations/000X_remove_classic_weapons.sql`):**
    *   Convertire ogni arma classica in `items` (borsa, equipaggiamento, deposito, sacchette) in un'arma runica dello stesso tier + runa coerente (conservando `id`, `owner`, `bag`/`worn`/`vault`, `created_by`, `rarity`, `durability_bps`, resettando `spells = '{}'`):
        *   Ramo Spade/Asce/Lance/Pugnali classici → es. `sabre*` / `flamberge*` + `rune = 'fire'` (o ramo corrispondente se già espanso).
        *   Ramo Mazze classiche → `flamberge*` (o ramo Martelli/Mazze runico) + `rune = 'stone'`.
        *   Ramo Archi/Balestre classici → `recurve_bow*` / `longbow*` + `rune = 'fire'`.
        *   `fire_staff*` / `frost_staff*` / `shadow_staff*` → `rod*` + `rune = 'fire'`.
        *   `holy_staff*` / `root_staff*` → `crosier*` + `rune = 'holy'`.
    *   Aggiornare l'inventario di partenza (`Inventory::default()` in `crates/rules/src/items/inventory.rs`) e la `Spada di legno` (`loot.md`) affinché usino armi/spell runiche (o spell dedicata).
3.  **Rimozione contenuti classici (`crates/content/`):**
    *   Cancellare i 36 file delle armi classiche in `crates/content/src/items/weapons/` (mantenendo `wooden_sword.rs` se presente per `loot.md`) e rimuovere i moduli in `items/weapons/mod.rs`.
    *   Cancellare le 12 cartelle di spell armi classiche (`spells/{axe,bow,crossbow,dagger,fire_staff,frost_staff,holy_staff,mace,root_staff,shadow_staff,spear,sword}/`) **solo dopo** il passo 1 (spostamento delle 23 spell nemici/masquerade).
    *   Rimuovere i 21 file delle spell armature non più usate (tranne `adrenaline.rs`, spostata in `spells/masquerade/` o `spells/enemies/`).
    *   Pulire i file VFX/atlas dedicati esclusivamente alle armi rimosse (`crates/client/src/render/effects/{ambush,armorer,dawn,forge,steel,tailor,weight,wild}.rs` e `tools/atlas/src/arsenal/*.rs`) dopo aver verificato che nessun nemico/boss/armatura ne dipenda.
    *   Aggiornare i test che istanziano `ItemId::Sword`/`Bow`/`FireStaff`/`HolyStaff`/`Mace` (`crates/rules/tests/balance.rs`, `inventory.rs`, `spells_*.rs`, `fight.rs`, `dragon.rs`) sulle nuove armi runiche.
    *   Aggiornare `crates/rules/src/net.rs::PROTOCOL`.
4.  **Verifica finale Opzione B:**
    *   `cargo test --workspace` compila e passa (inclusi `enemies.rs`, `dragon.rs`, `masquerade.rs`, `lighthouse.rs`).
    *   Test di migrazione DB su un dump con personaggi che possiedono ciascuna delle 36 armi classiche in mano, borsa, deposito e sacchetta: tutti accedono senza errori con arma runica e runa equivalente funzionanti.

--------------------------------------------------------------------------------

## 6. Verifiche future e Strategia di Rollback

### 6.1 Matrice delle verifiche future (da eseguire durante l'implementazione)

| Area | Suite / File di test | Copertura richiesta |
|---|---|---|
| **Baseline cooldown (Fase 0)** | `crates/rules/tests/inventory.rs` | Cooldown per tasto su cambio spell/arma, `share_left`, nemici per-spell, `start_for`, persistenza `has_keys` dopo respawn/battaglia. |
| **Compilazione e catalogo (Fase 1)** | `crates/content/tests/published.rs` + nuovi test compile-fail/check | `u16` cataloghi, completezza 4 blocchi runa, `aura` non ricorsiva, `toggle` con costo e senza CC-immunity, `category` limiti 2Q/4W, integrità `key`. |
| **Motore combattimento (Fase 2)** | `crates/rules/tests/runic_combat.rs` (nuovo), `control.rs`, `channels.rs`, `projectiles.rs`, `shoves.rs` | Formula Scudo→Difese→Vita, `penetration`, `most`, `escalation` (`Crowd`/`Even`/`Order`), Morsa resistenza CC unica, freno rallentamenti 6s/10s, `recast`, `Path`, `Gather`, `held`, `toggle` vs Ruggito, `aura` Torcia, `parries`, `stops_projectiles`, `rests`, `Trap` invisibile oltre 3 caselle, limiti `Action` (8/8, 10s). |
| **Contenuti e bilanciamento (Fase 3)** | `crates/rules/tests/balance.rs`, `dragon.rs`, `runic_balance.rs` (nuovo) | 3 vs 4 Cataclismi Fire su cuoio T1; Verga senza runa (125 danni); Clap di gruppo; ritirata 5v5 (>=20s) vs 1v5 (<10s); Drago e dungeon battibili con armature a 3 spell e nuovo scudo. |
| **UI, Input e Ispezione (Fase 4)** | `crates/client/tests/interface.rs`, `crates/client/tests/online/network.rs` | Mira 2 punti nelle 3 modalità, rilascio `held`, icona `toggle`, badge `recast`, finestra ispezione (4 stati, memoria aperto/chiuso, rate-limit 2/s, filtro privacy). |
| **Economia e DB (Fase 5)** | `crates/server/tests/storage.rs`, `crates/client/tests/online/saves.rs`, `crates/rules/tests/crafting.rs` | `Masterpiece(T) < Normal(T+1)`, usura `<15%` / `1%`, riparazione Martino (runa resta rotta), atomicità Selce, fallback sicuro su `rune` sconosciuta in DB. *(Dettagli economici in [design_draft_economia_rune.md](design_draft_economia_rune.md).)* |
| **KO, Respawn, Recap e Loot (Fase 6)** | `crates/rules/tests/ko.rs` (nuovo), `sacks.rs` (da `loot.md`), `crates/server/tests/storage.rs` | Tutti i 5 CUJ di `design_draft_ko.md` + CUJ 1–8 di `docs/designs/loot.md`; disconnessione da KO; privacy `DamageRecap`; atomicità DB dopo crash. |
| **Rimozione e migrazione (§ 5)** | `crates/server/tests/migration_cleanup.rs` (nuovo al momento della scelta) | Verifica zero account bloccati su migrazione Opzione A o Opzione B. |

### 6.2 Strategia di Rollback

Ogni fase è progettata per poter essere annullata in modo pulito senza corrompere dati o bloccare il resto del gioco:

*   **Rollback di Fase 0 (cooldown per tasto):** revert isolato dei 7 file del diff cooldown; non tocca il database (i cooldown non sono salvati su disco).
*   **Rollback di Fasi 1–3 (armi runiche MVP):** le armi classiche non sono state toccate. Per le armature a 3 spell, i file delle 21 spell rimosse restano su disco: il ritorno alle 5 spell richiede la modifica di **9 righe** (i 9 file in `items/{helmets,armors,shoes}/`). Se in ambiente di prova sono già stati salvati oggetti runici su DB, applicare lo script SQL dell'Opzione A (§ 5.1) prima del downgrade.
*   **Rollback di Fase 4 (UI/VFX/Ispezione):** interamente client + un comando di sola lettura (`Inspect`). Revertibile senza impatto su salvataggi o bilanciamento.
*   **Rollback di Fase 5 (economia/rarità/durabilità):** le migrazioni SQL sono **puramente additive** (colonne nuove con `DEFAULT` su `items`). Un rollback del binario ignora le colonne aggiunte o le converte via Opzione A senza perdita di righe né di `item_log`.
*   **Rollback di Fase 6 (KO/Respawn/Recap):** non modifica lo schema degli oggetti in `items` (la parte KO è stato runtime + estensione `Leaving` in memoria). Revertibile indipendentemente dalle armi e dal mercato.
*   **Coordinamento rete:** ogni fase che altera componenti replicati, mappa città o catalogo incrementa `crates/rules/src/net.rs::PROTOCOL` (in aggiunta al controllo automatico di `drago_content::fingerprint()`), impedendo mismatch silenziosi tra client e server in caso di deploy o rollback.
