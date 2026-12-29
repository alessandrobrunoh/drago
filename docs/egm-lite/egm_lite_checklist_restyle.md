# Nuovo aspetto di tutta l'interfaccia

Questo file non si chiama `egm_lite_checklist.md` perché quello è già la lista della
Fama, usata dall'altro thread. Le fasi `goldfish`, `exec` e `review` di questo lavoro
leggono **questo** file.

## Che cosa deve succedere

1. Tutte le finestre e la schermata di gioco seguono il tema scelto in
   Impostazioni → Aspetto: Cuoio e pergamena oppure Ferro e notte.
2. Si capisce subito che cosa è un titolo, che cosa si può premere e qual è l'azione
   principale.
3. I testi si leggono: poche grandezze, colori scelti per il fondo su cui stanno.
4. Non cambia niente di come si gioca: tasti, clic, trascinamenti, testi dei messaggi
   e regole restano uguali.

Il riferimento è la [galleria 1920×1080](artifact://drago-interfacce-1920-1080-3ecaabdc),
in entrambi i temi. Dove il bozzetto e il gioco non coincidono, vince il gioco: numeri e testi
del bozzetto sono di esempio.

## Controlli trasversali per il nuovo bozzetto

- [ ] Cambiare tema senza chiudere le finestre, salvare la preferenza locale e
      verificarla al riavvio. Condividere geometria e interazioni fra i due temi.
- [ ] Verificare a 1920×1080 che borsa, dettagli e profilo lascino libere le spell.
- [ ] Distinguere il profilo privato con Fama dall'ispezione pubblica con equipaggiamento e spell.
- [ ] Mostrare carico, limite e rallentamento previsti usando le regole del peso.
- [ ] Distinguere qualità Normal da qualità non prevista: nel secondo caso omettere
      grado e bordo dedicato. Mostrare la durabilità solo se applicabile.
- [ ] Provare arma compatibile, scelta pietra, anteprima, conferma, sostituzione,
      runa distrutta e Gold insufficienti con le regole di Armi 2.0.

## Decisioni

- **Cuoio come predefinito, Ferro come alternativa.** Il confronto iniziale è in
  [`egm_lite_alternatives.md`](egm_lite_alternatives.md).
- **La Fama viene prima.** Profilo, statistiche, inventario, scheda degli oggetti e
  buff si toccano solo dopo aver ricevuto quel lavoro. Le parti 1 e 2 possono partire.
- **Due pause.** Dopo l'inventario e dopo la schermata di gioco si mostrano le foto
  all'utente, prima di continuare.
- **I test di questo lavoro si scrivono e si lanciano**, come chiesto per la Fama.

## Regole dello stile

### Misure

- Ogni immagine si vede a **tre volte** la sua grandezza, come le icone. Così un pixel
  del disegno è sempre un numero intero di pixel dello schermo:
  [`INTERFACE_ZOOM`](../../crates/client/src/render/zoom.rs#L16) vale 3.
- Una cornice non può essere più piccola di tre volte la sua immagine, o Bevy ne
  rimpicciolisce gli angoli e i pixel si deformano. Pulsanti alti 30: immagine alta al
  massimo 10. Finestre: immagine di 28, quindi almeno 84.

### Testi

| Uso | Carattere | Grandezza |
|---|---|---|
| Titolo di finestra | Jersey 10 | 34 |
| Titolo interno, azione principale | Jersey 15 | 26 |
| Testo normale, pulsanti | Jersey 15 | 21 |
| Testo secondario | Jersey 15 | 18 |
| Numeri su icone e barre | Jersey 20 | 18 |

Fuori scala restano solo il titolo del gioco e «Sei caduto». Oggi le grandezze sono 20.

### Colori sulla carta

| Uso | Colore | Contrasto con la carta |
|---|---|---|
| Testo | `#3a2230` | 10,1 |
| Secondario | `#6b4634` | 5,7 |
| Prezzi e valori | `#8f2038` | 6,0 |
| Bonus | `#1f6b3a` | 4,5 |

- Il testo sulla carta **non** ha l'ombra. L'ombra resta al testo chiaro su nastro,
  pulsanti, barre e mondo.
- Il tier si vede dal bordo della casella e dal numero, non solo dal colore del nome.
- Errore, malus e colori delle due squadre: stessa regola, contrasto almeno 4,5.

## Lavori

### 0. Punto di partenza

- [ ] Annotare qui il commit di partenza (`884bc4c`) e lo stato della cartella. Questo
      file, `egm_lite_alternatives.md`, `egm_lite_checklist.md` e `design_draft.md` non
      vanno su git.
- [ ] Controllare lo spazio sul disco prima di compilare: erano rimasti 13 GB. Sotto i
      6 GB ci si ferma e si avvisa l'utente, senza cancellare niente.
- [ ] Lanciare i test dell'interfaccia prima delle modifiche e annotare quelli che
      falliscono già.
- [ ] Salvare le foto «prima» con
      [`snapshot`](../../apps/client/examples/snapshot.rs), in `target/snapshots/before`.
      Aggiungere le scene che mancano: mercato, ispezione, gruppo, accesso, mappa di un
      dungeon e riepilogo della morte.

### 1. Disegni (`tools/atlas`)

- [ ] Nuovo `tools/atlas/src/interface.rs`, con i colori di
      [`palette.rs`](../../tools/atlas/src/palette.rs): cornice della finestra, nastro del
      titolo, pulsante normale, pulsante principale, pulsante spento, casella vuota,
      casella scelta, solco delle barre, linea divisoria, trama della carta. Per i
      pulsanti anche la versione sotto il mouse: schiarire un'immagine con un colore
      non può superare i colori che ha già.
- [ ] [`main.rs`](../../tools/atlas/src/main.rs#L106): i gruppi nuovi nel foglio
      `effects.png`. I nomi finiscono in `_ICON` o `_ICONS`, o
      [`pack`](../../tools/atlas/src/main.rs#L480) ne taglia i bordi vuoti.
- [ ] Un test: ogni cornice ha gli angoli uguali a due a due, lati che si possono
      allungare e nessun pixel mezzo trasparente.
- [ ] Rigenerare immagini e [`frames.rs`](../../crates/client/src/render/frames.rs), e
      controllare che le altre immagini non cambino.

### 2. Stile comune (`crates/client`)

- [ ] Nuovo `crates/client/src/ui/style.rs`: colori, grandezze e pezzi pronti. Ogni
      finestra usa questi e non sceglie più valori suoi. Contiene: finestra con nastro
      e X, pulsante normale e principale, linguetta, casella con tier e quantità,
      barra, riga di elenco, divisoria, campo di testo.
- [ ] [`render/atlas.rs`](../../crates/client/src/render/atlas.rs#L107): `frame()`, un'immagine
      a nove pezzi presa dall'atlas, e i tre caratteri al posto di uno.
- [ ] `apps/client/assets/fonts/`: Jersey 15 e Jersey 20, della stessa famiglia, con la
      loro licenza OFL. Aggiornare il [`README`](../../README.md#L405).
- [ ] [`ui/mod.rs`](../../crates/client/src/ui/mod.rs#L96): `button`, `label`, `panel`,
      `button_frame` e `text_button` passano al nuovo stile. Restano `Pressed`, cioè il
      suono, e `BackgroundColor` sulle finestre: i test la usano per
      [trovare la finestra](../../crates/client/tests/interface.rs#L1433).
- [ ] Le chiamate a colori e grandezze scritte a mano nelle finestre non ancora rifatte
      devono restare leggibili anche a metà lavoro.

### 3. Inventario, poi pausa

Da qui serve il lavoro sulla Fama già unito.

- [ ] Prendere le modifiche del thread principale e risolvere gli eventuali conflitti.
- [ ] [`inventory/view.rs`](../../crates/client/src/ui/inventory/view.rs#L94): borsa da 8
      colonne per 3 righe, equipaggiamento in due righe accanto al personaggio. I 24
      posti restano gli stessi. I nomi dei posti vuoti e i consigli sui clic passano in
      un riquadro che compare col mouse.
- [ ] [`item_card.rs`](../../crates/client/src/ui/item_card.rs#L45): stessa scheda ovunque,
      con icona, tier, valori allineati a destra e spell.
- [ ] [`container.rs`](../../crates/client/src/ui/inventory/container.rs),
      [`sack.rs`](../../crates/client/src/ui/inventory/sack.rs),
      [`discard.rs`](../../crates/client/src/ui/inventory/discard.rs): Deposito, sacchi,
      casse e domanda prima di distruggere.
- [ ] L'azione principale della scheda usa solo ordini che esistono già. Se il gioco non
      ha un ordine per «Indossa» da quel punto, il pulsante non si mette.
- [ ] **Pausa:** foto a 1280×720 e a 2560×1440, da approvare.

### 4. Schermata di gioco, poi pausa

- [ ] [`hud/layout.rs`](../../crates/client/src/ui/hud/layout.rs): barra della vita, spell,
      cavalcatura, richiamo, boss, zona e schermata della morte. Il tasto sta sotto
      l'icona della spell e la ricarica resta leggibile.
- [ ] [`hud/update.rs`](../../crates/client/src/ui/hud/update.rs#L46): colori di «manca mana»,
      ricarica e spell bloccata sul nuovo fondo.
- [ ] [`hud/recap.rs`](../../crates/client/src/ui/death/draw.rs) e
      [`hud/tips.rs`](../../crates/client/src/ui/hud/tips.rs).
- [ ] [`badges.rs`](../../crates/client/src/ui/badges.rs#L110): profilo proprio e di chi è
      selezionato. I due profili insieme finiscono prima della barra del boss.
- [ ] [`statuses.rs`](../../crates/client/src/ui/statuses.rs#L255): buff, malus e riquadro con
      la spiegazione.
- [ ] [`minimap.rs`](../../crates/client/src/ui/minimap.rs#L32): cornice intorno alla mappa.
      `WIDTH` e `HEIGHT` contano la cornice, perché
      [le finestre si mettono accanto](../../crates/client/src/ui/mod.rs#L171).
- [ ] [`companions.rs`](../../crates/client/src/ui/companions.rs),
      [`gains.rs`](../../crates/client/src/ui/gains.rs),
      [`waypoint.rs`](../../crates/client/src/ui/waypoint.rs),
      [`speed.rs`](../../crates/client/src/ui/speed.rs).
- [ ] **Pausa:** foto in giro, in combattimento e con il boss, da approvare.

### 5. Città

- [ ] [`market/`](../../crates/client/src/ui/market/mod.rs#L480): linguette, filtri, elenco,
      dettaglio e totale, in tutte e cinque le schede.
- [ ] [`crafting.rs`](../../crates/client/src/ui/crafting.rs): artigiani, stalliere e guida.

### 6. Persone

- [ ] [`stats.rs`](../../crates/client/src/ui/stats.rs): scheda del personaggio, con la Fama.
- [ ] [`inspect.rs`](../../crates/client/src/ui/inspect/mod.rs),
      [`party.rs`](../../crates/client/src/ui/party.rs),
      [`scoreboard.rs`](../../crates/client/src/ui/scoreboard.rs),
      [`chat.rs`](../../crates/client/src/ui/chat.rs). La chat resta scura e trasparente: sta
      sopra il gioco e si legge mentre si combatte.

### 7. Il resto

- [ ] [`menu.rs`](../../crates/client/src/ui/menu.rs) e
      [`login.rs`](../../crates/client/src/ui/login.rs). Il drago resta al centro.
- [ ] [`settings.rs`](../../crates/client/src/ui/settings.rs),
      [`world_map.rs`](../../crates/client/src/ui/world_map.rs),
      [`battle.rs`](../../crates/client/src/ui/battle.rs),
      [`lobby.rs`](../../crates/client/src/ui/lobby.rs),
      [`dungeon.rs`](../../crates/client/src/ui/dungeon.rs).
- [ ] Togliere da `ui/mod.rs` i colori e i pezzi vecchi che nessuno usa più.

### 8. Documenti

- [ ] Nuovo `docs/designs/interfaccia.md`: regole dello stile, pezzi pronti e come si
      disegna una finestra nuova.

### 9. Test

- [ ] `ui/style.rs`: contrasto almeno 4,5 per ogni coppia di testo e fondo, calcolato
      dai colori veri.
- [ ] `ui/style.rs`: ogni pulsante, casella e barra pronta è grande almeno tre volte la
      sua immagine.
- [ ] [`interface.rs`](../../crates/client/tests/interface.rs#L1414): inventario con scheda
      aperta, mercato e artigiani stanno nello schermo e non coprono né la mappa né la
      barra delle spell, a 1280×720. Il controllo sulle spell è nuovo.
- [ ] Aggiornare i test che cercano un tier, un colore o un'immagine precisa, come
      [`check_tier_mark`](../../crates/client/tests/interface.rs#L2317). Controllano la stessa
      cosa di prima: nessuna verifica si toglie o si indebolisce.
- [ ] Un test: il clic sulla cornice di una finestra non fa camminare il personaggio.

### 10. Verifica finale

- [ ] `cargo fmt --all --check`, clippy con `-D warnings`, test del client e di
      `tools/atlas`, poi tutti gli altri.
- [ ] Foto «dopo» di tutte le scene, confrontate con quelle «prima».
- [ ] Provare il gioco: trascinare oggetti, scorrere elenchi, cambiare grandezza della
      finestra, tutte le finestre aperte una volta.
- [ ] Commit separati: disegni, stile comune, poi uno per ogni gruppo di finestre.

## Escluso

- Funzioni nuove, tasti nuovi, finestre da spostare o ridimensionare, scelta tra più
  temi.
- Icone di oggetti e spell, personaggi e mondo.
- Nomi, numeri dei danni e scritte sopra i personaggi: stanno nel mondo, non
  nell'interfaccia.
- Push su GitHub e unione con il thread principale: solo se richiesti.

## Rischi e assunzioni

- `[⚠️ UNVERIFIED]` La somiglianza con Albion si basa su ciò che si conosce del gioco,
  non su immagini ufficiali confrontate. Decide l'utente, sul bozzetto e nelle due
  pause.
- `[⏳ ACK]` Non ci sono ancora foto vere dell'interfaccia di oggi: «Oggi» nel bozzetto
  è ricostruito dal codice. Le foto vere arrivano al punto 0.
- `[⏳ ACK]` Le finestre che cambiano con lo stato si ricostruiscono da capo. Con più
  immagini per finestra il lavoro aumenta: si misura con l'inventario pieno e il mercato
  aperto, confrontando i fotogrammi al secondo prima e dopo.
- `[⏳ ACK]` Bevy sa allungare a nove pezzi un'immagine presa da un foglio, verificato
  nel codice della versione 0.20.1. L'aspetto con le finestre strette si controlla con
  le foto a 1280×720.
- `[⏳ ACK]` Il lavoro sulla Fama può cambiare i punti di codice indicati qui: i
  collegamenti alle righe si ricontrollano al punto 3.

---

### 🔍 Assumption Lifecycle Legend:

- `[⚠️ UNVERIFIED]`: Siloed external contract. Requires indisputable evidence to
  verify.
- `[⏳ ACK]`: Acknowledged assumption. Factual evidence unavailable; risk accepted
  and opaque-box empirical test strictly scheduled.
