# Economia delle armi runiche: persistenza, NPC, Gold e integrazioni

*   **Stato:** Draft (solo progettazione)
*   **Ambito:** Progetto `drago` — economia, persistenza degli oggetti e integrazioni progressive delle armi runiche accanto alle armi classiche
*   **Fonti di riferimento:**
    *   `design_draft_pietre.md` *(fonte primaria per rune, rarità, durabilità, Agata, Selce, Martino)*
    *   `design_draft_ko.md` *(stato a terra / KO, esecuzione, resoconto)*
    *   `docs/designs/loot.md` *(sacchette, full loot, bottino nemici, Spada di legno, stalliere)*
    *   `docs/designs/mercato.md` *(Gold, ordini, Mercato e Mercato nero — nel repository si trova sotto `docs/designs/`, non in radice)*
    *   `docs/designs/deposito.md` *(già implementato nel codice: `0005_vault.sql` e `crates/rules/src/items/vault.rs`)*
*   **Esclusione esplicita:** **nessuna parte di questo documento riguarda l'arena** (battaglie sull'isola, 50v50, code o regole specifiche d'arena sono fuori ambito).

--------------------------------------------------------------------------------

## 1. Overview e strategia di consegna

L'obiettivo di questo documento è definire il disegno economico e di persistenza necessario per **provare subito le armi runiche accanto alle armi classiche**, senza dover attendere la realizzazione completa del Mercato o del Full Loot, e fissare al tempo stesso i contratti puliti con cui Mercato, Mercato nero, Deposito, Sacchette e KO/Full Loot si integreranno nei passi successivi.

Nelle bozze esistenti emerge una dipendenza circolare da sciogliere:
*   `design_draft_pietre.md` assumeva che i **Gold** arrivassero con il Mercato e che quindi le armi runiche potessero essere provate solo dopo o insieme al Mercato.
*   `docs/designs/mercato.md` e `docs/designs/loot.md` collocano invece l'introduzione dei **Gold** nella Consegna 1 del loot (prima del Mercato).

**Scelta architetturale chiave (Proposta):** estrarre la primitiva minimale dei **Gold** (saldo per personaggio, dotazione iniziale di 1000 Gold e registro di audit `gold_totals`) nella **Fase 1**, insieme ai 4 nuovi dati persistenti di `Item` (`rarity`, `durability`, `rune`, `rune_broken`) e ai 3 NPC runici (**Agata**, **Selce**, **Martino**). In questo modo:
1.  Il test completo delle armi runiche (creazione gratuita da Oreste o con rarità da Bruna, acquisto rune da Agata, prima incastonatura, sostituzione da Selce, usura fino a rottura della runa `< 15%` e blocco a `1%`, riparazione da Martino, custodia nel Deposito già esistente) funziona **senza Mercato e senza Full Loot**.
2.  Il modello dati di `items` e `characters` nasce già pronto per Mercato, Mercato nero, Sacchette e Full Loot, evitando migrazioni distruttive o riscritture successive.

```mermaid
flowchart TD
    D0["Esistente nel codice: Città, Crafting, Deposito 0005_vault.sql"]
    F1["Fase 1 (MVP prioritario): Gold base + rarità/durabilità/runa + Agata, Selce, Martino + Deposito esteso"]
    F1B["Fase 1b (opzionale): Faucet Gold leggero da nemici per prove prolungate"]
    F3A["Fase 3a: StepBatch DB + Sacchette + Bottino nemici (loot.md Consegna 1)"]
    F2["Fase 2: Mercato e Mercato nero con esemplari runici e buy order filtrati"]
    F3B["Fase 3b: KO + Full Loot PvP + Spada di legno + Stalliere Tullio"]

    D0 --> F1
    F1 -. "se 1000 Gold non bastano nelle prove" .-> F1B
    F1 --> F3A
    F3A --> F2
    F3A --> F3B
```

---

## 2. Fatti nel codice, decisioni acquisite, proposte e dipendenze mancanti

Per mantenere separato ciò che esiste realmente da ciò che va deciso o costruito, ogni elemento è classificato esplicitamente.

### 2.1 Fatti verificati nel codice attuale

| Area | Stato verificato nel repository | Riferimenti |
|---|---|---|
| **Deposito** | **Già implementato end-to-end:** 48 slot su `Inventory.vault`, componente `AtVault`, `Place::Vault(usize)`, `deposit_materials()`, tabella `items` con `vault` e `vault_city`, vincolo `items_one_place CHECK (num_nonnulls(bag, worn, vault) = 1)`. | `crates/server/migrations/0005_vault.sql`, `crates/rules/src/items/vault.rs`, `crates/rules/src/items/inventory.rs`, `crates/client/src/ui/inventory/container.rs` |
| **Identità degli oggetti** | `Item` contiene `id`, `count`, `created_by: Option<Signature>`, `chosen: [u8; MOST_GROUPS]` e `serial: Option<u128>` (`#[serde(skip)]`). Il DB usa `items.id uuid PRIMARY KEY` e traccia i passaggi in `item_log`. `created_by` non viene sovrascritto in `ON CONFLICT (id) DO UPDATE`. | `crates/rules/src/items/inventory.rs`, `crates/server/src/storage.rs`, `crates/server/migrations/0001_characters.sql`, `0004_crafted_items.sql` |
| **Persistenza server** | Un solo task Tokio (`storage::keep`) consuma `Work::{Save, Load, Finish}` in ordine FIFO. Ogni `Work::Save` salva un solo `Character` in una transazione PostgreSQL. Su errore DB non transitorio (`!is_passing`), oggi logga `error!` e fa `break` senza fermare il server. | `crates/server/src/storage.rs`, `crates/server/src/records.rs` |
| **Login in volo (`is_stale`)** | `Records` mantiene `loading: HashMap<u64, Loading>` con flag `is_stale`: se arriva un `save` mentre un personaggio è in caricamento, forza una rilettura. I personaggi con ticket emesso stanno in `Expected`. | `crates/server/src/records.rs`, `crates/server/src/people.rs` |
| **Catalogo e limite 256** | `crates/content/build.rs` genera tutti gli enum (`SpellId`, `StatusId`, `ItemId`, `NpcId`, `ActorKind`, `DungeonId`, `MapId`) con `#[repr(u8)]` (limite 256). Ci sono anche cast `as u8` su `ItemId` in `definition/item.rs` e `items/mod.rs`. | `crates/content/build.rs:181`, `crates/content/src/definition/item.rs:258`, `crates/content/src/items/mod.rs:116` |
| **NPC e città** | Esistono 3 NPC (`Crafter` Bruna a `(0,-6)`, `FreeCrafter` Oreste a `(-6,0)`, `DungeonGuide` Caronte a `(5,-5)`). `NpcDef` usa flag booleani (`is_free`, `opens_dungeons`). Il Deposito è a `(4,4)`. Il quadrante sud-ovest della città (`PAVING = 14`, `PALISADE = 15`) è libero. | `crates/content/src/definition/npc.rs`, `crates/content/src/npcs/`, `crates/rules/src/world/city.rs` |
| **Stacking e materiali** | `ItemDef::stacks()` coincide oggi con `self.slot.is_none()`. `Inventory::deposit_materials()` sposta tutto ciò per cui `stacks()` è `true`. | `crates/content/src/definition/item.rs:268`, `crates/rules/src/items/inventory.rs:294` |
| **UI slot e selezione** | Il bordo selezionato di una casella inventario usa oggi `GOLD` (`view.rs:203`). Non esistono ancora bordi rarità, barre durabilità né badge runa. | `crates/client/src/ui/inventory/view.rs:200-238`, `crates/client/src/ui/item_card.rs` |
| **Morte e drop attuali** | `mark_dead` inserisce subito `Dead`; `respawn` riporta in città dopo `PLAYER_RESPAWN = 3.0s` senza perdere oggetti. I nemici lasciano `GroundItem` non salvati nel DB (15% piastre, 1% lupo di brina). `LINGER = 20s` per disconnessioni in combattimento/dungeon. | `crates/rules/src/combat/damage.rs`, `crates/rules/src/actors/player/respawn.rs`, `crates/rules/src/items/drops.rs`, `crates/server/src/people.rs` |
| **Protocollo rete** | `PROTOCOL = 0x0D2A_7005`; `ProtocolHasher` include `drago_content::fingerprint()`. `VisibilityFilter for Controller` limita la replica di componenti privati al solo proprietario. | `crates/rules/src/net.rs`, `crates/content/src/lib.rs` |
| **Assenze verificate** | Nel codice attuale **non esistono**: Gold, rune, rarità, durabilità, Agata, Selce, Martino, Tullio, Mercato, Mercato nero, sacchette, KO, `StepBatch`. | Verifica via ricerca su `crates/` |

### 2.2 Decisioni acquisite dalle fonti di design

*   **Da `design_draft_pietre.md` (fonte primaria):**
    *   3 rune (`Fire`, `Pietra`, `Holy`), nessuna rarità/tier/potenziamento sulle rune; non si creano e i nemici non le lasciano.
    *   Prezzo fisso di **Agata**: **300 Gold** per ogni runa, scorta illimitata, non ricompra.
    *   Prima runa incastonata da soli dalla borsa (fuori combattimento, con conferma).
    *   Cambio runa solo da **Selce** in città: **150 / 300 / 600 Gold** per tier 1 / 2 / 3; la runa vecchia viene **distrutta**; la nuova la porta il giocatore; conferma tenendo premuto 1 secondo; vietato se durabilità `< 15%`.
    *   Rarità fissa alla creazione: `Normal` (60%, +0%), `Good` (25%, +20%), `Outstanding` (10%, +45%), `Excellent` (4%, +70%), `Masterpiece` (1%, +95%) della differenza verso il tier successivo (tier 3 usa il delta T2->T3); Oreste e nemici danno sempre `Normal`; bordo oro doppio con borchie per Masterpiece e selezione casella spostata al bianco.
    *   Durabilità da `1%` a `100%` in centesimi di punto; cala di `0,15%` per minuto di combattimento attivo (arma colpendo, armature subendo); sotto il `15%` la runa si **rompe permanentemente** (resta visibile spaccata, arma passa agli effetti `plain`); all'`1%` l'oggetto non dà statistiche, né attacco né spell.
    *   Riparazione da **Martino** in città: prezzo pieno da 1% a 100% pari a **100 / 200 / 400 Gold** per T1 / T2 / T3, proporzionale alla parte mancante, più **fee del 10%** (da scheda NPC), entrambi arrotondati per eccesso; riparare **non** recupera una runa distrutta.
    *   I 4 dati (`rune`, `rune_broken`, `rarity`, `durability`) stanno **sull'oggetto**, non sul personaggio.
    *   Cancellare una runa dal gioco non blocca il login: l'arma torna senza runa.
