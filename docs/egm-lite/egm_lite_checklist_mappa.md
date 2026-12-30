# Passo 1: camminata tra gli alberi, mappa vicina con N, mappa grande con M

## Che cosa deve succedere

1. Un albero ferma il personaggio solo dove c'è il tronco, non in tutta la casella.
2. N mostra e nasconde la mappa vicina: quadrata, opaca, con N, S, W, E.
3. M apre la mappa grande, più dettagliata di oggi: rilievi, alberi, edifici, icone e
   nomi delle zone.
4. Chi aveva cambiato i tasti non li perde.

Il mondo resta quello di oggi. Bosco nuovo, deserto, acqua, animali, città ed eventi
arrivano nei passi dopo.

## Decisioni prese con l'utente

- N è la mappa vicina e M quella grande. Oggi N apre quella grande.
- La mappa vicina è opaca e quadrata, con le quattro lettere.
- La mappa grande è «enorme, piena di dettagli».
- Bloccarsi ogni tanto va bene, fare zigzag di continuo no.
- Il personaggio si ferma ancora contro muri e dislivelli: la strada la sceglie il
  giocatore.

## Regole precise

### Tronchi

- Vale per querce, betulle, pini e alberi morti
  ([`Prop::is_tree`](../../crates/rules/src/world/sources.rs#L43)) che non sono giganti.
  Alberi giganti, massi, cristalli, pilastri, ceppi, muri ed edifici occupano ancora la
  casella intera.
- Il tronco è un cerchio di raggio 0,18 caselle, nel punto in cui l'albero è disegnato.
  Il personaggio ha bisogno di 0,24 caselle attorno al centro: passa se dista almeno
  0,42 dal centro del tronco.
- Il punto disegnato è spostato fino a 0,12 caselle dal centro. Oggi lo calcola solo il
  client, con
  [`prop_spot`](../../crates/client/src/render/ground.rs#L418): va spostato nelle regole
  comuni, così server e disegno usano lo stesso.
- [`Map::is_walkable`](../../crates/rules/src/world/grid.rs#L332) non cambia: una casella con un
  albero resta occupata per nemici che cercano la strada, accampamenti, portali e oggetti
  caduti.
- La mappa non cambia, quindi `net::PROTOCOL` e le impronte dei test restano uguali.

### Mappa vicina

- Quadrato di 200x200 pixel più la cornice, in basso a destra come oggi. Mostra circa 40
  caselle da sinistra a destra. Oggi è 224x136 e ne mostra 56.
- Fondo pieno anche fuori dal mondo. Le lettere stanno sui quattro bordi, sopra
  l'immagine e sotto i segni di persone e nemici. La N è in alto, perché la mappa è
  girata come lo schermo.
- Sull'isola delle battaglie e nei dungeon funziona come adesso. Le lettere restano.
- È visibile alla partenza. N la nasconde o la mostra, e la scelta viene ricordata.
- Il nome della zona, che sta sopra la mappa, resta dov'è anche quando è nascosta.
- N non fa niente mentre si scrive in chat, nelle impostazioni o in sala d'attesa.

### Mappa grande

- Immagine del mondo a 4 pixel per casella in larghezza e 2 in altezza: 2816x1408, circa
  16 MB invece di 4. La usa anche la mappa vicina. Isola e dungeon restano come oggi.
- Nell'immagine: chiome distinte dal terreno, bordo scuro sotto le pareti e chiaro sopra,
  scale, strade con il contorno, tetti e palizzata della città.
- Icone al posto dei quadratini per drago, artigiani, mercanti e depositi. Si usano
  disegni che il gioco ha già, senza rigenerare i fogli grafici.
- Nomi delle zone scritti nella loro parte più larga, calcolata dalla mappa. Non si
  scrivono coordinate a mano, perché il mondo cambierà al passo 2.
- Lettere N, S, W, E sui bordi e una riga che spiega le icone.
- Rotella, trascinamento, segnaposto, «Su di me», Esc e chiusura restano come oggi.
- M la apre e la chiude.

### Tasti salvati

- L'azione nuova va in fondo all'elenco. Oggi una riga con un numero diverso di tasti
  viene scartata intera
  ([`settings.rs`](../../crates/client/src/settings.rs#L166)).
- Una riga vecchia, con 13 tasti, si legge così:
  1. se la mappa era su N e M è libero, la mappa grande passa su M e quella vicina va
     su N;
  2. se la mappa era su N e M è usato, la mappa grande resta su N e quella vicina prende
     il primo tasto libero;
  3. se la mappa era su un altro tasto, resta lì e quella vicina prende N, oppure il
     primo tasto libero se N è usato.
- Le righe sbagliate si scartano ancora intere.

## Stato (2026-12-29)

- Codice e prove nuove dei gruppi A, B, C e D scritti, **non ancora salvati in un commit**.
- L'utente ha chiesto solo codice per ora: prove e controlli si fanno dopo. Le caselle
  restano vuote fino ad allora.
- Già provato: le 9 prove di `pathfinding.rs` e le 4 di `enemies.rs` passano.
- Da rilanciare: `gathering.rs`, lanciato da solo con `-p drago-rules`, fallisce in 4
  prove su 14. Causa probabile, da confermare: senza il resto del progetto la libreria di
  rete non ha la parte del client e gli ordini dati con `game.command` non arrivano.
  Lanciare con `--workspace --features dev`.
- Mai compilati: client e server. `shoves.rs` e `world.rs` compilano, ma non sono ancora
  stati eseguiti.
- In più rispetto alla lista: il disegno dell'immagine sta in un file nuovo,
  `crates/client/src/ui/map_picture.rs`; i nomi che si coprirebbero sulla mappa grande
  vanno sopra il punto o spariscono.

## Lavori

### A. Camminata (un commit)

- [ ] [`crates/rules/src/world/sources.rs`](../../crates/rules/src/world/sources.rs): funzione
      che dà il centro del tronco di una casella, `None` se non c'è un albero sottile.
      Usa `is_tree` e `is_giant`, che sono già qui.
- [ ] [`crates/client/src/render/ground.rs`](../../crates/client/src/render/ground.rs#L418):
      `prop_spot` spostato nelle regole comuni, senza cambiare dove sono disegnate le
      cose.
- [ ] [`crates/rules/src/world/pathfinding.rs`](../../crates/rules/src/world/pathfinding.rs):
      `has_room` controlla il cerchio del tronco per gli alberi sottili e la casella
      intera per il resto. Diventa pubblica per il server.
- [ ] [`crates/server/src/people.rs`](../../crates/server/src/people.rs#L115): chi è uscito
      accanto a un tronco rientra lì. Oggi il controllo sulla casella lo riporterebbe alla
      partenza.
- [ ] Prove nuove in `pathfinding.rs`: si passa accanto a un tronco nella stessa casella;
      non si attraversa mai un tronco; un albero gigante e un masso bloccano ancora la
      casella; il muro di fronte ferma ancora.
- [ ] Prove nuove in [`crates/rules/tests/`](../../crates/rules/tests): un nemico raggiunge e
      colpisce chi sta accanto a un tronco; una spinta e uno scatto si fermano sul tronco;
      si raccoglie ancora un albero arrivandoci a piedi.
- [ ] Prova che misura la camminata sulla mappa vera: 200 clic a 14 caselle nel Bosco
      Antico, seme fisso. Almeno il 60% deve arrivare.
- [ ] Prova del rientro accanto a un tronco nel server.
- [ ] [`docs/designs/drago.md`](../../docs/designs/drago.md#L46): una riga sui tronchi.

### B. Tasti (un commit)

- [ ] [`crates/client/src/keys.rs`](../../crates/client/src/keys.rs): azione nuova «Mappa
      vicina» su N, «Mappa» diventa «Mappa del mondo» su M, lettura delle righe vecchie.
- [ ] [`crates/client/src/settings.rs`](../../crates/client/src/settings.rs): la mappa vicina
      visibile o nascosta si salva. Se manca nel file, è visibile.
- [ ] Prove: i tre casi delle righe vecchie; una riga nuova si rilegge uguale; le righe
      sbagliate si scartano; nessun tasto fa due cose.

### C. Mappa vicina (un commit)

- [ ] [`crates/client/src/ui/minimap.rs`](../../crates/client/src/ui/minimap.rs): quadrato,
      lettere, distanza, mostra e nascondi con N.
- [ ] [`crates/client/tests/interface.rs`](../../crates/client/tests/interface.rs) e
      [`comfort.rs`](../../crates/client/tests/interface/comfort.rs): prove di oggi con i tasti
      nuovi; N nasconde e rimostra; le quattro lettere si vedono; con la chat aperta N
      scrive; nessuna finestra copre la mappa nelle misure già provate.

### D. Mappa grande (un commit)

- [ ] [`crates/client/src/ui/minimap.rs`](../../crates/client/src/ui/minimap.rs): immagine più
      fine e icone nei punti. Le righe si dipingono in parallelo.
- [ ] [`crates/client/src/ui/world_map.rs`](../../crates/client/src/ui/world_map.rs): M, nomi
      delle zone, lettere, spiegazione delle icone.
- [ ] Prove: ogni zona ha un nome solo, dentro la zona; l'immagine ha le misure giuste; le
      prove di oggi passano con M.
- [ ] [`apps/client/examples/snapshot.rs`](../../apps/client/examples/snapshot.rs#L322): scena
      della mappa vicina, accanto alle due della mappa grande.
- [ ] [`README.md`](../../README.md#L146): righe di N e M.

## Dove si lavora

- **Punto di partenza per il controllo:** commit `3a46968` (`origin/main` del 2026-12-29,
  con il lavoro sulle rune già dentro). Cartella
  `.delta/worktrees/h88jptzaxgq4/camminata-e-mappe`, ramo `feat/camminata-e-mappe`,
  nessuna modifica in sospeso all'inizio.
- Nella cartella `drago` accanto ci sono modifiche non salvate del lavoro sulle rune: non
  si toccano.
- Quattro commit locali. Nessun invio a GitHub finché l'utente non lo chiede.

## Controlli

- `cargo test --workspace --features dev`, `cargo clippy --workspace --all-targets
  --features dev -- -D warnings` e `cargo fmt --all --check`. Partono con `exec`.
- Immagini del gioco vero di mappa vicina, mappa grande intera e da vicino, da mostrare
  all'utente.

## Rischi e cose da misurare

- `[⏳ ACK]` **Quanto migliora la camminata.** Stima fuori dal gioco, con alberi a caso:
  nel bosco fitto i clic che arrivano a 14 caselle passano dal 12% all'83%, nel bosco
  rado dal 50% al 95%. Nel gioco contano anche massi, ceppi e pareti. Lo misura la prova
  del gruppo A.
- `[⏳ ACK]` **Tempo per dipingere l'immagine grande.** Quattro volte i pixel di oggi. Si
  misura prima e dopo: entrare nel gioco non deve durare più di 0,2 secondi in più, e le
  prove dell'interfaccia non più del 20% in più. Se non basta, si dipinge solo alla prima
  apertura di M.
- `[⏳ ACK]` **Memoria della scheda grafica:** circa 12 MB in più, già accettati.
- `[⏳ ACK]` **Aspetto dei tronchi.** Il personaggio passa sotto le chiome: si controlla
  nelle immagini che sparisca il meno possibile.

## Fuori da questo passo

- Distanza tra gli alberi, biomi, Terre Desolate, acqua, ghiaccio, animali, città, eventi.
- Il personaggio che trova la strada da solo attorno a muri e pareti.
- Coordinate sotto il mouse e filtri per le icone.
- Segni di persone lontane o di accampamenti: la mappa mostra solo ciò che il server
  manda già.

---

### 🔍 Assumption Lifecycle Legend:

- `[⚠️ UNVERIFIED]`: contratto esterno non controllabile. Servono prove certe.
- `[⏳ ACK]`: ipotesi accettata, senza prove per ora. Il controllo è già in programma.