*   **Da `docs/designs/mercato.md`:**
    *   1000 Gold iniziali per personaggi nuovi ed esistenti (una volta sola); Gold mai negativi, non occupano borsa, visibili solo al proprietario, non si perdono morendo.
    *   Due mercati in città: **Mercato** (fee vendita 3%, fee ordine 1%) e **Mercato nero** (fee vendita 1%, fee ordine 3%), con ordini e Ritiri separati; fee NPC addizionale da 2% al centro a 0% al bordo città (20 caselle); arrotondamento per eccesso; 20 slot tra ordini e Ritiri per mercato; scadenza 30 giorni; fee pagata dal venditore; divieto di comprare da sé stessi; tutte le fee escono dal gioco.
*   **Da `docs/designs/loot.md` e `design_draft_ko.md`:**
    *   Ultimo colpo di un mostro -> **KO** (30s PvE, 3 min se colpo PvP negli ultimi 10s), nessuna perdita di oggetti; esecuzione da altro giocatore (canalizzazione 5s, interrotta da qualsiasi danno) o ultimo colpo di un giocatore -> **morte** con full loot.
    *   Sacchetta per 3 minuti, persistente al riavvio; chi arriva primo prende; scadenza distrugge contenuto e contabilizza i Gold persi come sink.
    *   Alla morte si perdono anche le cavalcature (cavallo ricomprabile dallo stalliere **Tullio** a 200 Gold); chi rinasce senza armi riceve la **Spada di legno** (`bound = true`).

### 2.3 Proposte introdotte da questo documento

1.  **Disaccoppiamento Gold dal Mercato:** `Gold` e `gold_totals` entrano in Fase 1, rendendo Agata, Selce e Martino subito utilizzabili senza attendere Fase 2 o Fase 3.
2.  **Rappresentazione intera della durabilità (`u16` in basis point `100..=10000`):** elimina drift di `f32`, arrotondamenti incoerenti nei prezzi di Martino e test instabili sulle soglie `1500` (`15,00%`) e `100` (`1,00%`).
3.  **Usura a passi discreti (`WearTracker`):** evita di marcare `Changed<Inventory>` a ogni tick/secondo e di inondare PostgreSQL e la rete.
4.  **Rune sciolte stackabili ma escluse da `Deposita materiali`:** separazione tra `ItemDef::stacks()` e `ItemDef::is_material()`.
5.  **Refactoring `NpcDef` con `NpcRole`:** sostituisce i flag booleani per garantire a compile-time che ogni NPC svolga un solo mestiere.
6.  **Rarità di casse drago/dungeon in Fase 1:** sempre `Normal` (come Oreste e nemici), preservando il ruolo del crafting da Bruna.
7.  **Regole per Ordini di acquisto (Buy Orders) in Fase 2:** aggiunta di `min_rarity`, `rune_filter` e requisito di integrità (`durability == 100%` e `!rune_broken`) per risolvere il Punto debole #31 di `design_draft_pietre.md`.
8.  **Spada di legno esente da durabilità/rarità/runa:** garantisce che un giocatore a 0 Gold dopo full loot non resti mai bloccato con un'arma all'1%.
9.  **Guardie anti-doppio-invio nei comandi NPC** e **fail-fast del server** su errore DB permanente.

### 2.4 Dipendenze mancanti

*   **Per Fase 1 (bloccanti per provare le armi runiche):**
    *   Definizione di `#[rune]` e `RuneId` (dal lavoro sulle spell/armi runiche di `design_draft_pietre.md`).
    *   Le 6 armi runiche (T1–T3) e le 3 rune come `ItemId` acquistabili in borsa (oppure `ItemId` dedicato per ciascuna runa sciolta: `RuneFire`, `RuneStone`, `RuneHoly` collegato a `RuneId`).
    *   Passaggio da `#[repr(u8)]` a `#[repr(u16)]` in `crates/content/build.rs`.
    *   Asset/icone per rune (integre, spaccate, sigilli), bordi rarità e i 3 NPC (Agata, Selce, Martino).
*   **Per Fase 2 (bloccanti per Mercato e Mercato nero):**
    *   `Work::CommitStep(StepBatch)` transazionale multi-entità in `drago-server` (condiviso con Fase 3a).
    *   Attributo `#[market]` e campo `tradable` su `ItemDef`.
*   **Per Fase 3 (bloccanti per Full Loot e KO):**
    *   Meccanica `KnockedOut` + esecuzione 5s (`design_draft_ko.md`).
    *   Attributo `bound` su `ItemDef`, `gold`/`loot` su `#[enemy]`, `Work::CommitStep(StepBatch)` e tabella `sacks`.

---

## 3. Modello dati e identità degli esemplari

### 3.1 Estensione di `Item`

Oggi `Item` (`crates/rules/src/items/inventory.rs`) ha 5 campi (`id`, `count`, `created_by`, `chosen`, `serial`). In Fase 1 si aggiungono i 4 dati di `design_draft_pietre.md`:

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Rarity {
    #[default]
    Normal = 0,
    Good = 1,
    Outstanding = 2,
    Excellent = 3,
    Masterpiece = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub count: u8,
    pub created_by: Option<Signature>,
    chosen: [u8; MOST_GROUPS],
    /// Rarità fissata alla creazione. Sempre `Normal` per materiali, cavalcature e rune sciolte.
    pub rarity: Rarity,
    /// Durabilità in centesimi di punto percentuale: `100` = 1.00%, `1500` = 15.00%, `10_000` = 100.00%.
    pub durability: u16,
    /// Runa incastonata (solo su armi runiche). `None` per tutto il resto.
    pub rune: Option<RuneId>,
    /// True se la runa è stata distrutta dal calo sotto il 15%. Implica `rune.is_some()`.
    pub rune_broken: bool,
    /// Identità persistente (UUID sul DB), mai serializzata verso il client ordinario.
    #[serde(skip)]
    pub serial: Option<u128>,
}
```

**Invarianti di dominio su `Item`:**
1.  `durability` è sempre in `100..=10_000`. Un oggetto che non si consuma (materiali, rune sciolte, cavalcature, attrezzi, Spada di legno) resta fisso a `10_000`.
2.  Se `rune.is_none()`, allora `rune_broken` è sempre `false`.
3.  Solo le armi runiche (`id.def().accepts_rune()`) possono avere `rune.is_some()`.
4.  **Runa effettiva in combattimento:** `item.active_rune()` restituisce `item.rune.filter(|_| !item.rune_broken && item.durability > 100)`. Se `rune_broken == true`, la runa resta visibile nell'UI (icona spaccata, tooltip, ispezione, Martino, Selce, Mercato) ma l'arma usa gli effetti `plain`.
5.  **Oggetto inutilizzabile (`durability == 100`, cioè `1,00%`):** l'oggetto può restare indossato o nella borsa, ma `Inventory::stats`, `Inventory::attack` e `Inventory::spell` lo ignorano del tutto (nessuna statistica, nessun attacco automatico, nessuna spell).

### 3.2 Identità degli esemplari e ciclo di vita

| Categoria oggetto | Ha `serial` (UUID DB)? | Conserva lo stesso UUID quando cambia stato? | Campi immutabili | Campi mutabili |
|---|---|---|---|---|
| **Arma runica** | Sì | **Sempre**: crafting -> borsa -> incastonatura -> usura -> rottura runa -> riparazione -> cambio runa da Selce -> Deposito -> Mercato/Ritiri -> Sacchetta -> nuovo proprietario | `id`, `kind`, `created_by`, `rarity` | `spells`, `durability`, `rune`, `rune_broken`, collocazione/proprietario |
| **Arma classica / Armatura** | Sì | **Sempre**, attraverso tutte le collocazioni e riparazioni | `id`, `kind`, `created_by`, `rarity` | `spells`, `durability`, collocazione/proprietario |
| **Attrezzo / Cavalcatura** | Sì | **Sempre** (`rarity = Normal`, `durability = 10_000`, `rune = None`) | `id`, `kind`, `created_by`, `rarity` | `spells` (solo mount da combattimento), collocazione/proprietario |
| **Materiale / Runa sciolta (stackabile)** | Sì, uno per mucchio | Il mucchio mantiene il proprio UUID finché non si unisce a un altro mucchio o non si divide (`split` assegna un nuovo UUID al sotto-mucchio) | `id`, `kind`, `rarity = Normal` | `count`, collocazione/proprietario |

**Regola critica sull'identità della runa incastonata:**
*   Quando una runa sciolta viene incastonata (da soli o da Selce), **1 unità della runa sciolta viene consumata** (se era l'ultima del mucchio, la riga della runa sciolta viene eliminata da `items` e registrata come uscita in `item_log`).
*   L'arma **non cambia UUID**: riceve semplicemente `rune = Some(new_rune)` e `rune_broken = false`.
*   Da Selce, la runa precedente era già uno stato dell'arma e viene sovrascritta/distrutta senza mai generare un nuovo esemplare di runa sciolta.

**Nota su `item_log`:**
*   Oggi `item_log` registra `(item uuid, kind, character, is_gain, at)` solo quando una riga `items` entra o esce dal possesso di un personaggio (`storage.rs:199-210`).
*   Con le armi runiche, il passaggio di proprietà di un esemplare (in Fase 2 tramite Mercato e in Fase 3 tramite Sacchetta) aggiorna `owner` sulla stessa riga `id` senza `DELETE + INSERT`, preservando l'intera storia dell'UUID.
*   **Proposta opzionale di osservabilità:** aggiungere una colonna opzionale `reason text` su `item_log` (default `'inventory'`, valori `'craft'`, `'buy_rune'`, `'socket_consume'`, `'discard'`, `'market_trade'`, `'sack_loot'`, `'sack_expire'`) per distinguere facilmente una runa consumata in incastonatura da una distrutta o venduta. Non è bloccante per Fase 1 ma ha costo quasi nullo.

### 3.3 Calcolo della rarità

Come definito in `design_draft_pietre.md`:
*   **Estrazione alla creazione da Bruna:** `Normal` 60%, `Good` 25%, `Outstanding` 10%, `Excellent` 4%, `Masterpiece` 1%.
*   **Fonti sempre `Normal`:** Oreste (artigiano gratuito), drop dei nemici, cassa del drago e casse dei dungeon *(proposta per coerenza in Fase 1)*, equipaggiamento iniziale, Spada di legno.
*   **Formula:** sia $V_t$ una statistica dell'oggetto al tier $t \in \{1, 2, 3\}$ e $f(r) \in \{0.00, 0.20, 0.45, 0.70, 0.95\}$ la frazione di rarità:
    *   Per $t \in \{1, 2\}$: $\Delta = V_{t+1} - V_t$
    *   Per $t = 3$: $\Delta = V_3 - V_2$
    *   Valore effettivo: $V(t, r) = V_t + \Delta \cdot f(r)$
*   Si applica a `AttackDef.damage` e ai campi positivi di `ItemDef.stats` (`health`, `mana`, `damage`, `healing`, `physical_defence`, `magic_defence`, ecc.) che scalano fra tier. Non modifica spell, attese, mana delle spell né penetrazione.
*   Un `Masterpiece` di tier $t$ ha $f = 0.95$, quindi resta sempre strettamente inferiore al `Normal` di tier $t+1$ per qualunque oggetto.

### 3.4 Regole di durabilità e rottura della runa

*   **Unità:** `u16` in centesimi di punto (`10_000` = 100,00%, `1_500` = 15,00%, `100` = 1,00%).
*   **Usura a tempo:** `0,15%` (`15` unità) per minuto di combattimento attivo:
    *   **Arma indossata:** perde `15` unità per ogni minuto cumulativo in cui il giocatore colpisce un bersaglio ostile (con attacco automatico o spell).
    *   **Elmo, Armatura, Scarpe indossati:** perdono `15` unità per ogni minuto cumulativo in cui il giocatore subisce almeno un colpo ostile (anche assorbito da scudo).
    *   **Sotto il 15% (`durability < 1_500`):** se l'arma ha `rune.is_some()` e `!rune_broken`, `rune_broken` diventa `true` **per sempre**; una spell già in lancio/volo termina con la runa attiva, la successiva usa `plain`.
    *   **All'1% (`durability == 100`):** clamp inferiore a `100`; l'oggetto smette di fornire statistiche, attacco automatico e spell.
*   **Calcolo del costo di riparazione da Martino (interi esatti, zero float):**
    *   Costo base pieno da `1%` (`100`) a `100%` (`10_000`), cioè per `9_900` unità mancanti: `BASE_FULL = [100, 200, 400]` Gold per Tier 1, 2, 3.
    *   Con `missing = 10_000 - durability` (in `1..=9_900`):
        *   `base_cost = (missing as u64 * base_full).div_ceil(9_900)`
        *   `fee = (base_cost * npc_fee_bps).div_ceil(10_000)` *(con `npc_fee_bps = 1_000` per il 10%)*
        *   `total = base_cost + fee`
    *   Verifica sull'esempio di `design_draft_pietre.md` (Spada T2 al 50%, `missing = 5_000`, `base_full = 200`):
        *   `base_cost = ceil(5000 * 200 / 9900) = ceil(101.0101) = 102` Gold
        *   `fee = ceil(102 * 1000 / 10000) = ceil(10.2) = 11` Gold
        *   `total = 113` Gold — **coincide al singolo Gold con la fonte primaria**.
    *   La stessa funzione pura `repair_quote(tier, durability, fee_bps)` vive in `drago-rules` ed è usata sia dal server sia dalla UI del client.

### 3.5 Rune sciolte: stacking e separazione da "Materiali"

*   **Proposta:** le rune sciolte (`RuneFire`, `RuneStone`, `RuneHoly` come `ItemId` dedicati con riferimento a `RuneId`) sono **stackabili fino a 99** (non hanno tier, rarità, durabilità né firma: sono completamente fungibili), ma **non** sono materiali di crafting.
*   Si introduce `ItemDef::is_material(&self) -> bool` (vero per risorse raccolte `source.is_some()` e ingredienti di ricette come `DragonScale`), separato da `ItemDef::stacks(&self) -> bool` (vero per materiali e rune sciolte).
*   `Inventory::deposit_materials()` usa `is_material()`, così il tasto **"Deposita materiali"** nel Deposito non sposta per errore le rune sciolte che il giocatore porta da Selce o in borsa.
*   *Alternativa scartata (non stackabili, 1 per slot):* eviterebbe di distinguere `stacks()` da `is_material()`, ma intaserebbe la borsa da 24 posti durante le prove e complicherebbe inutilmente la vendita di più rune al Mercato in Fase 2.

---

## 4. Fase 1 (MVP prioritario) — Minimo per provare le armi runiche senza attendere il mercato

La Fase 1 contiene **esclusivamente** ciò che serve a rendere giocabile, persistente e verificabile l'intero ciclo economico delle armi runiche accanto alle armi classiche.

### 4.1 Valuta `Gold` minima

*   **Componente ECS:** `#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)] pub struct Gold(pub u64);` in `crates/rules/src/gold.rs`.
*   **Dotazione iniziale:** `STARTING_GOLD = 1_000` (sia per nuovi personaggi in `create_account`, sia per personaggi esistenti via migrazione DB, sia in `SoloPlugin` per prove in solitaria).
*   **Operazioni sicure:** `try_spend(amount) -> bool` (checked, mai negativo), `add(amount)` (saturating con soglia di sicurezza `<= i64::MAX as u64` per compatibilità `bigint` PostgreSQL).
*   **Replica e privacy:** `Gold` è replicato nel `Scope` di `VisibilityFilter for Controller` (`crates/rules/src/net.rs`), così nessun client riceve mai i Gold di un altro giocatore.
*   **Audit contabile (`gold_totals`):** tabella `(reason text PRIMARY KEY, amount bigint NOT NULL)` aggiornata nella stessa transazione DB di ogni creazione o rimozione di Gold:
    *   Fonti (Segno `+`): `starting_grant` (+1000 per personaggio), *(in Fase 1b/3a: `enemy_loot`)*.
    *   Pozzi / Sink (Segno `-`): `agata_rune`, `selce_replace`, `martino_repair`, `martino_fee`, *(in Fase 2/3: `market_fee`, `market_order_fee`, `stableman`, `expired_sacks`)*.
*   **Nota sulla sostenibilità delle prove in Fase 1:** con 1000 Gold iniziali ogni personaggio può eseguire subito CUJ 1 (300 Gold), CUJ 2, CUJ 3 (300 + 150/300 Gold) e CUJ 3b (riparazione + nuova runa). Se durante sessioni di playtest lunghe prima della Fase 3a i 1000 Gold non bastassero, si attiva la **Fase 1b opzionale**: aggiungere solo il rilascio diretto di Gold dai nemici secondo la tabella di `loot.md` (Goblin 4–8, Arciere 5–10, Sciamano 8–15, Vharok 300–500) registrati su `gold_totals` (`enemy_loot`), senza ancora introdurre sacchette né full loot.

### 4.2 Persistenza di rarità, durabilità e runa (anche rotta)

*   `Inventory` resta il singolo contenitore per borsa (24), equipaggiamento (6) e Deposito (48).
*   Per evitare una tempesta di scritture DB e pacchetti di rete dovuti alla durabilità:
    *   Si introduce un componente server-only `WearTracker` sul giocatore con due contatori di secondi attivi di combattimento (`attack_secs: f32`, `hit_secs: f32`) e un flag per il tick corrente (ha colpito / è stato colpito).
    *   Al raggiungimento di `60.0s` su `attack_secs` (rispettivamente `hit_secs`), il sistema sottrae `15` (`0,15%`) all'arma (rispettivamente ai pezzi d'armatura indossati), azzera il contatore di 60s e **solo allora** muta `Inventory` (attivando `Changed<Inventory>`, replica e salvataggio).
    *   Per evitare perdita di usura in sessioni brevi, anche al logout (`Left`) si può applicare la quota proporzionale accumulata (arrotondata per difetto all'unità di centesimo).
    *   Quando la sottrazione fa scendere l'arma da `>= 1_500` a `< 1_500` con runa integra, imposta `rune_broken = true` e invia al solo proprietario un avviso di rottura runa. Lo stesso per le soglie di avviso `2_500` (`25%`), `500` (`5%`) e `100` (`1%`).
*   **Impatto su `Held` e ispezione:** oggi `Held(Option<ItemId>)` replica a tutti solo l'arma in mano. Per mostrare da lontano il colore/forma della runa sull'arma (anche distrutta) serve estendere `Held` con lo stato visibile minimo: `Option<(ItemId, Option<RuneId>, bool /* broken */)>` (o struct `HeldWeapon`). La durabilità precisa e la rarità non viaggiano nel broadcast di `Held`.

### 4.3 Gli NPC di Fase 1 e il refactoring di `NpcDef`

Oggi `NpcDef` usa flag booleani (`is_free`, `opens_dungeons`). Con l'arrivo di Agata, Selce, Martino (e poi Tullio e i Mercanti), si propone di sostituirli con un enum chiuso `NpcRole` che impone a compile-time la regola *"un NPC svolge un solo mestiere"*:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcRole {
    Crafter { is_free: bool },
    DungeonGuide,
    /// Fase 1: Agata (e in Fase 3: Tullio con [(Horse, 200)])
    Vendor { sells: &'static [(ItemId, u64)] },
    /// Fase 1: Selce
    RuneKeeper,
    /// Fase 1: Martino (`fee_bps = 1000` => 10%)
    Repairer { fee_bps: u16 },
    /// Fase 2: Mercanti del Mercato e Mercato nero
    Market { market: MarketId },
}
```

**I 3 nuovi NPC in città (`crates/rules/src/world/city.rs`):**
Stanno vicini nel quadrante sud-ovest (libero e pavimentato dentro `PAVING = 14.0`, lontano dalle porte e dal Deposito `(4,4)`):

| NPC | `key` | Mestiere (`trade`) | Posizione proposta (offset dal centro) | Operazioni e prezzi |
|---|---|---|---|---|
| **Agata** | `"rune_merchant"` | `"Mercante di rune"` | `(-6, 5)` | Vende `RuneFire`, `RuneStone`, `RuneHoly` a **300 Gold** fissi; scorta illimitata; non ricompra. |
| **Selce** | `"rune_keeper"` | `"Custode delle rune"` | `(-4, 6)` | Sostituisce la runa di un'arma runica (integra o distrutta) con una runa portata in borsa dal giocatore; distrugge la vecchia; **150 / 300 / 600 Gold** per T1 / T2 / T3; rifiuta se `durability < 15%`. |
| **Martino** | `"repairer"` | `"Riparatore"` | `(-2, 7)` | Ripara qualunque arma o armatura con `durability < 100%` riportandola a `100%`; base piena **100 / 200 / 400 Gold** (T1/T2/T3) proporzionale al mancante + **10% fee** (entrambi arrotondati per eccesso); **non** ripristina una runa distrutta. |

**Interazione con un NPC (regola unica esistente):**
*   Si generalizza `AtCrafter(NpcId)` in `AtNpc(NpcId)` *(oppure si mantiene `AtCrafter` per compatibilità interna e si usa per tutti gli NPC cittadini come già avviene oggi per `DungeonGuide` in `commands.rs:288` — rinominarlo in `AtNpc` è più chiaro e riduce ambiguità)*.
*   Apertura entro `REACH = 1.8` caselle, chiusura automatica oltre `WALK_AWAY = 4.0`, alla morte, al KO, alla disconnessione o entrando in un'altra finestra (Deposito/Cassa).

**Contratti dei 4 comandi economici di Fase 1 (su `PlayerCommand`):**

1.  **Comprare da un `Vendor` (`BuyFromNpc { item: ItemId }`, usato da Agata in Fase 1 e da Tullio in Fase 3):**
    *   Precondizioni server: vivo, non in KO, `AtNpc(npc)` con `NpcRole::Vendor { sells }` contenente `(item, price)`, `gold >= price`, `inventory.has_room(Item::new(item))`.
    *   Effetto atomico: `gold -= price`, `inventory.add(Item::new(item))` (`Normal`, `10_000`), `gold_totals["agata_rune"] -= price`.
2.  **Incastonare la prima runa (`SocketRune { weapon: Place, rune_slot: Place, expected_weapon: ItemId, expected_rune: ItemId }`):**
    *   Precondizioni server: vivo, **fuori combattimento (`!InCombat`)**, `weapon` in `Bag` o `Equipped(Weapon)` *(Nota: `design_draft_pietre.md` dice "nella borsa", accettare anche `Equipped(Weapon)` fuori combattimento è comodo se si vuole, ma per fedeltà stretta alla bozza si può limitare a `Bag` o ammettere entrambi purché fuori combattimento; **proposta:** solo `Bag` come scritto nella bozza per coerenza con la regola "si modifica ciò che è nella borsa", evitando side-effect sull'arma in mano)*, `rune_slot` in `Bag`, arma runica con `rune.is_none()`, `durability >= 1_500`, `rune_slot` contiene una runa sciolta coerente con `expected_rune`.
    *   Effetto atomico: consuma 1 unità da `rune_slot`, imposta `weapon.rune = Some(rune_id)`, `weapon.rune_broken = false`. Costo: 0 Gold.
3.  **Cambiare runa da Selce (`ReplaceRune { weapon: Place, rune_slot: Place, expected_weapon: ItemId, expected_old_rune: RuneId, expected_old_broken: bool, expected_new_rune: ItemId }`):**
    *   Precondizioni server: vivo, `!InCombat`, `AtNpc(Selce)`, `weapon` in `Bag` o `Equipped(Weapon)`, arma runica con `rune == Some(expected_old_rune)` e `rune_broken == expected_old_broken` *(guardia anti-doppio-invio!)*, `durability >= 1_500` (altrimenti errore esplicito "Ripara prima da Martino"), `rune_slot` in `Bag` con `expected_new_rune`, `gold >= selce_price(tier)` (150/300/600).
    *   *Caso particolare:* se la runa attuale è **integra** (`!rune_broken`) e uguale alla nuova, rifiutare (evita di sprecare 300+ Gold per errore). Se invece la runa attuale è **distrutta** (`rune_broken == true`), **permettere** di rimettere la stessa runa (es. Holy rotta -> nuova Holy, come in CUJ 3b di `design_draft_pietre.md`!).
    *   Effetto atomico: `gold -= price`, consuma 1 unità da `rune_slot`, imposta `weapon.rune = Some(new_rune)`, `weapon.rune_broken = false`, `gold_totals["selce_replace"] -= price`.
4.  **Riparare da Martino (`RepairItem { place: Place, expected_item: ItemId, max_total: u64 }`):**
    *   Precondizioni server: vivo, `AtNpc(Martino)`, `place` in `Bag` o `Equipped(_)`, oggetto riparabile (arma/armatura non `bound`) con `id == expected_item`, `durability < 10_000`, `total = repair_quote(...) <= max_total`, `gold >= total`.
    *   Effetto atomico: `gold -= total`, `item.durability = 10_000` (`rune` e `rune_broken` restano **invariati**), `gold_totals["martino_repair"] -= base_cost`, `gold_totals["martino_fee"] -= fee`.

### 4.4 Integrazione con il Deposito (già esistente)

*   Nessuna nuova struttura di storage per il Deposito: i 4 campi nuovi sono già colonne della tabella `items` dove risiedono gli oggetti con `vault IS NOT NULL`.
*   `Inventory::swap` sposta l'intera struct `Item` (`Copy`), quindi `rarity`, `durability`, `rune`, `rune_broken` e `serial` si conservano automaticamente in ogni movimento Borsa <-> Deposito e Equipaggiamento <-> Deposito.
*   Il Deposito può custodire sia armi (con runa integra, distrutta o senza) sia rune sciolte.
*   Selce, Martino e l'incastonatura manuale **non** accedono al Deposito: prima si ritira in borsa (regola già fissata in `docs/designs/deposito.md`).
*   `deposit_materials()` esclude le rune sciolte.

### 4.5 Rimozione del limite a 256 voci di catalogo

*   In `crates/content/build.rs:181`, cambiare `#[repr(u8)]` in `#[repr(u16)]` per le famiglie generate (fino a 65.536 voci) e sostituire i confronti `as u8` su `ItemId` in `crates/content/src/definition/item.rs` e `crates/content/src/items/mod.rs` con `as u16`.
*   I salvataggi PostgreSQL usano già i `key` testuali (`kind text`, `spells text[]`), quindi cambiare la rappresentazione in memoria non ha alcun impatto sulle righe esistenti nel database.

---

## 5. Fase 2 (Integrazione successiva) — Compravendita, ordini, Mercato e Mercato nero

Questa fase integra `docs/designs/mercato.md` tenendo conto fin dal primo giorno delle proprietà introdotte in Fase 1 (`rarity`, `durability`, `rune`, `rune_broken`). **Non blocca Fase 1.**

### 5.1 Impatto delle proprietà runiche su compravendita e ordini

1.  **Ordini di vendita (`Sell`) e `Compra subito`:**
    *   **Armi, armature, attrezzi e cavalcature** restano venduti **esemplare per esemplare** (`quantity = 1`), come già stabilito in `mercato.md`.
    *   Ogni riga di vendita mostra: prezzo, rarità (bordo + nome), durabilità %, runa (icona/nome + stato integra/distrutta), creatore, spell scelte.
    *   Un'arma usurata (anche all'1%) o con runa distrutta **si può vendere** (`design_draft_pietre.md` Punto debole #31), perché lo stato è esposto chiaramente prima dell'acquisto.
    *   **Rune sciolte:** vendibili come bene fungibile con quantità (come i materiali, fino a 999 per ordine). Poiché Agata le vende sempre a 300 Gold, il mercato secondario troverà prezzi `<= 300 Gold` (es. rune prese in full loot rivendute a sconto).
2.  **Ordini di acquisto (`Buy`) e `Vendi subito` — Risoluzione del Punto debole #31:**
    *   In `mercato.md`, un ordine di acquisto per "Spada 2" accettava qualsiasi "Spada 2". Con rarità, durabilità e runa questa regola diventa sfruttabile: chi piazza un ordine di acquisto pagherebbe prezzo pieno ricevendo un'arma all'1% con runa rotta.
    *   **Proposta di estensione degli ordini di acquisto (solo per equipaggiamento non stackabile):**
        *   `min_rarity: Rarity` *(default `Normal`, cioè accetta `Normal` o superiore; un ordine `Excellent` accetta `Excellent` e `Masterpiece`)*.
        *   `rune_filter: Option<RuneFilter>` *(solo per armi runiche: `Any`, `NoneOnly`, `Specific(RuneId)`)*.
        *   **Requisito fisso di integrità:** un ordine di acquisto accetta solo oggetti con `durability == 10_000` (100%) e `!rune_broken`.
    *   *Perché 100% e `!rune_broken` invece di una soglia libera di durabilità?*

| Alternativa per i Buy Order | Pro | Contro |
|---|---|---|
| **Scelta proposta: `min_rarity` + `rune_filter` + requisito fisso `100%` e `!rune_broken`** | Impossibile rifilare rottami in `Vendi subito`; il venditore che vuole vendere subito ripara prima da Martino (creando un ulteriore sink di Gold); book semplice e leggibile. | Un'arma usurata o con runa rotta si vende solo tramite ordine di vendita (dove il compratore vede esattamente lo stato) oppure dopo averla riparata. |
| Soglia `durability >= 15%` senza runa rotta | Evita una visita a Martino per piccole usure. | Il compratore può ricevere un'arma al 15,1% che si rompe al primo scontro e richiede subito ~180–360 Gold di riparazione. |
| Nessun filtro su buy order (come `mercato.md` originale) | Codice più semplice. | Incompatibile con rarità e durabilità: chiunque consegnerebbe esemplari `Normal` all'1% con runa rotta. |

3.  **Matching automatico (`Compra subito` / `Vendi subito` / incrocio immediato):**
    *   Un ordine `Sell` in arrivo incrocia un `Buy` esistente solo se `sell.item` soddisfa `(buy.kind, buy.min_rarity, buy.rune_filter, durability == 10_000, !rune_broken)` e `buy.price >= sell.price`, dando priorità al prezzo `Buy` più alto e poi al più vecchio, sempre saltando i propri ordini.
    *   Un ordine `Buy` in arrivo incrocia i `Sell` esistenti compatibili dal prezzo più basso e poi più vecchio.
    *   Una sola funzione di esecuzione (`crates/rules/src/market/trade.rs`) conclude tutte le transazioni, calcolando fee e arrotondamento per eccesso su interi.

### 5.2 Mercato e Mercato nero

Resta valido integralmente il disegno di `docs/designs/mercato.md`:
*   Due mercati separati nella città iniziale, con book, ordini, 20 slot e scheda **Ritiri** indipendenti:
    *   **Mercato:** `fee = 3%` sulla vendita, `order_fee = 1%` per aprire un ordine. Due NPC (uno al centro con fee NPC 2%, uno vicino alla porta sud con fee NPC ridotta proporzionalmente alla distanza fino a 0% a 20 caselle).
    *   **Mercato nero:** `fee = 1%` sulla vendita, `order_fee = 3%` per aprire un ordine. Un NPC dedicato in città.
*   **Dinamica specifica con le armi runiche:**
    *   Un esemplare ad alto valore (es. arma T3 `Excellent`/`Masterpiece` con runa integra) o chi usa **Vendi subito** (che non paga `order_fee` sulla parte eseguita all'istante) ha forte incentivo a usare il Mercato nero (1% di fee vendita invece di 3%).
    *   Al contrario, mettere in attesa un'arma di nicchia (es. usurata o con combinazione arma+runa poco richiesta) espone al rischio di scadenza/annullamento: nel Mercato normale la `order_fee` persa è solo l'1% invece del 3%.
*   Non-goals confermati: nessun NPC che compra oggetti per conto del gioco; nessuna asta a rilanci; nessuno scambio diretto P2P.

### 5.3 Estensione dello schema DB in Fase 2 (`0008_market.sql`)

*   Tabella `market_orders` (come da `mercato.md`) con in più le colonne opzionali per i filtri dei Buy Order:
    *   `min_rarity text CHECK (min_rarity IN ('normal','good','outstanding','excellent','masterpiece'))`
    *   `rune_filter text` (`NULL` = qualsiasi, `'none'` = senza runa, oppure `rune_key`)
*   Tabella `trades` con opzionali `rarity text`, `rune text`, `rune_broken boolean` per audit e storico leggibile delle compravendite.
*   Tabella `items`: aggiunta di `market_order uuid REFERENCES market_orders`, `pickup_market text`, `pickup_slot smallint` e aggiornamento del vincolo `items_one_place`.

---

## 6. Fase 3 (Integrazione successiva) — Full Loot, KO, Sacchette e Bottino Nemici

Questa fase integra `docs/designs/loot.md` e `design_draft_ko.md` senza alterare nessuna regola della Fase 1. Può essere divisa in **Fase 3a** (Sacchette + Bottino nemici + `StepBatch`, prerequisito anche per Fase 2) e **Fase 3b** (KO + Full Loot PvP + Spada di legno + Stalliere Tullio).

### 6.1 Matrice KO vs Morte PvP per economia e oggetti runici

| Evento | Stato personaggio | Oggetti in borsa / addosso (incluse armi runiche e rune sciolte) | Deposito / Mercato / Ritiri | Gold | Durabilità / Runa |
|---|---|---|---|---|---|
| **Ultimo colpo di un mostro/boss** | **KO** (30s PvE; 3 min se colpo PvP negli ultimi 10s) | **Nessuna perdita**, nessuna sacchetta creata | Intatti | Intatti | Nessuna usura extra; nessuna rottura extra |
| **Rialzo a fine timer KO** | Vivo sul posto (30% HP, 3s grazia mostri) | Tutti conservati | Intatti | Intatti | Stato invariato |
| **Disconnessione durante KO** | Resta nel mondo fino a scadenza timer KO (supera `LINGER = 20s`) | A rischio solo se eseguito prima dello scadere | Intatti | Intatti | Stato invariato |
| **Esecuzione completata (5s canalizzazione) o ultimo colpo PvP** | **Morto** (schermata morte + resoconto; tasto **Rinasci** dopo 3s) | **Tutti svuotati subito** in una **Sacchetta** (tranne `bound = true`), inclusi cavallo/cavalcature e rune sciolte | Intatti | **Conservati** | Conservati identici nella sacchetta (nessuna rottura extra alla morte) |
| **Scadenza sacchetta (3 min)** | — | Distrutti definitivamente (insieme alle rune incastonate) | Intatti | Gold dentro la sacchetta distrutti e segnati in `gold_totals` (`expired_sacks`) | — |

### 6.2 Regole economiche specifiche di Fase 3

*   **Preservazione completa nella Sacchetta:** una sacchetta (`sacks`) referenzia le stesse righe di `items` (con `owner = NULL, sack = sack_id` — il vincolo `items_one_place` garantisce che ogni esemplare stia o sul giocatore o nella sacchetta, mai in entrambi). Ogni arma mantiene UUID, `created_by`, `spells`, `rarity`, `durability`, `rune`, `rune_broken`.
*   **Niente perdita o usura parziale alla morte:** coerente con `loot.md` Non-Goals e `design_draft_pietre.md`. La durabilità resta il sink di chi sopravvive a lungo; il full loot ridistribuisce (o fa scadere) gli esemplari e crea domanda di sostituzione runa da Selce quando il vincitore trova una runa diversa da quella che desidera.
*   **Bottino dei nemici (`#[enemy]`):**
    *   Gold secondo `between(min, max)` (Goblin 4–8, Arciere 5–10, Sciamano 8–15, Vharok 300–500) -> entrano nella sacchetta e vengono contabilizzati in `gold_totals` (`enemy_loot`) al momento della creazione della sacchetta.
    *   Oggetti estratti da `loot = [...]` nascono sempre `Normal`, `durability = 10_000`, `rune = None`, `rune_broken = false`. I nemici non lasciano rune sciolte.
*   **Spada di legno (`bound = true`):**
    *   Consegnata al `Rinasci` (o al login) se il personaggio non ha nessuna arma né in mano né in borsa.
    *   `bound = true` -> rifiutata da Deposito, Cassa, Mercato e Sacchetta; sostituibile solo indossando un'altra arma (nel qual caso sparisce).
    *   **Proposta:** arma classica (non accetta rune), `Normal`, **esente da usura** (`durability` fissa a `10_000`), per garantire la ripartenza anche a 0 Gold.
*   **Stalliere Tullio:** usa lo stesso `NpcRole::Vendor { sells: &[(ItemId::Horse, 200)] }` già introdotto in Fase 1 per Agata. I 200 Gold escono dal gioco su `gold_totals["stableman"]`.

---

## 7. Transazioni, concorrenza e consistenza

### 7.1 Analisi dei limiti del codice attuale

Nel codice attuale (`crates/server/src/storage.rs` e `records.rs`):
1.  Il mondo Bevy esegue i sistemi di gioco in `FixedUpdate` a 60 Hz (`TICKS_PER_SECOND = 60.0`) su stato ECS serializzato: due comandi nello stesso tick vengono eseguiti uno dopo l'altro in `handle_commands`.
2.  Tuttavia, la persistenza oggi invia un `Work::Save(Box<Character>)` per singolo personaggio, **non** un'unica transazione per l'intero passo.
3.  In `storage::keep`, un errore DB non transitorio (`!is_passing`) provoca un `break` del ciclo di retry e lascia il server in esecuzione con uno stato in memoria non salvato.

### 7.2 Modello transazionale in Fase 1 (mono-personaggio)

In Fase 1 **nessuna operazione economica trasferisce oggetti o Gold tra due giocatori**: Agata, Selce, Martino, incastonatura manuale, Deposito e usura agiscono sempre su un singolo `Character` (e incrementano `gold_totals`).

*   **Validazione atomica in memoria:** ogni operazione clona `Inventory` e calcola il nuovo `Gold` (come già fa `crafting::craft`); se qualsiasi controllo fallisce (distanza, stato vivo/KO, `!InCombat`, `durability < 15%`, Gold insufficienti, borsa piena, mismatch dello stato atteso), nulla viene applicato e il giocatore riceve un avviso mirato.
*   **Protezione da doppio clic / lag / pacchetti fuori ordine:**
    *   I comandi distruttivi o onerosi (`SocketRune`, `ReplaceRune`, `RepairItem`) portano i parametri di stato atteso (`expected_weapon`, `expected_old_rune`, `expected_old_broken`, `expected_new_rune`, `max_total`). Se un client invia due volte lo stesso comando prima di ricevere la replica, il secondo trova lo stato già cambiato e viene scartato senza effetti.
    *   Il rate limit di `handle_commands` (`MOST_COMMANDS = 16` per tick) resta attivo.
*   **Singola transazione PostgreSQL per salvataggio di `Character`:**
    *   Estensione di `storage::save` affinché nella stessa transazione (`pool.begin()` ... `commit()`):
        1.  Aggiorni `characters` (incluso `gold`).
        2.  Esegue `write_items` con le nuove colonne, **senza mai sovrascrivere `created_by` e `rarity`** nella clausola `ON CONFLICT (id) DO UPDATE`.
        3.  Applicare gli eventuali delta `gold_totals` generati dalle operazioni del personaggio (passati insieme nel messaggio `Work::Save` o nel `StepBatch` se anticipato).
*   **Fail-fast su errore DB permanente:** se `!is_passing(&problem)` (es. violazione di `CHECK`, `UNIQUE`, vincolo `items_one_place` o schema incoerente), `storage::keep` notifica il server per arrestarsi immediatamente in modo controllato invece di proseguire con stato corrotto.

```mermaid
sequenceDiagram
    participant C as Client
    participant W as Mondo Bevy (60 Hz)
    participant Q as Coda storage::keep
    participant DB as PostgreSQL

    C->>W: ReplaceRune (arma, runa_nuova, attesa: Fire/integra)
    W->>W: Controlla AtNpc(Selce), !InCombat, durability >= 1500, Gold >= prezzo
    W->>W: Applica su copia: Gold -= prezzo, consuma runa, arma.rune = Pietra, broken = false
    W-->>C: Replica Inventory + Gold aggiornati
    W->>Q: Enqueue salvataggio (Character + delta gold_totals)
    Q->>DB: BEGIN
    Q->>DB: UPDATE characters SET gold = ...
    Q->>DB: DELETE/UPSERT items (preserva UUID, created_by, rarity)
    Q->>DB: UPDATE gold_totals SET amount = amount - prezzo
    Q->>DB: COMMIT
```

### 7.3 Modello transazionale in Fase 2 e Fase 3 (multi-entità: `StepBatch`)

Quando entrano Sacchette (Fase 3a) e Mercato (Fase 2), uno stesso passo di simulazione può spostare un oggetto dal giocatore A a una sacchetta o dal venditore B al compratore C.

*   **Unica transazione per passo (`Work::CommitStep(StepBatch)`):**
    *   A fine tick, `records.rs` raccoglie in un unico `StepBatch` tutto ciò che è cambiato in quel passo:
        *   personaggi online modificati (inventario + Gold + posizione/vita),
        *   delta Gold per personaggi offline (`gold_deltas: Vec<(u64, i64)>`),
        *   sacchette create, aggiornate, svuotate o scadute,
        *   ordini di mercato creati/aggiornati/chiusi, oggetti in Ritiri e righe `trades`,
        *   delta di `gold_totals`.
    *   `storage::keep` esegue l'intero `StepBatch` in **una sola transazione PostgreSQL**. Se il server si arresta prima del `COMMIT`, si perdono al massimo gli ultimi istanti, ma lo stato su disco è sempre coerente (nessun oggetto duplicato o sparito, somma Gold esatta).
*   **Concorrenza tra vendite e login/logout (3 stati del venditore):**
    1.  *Nel mondo:* il pagamento accredita `Gold` direttamente sul componente ECS in memoria (incluso nel `StepBatch`).
    2.  *In ingresso o in attesa ticket (`Loading` o `Expected`):* il pagamento applica il delta in DB nel `StepBatch`, marca `loading.is_stale = true` (se in caricamento) e aggiorna `expected.gold += delta` (se già in `Expected`) prima che l'entità venga spawnata.
    3.  *Scollegato:* `UPDATE characters SET gold = gold + $delta WHERE id = $1` dentro il `StepBatch` (delta additivo, mai sovrascrittura assoluta).
*   **Concorrenza su Sacchette ed Esemplari del Mercato:**
    *   Ogni oggetto in una sacchetta riceve un `sack_slot_id: u32` monotono mai riusato; due richieste simultanee sullo stesso `sack_slot_id` vengono serializzate nel tick: la prima vince, la seconda riceve "Già preso".
    *   Ogni esemplare in vendita al Mercato è indirizzato da `order_id: Uuid`; un secondo compratore riceve "Già venduto" senza toccare i suoi Gold.
    *   Gli acquisti di materiali/rune sciolte includono `max_total` confermato dal client; se il prezzo sale nel frattempo, il server compra solo quanto rientra in `max_total`.
*   **Invariante di conservazione dei Gold (verificabile a ogni checkpoint):**
    $$\sum \text{characters.gold} + \sum \text{market\_orders.locked\_gold} + \sum \text{sacks.gold} = \sum \text{gold\_totals.amount}$$

---

## 8. Migrazione e rollback sicuri

### 8.1 Migrazioni SQL incrementali

Le migrazioni seguono la numerazione attuale di `crates/server/migrations/` (l'ultima esistente è `0005_vault.sql`):

#### Migrazione Fase 1: `0006_gold_and_item_traits.sql`

```sql
-- 1. Gold sui personaggi (1000 anche per i personaggi già esistenti)
ALTER TABLE characters
    ADD COLUMN gold bigint NOT NULL DEFAULT 1000 CHECK (gold >= 0);

-- 2. Registro contabile dei Gold creati e rimossi dal gioco
CREATE TABLE gold_totals (
    reason text PRIMARY KEY,
    amount bigint NOT NULL DEFAULT 0
);

INSERT INTO gold_totals (reason, amount)
SELECT 'starting_grant', count(*) * 1000
FROM characters
ON CONFLICT (reason) DO UPDATE SET amount = excluded.amount;

-- 3. Nuovi attributi persistenti sull'oggetto (compatibili con tutti gli esemplari esistenti)
ALTER TABLE items
    ADD COLUMN rarity text NOT NULL DEFAULT 'normal'
        CHECK (rarity IN ('normal', 'good', 'outstanding', 'excellent', 'masterpiece')),
    ADD COLUMN durability smallint NOT NULL DEFAULT 10000
        CHECK (durability BETWEEN 100 AND 10000),
    ADD COLUMN rune text,
    ADD COLUMN rune_broken boolean NOT NULL DEFAULT false,
    ADD CONSTRAINT items_broken_needs_rune CHECK (rune IS NOT NULL OR NOT rune_broken);
```

*   **Sicurezza su DB con dati esistenti:** tutti i `ADD COLUMN ... DEFAULT` in PostgreSQL 11+ sono istantanei e non riscrivono fisicamente la tabella; ogni oggetto già salvato ottiene `rarity = 'normal'`, `durability = 10000` (100%), `rune = NULL`, `rune_broken = false`; ogni personaggio già salvato ottiene `gold = 1000` e il relativo credito è riflesso esattamente in `gold_totals` così l'invariante contabile vale dal primo istante.

#### Migrazioni Fasi successive (schema di riferimento)

*   `0007_sacks.sql` (Fase 3a): crea `sacks(id uuid PRIMARY KEY, name text, x real, y real, gold bigint CHECK (gold >= 0), seconds_left real)`; rende `items.owner` nullable quando `sack IS NOT NULL`; aggiunge `items.sack uuid REFERENCES sacks`; aggiorna `items_one_place CHECK (num_nonnulls(bag, worn, vault, sack) = 1)` e check `((owner IS NULL) = (sack IS NOT NULL))`.
*   `0008_market.sql` (Fase 2): crea `market_orders` (con `min_rarity` e `rune_filter`) e `trades`; aggiunge su `items` le colonne `market_order uuid REFERENCES market_orders`, `pickup_market text`, `pickup_slot smallint` e aggiorna `items_one_place`.

### 8.2 Compatibilità di rete

*   Ad ogni fase che modifica la mappa della città (aggiunta di Agata, Selce, Martino in Fase 1; Mercanti in Fase 2; Stalliere in Fase 3) o il layout dei pacchetti:
    *   Incrementare `drago_rules::net::PROTOCOL` (oggi `0x0D2A_7005`).
    *   `drago_content::fingerprint()` cambia automaticamente con l'aggiunta di `RuneId`, nuove armi e nuovi NPC, impedendo connessioni di client disallineati.

### 8.3 Strategia di rollback sicuro

Vanno distinti **due scenari di rollback**, entrambi coperti da procedure deterministiche:

#### Scenario A: Rollback operativo di deploy (Fase 1)
1.  Prima di applicare `0006_gold_and_item_traits.sql` in produzione/staging, eseguire un backup completo (`pg_dump --format=custom`).
2.  **Rollback pulito (preferito):** arrestare il server, ripristinare il backup pre-migrazione e riavviare il binario precedente.
3.  **Rollback in-place (solo emergenza se si vogliono preservare nuovi account/movimenti fatti nel frattempo):** arrestare il server, convertire/rimuovere eventuali `items` con `kind` appartenente ad armi/rune nuove (altrimenti il binario precedente bloccherebbe il login in `storage::load` su `ItemId::from_key`), eseguire lo script di down manuale (`DROP TABLE gold_totals`, `ALTER TABLE characters DROP COLUMN gold`, `ALTER TABLE items DROP CONSTRAINT items_broken_needs_rune, DROP COLUMN rune_broken, DROP COLUMN rune, DROP COLUMN durability, DROP COLUMN rarity`, `DELETE FROM _sqlx_migrations WHERE version = 6`) e riavviare il binario precedente.

#### Scenario B: Rimozione definitiva del tipo di arma sconfitto (CUJ 9 di `design_draft_pietre.md`)
Oggi `crates/server/src/storage.rs:299` blocca il login se un oggetto salvato ha un `kind` sconosciuto (`ItemId::from_key(&kind) == None`). Per garantire che **nessun personaggio resti chiuso fuori**:

*   **Rimozione di una singola runa:** già sicura a runtime. In `storage::read_item`, se `rune` è valorizzata ma `RuneId::from_key(&key)` è `None`, l'arma viene caricata come `rune = None, rune_broken = false` (stesso schema già usato da `SpellId::from_key` in `storage.rs:311`). Le rune sciolte rimosse vanno invece convertite via migrazione SQL (es. rimborso 300 Gold ciascuna) prima di eliminare il relativo `ItemId`.
*   **Se si tengono le armi classiche e si cancellano le armi runiche:**
    1.  Prima di rimuovere le definizioni dal codice, applicare una migrazione SQL dedicata di uscita che:
        *   converte le armi runiche salvate (`sabre*`, `flamberge*`, ecc.) nell'equivalente arma classica dello stesso tier (mantenendo `created_by` e `rarity`, azzerando `rune`/`rune_broken`/`spells`),
        *   rimborsa eventuali rune incastonate integre e rune sciolte (in borsa, Deposito, Ritiri o ordini aperti) al valore nominale (es. 300 Gold ciascuna) aggiornando `gold_totals`,
        *   annulla eventuali ordini di mercato su armi runiche restituendo i Gold bloccati ai compratori.
    2.  Solo dopo si rimuovono i file di contenuto runico e i 3 NPC (o solo Agata e Selce, se rarità/durabilità/Martino restano).
*   **Se si tengono le armi runiche e si cancellano le armi classiche:**
    1.  Spostare prima le ~20 spell condivise con nemici/boss (`goblin`, `dragon`, `shaman`, `masquerade`) in un modulo spell nemici dedicato.
    2.  Applicare la migrazione SQL di conversione dalle armi classiche salvate verso le armi runiche corrispondenti dello stesso tier (preservando `created_by`, `rarity`, `durability`).

---

## 9. Specifiche UI

### 9.1 Fase 1 — Inventario, Deposito, Scheda oggetto e 3 NPC

1.  **Caselle di Inventario e Deposito (`crates/client/src/ui/inventory/view.rs`):**
    *   **Bordo rarità:** `Normal` grigio (`EDGE`), `Good` verde, `Outstanding` blu, `Excellent` viola, `Masterpiece` bordo oro doppio con quattro borchie agli angoli.
    *   **Selezione casella:** passa da `GOLD` (attuale `view.rs:203`) a **bianco**, così da non confondersi mai con il bordo Masterpiece.
    *   **Badge runa sull'angolo dell'arma:** forma + colore della runa (rombo/fiamma Fire, quadrato/montagna Pietra, cerchio/sole Holy); se `rune_broken == true`, icona grigia e spaccata con forma riconoscibile.
    *   **Barra durabilità:** sottile barra sul bordo inferiore dell'icona per armi e armature (verde `> 25%`, gialla `15%..=25%`, rossa `< 15%`; lampeggio icona e `Notice` testuale alle soglie `25%`, `15%` «Runa distrutta», `5%`, `1%` «Oggetto inutilizzabile»).
    *   **Contatore Gold:** visibile nell'header della finestra Inventario e nella finestra Statistiche (`crates/client/src/ui/stats.rs`).
2.  **Scheda oggetto (`crates/client/src/ui/item_card.rs`):**
    *   Mostra etichetta rarità colorata accanto al Tier, statistiche già calcolate con il bonus di rarità, durabilità in percentuale (`87%` o `14,8%` sotto il 25%), stato runa:
        *   Runa attiva: nome runa, ruolo e valori delle 3 spell con quella runa.
        *   Runa distrutta: avviso rosso «Runa distrutta — funziona come senza runa (ripara e sostituisci da Selce)».
        *   Senza runa (su arma runica): avviso «Senza runa» con anteprima sintetica degli effetti con Fire / Pietra / Holy (come da CUJ 5h di `design_draft_pietre.md`).
3.  **Modale di prima incastonatura (drag & drop runa -> arma senza runa in borsa):**
    *   Stesso pannello centrale/inferiore di Selce senza la colonna sinistra e senza prezzo; conferma esplicita con avviso «Una volta incastonata, per cambiarla servirà Selce e questa runa andrà distrutta».
4.  **Finestra di Agata (Mercante di rune):**
    *   Tre schede grandi per Fire, Pietra e Holy (sigillo, ruolo, prezzo fisso 300 Gold, pulsante «Compra» spento se Gold < 300 o borsa piena).
    *   Selezionando una runa mostra in anteprima le 3 spell dell'arma runica attualmente impugnata (o un invito a impugnare un'arma runica se il giocatore ha in mano un'arma classica/nessuna arma).
5.  **Finestra di Selce (Custode delle rune):**
    *   Layout a 3 colonne definito in `design_draft_pietre.md`: sinistra runa attuale (spaccata + «Si distrugge» in rosso), centro arma sul sigillo nuovo, destra scelta della runa nuova tra quelle in borsa.
    *   In basso: confronto prima/dopo delle 3 spell, prezzo fisso per tier (150 / 300 / 600 Gold) e bottone **Tieni premuto 1s** con barra di avanzamento.
    *   Se l'arma selezionata ha `durability < 15%`, il bottone è disabilitato con messaggio esplicito «Durabilità sotto il 15%: ripara prima da Martino».
6.  **Finestra di Martino (Riparatore):**
    *   Elenco di armi e armature (indossate e in borsa) con `durability < 100%`, con barra durabilità e badge runa.
    *   Dettaglio su righe separate: `Riparazione`, `Fee (10%)`, `Totale`, più stato della runa («Runa salva» in verde oppure «Runa già distrutta: riparare non la ripristina» in rosso). Pulsante «Ripara» spento se Gold insufficienti.

### 9.2 Fasi 2 e 3 — Estensioni UI successive

*   **Mercato e Mercato nero (Fase 2):**
    *   Header con saldo Gold, schede `Compra | Vendi | I miei ordini | Ritiri (N)`.
    *   Nella lista esemplari: bordo rarità, badge runa (integra/distrutta), durabilità % e scheda completa al passaggio del mouse.
    *   Nel modulo `Ordine di acquisto` per armi/armature: selettore `Rarità minima`, selettore `Runa` (solo armi runiche) e nota fissa «Accetta solo esemplari al 100% senza runa distrutta».
    *   Nella scheda `Vendi`: anteprima di `Prezzo`, `Fee mercato`, `Fee NPC`, `Fee ordine` (se listing) e `Riceverai`; gli oggetti `tradable = false` o `bound = true` compaiono spenti con spiegazione.
*   **Sacchetta e Resoconto KO/Morte (Fase 3):**
    *   La Sacchetta riusa `crates/client/src/ui/inventory/container.rs` (già costruito per il Deposito) aggiungendo timer decrescente (rosso negli ultimi 30s), riquadro Gold e pulsante `Prendi tutto`; gli slot riusano esattamente la stessa resa di rarità, badge runa e barra durabilità di Fase 1.
    *   Schermata KO/Morte con resoconto danni e tasto `Rinasci` spento durante KO e acceso dopo 3s dalla morte (come da `design_draft_ko.md`).

---

## 10. Mappa dei file coinvolti

I percorsi sono verificati rispetto alla struttura attuale del repository `drago`.

### 10.1 Fase 1 (MVP economico per le armi runiche)

| Crate / Area | File | Azione | Responsabilità |
|---|---|---|---|
| **Macros** | `crates/macros/src/lib.rs` | Modificare | Supporto `#[rune]` (se non già introdotto dal ramo combattimento), `NpcRole` / campi `sells`, `repair_fee`, `rune_keeper` su `#[npc]`. |
| **Content** | `crates/content/build.rs` | Modificare | Passaggio da `#[repr(u8)]` a `#[repr(u16)]`; aggiunta famiglia `RuneId`. |
| **Content** | `crates/content/src/definition/item.rs`, `items/mod.rs` | Modificare | Rimozione cast `as u8` -> `as u16`; `is_material()` distinto da `stacks()`; flag/campo per armi che accettano rune e per oggetti riparabili. |
| **Content** | `crates/content/src/definition/npc.rs` | Modificare | Introduzione `NpcRole` con validazione compile-time ("un mestiere solo"). |
| **Content** | `crates/content/src/items/runes/` *(nuova)* | Creare | Oggetti sciolti `RuneFire`, `RuneStone`, `RuneHoly` (`stacks = true`, `is_material = false`). |
| **Content** | `crates/content/src/npcs/agata.rs`, `selce.rs`, `martino.rs` | Creare | Definizioni dei 3 NPC runici. |
| **Rules** | `crates/rules/src/gold.rs` | Creare | Componente `Gold`, `STARTING_GOLD = 1_000`, `GoldDelta` / motivazioni `GoldReason`, `repair_quote()` su interi esatti. |
| **Rules** | `crates/rules/src/items/rarity.rs` | Creare | Enum `Rarity`, probabilità 60/25/10/4/1%, formula di scaling fra tier (incluso T3 su delta T2->T3). |
| **Rules** | `crates/rules/src/items/durability.rs` | Creare | Costanti `DURABILITY_MAX = 10_000`, `RUNE_BREAK = 1_500`, `DURABILITY_MIN = 100`; `WearTracker` e sistema di usura su `Blow` in combattimento. |
| **Rules** | `crates/rules/src/items/runes.rs` | Creare | Funzioni pure `buy_from_npc`, `socket_first_rune`, `replace_rune`, `repair_item` (con `Refusal` espliciti). |
| **Rules** | `crates/rules/src/items/inventory.rs` | Modificare | Estensione `Item` con `rarity`, `durability`, `rune`, `rune_broken`; `Held` con stato runa; `stats`/`attack`/`spell` ignorano oggetti a `100` (`1%`) e applicano rarità; `deposit_materials()` usa `is_material()`. |
| **Rules** | `crates/rules/src/items/crafting.rs` | Modificare | `AtCrafter` -> `AtNpc` (o esteso); Bruna estrae `Rarity` via `Rng`, Oreste forza `Normal`. |
| **Rules** | `crates/rules/src/actors/player/mod.rs`, `commands.rs`, `orders.rs` | Modificare | Nuovi `PlayerCommand` (`BuyFromNpc`, `SocketRune`, `ReplaceRune`, `RepairItem`), validazione e invio errori/avvisi. |
| **Rules** | `crates/rules/src/world/city.rs` | Modificare | Posizionamento di Agata `(-6,5)`, Selce `(-4,6)`, Martino `(-2,7)`. |
| **Rules** | `crates/rules/src/net.rs` | Modificare | Replica privata di `Gold` in `VisibilityFilter for Controller`; incremento `PROTOCOL`. |
| **Server** | `crates/server/migrations/0006_gold_and_item_traits.sql` | Creare | Colonne `characters.gold`, tabella `gold_totals`, colonne `items.(rarity, durability, rune, rune_broken)` e vincoli. |
| **Server** | `crates/server/src/storage.rs` | Modificare | Lettura/scrittura di `gold`, `gold_totals`, `rarity`, `durability`, `rune`, `rune_broken`; `created_by` e `rarity` immutabili in `ON CONFLICT`; fallback `RuneId::from_key` ignoto -> senza runa; fail-fast su errore DB permanente. |
| **Server** | `crates/server/src/people.rs`, `records.rs` | Modificare | `Character.gold`, `NewPlayer` con `Gold`, tracking `Changed<Gold>` e `GoldDelta` verso `storage::keep`; flush parziale usura su `Left`. |
| **Client** | `crates/client/src/ui/inventory/view.rs`, `hands.rs`, `mod.rs` | Modificare | Bordi rarità, selezione bianca, badge runa, barra durabilità, drag & drop runa -> arma, Gold in header. |
| **Client** | `crates/client/src/ui/item_card.rs`, `stats.rs` | Modificare | Scheda con rarità, durabilità %, stato runa / anteprima 3 rune; Gold in statistiche. |
| **Client** | `crates/client/src/ui/runes/` *(nuova)* | Creare | Finestre di Agata, Selce (con hold 1s), Martino e modale prima incastonatura. |
| **Client / Tools** | `crates/client/src/input.rs`, `render/`, `tools/atlas/` | Modificare | Clic sui 3 NPC, avvisi soglie durabilità, sprite NPC, icone rune integre/spaccate e bordi rarità. |

### 10.2 Fase 2 (Mercato e Mercato nero — integrazione successiva)

| Crate / Area | File | Azione | Responsabilità |
|---|---|---|---|
| **Macros / Content** | `crates/macros/src/lib.rs`, `crates/content/build.rs`, `definition/market.rs`, `markets/`, `npcs/` | Creare / Modificare | Attributo `#[market]`, campo `tradable` su `ItemDef`, `Market`, `BlackMarket` e i 3 mercanti. |
| **Rules** | `crates/rules/src/market/{mod,book,fees,trade}.rs` | Creare | Book in memoria, `min_rarity` e `rune_filter` su buy order, fee mercato + NPC, esecuzione unica delle vendite, Ritiri, scadenza 30 giorni. |
| **Server** | `crates/server/migrations/0008_market.sql`, `crates/server/src/market.rs`, `storage.rs`, `records.rs`, `door.rs` | Creare / Modificare | Tabelle `market_orders` e `trades`, `StepBatch` transazionale, pagamento offline / `Loading` / `Expected`, rate limit 10 req/s, blocco ingressi fino a caricamento ordini. |
| **Client** | `crates/client/src/ui/market/{mod,list,detail,orders}.rs`, `item_card.rs` | Creare / Modificare | Finestra Mercato/Mercato nero con rarità, durabilità %, stato runa e filtri sui buy order. |

### 10.3 Fase 3 (Sacchette, Bottino Nemici, KO e Full Loot — integrazione successiva)

| Crate / Area | File | Azione | Responsabilità |
|---|---|---|---|
| **Macros / Content** | `crates/macros/src/lib.rs`, `definition/{loot,actor,item}.rs`, `items/weapons/wooden_sword.rs`, `npcs/stableman.rs`, `actors/*.rs` | Creare / Modificare | `gold`/`loot` in `#[enemy]`, `bound = true` su `ItemDef`, Spada di legno (esente da durabilità), Stalliere Tullio. |
| **Rules** | `crates/rules/src/items/sack.rs`, `drops.rs` (riscrittura), `combat/ko.rs`, `actors/player/respawn.rs`, `items/vault.rs` | Creare / Modificare | Sacchette persistenti a 3 min, KO (30s / 3 min) + esecuzione 5s, full loot solo su morte PvP/esecuzione, rifiuto `bound` in Deposito/Cassa. |
| **Server** | `crates/server/migrations/0007_sacks.sql`, `crates/server/src/sacks.rs`, `storage.rs`, `records.rs`, `people.rs` | Creare / Modificare | Tabella `sacks`, `StepBatch`, ripristino sacchette al riavvio, permanenza nel mondo per l'intera durata del KO in caso di disconnessione. |
| **Client** | `crates/client/src/ui/inventory/container.rs`, `ui/ko.rs`, `render/sprites/items.rs` | Creare / Modificare | Finestra sacchetta con timer/Gold/`Prendi tutto`, resoconto KO/Morte e icona teschio per esecuzione. |

---

## 11. Piano di verifiche future

*(Nessuna build e nessun test sono stati eseguiti durante questa fase di progettazione.)*

### 11.1 Fase 1 (verifica del minimo runico)

*   **`crates/content/tests/published.rs`:** verifica unicità dei `key` di rune e NPC, compatibilità `#[repr(u16)]`, validazione compile-time di `NpcRole` (rifiuto NPC con doppio mestiere) e separazione `is_material()` / `stacks()`.
*   **`crates/rules/tests/rarity.rs` *(nuovo)*:** su ogni oggetto multi-tier, un `Masterpiece` di tier $t$ ha sempre statistiche strettamente inferiori a un `Normal` di tier $t+1$; Oreste e casse producono sempre `Normal`; distribuzione probabilità Bruna su campione ampio.
*   **`crates/rules/tests/durability_and_runes.rs` *(nuovo)*:**
    *   CUJ 1, 2, 3, 3b, 3c di `design_draft_pietre.md`.
    *   Formula esatta di Martino (es. T2 al 50% -> `102 + 11 = 113 Gold`; T1/T2/T3 all'1% -> `110 / 220 / 440 Gold`).
    *   Passaggio `< 15%` rompe la runa permanentemente; spell già in corso completa con la runa, successiva usa `plain`; riparazione riporta a `100%` ma `rune_broken` resta `true`.
    *   All'`1%` arma e armature danno zero statistiche, zero attacco automatico, zero spell.
    *   Selce rifiuta sotto `15%`, rifiuta stessa runa se integra, accetta stessa runa se distrutta, fallisce atomicamente su Gold insufficienti o arma/runa mancanti.
    *   Doppio invio dello stesso comando `ReplaceRune` o `SocketRune` scartato dalla guardia sullo stato atteso.
    *   Deposito conserva tutti i 4 campi e `deposit_materials()` non sposta le rune sciolte.
*   **`crates/server/tests/storage.rs`:**
    *   Migrazione `0006` su DB con personaggi e oggetti preesistenti: tutti i vecchi personaggi ricevono `1000 Gold`, `gold_totals` torna esatto, tutti i vecchi oggetti diventano `normal` / `10000` / senza runa.
    *   Round-trip DB di arma con runa integra, arma con runa distrutta, Masterpiece usurato nel Deposito; verifica che `created_by` e `rarity` non cambino mai su `UPSERT`.
    *   `RuneId` rimossa dal catalogo: il personaggio entra senza errore e l'arma diventa senza runa.
    *   Fault injection (interruzione DB a metà transazione): nessun Gold perso/duplicato e somma `gold_totals` sempre coerente; errore di vincolo (`CHECK`) arresta il task/server invece di ignorarlo.
*   **`crates/client/tests/interface.rs` e `online/saves.rs`:**
    *   Bordo rarità vs selezione bianca; badge runa integra/spaccata; barra durabilità; finestre di Agata, Selce (rilascio anticipato del hold 1s non conferma) e Martino; Gold non replicati ad altri client.

### 11.2 Fase 2 e Fase 3 (verifiche delle integrazioni successive)

*   **Fase 2 (`crates/rules/tests/market.rs`, `crates/server/tests/market.rs`, `crates/client/tests/online/market.rs`):**
    *   Ordine di acquisto rifiuta esemplari sotto `min_rarity`, con runa sbagliata, sotto `100%` o con runa distrutta; ordine di vendita accetta anche esemplari usurati/rotti e consegna l'esatto esemplare scelto.
    *   Separazione Mercato vs Mercato nero e correttezza delle fee (3%+1% vs 1%+3% + fee NPC).
    *   Crash injection su `StepBatch` e pagamenti a venditore offline, in `Loading` e in `Expected`; conservazione esatta di Gold e UUID su 10.000 ordini simulati.
*   **Fase 3 (`crates/rules/tests/sacks.rs`, `fight.rs`, `crates/server/tests/storage.rs`, `crates/client/tests/online/saves.rs`):**
    *   KO da mostro (anche dopo danni PvP) non fa cadere oggetti; solo morte PvP o esecuzione 5s crea la sacchetta.
    *   Disconnessione durante KO mantiene il personaggio vulnerabile per l'intero timer KO.
    *   Sacchetta conserva UUID, rarità, durabilità e runa (anche rotta) attraverso riavvio del server; concorrenza di 2 giocatori sullo stesso `sack_slot_id`; scadenza a 3 minuti aggiorna `gold_totals`.
    *   Spada di legno rifiutata da Deposito, Mercato e Sacchetta, e non si consuma.

---

## 12. Rischi aperti e punti da decidere prima del rilascio pubblico

1.  **Esaurimento dei 1000 Gold in Fase 1 durante test prolungati:** prima della Fase 3a (bottino Gold dai nemici), un tester che cambia molte rune finirà i 1000 Gold iniziali. Va deciso se accettarlo (creando un secondo personaggio di prova) oppure includere il micro-step Fase 1b (Gold diretti dai nemici).
2.  **Account finti e 1000 Gold iniziali:** già segnalato come rischio accettato in `mercato.md`; prima dell'apertura pubblica servirà una politica anti-farming di Gold da account nuovi (es. Gold iniziali non trasferibili via mercato finché non si verificano criteri minimi, oppure verifica account).
3.  **Equilibrio del sink durabilità / Martino / Selce:** il tasso `0,15%/min` (circa 9,5 ore prima della rottura runa) e i costi di Selce (150/300/600) e Martino (100/200/400 + 10%) sono valori iniziali di `design_draft_pietre.md` da tarare osservando `gold_totals` in esercizio.
4.  **Ispezione di un altro giocatore:** il meccanismo di rete/UI di ispezione definito in `design_draft_pietre.md` (che mostra equipaggiamento, rarità e runa integra/rotta ma non borsa, Gold né durabilità precisa) è complementare a questo documento e va agganciato agli stessi dati `Item` di Fase 1.
